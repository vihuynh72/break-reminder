//! Boost that builds with exhaust flow and lags behind the throttle.

use crate::spec::TurboSpec;

#[derive(Debug, Clone, Default)]
pub struct Turbo {
    /// Share of full boost, 0 to 1.
    pub boost: f64,
}

impl Turbo {
    pub fn step(&mut self, spec: &TurboSpec, dt: f64, throttle: f64, rpm: f64) {
        let [start, full] = spec.spool_rpm;
        let target = throttle.clamp(0.0, 1.0) * ((rpm - start) / (full - start)).clamp(0.0, 1.0);
        let tau = if target > self.boost {
            spec.spool_up
        } else {
            spec.spool_down
        };
        self.boost += (target - self.boost) * (1.0 - (-dt / tau).exp());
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
}
