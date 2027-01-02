//! From a RAW file to a scene-linear image, for judging tone and colour.
//!
//! One pixel is made from each 2x2 Bayer cell. Demosaicing is a question for M1, and
//! this keeps its artefacts out of the comparison of the renderers.

use std::path::Path;

use flashraw::{CfaColor, DecodeOptions, FlashRaw, Orientation, OutputFormat, RawFrame};

use crate::dcp::{Conversion, HsvTable, Profile, colour_stages, dng_matrix, neutral_to_xy};
use crate::experiments::percentile;
use crate::experiments::working_space::EM1_MARK_III_D65;
use crate::image::SceneImage;
use crate::math::{Mat3, Vec3, scale};
use crate::spaces::{BRADFORD, CAT16, D50, D65, RgbSpace, adaptation, mccamy_cct, white_xyz};

/// E-M1 Mark III, XYZ to camera under Illuminant A, from Rawler 0.9.0 (LGPL-2.1).
const EM1_MARK_III_A: Mat3 = Mat3([
    [1.3782, -0.7726, 0.0645],
    [-0.3366, 1.2336, 0.1103],
    [-0.0082, 0.0624, 0.5955],
]);

/// Adaptation used when there is no DCP.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Adaptation {
    Dng,
    Cat16,
}

/// How to turn camera colours into scene colours.
pub enum CameraColour<'a> {
    Matrices(Adaptation),
    Dcp { profile: &'a Profile, look: bool },
}

/// Camera RGB, black subtracted, 1 at saturation, before white balance.
pub struct CameraImage {
    pub width: usize,
    pub height: usize,
    pub model: String,
    /// Camera response to the as-shot neutral, green at 1.
    pub neutral: Vec3,
    matrices: [Mat3; 2],
    pixels: Vec<Vec3>,
}

pub fn read(path: &Path) -> Result<CameraImage, String> {
    let fail = |e: flashraw::Error| format!("{}: {e}", path.display());
    let raw = FlashRaw::open_path(path).map_err(fail)?;
    let frame = raw
        .decode(DecodeOptions::new(OutputFormat::RawF32))
        .map_err(fail)?;
    for warning in frame.warnings() {
        eprintln!("{}: {warning:?}", path.display());
    }
    camera_image(&frame).map_err(|e| format!("{}: {e}", path.display()))
}

fn camera_image(frame: &RawFrame) -> Result<CameraImage, String> {
    let samples = frame.as_f32().ok_or("no sensor samples")?;
    let bayer = frame.cfa.as_ref().is_some_and(|c| c.is_bayer());
    if !bayer && !(frame.cpp == 3 && frame.cfa.is_none()) {
        return Err("only Bayer and linear RGB files are read here".into());
    }
    let (stride, cpp) = (frame.width as usize, frame.cpp as usize);
    let level = |x: usize, y: usize, plane: usize| -> f64 {
        let black = f64::from(frame.black_level.at(x, y, plane));
        let colour = if bayer {
            frame.color_at(x as u32, y as u32)
        } else {
            None
        };
        let white = f64::from(frame.white_level.at(colour.map_or(plane, |c| c as usize)));
        (f64::from(samples[(y * stride + x) * cpp + plane]) - black) / (white - black).max(1.0)
    };
    let crop = frame.crop.clamp_to(frame.width, frame.height);
    let (left, top) = (crop.x as usize, crop.y as usize);
    let step = if bayer { 2 } else { 1 };
    let (width, height) = (crop.width as usize / step, crop.height as usize / step);
    if width == 0 || height == 0 {
        return Err("empty image".into());
    }
    let mut pixels = Vec::with_capacity(width * height);
    for row in 0..height {
        for column in 0..width {
            let (x, y) = (left + column * step, top + row * step);
            pixels.push(if bayer {
                bayer_cell(frame, x, y, &level)?
            } else {
                [0, 1, 2].map(|plane| level(x, y, plane))
            });
        }
    }
    let balance = frame
        .white_balance
        .ok_or("no as-shot white balance")?
        .coeffs;
    let neutral = [balance[0], balance[1], balance[2]].map(|v| 1.0 / f64::from(v));
    let model = frame.metadata.canonical_model.clone();
    let matrices = camera_matrices(frame, &model)?;
    let (width, height, pixels) = orient(frame.orientation, width, height, pixels);
    Ok(CameraImage {
        width,
        height,
        model,
        neutral: scale(neutral, 1.0 / neutral[1]),
        matrices,
        pixels,
    })
}

/// Red, mean green and blue of the 2x2 cell whose top-left corner is (x, y).
fn bayer_cell(
    frame: &RawFrame,
    x: usize,
    y: usize,
    level: &impl Fn(usize, usize, usize) -> f64,
) -> Result<Vec3, String> {
    let mut rgb = [0.0; 3];
    for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
        let value = level(x + dx, y + dy, 0);
        match frame.color_at((x + dx) as u32, (y + dy) as u32) {
            Some(CfaColor::Red) => rgb[0] = value,
            Some(CfaColor::Green) => rgb[1] += value / 2.0,
            Some(CfaColor::Blue) => rgb[2] = value,
            _ => return Err("colour filter that is not red, green or blue".into()),
        }
    }
    Ok(rgb)
}

/// Matrices for Illuminant A and D65: Rawler's for the reference camera, otherwise
/// the preferred one of the file for both.
fn camera_matrices(frame: &RawFrame, model: &str) -> Result<[Mat3; 2], String> {
    let compact: String = model.chars().filter(|c| c.is_alphanumeric()).collect();
    if compact.eq_ignore_ascii_case("EM1MarkIII") {
        return Ok([EM1_MARK_III_A, EM1_MARK_III_D65]);
    }
    let matrix = frame.color_matrices.preferred().ok_or("no colour matrix")?;
    if matrix.rows != 3 {
        return Err("colour matrix that is not 3x3".into());
    }
    let m = Mat3([0, 1, 2].map(|r| [0, 1, 2].map(|c| f64::from(matrix.get(r, c)))));
    Ok([m, m])
}

fn orient(
    orientation: Orientation,
    width: usize,
    height: usize,
    pixels: Vec<Vec3>,
) -> (usize, usize, Vec<Vec3>) {
    let source = |x: usize, y: usize| match orientation {
        Orientation::Normal => (x, y),
        Orientation::FlipH => (width - 1 - x, y),
        Orientation::Rotate180 => (width - 1 - x, height - 1 - y),
        Orientation::FlipV => (x, height - 1 - y),
        Orientation::Transpose => (y, x),
        Orientation::Rotate90 => (y, height - 1 - x),
        Orientation::Transverse => (width - 1 - y, height - 1 - x),
        Orientation::Rotate270 => (width - 1 - y, x),
    };
    let (w, h) = if orientation.swaps_dimensions() {
        (height, width)
    } else {
        (width, height)
    };
    let mut out = Vec::with_capacity(pixels.len());
    for y in 0..h {
        out.extend((0..w).map(|x| {
            let (sx, sy) = source(x, y);
            pixels[sy * width + sx]
        }));
    }
    (w, h, out)
}

impl CameraImage {
    /// Correlated colour temperature of the as-shot white.
    pub fn temperature(&self) -> Option<f64> {
        let [warm, cool] = &self.matrices;
        neutral_to_xy(self.neutral, |k| warm.lerp(cool, cool_weight(k))).map(mccamy_cct)
    }

    /// Average blocks of pixels until the longest side is at most `longest`.
    pub fn reduce(self, longest: usize) -> CameraImage {
        let step = self.width.max(self.height).div_ceil(longest.max(1));
        let (width, height) = (self.width / step, self.height / step);
        if step == 1 || width == 0 || height == 0 {
            return self;
        }
        let mut pixels = Vec::with_capacity(width * height);
        for y in 0..height {
            for x in 0..width {
                let mut sum = [0.0; 3];
                for i in 0..step * step {
                    let (column, row) = (x * step + i % step, y * step + i / step);
                    let pixel = self.pixels[row * self.width + column];
                    for c in 0..3 {
                        sum[c] += pixel[c];
                    }
                }
                pixels.push(scale(sum, 1.0 / (step * step) as f64));
            }
        }
        CameraImage {
            width,
            height,
            pixels,
            ..self
        }
    }

    /// Convert to the scene space. `ev` is the exposure set by the photographer.
    ///
    /// Channels are clipped where the first one saturates after white balance: the
    /// highlight reconstruction of DEV-27 does not exist yet, and a clipped neutral is
    /// better for judging tone than a magenta one.
    pub fn to_scene(&self, colour: &CameraColour, ev: f64) -> Result<SceneImage, String> {
        let offset = match colour {
            CameraColour::Dcp { profile, .. } => profile.exposure_offset,
            CameraColour::Matrices(_) => 0.0,
        };
        let gain = (ev + offset).exp2();
        let singular = "the camera matrices cannot be inverted";
        let to_scene = RgbSpace::prophoto().to(&RgbSpace::rec2020());
        let (conversion, look): (Conversion, Option<&HsvTable>) = match colour {
            CameraColour::Matrices(adaptation) => {
                let matrix = self.matrix(*adaptation).ok_or(singular)?;
                let to_prophoto = RgbSpace::prophoto().from_xyz.then_after(&matrix);
                let conversion = Conversion {
                    matrix: to_prophoto,
                    hue_sat: None,
                };
                (conversion, None)
            }
            CameraColour::Dcp { profile, look } => (
                profile.conversion(self.neutral).ok_or(singular)?,
                profile.look.as_ref().filter(|_| *look),
            ),
        };
        let limit = self.neutral;
        let ceiling = limit
            .map(|n| 1.0 / n)
            .into_iter()
            .fold(f64::INFINITY, f64::min);
        let pixels = self
            .pixels
            .iter()
            .map(|camera| {
                let mut clipped = *camera;
                for i in 0..3 {
                    clipped[i] = clipped[i].min(limit[i] * ceiling);
                }
                to_scene.apply(colour_stages(&conversion, look, clipped, gain))
            })
            .collect();
        Ok(SceneImage {
            width: self.width,
            height: self.height,
            pixels,
        })
    }

    /// Camera RGB to XYZ D65 without a DCP, neutral at Y = 1.
    fn matrix(&self, method: Adaptation) -> Option<Mat3> {
        let [warm, cool] = &self.matrices;
        let white = neutral_to_xy(self.neutral, |k| warm.lerp(cool, cool_weight(k)))?;
        let colour = warm.lerp(cool, cool_weight(mccamy_cct(white)));
        let matrix = match method {
            Adaptation::Dng => adaptation(&BRADFORD, white_xyz(D50), white_xyz(D65))
                .then_after(&dng_matrix(&colour, white)?),
            Adaptation::Cat16 => {
                adaptation(&CAT16, white_xyz(white), white_xyz(D65)).then_after(&colour.inverse()?)
            }
        };
        let gain = 1.0 / matrix.apply(self.neutral)[1];
        Some(Mat3::diagonal([gain; 3]).then_after(&matrix))
    }
}

fn cool_weight(kelvin: f64) -> f64 {
    ((1.0 / kelvin - 1.0 / 2856.0) / (1.0 / 6504.0 - 1.0 / 2856.0)).clamp(0.0, 1.0)
}

/// Black and white points in EV from the 0.5 and 99.5 percentiles of luminance, the
/// adaptation of DEV-26, kept within a usable range.
pub fn adapt(image: &SceneImage) -> (f64, f64) {
    let space = RgbSpace::rec2020();
    let evs: Vec<f64> = image
        .pixels
        .iter()
        .step_by(7)
        .map(|rgb| (space.luminance(*rgb).max(1e-6) / 0.18).log2())
        .collect();
    (
        percentile(&evs, 0.005).clamp(-10.0, -5.0),
        percentile(&evs, 0.995).clamp(3.0, 7.0),
    )
}

/// Exposure in EV that brings the log-average of the luminances between the 10th and
/// 90th percentiles to middle grey, limited to 2 EV: a simplified DEV-25, without its
/// rules for night and backlight.
pub fn automatic_exposure(image: &SceneImage) -> f64 {
    let space = RgbSpace::rec2020();
    let mut evs: Vec<f64> = image
        .pixels
        .iter()
        .step_by(7)
        .map(|rgb| (space.luminance(*rgb).max(1e-6) / 0.18).log2())
        .collect();
    evs.sort_by(f64::total_cmp);
    let middle = &evs[evs.len() / 10..evs.len() - evs.len() / 10];
    (-middle.iter().sum::<f64>() / middle.len().max(1) as f64).clamp(-2.0, 2.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A linear 16-bit Bayer DNG whose every cell holds `cell` (R, G, G, B).
    fn bayer_dng(side: u32, cell: [u16; 4], neutral: [u32; 3]) -> Vec<u8> {
        let mut samples = Vec::new();
        for y in 0..side {
            for x in 0..side {
                samples.extend(cell[((y % 2) * 2 + x % 2) as usize].to_le_bytes());
            }
        }
        let rationals = |values: &[i32], over: i32| -> Vec<u8> {
            let pairs = values.iter().flat_map(|v| [*v, over]);
            pairs.flat_map(i32::to_le_bytes).collect()
        };
        let matrix = EM1_MARK_III_D65.0.concat();
        let matrix: Vec<i32> = matrix
            .iter()
            .map(|v| (v * 10000.0).round() as i32)
            .collect();
        let long = |v: u32| v.to_le_bytes().to_vec();
        let short = |v: u16| v.to_le_bytes().to_vec();
        // Tag, type, count, value. Offsets are resolved below.
        let mut tags: Vec<(u16, u16, u32, Vec<u8>)> = vec![
            (254, 4, 1, long(0)),
            (256, 4, 1, long(side)),
            (257, 4, 1, long(side)),
            (258, 3, 1, short(16)),
            (259, 3, 1, short(1)),
            (262, 3, 1, short(32803)),
            (271, 2, 5, b"Tank\0".to_vec()),
            (272, 2, 5, b"Test\0".to_vec()),
            (273, 4, 1, long(0)),
            (274, 3, 1, short(1)),
            (277, 3, 1, short(1)),
            (278, 4, 1, long(side)),
            (279, 4, 1, long(samples.len() as u32)),
            (33421, 3, 2, [2, 0, 2, 0].to_vec()),
            (33422, 1, 4, vec![0, 1, 1, 2]),
            (50706, 1, 4, vec![1, 4, 0, 0]),
            (50708, 2, 10, b"Tank Test\0".to_vec()),
            (50714, 3, 1, short(1000)),
            (50717, 4, 1, long(11000)),
            (50721, 10, 9, rationals(&matrix, 10000)),
            (50728, 5, 3, rationals(&neutral.map(|v| v as i32), 1000)),
            (50778, 3, 1, short(21)),
        ];
        let data_start = 8 + 2 + 12 * tags.len() + 4;
        let extra: usize = tags
            .iter()
            .map(|t| t.3.len())
            .filter(|n| *n > 4)
            .map(|n| n + n % 2)
            .sum();
        let strip = (data_start + extra) as u32;
        tags[8].3 = long(strip);
        let mut file = b"II*\0\x08\0\0\0".to_vec();
        file.extend((tags.len() as u16).to_le_bytes());
        let mut heap: Vec<u8> = Vec::new();
        for (tag, kind, count, mut value) in tags {
            file.extend(tag.to_le_bytes());
            file.extend(kind.to_le_bytes());
            file.extend(count.to_le_bytes());
            if value.len() > 4 {
                file.extend(((data_start + heap.len()) as u32).to_le_bytes());
                value.resize(value.len() + value.len() % 2, 0);
                heap.extend(value);
            } else {
                value.resize(4, 0);
                file.extend(value);
            }
        }
        file.extend([0; 4]);
        file.extend(heap);
        file.extend(samples);
        file
    }

    #[test]
    fn a_grey_card_becomes_scene_grey_by_every_route() {
        // Neutral (0.5, 1, 0.6) at 18% of the range, above a black level of 1000.
        let card = [0.09, 0.18, 0.18, 0.108].map(|v: f64| (1000.0 + 10000.0 * v) as u16);
        let file = bayer_dng(64, card, [500, 1000, 600]);
        let raw = FlashRaw::open(&file[..]).unwrap();
        let frame = raw
            .decode(DecodeOptions::new(OutputFormat::RawF32))
            .unwrap();
        let image = camera_image(&frame).unwrap();
        assert!((image.neutral[0] - 0.5).abs() < 1e-3 && (image.neutral[2] - 0.6).abs() < 1e-3);
        for method in [Adaptation::Dng, Adaptation::Cat16] {
            let scene = image
                .to_scene(&CameraColour::Matrices(method), 1.0)
                .unwrap();
            for v in scene.pixels[0] {
                assert!((v - 0.36).abs() < 2e-3, "{method:?}: {:?}", scene.pixels[0]);
            }
        }
    }

    #[test]
    fn saturated_cells_stay_neutral() {
        let file = bayer_dng(64, [11000; 4], [500, 1000, 600]);
        let raw = FlashRaw::open(&file[..]).unwrap();
        let frame = raw
            .decode(DecodeOptions::new(OutputFormat::RawF32))
            .unwrap();
        let image = camera_image(&frame).unwrap();
        let colour = CameraColour::Matrices(Adaptation::Cat16);
        let [r, g, b] = image.to_scene(&colour, 0.0).unwrap().pixels[0];
        assert!((r - g).abs() < 1e-3 && (b - g).abs() < 1e-3);
    }
}
