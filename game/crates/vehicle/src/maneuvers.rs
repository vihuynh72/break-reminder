//! Keyboard maneuvers: steering, throttle and brake are only ever fully on
//! or fully off, as keys are. Print every figure with
//! `cargo test -p pitstop-vehicle -- --ignored report --nocapture`.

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
    /// Along the nose, m/s.
    speed: f64,
    /// rad/s, positive left.
    yaw_rate: f64,
    /// Turned since the start, rad, positive left.
    heading: f64,
    /// Body slip: travel left of the nose, rad.
    slip: f64,
    /// Sideways, positive left, and along the nose, m/s².
    lateral: f64,
    longitudinal: f64,
    /// Road wheel angle, rad, positive left.
    steer: f64,
    /// Left of and along the starting line, m.
    left: f64,
    ahead: f64,
    /// Front tires' mean slip angle, rad.
    front_slip: f64,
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
        let (fwd, left) = (t.rot * DVec3::NEG_Z, t.rot * DVec3::NEG_X);
        let acc = (t.vel - self.vel) / DT;
        self.vel = t.vel;
        let yaw_rate = self.car.body.spin.y;
        self.heading += yaw_rate * DT;
        let off = t.pos - self.origin;
        Sample {
            t: self.t,
            speed: t.vel.dot(fwd),
            yaw_rate,
            heading: self.heading,
            slip: t.vel.dot(left).atan2(t.vel.dot(fwd).abs().max(0.1)),
            lateral: acc.dot(left),
            longitudinal: acc.dot(fwd),
            steer: t.steer,
            left: -off.x,
            ahead: -off.z,
            front_slip: (t.wheels[0].slip_angle.abs() + t.wheels[1].slip_angle.abs()) / 2.0,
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

fn mean(run: &[Sample], key: impl Fn(&Sample) -> f64) -> f64 {
    run.iter().map(key).sum::<f64>() / run.len() as f64
}

fn most(run: &[Sample], key: impl Fn(&Sample) -> f64) -> f64 {
    run.iter().map(key).fold(f64::MIN, f64::max)
}

/// How quickly a held steering key turns the wheels and the car.
#[derive(Debug)]
struct Response {
    /// Seconds to 70% of the lock the helper allows, and to half the
    /// steady yaw rate.
    wheels: f64,
    yaw: f64,
    /// Road wheel angle held, rad.
    lock: f64,
    /// Peak yaw rate over the steady one, less one.
    overshoot: f64,
    /// Steady sideways acceleration, g, and front slip angle, rad.
    g: f64,
    front_slip: f64,
}

fn step_steer(mph: f64, gear: i8) -> Response {
    let mut rig = Rig::rolling(mph, gear);
    let run = rig.run(3.0, |r| Keys {
        left: true,
        throttle: r.hold(mph),
        ..Default::default()
    });
    let tail = &run[run.len() - 60..];
    let lock = mean(tail, |s| s.steer);
    let yaw_rate = mean(tail, |s| s.yaw_rate);
    Response {
        wheels: reach(&run, 0.7 * lock, |s| s.steer),
        yaw: reach(&run, 0.5 * yaw_rate, |s| s.yaw_rate),
        lock,
        overshoot: most(&run, |s| s.yaw_rate) / yaw_rate - 1.0,
        g: mean(tail, |s| s.lateral) / G,
        front_slip: mean(tail, |s| s.front_slip),
    }
}

/// The road wheel angle that corners hardest at `mph`, rad, and the
/// sideways acceleration it gives, g, with the steering helpers off.
fn usable_lock(mph: f64, gear: i8, most_angle: f64) -> (f64, f64) {
    let mut best = (0.0, 0.0);
    for i in 1..=40 {
        let angle = most_angle * f64::from(i) / 40.0;
        let mut rig = Rig::rolling(mph, gear);
        rig.assists = Assists {
            steering: false,
            counter_steer: false,
            stability: false,
            ..rig.assists
        };
        let steer = angle / rig.car.spec.steering.max_angle;
        let mut run = Vec::new();
        for _ in 0..180 {
            let throttle = if rig.hold(mph) { 1.0 } else { 0.0 };
            let c = Controls {
                throttle,
                steer,
                ..Default::default()
            };
            rig.car.step(DT, &c, &rig.assists, &GROUND);
            let t = rig.car.telemetry();
            let acc = (t.vel - rig.vel) / DT;
            rig.vel = t.vel;
            run.push(acc.dot(t.rot * DVec3::NEG_X));
        }
        let g = run[120..].iter().sum::<f64>() / 60.0 / G;
        if g > best.1 {
            best = (angle, g);
        }
    }
    best
}

/// Holding the key, then letting go.
#[derive(Debug)]
struct Release {
    /// Seconds from letting go until the wheels are within 10% of center,
    /// and until the heading stops changing.
    center: f64,
    settle: f64,
    /// Yaw rate the other way after letting go, as a share of the held one.
    weave: f64,
}

fn release(mph: f64, gear: i8) -> Release {
    let mut rig = Rig::rolling(mph, gear);
    let held = rig.run(2.0, |r| Keys {
        left: true,
        throttle: r.hold(mph),
        ..Default::default()
    });
    let (lock, yaw) = (held.last().unwrap().steer, held.last().unwrap().yaw_rate);
    rig.restart();
    let run = rig.run(3.0, |r| Keys {
        throttle: r.hold(mph),
        ..Default::default()
    });
    Release {
        center: reach(&run, -0.1 * lock, |s| -s.steer.abs()),
        settle: settle(&run),
        weave: most(&run, |s| -s.yaw_rate) / yaw,
    }
}

/// When the heading stops changing for good, s from the run's start.
fn settle(run: &[Sample]) -> f64 {
    run.iter()
        .rev()
        .find(|s| s.yaw_rate.abs() > 0.025)
        .map_or(0.0, |s| s.t)
}

/// Sideways acceleration traffic takes junction turns at, m/s².
const TRAFFIC_TURN: f64 = 3.0;

/// The speed traffic takes a junction turn of `radius` m at, mph.
fn junction_mph(radius: f64) -> f64 {
    (TRAFFIC_TURN * radius).sqrt() / MPH
}

/// The key held through a junction turn at the speed traffic takes it.
#[derive(Debug)]
struct Held {
    /// The radius the car turns, m.
    radius: f64,
    /// Front slip angle over the tire's peak once turning.
    scrub: f64,
}

fn junction_held(radius: f64) -> Held {
    let mph = junction_mph(radius);
    let mut rig = Rig::rolling(mph, 2);
    let peak = rig.car.spec.front.tire.peak_angle.atan();
    let held = rig.run(3.0, |r| Keys {
        left: true,
        throttle: r.hold(mph),
        ..Default::default()
    });
    let tail = &held[held.len() - 60..];
    Held {
        radius: mean(tail, |s| s.speed) / mean(tail, |s| s.yaw_rate),
        scrub: mean(tail, |s| s.front_slip) / peak,
    }
}

/// A 90 degree left turn of `radius` m at a junction, driven on the keys at
/// the speed traffic takes it by a player who looks ahead to the line, holds
/// the key while the car turns too little to meet it there and lets go once
/// it turns enough, reacting 0.2 s late and holding a key at least 0.1 s.
#[derive(Debug)]
struct ByKeys {
    /// The farthest the car strays from the line, m, and how many times a
    /// key goes down.
    off: f64,
    presses: usize,
}

fn junction_by_keys(radius: f64) -> ByKeys {
    const REACT: usize = 12;
    const MIN_HOLD: usize = 6;
    // The line, a point every 0.1 m in (ahead, left): 10 m straight, the
    // quarter circle, then straight on.
    let straight = 10.0;
    let mut line: Vec<(f64, f64)> = (0..100).map(|k| (f64::from(k) * 0.1, 0.0)).collect();
    let arc = (radius * std::f64::consts::FRAC_PI_2 / 0.1) as usize;
    for k in 0..arc {
        let a = k as f64 * 0.1 / radius;
        line.push((straight + radius * a.sin(), radius * (1.0 - a.cos())));
    }
    line.extend((0..300).map(|k| (straight + radius, radius + f64::from(k) * 0.1)));
    let nearest = |s: &Sample| {
        let d = |&(a, l): &(f64, f64)| (a - s.ahead).hypot(l - s.left);
        let k = (0..line.len())
            .min_by(|&i, &j| d(&line[i]).total_cmp(&d(&line[j])))
            .unwrap();
        (k, d(&line[k]))
    };
    let mph = junction_mph(radius);
    let mut rig = Rig::rolling(mph, 2);
    let mut seen = vec![Sample::default(); REACT];
    let (mut key, mut held, mut presses, mut off) = (0, MIN_HOLD, 0, 0.0_f64);
    while rig.t < 3.0 + 1.5 * radius / (mph * MPH) {
        // What the player sees now, they act on a reaction time later.
        let s = seen[seen.len() - REACT];
        let (k, _) = nearest(&s);
        let look = ((1.0 * s.speed).max(4.0) / 0.1) as usize;
        let (a, l) = line[(k + look).min(line.len() - 1)];
        let (da, dl) = (a - s.ahead, l - s.left);
        let alpha = dl.atan2(da) - s.heading;
        let need = 2.0 * alpha.sin() / da.hypot(dl);
        let now = s.yaw_rate / s.speed.max(0.1);
        let want = if need - now > 0.02 {
            1
        } else if need - now < -0.02 {
            -1
        } else {
            0
        };
        if want != key && held >= MIN_HOLD {
            presses += usize::from(want != 0);
            (key, held) = (want, 0);
        }
        held += 1;
        let throttle = rig.hold(mph);
        let s = rig.step(Keys {
            left: key > 0,
            right: key < 0,
            throttle,
            ..Default::default()
        });
        seen.push(s);
        off = off.max(nearest(&s).1);
    }
    ByKeys { off, presses }
}

#[derive(Debug)]
struct LaneChange {
    /// Seconds from the last key release until the heading stops changing.
    settle: f64,
    /// Yaw rate back the other way after the last release, as a share of
    /// the peak while straightening.
    overshoot: f64,
    /// Largest body slip, rad.
    slip: f64,
    /// Where the car is once settled, m left, and its heading then, rad.
    offset: f64,
    heading: f64,
    /// Whether every phase finished in time.
    done: bool,
}

/// How far ahead the driver looks when letting go of a key, s.
const LEAD: f64 = 0.15;

/// Left until nearly halfway across a 3.5 m lane, right until nearly
/// straight, let go.
fn lane_change(mph: f64, gear: i8) -> LaneChange {
    let mut rig = Rig::rolling(mph, gear);
    let mut run = Vec::new();
    let mut done = true;
    let across = |s: &Sample| s.left + s.speed * s.heading.sin() * LEAD >= 1.75;
    let straight = |s: &Sample| s.heading + s.yaw_rate * LEAD <= 0.0;
    for (left, until) in [
        (true, &across as &dyn Fn(&Sample) -> bool),
        (false, &straight),
    ] {
        let mut n = 0;
        loop {
            let throttle = rig.hold(mph);
            let s = rig.step(Keys {
                left,
                right: !left,
                throttle,
                ..Default::default()
            });
            run.push(s);
            n += 1;
            if until(&s) {
                break;
            }
            if n > 300 {
                done = false;
                break;
            }
        }
    }
    let straightening = run
        .iter()
        .rev()
        .take_while(|s| s.yaw_rate < 0.0 || s.heading > 0.0)
        .fold(0.0_f64, |m, s| m.max(-s.yaw_rate));
    let released = rig.t;
    let after = rig.run(3.0, |r| Keys {
        throttle: r.hold(mph),
        ..Default::default()
    });
    run.extend(&after);
    let settled = settle(&after);
    let end = after.iter().find(|s| s.t >= settled).unwrap_or(&after[0]);
    LaneChange {
        settle: settled - released,
        overshoot: most(&after, |s| s.yaw_rate) / straightening,
        slip: most(&run, |s| s.slip.abs()),
        offset: end.left,
        heading: end.heading,
        done,
    }
}

#[derive(Debug)]
struct FullLock {
    /// Mean sideways acceleration after the first half second, g.
    g: f64,
    /// Largest front slip angle over the tire's peak, and body slip, rad.
    scrub: f64,
    slip: f64,
}

fn full_lock(mph: f64, gear: i8) -> FullLock {
    let mut rig = Rig::rolling(mph, gear);
    let peak = rig.car.spec.front.tire.peak_angle.atan();
    let run = rig.run(2.0, |r| Keys {
        left: true,
        throttle: r.hold(mph),
        ..Default::default()
    });
    FullLock {
        g: mean(&run[30..], |s| s.lateral) / G,
        scrub: most(&run, |s| s.front_slip) / peak,
        slip: most(&run, |s| s.slip.abs()),
    }
}

#[derive(Debug)]
struct MidCorner {
    /// Yaw rate times speed, g, which is the sideways acceleration while
    /// the car follows its nose and grows past the grip when it spins, and
    /// body slip, rad, while cornering on the throttle.
    turn: f64,
    slip: f64,
    /// The most of each over the two seconds after lifting or braking.
    turn_after: f64,
    slip_after: f64,
}

fn mid_corner(mph: f64, brake: bool) -> MidCorner {
    let mut rig = Rig::rolling(mph, 3);
    let run = rig.run(2.5, |r| Keys {
        left: true,
        throttle: r.hold(mph),
        ..Default::default()
    });
    let tail = &run[run.len() - 30..];
    let after = rig.run(2.0, |_| Keys {
        left: true,
        brake,
        ..Default::default()
    });
    let turn = |s: &Sample| (s.yaw_rate * s.speed).abs() / G;
    // Slowing to a crawl at full lock the body slips by geometry alone.
    let rolling: Vec<Sample> = after.into_iter().filter(|s| s.speed > 8.0).collect();
    MidCorner {
        turn: mean(tail, turn),
        slip: mean(tail, |s| s.slip.abs()),
        turn_after: most(&rolling, turn),
        slip_after: most(&rolling, |s| s.slip.abs()),
    }
}

#[derive(Debug)]
struct Handbrake {
    /// Largest body slip while the tail is out, rad.
    slip: f64,
    /// Turned in all, rad, and seconds from letting go until the heading
    /// stops changing.
    turned: f64,
    settle: f64,
}

fn handbrake_turn() -> Handbrake {
    let mph = 25.0;
    let mut rig = Rig::rolling(mph, 2);
    // The key takes 0.3 s to build the lock, then about 0.4 s held there.
    let mut run = rig.run(0.7, |_| Keys {
        left: true,
        handbrake: true,
        ..Default::default()
    });
    let released = rig.t;
    let after = rig.run(3.0, |_| Keys::default());
    run.extend(&after);
    Handbrake {
        slip: most(&run, |s| s.slip.abs()),
        turned: after.last().unwrap().heading,
        settle: settle(&after) - released,
    }
}

/// A handbrake turn at 25 mph caught on the keys with the counter-steer
/// helper off: a player reacting 0.2 s late steers toward where the car is
/// going while it slides more than 0.05 rad and the tail still swings out.
#[derive(Debug)]
struct Caught {
    /// Largest body slip once the handbrake is let go, rad; seconds until
    /// the heading stops changing; how far round the car has turned, rad.
    slip: f64,
    settle: f64,
    turned: f64,
}

fn caught_on_the_keys() -> Caught {
    const REACT: usize = 12;
    let mph = 25.0;
    let mut rig = Rig::rolling(mph, 2);
    rig.assists = Assists {
        counter_steer: false,
        ..rig.assists
    };
    let mut seen = rig.run(0.6, |_| Keys {
        left: true,
        handbrake: true,
        ..Default::default()
    });
    let released = rig.t;
    let mut after = Vec::new();
    while rig.t < released + 3.0 {
        // Toward where the car is going while the tail still swings out.
        let seen_then = seen[seen.len() - REACT];
        let (slip, growing) = (seen_then.slip, seen_then.slip * seen_then.yaw_rate < 0.0);
        let s = rig.step(Keys {
            left: growing && slip > 0.05,
            right: growing && slip < -0.05,
            ..Default::default()
        });
        seen.push(s);
        after.push(s);
    }
    Caught {
        slip: most(&after, |s| s.slip.abs()),
        settle: settle(&after) - released,
        turned: after.last().unwrap().heading,
    }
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

/// A tap of the steering key for `seconds` while holding `mph`.
#[derive(Debug)]
struct Tap {
    /// Road wheel angle after the first step, as a share of the lock the
    /// key steers to.
    first: f64,
    /// How far left the car has moved two seconds on, m.
    across: f64,
}

fn tap(mph: f64, gear: i8, seconds: f64) -> Tap {
    let mut rig = Rig::rolling(mph, gear);
    let lock = crate::input::lock(&rig.car.spec, mph * MPH);
    let steps = (seconds / DT).round() as usize;
    let mut k = 0;
    let run = rig.run(2.0, |r| {
        k += 1;
        Keys {
            left: k <= steps,
            throttle: r.hold(mph),
            ..Default::default()
        }
    });
    let end = run.last().unwrap();
    Tap {
        first: run[0].steer / lock,
        across: end.left,
    }
}

#[test]
#[ignore]
fn report() {
    for (mph, gear) in [(15.0, 2), (30.0, 3), (60.0, 4)] {
        eprintln!("step steer at {mph} mph: {:?}", step_steer(mph, gear));
    }
    for (mph, gear, most) in [(30.0, 3, 0.35), (60.0, 4, 0.2)] {
        let (angle, g) = usable_lock(mph, gear, most);
        eprintln!("usable lock at {mph} mph: {angle:.4} rad, {g:.2} g");
    }
    for (mph, gear) in [(15.0, 2), (30.0, 3), (60.0, 4)] {
        eprintln!("release at {mph} mph: {:?}", release(mph, gear));
    }
    for (mph, gear) in [(30.0, 3), (45.0, 3), (50.0, 3), (70.0, 4)] {
        eprintln!("lane change at {mph} mph: {:?}", lane_change(mph, gear));
    }
    for (mph, gear) in [(15.0, 2), (30.0, 3), (60.0, 4)] {
        eprintln!("60 ms tap at {mph} mph: {:?}", tap(mph, gear, 0.06));
    }
    for radius in [6.0, 9.0, 12.0, 16.0, 25.0] {
        eprintln!(
            "junction turn of {radius} m at {:.1} mph: key held {:?}; on the keys {:?}",
            junction_mph(radius),
            junction_held(radius),
            junction_by_keys(radius)
        );
    }
    eprintln!("full lock at 60 mph: {:?}", full_lock(60.0, 4));
    eprintln!("lift at 40 mph: {:?}", mid_corner(40.0, false));
    eprintln!("brake at 40 mph: {:?}", mid_corner(40.0, true));
    eprintln!("launch in first: {:?}", launch(Rig::in_first()));
    let neutral = Rig::new(Car::new(coupe90(), DVec3::ZERO, 0.0));
    eprintln!("launch in neutral: {:?}", launch(neutral));
    eprintln!("brake to 0.5 g at 30 mph: {:.3} s", brake_response());
    eprintln!("handbrake turn: {:?}", handbrake_turn());
    eprintln!("slide caught on the keys: {:?}", caught_on_the_keys());
}

#[test]
fn a_tap_steers_a_little_and_a_held_key_builds_to_the_lock() {
    // The wheels move on the first step a key is down, but a 60 ms tap
    // moves the car well under a lane sideways in the two seconds after.
    for (mph, gear, wheels) in [(15.0, 2, 0.25), (30.0, 3, 0.25), (60.0, 4, 0.35)] {
        let t = tap(mph, gear, 0.06);
        assert!(t.first > 0.0 && t.across.abs() < 0.25, "{mph} mph: {t:?}");
        let r = step_steer(mph, gear);
        assert!(
            r.wheels <= wheels && r.yaw <= 0.3 && r.overshoot < 0.3,
            "{mph} mph: {r:?}"
        );
    }
}

#[test]
fn lock_at_speed_uses_the_front_tires_to_their_peak() {
    for (mph, gear, most) in [(30.0, 3, 0.35), (60.0, 4, 0.2)] {
        let r = step_steer(mph, gear);
        let peak = coupe90().front.tire.peak_angle.atan();
        let (angle, g) = usable_lock(mph, gear, most);
        assert!(
            (0.85..1.3).contains(&(r.lock / angle)) && r.g > 0.95 * g,
            "{mph} mph: lock {r:?} against {angle} rad giving {g} g"
        );
        assert!(
            (0.8..1.3).contains(&(r.front_slip / peak)),
            "{mph} mph: {r:?}"
        );
    }
}

#[test]
fn a_key_held_through_a_junction_turn_follows_it() {
    // Right turns of about 9 m and left turns of 12 to 16 m, at the speed
    // traffic takes them: slightly tight, so letting go a little early
    // straightens out in the lane, and without scrubbing the front tires.
    for radius in [9.0, 12.0, 16.0] {
        let h = junction_held(radius);
        assert!(
            (0.7..1.0).contains(&(h.radius / radius)) && h.scrub < 0.5,
            "{radius} m: {h:?}"
        );
    }
    // Slower than a walk the lock is full, for parking and turning round.
    let full = junction_held(1.0);
    assert!(full.radius < 5.0, "{full:?}");
}

#[test]
fn letting_go_recentres_and_settles() {
    for (mph, gear) in [(15.0, 2), (30.0, 3), (60.0, 4)] {
        let r = release(mph, gear);
        assert!(
            r.center <= 0.3 && r.settle <= 1.0 && r.weave < 0.1,
            "{mph} mph: {r:?}"
        );
    }
}

#[test]
fn lane_changes_settle_without_weaving() {
    for (mph, gear) in [(30.0, 3), (50.0, 3), (70.0, 4)] {
        let l = lane_change(mph, gear);
        assert!(
            l.done && l.settle <= 1.5 && l.overshoot < 0.2 && l.slip < 0.1,
            "{mph} mph: {l:?}"
        );
        assert!(
            (2.5..7.0).contains(&l.offset) && l.heading.abs() < 0.1,
            "{mph} mph: {l:?}"
        );
    }
}

#[test]
fn full_lock_at_60_mph_holds_the_grip() {
    let f = full_lock(60.0, 4);
    assert!(f.g > 0.85 && f.scrub < 1.5 && f.slip < 0.1, "{f:?}");
}

#[test]
fn no_snap_oversteer_lifting_or_braking_mid_corner() {
    for brake in [false, true] {
        let m = mid_corner(40.0, brake);
        assert!(
            m.turn > 0.8 && m.turn_after < 1.15 && m.slip_after < m.slip.max(0.05) + 0.05,
            "brake {brake}: {m:?}"
        );
    }
}

#[test]
fn handbrake_turn_steps_out_and_recovers() {
    let h = handbrake_turn();
    assert!(
        h.slip > 0.15 && h.settle < 1.5 && h.turned.abs() < 1.5,
        "{h:?}"
    );
}

#[test]
fn a_slide_is_caught_on_the_keys_without_the_counter_steer_helper() {
    let c = caught_on_the_keys();
    assert!(
        c.slip < 0.3 && c.settle < 1.0 && (0.0..1.0).contains(&c.turned),
        "{c:?}"
    );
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
