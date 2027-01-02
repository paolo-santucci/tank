//! Curve axis: should the tone curve draw luminance Y or lightness L*?

use std::fmt::Write;

use crate::curve::{Axis, Curve, CurveError, CurveParams};
use crate::perceptual::lightness;

/// The candidates of the comparison, with their report names.
pub fn candidates(p: &CurveParams) -> [(&'static str, Result<Curve, CurveError>); 3] {
    [
        ("pivot sigmoid on L*", Curve::pivot(Axis::Lightness, p)),
        ("pivot sigmoid on Y", Curve::pivot(Axis::Luminance, p)),
        ("log-logistic on Y", Curve::log_logistic(p)),
    ]
}

fn l_at(curve: &Curve, ev: f64) -> f64 {
    lightness(curve.apply(0.18 * ev.exp2()))
}

pub fn report() -> String {
    let mut out = String::from("## Curve axis\n\n");
    let _ = writeln!(
        out,
        "Smallest contrast at grey that lets the pivot sigmoid reach white, with black at -8 EV.\n"
    );
    let _ = writeln!(out, "| White point | on L* | on Y |\n| --- | --- | --- |");
    for white_ev in [3.0, 4.0, 4.5, 5.0, 6.0, 7.0] {
        let minimum = |axis| {
            let p = CurveParams {
                white_ev,
                contrast: 0.01,
                ..CurveParams::default()
            };
            match Curve::pivot(axis, &p) {
                Err(CurveError::ContrastTooLow { minimum }) => minimum,
                _ => f64::NAN,
            }
        };
        let (l, y) = (minimum(Axis::Lightness), minimum(Axis::Luminance));
        let _ = writeln!(out, "| +{white_ev} EV | {l:.2} | {y:.2} |");
    }

    // White at +6 EV: the first round value where every candidate exists.
    let p = CurveParams {
        white_ev: 6.0,
        ..CurveParams::default()
    };
    let curves: Vec<(&str, Curve)> = candidates(&p)
        .into_iter()
        .filter_map(|(name, curve)| Some((name, curve.ok()?)))
        .collect();
    let _ = writeln!(
        out,
        "\nOutput L* for the same settings: contrast {}, black {} EV, white +{} EV.\n",
        p.contrast, p.black_ev, p.white_ev
    );
    let steps = [-8, -6, -5, -4, -3, -2, -1, 0, 1, 2, 3, 4, 5, 6];
    let header: Vec<String> = steps.iter().map(|ev| format!("{ev:+}")).collect();
    let _ = writeln!(out, "| EV | {} |", header.join(" | "));
    let _ = writeln!(out, "| --- |{}", " --- |".repeat(steps.len()));
    for (name, curve) in &curves {
        let row: Vec<String> = steps
            .iter()
            .map(|&ev| format!("{:.1}", l_at(curve, f64::from(ev))))
            .collect();
        let _ = writeln!(out, "| {name} | {} |", row.join(" | "));
    }

    let _ = writeln!(
        out,
        "\nLocal contrast in L* per EV. A steady value separates tones evenly.\n"
    );
    let _ = writeln!(
        out,
        "| Curve | at grey | largest | where | at -4 EV | at +3 EV | at +5 EV |\n| --- | --- | --- | --- | --- | --- | --- |"
    );
    for (name, curve) in &curves {
        let slope = |ev: f64| (l_at(curve, ev + 0.01) - l_at(curve, ev - 0.01)) / 0.02;
        let peak = (-800..=600)
            .map(|i| f64::from(i) / 100.0)
            .max_by(|a, b| slope(*a).total_cmp(&slope(*b)))
            .unwrap_or(0.0);
        let _ = writeln!(
            out,
            "| {name} | {:.1} | {:.1} | {peak:+.1} EV | {:.1} | {:.1} | {:.1} |",
            slope(0.0),
            slope(peak),
            slope(-4.0),
            slope(3.0),
            slope(5.0)
        );
    }
    out
}
