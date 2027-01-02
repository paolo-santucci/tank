//! Perceptual spaces: CIELAB and ΔE2000, IPT, Oklab and CAM16 JMh.
//!
//! Renderer B works in CAM16, so hue is judged in IPT, a space fitted to hue
//! data and used by neither renderer. All inputs are XYZ D65 with white at Y = 1.

use crate::math::{Mat3, Vec3};
use crate::spaces::{CAT16, D65, white_xyz};

const LAB_EPSILON: f64 = 216.0 / 24389.0;
const LAB_KAPPA: f64 = 24389.0 / 27.0;

/// CIE L* of a relative luminance, from 0 to 100 for Y from 0 to 1.
pub fn lightness(y: f64) -> f64 {
    if y > LAB_EPSILON {
        116.0 * y.cbrt() - 16.0
    } else {
        LAB_KAPPA * y
    }
}

/// Inverse of [`lightness`].
pub fn luminance_from_lightness(l: f64) -> f64 {
    if l > LAB_KAPPA * LAB_EPSILON {
        ((l + 16.0) / 116.0).powi(3)
    } else {
        l / LAB_KAPPA
    }
}

/// CIELAB relative to D65.
pub fn lab(xyz: Vec3) -> Vec3 {
    let w = white_xyz(D65);
    let f = |t: f64| (lightness(t) + 16.0) / 116.0;
    let (x, y, z) = (f(xyz[0] / w[0]), f(xyz[1]), f(xyz[2] / w[2]));
    [116.0 * y - 16.0, 500.0 * (x - y), 200.0 * (y - z)]
}

/// CIEDE2000 colour difference, after Sharma, Wu and Dalal (2005).
pub fn delta_e_2000(a: Vec3, b: Vec3) -> f64 {
    let rad = std::f64::consts::PI / 180.0;
    let mean_c = (a[1].hypot(a[2]) + b[1].hypot(b[2])) / 2.0;
    let g = 0.5 * (1.0 - (mean_c.powi(7) / (mean_c.powi(7) + 25f64.powi(7))).sqrt());
    let polar = |v: Vec3| {
        let ap = v[1] * (1.0 + g);
        (
            ap.hypot(v[2]),
            v[2].atan2(ap).to_degrees().rem_euclid(360.0),
        )
    };
    let ((c1, h1), (c2, h2)) = (polar(a), polar(b));
    let achromatic = c1 * c2 == 0.0;
    let dh = if achromatic {
        0.0
    } else {
        wrap_degrees(h2 - h1)
    };
    let mean_h = match achromatic {
        true => h1 + h2,
        false => (h1 + dh / 2.0).rem_euclid(360.0),
    };
    let (ml, mc) = ((a[0] + b[0]) / 2.0, (c1 + c2) / 2.0);
    let t = 1.0 - 0.17 * ((mean_h - 30.0) * rad).cos()
        + 0.24 * ((2.0 * mean_h) * rad).cos()
        + 0.32 * ((3.0 * mean_h + 6.0) * rad).cos()
        - 0.20 * ((4.0 * mean_h - 63.0) * rad).cos();
    let sl = 1.0 + 0.015 * (ml - 50.0).powi(2) / (20.0 + (ml - 50.0).powi(2)).sqrt();
    let (sc, sh) = (1.0 + 0.045 * mc, 1.0 + 0.015 * mc * t);
    let theta = 30.0 * (-((mean_h - 275.0) / 25.0).powi(2)).exp();
    let rc = 2.0 * (mc.powi(7) / (mc.powi(7) + 25f64.powi(7))).sqrt();
    let l = (b[0] - a[0]) / sl;
    let c = (c2 - c1) / sc;
    let h = 2.0 * (c1 * c2).sqrt() * (dh / 2.0 * rad).sin() / sh;
    (l * l + c * c + h * h - rc * (2.0 * theta * rad).sin() * c * h)
        .max(0.0)
        .sqrt()
}

/// Signed angle in (-180, 180].
pub fn wrap_degrees(d: f64) -> f64 {
    let r = d.rem_euclid(360.0);
    if r > 180.0 { r - 360.0 } else { r }
}

/// A colour in polar form. The scale of `l` and `c` depends on the space.
#[derive(Clone, Copy, Debug)]
pub struct Polar {
    pub l: f64,
    pub c: f64,
    /// Hue angle in degrees, from 0 to 360.
    pub h: f64,
}

fn polar(l: f64, a: f64, b: f64) -> Polar {
    Polar {
        l,
        c: a.hypot(b),
        h: b.atan2(a).to_degrees().rem_euclid(360.0),
    }
}

/// IPT of Ebner and Fairchild (1998), for D65 input.
pub fn ipt(xyz: Vec3) -> Polar {
    const LMS: Mat3 = Mat3([
        [0.4002, 0.7075, -0.0807],
        [-0.2280, 1.1500, 0.0612],
        [0.0, 0.0, 0.9184],
    ]);
    const OPPONENT: Mat3 = Mat3([
        [0.4, 0.4, 0.2],
        [4.455, -4.851, 0.396],
        [0.8056, 0.3572, -1.1628],
    ]);
    let compressed = LMS.apply(xyz).map(|v| v.signum() * v.abs().powf(0.43));
    let [i, p, t] = OPPONENT.apply(compressed);
    polar(i, p, t)
}

/// Oklab (Ottosson 2020), a second opinion on hue and chroma.
pub fn oklab(xyz: Vec3) -> Polar {
    const LMS: Mat3 = Mat3([
        [0.8189330101, 0.3618667424, -0.1288597137],
        [0.0329845436, 0.9293118715, 0.0361456387],
        [0.0482003018, 0.2643662691, 0.6338517070],
    ]);
    const OPPONENT: Mat3 = Mat3([
        [0.2104542553, 0.7936177850, -0.0040720468],
        [1.9779984951, -2.4285922050, 0.4505937099],
        [0.0259040371, 0.7827717662, -0.8086757660],
    ]);
    let [l, a, b] = OPPONENT.apply(LMS.apply(xyz).map(f64::cbrt));
    polar(l, a, b)
}

/// CAM16 under fixed viewing conditions (Li et al. 2017), limited to J, M and h.
#[derive(Clone, Copy, Debug)]
pub struct Cam16 {
    gains: Vec3,
    fl: f64,
    n: f64,
    nbb: f64,
    c: f64,
    z: f64,
    nc: f64,
    aw: f64,
    inverse_cat: Mat3,
}

const CAM16_OPPONENT_INVERSE: Mat3 = Mat3([
    [460.0 / 1403.0, 451.0 / 1403.0, 288.0 / 1403.0],
    [460.0 / 1403.0, -891.0 / 1403.0, -261.0 / 1403.0],
    [460.0 / 1403.0, -220.0 / 1403.0, -6300.0 / 1403.0],
]);

impl Cam16 {
    /// Dim surround, adapting luminance 100 cd/m², background Y = 20: the
    /// reference conditions of the ACES 2 rendering, with full adaptation.
    pub fn dim_surround() -> Cam16 {
        let (la, yb, c, nc) = (100.0, 20.0, 0.59, 0.9);
        let white = white_xyz(D65).map(|v| v * 100.0);
        let gains = CAT16.apply(white).map(|v| 100.0 / v);
        let k: f64 = 1.0 / (5.0 * la + 1.0);
        let k4 = k.powi(4);
        let fl = 0.2 * k4 * (5.0 * la) + 0.1 * (1.0 - k4).powi(2) * (5.0f64 * la).cbrt();
        let n: f64 = yb / 100.0;
        let mut model = Cam16 {
            gains,
            fl,
            n,
            nbb: 0.725 * (1.0 / n).powf(0.2),
            c,
            z: 1.48 + n.sqrt(),
            nc,
            aw: 1.0,
            inverse_cat: CAT16.inverse().expect("CAT16 is invertible"),
        };
        model.aw = model.achromatic(model.cones(white_xyz(D65)));
        model
    }

    fn cones(&self, xyz: Vec3) -> Vec3 {
        let lms = CAT16.apply(xyz.map(|v| v * 100.0));
        let compress = |v: f64| {
            let p = (self.fl * v.abs() / 100.0).powf(0.42);
            v.signum() * 400.0 * p / (p + 27.13)
        };
        [
            compress(lms[0] * self.gains[0]),
            compress(lms[1] * self.gains[1]),
            compress(lms[2] * self.gains[2]),
        ]
    }

    fn achromatic(&self, a: Vec3) -> f64 {
        (2.0 * a[0] + a[1] + 0.05 * a[2]) * self.nbb
    }

    /// J, M and h of an XYZ colour.
    pub fn forward(&self, xyz: Vec3) -> Polar {
        let p = self.cones(xyz);
        let a = p[0] - 12.0 * p[1] / 11.0 + p[2] / 11.0;
        let b = (p[0] + p[1] - 2.0 * p[2]) / 9.0;
        let h = b.atan2(a);
        let et = 0.25 * ((h + 2.0).cos() + 3.8);
        let j = 100.0 * (self.achromatic(p).max(0.0) / self.aw).powf(self.c * self.z);
        let t = (50000.0 / 13.0 * self.nc * self.nbb * et * a.hypot(b))
            / (p[0] + p[1] + 1.05 * p[2] + 0.305);
        let m = t.max(0.0).powf(0.9)
            * (j / 100.0).sqrt()
            * (1.64 - 0.29f64.powf(self.n)).powf(0.73)
            * self.fl.powf(0.25);
        Polar {
            l: j,
            c: m,
            h: h.to_degrees().rem_euclid(360.0),
        }
    }

    /// XYZ of a J, M, h triplet.
    pub fn inverse(&self, jmh: Polar) -> Vec3 {
        if jmh.l <= 0.0 {
            return [0.0; 3];
        }
        let h = jmh.h.to_radians();
        let alpha = jmh.c / (self.fl.powf(0.25) * (jmh.l / 100.0).sqrt());
        let t = (alpha / (1.64 - 0.29f64.powf(self.n)).powf(0.73)).powf(1.0 / 0.9);
        let p2 = self.aw * (jmh.l / 100.0).powf(1.0 / (self.c * self.z)) / self.nbb;
        let et = 0.25 * ((h + 2.0).cos() + 3.8);
        let p1 = 50000.0 / 13.0 * self.nc * self.nbb * et;
        let (sin, cos) = h.sin_cos();
        let r = 23.0 * (p2 + 0.305) * t / (23.0 * p1 + 11.0 * t * cos + 108.0 * t * sin);
        let cones = CAM16_OPPONENT_INVERSE.apply([p2, r * cos, r * sin]);
        let expand = |v: f64| {
            let v = v.clamp(-399.9, 399.9);
            v.signum() * 100.0 / self.fl * (27.13 * v.abs() / (400.0 - v.abs())).powf(1.0 / 0.42)
        };
        let lms = [
            expand(cones[0]) / self.gains[0],
            expand(cones[1]) / self.gains[1],
            expand(cones[2]) / self.gains[2],
        ];
        self.inverse_cat.apply(lms).map(|v| v / 100.0)
    }

    /// J of a neutral with the given luminance.
    pub fn j_from_luminance(&self, y: f64) -> f64 {
        let p = (self.fl * y.max(0.0)).powf(0.42);
        100.0 * (400.0 * p / (p + 27.13) * 3.05 * self.nbb / self.aw).powf(self.c * self.z)
    }

    /// Luminance of the neutral with the given J: the inverse of the above.
    pub fn luminance_from_j(&self, j: f64) -> f64 {
        let a = self.aw * (j.max(0.0) / 100.0).powf(1.0 / (self.c * self.z)) / (3.05 * self.nbb);
        let a = a.min(399.9);
        (27.13 * a / (400.0 - a)).powf(1.0 / 0.42) / self.fl
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn delta_e_matches_the_sharma_test_pairs() {
        let cases = [
            ([50.0, 2.6772, -79.7751], [50.0, 0.0, -82.7485], 2.0425),
            ([50.0, 2.5, 0.0], [73.0, 25.0, -18.0], 27.1492),
            (
                [2.0776, 0.0795, -1.1350],
                [0.9033, -0.0636, -0.5514],
                0.9082,
            ),
            ([50.0, 2.49, -0.001], [50.0, -2.49, 0.0009], 7.1792),
        ];
        for (a, b, expected) in cases {
            assert!((delta_e_2000(a, b) - expected).abs() < 1e-4);
        }
    }

    #[test]
    fn cam16_round_trips() {
        let cam = Cam16::dim_surround();
        for xyz in [
            [0.2, 0.18, 0.1],
            [0.05, 0.1, 0.4],
            [3.0, 2.0, 0.5],
            [0.9505, 1.0, 1.089],
        ] {
            let back = cam.inverse(cam.forward(xyz));
            for i in 0..3 {
                assert!(
                    (back[i] - xyz[i]).abs() < 1e-6 * (1.0 + xyz[i]),
                    "{xyz:?} {back:?}"
                );
            }
        }
        let y = 0.18;
        assert!((cam.luminance_from_j(cam.j_from_luminance(y)) - y).abs() < 1e-9);
        let grey = white_xyz(D65).map(|v| v * y);
        assert!((cam.forward(grey).l - cam.j_from_luminance(y)).abs() < 1e-6);
    }

    #[test]
    fn neutrals_have_no_chroma() {
        let grey = white_xyz(D65).map(|v| v * 0.18);
        assert!(ipt(grey).c < 1e-3);
        assert!(oklab(grey).c < 1e-3);
        assert!(Cam16::dim_surround().forward(grey).c < 1e-3);
    }
}
