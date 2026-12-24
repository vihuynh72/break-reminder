//! Tire forces from slip.
//!
//! The tread's deflection along (`u`) and across (`w`) the tire is the state.
//! It grows with slip velocity and relaxes as the tire rolls, so slip builds up
//! over a relaxation length, and at a standstill the tire is a spring that
//! holds the car without creeping. Deflection over slip length gives the slip
//! ratio and slip angle that the friction curve reads.

use crate::spec::TireSpec;
use glam::DVec2;

/// Slip ratio and slip angle tangent the deflection may reach once rolling.
const MAX_SLIP: f64 = 1.0;
const MAX_ANGLE: f64 = 3.0;
/// Contact speed at which the full slip range opens up, m/s. Below it the
/// deflection is held near peak grip so it cannot wind up while stopped.
const FULL_SLIP_SPEED: f64 = 1.5;
/// Width of the fall from peak to sliding grip, in units of peak slip.
const FALLOFF: f64 = 1.5;

#[derive(Debug, Clone, Copy, Default)]
pub struct Tire {
    /// Tread deflection along and across the tire, m.
    pub u: f64,
    pub w: f64,
}

impl Tire {
    /// Advances by `dt` and returns the force on the car along the tire
    /// (forward) and across it (to the right), N. `vx` and `vy` are the contact
    /// point's velocity along and across the tire, `omega` the wheel's spin,
    /// `grip` the surface's friction scale.
    #[allow(clippy::too_many_arguments)]
    pub fn step(
        &mut self,
        spec: &TireSpec,
        dt: f64,
        vx: f64,
        vy: f64,
        omega: f64,
        load: f64,
        grip: f64,
    ) -> DVec2 {
        if load <= 0.0 {
            *self = Self::default();
            return DVec2::ZERO;
        }
        let (u0, w0) = (self.u, self.w);
        let roll = vx.abs();
        let relax = |state: f64, length: f64, rate: f64| {
            let k = roll / length;
            if k * dt < 1e-9 {
                state + rate * dt
            } else {
                let e = (-k * dt).exp();
                state * e + rate * (1.0 - e) / k
            }
        };
        let reach = (vx.hypot(vy) / FULL_SLIP_SPEED).min(1.0);
        let max_u = spec.relax_x * spec.peak_slip.max(MAX_SLIP * reach);
        let max_w = spec.relax_y * spec.peak_angle.max(MAX_ANGLE * reach);
        self.u = relax(self.u, spec.relax_x, omega * spec.radius - vx).clamp(-max_u, max_u);
        self.w = relax(self.w, spec.relax_y, -vy).clamp(-max_w, max_w);

        let mu = grip * (1.0 - spec.load_sensitivity * (load / spec.nominal_load - 1.0)).max(0.5);
        let limit = DVec2::new(spec.mu_x, spec.mu_y) * mu * load;
        let slip = self.share(spec);
        let rho = slip.length();
        let mut force = if rho > 1e-12 {
            limit * slip * (shape(rho, spec.slide) / rho)
        } else {
            DVec2::ZERO
        };
        force += DVec2::new(spec.damp_x * (self.u - u0), spec.damp_y * (self.w - w0)) / dt;
        let over = (force / limit).length();
        if over > 1.0 {
            force /= over;
        }
        force
    }

    /// Slip along and across the tire, each as a share of where it peaks.
    pub fn share(&self, spec: &TireSpec) -> DVec2 {
        DVec2::new(
            self.u / spec.relax_x / spec.peak_slip,
            self.w / spec.relax_y / spec.peak_angle,
        )
    }

    /// Slip ratio and slip angle (rad) the force comes from.
    pub fn slip(&self, spec: &TireSpec) -> (f64, f64) {
        (self.u / spec.relax_x, (-self.w / spec.relax_y).atan())
    }
}

/// Grip as a share of peak for slip `rho` in units of peak slip.
fn shape(rho: f64, slide: f64) -> f64 {
    if rho <= 1.0 {
        rho * (2.0 - rho)
    } else {
        slide + (1.0 - slide) / (1.0 + ((rho - 1.0) / FALLOFF).powi(2))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spec::coupe90;

    const DT: f64 = 1.0 / 600.0;
    const LOAD: f64 = 4000.0;

    fn spec() -> TireSpec {
        coupe90().rear.tire
    }

    #[test]
    fn holds_still_as_a_spring() {
        // A quarter car with a locked wheel, pushed by 1,500 N on level ground.
        let (spec, mut tire, mut v, mut x) = (spec(), Tire::default(), 0.0, 0.0);
        for _ in 0..3000 {
            let f = tire.step(&spec, DT, v, 0.0, 0.0, LOAD, 1.0);
            v += (1500.0 + f.x) / 400.0 * DT;
            x += v * DT;
        }
        assert!(v.abs() < 1e-4, "creeping at {v}");
        assert!(x.abs() < 0.02, "moved {x}");
    }

    #[test]
    fn steady_slip_gives_the_curve() {
        let (spec, mut tire) = (spec(), Tire::default());
        let vx = 20.0;
        let omega = vx * 1.05 / spec.radius;
        let mut f = DVec2::ZERO;
        for _ in 0..600 {
            f = tire.step(&spec, DT, vx, 0.0, omega, LOAD, 1.0);
        }
        // Half the peak slip gives three quarters of the peak force.
        let expected = spec.mu_x * LOAD * 0.75;
        assert!((f.x / expected - 1.0).abs() < 0.01, "{f}");
        assert!(f.y.abs() < 1e-9);

        // Sliding sideways to the right pushes left.
        let f = (0..600)
            .map(|_| tire.step(&spec, DT, vx, 2.0, vx / spec.radius, LOAD, 1.0))
            .last()
            .unwrap();
        assert!(f.y < -0.9 * spec.mu_y * LOAD, "{f}");
    }

    #[test]
    fn stays_inside_the_friction_ellipse() {
        let spec = spec();
        for (vx, vy, spin) in [
            (30.0, 3.0, 0.0),
            (30.0, -8.0, 40.0),
            (5.0, 5.0, 2.0),
            (0.3, 0.0, 9.0),
        ] {
            let mut tire = Tire::default();
            for _ in 0..600 {
                let f = tire.step(&spec, DT, vx, vy, spin / spec.radius, LOAD, 1.0);
                let e = (f.x / (spec.mu_x * LOAD)).hypot(f.y / (spec.mu_y * LOAD));
                assert!(e <= 1.0 + 1e-9, "{vx} {vy} {spin}: {f}");
            }
        }
    }

    #[test]
    fn locked_stop_does_not_spring_back() {
        let (spec, mut tire, mut v, mut x) = (spec(), Tire::default(), 10.0, 0.0);
        let mut furthest: f64 = 0.0;
        for _ in 0..3000 {
            let f = tire.step(&spec, DT, v, 0.0, 0.0, LOAD, 1.0);
            v += f.x / 400.0 * DT;
            x += v * DT;
            furthest = furthest.max(x);
        }
        assert!(v.abs() < 1e-3, "{v}");
        assert!(furthest - x < 0.03, "sprang back {} m", furthest - x);
        // Sliding a locked tire grips less than the peak.
        assert!(
            furthest > 10.0 * 10.0 / (2.0 * spec.mu_x * 10.0 * 0.95),
            "{furthest}"
        );
    }

    #[test]
    fn no_load_no_force() {
        let mut tire = Tire::default();
        let f = tire.step(&spec(), DT, 10.0, 3.0, 0.0, 0.0, 1.0);
        assert_eq!(f, DVec2::ZERO);
    }
}
