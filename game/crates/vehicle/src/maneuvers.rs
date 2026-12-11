//! Keyboard maneuvers: steering, throttle and brake are only ever fully on
//! or fully off, as keys are.

use crate::tests::{DT, G, GROUND};
use crate::{coupe90, Assists, Car, Controls};
use glam::DVec3;

const MPH: f64 = 0.44704;

#[derive(Clone, Copy, Default)]
struct Keys {
    left: bool,
    right: bool,
    throttle: bool,
    brake: bool,
    handbrake: bool,
}

/// The car after one step, in the frame it started in.
#[derive(Clone, Copy, Default, Debug)]
struct Sample {
    /// Since the maneuver began, s.
    t: f64,
    /// Turned since the start, rad, positive left.
    heading: f64,
    /// Along the nose, m/s².
    longitudinal: f64,
    /// Left of and along the starting line, m.
    left: f64,
    ahead: f64,
    /// Largest rear slip ratio.
    rear_spin: f64,
}

struct Rig {
    car: Car,
    assists: Assists,
    t: f64,
    heading: f64,
    origin: DVec3,
    vel: DVec3,
    throttle: bool,
}

impl Rig {
    fn new(car: Car) -> Self {
        let t = car.telemetry();
        Self {
            car,
            assists: Assists::default(),
            t: 0.0,
            heading: 0.0,
            origin: t.pos,
            vel: t.vel,
            throttle: false,
        }
    }

    fn rolling(mph: f64, gear: i8) -> Self {
        let mut car = Car::new(coupe90(), DVec3::ZERO, 0.0);
        car.roll(mph * MPH, gear);
        let mut rig = Self::new(car);
        for _ in 0..30 {
            let throttle = rig.hold(mph);
            rig.step(Keys {
                throttle,
                ..Default::default()
            });
        }
        rig.restart();
        rig
    }

    /// At rest in first gear with the engine idling.
    fn in_first() -> Self {
        let mut rig = Self::new(Car::new(coupe90(), DVec3::ZERO, 0.0));
        let first = Controls {
            gear: Some(1),
            ..Default::default()
        };
        for _ in 0..60 {
            rig.car.step(DT, &first, &rig.assists, &GROUND);
        }
        rig.restart();
        rig
    }

    /// Counts time and distance from here.
    fn restart(&mut self) {
        let t = self.car.telemetry();
        (self.t, self.origin, self.vel) = (0.0, t.pos, t.vel);
    }

    /// The throttle key a driver holding `mph` presses.
    fn hold(&mut self, mph: f64) -> bool {
        let speed = self.car.telemetry().speed / MPH;
        if speed < mph - 0.5 {
            self.throttle = true;
        } else if speed > mph + 0.5 {
            self.throttle = false;
        }
        self.throttle
    }

    fn step(&mut self, k: Keys) -> Sample {
        let on = |b: bool| f64::from(u8::from(b));
        let c = Controls {
            throttle: on(k.throttle),
            brake: on(k.brake),
            steer: on(k.left) - on(k.right),
            handbrake: k.handbrake,
            ..Default::default()
        };
        self.car.step(DT, &c, &self.assists, &GROUND);
        self.t += DT;
        let t = self.car.telemetry();
        let fwd = t.rot * DVec3::NEG_Z;
        let acc = (t.vel - self.vel) / DT;
        self.vel = t.vel;
        self.heading += self.car.body.spin.y * DT;
        let off = t.pos - self.origin;
        Sample {
            t: self.t,
            heading: self.heading,
            longitudinal: acc.dot(fwd),
            left: -off.x,
            ahead: -off.z,
            rear_spin: t.wheels[2]
                .slip_ratio
                .abs()
                .max(t.wheels[3].slip_ratio.abs()),
        }
    }

    fn run(&mut self, seconds: f64, mut keys: impl FnMut(&mut Self) -> Keys) -> Vec<Sample> {
        (0..(seconds / DT).round() as usize)
            .map(|_| {
                let k = keys(self);
                self.step(k)
            })
            .collect()
    }
}

/// When `key` first reaches `level`, between steps; the run starts at zero.
fn reach(run: &[Sample], level: f64, key: impl Fn(&Sample) -> f64) -> f64 {
    let mut last = (0.0, 0.0);
    for s in run {
        let v = key(s);
        if v >= level {
            return last.0 + (s.t - last.0) * ((level - last.1) / (v - last.1)).clamp(0.0, 1.0);
        }
        last = (s.t, v);
    }
    f64::INFINITY
}

fn most(run: &[Sample], key: impl Fn(&Sample) -> f64) -> f64 {
    run.iter().map(key).fold(f64::MIN, f64::max)
}

#[derive(Debug)]
struct Launch {
    /// Seconds from the throttle key until the car has moved 5 cm and 1 m,
    /// and until it pulls 0.2 g.
    moving: f64,
    metre: f64,
    pull: f64,
    /// Largest rear slip ratio, and how far the car strays, rad and m.
    spin: f64,
    turned: f64,
    strayed: f64,
}

fn launch(mut rig: Rig) -> Launch {
    let run = rig.run(2.0, |_| Keys {
        throttle: true,
        ..Default::default()
    });
    Launch {
        moving: reach(&run, 0.05, |s| s.ahead),
        metre: reach(&run, 1.0, |s| s.ahead),
        pull: reach(&run, 0.2 * G, |s| s.longitudinal),
        spin: most(&run, |s| s.rear_spin),
        turned: most(&run, |s| s.heading.abs()),
        strayed: most(&run, |s| s.left.abs()),
    }
}

/// Seconds from the brake key at 30 mph until the car slows at 0.5 g.
fn brake_response() -> f64 {
    let mut rig = Rig::rolling(30.0, 3);
    let run = rig.run(1.0, |_| Keys {
        brake: true,
        ..Default::default()
    });
    reach(&run, 0.5 * G, |s| -s.longitudinal)
}

#[test]
fn pedals_answer_quickly() {
    let l = launch(Rig::in_first());
    assert!(l.moving <= 0.3 && l.pull <= 0.5, "{l:?}");
    let brake = brake_response();
    assert!(brake <= 0.15, "0.5 g after {brake} s");
}

#[test]
fn launches_straight_without_much_wheelspin() {
    let l = launch(Rig::in_first());
    assert!(l.spin < 0.2 && l.turned < 0.01 && l.strayed < 0.05, "{l:?}");
}

#[test]
fn throttle_pulls_away_from_neutral() {
    let l = launch(Rig::new(Car::new(coupe90(), DVec3::ZERO, 0.0)));
    assert!(l.metre < 1.5, "{l:?}");
}
