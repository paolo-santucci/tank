//! Three-component vectors and 3x3 matrices in `f64`.

/// A colour or tristimulus triplet. Its space is stated where it is used.
pub type Vec3 = [f64; 3];

/// A row-major 3x3 matrix.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mat3(pub [Vec3; 3]);

impl Mat3 {
    pub const IDENTITY: Mat3 = Mat3([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);

    pub const fn diagonal(d: Vec3) -> Mat3 {
        Mat3([[d[0], 0.0, 0.0], [0.0, d[1], 0.0], [0.0, 0.0, d[2]]])
    }

    pub fn apply(&self, v: Vec3) -> Vec3 {
        self.0
            .map(|row| row[0] * v[0] + row[1] * v[1] + row[2] * v[2])
    }

    /// Matrix product `self * rhs`: `rhs` is applied first.
    pub fn then_after(&self, rhs: &Mat3) -> Mat3 {
        let mut out = [[0.0; 3]; 3];
        for i in 0..3 {
            for j in 0..3 {
                out[i][j] = (0..3).map(|k| self.0[i][k] * rhs.0[k][j]).sum();
            }
        }
        Mat3(out)
    }

    /// Inverse by cofactors, or `None` when the matrix is singular or not finite.
    pub fn inverse(&self) -> Option<Mat3> {
        let m = &self.0;
        let cofactor = |r: usize, c: usize| {
            let (r1, r2) = ((r + 1) % 3, (r + 2) % 3);
            let (c1, c2) = ((c + 1) % 3, (c + 2) % 3);
            m[r1][c1] * m[r2][c2] - m[r1][c2] * m[r2][c1]
        };
        let det: f64 = (0..3).map(|c| m[0][c] * cofactor(0, c)).sum();
        if !det.is_finite() || det.abs() < 1e-12 {
            return None;
        }
        let mut out = [[0.0; 3]; 3];
        for i in 0..3 {
            for j in 0..3 {
                out[i][j] = cofactor(j, i) / det;
            }
        }
        Some(Mat3(out))
    }

    /// Element-wise interpolation: `t = 0` gives `self`, `t = 1` gives `other`.
    pub fn lerp(&self, other: &Mat3, t: f64) -> Mat3 {
        let mut out = self.0;
        for i in 0..3 {
            for j in 0..3 {
                out[i][j] += (other.0[i][j] - self.0[i][j]) * t;
            }
        }
        Mat3(out)
    }
}

pub fn scale(v: Vec3, k: f64) -> Vec3 {
    v.map(|c| c * k)
}

pub fn lerp(a: Vec3, b: Vec3, t: f64) -> Vec3 {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

/// Solve the least-squares problem `M * input ≈ output` for the 3x3 matrix `M`.
pub fn fit_matrix(pairs: impl Iterator<Item = (Vec3, Vec3)>) -> Option<Mat3> {
    let mut gram = [[0.0; 3]; 3];
    let mut cross = [[0.0; 3]; 3];
    for (input, output) in pairs {
        for i in 0..3 {
            for j in 0..3 {
                gram[i][j] += input[i] * input[j];
                cross[i][j] += output[i] * input[j];
            }
        }
    }
    Some(Mat3(cross).then_after(&Mat3(gram).inverse()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inverse_undoes_the_matrix() {
        let m = Mat3([[1.0, 2.0, 3.0], [0.0, 1.0, 4.0], [5.0, 6.0, 0.0]]);
        let product = m.then_after(&m.inverse().unwrap());
        for i in 0..3 {
            for j in 0..3 {
                assert!((product.0[i][j] - Mat3::IDENTITY.0[i][j]).abs() < 1e-12);
            }
        }
        assert!(
            Mat3([[1.0, 2.0, 3.0], [2.0, 4.0, 6.0], [0.0, 1.0, 1.0]])
                .inverse()
                .is_none()
        );
    }

    #[test]
    fn fit_recovers_a_known_matrix() {
        let truth = Mat3([[0.9, 0.1, 0.0], [-0.2, 1.1, 0.1], [0.0, 0.3, 0.7]]);
        let inputs = [
            [1.0, 0.0, 0.0],
            [0.2, 1.0, 0.1],
            [0.0, 0.3, 1.0],
            [0.5, 0.5, 0.4],
        ];
        let fitted = fit_matrix(inputs.iter().map(|&v| (v, truth.apply(v)))).unwrap();
        for i in 0..3 {
            for j in 0..3 {
                assert!((fitted.0[i][j] - truth.0[i][j]).abs() < 1e-10);
            }
        }
    }
}
