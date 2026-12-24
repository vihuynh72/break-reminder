//! Whole-car tests against published figures.

use crate::engine::RPM;
use crate::gearbox::Gearbox;
use crate::{cars::catalogue, coupe90, input, Assists, Car, CarSpec, Controls, Telemetry, Tune};
use glam::{DQuat, DVec3};
use pitstop_core::ground::{Contact, FlatGround, Ground, Surface};
use std::cell::Cell;

pub const DT: f64 = 1.0 / 60.0;
pub const GROUND: FlatGround = FlatGround(0.0);
pub const G: f64 = 9.81;

/// Throttle that holds `target` speed.
pub fn cruise(t: &Telemetry, target: f64) -> f64 {
    (0.4 + 0.5 * (target - t.speed)).clamp(0.0, 1.0)
}

pub fn forward(t: &Telemetry) -> DVec3 {
    t.rot * DVec3::NEG_Z
}

#[test]
fn rests_without_creeping() {
    let start = DVec3::new(10.0, 0.0, -20.0);
    let mut car = Car::new(coupe90(), start, 0.7);
    let mut heights = Vec::new();
    for i in 0..600 {
        car.step(DT, &Controls::default(), &Assists::default(), &GROUND);
        if i >= 540 {
            heights.push(car.telemetry().wheels[0].center.y);
        }
    }
    let t = car.telemetry();
    assert!(t.speed < 0.01, "creeping at {} m/s", t.speed);
    let spread = heights.iter().fold(0.0_f64, |m, &h| m.max(h))
        - heights.iter().fold(1.0_f64, |m, &h| m.min(h));
    assert!(spread < 0.001, "ride height moves {spread} m");
    assert!((t.pos - start).length() < 0.01, "{}", t.pos);
    assert!(!t.stalled && (t.rpm - 750.0).abs() < 20.0, "{} rpm", t.rpm);
}

#[test]
fn straight_at_speed() {
    let target = 150.0 * 0.44704;
    let mut car = Car::new(coupe90(), DVec3::ZERO, 0.0);
    car.roll(target, 5);
    let (origin, dir) = (car.telemetry().pos, forward(&car.telemetry()));
    let mut drift: f64 = 0.0;
    for _ in 0..600 {
        let throttle = cruise(&car.telemetry(), target);
        car.step(
            DT,
            &Controls {
                throttle,
                ..Default::default()
            },
            &Assists::OFF,
            &GROUND,
        );
        let off = car.telemetry().pos - origin;
        drift = drift.max((off - dir * off.dot(dir)).length());
    }
    let t = car.telemetry();
    assert!(drift < 0.5, "drifted {drift} m");
    assert!((t.speed - target).abs() < 1.0, "{} m/s", t.speed);
}

#[test]
fn skidpad() {
    let target = 20.0;
    let mut car = Car::new(coupe90(), DVec3::ZERO, 0.0);
    car.roll(target, 3);
    let (mut lateral, mut peak) = (0.0, 0.0_f64);
    let mut vel = car.telemetry().vel;
    for i in 0..1500 {
        let t = car.telemetry();
        let steer = (i as f64 / 1200.0).min(1.0) * 0.4;
        let controls = Controls {
            throttle: cruise(&t, target),
            steer,
            ..Default::default()
        };
        car.step(DT, &controls, &Assists::OFF, &GROUND);
        let t = car.telemetry();
        let a = ((t.vel - vel) / DT).dot(t.rot * DVec3::X);
        vel = t.vel;
        lateral += (a.abs() - lateral) * DT / 0.5;
        peak = peak.max(lateral);
    }
    let g = peak / G;
    assert!((0.90..=1.00).contains(&g), "peak lateral {g} g");
}

/// Distance and heading change from `speed` to rest under full brake.
fn stop(assists: &Assists, speed: f64, steer: f64) -> (f64, f64) {
    let mut car = Car::new(coupe90(), DVec3::ZERO, 0.0);
    car.roll(speed, 3);
    let (start, dir) = (car.telemetry().pos, forward(&car.telemetry()));
    let brake = Controls {
        brake: 1.0,
        clutch: 1.0,
        steer,
        ..Default::default()
    };
    for _ in 0..1200 {
        car.step(DT, &brake, assists, &GROUND);
        if car.telemetry().speed < 0.05 {
            break;
        }
    }
    let t = car.telemetry();
    let turned = dir.cross(forward(&t)).y.asin();
    ((t.pos - start).dot(dir), turned)
}

#[test]
fn brakes_60_to_0() {
    let (distance, _) = stop(&Assists::default(), 60.0 * 0.44704, 0.0);
    assert!((33.0..=38.0).contains(&distance), "{distance} m");
}

#[test]
fn abs_keeps_steering() {
    let (_, with) = stop(&Assists::default(), 30.0, 0.5);
    let (_, without) = stop(
        &Assists {
            abs: false,
            ..Assists::default()
        },
        30.0,
        0.5,
    );
    assert!(with > 0.3, "turned {with} rad with ABS");
    assert!(with > 2.0 * without.abs(), "with {with}, without {without}");
}

#[test]
fn auto_clutch_never_stalls() {
    let mut car = Car::new(coupe90(), DVec3::ZERO, 0.0);
    car.roll(25.0, 5);
    let brake = Controls {
        brake: 0.6,
        ..Default::default()
    };
    for _ in 0..600 {
        car.step(DT, &brake, &Assists::default(), &GROUND);
        assert!(
            !car.telemetry().stalled,
            "stalled at {} m/s",
            car.telemetry().speed
        );
    }
    let t = car.telemetry();
    assert!(
        t.speed < 0.05 && t.gear == 5,
        "{} m/s in {}",
        t.speed,
        t.gear
    );
    assert!((t.rpm - 750.0).abs() < 30.0, "{} rpm", t.rpm);
}

/// The speed the driven wheels turn the gearbox input at, rpm.
fn gearbox_rpm(car: &Car) -> f64 {
    let t = car.telemetry();
    let ratio = Gearbox::ratio_of(&car.spec.gearbox, t.gear);
    ratio * (t.wheels[2].omega + t.wheels[3].omega) / 2.0 / RPM
}

/// How far the engine runs from the gearbox input's speed, as a share.
fn clutch_slip(car: &Car) -> f64 {
    car.telemetry().rpm / gearbox_rpm(car) - 1.0
}

#[test]
fn auto_clutch_locks_at_steady_speed() {
    for throttle in [0.35, 0.7, 1.0] {
        let mut car = Car::new(coupe90(), DVec3::ZERO, 0.0);
        car.roll(23.0 * MPH, 3);
        let part = Controls {
            throttle,
            ..Default::default()
        };
        for i in 0..120 {
            car.step(DT, &part, &Assists::default(), &GROUND);
            let slip = clutch_slip(&car);
            assert!(
                slip.abs() < 0.02,
                "slipping {slip} at frame {i} with {throttle} throttle"
            );
        }
    }
}

#[test]
fn auto_clutch_locks_after_each_upshift() {
    let assists = Assists::default();
    let mut car = Car::new(coupe90(), DVec3::ZERO, 0.0);
    let first = Controls {
        gear: Some(1),
        ..Default::default()
    };
    for _ in 0..60 {
        car.step(DT, &first, &assists, &GROUND);
    }
    // Time since the last shift finished, once there has been one.
    let mut since: Option<f64> = None;
    for _ in 0..(20.0 / DT) as usize {
        let t = car.telemetry();
        // Early, as a light foot does.
        let shift_up = gearbox_rpm(&car) >= 2200.0 && t.shift_progress == 0.0 && t.gear < 4;
        let half = Controls {
            throttle: 0.5,
            shift_up,
            ..first
        };
        car.step(DT, &half, &assists, &GROUND);
        let t = car.telemetry();
        if t.shift_progress > 0.0 {
            since = Some(0.0);
            continue;
        }
        let Some(s) = since.as_mut() else { continue };
        *s += DT;
        let slip = clutch_slip(&car);
        assert!(
            *s < 0.6 || slip.abs() < 0.02,
            "slipping {slip} {s:.2} s after the shift into {}",
            t.gear
        );
        if t.gear == 4 && *s > 2.0 {
            return;
        }
    }
    panic!("never reached 4th, in {}", car.telemetry().gear);
}

#[test]
fn missed_shift_with_manual_clutch() {
    let manual = Assists {
        auto_clutch: false,
        ..Assists::default()
    };
    let mut car = Car::new(coupe90(), DVec3::ZERO, 0.0);
    car.roll(15.0, 2);
    let up = Controls {
        throttle: 0.3,
        shift_up: true,
        ..Default::default()
    };
    car.step(DT, &up, &manual, &GROUND);
    for _ in 0..30 {
        car.step(
            DT,
            &Controls {
                throttle: 0.3,
                ..Default::default()
            },
            &manual,
            &GROUND,
        );
    }
    assert_eq!(car.telemetry().gear, 2, "shifted without the clutch");

    let up = Controls {
        clutch: 1.0,
        shift_up: true,
        ..Default::default()
    };
    car.step(DT, &up, &manual, &GROUND);
    assert!(car.telemetry().shift_progress > 0.0);
    for _ in 0..30 {
        car.step(
            DT,
            &Controls {
                clutch: 1.0,
                ..Default::default()
            },
            &manual,
            &GROUND,
        );
    }
    assert_eq!(car.telemetry().gear, 3);
}

/// Counts how often a car looks at `ground`.
struct Counted<'a> {
    ground: &'a dyn Ground,
    looks: Cell<usize>,
}

impl Ground for Counted<'_> {
    fn contact(&self, x: f64, z: f64, near_y: f64) -> Option<Contact> {
        self.looks.set(self.looks.get() + 1);
        self.ground.contact(x, z, near_y)
    }
}

#[test]
fn the_game_steps_the_car_as_these_tests_do() {
    // Its step is a whole number of nanoseconds.
    for dt in [DT, 0.016_666_667] {
        let ground = Counted {
            ground: &GROUND,
            looks: Cell::new(0),
        };
        let mut car = Car::new(coupe90(), DVec3::ZERO, 0.0);
        car.step(dt, &Controls::default(), &Assists::default(), &ground);
        // Ten times, four wheels, four looks each.
        assert_eq!(ground.looks.get(), 160, "{dt} s");
    }
}

/// A road north over a curb 12 cm high and, 3 m on, down again, a crest at
/// 6%, and a hairpin round (-12, -190) back south.
struct Course;

impl Course {
    fn height(z: f64) -> f64 {
        const ROUND: f64 = 0.32;
        let off = (z + 40.0).max(-43.0 - z).max(0.0);
        let edge = 0.12 - ROUND + (ROUND * ROUND - off * off).max(0.0).sqrt();
        let crest = (-70.0 - z).clamp(0.0, 40.0) - (-110.0 - z).clamp(0.0, 40.0);
        edge.max(0.0) + 0.06 * crest
    }

    /// The point `s` m along it.
    fn at(s: f64) -> DVec3 {
        let round = 12.0 * std::f64::consts::PI;
        let (x, z) = if s < 190.0 {
            (0.0, -s)
        } else if s < 190.0 + round {
            let a = (s - 190.0) / 12.0;
            (-12.0 + 12.0 * a.cos(), -190.0 - 12.0 * a.sin())
        } else {
            (-24.0, s - round - 380.0)
        };
        DVec3::new(x, 0.0, z)
    }
}

impl Ground for Course {
    fn contact(&self, x: f64, z: f64, _: f64) -> Option<Contact> {
        // Only the way north has a curb and a crest.
        let height = |z| if x > -12.0 { Self::height(z) } else { 0.0 };
        let slope = (height(z + 0.01) - height(z - 0.01)) / 0.02;
        Some(Contact {
            height: height(z),
            normal: DVec3::new(0.0, 1.0, -slope).normalize(),
            surface: Surface::Asphalt,
        })
    }
}

/// Seconds a car needs for the course, flat out but for the hairpin, and the
/// most looks at the ground of a step.
fn lap(spec: &CarSpec, sparing: bool) -> (f64, usize) {
    let ground = Counted {
        ground: &Course,
        looks: Cell::new(0),
    };
    let help = Assists {
        auto_shift: true,
        ..Assists::default()
    };
    let mut car = Car::new(spec.clone(), DVec3::ZERO, 0.0);
    car.sparing = sparing;
    car.roll(20.0, 2);
    let (mut s, mut t, mut most) = (0.0, 0.0, 0);
    while s < 380.0 {
        let now = car.telemetry();
        while Course::at(s + 0.1).distance(now.pos.with_y(0.0))
            < Course::at(s).distance(now.pos.with_y(0.0))
        {
            s += 0.1;
        }
        let to = Course::at(s + 3.0 + 0.35 * now.speed) - now.pos.with_y(0.0);
        let to = now.rot.inverse() * to;
        let turn = (2.0 * -to.x / to.length_squared() * spec.steering.wheelbase).atan();
        // 9 m/s round the hairpin, braking at 6 m/s² for it.
        let most_speed = (81.0 + 12.0 * (188.0 - s).max(0.0)).sqrt();
        let slow = if s > 225.0 { f64::INFINITY } else { most_speed };
        let keys = Controls {
            throttle: (slow - now.speed).clamp(0.0, 1.0),
            brake: (0.5 * (now.speed - slow)).clamp(0.0, 1.0),
            steer: (turn / input::lock(spec, now.speed)).clamp(-1.0, 1.0),
            ..Default::default()
        };
        ground.looks.set(0);
        car.step(DT, &keys, &help, &ground);
        most = most.max(ground.looks.get());
        t += DT;
        assert!(t < 60.0, "{} lost at {s} m: {now:?}", spec.id);
    }
    (t, most)
}

#[test]
fn a_sparing_car_drives_as_the_full_one_and_looks_at_the_ground_less() {
    for entry in catalogue() {
        let spec = entry.spec().fitted(Tune::STREET);
        let ((full, _), (sparing, looks)) = (lap(&spec, false), lap(&spec, true));
        let off = (sparing / full - 1.0).abs();
        assert!(off < 0.005, "{}: {sparing} s, {full} s", spec.id);
        assert!(looks <= 118, "{}: {looks} looks", spec.id);
    }
}

#[test]
fn a_sparing_car_on_its_roof_or_hanging_looks_no_more_and_does_not_sink() {
    let level = &GROUND as &dyn Ground;
    // Set down on its side and on its roof, dropped over at speed, and with two
    // wheels over a pit: turned how far, how high and how fast.
    for (ground, over, height, speed) in [
        (level, 1.655, 0.24, 0.0),
        (level, std::f64::consts::PI, 0.29, 0.0),
        (level, 3.0, 1.5, 10.0),
        (level, 1.6, 1.5, 10.0),
        (&Pits, 0.0, 0.0, 10.0),
    ] {
        for sparing in [false, true] {
            let ground = Counted {
                ground,
                looks: Cell::new(0),
            };
            let mut car = Car::new(coupe90(), DVec3::Y * height, 0.0);
            car.sparing = sparing;
            car.body.rot = DQuat::from_rotation_z(over);
            car.body.vel = DVec3::NEG_Z * speed;
            let mut deepest = f64::MIN;
            for i in 0..600 {
                ground.looks.set(0);
                car.step(DT, &Controls::default(), &Assists::default(), &ground);
                let looks = ground.looks.get();
                assert!(!sparing || looks <= 118, "{looks} looks");
                // In the last second, once it lies or stands.
                if i >= 540 {
                    deepest = deepest.max(car.sunk(&ground));
                }
            }
            let which = format!("turned {over} rad, sparing {sparing}: {deepest} m deep");
            assert!(deepest < 0.03, "{which}");
            // One set down there still lies there.
            assert!(speed > 0.0 || deepest > 0.0, "{which}");
        }
    }
}

/// Level ground but for two pits, under the front right and the rear left
/// wheel of a car at the origin and on ahead of them.
struct Pits;

impl Ground for Pits {
    fn contact(&self, x: f64, z: f64, _: f64) -> Option<Contact> {
        let pit = x < -0.4 && z > -0.5 || x > 0.4 && z < 0.0;
        Some(Contact {
            height: if pit { -0.6 } else { 0.0 },
            normal: DVec3::Y,
            surface: Surface::Asphalt,
        })
    }
}

#[test]
fn a_car_on_two_wheels_drives_on_whatever_helps_it() {
    let bare = Assists {
        auto_clutch: true,
        ..Assists::OFF
    };
    for assists in [Assists::default(), bare] {
        let mut car = Car::new(coupe90(), DVec3::ZERO, 0.0);
        let mut far = 0.0_f64;
        for _ in 0..180 {
            let go = Controls {
                throttle: 0.5,
                ..Default::default()
            };
            car.step(DT, &go, &assists, &Pits);
            far = far.max(car.telemetry().pos.length());
        }
        assert!(far > 3.0, "{far} m in 3 s with {assists:?}");
    }
}

/// A step `h` m high along x = `at`, square-edged, or felt through a ball of
/// radius `round` as the map's curbs are.
pub struct Curb {
    pub at: f64,
    pub h: f64,
    pub round: f64,
}

impl Ground for Curb {
    fn contact(&self, x: f64, _: f64, _: f64) -> Option<Contact> {
        let d = self.at - x;
        let (height, normal) = if d <= 0.0 {
            (self.h, DVec3::Y)
        } else if d >= self.round {
            (0.0, DVec3::Y)
        } else {
            // The ball's center rides the edge: up and toward the curb.
            let up = (self.round * self.round - d * d).sqrt();
            let h = (self.h - self.round + up).max(0.0);
            (h, DVec3::new(-d, up, 0.0).normalize())
        };
        Some(Contact {
            height,
            normal,
            surface: Surface::Asphalt,
        })
    }
}

/// Slides the car into a curb `cases` ways below 20 m/s, broadside and
/// at an angle, spinning or not, square-edged and rounded, 15 to 30 cm
/// high, in third and then braking, and returns each case that ends up on
/// its side or roof, with how far over it went, degrees.
fn curb_cases(cases: u32) -> Vec<(u32, f64)> {
    let mut over = Vec::new();
    for k in 0..cases {
        let f = f64::from(k);
        let yaw = (f % 8.0) * std::f64::consts::FRAC_PI_4;
        let speed = 1.0 + (f % 5.0) * 4.5;
        let along = (f % 3.0) - 1.0;
        let curb = Curb {
            at: 1.5 + (f % 4.0) * 0.4,
            h: [0.15, 0.19, 0.3][k as usize % 3],
            round: if k % 6 < 3 { 0.32 } else { 0.0 },
        };
        let mut car = Car::new(coupe90(), DVec3::ZERO, yaw);
        car.body.vel = DVec3::new(speed, 0.0, -0.3 * along * speed);
        car.body.spin = DVec3::new(0.0, (f % 7.0 - 3.0) * 0.6, 0.0);
        car.drivetrain.gearbox.begin(3);
        let mut most = 0.0_f64;
        for i in 0..240 {
            let c = Controls {
                brake: if i > 30 { 1.0 } else { 0.0 },
                ..Default::default()
            };
            car.step(DT, &c, &Assists::default(), &curb);
            let up = (car.body.rot * DVec3::Y).y.clamp(-1.0, 1.0);
            most = most.max(up.acos().to_degrees());
        }
        if most > 60.0 {
            over.push((k, most));
        }
    }
    over
}

#[test]
fn clipping_a_curb_in_town_never_puts_the_car_on_its_roof() {
    // Without the helper that keeps the car upright, 63 of these ended on
    // their side or roof.
    let over = curb_cases(400);
    assert!(over.is_empty(), "{} of 400 over: {over:?}", over.len());
}

#[test]
fn tripping_over_a_curb_never_throws_the_car() {
    // Broadside into a curb at up to 13 m/s, spinning, in third and then
    // braking, as after a hit that turns the car: it trips. Once it rolled
    // far enough for the struts to lie flat and read the ground meters
    // away, a step threw the car at hundreds of m/s and the drivetrain met
    // a NaN.
    for (speed, h, spin) in [(13.0, 0.15, 0.6), (10.0, 0.3, -1.2), (7.0, 0.3, 0.0)] {
        let mut car = Car::new(coupe90(), DVec3::ZERO, std::f64::consts::PI);
        car.body.vel = DVec3::new(speed, 0.0, -0.3 * speed);
        car.body.spin = DVec3::new(0.0, spin, 0.0);
        car.drivetrain.gearbox.begin(3);
        let curb = Curb {
            at: 1.5,
            h,
            round: 0.0,
        };
        let mut last = speed;
        for i in 0..240 {
            let c = Controls {
                brake: if i > 30 { 1.0 } else { 0.0 },
                ..Default::default()
            };
            car.step(DT, &c, &Assists::default(), &curb);
            let t = car.telemetry();
            assert!(
                t.vel.is_finite() && t.pos.is_finite(),
                "{speed} m/s: at {i}"
            );
            assert!(
                t.speed - last < 1.0,
                "{speed} m/s: {last} to {} at {i}",
                t.speed
            );
            let spin = t.wheels.iter().map(|w| w.omega.abs()).fold(0.0, f64::max);
            assert!(spin < 200.0, "{speed} m/s: wheels at {spin} rad/s at {i}");
            last = t.speed;
        }
    }
}

#[test]
fn a_step_gone_wrong_is_held_to_what_the_car_can_do() {
    let mut car = Car::new(coupe90(), DVec3::new(3.0, 0.0, -4.0), 0.5);
    car.roll(10.0, 2);
    let before = car.body.clone();
    car.body.vel *= 30.0;
    car.bound(&before, DT);
    assert!(car.body.vel.length() <= 10.0 + 100.0 * DT + 1e-9);
    car.body.vel.x = f64::NAN;
    car.bound(&before, DT);
    let t = car.telemetry();
    assert!(t.vel == DVec3::ZERO && (t.pos - before.pos).length() < 1.0);
    assert!(t.wheels.iter().all(|w| w.omega == 0.0));
}

const MPH: f64 = 0.44704;
/// Magazines start the clock once the car has rolled one foot.
const ROLLOUT: f64 = 0.3048;

/// Full throttle from rest in first, shifting up at the redline. Returns
/// telemetry at each frame from the moment the throttle goes down.
fn full_throttle(seconds: f64) -> Vec<Telemetry> {
    let assists = Assists::default();
    let mut car = Car::new(coupe90(), DVec3::ZERO, 0.0);
    let first = Controls {
        gear: Some(1),
        ..Default::default()
    };
    for _ in 0..60 {
        car.step(DT, &first, &assists, &GROUND);
    }
    let mut run = vec![car.telemetry()];
    for _ in 0..(seconds / DT) as usize {
        let t = car.telemetry();
        let shift_up = t.rpm >= 6750.0 && t.shift_progress == 0.0 && t.gear < 6;
        let full = Controls {
            throttle: 1.0,
            shift_up,
            ..first
        };
        car.step(DT, &full, &assists, &GROUND);
        run.push(car.telemetry());
    }
    run
}

/// Time from the run's start until `key` reaches `target`, between frames.
fn when(run: &[Telemetry], target: f64, key: impl Fn(&Telemetry) -> f64) -> f64 {
    let i = run
        .iter()
        .position(|t| key(t) >= target)
        .expect("never got there");
    let (a, b) = (key(&run[i - 1]), key(&run[i]));
    (i as f64 - 1.0 + (target - a) / (b - a)) * DT
}

/// 0 to 60 mph from rest, and as magazines time it, after one foot of rollout.
fn zero_to_sixty_times() -> (f64, f64) {
    let run = full_throttle(10.0);
    let sixty = when(&run, 60.0 * MPH, |t| t.speed);
    let rolled = when(&run, ROLLOUT, |t| (t.pos - run[0].pos).length());
    (sixty, sixty - rolled)
}

#[test]
fn zero_to_sixty() {
    // The published figure this targets was timed after a one-foot rollout.
    let (from_rest, after_rollout) = zero_to_sixty_times();
    assert!(
        (4.4..=4.8).contains(&after_rollout),
        "0 to 60 mph in {after_rollout} s after rollout, {from_rest} s from rest"
    );
}

#[test]
fn upshifts_at_full_throttle_do_not_flare() {
    // While the clutch closes after each shift, the engine only comes down.
    let run = full_throttle(8.0);
    let ends =
        (1..run.len()).filter(|&i| run[i - 1].shift_progress > 0.0 && run[i].shift_progress == 0.0);
    let mut shifts = 0;
    for end in ends {
        shifts += 1;
        for w in run[end - 1..end + 6].windows(2) {
            assert!(
                w[1].rpm <= w[0].rpm + 1.0,
                "{} to {} rpm into {}",
                w[0].rpm,
                w[1].rpm,
                w[1].gear
            );
        }
    }
    assert!(shifts >= 2, "{shifts} shifts");
}

#[test]
fn tells_the_throttle_the_engine_gets() {
    let run = full_throttle(8.0);
    // The pedal goes down over a few steps, not at once.
    let first = run[1].throttle;
    assert!((0.05..0.5).contains(&first), "{first}");
    let mid = |t: &&Telemetry| (0.2..0.8).contains(&t.shift_progress);
    let shifts: Vec<_> = run.iter().filter(mid).collect();
    assert!(!shifts.is_empty() && shifts.iter().all(|t| t.throttle < 0.05));
    assert!(run.last().unwrap().throttle > 0.95);
}

#[test]
fn top_speed() {
    let run = full_throttle(60.0);
    let top = run.iter().map(|t| t.speed).fold(0.0, f64::max);
    assert!((68.0..=70.0).contains(&top), "top speed {top} m/s");
}

/// Prints the time one 60 Hz step takes and the car's figures. Run with
/// `cargo test --release -p pitstop-vehicle -- --ignored bench --nocapture`.
#[test]
#[ignore]
fn bench() {
    let mut car = Car::new(coupe90(), DVec3::ZERO, 0.0);
    car.roll(25.0, 3);
    let steps = 60_000;
    let start = std::time::Instant::now();
    for i in 0..steps {
        let controls = Controls {
            throttle: 0.6,
            steer: (i as f64 * 0.01).sin() * 0.2,
            ..Default::default()
        };
        car.step(DT, &controls, &Assists::default(), &GROUND);
    }
    let per_step = start.elapsed().as_secs_f64() / steps as f64;
    let (from_rest, after_rollout) = zero_to_sixty_times();
    let top = full_throttle(60.0)
        .iter()
        .map(|t| t.speed)
        .fold(0.0, f64::max);
    eprintln!("step: {:.1} us", per_step * 1e6);
    eprintln!("0-60 mph: {from_rest:.2} s from rest, {after_rollout:.2} s after rollout");
    eprintln!("top speed: {top:.2} m/s");
    eprintln!(
        "60-0 mph: {:.2} m",
        stop(&Assists::default(), 60.0 * MPH, 0.0).0
    );
}
