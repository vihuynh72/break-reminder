//! Driver helpers.

use crate::spec::EngineSpec;

/// ABS lets go below this speed, m/s, as real systems do.
pub const ABS_MIN_SPEED: f64 = 2.0;
/// How fast ABS and traction control move per unit of slip error, per second.
const ABS_GAIN: f64 = 60.0;
const TC_GAIN: f64 = 30.0;
/// The automatic clutch starts to bite this far above idle, rpm.
const BITE: f64 = 150.0;
/// After a shift the automatic clutch closes over this long, s.
const CLOSE_TIME: f64 = 0.15;

/// Each helper switches on its own.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Assists {
    pub abs: bool,
    pub traction_control: bool,
    pub auto_clutch: bool,
    pub auto_shift: bool,
    /// Keyboard steering that eases in and narrows with speed.
    pub steering: bool,
}

impl Assists {
    pub const OFF: Self = Self {
        abs: false,
        traction_control: false,
        auto_clutch: false,
        auto_shift: false,
        steering: false,
    };
}

impl Default for Assists {
    fn default() -> Self {
        Self {
            abs: true,
            traction_control: true,
            auto_clutch: true,
            auto_shift: false,
            steering: true,
        }
    }
}

/// ABS: the share of brake to let off, steered so the wheel's slip against
/// its travel (`slip`, negative when braking) stays near the tire's `peak`.
pub fn abs(release: f64, slip: f64, peak: f64, dt: f64) -> f64 {
    (release + ABS_GAIN * (-slip - peak) * dt).clamp(0.0, 1.0)
}

/// Traction control: the share of engine torque to cut, steered so the
/// driven wheels' slip stays near the tire's `peak`.
pub fn traction(cut: f64, slip: f64, peak: f64, dt: f64) -> f64 {
    (cut + TC_GAIN * (slip - peak) * dt).clamp(0.0, 1.0)
}

/// Automatic clutch engagement: open near idle so the engine cannot stall,
/// slipping to hold the revs up as the driver presses the throttle, closed
/// once the engine pulls; eased in for `since_shift` after a gear change.
pub fn auto_clutch(spec: &EngineSpec, rpm: f64, throttle: f64, since_shift: f64) -> f64 {
    let lo = spec.idle_rpm + BITE;
    let hi = spec.idle_rpm + 500.0 + 2800.0 * throttle.clamp(0.0, 1.0);
    ((rpm - lo) / (hi - lo)).clamp(0.0, (since_shift / CLOSE_TIME).min(1.0))
}

/// Throttle that brings the engine to `target` rpm while the clutch is open.
pub fn rev_match(rpm: f64, target: f64) -> f64 {
    ((target - rpm) / 500.0).clamp(0.0, 1.0)
}
