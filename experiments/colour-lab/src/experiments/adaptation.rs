//! Chromatic adaptation without a DCP: CAT16, the DNG method or plain sensor
//! multipliers?
//!
//! Simulated cameras photograph the ColorChecker under many lights. The goal is the
//! colour the same patches have under D65. This is a colorimetric stand-in for
//! "the photograph looks right", not a visual judgement.

use std::fmt::Write;

use super::Summary;
use crate::dcp::{dng_matrix, neutral_to_xy};
use crate::math::{Mat3, Vec3, scale};
use crate::perceptual::{delta_e_2000, lab};
use crate::spaces::{BRADFORD, CAT16, D50, D65, adaptation, chromaticity, mccamy_cct, white_xyz};
use crate::spectral::{Reference, Sensor};

/// XYZ to camera matrices of one camera for Illuminant A and D65.
struct Calibration {
    warm: Mat3,
    cool: Mat3,
}

impl Calibration {
    /// Interpolated in reciprocal temperature, as the DNG specification asks.
    fn at(&self, kelvin: f64) -> Mat3 {
        let t = (1.0 / kelvin - 1.0 / 2856.0) / (1.0 / 6504.0 - 1.0 / 2856.0);
        self.warm.lerp(&self.cool, t.clamp(0.0, 1.0))
    }
}

const METHODS: [&str; 5] = [
    "Sensor multipliers",
    "DNG (Bradford)",
    "CAT16, matrices interpolated",
    "CAT16, D65 matrix only",
    "XYZ scaling",
];

/// Camera to XYZ D65 matrices of every method, in the order of [`METHODS`].
fn matrices(calibration: &Calibration, neutral: Vec3) -> Option<[Mat3; 5]> {
    let d65 = white_xyz(D65);
    let balance = Mat3::diagonal(neutral.map(|v| 1.0 / v));
    let response = calibration.cool.apply(d65);
    let balanced = calibration
        .cool
        .inverse()?
        .then_after(&Mat3::diagonal(response));

    let white = neutral_to_xy(neutral, |k| calibration.at(k))?;
    let colour = calibration.at(mccamy_cct(white));
    let adapted = |cone: &Mat3, colour: &Mat3, white: Vec3| {
        Some(adaptation(cone, white, d65).then_after(&colour.inverse()?))
    };
    let fixed_white = calibration.cool.inverse()?.apply(neutral);
    let fixed_white = scale(fixed_white, 1.0 / fixed_white[1]);
    Some([
        balanced.then_after(&balance),
        adaptation(&BRADFORD, white_xyz(D50), d65).then_after(&dng_matrix(&colour, white)?),
        adapted(&CAT16, &colour, white_xyz(white))?,
        adapted(&CAT16, &calibration.cool, fixed_white)?,
        adapted(&Mat3::IDENTITY, &colour, white_xyz(white))?,
    ])
}

/// ΔE2000 of every patch for every method, for one camera and one light.
fn errors(
    data: &Reference,
    camera: &Sensor,
    calibration: &Calibration,
    light: &str,
) -> Option<[Vec<f64>; 5]> {
    let spectrum = data.illuminants.get(light);
    let d65 = data.illuminants.get("D65");
    let neutral = camera.response(spectrum, None);
    let neutral = scale(neutral, 1.0 / neutral[1]);
    let exposure = 1.0 / camera.response(spectrum, None)[1];
    Some(matrices(calibration, neutral)?.map(|matrix| {
        // Every method maps the perfect white to Y = 1, so exposure is comparable.
        let gain = 1.0 / matrix.apply(neutral)[1];
        data.checker
            .iter()
            .map(|(_, patch)| {
                let rgb = scale(camera.response(spectrum, Some(patch)), exposure * gain);
                delta_e_2000(lab(matrix.apply(rgb)), lab(data.xyz(d65, patch)))
            })
            .collect()
    }))
}

pub fn report(data: &Reference) -> String {
    let groups: [(&str, &[&str]); 4] = [
        (
            "Daylight (D50, D55, D65, D75)",
            &["D50", "D55", "D65", "D75"],
        ),
        ("Tungsten (A)", &["A"]),
        (
            "LED (7 CIE types)",
            &[
                "LED-B1", "LED-B3", "LED-B5", "LED-BH1", "LED-RGB1", "LED-V1", "LED-V2",
            ],
        ),
        ("Fluorescent (FL2, FL11)", &["FL2", "FL11"]),
    ];
    let calibrations: Vec<Calibration> = data
        .cameras
        .iter()
        .map(|camera| Calibration {
            warm: data.colour_matrix(camera, data.illuminants.get("A")),
            cool: data.colour_matrix(camera, data.illuminants.get("D65")),
        })
        .collect();

    let mut out = String::from(
        "## Chromatic adaptation without a DCP\n\nΔE2000 on the 24 ColorChecker patches, mean and largest.\n\n",
    );
    let _ = writeln!(out, "| Camera | Light | {} |", METHODS.join(" | "));
    let _ = writeln!(out, "| --- | --- |{}", " --- |".repeat(METHODS.len()));
    for (camera, calibration) in data.cameras.iter().zip(&calibrations) {
        for (group, lights) in groups {
            let mut all: [Vec<f64>; 5] = Default::default();
            for light in lights {
                let measured = errors(data, camera, calibration, light)
                    .expect("fitted camera matrices are invertible");
                for (total, part) in all.iter_mut().zip(measured) {
                    total.extend(part);
                }
            }
            let cells: Vec<String> = all
                .iter()
                .map(|v| Summary::of(v))
                .map(|s| format!("{:.2} / {:.1}", s.mean, s.max))
                .collect();
            let _ = writeln!(out, "| {} | {group} | {} |", camera.name, cells.join(" | "));
        }
    }
    let _ = writeln!(
        out,
        "\nDetected colour temperature against the true light.\n"
    );
    let names: Vec<&str> = data.cameras.iter().map(|c| c.name).collect();
    let _ = writeln!(out, "| Light | True | {} |", names.join(" | "));
    let _ = writeln!(out, "| --- | --- |{}", " --- |".repeat(names.len()));
    for light in ["D65", "D50", "A", "LED-B1", "LED-B3", "LED-RGB1", "LED-V2"] {
        let spectrum = data.illuminants.get(light);
        let truth = mccamy_cct(chromaticity(data.observer.response(spectrum, None)));
        let detected: Vec<String> = data
            .cameras
            .iter()
            .zip(&calibrations)
            .map(|(camera, calibration)| {
                let neutral = camera.response(spectrum, None);
                neutral_to_xy(neutral, |k| calibration.at(k))
                    .map_or("none".into(), |xy| format!("{:.0} K", mccamy_cct(xy)))
            })
            .collect();
        let _ = writeln!(out, "| {light} | {truth:.0} K | {} |", detected.join(" | "));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_method_keeps_neutral_neutral() {
        let data = Reference::load();
        let d65 = white_xyz(D65);
        for camera in &data.cameras {
            let calibration = Calibration {
                warm: data.colour_matrix(camera, data.illuminants.get("A")),
                cool: data.colour_matrix(camera, data.illuminants.get("D65")),
            };
            for light in ["A", "D50", "LED-B1", "FL11"] {
                let neutral = camera.response(data.illuminants.get(light), None);
                for (matrix, name) in matrices(&calibration, neutral).unwrap().iter().zip(METHODS) {
                    let xyz = matrix.apply(neutral);
                    let error = delta_e_2000(lab(scale(xyz, 1.0 / xyz[1])), lab(d65));
                    assert!(error < 0.01, "{name}, {light}: {error}");
                }
            }
        }
    }
}
