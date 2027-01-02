//! Camera profiles: does the colour of a LookTable survive when the profile's
//! tone curve is replaced?

use std::fmt::Write;

use super::{Summary, percentile};
use crate::dcp::{Profile, colour_stages};
use crate::math::{Vec3, scale};
use crate::perceptual::{Polar, oklab, wrap_degrees};
use crate::spaces::{D65, RgbSpace};
use crate::spectral::Reference;

/// How a LookTable acts, measured without and with the curve of its profile.
pub struct Separation {
    /// Hue shift and chroma change of the LookTable alone.
    pub look_hue: Summary,
    pub look_chroma: Summary,
    /// Part of the two effects that changes when the curve follows.
    pub hue_interaction: f64,
    pub chroma_interaction: f64,
    /// Median signed saturation change, in percent, of the LookTable alone and of the
    /// LookTable followed by the curve: a table may exist to cancel the curve.
    pub look_signed: f64,
    pub both_signed: f64,
    /// What the curve alone does to chroma beyond a pure lightness change.
    pub curve_chroma: f64,
    pub curve_hue: f64,
}

/// Saturation in Oklab: chroma over lightness, which a pure exposure change keeps.
fn saturation(p: Polar) -> f64 {
    p.c / p.l
}

/// Measure a profile on the colours of the reference reflectances.
///
/// The camera input is synthesised so that the profile's own matrices give the
/// true colour. That isolates the tables and the curve from the matrices.
pub fn separation(data: &Reference, profile: &Profile, white: Vec3) -> Option<Separation> {
    let curve = profile.curve.as_ref()?;
    let look = profile.look.as_ref()?;
    let conversion = profile.conversion(white)?;
    let to_camera = conversion.matrix.inverse()?;
    let prophoto = RgbSpace::prophoto();
    let light = data.illuminants.get("D65");
    let seen = |rgb: Vec3| oklab(prophoto.to_xyz.apply(rgb));

    let (mut look_hue, mut look_chroma) = (Vec::new(), Vec::new());
    let (mut hue_gap, mut chroma_gap) = (Vec::new(), Vec::new());
    let (mut look_signed, mut both_signed) = (Vec::new(), Vec::new());
    let (mut curve_chroma, mut curve_hue) = (Vec::new(), Vec::new());
    for (_, patch) in data.training.iter().chain(data.checker.iter()) {
        for ev in [-3.0f64, -1.5, 0.0] {
            let truth = prophoto.from_xyz.apply(data.xyz(light, patch));
            let camera = to_camera.apply(scale(truth.map(|v| v.max(0.0)), ev.exp2()));
            let plain = colour_stages(&conversion, None, camera, 1.0);
            let looked = colour_stages(&conversion, Some(look), camera, 1.0);
            let (p, l) = (seen(plain), seen(looked));
            let (pc, lc) = (seen(curve.apply(plain)), seen(curve.apply(looked)));
            if p.c < 0.03 || saturation(pc) < 0.02 || l.c < 0.01 {
                continue;
            }
            let (hue, hue_after) = (wrap_degrees(l.h - p.h), wrap_degrees(lc.h - pc.h));
            let ratio = |a: Polar, b: Polar| 100.0 * (saturation(a) / saturation(b)).ln();
            let (chroma, chroma_after) = (ratio(l, p), ratio(lc, pc));
            look_hue.push(hue.abs());
            look_chroma.push(chroma.abs());
            hue_gap.push((hue_after - hue).abs());
            chroma_gap.push((chroma_after - chroma).abs());
            look_signed.push(chroma);
            both_signed.push(ratio(lc, p));
            curve_chroma.push(ratio(pc, p));
            curve_hue.push(wrap_degrees(pc.h - p.h).abs());
        }
    }
    Some(Separation {
        look_hue: Summary::of(&look_hue),
        look_chroma: Summary::of(&look_chroma),
        hue_interaction: percentile(&hue_gap, 0.95),
        chroma_interaction: percentile(&chroma_gap, 0.95),
        look_signed: percentile(&look_signed, 0.5),
        both_signed: percentile(&both_signed, 0.5),
        curve_chroma: percentile(&curve_chroma, 0.5),
        curve_hue: percentile(&curve_hue, 0.95),
    })
}

pub fn report(data: &Reference, profiles: &[(String, Profile)]) -> String {
    let mut out = String::from("## LookTable and tone curve\n\n");
    let _ = writeln!(
        out,
        "| Profile | V steps | Look: hue mean / max | Look: saturation mean / max | Interaction 95%: hue | Interaction 95%: saturation | Saturation, median: look alone | curve alone | look and curve | Curve alone: hue 95% |\n| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |"
    );
    for (name, profile) in profiles {
        let measured = separation(data, profile, profile.neutral_for(D65));
        let (Some(s), Some(look)) = (measured, &profile.look) else {
            let _ = writeln!(
                out,
                "| {name} | no LookTable with a curve | | | | | | | | |"
            );
            continue;
        };
        let _ = writeln!(
            out,
            "| {name} | {} | {:.1}° / {:.1}° | {:.0}% / {:.0}% | {:.1}° | {:.0}% | {:+.0}% | {:+.0}% | {:+.0}% | {:.1}° |",
            look.value_divisions(),
            s.look_hue.mean,
            s.look_hue.max,
            s.look_chroma.mean,
            s.look_chroma.max,
            s.hue_interaction,
            s.chroma_interaction,
            s.look_signed,
            s.curve_chroma,
            s.both_signed,
            s.curve_hue
        );
    }
    out
}
