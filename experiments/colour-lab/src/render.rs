//! Tone renderers. Each one turns scene-linear Rec.2020 (D65, middle grey at
//! 0.18) into display-linear RGB from 0 to 1. They are alternatives: an image goes
//! through exactly one.
//!
//! A and B share the tone curve, the treatment of negative input and the soft
//! gamut limit, so that a comparison shows their colour models and nothing else.

use std::path::Path;

use crate::curve::Curve;
use crate::dcp::ToneCurve;
use crate::filmic::Filmic;
use crate::math::{Mat3, Vec3, lerp, scale};
use crate::perceptual::{Cam16, Polar, wrap_degrees};
use crate::spaces::RgbSpace;

/// Largest scene value kept: 2^16, far above any sensor.
const SCENE_MAX: f64 = 65536.0;

/// Colour treatment shared by A and B, and the gamut limit of the per-channel curve.
#[derive(Clone, Copy, Debug)]
pub struct Colour {
    /// Exponent of the soft gamut limit. Lower starts to remove chroma earlier and
    /// hides the gamut boundary better; higher keeps more chroma in the midtones.
    pub limit_power: f64,
    /// How far chroma follows the compression of the highlights, from 0 to 1. At 1 a
    /// colour loses saturation as fast as the curve loses slope, which is what a curve
    /// on each channel does, without its hue shift. This is "colour in highlights".
    pub highlight_fade: f64,
    /// Chroma of A and B relative to the scene, 1 to keep it. A tone curve applied to
    /// RGB channels raises saturation with its contrast; A and B do not, so this is
    /// the separate control that can give it back.
    pub saturation: f64,
    /// How far the hue of A and B moves towards the hue that the same curve gives when
    /// applied to each channel, from 0 to 1. Keeping the hue turns a bright orange into
    /// salmon; a curve on each channel turns it yellow, as film and the eye's
    /// expectation of a sunset do. Lightness is not affected.
    pub hue_shift: f64,
}

impl Default for Colour {
    fn default() -> Self {
        Colour {
            limit_power: 4.0,
            highlight_fade: 0.0,
            saturation: 1.0,
            hue_shift: 0.0,
        }
    }
}

pub enum Method {
    /// Renderer A: the curve acts on luminance and the RGB ratios are kept.
    A(Curve),
    /// Renderer B: the curve acts on CAM16 J; hue is kept, chroma follows J.
    B(Curve, Cam16),
    /// Reference: the same curve on each Rec.2020 channel.
    PerChannel(Curve),
    /// Reference: the tone curve of a camera profile, in ProPhoto as in the DNG SDK.
    Profile(ToneCurve),
    /// Reference: AgX, default look.
    AgX,
    /// Reference: the official ACES 2.0 SDR transform, baked to a table.
    Aces2(Vec<f32>),
    /// Reference: filmic v8 of Ansel, which targets the display space by itself.
    Filmic(Box<Filmic>),
}

pub struct Renderer {
    pub name: &'static str,
    method: Method,
    colour: Colour,
    scene: RgbSpace,
    display: RgbSpace,
    to_display: Mat3,
}

impl Renderer {
    pub fn new(name: &'static str, method: Method, colour: Colour, display: RgbSpace) -> Self {
        let scene = RgbSpace::rec2020();
        Renderer {
            name,
            method,
            colour,
            scene,
            display,
            to_display: scene.to(&display),
        }
    }

    pub fn render(&self, rgb: Vec3) -> Vec3 {
        let untouched = rgb;
        let rgb = lift_negatives(&self.scene, rgb);
        match &self.method {
            Method::A(curve) => self.render_a(curve, rgb),
            Method::B(curve, cam) => self.render_b(curve, cam, rgb),
            Method::PerChannel(curve) => {
                let display = self.to_display.apply(rgb.map(|v| curve.apply(v)));
                self.limit_linear(display)
            }
            Method::Profile(curve) => {
                let prophoto = RgbSpace::prophoto();
                let toned = curve.apply(self.scene.to(&prophoto).apply(rgb));
                self.limit_linear(prophoto.to(&self.display).apply(toned))
            }
            Method::AgX => agx(&self.scene, rgb).map(|v| v.clamp(0.0, 1.0)),
            Method::Aces2(table) => aces2(table, rgb).map(|v| v.clamp(0.0, 1.0)),
            // Filmic has its own treatment of negative input.
            Method::Filmic(filmic) => filmic.render(untouched),
        }
    }

    fn render_a(&self, curve: &Curve, rgb: Vec3) -> Vec3 {
        let y = self.scene.luminance(rgb);
        if y <= 0.0 {
            return [0.0; 3];
        }
        let target = curve.apply(y);
        let display = self.to_display.apply(scale(rgb, target / y));
        let shift = self.colour.hue_shift;
        let display = if shift > 0.0 {
            // Both colours have luminance `target`, and so has any mix of them.
            lerp(display, self.channel_hue(curve, rgb, target), shift)
        } else {
            display
        };
        let kept = self.chroma_kept(curve, y);
        self.limit_linear(lerp([target; 3], display, kept))
    }

    fn render_b(&self, curve: &Curve, cam: &Cam16, rgb: Vec3) -> Vec3 {
        let input = cam.forward(self.scene.to_xyz.apply(rgb));
        if input.l <= 0.0 {
            return [0.0; 3];
        }
        let y = cam.luminance_from_j(input.l);
        let target = curve.apply(y);
        let j = cam.j_from_luminance(target);
        // M grows with the square root of J at constant chromaticity, so this
        // factor keeps the saturation of the scene through the curve.
        let m = input.c * (j / input.l).sqrt() * self.chroma_kept(curve, y);
        let shift = self.colour.hue_shift;
        let h = if shift > 0.0 {
            let toned = self.channel_hue(curve, rgb, target);
            let other = cam.forward(self.display.to_xyz.apply(toned)).h;
            input.h + shift * wrap_degrees(other - input.h)
        } else {
            input.h
        };
        let limit = self.largest_chroma(cam, j, h);
        let m = if limit > 0.0 {
            limit * self.soft_limit(m / limit)
        } else {
            0.0
        };
        let display = cam.inverse(Polar { l: j, c: m, h });
        // The limit comes from a bisection: remove its rounding error only.
        self.display
            .from_xyz
            .apply(display)
            .map(|v| v.clamp(0.0, 1.0))
    }

    /// The curve on each channel, brought to the luminance that A and B give, in the
    /// display space.
    fn channel_hue(&self, curve: &Curve, rgb: Vec3, target: f64) -> Vec3 {
        let toned = rgb.map(|v| curve.apply(v));
        let y = self.scene.luminance(toned);
        let gain = if y > 0.0 { target / y } else { 0.0 };
        self.to_display.apply(scale(toned, gain))
    }

    /// Largest CAM16 M inside the display gamut for this J and h, by bisection.
    fn largest_chroma(&self, cam: &Cam16, j: f64, h: f64) -> f64 {
        let inside = |m: f64| {
            let rgb = self
                .display
                .from_xyz
                .apply(cam.inverse(Polar { l: j, c: m, h }));
            rgb.iter().all(|v| (-1e-6..=1.0 + 1e-6).contains(v))
        };
        let (mut lo, mut hi) = (0.0, 150.0);
        for _ in 0..24 {
            let mid = (lo + hi) / 2.0;
            if inside(mid) { lo = mid } else { hi = mid }
        }
        lo
    }

    /// Smooth, strictly increasing limit: about `d` near zero, 1 at infinity.
    fn soft_limit(&self, d: f64) -> f64 {
        let p = self.colour.limit_power;
        d / (1.0 + d.powf(p)).powf(1.0 / p)
    }

    /// Chroma of the result relative to the scene, before the gamut limit.
    fn chroma_kept(&self, curve: &Curve, y: f64) -> f64 {
        let saturation = self.colour.saturation;
        if y <= 0.18 || self.colour.highlight_fade == 0.0 {
            return saturation;
        }
        let fade = (curve.contrast_at(y) / curve.contrast_at(0.18))
            .clamp(0.0, 1.0)
            .powf(self.colour.highlight_fade);
        saturation * fade
    }

    /// Compress towards the grey of the same luminance until the display can show it.
    fn limit_linear(&self, rgb: Vec3) -> Vec3 {
        let y = self.display.luminance(rgb).clamp(0.0, 1.0);
        // Distance to the boundary along the line from grey: 1 is on the boundary.
        let distance = rgb
            .iter()
            .map(|&v| {
                if v > y {
                    (v - y) / (1.0 - y)
                } else {
                    (y - v) / y
                }
            })
            .fold(0.0, f64::max);
        if !distance.is_finite() {
            return [y; 3];
        }
        if distance <= 0.0 {
            return rgb;
        }
        lerp([y; 3], rgb, self.soft_limit(distance) / distance).map(|v| v.clamp(0.0, 1.0))
    }
}

/// Bring negative components to zero by mixing in grey of the same luminance.
///
/// NaN becomes zero and infinity the largest scene value. A colour of zero or
/// negative luminance has no meaningful hue and becomes black.
pub fn lift_negatives(space: &RgbSpace, rgb: Vec3) -> Vec3 {
    let rgb = rgb.map(|v| {
        if v.is_nan() {
            0.0
        } else {
            v.clamp(-SCENE_MAX, SCENE_MAX)
        }
    });
    let lowest = rgb.iter().copied().fold(f64::INFINITY, f64::min);
    if lowest >= 0.0 {
        return rgb;
    }
    let y = space.luminance(rgb);
    if y <= 0.0 {
        return [0.0; 3];
    }
    lerp([y; 3], rgb, y / (y - lowest)).map(|v| v.max(0.0))
}

/// AgX as published in Filament and three.js 0.188 (MIT), after Troy Sobotka.
fn agx(scene: &RgbSpace, rgb: Vec3) -> Vec3 {
    const INSET: Mat3 = Mat3([
        [0.856627153315983, 0.0951212405381588, 0.0482516061458583],
        [0.137318972929847, 0.761241990602591, 0.101439036467562],
        [0.11189821299995, 0.0767994186031903, 0.811302368396859],
    ]);
    const OUTSET: Mat3 = Mat3([
        [
            1.1271005818144368,
            -0.11060664309660323,
            -0.016493938717834573,
        ],
        [
            -0.1413297634984383,
            1.157823702216272,
            -0.016493938717834257,
        ],
        [
            -0.14132976349843826,
            -0.11060664309660294,
            1.2519364065950405,
        ],
    ]);
    const MIN_EV: f64 = -12.47393;
    const MAX_EV: f64 = 4.026069;
    let sigmoid = |v: f64| {
        let x = ((v.max(1e-10).log2() - MIN_EV) / (MAX_EV - MIN_EV)).clamp(0.0, 1.0);
        let high = ((15.5 * x * x - 40.14 * x) * x + 31.96 * x) * x * x * x;
        high - 6.868 * x.powi(3) + 0.4298 * x * x + 0.1191 * x - 0.00232
    };
    let encoded = OUTSET.apply(INSET.apply(rgb).map(sigmoid));
    let linear = encoded.map(|v| v.max(0.0).powf(2.2));
    scene.to(&RgbSpace::rec709()).apply(linear)
}

const LUT_SIZE: usize = 65;
const LUT_EV: (f64, f64) = (-12.0, 8.0);

/// Read the table written by `tools/bake_aces2.py`, if it has been baked.
pub fn load_aces2(path: &Path) -> Option<Vec<f32>> {
    let bytes = std::fs::read(path).ok()?;
    let (words, rest) = bytes.as_chunks::<4>();
    let complete = rest.is_empty() && words.len() == LUT_SIZE.pow(3) * 3;
    complete.then(|| words.iter().map(|w| f32::from_le_bytes(*w)).collect())
}

/// Trilinear lookup of the baked ACES 2.0 table.
fn aces2(table: &[f32], rgb: Vec3) -> Vec3 {
    let last = (LUT_SIZE - 1) as f64;
    let position = rgb.map(|v| {
        let ev = (v.max(1e-9) / 0.18).log2();
        ((ev - LUT_EV.0) / (LUT_EV.1 - LUT_EV.0) * last).clamp(0.0, last)
    });
    let base = position.map(|p| (p as usize).min(LUT_SIZE - 2));
    let mut out = [0.0; 3];
    for corner in 0..8 {
        let offset = [corner & 1, (corner >> 1) & 1, corner >> 2];
        let mut weight = 1.0;
        for i in 0..3 {
            let t = position[i] - base[i] as f64;
            weight *= if offset[i] == 1 { t } else { 1.0 - t };
        }
        let index = (base[0] + offset[0])
            + LUT_SIZE * ((base[1] + offset[1]) + LUT_SIZE * (base[2] + offset[2]));
        for i in 0..3 {
            out[i] += weight * f64::from(table[3 * index + i]);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::curve::{Axis, CurveParams};

    fn renderers() -> Vec<Renderer> {
        let curve = Curve::pivot(Axis::Lightness, &CurveParams::default()).unwrap();
        let display = RgbSpace::rec709();
        let strong = Colour {
            highlight_fade: 0.5,
            saturation: 1.25,
            hue_shift: 1.0,
            ..Colour::default()
        };
        let settings = crate::filmic::Settings {
            black_ev: -8.0,
            white_ev: 4.0,
            contrast: 1.18,
            bleach: crate::filmic::Bleach::Low,
            preservation: -1.0,
        };
        let filmic = Filmic::new(&settings, &RgbSpace::rec2020(), &display).unwrap();
        vec![
            Renderer::new("A", Method::A(curve), Colour::default(), display),
            Renderer::new(
                "B",
                Method::B(curve, Cam16::dim_surround()),
                Colour::default(),
                display,
            ),
            Renderer::new(
                "per channel",
                Method::PerChannel(curve),
                Colour::default(),
                display,
            ),
            Renderer::new("AgX", Method::AgX, Colour::default(), display),
            Renderer::new("A, all controls", Method::A(curve), strong, display),
            Renderer::new(
                "B, all controls",
                Method::B(curve, Cam16::dim_surround()),
                strong,
                display,
            ),
            Renderer::new("Filmic", Method::Filmic(Box::new(filmic)), strong, display),
        ]
    }

    #[test]
    fn output_is_always_displayable() {
        let values = [f64::NAN, f64::INFINITY, -1.0, 0.0, 1e-6, 0.18, 1.0, 40.0];
        for r in renderers() {
            for red in values {
                for green in values {
                    for blue in values {
                        let out = r.render([red, green, blue]);
                        assert!(
                            out.iter().all(|v| (0.0..=1.0).contains(v)),
                            "{} {red} {green} {blue}: {out:?}",
                            r.name
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn grey_stays_grey_and_keeps_its_level() {
        for r in renderers() {
            for ev in -8..=8 {
                let out = r.render([0.18 * f64::from(ev).exp2(); 3]);
                let spread = (out[0] - out[1]).abs().max((out[2] - out[1]).abs());
                assert!(spread < 2e-3, "{} at {ev} EV: {out:?}", r.name);
            }
        }
        for r in &renderers()[..3] {
            assert!((r.render([0.18; 3])[1] - 0.18).abs() < 1e-5, "{}", r.name);
        }
    }

    /// TONE-8 of the Ansel wiki: a shipped renderer turned pure blue into black.
    #[test]
    fn rec2020_primaries_never_turn_black() {
        for r in renderers() {
            for channel in 0..3 {
                for ev in -2..=8 {
                    let mut rgb = [0.0; 3];
                    rgb[channel] = 0.18 * f64::from(ev).exp2();
                    let out = r.render(rgb);
                    assert!(out.iter().any(|&v| v > 1e-3), "{} {channel} {ev}", r.name);
                }
            }
        }
    }
}
