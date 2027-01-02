//! Working space: linear Rec.2020 or ACEScg?

use std::fmt::Write;

use super::{Summary, percentile};
use crate::curve::{Axis, Curve, CurveParams};
use crate::math::{Mat3, Vec3};
use crate::perceptual::{delta_e_2000, ipt, lab, wrap_degrees};
use crate::render::lift_negatives;
use crate::spaces::{CAT16, D65, RgbSpace, adaptation, chromaticity, white_xyz};
use crate::spectral::Reference;

/// E-M1 Mark III, XYZ to camera under D65, from Rawler 0.9.0 (LGPL-2.1).
pub const EM1_MARK_III_D65: Mat3 = Mat3([
    [1.1896, -0.511, -0.1076],
    [-0.3181, 1.1378, 0.2048],
    [-0.0519, 0.1224, 0.5166],
]);

/// Camera RGB, already white balanced, to XYZ D65 with a neutral kept neutral.
pub fn balanced_to_xyz(colour: &Mat3) -> Option<Mat3> {
    let neutral = colour.apply(white_xyz(D65));
    Some(colour.inverse()?.then_after(&Mat3::diagonal(neutral)))
}

struct Negatives {
    /// Share of colours with a negative component.
    share: f64,
    /// Median of the most negative component relative to luminance, among those.
    depth: f64,
    /// Colour change caused by the lift to zero.
    change: Summary,
}

fn negatives(space: &RgbSpace, colours: &[Vec3]) -> Negatives {
    let mut depth = Vec::new();
    let mut change = Vec::new();
    for &xyz in colours {
        let rgb = space.from_xyz.apply(xyz);
        let lowest = rgb.iter().copied().fold(f64::INFINITY, f64::min);
        if lowest < -1e-6 {
            depth.push(-lowest / xyz[1]);
        }
        let lifted = space.to_xyz.apply(lift_negatives(space, rgb));
        change.push(delta_e_2000(lab(xyz), lab(lifted)));
    }
    Negatives {
        share: 100.0 * depth.len() as f64 / colours.len() as f64,
        depth: if depth.is_empty() {
            0.0
        } else {
            percentile(&depth, 0.5)
        },
        change: Summary::of(&change),
    }
}

/// A regular grid of the balanced camera cube, without black.
fn camera_grid() -> Vec<Vec3> {
    let steps = || (0..=16).map(|i| f64::from(i) / 16.0);
    let mut out = Vec::new();
    for r in steps() {
        for g in steps() {
            out.extend(steps().map(|b| [r, g, b]));
        }
    }
    out.retain(|v| v.iter().sum::<f64>() > 0.1);
    out
}

/// Negative components of a photograph in both spaces, on pixels above -6 EV: below,
/// noise alone makes them.
pub fn photograph(pixels: &[Vec3]) -> String {
    let rec2020 = RgbSpace::rec2020();
    let colours: Vec<Vec3> = pixels
        .iter()
        .map(|rgb| rec2020.to_xyz.apply(*rgb))
        .filter(|xyz| xyz[1] > 0.18 / 64.0)
        .collect();
    if colours.is_empty() {
        return "no pixel above -6 EV".into();
    }
    let cells = [rec2020, RgbSpace::acescg()].map(|space| {
        let n = negatives(&space, &colours);
        format!(
            "{} {:.2}% of pixels (ΔE2000 of the lift to zero: {:.1} at most)",
            space.name, n.share, n.change.max
        )
    });
    format!("negative: {}", cells.join(", "))
}

pub fn report(data: &Reference) -> String {
    let d65 = data.illuminants.get("D65");
    let patches: Vec<Vec3> = data
        .training
        .iter()
        .chain(data.checker.iter())
        .map(|(_, s)| data.xyz(d65, s))
        .collect();
    let locus: Vec<Vec3> = (430..=660)
        .step_by(5)
        .map(|nm| {
            let mut line = vec![0.0; d65.len()];
            line[(nm - 380) / 5] = 1.0;
            let xyz = data.observer.response(&line, None);
            xyz.map(|v| 0.2 * v / xyz[1])
        })
        .collect();
    let camera = balanced_to_xyz(&EM1_MARK_III_D65).expect("the published matrix is invertible");
    let grid: Vec<Vec3> = camera_grid()
        .into_iter()
        .map(|rgb| camera.apply(rgb))
        .filter(|xyz| xyz[1] > 0.0)
        .collect();
    let spaces = [RgbSpace::rec2020(), RgbSpace::acescg()];

    let mut out = String::from("## Working space\n\n### Negative values\n\n");
    let _ = writeln!(
        out,
        "| Colours | Space | with a negative | median depth / Y | mean ΔE2000 of the lift | max |\n| --- | --- | --- | --- | --- | --- |"
    );
    for (name, set) in [
        ("214 reflectances, D65", &patches),
        ("Spectral lines, 430-660 nm", &locus),
        ("E-M1 Mark III matrix, whole RGB cube", &grid),
    ] {
        for space in &spaces {
            let n = negatives(space, set);
            let _ = writeln!(
                out,
                "| {name} | {} | {:.1}% | {:.3} | {:.2} | {:.2} |",
                space.name, n.share, n.depth, n.change.mean, n.change.max
            );
        }
    }

    let _ = writeln!(
        out,
        "\n### Hue error of operations done channel by channel\n\nHue in IPT, on the 190 training reflectances with IPT chroma above 0.05.\n"
    );
    let _ = writeln!(
        out,
        "| Operation | Space | mean | 95th percentile | max |\n| --- | --- | --- | --- | --- |"
    );
    let curve =
        Curve::pivot(Axis::Lightness, &CurveParams::default()).expect("the default curve is valid");
    let warm_white = white_xyz(chromaticity(
        data.observer.response(data.illuminants.get("A"), None),
    ));
    for space in &spaces {
        // A per-channel curve changes hue by itself: the reference is the input.
        let curved = hue_errors(&patches, |xyz| {
            let rgb = lift_negatives(space, space.from_xyz.apply(xyz));
            (xyz, space.to_xyz.apply(rgb.map(|v| curve.apply(v))))
        });
        write_hue_row(&mut out, "Tone curve per channel", space, &curved);
    }
    let to_warm = adaptation(&CAT16, white_xyz(D65), warm_white);
    for space in &spaces {
        // Gains on working RGB instead of an adaptation: the reference is CAT16.
        let white = space.from_xyz.apply(warm_white);
        let gains = Mat3::diagonal(white);
        let gained = hue_errors(&patches, |xyz| {
            let rgb = gains.apply(space.from_xyz.apply(xyz));
            (to_warm.apply(xyz), space.to_xyz.apply(rgb))
        });
        write_hue_row(
            &mut out,
            "Warming by RGB gains, against CAT16",
            space,
            &gained,
        );
    }
    out
}

fn hue_errors(patches: &[Vec3], f: impl Fn(Vec3) -> (Vec3, Vec3)) -> Vec<f64> {
    patches
        .iter()
        .filter(|xyz| ipt(**xyz).c > 0.05)
        .map(|&xyz| {
            let (reference, result) = f(xyz);
            wrap_degrees(ipt(result).h - ipt(reference).h).abs()
        })
        .collect()
}

fn write_hue_row(out: &mut String, operation: &str, space: &RgbSpace, errors: &[f64]) {
    let s = Summary::of(errors);
    let _ = writeln!(
        out,
        "| {operation} | {} | {:.2}° | {:.2}° | {:.2}° |",
        space.name,
        s.mean,
        percentile(errors, 0.95),
        s.max
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn balanced_camera_white_is_d65() {
        let white = balanced_to_xyz(&EM1_MARK_III_D65).unwrap().apply([1.0; 3]);
        let expected = white_xyz(D65);
        for i in 0..3 {
            assert!((white[i] - expected[i]).abs() < 1e-9);
        }
    }
}
