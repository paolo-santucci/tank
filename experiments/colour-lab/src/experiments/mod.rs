//! The experiments of milestone M0. Each one returns a Markdown section; the
//! numbers are deterministic and use no random input.

pub mod adaptation;
pub mod curve_axis;
pub mod profiles;
pub mod renderers;
pub mod working_space;

/// Mean and largest value of a list of measurements.
#[derive(Clone, Copy, Debug)]
pub struct Summary {
    pub mean: f64,
    pub max: f64,
}

impl Summary {
    pub fn of(values: &[f64]) -> Summary {
        let sum: f64 = values.iter().sum();
        Summary {
            mean: sum / values.len().max(1) as f64,
            max: values.iter().copied().fold(0.0, f64::max),
        }
    }
}

/// Value below which a fraction `q` of the list falls (nearest rank).
pub fn percentile(values: &[f64], q: f64) -> f64 {
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let index = (q * sorted.len().saturating_sub(1) as f64).round() as usize;
    sorted.get(index).copied().unwrap_or(f64::NAN)
}
