//! Candidate tone curves: scene exposure in EV around middle grey to display
//! luminance, relative to a display white of 1.
//!
//! Two questions are kept apart. The *family* is the formula; the *axis* is the
//! quantity the formula draws: luminance Y or lightness L*.

use crate::perceptual::{lightness, luminance_from_lightness};

/// Quantity drawn on the vertical axis of the curve.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    Luminance,
    Lightness,
}

impl Axis {
    fn value_of(self, y: f64) -> f64 {
        match self {
            Axis::Luminance => y,
            Axis::Lightness => lightness(y) / 100.0,
        }
    }

    fn to_luminance(self, v: f64) -> f64 {
        match self {
            Axis::Luminance => v,
            Axis::Lightness => luminance_from_lightness(v * 100.0),
        }
    }

    /// Slope of the axis per EV at luminance `y`, for a log-log contrast of 1.
    fn unit_slope(self, y: f64) -> f64 {
        let per_ev = y * std::f64::consts::LN_2;
        match self {
            Axis::Luminance => per_ev,
            // Derivative of L*/100 on its cube-root branch, where grey always sits.
            Axis::Lightness => 1.16 / 3.0 * y.powf(-2.0 / 3.0) * per_ev,
        }
    }
}

/// What the user or the adaptation chooses, common to every candidate.
#[derive(Clone, Copy, Debug)]
pub struct CurveParams {
    /// Slope of log output against log input at middle grey.
    pub contrast: f64,
    /// Exposure rendered as display black, in EV from grey. Negative.
    pub black_ev: f64,
    /// Exposure rendered as display white, in EV from grey. Positive.
    pub white_ev: f64,
    /// Toe and shoulder exponents. Lower bends earlier and more softly. Both must
    /// be above 1, or the curvature jumps at grey.
    pub toe: f64,
    pub shoulder: f64,
    /// How softly the pivot curve arrives at white, from 0 to 1. At 0 it still climbs
    /// when it meets white, which draws an edge around the sun; at 1 it arrives flat.
    pub landing: f64,
    /// Display luminance of middle grey and of black, relative to white.
    pub grey: f64,
    pub black: f64,
}

impl Default for CurveParams {
    fn default() -> Self {
        CurveParams {
            contrast: 1.2,
            black_ev: -8.0,
            white_ev: 4.5,
            toe: 1.5,
            shoulder: 1.5,
            landing: 0.0,
            grey: 0.18,
            black: 0.0,
        }
    }
}

/// Why a set of parameters has no curve.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CurveError {
    /// A straight line of this contrast cannot reach the end point, so no
    /// compressing curve can. Carries the smallest contrast that works.
    ContrastTooLow {
        minimum: f64,
    },
    InvalidParameter,
}

/// Exponent of the landing. Lower starts to bend earlier; above 1 the curvature at grey
/// stays zero.
const LANDING_POWER: i32 = 3;

/// One side of the pivot sigmoid: `scale * u / (1 + u^p)^(1/p)`, `u = slope * x / scale`.
///
/// `x` is the exposure, slowed down near the end: `dx / dev = 1 - landing * (ev / reach)^3`.
/// Both steps increase and are concave, and so is the side.
#[derive(Clone, Copy, Debug)]
struct Side {
    slope: f64,
    scale: f64,
    power: f64,
    reach: f64,
    range: f64,
    landing: f64,
}

impl Side {
    /// Solve `scale` so that the side covers exactly `range` at `reach` EV.
    fn new(slope: f64, reach: f64, range: f64, power: f64, landing: f64) -> Option<Side> {
        let travel = reach * (1.0 - landing / f64::from(LANDING_POWER + 1));
        let ratio = slope * travel / range;
        if ratio <= 1.0 {
            return None;
        }
        let scale = slope * travel / (ratio.powf(power) - 1.0).powf(1.0 / power);
        Some(Side {
            slope,
            scale,
            power,
            reach,
            range,
            landing,
        })
    }

    fn at(&self, ev: f64) -> f64 {
        if ev >= self.reach {
            return self.range;
        }
        let slowed = self.landing * (ev / self.reach).powi(LANDING_POWER);
        let x = ev * (1.0 - slowed / f64::from(LANDING_POWER + 1));
        let u = self.slope * x / self.scale;
        self.scale * u / (1.0 + u.powf(self.power)).powf(1.0 / self.power)
    }
}

/// A validated tone curve.
#[derive(Clone, Copy, Debug)]
pub enum Curve {
    /// Two generalised sigmoids that meet at middle grey with the same slope.
    /// Toe and shoulder are independent.
    Pivot {
        axis: Axis,
        toe: PivotSide,
        shoulder: PivotSide,
        grey: f64,
    },
    /// `Y = (1 + (s / x)^c)^-nu`: one analytic sigmoid on luminance, which never
    /// reaches white or black. Its single skew `nu` ties toe and shoulder.
    LogLogistic { s: f64, c: f64, nu: f64 },
}

/// Opaque side of [`Curve::Pivot`].
#[derive(Clone, Copy, Debug)]
pub struct PivotSide(Side);

impl Curve {
    pub fn pivot(axis: Axis, p: &CurveParams) -> Result<Curve, CurveError> {
        let valid = p.contrast > 0.0
            && p.black_ev < 0.0
            && p.white_ev > 0.0
            && p.toe > 1.0
            && p.shoulder > 1.0
            && (0.0..=1.0).contains(&p.landing)
            && p.grey > p.black
            && p.grey < 1.0
            && p.grey > 0.01
            && p.black >= 0.0;
        if !valid {
            return Err(CurveError::InvalidParameter);
        }
        let grey = axis.value_of(p.grey);
        let unit = axis.unit_slope(p.grey);
        let (up, down) = (1.0 - grey, grey - axis.value_of(p.black));
        let minimum = (up / (unit * p.white_ev * (1.0 - p.landing / f64::from(LANDING_POWER + 1))))
            .max(down / (unit * -p.black_ev));
        let slope = unit * p.contrast;
        let sides = (
            Side::new(slope, -p.black_ev, down, p.toe, 0.0),
            Side::new(slope, p.white_ev, up, p.shoulder, p.landing),
        );
        let (Some(toe), Some(shoulder)) = sides else {
            return Err(CurveError::ContrastTooLow { minimum });
        };
        Ok(Curve::Pivot {
            axis,
            toe: PivotSide(toe),
            shoulder: PivotSide(shoulder),
            grey,
        })
    }

    /// Largest landing that the contrast of `p` allows: bending more needs more slope.
    pub fn largest_landing(axis: Axis, p: &CurveParams) -> f64 {
        const MARGIN: f64 = 1.02;
        let travel = (1.0 - axis.value_of(p.grey)) / (axis.unit_slope(p.grey) * p.contrast);
        let spare = 1.0 - MARGIN * travel / p.white_ev;
        (f64::from(LANDING_POWER + 1) * spare).clamp(0.0, 1.0)
    }

    /// Solve the log-logistic curve for grey, contrast and 99% of white at `white_ev`.
    pub fn log_logistic(p: &CurveParams) -> Result<Curve, CurveError> {
        const NEAR_WHITE: f64 = 0.99;
        let solve = |nu: f64| {
            let z = p.grey.powf(-1.0 / nu) - 1.0;
            let c = p.contrast * (1.0 + z) / (nu * z);
            (0.18 * z.powf(1.0 / c), c)
        };
        let at_white = |nu: f64| {
            let (s, c) = solve(nu);
            log_logistic(0.18 * p.white_ev.exp2(), s, c, nu)
        };
        // A smaller skew gives a harder shoulder. The bracket covers every usable shape.
        let (mut lo, mut hi) = (0.05f64, 50.0f64);
        if !(at_white(lo) > NEAR_WHITE && at_white(hi) < NEAR_WHITE) {
            return Err(CurveError::InvalidParameter);
        }
        for _ in 0..80 {
            let mid = (lo * hi).sqrt();
            if at_white(mid) > NEAR_WHITE {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        let (s, c) = solve(lo);
        Ok(Curve::LogLogistic { s, c, nu: lo })
    }

    /// Slope of log output against log input at a scene luminance.
    pub fn contrast_at(&self, y: f64) -> f64 {
        const STEP: f64 = 0.01;
        let (low, high) = (self.apply(y * (1.0 - STEP)), self.apply(y * (1.0 + STEP)));
        (high / low).ln() / ((1.0 + STEP) / (1.0 - STEP)).ln()
    }

    /// Display luminance for a scene luminance `y` (middle grey at 0.18).
    ///
    /// Zero, negative and NaN give black; infinity gives white.
    pub fn apply(&self, y: f64) -> f64 {
        let y = if y > 0.0 { y.min(1e9) } else { 1e-12 };
        match *self {
            Curve::Pivot {
                axis,
                toe,
                shoulder,
                grey,
            } => {
                let ev = (y / 0.18).log2();
                let v = if ev < 0.0 {
                    grey - toe.0.at(-ev)
                } else {
                    grey + shoulder.0.at(ev)
                };
                axis.to_luminance(v.clamp(0.0, 1.0))
            }
            Curve::LogLogistic { s, c, nu } => log_logistic(y, s, c, nu),
        }
    }
}

fn log_logistic(y: f64, s: f64, c: f64, nu: f64) -> f64 {
    (1.0 + (s / y).powf(c)).powf(-nu)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(curve: &Curve, ev: f64) -> f64 {
        curve.apply(0.18 * ev.exp2())
    }

    /// Every feasible combination over the whole range of the controls.
    fn sweep() -> Vec<(CurveParams, Curve)> {
        let mut out = Vec::new();
        for contrast in [0.9, 1.2, 1.6, 2.0] {
            for (black_ev, white_ev) in [(-10.0, 6.5), (-8.0, 4.5), (-5.0, 3.5)] {
                for (toe, shoulder) in [(1.1, 1.1), (1.5, 2.5), (3.0, 1.2)] {
                    let p = CurveParams {
                        contrast,
                        black_ev,
                        white_ev,
                        toe,
                        shoulder,
                        ..CurveParams::default()
                    };
                    for axis in [Axis::Luminance, Axis::Lightness] {
                        for landing in [0.0, 0.5, 1.0] {
                            let p = CurveParams { landing, ..p };
                            out.extend(Curve::pivot(axis, &p).ok().map(|c| (p, c)));
                        }
                    }
                    out.extend(Curve::log_logistic(&p).ok().map(|c| (p, c)));
                }
            }
        }
        assert!(out.len() > 40);
        out
    }

    #[test]
    fn curves_are_monotone_and_hit_grey() {
        for (p, curve) in sweep() {
            assert!((at(&curve, 0.0) - p.grey).abs() < 1e-9);
            let mut last = -1.0;
            for i in -1600..=1600 {
                let y = at(&curve, f64::from(i) / 100.0);
                assert!((0.0..=1.0).contains(&y) && y >= last, "{curve:?} at {i}");
                last = y;
            }
        }
    }

    #[test]
    fn contrast_is_the_slope_at_grey_on_both_sides() {
        for (p, curve) in sweep() {
            let h = 1e-5;
            let slope = |a: f64, b: f64| (at(&curve, b) / at(&curve, a)).log2() / (b - a);
            assert!((slope(-h, 0.0) - p.contrast).abs() < 0.02, "{curve:?}");
            assert!((slope(0.0, h) - p.contrast).abs() < 0.02, "{curve:?}");
        }
    }

    #[test]
    fn pivot_reaches_its_end_points() {
        for (p, curve) in sweep() {
            if let Curve::Pivot { .. } = curve {
                assert!((at(&curve, p.white_ev) - 1.0).abs() < 1e-9);
                assert!((at(&curve, p.black_ev) - p.black).abs() < 1e-9);
            }
        }
    }

    #[test]
    fn a_full_landing_arrives_flat() {
        for landing in [0.0, 1.0] {
            let p = CurveParams {
                landing,
                ..CurveParams::default()
            };
            let curve = Curve::pivot(Axis::Lightness, &p).unwrap();
            let last = |ev: f64| 100.0 - lightness(at(&curve, p.white_ev - ev));
            let slope = last(0.01) / 0.01;
            assert!(
                if landing > 0.0 {
                    slope < 0.1
                } else {
                    slope > 2.0
                },
                "{slope}"
            );
        }
    }

    #[test]
    fn the_largest_landing_has_a_curve() {
        for white_ev in [3.0, 3.5, 4.0, 6.0] {
            let p = CurveParams {
                white_ev,
                ..CurveParams::default()
            };
            let landing = Curve::largest_landing(Axis::Lightness, &p);
            let p = CurveParams { landing, ..p };
            assert!(
                Curve::pivot(Axis::Lightness, &p).is_ok(),
                "{white_ev} {landing}"
            );
        }
    }

    #[test]
    fn extremes_are_defined() {
        for (_, curve) in sweep() {
            assert!(curve.apply(f64::NAN) < 1e-3);
            assert!(curve.apply(-1.0) < 1e-3);
            assert!(curve.apply(0.0) < 1e-3);
            assert!(curve.apply(f64::INFINITY) > 0.98);
        }
    }

    #[test]
    fn impossible_contrast_is_reported_with_the_minimum() {
        let p = CurveParams {
            contrast: 0.5,
            ..CurveParams::default()
        };
        let Err(CurveError::ContrastTooLow { minimum }) = Curve::pivot(Axis::Lightness, &p) else {
            panic!("a contrast of 0.5 cannot span 4.5 EV");
        };
        let retry = CurveParams {
            contrast: minimum * 1.001,
            ..p
        };
        assert!(Curve::pivot(Axis::Lightness, &retry).is_ok());
    }
}
