//! How every car answers the keys at every level of help, the automatic
//! gearbox on.

use crate::cars::catalogue;
use crate::gearbox::Gearbox;
use crate::tests::{cruise, DT, G, GROUND};
use crate::{engine::RPM, Assists, Car, CarSpec, Controls, Level, Telemetry};
use glam::DVec3;
use pitstop_core::ground::{Contact, Ground, Surface};

const MPH: f64 = 0.44704;

#[derive(Clone, Copy, Default)]
struct Keys {
    /// 1 left, -1 right.
    steer: f64,
    gas: f64,
    brake: f64,
    hand: bool,
}

const GAS: Keys = Keys {
    steer: 0.0,
    gas: 1.0,
    brake: 0.0,
    hand: false,
};

/// The left key as well.
fn left(k: Keys) -> Keys {
    Keys { steer: 1.0, ..k }
}

/// A car driven on flat asphalt.
struct Run {
    car: Car,
    help: Assists,
    now: Telemetry,
    /// Along the nose and to the left over the last step, g.
    pull: f64,
    side: f64,
}

impl Run {
    /// Half a second at rest in neutral, the engine idling.
    fn at_rest(spec: &CarSpec, help: Assists) -> Self {
        let car = Car::new(spec.clone(), DVec3::ZERO, 0.0);
        let mut run = Self {
            now: car.telemetry(),
            car,
            help,
            pull: 0.0,
            side: 0.0,
        };
        run.keys(0.5, |_| Keys::default());
        run
    }

    /// Half a second at `mph`, from the lowest gear that turns the engine at
    /// under 60% of its redline.
    fn rolling(spec: &CarSpec, help: Assists, mph: f64) -> Self {
        let mut run = Self::at_rest(spec, help);
        let top = spec.gearbox.ratios.len() as i8;
        let wheel = mph * MPH / spec.rear.tire.radius / RPM;
        let calm =
            |&g: &i8| wheel * Gearbox::ratio_of(&spec.gearbox, g) < 0.6 * spec.engine.redline_rpm;
        run.car.roll(mph * MPH, (1..top).find(calm).unwrap_or(top));
        run.now = run.car.telemetry();
        run.keys(0.5, |r| r.hold(mph));
        run
    }

    fn step(&mut self, k: Keys) {
        let c = Controls {
            throttle: k.gas,
            brake: k.brake,
            steer: k.steer,
            handbrake: k.hand,
            ..Default::default()
        };
        let before = self.now.vel;
        self.car.step(DT, &c, &self.help, &GROUND);
        self.now = self.car.telemetry();
        let push = (self.now.vel - before) / DT / G;
        self.pull = push.dot(self.now.rot * DVec3::NEG_Z);
        self.side = push.dot(self.now.rot * DVec3::NEG_X);
    }

    fn keys(&mut self, seconds: f64, mut keys: impl FnMut(&Self) -> Keys) {
        for _ in 0..(seconds / DT).round() as usize {
            let k = keys(self);
            self.step(k);
        }
    }

    /// The throttle key as a driver holding `mph` works it.
    fn hold(&self, mph: f64) -> Keys {
        Keys {
            gas: f64::from(u8::from(self.mph() < mph)),
            ..Keys::default()
        }
    }

    fn mph(&self) -> f64 {
        self.now.speed / MPH
    }

    /// Degrees per second, positive left.
    fn yaw_rate(&self) -> f64 {
        self.car.body.spin.y.to_degrees()
    }

    /// How far the car points left of where it goes, degrees; past 90 either
    /// way it has spun.
    fn slide(&self) -> f64 {
        let v = self.now.rot.inverse() * self.now.vel;
        v.x.atan2(-v.z).to_degrees()
    }
}

/// The left key held at a speed held on the throttle key.
#[derive(Debug)]
struct Held {
    /// Seconds until the car turns half as fast as it does in the end, and
    /// how much faster than that it turns at first, as a share.
    answer: f64,
    over: f64,
    /// In the last second: sideways g, and the radius turned, m.
    side: f64,
    radius: f64,
    /// The most slide, degrees.
    slide: f64,
}

fn held(spec: &CarSpec, help: Assists, mph: f64, seconds: f64) -> Held {
    let mut run = Run::rolling(spec, help, mph);
    // Yaw rate, sideways g and speed.
    let (mut log, mut slide): (Vec<[f64; 3]>, f64) = (Vec::new(), 0.0);
    run.keys(seconds, |r| {
        log.push([r.yaw_rate(), r.side, r.now.speed]);
        slide = slide.max(r.slide().abs());
        left(r.hold(mph))
    });
    let last = &log[log.len() - 60..];
    let mean = |k: usize| last.iter().map(|l| l[k]).sum::<f64>() / 60.0;
    let answer = log.iter().position(|l| l[0] >= 0.5 * mean(0));
    Held {
        answer: answer.unwrap_or(log.len()) as f64 * DT,
        over: log.iter().map(|l| l[0]).fold(0.0, f64::max) / mean(0) - 1.0,
        side: mean(1),
        radius: mean(2) / mean(0).to_radians(),
        slide,
    }
}

/// The most sideways g any fixed angle of the wheels gives at `mph`.
fn best_side(spec: &CarSpec, help: Assists, mph: f64) -> f64 {
    let help = Assists {
        steering: false,
        counter_steer: false,
        trail: false,
        stability: false,
        ..help
    };
    let at = |k: i32| {
        let mut run = Run::rolling(spec, help, mph);
        let steer = 0.16 * f64::from(k) / 20.0 / spec.steering.max_angle;
        let keys = |r: &Run| Keys {
            steer,
            ..r.hold(mph)
        };
        run.keys(3.0, keys);
        let (mut side, mut slide) = (0.0, 0.0_f64);
        run.keys(1.0, |r| {
            side += r.side / 60.0;
            slide = slide.max(r.slide().abs());
            keys(r)
        });
        if slide < 15.0 {
            side
        } else {
            0.0
        }
    };
    (5..=20).map(at).fold(0.0, f64::max)
}

/// Out of a corner: from 70 mph on the brake to 30, a second with nothing
/// pressed, then the throttle key.
#[derive(Debug)]
struct Exit {
    /// Seconds from the key until the car pulls 0.2 g, and to 60 mph.
    pulls: f64,
    sixty: f64,
    /// The gear at the key, and how long it is kept, s.
    gear: i8,
    kept: f64,
    /// The most revs on the brake, as a share of the redline.
    revs: f64,
}

fn exit(spec: &CarSpec, help: Assists) -> Exit {
    let mut run = Run::rolling(spec, help, 70.0);
    run.keys(4.0, |r| r.hold(70.0));
    let mut revs = 0.0_f64;
    while run.mph() > 30.0 {
        run.step(Keys {
            brake: 1.0,
            ..Keys::default()
        });
        revs = revs.max(run.now.rpm / spec.engine.redline_rpm);
    }
    run.keys(1.0, |_| Keys::default());
    let gear = run.now.gear;
    let (mut t, mut pulls, mut kept) = (0.0, 0.0, 0.0);
    while run.mph() < 60.0 {
        run.step(GAS);
        t += DT;
        if pulls == 0.0 && run.pull > 0.2 {
            pulls = t;
        }
        if kept == 0.0 && run.now.gear != gear {
            kept = t;
        }
    }
    Exit {
        pulls,
        sixty: t,
        gear,
        kept: if kept > 0.0 { kept } else { t },
        revs,
    }
}

/// Cruising at 65 mph on a steady foot, the gear and the revs; then the
/// throttle key, seconds to 85 mph.
fn passing(spec: &CarSpec, help: Assists) -> (i8, f64, f64) {
    let mut run = Run::rolling(spec, help, 65.0);
    run.keys(15.0, |r| Keys {
        gas: cruise(&r.now, 65.0 * MPH),
        ..Keys::default()
    });
    let (gear, rpm, mut t) = (run.now.gear, run.now.rpm, 0.0);
    while run.mph() < 85.0 {
        run.step(GAS);
        t += DT;
    }
    (gear, rpm, t)
}

/// The right key for 1.5 s at `mph`, then the left: seconds until the car
/// corners at 72% of its tires' friction the other way, and the most slide.
fn flick(spec: &CarSpec, help: Assists, mph: f64) -> (f64, f64) {
    let mut run = Run::rolling(spec, help, mph);
    run.keys(1.5, |r| Keys {
        steer: -1.0,
        ..r.hold(mph)
    });
    let (mut t, mut there, mut slide) = (0.0, f64::INFINITY, 0.0_f64);
    run.keys(3.0, |r| {
        slide = slide.max(r.slide().abs());
        if there.is_infinite() && r.side > 0.72 * spec.front.tire.mu_y {
            there = t;
        }
        t += DT;
        left(r.hold(mph))
    });
    (there, slide)
}

/// Meters to the side two seconds after a 60 ms tap of the left key.
fn tap(spec: &CarSpec, help: Assists, mph: f64) -> f64 {
    let mut run = Run::rolling(spec, help, mph);
    let (at, across) = (run.now.pos, run.now.rot * DVec3::NEG_X);
    run.keys(4.0 * DT, |r| left(r.hold(mph)));
    run.keys(2.0, |r| r.hold(mph));
    (run.now.pos - at).dot(across)
}

/// Degrees of slide added within two seconds by the brake key, or by letting
/// the throttle go, with the left key held in a corner at `mph`.
fn upset(spec: &CarSpec, help: Assists, mph: f64, brake: f64) -> f64 {
    let mut run = Run::rolling(spec, help, mph);
    run.keys(2.5, |r| left(r.hold(mph)));
    let before = run.slide().abs();
    let mut most = before;
    run.keys(2.0, |r| {
        // At a crawl on full lock the body points in by geometry alone.
        if r.now.speed > 8.0 {
            most = most.max(r.slide().abs());
        }
        left(Keys {
            brake,
            ..Keys::default()
        })
    });
    most - before
}

/// The helpers of today and of each level, the automatic gearbox on.
fn helps() -> [(&'static str, Assists); 4] {
    let today = Assists {
        auto_shift: true,
        ..Assists::default()
    };
    let [street, sport, simulation] = Level::ALL.map(Level::assists);
    [
        ("today", today),
        ("Street", street),
        ("Sport", sport),
        ("Simul.", simulation),
    ]
}

/// Every car a player can drive, by its id.
fn cars() -> Vec<(&'static str, CarSpec)> {
    catalogue()
        .iter()
        .filter(|c| !c.fixture)
        .map(|c| (c.id.as_str(), c.spec()))
        .collect()
}

/// Checks every car at every level, each car on a thread of its own.
fn each(check: impl Fn(&str, &CarSpec, Level) + Sync) {
    std::thread::scope(|s| {
        for (id, spec) in cars() {
            let check = &check;
            s.spawn(move || {
                for level in Level::ALL {
                    check(&format!("{id} at {level:?}"), &spec, level);
                }
            });
        }
    });
}

/// One limit for each level, in their order.
fn by<T: Copy>(level: Level, limits: [T; 3]) -> T {
    limits[level as usize]
}

#[test]
fn out_of_a_corner_the_engine_pulls_at_once_and_keeps_its_gear() {
    each(|who, spec, level| {
        let e = exit(spec, level.assists());
        assert!(e.pulls <= 0.12 && e.kept >= 1.0, "{who}: {e:?}");
        assert!(e.revs < 0.8, "{who} screams on the brake: {e:?}");
    });
}

#[test]
fn cruising_stays_calm_and_the_throttle_key_wakes_it() {
    each(|who, spec, level| {
        let (gear, rpm, slow) = passing(spec, helps()[0].1);
        let (now, revs, quick) = passing(spec, level.assists());
        assert!(now == gear && (revs - rpm).abs() < 50.0, "{who}: {revs}");
        assert!(quick < 0.85 * slow, "{who}: 65 to 85 mph in {quick} s");
    });
}

#[test]
fn a_held_key_corners_at_the_limit_and_no_further() {
    each(|who, spec, level| {
        let help = level.assists();
        let h = held(spec, help, 60.0, 3.0);
        let share = h.side / best_side(spec, help, 60.0);
        assert!(share > by(level, [0.95, 0.95, 0.9]), "{who}: {share}");
        assert!(h.slide < 8.0, "{who}: {h:?}");
        assert!(h.answer <= by(level, [0.3, 0.25, 0.25]), "{who}: {h:?}");
        assert!(h.over < by(level, [0.3, 0.3, 0.5]), "{who}: {h:?}");
        let tight = held(spec, help, 17.0, 4.0).radius;
        assert!(tight < by(level, [10.0, 8.0, 8.0]), "{who}: {tight} m");
        let fast = held(spec, help, 130.0, 2.0).slide;
        assert!(fast < by(level, [8.0, 8.0, 25.0]), "{who}: {fast}");
    });
}

#[test]
fn flicks_and_taps_stay_in_hand() {
    each(|who, spec, level| {
        let (t, slide) = flick(spec, level.assists(), 70.0);
        assert!(
            t <= 0.75 && slide < by(level, [10.0, 10.0, 45.0]),
            "{who}: right to left in {t} s, {slide} degrees"
        );
        let across = tap(spec, level.assists(), 60.0);
        assert!((0.03..0.25).contains(&across), "{who}: a tap, {across} m");
    });
}

#[test]
fn the_brake_or_a_lift_alone_starts_no_slide() {
    each(|who, spec, level| {
        for brake in [0.0, 1.0] {
            let more = upset(spec, level.assists(), 40.0, brake);
            let most = by(level, [3.0, 6.0, 12.0]);
            assert!(more < most, "{who}, brake {brake}: {more} degrees");
        }
    });
}

/// A road that climbs at 6% from x = 40 m and falls again from 140 m, with a
/// curb 15 cm high to run up at 0.
struct Rough;

impl Ground for Rough {
    fn contact(&self, x: f64, _: f64, _: f64) -> Option<Contact> {
        let (up, down) = ((x - 40.0).clamp(0.0, 100.0), (x - 140.0).clamp(0.0, 100.0));
        let slope = if up > 0.0 && down < 100.0 {
            0.06 * if down > 0.0 { -1.0 } else { 1.0 }
        } else {
            0.0
        };
        Some(Contact {
            height: 0.06 * (up - down) + if x > 0.0 { 0.15 } else { 0.0 },
            normal: DVec3::new(-slope, 1.0, 0.0).normalize(),
            surface: Surface::Asphalt,
        })
    }
}

#[test]
fn a_curb_and_a_crest_at_speed_leave_it_on_its_wheels() {
    each(|who, spec, level| {
        for mph in [100.0, 150.0] {
            let from = DVec3::new(-20.0, 0.0, 0.0);
            let mut car = Car::new(spec.clone(), from, -std::f64::consts::FRAC_PI_2);
            car.roll(mph * MPH, spec.gearbox.ratios.len() as i8);
            let mut upright = 1.0_f64;
            for _ in 0..360 {
                let c = Controls {
                    throttle: 0.5,
                    ..Default::default()
                };
                car.step(DT, &c, &level.assists(), &Rough);
                upright = upright.min((car.telemetry().rot * DVec3::Y).y);
            }
            let t = car.telemetry();
            assert!(
                upright > 0.9 && t.speed > 0.6 * mph * MPH && t.wheels.iter().all(|w| w.contact),
                "{who} at {mph} mph: leaned to {upright}, {t:?}"
            );
        }
    });
}
