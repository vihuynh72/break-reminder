//! Engine, turbo, clutch, gearbox and differential, solved together.

use crate::differential;
use crate::engine::{Engine, RPM};
use crate::gearbox::Gearbox;
use crate::spec::CarSpec;
use crate::turbo::Turbo;

/// Starter motor torque, and the speed it spins the engine up to, rpm.
const STARTER_TORQUE: f64 = 40.0;
const CRANK_RPM: f64 = 500.0;
/// A stalled engine fires again this far above the stall speed, rpm.
const RESTART_MARGIN: f64 = 100.0;

/// Torque the drivetrain puts on the left and right driven wheels, N·m.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct WheelTorques {
    pub left: f64,
    pub right: f64,
}

#[derive(Debug, Clone)]
pub struct Drivetrain {
    pub engine: Engine,
    pub turbo: Turbo,
    pub gearbox: Gearbox,
    spec: CarSpec,
    /// Driven wheel speeds at the last step, rad/s.
    wheels: [f64; 2],
}

impl Drivetrain {
    pub fn new(spec: &CarSpec) -> Self {
        Self {
            engine: Engine::new(&spec.engine),
            turbo: Turbo::default(),
            gearbox: Gearbox::default(),
            spec: spec.clone(),
            wheels: [0.0; 2],
        }
    }

    /// Starts moving the lever to `gear` (-1 reverse, 0 neutral, 1 to 6). Refused
    /// with the clutch engaged, mid-shift, or when the gear would over-rev the
    /// engine or turn it backwards. Returns whether the shift started.
    pub fn request(&mut self, gear: i8, clutch_free: bool) -> bool {
        let spec = &self.spec;
        let top = spec.gearbox.ratios.len() as i8;
        if !clutch_free
            || self.gearbox.shifting_from().is_some()
            || gear == self.gearbox.gear()
            || !(-1..=top).contains(&gear)
        {
            return false;
        }
        let rpm =
            Gearbox::ratio_of(&spec.gearbox, gear) * (self.wheels[0] + self.wheels[1]) / 2.0 / RPM;
        if rpm > spec.engine.redline_rpm || rpm < -150.0 {
            return false;
        }
        self.gearbox.begin(gear);
        true
    }

    /// Advances by `dt`. `clutch` is the clutch's engagement (1 fully engaged),
    /// `wheel_speeds` the driven wheels' spin (rad/s) with every other torque on
    /// them already applied. Engine, clutch and differential are solved as
    /// velocity constraints, so they stay stable however stiff the coupling.
    pub fn step(
        &mut self,
        dt: f64,
        throttle: f64,
        clutch: f64,
        wheel_speeds: [f64; 2],
    ) -> WheelTorques {
        let spec = &self.spec;
        let (ie, iw) = (spec.engine.inertia, spec.rear.wheel_inertia);
        self.wheels = wheel_speeds;
        self.gearbox.update(&spec.gearbox, dt);
        let g = self.gearbox.ratio(&spec.gearbox);
        let rpm = self.engine.rpm();
        self.turbo.step(&spec.turbo, dt, throttle, rpm);

        let mut torque = self
            .engine
            .combustion(&spec.engine, throttle, self.turbo.boost);
        if self.engine.stalled && (g == 0.0 || clutch < 0.05) && rpm < CRANK_RPM {
            torque += STARTER_TORQUE;
        }
        let mut we = self.engine.omega + torque / ie * dt;
        let drag = Engine::friction(&spec.engine, rpm) / ie * dt;
        we -= we.clamp(-drag, drag);

        let [mut wl, mut wr] = wheel_speeds;
        let mut input = 0.0;
        if g != 0.0 {
            let slip = we - g * (wl + wr) / 2.0;
            // Losses go one way: the wheels get less than the engine gives and
            // give more than the engine gets.
            let eff = if slip > 0.0 {
                spec.gearbox.efficiency
            } else {
                1.0 / spec.gearbox.efficiency
            };
            let cap = clutch.clamp(0.0, 1.0) * spec.clutch_torque * dt;
            let impulse = (slip / (1.0 / ie + eff * g * g / (2.0 * iw))).clamp(-cap, cap);
            we -= impulse / ie;
            let dw = g * impulse * eff / (2.0 * iw);
            wl += dw;
            wr += dw;
            input = g * impulse * eff / dt;
        }
        let lock = 0.5 * differential::lock_torque(&spec.diff, input) * dt;
        let transfer = ((wl - wr) * iw / 2.0).clamp(-lock, lock);
        wl -= transfer / iw;
        wr += transfer / iw;

        self.engine.omega = we;
        let rpm = self.engine.rpm();
        if self.engine.stalled {
            self.engine.stalled = rpm < spec.engine.stall_rpm + RESTART_MARGIN;
        } else {
            self.engine.stalled = rpm < spec.engine.stall_rpm;
        }
        WheelTorques {
            left: (wl - wheel_speeds[0]) * iw / dt,
            right: (wr - wheel_speeds[1]) * iw / dt,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::RPM;
    use crate::spec::coupe90;

    const DT: f64 = 1.0 / 600.0;

    fn run(d: &mut Drivetrain, seconds: f64, throttle: f64, clutch: f64, wheels: [f64; 2]) {
        for _ in 0..(seconds / DT).round() as usize {
            d.step(DT, throttle, clutch, wheels);
        }
    }

    /// Steps with the driven wheels off the ground, spun only by the drivetrain.
    fn run_lifted(d: &mut Drivetrain, wheels: &mut [f64; 2], throttle: f64) -> WheelTorques {
        let t = d.step(DT, throttle, 1.0, *wheels);
        let inertia = d.spec.rear.wheel_inertia;
        wheels[0] += t.left / inertia * DT;
        wheels[1] += t.right / inertia * DT;
        t
    }

    fn in_gear(gear: i8) -> Drivetrain {
        let mut d = Drivetrain::new(&coupe90());
        assert!(d.request(gear, true));
        run(&mut d, 0.5, 0.0, 0.0, [0.0; 2]);
        assert_eq!(d.gearbox.gear(), gear);
        d
    }

    #[test]
    fn turbo_lags() {
        let mut d = Drivetrain::new(&coupe90());
        let mut t = 0.0;
        while d.turbo.boost < 0.9 {
            d.step(DT, 1.0, 1.0, [0.0; 2]);
            t += DT;
            assert!(t < 3.0, "boost stuck at {}", d.turbo.boost);
        }
        assert!((0.5..=1.5).contains(&t), "90% boost after {t} s");
    }

    #[test]
    fn speed_in_gear_matches_ratios() {
        // Road speed at 6,800 rpm on a 0.318 m tire, worked by hand from the ratios.
        let expected = [18.886, 30.626, 42.895, 55.089, 72.278, 91.144];
        for (gear, speed) in (1..=6).zip(expected) {
            let mut d = in_gear(gear);
            // Wheels already turning with the engine at idle, as after a smooth start.
            let mut wheels = [d.engine.omega / d.gearbox.ratio(&d.spec.gearbox); 2];
            for _ in 0..6000 {
                run_lifted(&mut d, &mut wheels, 1.0);
                if d.engine.rpm() >= 6790.0 {
                    break;
                }
            }
            let road = wheels[0] * d.spec.rear.tire.radius * 6800.0 / d.engine.rpm();
            assert!((road / speed - 1.0).abs() < 0.01, "gear {gear}: {road} m/s");
        }
    }

    #[test]
    fn stalls_below_idle_with_clutch_engaged() {
        let mut d = in_gear(1);
        run(&mut d, 1.0, 0.0, 1.0, [0.0; 2]);
        assert!(d.engine.stalled);

        let mut d = in_gear(1);
        run(&mut d, 1.0, 0.0, 0.0, [0.0; 2]);
        assert!(!d.engine.stalled);
        assert!((d.engine.rpm() - 750.0).abs() < 20.0, "{}", d.engine.rpm());
    }

    #[test]
    fn restarts_when_the_clutch_is_pressed() {
        let mut d = in_gear(1);
        run(&mut d, 1.0, 0.0, 1.0, [0.0; 2]);
        assert!(d.engine.stalled);
        run(&mut d, 2.0, 0.0, 0.0, [0.0; 2]);
        assert!(!d.engine.stalled);
        assert!((d.engine.rpm() - 750.0).abs() < 20.0, "{}", d.engine.rpm());
    }

    #[test]
    fn rev_limiter_holds() {
        let mut d = Drivetrain::new(&coupe90());
        let mut top: f64 = 0.0;
        for _ in 0..1800 {
            d.step(DT, 1.0, 1.0, [0.0; 2]);
            top = top.max(d.engine.rpm());
        }
        assert!(top <= 6900.0, "neutral: {top}");
        assert!(d.engine.rpm() > 6400.0, "{}", d.engine.rpm());

        // In second with the wheels off the ground.
        let mut d = in_gear(2);
        let mut wheels = [0.0; 2];
        let mut top: f64 = 0.0;
        for _ in 0..1800 {
            run_lifted(&mut d, &mut wheels, 1.0);
            top = top.max(d.engine.rpm());
        }
        assert!(top <= 6900.0, "second: {top}");
    }

    #[test]
    fn diff_biases_torque_to_the_slower_wheel() {
        let mut spec = coupe90();
        spec.diff.preload = 0.0;
        let mut d = Drivetrain::new(&spec);
        d.request(1, true);
        run(&mut d, 0.5, 0.0, 0.0, [0.0; 2]);
        d.engine.omega = 3000.0 * RPM;
        let t = d.step(DT, 1.0, 1.0, [30.0, 20.0]);
        let bias = t.right / t.left;
        assert!(t.left > 0.0 && (bias - 2.5).abs() < 1e-6, "{t:?}");
    }

    #[test]
    fn shifting_needs_the_clutch_free() {
        let mut d = in_gear(1);
        assert!(!d.request(2, false));
        assert!(d.request(2, true));
        assert_eq!(d.gearbox.ratio(&d.spec.gearbox), 0.0);
        run(&mut d, 0.1, 0.0, 0.0, [0.0; 2]);
        let progress = d.gearbox.progress(&d.spec.gearbox);
        assert!(progress > 0.3 && progress < 0.6, "{progress}");
        run(&mut d, 0.2, 0.0, 0.0, [0.0; 2]);
        assert_eq!(d.gearbox.gear(), 2);
        assert_eq!(d.gearbox.progress(&d.spec.gearbox), 0.0);
    }

    #[test]
    fn refuses_reverse_while_rolling_forward_and_over_revving() {
        let mut d = in_gear(1);
        run(&mut d, 0.1, 0.0, 0.0, [20.0; 2]);
        assert!(!d.request(-1, true));
        let mut d = in_gear(4);
        run(&mut d, 0.1, 0.0, 0.0, [120.0; 2]);
        assert!(!d.request(1, true));
        assert!(d.request(3, true));
    }
}
