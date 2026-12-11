//! A torque-sensing limited-slip differential.

use crate::spec::DiffSpec;

/// The most torque difference between the two wheels for this input torque, N·m.
pub fn lock_torque(spec: &DiffSpec, input: f64) -> f64 {
    spec.preload + (spec.bias_ratio - 1.0) / (spec.bias_ratio + 1.0) * input.abs()
}
