//! Combustion torque, friction, idle control, the rev limiter and stalling.

use crate::spec::EngineSpec;

/// rad/s per rpm.
pub const RPM: f64 = std::f64::consts::PI / 30.0;

/// How hard the idle control opens the throttle per unit of rpm shortfall.
const IDLE_GAIN: f64 = 3.0;
/// The limiter cuts fuel at the redline and restores it this far below.
const LIMITER_HYSTERESIS: f64 = 150.0;

#[derive(Debug, Clone)]
pub struct Engine {
    /// Crankshaft speed, rad/s.
    pub omega: f64,
    pub stalled: bool,
    cut: bool,
}

impl Engine {
    pub fn new(spec: &EngineSpec) -> Self {
        Self {
            omega: spec.idle_rpm * RPM,
            stalled: false,
            cut: false,
        }
    }

    pub fn rpm(&self) -> f64 {
        self.omega / RPM
    }

    /// Torque at the flywheel at full throttle, with `boost` from 0 to 1.
    pub fn full_torque(spec: &EngineSpec, rpm: f64, boost: f64) -> f64 {
        let curve = &spec.torque_curve;
        let i = curve
            .partition_point(|&(r, _)| r < rpm)
            .clamp(1, curve.len() - 1);
        let ((r0, t0), (r1, t1)) = (curve[i - 1], curve[i]);
        let t = t0 + (t1 - t0) * ((rpm - r0) / (r1 - r0)).clamp(0.0, 1.0);
        t * (spec.na_fraction + (1.0 - spec.na_fraction) * boost.clamp(0.0, 1.0))
    }

    /// Pumping and rubbing losses; also what slows the engine with the throttle shut.
    pub fn friction(spec: &EngineSpec, rpm: f64) -> f64 {
        spec.friction[0] + spec.friction[1] * rpm.abs()
    }

    /// Torque from burning fuel at this throttle, before friction. Holds idle on
    /// its own, and gives nothing when stalled or on the limiter.
    pub fn combustion(&mut self, spec: &EngineSpec, throttle: f64, boost: f64) -> f64 {
        let rpm = self.rpm();
        if rpm >= spec.redline_rpm {
            self.cut = true;
        } else if rpm < spec.redline_rpm - LIMITER_HYSTERESIS {
            self.cut = false;
        }
        if self.stalled || self.cut {
            return 0.0;
        }
        let gross = |rpm| Self::full_torque(spec, rpm, boost) + Self::friction(spec, rpm);
        let hold_idle = Self::friction(spec, spec.idle_rpm) / gross(spec.idle_rpm);
        let idle = (hold_idle + IDLE_GAIN * (spec.idle_rpm - rpm) / spec.idle_rpm).clamp(0.0, 0.4);
        throttle.clamp(0.0, 1.0).max(idle) * gross(rpm)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spec::coupe90;

    #[test]
    fn torque_curve_peaks() {
        let spec = coupe90().engine;
        let peak = Engine::full_torque(&spec, 4000.0, 1.0);
        assert!((peak / 427.0 - 1.0).abs() < 0.02, "torque {peak}");
        let power = Engine::full_torque(&spec, 5600.0, 1.0) * 5600.0 * RPM;
        assert!((power / 239_000.0 - 1.0).abs() < 0.02, "power {power}");
        for rpm in (1000..=7000).step_by(50).map(f64::from) {
            assert!(Engine::full_torque(&spec, rpm, 1.0) <= peak + 1e-9);
            assert!(Engine::full_torque(&spec, rpm, 1.0) * rpm * RPM <= power + 1e-6);
        }
    }

    #[test]
    fn boost_adds_torque() {
        let spec = coupe90().engine;
        let without = Engine::full_torque(&spec, 4000.0, 0.0);
        assert!((without / 427.0 - spec.na_fraction).abs() < 1e-9);
    }

    #[test]
    fn holds_idle_with_throttle_shut() {
        let spec = coupe90().engine;
        let mut engine = Engine::new(&spec);
        engine.omega = 600.0 * RPM;
        for _ in 0..3000 {
            let rpm = engine.rpm();
            let net = engine.combustion(&spec, 0.0, 0.0) - Engine::friction(&spec, rpm);
            engine.omega += net / spec.inertia * 0.001;
        }
        assert!(
            (engine.rpm() - spec.idle_rpm).abs() < 5.0,
            "{}",
            engine.rpm()
        );
    }
}
