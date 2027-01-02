//! Linear RGB spaces and chromatic adaptation.
//!
//! The hub is CIE XYZ (2° observer) relative to a white of Y = 1 under D65.
//! Spaces with another white reach it through a linear Bradford adaptation.

use crate::math::{Mat3, Vec3};

pub type Xy = [f64; 2];

pub const D65: Xy = [0.3127, 0.3290];
pub const D50: Xy = [0.3457, 0.3585];

/// Linear Bradford cone matrix, the one the DNG specification asks for.
pub const BRADFORD: Mat3 = Mat3([
    [0.8951, 0.2664, -0.1614],
    [-0.7502, 1.7135, 0.0367],
    [0.0389, -0.0685, 1.0296],
]);

/// Cone matrix of CAT16 (Li et al. 2017, CAM16).
pub const CAT16: Mat3 = Mat3([
    [0.401288, 0.650173, -0.051461],
    [-0.250268, 1.204414, 0.045854],
    [-0.002079, 0.048952, 0.953127],
]);

/// XYZ of a chromaticity at Y = 1.
pub fn white_xyz(xy: Xy) -> Vec3 {
    [xy[0] / xy[1], 1.0, (1.0 - xy[0] - xy[1]) / xy[1]]
}

pub fn chromaticity(xyz: Vec3) -> Xy {
    let sum = xyz[0] + xyz[1] + xyz[2];
    [xyz[0] / sum, xyz[1] / sum]
}

/// Full von Kries adaptation in the given cone space, from one white to another.
pub fn adaptation(cone: &Mat3, from: Vec3, to: Vec3) -> Mat3 {
    let (a, b) = (cone.apply(from), cone.apply(to));
    let gains = Mat3::diagonal([b[0] / a[0], b[1] / a[1], b[2] / a[2]]);
    let back = cone
        .inverse()
        .expect("the published cone matrices are invertible");
    back.then_after(&gains).then_after(cone)
}

/// A linear RGB space, with both directions to XYZ D65 already computed.
#[derive(Clone, Copy, Debug)]
pub struct RgbSpace {
    pub name: &'static str,
    pub to_xyz: Mat3,
    pub from_xyz: Mat3,
}

impl RgbSpace {
    fn new(name: &'static str, primaries: [Xy; 3], white: Xy) -> RgbSpace {
        let p = primaries.map(white_xyz);
        let columns = Mat3([
            [p[0][0], p[1][0], p[2][0]],
            [p[0][1], p[1][1], p[2][1]],
            [p[0][2], p[1][2], p[2][2]],
        ]);
        let valid = "published primaries form a triangle";
        let gains = columns.inverse().expect(valid).apply(white_xyz(white));
        let native = columns.then_after(&Mat3::diagonal(gains));
        let to_xyz = adaptation(&BRADFORD, white_xyz(white), white_xyz(D65)).then_after(&native);
        RgbSpace {
            name,
            to_xyz,
            from_xyz: to_xyz.inverse().expect(valid),
        }
    }

    pub fn rec709() -> RgbSpace {
        Self::new("Rec.709", [[0.64, 0.33], [0.30, 0.60], [0.15, 0.06]], D65)
    }

    pub fn rec2020() -> RgbSpace {
        Self::new(
            "Rec.2020",
            [[0.708, 0.292], [0.170, 0.797], [0.131, 0.046]],
            D65,
        )
    }

    /// ACEScg: AP1 primaries with the ACES white point.
    pub fn acescg() -> RgbSpace {
        Self::new(
            "ACEScg",
            [[0.713, 0.293], [0.165, 0.830], [0.128, 0.044]],
            [0.32168, 0.33767],
        )
    }

    /// ProPhoto RGB (ROMM), the space in which DCP tables work.
    pub fn prophoto() -> RgbSpace {
        Self::new(
            "ProPhoto",
            [
                [0.734699, 0.265301],
                [0.159597, 0.840403],
                [0.036598, 0.000105],
            ],
            D50,
        )
    }

    pub fn luminance(&self, rgb: Vec3) -> f64 {
        let y = self.to_xyz.0[1];
        y[0] * rgb[0] + y[1] * rgb[1] + y[2] * rgb[2]
    }

    /// Matrix from this space to another one.
    pub fn to(&self, other: &RgbSpace) -> Mat3 {
        other.from_xyz.then_after(&self.to_xyz)
    }
}

/// Correlated colour temperature by McCamy's cubic (1992).
///
/// Accurate to a few kelvin near the black-body locus between 2850 and 6500 K.
/// The DNG SDK uses Robertson's table instead; this only drives the weight
/// between two calibration matrices, which is insensitive to that difference.
pub fn mccamy_cct(xy: Xy) -> f64 {
    let n = (xy[0] - 0.3320) / (0.1858 - xy[1]);
    ((449.0 * n + 3525.0) * n + 6823.3) * n + 5520.33
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn white_maps_to_white_in_every_space() {
        for space in [
            RgbSpace::rec709(),
            RgbSpace::rec2020(),
            RgbSpace::acescg(),
            RgbSpace::prophoto(),
        ] {
            let white = space.to_xyz.apply([1.0; 3]);
            let expected = white_xyz(D65);
            for i in 0..3 {
                assert!((white[i] - expected[i]).abs() < 1e-9, "{}", space.name);
            }
        }
    }

    #[test]
    fn rec709_matches_the_published_matrix() {
        let m = RgbSpace::rec709().to_xyz.0;
        assert!((m[0][0] - 0.4124).abs() < 1e-4);
        assert!((m[1][1] - 0.7152).abs() < 1e-4);
        assert!((m[2][2] - 0.9505).abs() < 1e-4);
    }

    #[test]
    fn mccamy_is_right_on_known_whites() {
        assert!((mccamy_cct(D65) - 6504.0).abs() < 10.0);
        assert!((mccamy_cct([0.44757, 0.40745]) - 2856.0).abs() < 10.0);
    }
}
