//! Reader and reference implementation of DNG camera profiles (DCP).
//!
//! Source: DNG specification 1.7.1, "Mapping Camera Color Space to CIE XYZ Space"
//! and the sections on the HueSatMap, the LookTable and the tone curve. The file is a
//! TIFF structure whose magic number is `RC`. It is untrusted: every offset and
//! count is checked.
//!
//! Checked against the text of the specification on 2027-01-02. Refused: profiles with
//! three calibrations or a high dynamic range. Two departures are deliberate:
//!
//! - A table may return a value above 1. The specification clips it there, but the
//!   scene must stay unbounded until the tone renderer.
//! - Automatic black subtraction (`DefaultBlackRender`) is a choice of each converter
//!   and is not applied.

use crate::math::{Mat3, Vec3, scale};
use crate::spaces::{BRADFORD, D50, RgbSpace, Xy, adaptation, chromaticity, mccamy_cct, white_xyz};

#[derive(Debug, PartialEq)]
pub enum DcpError {
    NotAProfile,
    Truncated,
    Invalid(&'static str),
}

/// Table of hue shift in degrees, saturation factor and value factor.
#[derive(Clone, Debug)]
pub struct HsvTable {
    hues: usize,
    saturations: usize,
    values: usize,
    srgb_value: bool,
    data: Vec<[f32; 3]>,
}

#[derive(Debug)]
pub struct Profile {
    pub name: String,
    pub camera: String,
    pub copyright: String,
    /// Calibration temperature, XYZ to camera matrix and optional camera to XYZ D50
    /// matrix, from the warmest light to the coolest.
    calibrations: Vec<Calibration>,
    pub look: Option<HsvTable>,
    pub curve: Option<ToneCurve>,
    /// Exposure in EV that the profile adds (`BaselineExposureOffset`).
    pub exposure_offset: f64,
}

#[derive(Clone, Debug)]
struct Calibration {
    kelvin: f64,
    colour: Mat3,
    forward: Option<Mat3>,
    hue_sat: Option<HsvTable>,
}

/// Camera to linear ProPhoto matrix and HueSatMap, for one white balance.
pub struct Conversion {
    pub matrix: Mat3,
    pub hue_sat: Option<HsvTable>,
}

struct Tiff<'a> {
    bytes: &'a [u8],
    big_endian: bool,
    entries: Vec<(u16, u16, usize, usize)>,
}

impl<'a> Tiff<'a> {
    fn open(bytes: &'a [u8]) -> Result<Tiff<'a>, DcpError> {
        let big_endian = match bytes.get(..4) {
            Some(b"IIRC") => false,
            Some(b"MMCR") => true,
            _ => return Err(DcpError::NotAProfile),
        };
        let mut tiff = Tiff {
            bytes,
            big_endian,
            entries: Vec::new(),
        };
        let ifd = tiff.u32(4)? as usize;
        for i in 0..usize::from(tiff.u16(ifd)?) {
            let at = ifd + 2 + 12 * i;
            let (tag, kind) = (tiff.u16(at)?, tiff.u16(at + 2)?);
            let count = tiff.u32(at + 4)? as usize;
            let size = match kind {
                1 | 2 | 7 => 1,
                3 | 8 => 2,
                5 | 10 | 12 => 8,
                _ => 4,
            };
            let length = count.checked_mul(size).ok_or(DcpError::Truncated)?;
            let start = if length <= 4 {
                at + 8
            } else {
                tiff.u32(at + 8)? as usize
            };
            let end = start.checked_add(length).ok_or(DcpError::Truncated)?;
            if end > bytes.len() {
                return Err(DcpError::Truncated);
            }
            tiff.entries.push((tag, kind, count, start));
        }
        Ok(tiff)
    }

    fn array<const N: usize>(&self, at: usize) -> Result<[u8; N], DcpError> {
        let end = at.checked_add(N).ok_or(DcpError::Truncated)?;
        let slice = self.bytes.get(at..end).ok_or(DcpError::Truncated)?;
        slice.try_into().map_err(|_| DcpError::Truncated)
    }

    fn u16(&self, at: usize) -> Result<u16, DcpError> {
        let b = self.array(at)?;
        Ok(if self.big_endian {
            u16::from_be_bytes(b)
        } else {
            u16::from_le_bytes(b)
        })
    }

    fn u32(&self, at: usize) -> Result<u32, DcpError> {
        let b = self.array(at)?;
        Ok(if self.big_endian {
            u32::from_be_bytes(b)
        } else {
            u32::from_le_bytes(b)
        })
    }

    /// All the numbers of a tag, or `None` when the profile lacks it.
    fn numbers(&self, tag: u16) -> Result<Option<Vec<f64>>, DcpError> {
        let Some(&(_, kind, count, start)) = self.entries.iter().find(|e| e.0 == tag) else {
            return Ok(None);
        };
        let read = |i: usize| -> Result<f64, DcpError> {
            Ok(match kind {
                3 => f64::from(self.u16(start + 2 * i)?),
                4 => f64::from(self.u32(start + 4 * i)?),
                5 => f64::from(self.u32(start + 8 * i)?) / f64::from(self.u32(start + 8 * i + 4)?),
                10 => {
                    let numerator = self.u32(start + 8 * i)? as i32;
                    f64::from(numerator) / f64::from(self.u32(start + 8 * i + 4)? as i32)
                }
                11 => f64::from(f32::from_bits(self.u32(start + 4 * i)?)),
                _ => return Err(DcpError::Invalid("unexpected number type")),
            })
        };
        let values = (0..count).map(read).collect::<Result<Vec<_>, _>>()?;
        if values.iter().any(|v| !v.is_finite()) {
            return Err(DcpError::Invalid("number that is not finite"));
        }
        Ok(Some(values))
    }

    fn text(&self, tag: u16) -> String {
        let Some(&(_, _, count, start)) = self.entries.iter().find(|e| e.0 == tag) else {
            return String::new();
        };
        let raw = &self.bytes[start..start + count];
        String::from_utf8_lossy(raw)
            .trim_end_matches('\0')
            .to_owned()
    }

    fn matrix(&self, tag: u16) -> Result<Option<Mat3>, DcpError> {
        let Some(v) = self.numbers(tag)? else {
            return Ok(None);
        };
        let [a, b, c, d, e, f, g, h, i] = v[..] else {
            return Err(DcpError::Invalid("matrix that is not 3x3"));
        };
        Ok(Some(Mat3([[a, b, c], [d, e, f], [g, h, i]])))
    }

    fn table(&self, dims: u16, data: u16, encoding: u16) -> Result<Option<HsvTable>, DcpError> {
        let (Some(dims), Some(data)) = (self.numbers(dims)?, self.numbers(data)?) else {
            return Ok(None);
        };
        let [hues, saturations, values] = dims[..] else {
            return Err(DcpError::Invalid("table without three dimensions"));
        };
        let (hues, saturations, values) = (hues as usize, saturations as usize, values as usize);
        let cells = hues
            .checked_mul(saturations)
            .and_then(|n| n.checked_mul(values));
        let sized = cells.is_some_and(|n| n.checked_mul(3) == Some(data.len()));
        if !sized || hues < 1 || saturations < 2 || values < 1 {
            return Err(DcpError::Invalid("table of the wrong size"));
        }
        let srgb = self
            .numbers(encoding)?
            .is_some_and(|v| v.first() == Some(&1.0));
        Ok(Some(HsvTable {
            hues,
            saturations,
            values,
            // The encoding does not apply to a table without value divisions.
            srgb_value: srgb && values > 1,
            data: data
                .as_chunks::<3>()
                .0
                .iter()
                .map(|c| c.map(|v| v as f32))
                .collect(),
        }))
    }
}

/// Temperature of an EXIF light source code, for those that DCP files use.
fn illuminant_kelvin(code: f64) -> Option<f64> {
    Some(match code as u32 {
        1 | 4 | 9 | 18 | 20 => 5500.0,
        2 | 14 => 4150.0,
        3 | 17 => 2856.0,
        10 | 19 | 21 => 6504.0,
        11 | 22 => 7500.0,
        12 => 6400.0,
        13 | 23 => 5000.0,
        15 | 24 => 3450.0,
        _ => return None,
    })
}

impl Profile {
    pub fn parse(bytes: &[u8]) -> Result<Profile, DcpError> {
        let tiff = Tiff::open(bytes)?;
        // ColorMatrix3 and the high dynamic range flag of ProfileDynamicRange.
        if tiff.entries.iter().any(|e| e.0 == 52531) {
            return Err(DcpError::Invalid("three calibrations are not supported"));
        }
        if let Some(&(_, _, count, start)) = tiff.entries.iter().find(|e| e.0 == 52551)
            && (count < 4 || tiff.u16(start + 2)? != 0)
        {
            return Err(DcpError::Invalid("high dynamic range is not supported"));
        }
        let mut calibrations = Vec::new();
        // Tags of the first and second calibration: illuminant, ColorMatrix,
        // ForwardMatrix, HueSatMap data.
        for (light, colour, forward, map) in
            [(50778, 50721, 50964, 50938), (50779, 50722, 50965, 50939)]
        {
            let Some(colour) = tiff.matrix(colour)? else {
                continue;
            };
            let code = tiff.numbers(light)?.and_then(|v| v.first().copied());
            calibrations.push(Calibration {
                kelvin: code.and_then(illuminant_kelvin).unwrap_or(5000.0),
                colour,
                forward: tiff.matrix(forward)?,
                hue_sat: tiff.table(50937, map, 51107)?,
            });
        }
        if calibrations.is_empty() {
            return Err(DcpError::Invalid("no colour matrix"));
        }
        calibrations.sort_by(|a, b| a.kelvin.total_cmp(&b.kelvin));
        let curve = tiff
            .numbers(50940)?
            .map(|v| ToneCurve::new(&v))
            .transpose()?;
        Ok(Profile {
            name: tiff.text(50936),
            camera: tiff.text(50708),
            copyright: tiff.text(50942),
            calibrations,
            look: tiff.table(50981, 50982, 51108)?,
            curve,
            exposure_offset: tiff
                .numbers(51109)?
                .and_then(|v| v.first().copied())
                .unwrap_or(0.0),
        })
    }

    /// Weight of the cooler calibration, linear in reciprocal temperature.
    fn weight(&self, kelvin: f64) -> f64 {
        let (first, last) = (self.warmest().kelvin, self.coolest().kelvin);
        if last <= first {
            return 0.0;
        }
        let w = (1.0 / kelvin - 1.0 / first) / (1.0 / last - 1.0 / first);
        w.clamp(0.0, 1.0)
    }

    fn warmest(&self) -> &Calibration {
        &self.calibrations[0]
    }

    fn coolest(&self) -> &Calibration {
        &self.calibrations[self.calibrations.len() - 1]
    }

    /// Chromaticity of the light for a camera neutral, by the specification's iteration.
    pub fn white_of(&self, neutral: Vec3) -> Option<Xy> {
        neutral_to_xy(neutral, |kelvin| {
            self.warmest()
                .colour
                .lerp(&self.coolest().colour, self.weight(kelvin))
        })
    }

    /// Camera neutral that the profile reads as this white: the inverse of
    /// [`Profile::white_of`].
    pub fn neutral_for(&self, white: Xy) -> Vec3 {
        let t = self.weight(mccamy_cct(white));
        let colour = self.warmest().colour.lerp(&self.coolest().colour, t);
        let neutral = colour.apply(white_xyz(white));
        scale(neutral, 1.0 / neutral[1])
    }

    /// Conversion from raw camera RGB to linear ProPhoto for a camera neutral.
    pub fn conversion(&self, neutral: Vec3) -> Option<Conversion> {
        let white = self.white_of(neutral)?;
        let t = self.weight(mccamy_cct(white));
        let (warm, cool) = (self.warmest(), self.coolest());
        let to_d50 = match (&warm.forward, &cool.forward) {
            (Some(a), Some(b)) => {
                let balance = Mat3::diagonal(neutral.map(|v| 1.0 / v));
                a.lerp(b, t).then_after(&balance)
            }
            _ => dng_matrix(&warm.colour.lerp(&cool.colour, t), white)?,
        };
        let d50_to_prophoto = RgbSpace::prophoto().from_xyz.then_after(&adaptation(
            &BRADFORD,
            white_xyz(D50),
            white_xyz(crate::spaces::D65),
        ));
        let hue_sat = match (&warm.hue_sat, &cool.hue_sat) {
            (Some(a), Some(b)) => a.blend(b, t as f32),
            // A single table serves every white balance.
            (Some(only), None) | (None, Some(only)) => Some(only.clone()),
            (None, None) => None,
        };
        Some(Conversion {
            matrix: d50_to_prophoto.then_after(&to_d50),
            hue_sat,
        })
    }
}

/// Camera RGB to XYZ D50 from an XYZ to camera matrix, without a ForwardMatrix:
/// inverse matrix, scale to a neutral of Y = 1, then linear Bradford.
pub fn dng_matrix(colour: &Mat3, white: Xy) -> Option<Mat3> {
    let adapt = adaptation(&BRADFORD, white_xyz(white), white_xyz(D50));
    Some(adapt.then_after(&colour.inverse()?))
}

/// The DNG iteration from camera neutral to white chromaticity: start from D50,
/// pick the matrix for the current temperature, and repeat until xy is stable.
pub fn neutral_to_xy(neutral: Vec3, matrix_at: impl Fn(f64) -> Mat3) -> Option<Xy> {
    let mut xy = D50;
    for _ in 0..30 {
        let next = chromaticity(matrix_at(mccamy_cct(xy)).inverse()?.apply(neutral));
        let step = (next[0] - xy[0]).abs() + (next[1] - xy[1]).abs();
        xy = next;
        if step < 1e-7 {
            break;
        }
    }
    (xy[0] > 0.0 && xy[1] > 0.0).then_some(xy)
}

impl HsvTable {
    fn blend(&self, other: &HsvTable, t: f32) -> Option<HsvTable> {
        if self.data.len() != other.data.len() || self.hues != other.hues {
            return None;
        }
        let mut out = self.clone();
        for (a, b) in out.data.iter_mut().zip(&other.data) {
            for i in 0..3 {
                a[i] += (b[i] - a[i]) * t;
            }
        }
        Some(out)
    }

    /// Number of divisions of value: above 1 the table depends on exposure.
    pub fn value_divisions(&self) -> usize {
        self.values
    }

    fn cell(&self, hue: usize, saturation: usize, value: usize) -> [f32; 3] {
        let hue = hue % self.hues;
        self.data[(value * self.hues + hue) * self.saturations + saturation]
    }

    /// Apply the table to linear ProPhoto RGB, with trilinear interpolation.
    ///
    /// Negative input is clipped, as in the DNG SDK. Values above 1 use the last
    /// row of the table but are not clipped.
    pub fn apply(&self, rgb: Vec3) -> Vec3 {
        let [h, s, v] = rgb_to_hsv(rgb.map(|c| c.max(0.0)));
        if v <= 0.0 {
            return [0.0; 3];
        }
        let encoded = if self.srgb_value {
            srgb_encode(v.min(1.0))
        } else {
            v.min(1.0)
        };
        let split = |p: f64, last: usize| {
            let i = (p as usize).min(last.saturating_sub(1));
            (i, p - i as f64)
        };
        let (h0, ht) = split(h / 360.0 * self.hues as f64, self.hues);
        let (s0, st) = split(s * (self.saturations - 1) as f64, self.saturations - 1);
        let (v0, vt) = split(encoded * (self.values - 1) as f64, self.values - 1);
        let mut change = [0.0; 3];
        for corner in 0..8usize {
            let (i, j, k) = (corner & 1, (corner >> 1) & 1, corner >> 2);
            let weight = |t: f64, bit: usize| if bit == 1 { t } else { 1.0 - t };
            let w = weight(ht, i) * weight(st, j) * weight(vt, k);
            let cell = self.cell(h0 + i, s0 + j, (v0 + k).min(self.values - 1));
            for n in 0..3 {
                change[n] += w * f64::from(cell[n]);
            }
        }
        let value = if self.srgb_value && v <= 1.0 {
            srgb_decode((encoded * change[2]).clamp(0.0, 1.0))
        } else {
            v * change[2]
        };
        hsv_to_rgb([
            (h + change[0]).rem_euclid(360.0),
            (s * change[1]).min(1.0),
            value,
        ])
    }
}

/// Hue in degrees, saturation from 0 to 1, value equal to the largest component.
fn rgb_to_hsv(rgb: Vec3) -> Vec3 {
    let max = rgb[0].max(rgb[1]).max(rgb[2]);
    let gap = max - rgb[0].min(rgb[1]).min(rgb[2]);
    if gap <= 0.0 {
        return [0.0, 0.0, max];
    }
    let sector = if rgb[0] == max {
        (rgb[1] - rgb[2]) / gap
    } else if rgb[1] == max {
        2.0 + (rgb[2] - rgb[0]) / gap
    } else {
        4.0 + (rgb[0] - rgb[1]) / gap
    };
    [(sector * 60.0).rem_euclid(360.0), gap / max, max]
}

fn hsv_to_rgb([h, s, v]: Vec3) -> Vec3 {
    // Each channel is the value minus a trapezoid of hue, in sixths of a turn.
    let channel = |offset: f64| {
        let k = (offset + h / 60.0).rem_euclid(6.0);
        v - v * s * k.min(4.0 - k).clamp(0.0, 1.0)
    };
    [channel(5.0), channel(3.0), channel(1.0)]
}

pub fn srgb_encode(v: f64) -> f64 {
    if v <= 0.0031308 {
        12.92 * v
    } else {
        1.055 * v.powf(1.0 / 2.4) - 0.055
    }
}

fn srgb_decode(v: f64) -> f64 {
    if v <= 0.04045 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

/// ProfileToneCurve: points joined by a natural cubic spline.
#[derive(Clone, Debug)]
pub struct ToneCurve {
    x: Vec<f64>,
    y: Vec<f64>,
    second: Vec<f64>,
}

impl ToneCurve {
    fn new(numbers: &[f64]) -> Result<ToneCurve, DcpError> {
        let (pairs, rest) = numbers.as_chunks::<2>();
        let increasing = pairs.windows(2).all(|w| w[1][0] > w[0][0]);
        if !rest.is_empty() || pairs.len() < 2 || !increasing {
            return Err(DcpError::Invalid("tone curve"));
        }
        let (x, y): (Vec<f64>, Vec<f64>) = pairs.iter().map(|p| (p[0], p[1])).unzip();
        // Tridiagonal system of the natural spline, solved in one sweep each way.
        let n = x.len();
        let (mut second, mut gamma) = (vec![0.0; n], vec![0.0; n]);
        for i in 1..n - 1 {
            let sig = (x[i] - x[i - 1]) / (x[i + 1] - x[i - 1]);
            let p = sig * second[i - 1] + 2.0;
            let bend =
                (y[i + 1] - y[i]) / (x[i + 1] - x[i]) - (y[i] - y[i - 1]) / (x[i] - x[i - 1]);
            second[i] = (sig - 1.0) / p;
            gamma[i] = (6.0 * bend / (x[i + 1] - x[i - 1]) - sig * gamma[i - 1]) / p;
        }
        for i in (0..n - 1).rev() {
            second[i] = second[i] * second[i + 1] + gamma[i];
        }
        second[0] = 0.0;
        second[n - 1] = 0.0;
        Ok(ToneCurve { x, y, second })
    }

    /// The curve that Adobe's software applies when a profile has none.
    ///
    /// Spline through 14 of the 1025 points of `dng_tone_curve_acr3_default` in the
    /// DNG SDK 1.4, `dng_render.cpp`: an approximation for comparisons.
    pub fn adobe_default() -> ToneCurve {
        const POINTS: [(f64, f64); 14] = [
            (0.0, 0.0),
            (16.0, 0.01485),
            (32.0, 0.04002),
            (64.0, 0.10433),
            (96.0, 0.17901),
            (128.0, 0.25961),
            (184.0, 0.38742),
            (256.0, 0.52069),
            (384.0, 0.69035),
            (512.0, 0.80486),
            (640.0, 0.88453),
            (768.0, 0.93986),
            (896.0, 0.97702),
            (1024.0, 1.0),
        ];
        let numbers: Vec<f64> = POINTS.iter().flat_map(|p| [p.0 / 1024.0, p.1]).collect();
        ToneCurve::new(&numbers).expect("the points are in ascending order")
    }

    fn at(&self, v: f64) -> f64 {
        let v = v.clamp(self.x[0], self.x[self.x.len() - 1]);
        let i = self
            .x
            .partition_point(|&x| x < v)
            .clamp(1, self.x.len() - 1);
        let h = self.x[i] - self.x[i - 1];
        let (a, b) = ((self.x[i] - v) / h, (v - self.x[i - 1]) / h);
        let bend = (a.powi(3) - a) * self.second[i - 1] + (b.powi(3) - b) * self.second[i];
        (a * self.y[i - 1] + b * self.y[i] + bend * h * h / 6.0).clamp(0.0, 1.0)
    }

    /// The DNG SDK's RGB tone: largest and smallest channels go through the curve and
    /// the middle one keeps its relative position, which preserves HSV hue.
    pub fn apply(&self, rgb: Vec3) -> Vec3 {
        let rgb = rgb.map(|v| v.clamp(0.0, 1.0));
        let max = rgb[0].max(rgb[1]).max(rgb[2]);
        let min = rgb[0].min(rgb[1]).min(rgb[2]);
        let (top, bottom) = (self.at(max), self.at(min));
        if max <= min {
            return [top; 3];
        }
        rgb.map(|v| bottom + (top - bottom) * (v - min) / (max - min))
    }
}

/// Apply the colour part of a profile to linear ProPhoto, in the specification's
/// order: HueSatMap, exposure, LookTable. The tone curve is left to the caller.
pub fn colour_stages(
    conversion: &Conversion,
    look: Option<&HsvTable>,
    camera: Vec3,
    exposure: f64,
) -> Vec3 {
    let linear = conversion.matrix.apply(camera);
    let corrected = conversion
        .hue_sat
        .as_ref()
        .map_or(linear, |t| t.apply(linear));
    let exposed = scale(corrected, exposure);
    look.map_or(exposed, |t| t.apply(exposed))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hsv_round_trips() {
        for rgb in [
            [0.9, 0.2, 0.1],
            [0.1, 0.5, 0.4],
            [0.3, 0.1, 0.8],
            [0.4; 3],
            [2.0, 1.0, 1.5],
        ] {
            let back = hsv_to_rgb(rgb_to_hsv(rgb));
            for i in 0..3 {
                assert!((back[i] - rgb[i]).abs() < 1e-12, "{rgb:?} {back:?}");
            }
        }
    }

    fn table(cell: [f32; 3]) -> HsvTable {
        HsvTable {
            hues: 6,
            saturations: 2,
            values: 2,
            srgb_value: true,
            data: vec![cell; 24],
        }
    }

    #[test]
    fn neutral_table_changes_nothing() {
        let out = table([0.0, 1.0, 1.0]).apply([0.7, 0.3, 0.2]);
        for (a, b) in out.iter().zip([0.7, 0.3, 0.2]) {
            assert!((a - b).abs() < 1e-9);
        }
    }

    #[test]
    fn hue_shift_of_120_degrees_rotates_the_channels() {
        let out = table([120.0, 1.0, 1.0]).apply([0.7, 0.3, 0.2]);
        for (a, b) in out.iter().zip([0.2, 0.7, 0.3]) {
            assert!((a - b).abs() < 1e-6, "{out:?}");
        }
    }

    #[test]
    fn linear_tone_curve_is_the_identity() {
        let curve = ToneCurve::new(&[0.0, 0.0, 0.4, 0.4, 1.0, 1.0]).unwrap();
        let out = curve.apply([0.7, 0.3, 0.2]);
        for (a, b) in out.iter().zip([0.7, 0.3, 0.2]) {
            assert!((a - b).abs() < 1e-12);
        }
    }

    #[test]
    fn default_curve_is_monotone_and_brightens_grey() {
        let curve = ToneCurve::adobe_default();
        let levels: Vec<f64> = (0..=1000)
            .map(|i| curve.at(f64::from(i) / 1000.0))
            .collect();
        assert!(levels.windows(2).all(|w| w[1] >= w[0]));
        assert!((levels[180] - 0.387).abs() < 0.005);
    }

    #[test]
    fn damaged_files_are_refused() {
        assert_eq!(Profile::parse(b"").unwrap_err(), DcpError::NotAProfile);
        assert_eq!(Profile::parse(b"IIRC").unwrap_err(), DcpError::Truncated);
        let mut bytes = b"IIRC\x08\0\0\0\x01\0".to_vec();
        // One ColorMatrix entry of 2^32 - 1 rationals at offset 2^32 - 1.
        bytes.extend([0x21, 0xC6, 10, 0]);
        bytes.extend([0xFF; 8]);
        assert_eq!(Profile::parse(&bytes).unwrap_err(), DcpError::Truncated);
    }
}
