//! How much of the clutch's torque a pedal position allows.

/// 1 with the pedal up, 0 with it down, biting in the middle of its travel.
pub fn engagement(pedal: f64) -> f64 {
    let x = ((0.85 - pedal) / 0.55).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}
