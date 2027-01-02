//! Renderer A against renderer B, with AgX, ACES 2.0 and a per-channel curve as
//! references.

use std::fmt::Write;

use super::{Summary, percentile};
use crate::curve::{Axis, Curve, CurveParams};
use crate::math::{Vec3, scale};
use crate::perceptual::{Cam16, Polar, delta_e_2000, ipt, lab, lightness, wrap_degrees};
use crate::render::{Colour, Method, Renderer};
use crate::spaces::RgbSpace;
use crate::spectral::Reference;

/// Every renderer under test, all with the same curve where they accept one.
pub fn line_up(curve: Curve, colour: Colour, aces2: Option<&Vec<f32>>) -> Vec<Renderer> {
    let display = RgbSpace::rec709();
    let cam = Cam16::dim_surround();
    let mut out = vec![
        Renderer::new("A", Method::A(curve), colour, display),
        Renderer::new("B", Method::B(curve, cam), colour, display),
        Renderer::new("Per channel", Method::PerChannel(curve), colour, display),
        Renderer::new("AgX", Method::AgX, colour, display),
    ];
    if let Some(table) = aces2 {
        out.push(Renderer::new(
            "ACES 2.0",
            Method::Aces2(table.clone()),
            Colour::default(),
            display,
        ));
    }
    out
}

/// The default curve of the laboratory: pivot sigmoid on lightness.
pub fn default_curve() -> Curve {
    Curve::pivot(Axis::Lightness, &CurveParams::default()).expect("the default curve is valid")
}

/// Scene colours of the test, linear Rec.2020, with a white patch at 1.
struct Stimuli {
    reflective: Vec<Vec3>,
    skin: Vec<Vec3>,
    saturated: Vec<Vec3>,
}

fn stimuli(data: &Reference) -> Stimuli {
    let rec2020 = RgbSpace::rec2020();
    let d65 = data.illuminants.get("D65");
    let colour = |s| rec2020.from_xyz.apply(data.xyz(d65, s));
    let skin = ["dark skin", "light skin"].map(|n| colour(data.checker.get(n)));
    // Primaries and secondaries of Rec.709, pure and at half saturation, at Y = 0.18.
    let rec709 = RgbSpace::rec709();
    let mut saturated = Vec::new();
    for mask in 1..7u8 {
        for purity in [0.5, 0.95] {
            let rgb = [0, 1, 2].map(|i| {
                if mask >> i & 1 == 1 {
                    1.0
                } else {
                    1.0 - purity
                }
            });
            let level = 0.18 / rec709.luminance(rgb);
            saturated.push(rec709.to(&rec2020).apply(scale(rgb, level)));
        }
    }
    Stimuli {
        reflective: data.training.iter().map(|(_, s)| colour(s)).collect(),
        skin: skin.to_vec(),
        saturated,
    }
}

fn seen(renderer: &Renderer, rgb: Vec3) -> (Polar, f64) {
    let xyz = RgbSpace::rec709().to_xyz.apply(renderer.render(rgb));
    (ipt(xyz), lightness(xyz[1]))
}

/// Hue error in IPT over an exposure range, for outputs with visible chroma.
fn hue_errors(renderer: &Renderer, colours: &[Vec3], from: i32, to: i32) -> Vec<f64> {
    let rec2020 = RgbSpace::rec2020();
    let mut out = Vec::new();
    for &rgb in colours {
        let input = ipt(rec2020.to_xyz.apply(rgb));
        for half_ev in from * 2..=to * 2 {
            let (output, _) = seen(renderer, scale(rgb, (f64::from(half_ev) / 2.0).exp2()));
            if input.c > 0.05 && output.c > 0.03 {
                out.push(wrap_degrees(output.h - input.h).abs());
            }
        }
    }
    out
}

pub fn report(data: &Reference, aces2: Option<&Vec<f32>>) -> String {
    let set = stimuli(data);
    let renderers = line_up(default_curve(), Colour::default(), aces2);
    let mut out = String::from("## Tone renderers\n\n");
    let _ = writeln!(
        out,
        "### Hue drift\n\nDegrees in IPT, from -4 to +4 EV around the exposure of the patch, where the result still has colour.\n"
    );
    let _ = writeln!(
        out,
        "| Renderer | 190 reflectances, mean | 95th pct. | Skin, mean | Skin, max | Saturated, mean | Saturated, max |\n| --- | --- | --- | --- | --- | --- | --- |"
    );
    for r in &renderers {
        let reflective = hue_errors(r, &set.reflective, -4, 4);
        let skin = Summary::of(&hue_errors(r, &set.skin, -4, 4));
        let saturated = Summary::of(&hue_errors(r, &set.saturated, -4, 4));
        let _ = writeln!(
            out,
            "| {} | {:.1} | {:.1} | {:.1} | {:.1} | {:.1} | {:.1} |",
            r.name,
            Summary::of(&reflective).mean,
            percentile(&reflective, 0.95),
            skin.mean,
            skin.max,
            saturated.mean,
            saturated.max
        );
    }

    let _ = writeln!(
        out,
        "\n### Saturation through the exposure range\n\nMedian IPT saturation (chroma over intensity) of the result, as a percentage of the scene's, on the reflectances with visible colour.\n"
    );
    let stops = [-4, -3, -2, -1, 0, 1, 2, 3, 4];
    let header: Vec<String> = stops.iter().map(|s| format!("{s:+} EV")).collect();
    let _ = writeln!(out, "| Renderer | {} |", header.join(" | "));
    let _ = writeln!(out, "| --- |{}", " --- |".repeat(stops.len()));
    for r in &renderers {
        let cells: Vec<String> = stops
            .iter()
            .map(|&ev| format!("{:.0}%", median_saturation(r, &set, f64::from(ev))))
            .collect();
        let _ = writeln!(out, "| {} | {} |", r.name, cells.join(" | "));
    }

    let _ = writeln!(
        out,
        "\n### Gradients\n\nExposure sweeps of every reflectance and saturated colour, from -8 to +8 EV in steps of 1/16 EV. A reversal is a fall in L* above 0.05 while exposure rises. Roughness is the largest change of slope between two steps, in L* and in IPT chroma x 100.\n"
    );
    let _ = writeln!(
        out,
        "| Renderer | Reversals | Largest fall | Roughness of L* | Roughness of chroma |\n| --- | --- | --- | --- | --- |"
    );
    for r in &renderers {
        let g = gradients(r, set.reflective.iter().chain(&set.saturated), 128);
        let _ = writeln!(
            out,
            "| {} | {} | {:.2} | {:.2} | {:.2} |",
            r.name, g.reversals, g.largest_fall, g.lightness_bend, g.chroma_bend
        );
    }
    write_limit_sweep(&mut out, &set);

    let _ = writeln!(
        out,
        "\n### Distance between A and B\n\nΔE2000 between the two results on the same colour.\n"
    );
    let _ = writeln!(
        out,
        "| Colours | mean | 95th percentile | max |\n| --- | --- | --- | --- |"
    );
    let rec709 = RgbSpace::rec709();
    for (name, colours) in [
        ("190 reflectances, -3 to +3 EV", &set.reflective),
        ("Saturated, -3 to +3 EV", &set.saturated),
    ] {
        let mut differences = Vec::new();
        for &rgb in colours {
            for ev in -3..=3 {
                let scene = scale(rgb, f64::from(ev).exp2());
                let [a, b] = [0, 1].map(|i| lab(rec709.to_xyz.apply(renderers[i].render(scene))));
                differences.push(delta_e_2000(a, b));
            }
        }
        let s = Summary::of(&differences);
        let _ = writeln!(
            out,
            "| {name} | {:.2} | {:.2} | {:.2} |",
            s.mean,
            percentile(&differences, 0.95),
            s.max
        );
    }
    out
}

/// Median IPT saturation of the result over that of the scene, in percent.
fn median_saturation(renderer: &Renderer, set: &Stimuli, ev: f64) -> f64 {
    let rec2020 = RgbSpace::rec2020();
    let ratios: Vec<f64> = set
        .reflective
        .iter()
        .filter_map(|&rgb| {
            let input = ipt(rec2020.to_xyz.apply(rgb));
            let (output, _) = seen(renderer, scale(rgb, ev.exp2()));
            let ratio = (output.c / output.l) / (input.c / input.l);
            (input.c > 0.05 && output.l > 1e-3).then_some(100.0 * ratio)
        })
        .collect();
    percentile(&ratios, 0.5)
}

/// The price of a smooth path to white: chroma lost in the midtones.
fn write_limit_sweep(out: &mut String, set: &Stimuli) {
    let _ = writeln!(
        out,
        "\n### Strength of the gamut limit\n\nRoughness of chroma up to +4 EV against median saturation kept at 0 and +2 EV. Power is the exponent of the soft limit; fade is how far chroma follows the compression of the highlights.\n"
    );
    let _ = writeln!(
        out,
        "| Renderer | Power | Fade | Roughness of chroma | Saturation at 0 EV | at +2 EV |\n| --- | --- | --- | --- | --- | --- |"
    );
    for (limit_power, highlight_fade) in [
        (8.0, 0.0),
        (4.0, 0.0),
        (4.0, 0.3),
        (4.0, 0.6),
        (4.0, 1.0),
        (2.0, 0.0),
    ] {
        let colour = Colour {
            limit_power,
            highlight_fade,
            ..Colour::default()
        };
        for r in &line_up(default_curve(), colour, None)[..2] {
            let g = gradients(r, set.reflective.iter().chain(&set.saturated), 64);
            let _ = writeln!(
                out,
                "| {} | {limit_power} | {highlight_fade} | {:.2} | {:.0}% | {:.0}% |",
                r.name,
                g.chroma_bend,
                median_saturation(r, set, 0.0),
                median_saturation(r, set, 2.0)
            );
        }
    }
}

#[derive(Default)]
struct Gradients {
    reversals: usize,
    largest_fall: f64,
    lightness_bend: f64,
    chroma_bend: f64,
}

/// Measure exposure sweeps from -8 EV to `last` sixteenths of an EV.
fn gradients<'a>(
    renderer: &Renderer,
    colours: impl Iterator<Item = &'a Vec3>,
    last: i32,
) -> Gradients {
    let mut g = Gradients::default();
    for &rgb in colours {
        let sweep: Vec<(f64, f64)> = (-128..=last)
            .map(|i| {
                let (p, l) = seen(renderer, scale(rgb, (f64::from(i) / 16.0).exp2()));
                (l, 100.0 * p.c)
            })
            .collect();
        for w in sweep.windows(2) {
            let fall = w[0].0 - w[1].0;
            g.reversals += usize::from(fall > 0.05);
            g.largest_fall = g.largest_fall.max(fall);
        }
        for w in sweep.windows(3) {
            let bend = |a: f64, b: f64, c: f64| (c - 2.0 * b + a).abs();
            g.lightness_bend = g.lightness_bend.max(bend(w[0].0, w[1].0, w[2].0));
            g.chroma_bend = g.chroma_bend.max(bend(w[0].1, w[1].1, w[2].1));
        }
    }
    g
}
