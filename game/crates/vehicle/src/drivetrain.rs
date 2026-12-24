//! Engine, turbo, clutch, gearbox and differentials, solved together.

use crate::automatic::{self, Asked, Automatic};
use crate::differential;
use crate::engine::{Engine, RPM};
use crate::gearbox::Gearbox;
use crate::spec::{CarSpec, Drive};
use crate::turbo::Turbo;

/// Starter motor torque, and the speed it spins the engine up to, rpm.
const STARTER_TORQUE: f64 = 40.0;
const CRANK_RPM: f64 = 500.0;
/// A stalled engine fires again this far above the stall speed, rpm.
const RESTART_MARGIN: f64 = 100.0;

#[derive(Debug, Clone)]
pub struct Drivetrain {
    pub engine: Engine,
    pub turbo: Turbo,
    pub gearbox: Gearbox,
    pub spec: CarSpec,
    /// Wheel speeds after the last step, rad/s: front left, front right,
    /// rear left, rear right.
    wheels: [f64; 4],
    automatic: Automatic,
    /// The least the clutch carries in gear, as the automatic's converter
    /// does at rest; none with the manual.
    creep: f64,
    /// A gear asked for against the way the car rolls, which goes in once
    /// the car has slowed enough.
    waiting: Option<i8>,
    /// The driver's throttle pedal at the last step, 0 to 1.
    pedal: f64,
}

impl Drivetrain {
    pub fn new(spec: &CarSpec) -> Self {
        Self {
            engine: Engine::new(&spec.engine),
            turbo: Turbo::default(),
            gearbox: Gearbox::default(),
            spec: spec.clone(),
            wheels: [0.0; 4],
            automatic: Automatic::default(),
            creep: 0.0,
            waiting: None,
            pedal: 0.0,
        }
    }

    /// The gear to ask for this step, if any: one waiting for the car to
    /// slow, and with the automatic `on`, first from neutral on the
    /// throttle, and up and down as the driver and the road ask with the car
    /// going `ahead` m/s. The automatic also creeps in gear at rest.
    pub fn next_gear(&mut self, on: bool, dt: f64, asked: Asked, ahead: f64) -> Option<i8> {
        self.creep = if on {
            automatic::creep(&self.spec)
        } else {
            0.0
        };
        self.pedal = asked.throttle;
        let gear = self.gearbox.gear();
        // Wheels locked by a brake say nothing of the speed.
        let road = ahead / self.spec.driven_axle().tire.radius;
        let shaft = self.shaft(self.wheels).max(road);
        let rpm = Gearbox::ratio_of(&self.spec.gearbox, gear) * shaft / RPM;
        let next = self.automatic.decide(&self.spec, gear, rpm, asked, dt);
        if self.gearbox.shifting_from().is_some() {
            None
        } else if self.waiting.is_some() {
            self.waiting
        } else if !on {
            None
        } else if gear == 0 {
            // A car left in neutral, as one set down at rest is, stays put
            // until the throttle asks it to go, as if in park.
            (asked.throttle > 0.0).then_some(1)
        } else {
            next
        }
    }

    /// Which of the four wheels the engine turns.
    pub fn driven(&self) -> [bool; 4] {
        let [front, rear] = self.spec.drive.split().map(|s| s > 0.0);
        [front, front, rear, rear]
    }

    /// The speed of the shaft out of the gearbox, in wheel turns, rad/s:
    /// each axle's mean wheel speed weighted by its share of the torque.
    pub fn shaft(&self, wheels: [f64; 4]) -> f64 {
        let [front, rear] = self.spec.drive.split();
        front * (wheels[0] + wheels[1]) / 2.0 + rear * (wheels[2] + wheels[3]) / 2.0
    }

    /// Starts moving the lever to `gear` (-1 reverse, 0 neutral, 1 to top).
    /// Refused with the clutch engaged, mid-shift, or when the gear would
    /// over-rev the engine. Against the way the car rolls it goes in up to
    /// idle speed backwards, where the clutch slips it round; faster than
    /// that the lever comes out to neutral and the gear waits for the car
    /// to slow. Returns whether the shift started.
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
        let rpm = Gearbox::ratio_of(&spec.gearbox, gear) * self.shaft(self.wheels) / RPM;
        if rpm > spec.engine.redline_rpm {
            return false;
        }
        if rpm < -spec.engine.idle_rpm {
            self.waiting = Some(gear);
            if self.gearbox.gear() != 0 {
                self.gearbox.begin(0);
            }
            return false;
        }
        self.waiting = None;
        self.gearbox.begin(gear);
        true
    }

    /// Advances by `dt`. `clutch` is the clutch's engagement (1 fully engaged),
    /// `wheels` the four wheels' spin (rad/s) with every other torque on
    /// them already applied. Returns the torque the drivetrain puts on each,
    /// N·m. Engine, clutch and differentials are solved as velocity
    /// constraints, so they stay stable however stiff the coupling.
    pub fn step(&mut self, dt: f64, throttle: f64, clutch: f64, wheels: [f64; 4]) -> [f64; 4] {
        let spec = &self.spec;
        let ie = spec.engine.inertia;
        let inertia = [spec.front.wheel_inertia, spec.rear.wheel_inertia];
        let split = spec.drive.split();
        self.gearbox.update(&spec.gearbox, dt);
        let g = self.gearbox.ratio(&spec.gearbox);
        let rpm = self.engine.rpm();
        let air = if spec.turbo.holds && self.gearbox.gear() > 0 {
            throttle.max(self.pedal)
        } else {
            throttle
        };
        self.turbo.step(&spec.turbo, dt, air, rpm);

        let mut torque = self
            .engine
            .combustion(&spec.engine, throttle, self.turbo.boost);
        if self.engine.stalled && (g == 0.0 || clutch < 0.05) && rpm < CRANK_RPM {
            torque += STARTER_TORQUE;
        }
        let mut we = self.engine.omega + torque / ie * dt;
        let drag = Engine::friction(&spec.engine, rpm) / ie * dt;
        we -= we.clamp(-drag, drag);

        let mut w = wheels;
        let mut input = 0.0;
        if g != 0.0 {
            let slip = we - g * self.shaft(w);
            // Losses go one way: the wheels get less than the engine gives and
            // give more than the engine gets.
            let eff = if slip > 0.0 {
                spec.gearbox.efficiency
            } else {
                1.0 / spec.gearbox.efficiency
            };
            let cap = clutch.max(self.creep).clamp(0.0, 1.0) * spec.clutch.torque * dt;
            // How much the shaft speeds up per unit of impulse, over g² and eff.
            let give: f64 = (0..2)
                .map(|a| split[a] * split[a] / (2.0 * inertia[a]))
                .sum();
            let impulse = (slip / (1.0 / ie + eff * g * g * give)).clamp(-cap, cap);
            we -= impulse / ie;
            for a in 0..2 {
                let dw = g * impulse * eff * split[a] / (2.0 * inertia[a]);
                w[2 * a] += dw;
                w[2 * a + 1] += dw;
            }
            input = g * impulse * eff / dt;
        }
        // The center differential holds the axles together up to its
        // locking torque, as each axle's holds its two wheels.
        if let Drive::All { center, .. } = &spec.drive {
            let lock = 0.5 * differential::lock_torque(center, input) * dt;
            let (f, r) = ((w[0] + w[1]) / 2.0, (w[2] + w[3]) / 2.0);
            let hold = (f - r) / (1.0 / (2.0 * inertia[0]) + 1.0 / (2.0 * inertia[1]));
            let transfer = hold.clamp(-lock, lock);
            for (i, wheel) in w.iter_mut().enumerate() {
                let sign = if i < 2 { -1.0 } else { 1.0 };
                *wheel += sign * transfer / (2.0 * inertia[i / 2]);
            }
        }
        for a in (0..2).filter(|&a| split[a] > 0.0) {
            let iw = inertia[a];
            let lock = 0.5 * differential::lock_torque(&spec.diff, input * split[a]) * dt;
            let transfer = ((w[2 * a] - w[2 * a + 1]) * iw / 2.0).clamp(-lock, lock);
            w[2 * a] -= transfer / iw;
            w[2 * a + 1] += transfer / iw;
        }

        self.engine.omega = we;
        self.wheels = w;
        let rpm = self.engine.rpm();
        if self.engine.stalled {
            self.engine.stalled = rpm < spec.engine.stall_rpm + RESTART_MARGIN;
        } else {
            self.engine.stalled = rpm < spec.engine.stall_rpm;
        }
        std::array::from_fn(|i| (w[i] - wheels[i]) * inertia[i / 2] / dt)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::RPM;
    use crate::spec::coupe90;

    const DT: f64 = 1.0 / 600.0;

    fn run(d: &mut Drivetrain, seconds: f64, throttle: f64, clutch: f64, wheels: [f64; 4]) {
        for _ in 0..(seconds / DT).round() as usize {
            d.step(DT, throttle, clutch, wheels);
        }
    }

    /// Steps with the wheels off the ground, spun only by the drivetrain.
    fn run_lifted(d: &mut Drivetrain, wheels: &mut [f64; 4], throttle: f64) -> [f64; 4] {
        let t = d.step(DT, throttle, 1.0, *wheels);
        let inertia = [d.spec.front.wheel_inertia, d.spec.rear.wheel_inertia];
        for i in 0..4 {
            wheels[i] += t[i] / inertia[i / 2] * DT;
        }
        t
    }

    fn in_gear(gear: i8) -> Drivetrain {
        let mut d = Drivetrain::new(&coupe90());
        assert!(d.request(gear, true));
        run(&mut d, 0.5, 0.0, 0.0, [0.0; 4]);
        assert_eq!(d.gearbox.gear(), gear);
        d
    }

    #[test]
    fn turbo_lags() {
        let mut d = Drivetrain::new(&coupe90());
        let mut t = 0.0;
        while d.turbo.boost < 0.9 {
            d.step(DT, 1.0, 1.0, [0.0; 4]);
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
            let mut wheels = [d.engine.omega / d.gearbox.ratio(&d.spec.gearbox); 4];
            for _ in 0..6000 {
                run_lifted(&mut d, &mut wheels, 1.0);
                if d.engine.rpm() >= 6790.0 {
                    break;
                }
            }
            let road = wheels[2] * d.spec.rear.tire.radius * 6800.0 / d.engine.rpm();
            assert!((road / speed - 1.0).abs() < 0.01, "gear {gear}: {road} m/s");
        }
    }

    #[test]
    fn stalls_below_idle_with_clutch_engaged() {
        let mut d = in_gear(1);
        run(&mut d, 1.0, 0.0, 1.0, [0.0; 4]);
        assert!(d.engine.stalled);

        let mut d = in_gear(1);
        run(&mut d, 1.0, 0.0, 0.0, [0.0; 4]);
        assert!(!d.engine.stalled);
        assert!((d.engine.rpm() - 750.0).abs() < 20.0, "{}", d.engine.rpm());
    }

    #[test]
    fn restarts_when_the_clutch_is_pressed() {
        let mut d = in_gear(1);
        run(&mut d, 1.0, 0.0, 1.0, [0.0; 4]);
        assert!(d.engine.stalled);
        run(&mut d, 2.0, 0.0, 0.0, [0.0; 4]);
        assert!(!d.engine.stalled);
        assert!((d.engine.rpm() - 750.0).abs() < 20.0, "{}", d.engine.rpm());
    }

    #[test]
    fn rev_limiter_holds() {
        let mut d = Drivetrain::new(&coupe90());
        let mut top: f64 = 0.0;
        for _ in 0..1800 {
            d.step(DT, 1.0, 1.0, [0.0; 4]);
            top = top.max(d.engine.rpm());
        }
        assert!(top <= 6900.0, "neutral: {top}");
        assert!(d.engine.rpm() > 6400.0, "{}", d.engine.rpm());

        // In second with the wheels off the ground.
        let mut d = in_gear(2);
        let mut wheels = [0.0; 4];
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
        run(&mut d, 0.5, 0.0, 0.0, [0.0; 4]);
        d.engine.omega = 3000.0 * RPM;
        let t = d.step(DT, 1.0, 1.0, [25.0, 25.0, 30.0, 20.0]);
        let bias = t[3] / t[2];
        assert!(t[2] > 0.0 && (bias - 2.5).abs() < 1e-6, "{t:?}");
        assert_eq!((t[0], t[1]), (0.0, 0.0));
    }

    /// The torque on each wheel with all four turning at `wheels`, in first
    /// at 3,000 rpm, full throttle.
    fn pull(spec: &CarSpec, wheels: [f64; 4]) -> [f64; 4] {
        let mut d = Drivetrain::new(spec);
        d.request(1, true);
        run(&mut d, 0.5, 0.0, 0.0, [0.0; 4]);
        d.engine.omega = 3000.0 * RPM;
        d.step(DT, 1.0, 1.0, wheels)
    }

    #[test]
    fn drives_the_axles_the_spec_names() {
        let mut spec = coupe90();
        spec.drive = Drive::Front;
        let t = pull(&spec, [25.0; 4]);
        assert!(
            t[0] > 0.0 && t[0] == t[1] && t[2] == 0.0 && t[3] == 0.0,
            "{t:?}"
        );
        // All four, through an open center differential: a third of the
        // torque to the front.
        let center = |bias_ratio| crate::spec::DiffSpec {
            bias_ratio,
            preload: 0.0,
        };
        spec.drive = Drive::All {
            front: 1.0 / 3.0,
            center: center(1.0),
        };
        assert_eq!(Drivetrain::new(&spec).driven(), [true; 4]);
        let t = pull(&spec, [25.0; 4]);
        assert!(
            t[0] > 0.0 && (2.0 * t[0] / t[2] - 1.0).abs() < 1e-9,
            "{t:?}"
        );
        spec.drive = Drive::All {
            front: 1.0 / 3.0,
            center: center(3.0),
        };
        // With the front axle spinning faster, the center differential sends
        // more to the rear than its share.
        let t = pull(&spec, [27.0, 27.0, 25.0, 25.0]);
        assert!(t[0] > 0.0 && t[2] > 3.0 * t[0], "{t:?}");
    }

    #[test]
    fn shifting_needs_the_clutch_free() {
        let mut d = in_gear(1);
        assert!(!d.request(2, false));
        assert!(d.request(2, true));
        assert_eq!(d.gearbox.ratio(&d.spec.gearbox), 0.0);
        run(&mut d, 0.1, 0.0, 0.0, [0.0; 4]);
        let progress = d.gearbox.progress(&d.spec.gearbox);
        assert!(progress > 0.3 && progress < 0.6, "{progress}");
        run(&mut d, 0.2, 0.0, 0.0, [0.0; 4]);
        assert_eq!(d.gearbox.gear(), 2);
        assert_eq!(d.gearbox.progress(&d.spec.gearbox), 0.0);
    }

    #[test]
    fn reverse_waits_in_neutral_while_rolling_forward_and_over_revving_is_refused() {
        let mut d = in_gear(1);
        run(&mut d, 0.1, 0.0, 0.0, [20.0; 4]);
        assert!(!d.request(-1, true));
        run(&mut d, 0.5, 0.0, 0.0, [20.0; 4]);
        assert_eq!(d.gearbox.gear(), 0);
        assert_eq!(d.next_gear(false, DT, Asked::default(), 0.0), Some(-1));
        // Rolling forward slowly, it goes in, for the clutch to slip round.
        run(&mut d, 0.1, 0.0, 0.0, [1.0; 4]);
        assert!(d.request(-1, true));
        assert_eq!(d.next_gear(false, DT, Asked::default(), 0.0), None);
        let mut d = in_gear(4);
        run(&mut d, 0.1, 0.0, 0.0, [120.0; 4]);
        assert!(!d.request(1, true));
        assert!(d.request(3, true));
    }
}
