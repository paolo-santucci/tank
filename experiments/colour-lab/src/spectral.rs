//! Spectral reference data and simulated cameras.
//!
//! The tables come from `tools/export_reference_data.py`. Every column covers
//! 380 to 780 nm in steps of 5 nm.

use crate::math::{Mat3, Vec3, fit_matrix};

pub type Spectrum = Vec<f64>;

pub struct Table(Vec<(String, Spectrum)>);

impl Table {
    /// Parse one of the tables compiled into the program.
    fn parse(text: &str) -> Table {
        let valid = "the reference tables are generated and compiled in";
        let mut lines = text.lines();
        let names = lines.next().expect(valid).split(',').skip(1);
        let mut columns: Vec<_> = names.map(|n| (n.to_owned(), Spectrum::new())).collect();
        for line in lines {
            for (column, cell) in columns.iter_mut().zip(line.split(',').skip(1)) {
                column.1.push(cell.parse().expect(valid));
            }
        }
        Table(columns)
    }

    pub fn iter(&self) -> impl Iterator<Item = (&str, &Spectrum)> {
        self.0.iter().map(|(n, s)| (n.as_str(), s))
    }

    pub fn get(&self, name: &str) -> &Spectrum {
        let found = self.0.iter().find(|(n, _)| n == name);
        &found
            .expect("callers name columns of the compiled tables")
            .1
    }

    fn triplet(&self, names: [&str; 3]) -> [Spectrum; 3] {
        names.map(|n| self.get(n).clone())
    }
}

/// Three spectral sensitivities: an observer or a camera.
pub struct Sensor {
    pub name: &'static str,
    curves: [Spectrum; 3],
}

impl Sensor {
    /// Response to a reflectance under a light, relative to a perfect white.
    /// The observer's Y is the scale, so XYZ values have white at Y = 1.
    pub fn response(&self, light: &Spectrum, reflectance: Option<&Spectrum>) -> Vec3 {
        let integrate = |curve: &Spectrum| -> f64 {
            (0..light.len())
                .map(|i| curve[i] * light[i] * reflectance.map_or(1.0, |r| r[i]))
                .sum()
        };
        [0, 1, 2].map(|i| integrate(&self.curves[i]))
    }
}

pub struct Reference {
    pub observer: Sensor,
    pub illuminants: Table,
    /// The 24 patches of the ColorChecker: test data only.
    pub checker: Table,
    /// 190 reflectances used to characterise cameras, as in the ACES tools.
    pub training: Table,
    pub cameras: Vec<Sensor>,
}

impl Reference {
    pub fn load() -> Reference {
        let cameras = Table::parse(include_str!("../data/cameras.csv"));
        let camera = |name, columns| Sensor {
            name,
            curves: cameras.triplet(columns),
        };
        let observer = Table::parse(include_str!("../data/observer.csv"));
        Reference {
            observer: Sensor {
                name: "CIE 1931",
                curves: observer.triplet(["x", "y", "z"]),
            },
            illuminants: Table::parse(include_str!("../data/illuminants.csv")),
            checker: Table::parse(include_str!("../data/colorchecker.csv")),
            training: Table::parse(include_str!("../data/training190.csv")),
            cameras: vec![
                camera(
                    "Nikon D5100",
                    ["NikonD5100.R", "NikonD5100.G", "NikonD5100.B"],
                ),
                camera(
                    "Canon 5D Mark II",
                    ["Canon5DMarkII.R", "Canon5DMarkII.G", "Canon5DMarkII.B"],
                ),
                camera(
                    "Sigma SD Merrill",
                    ["SigmaSDMerrill.R", "SigmaSDMerrill.G", "SigmaSDMerrill.B"],
                ),
            ],
        }
    }

    /// XYZ of a patch under a light, with the white of that light at Y = 1.
    pub fn xyz(&self, light: &Spectrum, patch: &Spectrum) -> Vec3 {
        let white = self.observer.response(light, None)[1];
        self.observer
            .response(light, Some(patch))
            .map(|v| v / white)
    }

    /// XYZ to camera matrix for one light, fitted on the training patches, with
    /// the green response to white equal to 1: a DNG `ColorMatrix`.
    pub fn colour_matrix(&self, camera: &Sensor, light: &Spectrum) -> Mat3 {
        let green = camera.response(light, None)[1];
        let pairs = self.training.iter().map(|(_, patch)| {
            let response = camera.response(light, Some(patch)).map(|v| v / green);
            (self.xyz(light, patch), response)
        });
        fit_matrix(pairs).expect("190 different patches span the colour space")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spaces::{D65, chromaticity};

    #[test]
    fn integration_gives_the_d65_white_point() {
        let data = Reference::load();
        let d65 = data.illuminants.get("D65");
        let xy = chromaticity(data.observer.response(d65, None));
        assert!((xy[0] - D65[0]).abs() < 2e-4 && (xy[1] - D65[1]).abs() < 2e-4);
        assert_eq!(data.checker.iter().count(), 24);
        assert_eq!(data.training.iter().count(), 190);
    }
}
