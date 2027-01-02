//! Filmic "v8 (AgX)" of Ansel, ported as a reference renderer.
//!
//! Port of `filmic_agx` and its helpers in `src/iop/filmicrgb.c` of Ansel, commit
//! 61098f4dc4cb7a36ebf1de16cbb15cfe9d35662d, copyright Aurélien Pierre and the Ansel
//! and darktable contributors, GPL-3.0-or-later. Its design is explained in
//! `doc/filmic-agx.md` of the same repository.
//!
//! Ported: version 3 node geometry with the "perceptual" toe and shoulder, automatic
//! hardness, the primaries bracket, the hue control and the gamut mapping to the
//! display. Left out: highlight reconstruction, which Ansel has deprecated, and noise.

use crate::math::{Mat3, Vec3, scale};
use crate::spaces::{BRADFORD, CAT16, D50, D65, RgbSpace, adaptation, white_xyz};

/// The five variants, from the most colourful to the most muted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bleach {
    No,
    Low,
    Medium,
    High,
    Extra,
}

/// Inset, its rotation, outset, its rotation, for the three primaries (radians).
type Bracket = [Vec3; 4];

impl Bleach {
    pub fn parse(name: &str) -> Option<Bleach> {
        Some(match name {
            "no" => Bleach::No,
            "low" => Bleach::Low,
            "medium" => Bleach::Medium,
            "high" => Bleach::High,
            "extra" => Bleach::Extra,
            _ => return None,
        })
    }

    fn bracket(self) -> Bracket {
        match self {
            Bleach::No => [
                [0.5991055, 0.6, 0.3300009],
                [0.0571015, 0.1999891, 0.0886110],
                [0.761433, 0.752267, 0.465293],
                [-0.0034297, 0.1952448, -0.0480109],
            ],
            Bleach::Low => [
                [0.6410825, 0.6898110, 0.3194529],
                [0.0405734, 0.1631286, 0.0350584],
                [0.784757, 0.789387, 0.445403],
                [-0.0057845, 0.1593207, -0.0592955],
            ],
            Bleach::Medium => [
                [0.6509540, 0.7488775, 0.3517703],
                [0.0278602, 0.1214671, -0.0228829],
                [0.793082, 0.815169, 0.460318],
                [-0.0053781, 0.1187604, -0.0794801],
            ],
            Bleach::High => [
                [0.6379749, 0.7878689, 0.3753822],
                [0.0106096, 0.0582598, -0.0696729],
                [0.790237, 0.831376, 0.465406],
                [-0.0080070, 0.0571100, -0.0912220],
            ],
            Bleach::Extra => [
                [0.5770235, 0.8102094, 0.4000390],
                [-0.0081060, -0.0034008, -0.1035236],
                [0.766420, 0.838020, 0.465130],
                [-0.0122011, -0.0021732, -0.0971215],
            ],
        }
    }
}

/// Settings of the module, in its own units. Everything else stays at its default.
#[derive(Clone, Copy, Debug)]
pub struct Settings {
    /// Scene black and white in EV from middle grey.
    pub black_ev: f64,
    pub white_ev: f64,
    pub contrast: f64,
    pub bleach: Bleach,
    /// "Color preservation", from -1 to 1: -1 keeps the whole hue drift of the
    /// per-channel curve, 1 restores the hue of the scene.
    pub preservation: f64,
}

const GREY: f64 = 0.1845;
/// Display black: 0.01517634%.
const DISPLAY_BLACK: f64 = 0.000_151_763_4;
const LATITUDE: f64 = 0.10;
const TOE_POWER: f64 = 1.5;
const MARGIN: f64 = 0.01;

/// Y of CIE 2006 for an achromatic Y of CIE 1931.
const Y_2006: f64 = 1.05785528;
/// Chromaticity of D65 in Yrg.
const WHITE_R: f64 = 0.21902143;
const WHITE_G: f64 = 0.54371398;

const XYZ_TO_LMS: Mat3 = Mat3([
    [0.257085, 0.859943, -0.031061],
    [-0.394427, 1.175800, 0.106423],
    [0.064856, -0.076250, 0.559067],
]);
const LMS_TO_XYZ: Mat3 = Mat3([
    [1.80794659, -1.29971660, 0.34785879],
    [0.61783960, 0.39595453, -0.04104687],
    [-0.12546960, 0.20478038, 1.74274183],
]);
const LMS_TO_GRADING: Mat3 = Mat3([
    [1.0877193, -0.66666667, 0.02061856],
    [-0.0877193, 1.66666667, -0.05154639],
    [0.0, 0.0, 1.03092784],
]);
const GRADING_TO_LMS: Mat3 = Mat3([[0.95, 0.38, 0.0], [0.05, 0.62, 0.03], [0.0, 0.0, 0.97]]);

/// CIE 2006 LMS to Kirk's luminance and chromaticity.
fn lms_to_yrg(lms: Vec3) -> Vec3 {
    let sum: f64 = lms.iter().sum();
    let unit = if sum == 0.0 { 0.0 } else { 1.0 / sum };
    let rgb = LMS_TO_GRADING.apply(scale(lms, unit));
    [0.68990272 * lms[0] + 0.34832189 * lms[1], rgb[0], rgb[1]]
}

fn yrg_to_lms(yrg: Vec3) -> Vec3 {
    let lms = GRADING_TO_LMS.apply([yrg[1], yrg[2], 1.0 - yrg[1] - yrg[2]]);
    let y = 0.68990272 * lms[0] + 0.34832189 * lms[1];
    scale(lms, if y == 0.0 { 0.0 } else { yrg[0] / y })
}

/// Luminance, chroma, cosine and sine of hue. Chroma is relative to luminance.
#[derive(Clone, Copy)]
struct Ych {
    y: f64,
    c: f64,
    cos: f64,
    sin: f64,
}

impl Ych {
    fn of(lms: Vec3) -> Ych {
        let [y, r, g] = lms_to_yrg(lms);
        let (r, g) = (r - WHITE_R, g - WHITE_G);
        let c = r.hypot(g);
        let (cos, sin) = if c == 0.0 { (1.0, 0.0) } else { (r / c, g / c) };
        Ych { y, c, cos, sin }
    }

    fn lms(self) -> Vec3 {
        yrg_to_lms([
            self.y,
            self.c * self.cos + WHITE_R,
            self.c * self.sin + WHITE_G,
        ])
    }
}

/// The curve after the log encoding, which maps black to 0 and white to 1.
#[derive(Clone, Copy, Debug)]
struct Spline {
    toe: f64,
    shoulder: f64,
    slope: f64,
    offset: f64,
    black: f64,
    toe_shape: Toe,
    /// Coefficient and exponent of the power curve that ends on white.
    shoulder_shape: (f64, f64),
    hardness: f64,
}

#[derive(Clone, Copy, Debug)]
enum Toe {
    Sigmoid { size: f64 },
    Power { coefficient: f64, power: f64 },
}

impl Spline {
    fn new(s: &Settings) -> Spline {
        let range = s.white_ev - s.black_ev;
        let grey_log = s.black_ev.abs() / range;
        // "Auto adjust hardness": grey lands on the diagonal of the graph.
        let hardness = GREY.ln() / grey_log.ln();
        let display = |v: f64| v.powf(1.0 / hardness);
        let (grey, black, white) = (display(GREY), display(DISPLAY_BLACK), 1.0);

        let lowest = ((white - grey) / (1.0 - grey_log))
            .max((grey - black) / grey_log)
            .max(1.0)
            + MARGIN;
        let wanted = s.contrast * range / 8.0 / (hardness * grey.powf(hardness - 1.0));
        let slope = wanted.clamp(lowest, 100.0);
        let offset = grey - slope * grey_log;
        let margin = MARGIN * (white - black);
        let reach = |y: f64| (y - offset) / slope;
        let node = |end: f64| (1.0 - LATITUDE) * grey_log + LATITUDE * end;
        let toe = node(reach(black + margin));
        let shoulder = node(reach(white - margin));

        let rise = toe * slope + offset - black;
        let toe_shape = if rise / toe > slope {
            let power = slope * toe / rise;
            Toe::Power {
                coefficient: rise / toe.powf(power),
                power,
            }
        } else {
            let base = rise.powf(-TOE_POWER) - (slope * toe).powf(-TOE_POWER);
            Toe::Sigmoid {
                size: base.max(1e-6).powf(-1.0 / TOE_POWER),
            }
        };
        let (dx, dy) = (1.0 - shoulder, white - (shoulder * slope + offset));
        let power = slope * dx / dy;
        Spline {
            toe,
            shoulder,
            slope,
            offset,
            black,
            toe_shape,
            shoulder_shape: (dy / dx.powf(power), power),
            hardness,
        }
    }

    /// Log-encoded scene value to display-linear light.
    fn apply(&self, x: f64) -> f64 {
        let line = |x: f64| x * self.slope + self.offset;
        let y = if x < self.toe {
            match self.toe_shape {
                Toe::Sigmoid { size } => {
                    let u = self.slope * (self.toe - x) / size;
                    line(self.toe) - size * u / (1.0 + u.powf(TOE_POWER)).powf(1.0 / TOE_POWER)
                }
                Toe::Power { coefficient, power } => {
                    self.black + coefficient * x.max(0.0).powf(power)
                }
            }
        } else if x > self.shoulder {
            let (coefficient, power) = self.shoulder_shape;
            1.0 - coefficient * (1.0 - x).max(0.0).powf(power)
        } else {
            line(x)
        };
        y.clamp(0.0, 1.0).powf(self.hardness)
    }
}

pub struct Filmic {
    spline: Spline,
    black_ev: f64,
    range: f64,
    /// Share of the scene hue in the result, from 0 to 1.
    hue: f64,
    luma: Vec3,
    inset: Mat3,
    outset: Mat3,
    scene_to_lms: Mat3,
    display_to_lms: Mat3,
    lms_to_display: Mat3,
}

/// Linear RGB to CIE 2006 LMS as Ansel does it: ICC profiles are relative to D50
/// by Bradford, and CAT16 brings them back to D65.
fn to_lms(to_xyz_d50: &Mat3) -> Mat3 {
    let back = adaptation(&CAT16, white_xyz(D50), white_xyz(D65));
    XYZ_TO_LMS.then_after(&back).then_after(to_xyz_d50)
}

fn to_xyz_d50(space: &RgbSpace) -> Mat3 {
    adaptation(&BRADFORD, white_xyz(D65), white_xyz(D50)).then_after(&space.to_xyz)
}

/// Matrix whose columns are the primaries of `space` pulled towards white by `inset`
/// and turned by `rotation` in the Yrg plane, scaled so that grey stays grey.
fn displaced(space_to_lms: &Mat3, inset: Vec3, rotation: Vec3) -> Option<Mat3> {
    let white = space_to_lms.apply([1.0; 3]);
    let [_, white_r, white_g] = lms_to_yrg(white);
    let mut columns = [[0.0; 3]; 3];
    for i in 0..3 {
        let mut unit = [0.0; 3];
        unit[i] = 1.0;
        let [y, r, g] = lms_to_yrg(space_to_lms.apply(unit));
        let (dr, dg) = (r - white_r, g - white_g);
        let keep = 1.0 - inset[i];
        let (sin, cos) = rotation[i].sin_cos();
        let moved = yrg_to_lms([
            y,
            white_r + keep * (cos * dr - sin * dg),
            white_g + keep * (sin * dr + cos * dg),
        ]);
        for row in 0..3 {
            columns[row][i] = moved[row];
        }
    }
    let primaries = Mat3(columns);
    let gains = primaries.inverse()?.apply(white);
    let balanced = primaries.then_after(&Mat3::diagonal(gains));
    Some(space_to_lms.inverse()?.then_after(&balanced))
}

impl Filmic {
    /// Scene-linear `scene` in, display-linear `display` out. `None` when black and
    /// white do not enclose grey.
    pub fn new(settings: &Settings, scene: &RgbSpace, display: &RgbSpace) -> Option<Filmic> {
        if !(settings.black_ev <= -0.1 && settings.white_ev >= 0.1) {
            return None;
        }
        let scene_to_lms = to_lms(&to_xyz_d50(scene));
        let display_to_lms = to_lms(&to_xyz_d50(display));
        let [inset, turn, outset, turn_back] = settings.bleach.bracket();
        let back = adaptation(&CAT16, white_xyz(D65), white_xyz(D50));
        let from_d50 = to_xyz_d50(display).inverse()?;
        Some(Filmic {
            spline: Spline::new(settings),
            black_ev: settings.black_ev,
            range: settings.white_ev - settings.black_ev,
            hue: (settings.preservation.clamp(-1.0, 1.0) + 1.0) / 2.0,
            luma: to_xyz_d50(scene).0[1],
            inset: displaced(&scene_to_lms, inset, turn)?,
            outset: displaced(&scene_to_lms, outset, turn_back)?.inverse()?,
            scene_to_lms,
            display_to_lms,
            lms_to_display: from_d50.then_after(&back).then_after(&LMS_TO_XYZ),
        })
    }

    pub fn render(&self, rgb: Vec3) -> Vec3 {
        let rgb = rgb.map(|v| if v.is_nan() { 0.0 } else { v.clamp(-1e6, 1e6) });
        let rgb = self.lift_negatives(rgb);
        let original = Ych::of(self.scene_to_lms.apply(rgb));

        let toned = self.inset.apply(rgb).map(|v| {
            let ev = (v / GREY).log2();
            // A zero or negative value has no logarithm: it is black.
            let x = if v > 0.0 {
                (ev - self.black_ev) / self.range
            } else {
                0.0
            };
            self.spline.apply(x.clamp(0.0, 1.0))
        });
        let mut out = Ych::of(self.scene_to_lms.apply(self.outset.apply(toned)));
        out.c = out.c.min(original.c);

        // The hues are mixed as vectors weighted by chroma: a bleached colour has a
        // meaningless hue, which must carry no weight.
        let mix = |a: f64, b: f64| self.hue * original.c * a + (1.0 - self.hue) * out.c * b;
        let (r, g) = (mix(original.cos, out.cos), mix(original.sin, out.sin));
        let norm = r.hypot(g);
        (out.cos, out.sin) = if norm > 1e-9 {
            (r / norm, g / norm)
        } else {
            (original.cos, original.sin)
        };
        self.map_gamut(original, out)
    }

    /// Port of `filmic_agx_compress_negatives`.
    fn lift_negatives(&self, rgb: Vec3) -> Vec3 {
        let luma = |v: Vec3| v[0] * self.luma[0] + v[1] * self.luma[1] + v[2] * self.luma[2];
        let highest = |v: Vec3| v.into_iter().fold(f64::NEG_INFINITY, f64::max);
        // Luminance compensated by that of the opponent colour.
        let compensated = |v: Vec3| {
            let opponent = v.map(|c| highest(v) - c);
            highest(opponent) - luma(opponent) + luma(v)
        };
        let lowest = rgb.into_iter().fold(f64::INFINITY, f64::min);
        let shifted = rgb.map(|c| c + (-lowest).max(0.0));
        let (before, after) = (compensated(rgb), compensated(shifted));
        if after > before && after > 1e-6 {
            scale(shifted, before / after)
        } else {
            shifted
        }
    }

    /// Port of `gamut_mapping_simd` for a display profile made of a matrix.
    fn map_gamut(&self, original: Ych, mut out: Ych) -> Vec3 {
        let (lowest, highest) = (Y_2006 * DISPLAY_BLACK, Y_2006);
        out.y = out.y.clamp(lowest, highest);
        // A colour that the curve brightens must not gain all the chroma it could.
        let (before, after) = (original.c * original.y, out.c * out.y);
        if out.y > original.y && before < after {
            out.c = (before + after) / 2.0 / out.y;
        }
        // Inside the cone space.
        let (r, g) = (out.c * out.cos + WHITE_R, out.c * out.sin + WHITE_G);
        let limit = [
            (r < 0.0).then(|| -WHITE_R / out.cos),
            (g < 0.0).then(|| -WHITE_G / out.sin),
            (r + g > 1.0).then(|| (1.0 - WHITE_R - WHITE_G) / (out.cos + out.sin)),
        ];
        out.c = limit.into_iter().flatten().fold(out.c, f64::min);

        // Negative channels: raise luminance by half of the white that would fix them.
        let rgb = self.lms_to_display.apply(out.lms());
        let offset = rgb.into_iter().fold(0.0, |a: f64, v| a.max(-v));
        let brightened = Ych::of(self.display_to_lms.apply(rgb.map(|v| v + offset)));
        out.y = ((out.y + brightened.y) / 2.0).clamp(lowest, highest);
        for row in self.lms_to_display.0 {
            out.c = out
                .c
                .min(chroma_at_white(row, out))
                .min(chroma_at_black(row, out));
        }
        self.lms_to_display
            .apply(out.lms())
            .map(|v| v.clamp(0.0, 1.0))
    }
}

/// Terms of Ansel's solution for the chroma at which a display channel, whose row of
/// the LMS to RGB matrix is `row`, meets a given value: see
/// `tools/derive_filmic_v6_gamut_mapping.py` in Ansel.
fn denominator(row: Vec3, p: Ych) -> f64 {
    row[0] * (0.979381443298969 * p.cos + 0.391752577319588 * p.sin)
        + row[1] * (0.0206185567010309 * p.cos + 0.608247422680412 * p.sin)
        - row[2] * (p.cos + p.sin)
}

fn numerator(row: Vec3) -> f64 {
    row[0] + 0.856492345150334 * row[1] + 0.554995960637719 * row[2]
}

const NUMERATOR: f64 = -0.427506877216495;

/// Chroma at which the channel falls to 0, or infinity when it never does.
fn chroma_at_black(row: Vec3, p: Ych) -> f64 {
    let chroma = NUMERATOR * numerator(row) / denominator(row, p);
    if chroma >= 0.0 { chroma } else { f64::INFINITY }
}

/// Chroma at which the channel reaches 1, or infinity when it never does.
fn chroma_at_white(row: Vec3, p: Ych) -> f64 {
    const EPSILON: f64 = 1e-3;
    let raw = |y: f64| {
        let slope = denominator(row, p);
        let target = 0.68285981628866 * p.cos + 0.482137060515464 * p.sin;
        if slope == 0.0 || y <= target / slope {
            return f64::INFINITY;
        }
        NUMERATOR * (y * numerator(row) - 0.988237752433297) / (y * slope - target)
    };
    // Close to white the matrices are not exact enough: fade to zero chroma.
    let left = (Y_2006 - p.y).max(0.0);
    let chroma = if left < EPSILON {
        left / (EPSILON * Y_2006) * raw((1.0 - EPSILON) * Y_2006)
    } else {
        raw(p.y)
    };
    if chroma >= 0.0 { chroma } else { f64::INFINITY }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VARIANTS: [Bleach; 5] = [
        Bleach::No,
        Bleach::Low,
        Bleach::Medium,
        Bleach::High,
        Bleach::Extra,
    ];

    /// `data/filmic-v8.csv` holds the output of the C functions of Ansel.
    #[test]
    fn matches_the_original_code() {
        let table = std::fs::read_to_string("data/filmic-v8.csv").unwrap();
        let (mut worst, mut line_of_worst, mut count) = (0.0, "", 0);
        for line in table.lines().skip(1) {
            let v: Vec<f64> = line.split(',').map(|n| n.parse().unwrap()).collect();
            let settings = Settings {
                black_ev: v[0],
                white_ev: v[1],
                contrast: v[2],
                bleach: VARIANTS[v[3] as usize],
                preservation: v[4],
            };
            let filmic = Filmic::new(&settings, &RgbSpace::rec2020(), &RgbSpace::rec709()).unwrap();
            let ours = filmic.render([v[5], v[6], v[7]]);
            let gap = (0..3)
                .map(|i| (ours[i] - v[8 + i]).abs())
                .fold(0.0, f64::max);
            count += 1;
            if gap > worst {
                (worst, line_of_worst) = (gap, line);
            }
        }
        assert_eq!(count, 450);
        assert!(worst < 1e-4, "{worst} at {line_of_worst}");
    }
}
