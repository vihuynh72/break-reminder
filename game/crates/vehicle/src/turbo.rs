//! Boost that builds with exhaust flow and lags behind the throttle.

use crate::spec::TurboSpec;

/// Boost pressure follows the turbine and the throttle this fast, s.
const PRESSURE_TIME: f64 = 0.08;

#[derive(Debug, Clone, Default)]
pub struct Turbo {
    /// Turbine speed as a share of what full boost needs, 0 to 1.
    pub spin: f64,
    /// Share of full boost, 0 to 1.
    pub boost: f64,
}

impl Turbo {
    pub fn step(&mut self, spec: &TurboSpec, dt: f64, throttle: f64, rpm: f64) {
        let [start, full] = spec.spool_rpm;
        let throttle = throttle.clamp(0.0, 1.0);
        let flow = throttle * ((rpm - start) / (full - start)).clamp(0.0, 1.0);
        let tau = if flow > self.spin {
            spec.spool_up
        } else {
            spec.spool_down
        };
        self.spin += (flow - self.spin) * (1.0 - (-dt / tau).exp());
        // A shut throttle vents the boost while the turbine keeps spinning.
        let target = self.spin.min(throttle);
        self.boost += (target - self.boost) * (1.0 - (-dt / PRESSURE_TIME).exp());
    }

    pub fn bar(&self, spec: &TurboSpec) -> f64 {
        self.boost * spec.max_boost_bar
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spec::coupe90;

    #[test]
    fn no_boost_without_exhaust_flow() {
        let spec = coupe90().turbo;
        let mut turbo = Turbo::default();
        for _ in 0..600 {
            turbo.step(&spec, 0.01, 1.0, 1200.0);
        }
        assert_eq!(turbo.boost, 0.0);
        for _ in 0..600 {
            turbo.step(&spec, 0.01, 1.0, 5000.0);
        }
        assert!((turbo.bar(&spec) - spec.max_boost_bar).abs() < 1e-3);
    }

    #[test]
    fn boost_returns_quickly_after_a_shift() {
        let spec = coupe90().turbo;
        let mut turbo = Turbo::default();
        for _ in 0..500 {
            turbo.step(&spec, 0.01, 1.0, 5000.0);
        }
        // Throttle shut for a 0.3 s shift: the pressure vents, the turbine coasts.
        for _ in 0..30 {
            turbo.step(&spec, 0.01, 0.0, 5000.0);
        }
        assert!(turbo.boost < 0.1, "{}", turbo.boost);
        for _ in 0..30 {
            turbo.step(&spec, 0.01, 1.0, 4200.0);
        }
        assert!(turbo.boost > 0.7, "{}", turbo.boost);
    }
}
