//! Cars sent into each other: what has to hold however two of them meet.

use crate::cars::catalogue;
use crate::collide::{overlap, resolve_cars, resolve_posts, resolve_static, Post, Touch, Wall};
use crate::tests::{cruise, DT, GROUND};
use crate::{Assists, Car, CarSpec, Controls, Level};
use glam::{DQuat, DVec3};
use std::f64::consts::{FRAC_PI_2, PI, TAU};

/// Moves the car on for `dt` s as it goes, without tires or ground.
fn fly(car: &mut Car, dt: f64) {
    let body = &mut car.body;
    (car.start, car.took) = ((body.pos, body.rot), dt);
    body.pos += body.vel * dt;
    body.rot = (DQuat::from_scaled_axis(body.spin * dt) * body.rot).normalize();
}

/// Throws numbers, the same ones in every run.
struct Dice(u64);

impl Dice {
    fn throw(&mut self, lo: f64, hi: f64) -> f64 {
        self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005);
        self.0 = self.0.wrapping_add(1_442_695_040_888_963_407);
        lo + (hi - lo) * (self.0 >> 33) as f64 / f64::from(1_u32 << 31)
    }

    /// Two cars near each other but clear, each going any way at up to
    /// 170 mph, a little sideways and turning.
    fn pair(&mut self) -> [Car; 2] {
        loop {
            let cars = [0.0, 6.0].map(|off| {
                let entry = &catalogue()[self.throw(0.0, catalogue().len() as f64) as usize];
                let pos = DVec3::new(self.throw(-off, off), 0.0, self.throw(-off, off));
                let mut car = Car::new(entry.spec(), pos, self.throw(-3.2, 3.2));
                let slide = DVec3::new(self.throw(-9.0, 9.0), 0.0, self.throw(-9.0, 9.0));
                let ahead = car.body.rot * DVec3::NEG_Z * self.throw(-10.0, 76.0);
                car.body.vel = ahead + slide;
                car.body.spin.y = self.throw(-3.0, 3.0);
                car
            });
            if !overlap(&cars[0], &cars[1]) {
                return cars;
            }
        }
    }
}

/// Both cars a step on, and how they touched in it.
fn meet(cars: &[Car; 2]) -> ([Car; 2], Option<[Touch; 2]>) {
    let mut cars = cars.clone();
    cars.iter_mut().for_each(|c| fly(c, DT));
    let [a, b] = &mut cars;
    let touch = resolve_cars(a, b);
    (cars, touch)
}

/// The car as in a mirror that stands along z.
fn mirrored(car: &Car) -> Car {
    let turn = DVec3::new(-1.0, 1.0, 1.0);
    let t = car.telemetry();
    let nose = t.rot * DVec3::NEG_Z;
    let yaw = nose.x.atan2(-nose.z);
    let mut m = Car::new(car.spec.clone(), t.pos * turn, yaw);
    (m.body.vel, m.body.spin) = (car.body.vel * turn, -car.body.spin);
    m
}

#[test]
fn a_meeting_keeps_momentum_wins_no_energy_and_has_no_favorite() {
    let mut dice = Dice(7);
    let mut met = 0;
    while met < 1000 {
        let before = dice.pair();
        let (after, Some([one, two])) = meet(&before) else {
            continue;
        };
        met += 1;
        let momentum = |c: &[Car; 2]| -> DVec3 { c.iter().map(|c| c.body.vel * c.body.mass).sum() };
        let gone = momentum(&after) - momentum(&before);
        assert!(gone.length() < 1e-6, "{gone} N·s gone in {one:?}");
        let energy = |c: &[Car; 2]| -> f64 {
            let of = |c: &Car| {
                let b = &c.body;
                b.mass * b.vel.length_squared() + b.inertia.y * b.spin.y * b.spin.y
            };
            c.iter().map(of).sum::<f64>() / 2.0
        };
        let won = energy(&after) - energy(&before);
        assert!(won < 1e-6, "{won} J won in {one:?}");
        // Each felt the other's half of it, on its own outline, which the
        // step may have turned a little since.
        assert!(one.impulse == -two.impulse && one.dir == -two.dir);
        assert!((one.own + two.own - one.into).abs() < 1e-9, "{one:?}");
        for (car, touch) in after.iter().zip([&one, &two]) {
            let place = touch.on(&car.telemetry())[0] - DVec3::Z * car.spec.box_offset;
            let half = car.spec.half_extents;
            let out = (place.x.abs() - half.x).max(place.z.abs() - half.y);
            assert!((-0.5..0.35).contains(&out), "{out} m outside at {place}");
        }

        let same = |cars: &[Car; 2], turn: f64, how: &str| {
            for (c, a) in cars.iter().zip(&after) {
                let vel = c.body.vel * DVec3::new(turn, 1.0, 1.0);
                let off = vel.distance(a.body.vel) + (c.body.spin.y * turn - a.body.spin.y).abs();
                assert!(off < 1e-3, "{how}: {off} off in {one:?}");
            }
        };
        let [a, b] = before.clone();
        let ([b, a], _) = meet(&[b, a]);
        same(&[a, b], 1.0, "the other way round");
        let (cars, _) = meet(&before.each_ref().map(mirrored));
        same(&cars, -1.0, "in a mirror");
    }
}

#[test]
fn two_cars_meet_alike_in_long_and_in_short_steps() {
    let mut dice = Dice(11);
    let (mut met, mut missed) = (0, 0);
    while met < 1000 {
        let start = dice.pair();
        // Within two steps, or 32 of a sixteenth.
        let [long, short] = [1, 16].map(|n| {
            let mut cars = start.clone();
            (0..2 * n).find_map(|_| {
                cars.iter_mut().for_each(|c| fly(c, DT / f64::from(n)));
                let [a, b] = &mut cars;
                resolve_cars(a, b).map(|t| t[0])
            })
        });
        match (long, short) {
            (Some(l), Some(s)) => {
                met += 1;
                let off = l.impulse.distance(s.impulse) / l.impulse.length().max(1500.0);
                assert!(off < 0.02, "{off:.3} of the push off: {l:?}, {s:?}");
            }
            (None, None) => {}
            _ => missed += 1,
        }
    }
    // A corner just brushed may be met in the one and not in the other.
    assert!(missed <= 5, "{missed} met in one only");
}

#[test]
fn two_cars_put_down_in_one_place_part_at_once() {
    for (x, z, yaw) in [(0.0, 0.0, 0.0), (0.3, 0.5, 0.0), (0.0, 0.0, 1.2)] {
        let car = |x, z, yaw| Car::new(crate::coupe90(), DVec3::new(x, 0.0, z), yaw);
        let [mut a, mut b] = [car(0.0, 0.0, 0.0), car(x, z, yaw)];
        resolve_cars(&mut a, &mut b);
        // Side by side, with not a push between them.
        let gap = a.body.pos.distance(b.body.pos);
        assert!((1.7..4.6).contains(&gap), "{gap} m apart");
        fly(&mut a, DT);
        fly(&mut b, DT);
        assert!(!overlap(&a, &b) || resolve_cars(&mut a, &mut b).is_some());
        assert!(a.body.vel.length() < 1e-9 && b.body.vel.length() < 1e-9);
    }
}

const MPH: f64 = 0.44704;
/// Yaw that faces +x.
const EAST: f64 = -FRAC_PI_2;

/// On its side or its roof, thrown at `mph` along the road.
#[test]
fn a_car_off_its_wheels_scrapes_to_a_stop_and_tells_of_it() {
    for spec in catalogue().iter().filter(|e| !e.fixture).map(|e| e.spec()) {
        for (mph, tilt, broadside) in [60.0, 120.0].into_iter().flat_map(|mph| {
            [(FRAC_PI_2, 0.0), (FRAC_PI_2, FRAC_PI_2), (PI, 0.0)].map(|(t, b)| (mph, t, b))
        }) {
            let mut car = Car::new(spec.clone(), DVec3::Y * 0.6, EAST + broadside);
            car.body.rot *= DQuat::from_rotation_z(tilt);
            car.body.vel = DVec3::X * mph * MPH;
            let (mut t, mut rolls, mut told, mut up) = (0.0, 0.0_f64, 0, 0.0);
            // Until it is slow, or back on its wheels by itself.
            while car.body.vel.length() > 5.0 && up < 0.9 {
                let help = Assists::at(Level::Street);
                car.step(DT, &Controls::default(), &help, &GROUND);
                t += DT;
                rolls += car.body.spin.dot(car.body.rot * DVec3::Z) * DT / TAU;
                up = (car.body.rot * DVec3::Y).y;
                if let Some(touch) = car.scraped() {
                    assert!(touch.dir == DVec3::Y && touch.impulse.y > 0.0, "{touch:?}");
                    assert!(touch.at[0].y.abs() < 0.3, "{touch:?}");
                    told += 1;
                }
            }
            let how = format!(
                "{} {mph} mph, {tilt:.1} over, {broadside:.1} aside",
                spec.id
            );
            let slow = car.body.vel.length() / MPH;
            println!("{how}: {t:.1} s, {rolls:.1} rolls, then {slow:.0} mph, up {up:.1}");
            assert!(t < mph / 60.0 * 5.0, "{how}: slides for {t:.1} s");
            assert!(rolls.abs() < mph / 60.0 * 3.0, "{how}: {rolls:.1} rolls");
            assert!(told > 3, "{how}: tells of {told} steps");
        }
    }
}

#[test]
fn cars_on_two_levels_pass_and_one_in_another_is_told() {
    let car = |y: f64, z: f64| Car::new(crate::coupe90(), DVec3::new(0.0, y, z), 0.0);
    for (y, z, meets) in [(0.0, 4.0, true), (0.0, 5.0, false), (5.0, 4.0, false)] {
        let [mut a, mut b] = [car(0.0, 0.0), car(y, z)];
        assert_eq!(overlap(&a, &b), meets, "{y} m up, {z} m behind");
        assert_eq!(resolve_cars(&mut a, &mut b).is_some(), meets);
    }
}

/// Where a car is when it meets something: the middle of its box, x east and
/// z south, m, how many degrees right of east its nose points, and its speed,
/// m/s.
#[derive(Clone, Copy)]
struct At {
    x: f64,
    z: f64,
    right: f64,
    speed: f64,
}

impl At {
    /// Its front right corner where x and z are 0.
    fn corner(spec: &CarSpec, right: f64, speed: f64) -> Self {
        let ((s, c), half) = (right.to_radians().sin_cos(), spec.half_extents);
        Self {
            x: half.x * s - half.y * c,
            z: -half.y * s - half.x * c,
            right,
            speed,
        }
    }

    /// The way its nose points.
    fn way(&self) -> DVec3 {
        let (s, c) = self.right.to_radians().sin_cos();
        DVec3::new(c, 0.0, s)
    }

    /// The car a fifth of a second before it is there.
    fn before(&self, spec: &CarSpec) -> Car {
        let ahead = spec.box_offset - self.speed * 0.2;
        let pos = DVec3::new(self.x, 0.0, self.z) + self.way() * ahead;
        let mut car = Car::new(spec.clone(), pos, EAST - self.right.to_radians());
        if self.speed > 0.0 {
            let gear = (self.speed / 9.0).ceil() as i8;
            car.roll(self.speed, gear.min(spec.gearbox.ratios.len() as i8));
        }
        car
    }
}

/// A car running into something.
struct Crash {
    name: String,
    car: At,
    other: Option<At>,
    walls: Vec<Wall>,
    posts: Vec<Post>,
    /// The least and the most of its speed the car should keep.
    keeps: [f64; 2],
}

fn crashes(spec: &CarSpec, mph: f64) -> Vec<Crash> {
    let (half, v) = (spec.half_extents, mph * MPH);
    let nose = At {
        x: -half.y,
        z: 0.0,
        right: 0.0,
        speed: v,
    };
    let mut all = Vec::new();
    let mut add = |name: &str, car, other, walls, posts, keeps| {
        all.push(Crash {
            name: name.into(),
            car,
            other,
            walls,
            posts,
            keeps,
        })
    };
    let mut two = |name: &str, car, [x, z, right, speed]: [f64; 4], keeps| {
        let other = At { x, z, right, speed };
        add(name, car, Some(other), vec![], vec![], keeps);
    };
    let half_nose = half.x;
    two("head-on", nose, [half.y, 0.0, 180.0, v], [-0.1, 0.0]);
    let on_half = [half.y, half_nose, 180.0, v];
    two("head-on with half its nose", nose, on_half, [-0.1, 0.25]);
    let slower = [half.y, 0.0, 0.0, v * 2.0 / 3.0];
    two("into a tail a third slower", nose, slower, [0.78, 0.88]);
    let bump = [half.y, 0.0, 0.0, v - 5.0 * MPH];
    let near = 1.0 - 5.0 / mph;
    two("into a tail 5 mph slower", nose, bump, [near, 1.0]);
    let on_half = [half.y, half_nose, 0.0, v - 5.0 * MPH];
    two("the same with half its nose", nose, on_half, [near, 1.0]);
    let side = [half.x, 0.0, -90.0, 0.0];
    two("into the side of a standing car", nose, side, [0.4, 0.6]);
    let side = [half.x, 0.0, -90.0, v / 2.0];
    two("into the side of a crossing car", nose, side, [0.35, 0.6]);
    for (deg, keeps) in [(5.0, 0.93), (15.0, 0.88), (30.0, 0.75)] {
        let beside = [0.0, half.x, 0.0, v];
        let car = At::corner(spec, deg, v);
        two(
            &format!("{deg} deg into a car beside it"),
            car,
            beside,
            [keeps, 1.0],
        );
    }
    let deg = (4.5 / v).asin().to_degrees();
    let ahead = [half.y - 0.6, half.x, 0.0, v];
    let car = At::corner(spec, deg, v);
    two("4.5 m/s into a rear corner", car, ahead, [0.93, 1.01]);

    let wall = |from: [f64; 2], to: [f64; 2]| vec![Wall::tall(from.into(), to.into())];
    let across = wall([0.0, -20.0], [0.0, 20.0]);
    add("into a wall", nose, None, across, vec![], [-0.1, 0.0]);
    for (deg, keeps) in [(5.0, 0.93), (15.0, 0.83), (30.0, 0.55)] {
        let name = format!("{deg} deg along a wall");
        let (car, along) = (At::corner(spec, deg, v), wall([-300.0, 0.0], [600.0, 0.0]));
        add(&name, car, None, along, vec![], [keeps, 1.0]);
    }
    let post = |z: f64, radius: f64| Post::standing(DVec3::new(radius, 0.0, z), radius, 9.0);
    let pole = vec![post(0.0, 0.15)];
    add("into a pole", nose, None, vec![], pole, [-0.1, 0.0]);
    let pole = vec![post(0.6, 0.15)];
    add(
        "into a pole beside its middle",
        nose,
        None,
        vec![],
        pole,
        [-0.2, 0.25],
    );
    let meter = Post {
        gives: Some(800.0),
        ..post(0.6, 0.07)
    };
    add(
        "over a parking meter",
        nose,
        None,
        vec![],
        vec![meter],
        [0.9, 1.0],
    );
    all
}

/// What came of a crash a tenth of a second after: how fast the car and the
/// other go the way the car went, m/s, how fast they turn, rad/s, and the
/// hardest push of a step, N·s.
#[derive(Default)]
struct After {
    speed: [f64; 2],
    spin: [f64; 2],
    push: f64,
}

fn crash(spec: &CarSpec, c: &Crash) -> After {
    let mut car = c.car.before(spec);
    let mut other = c.other.map(|o| o.before(spec));
    // Clutches down, so no engine drives them on.
    let coast = Controls {
        clutch: 1.0,
        ..Default::default()
    };
    let (mut after, mut left) = (After::default(), None);
    while left != Some(0) {
        car.step(DT, &coast, &Assists::OFF, &GROUND);
        let mut touches = vec![
            resolve_static(&mut car, &c.walls),
            resolve_posts(&mut car, &c.posts).map(|p| p.1),
        ];
        if let Some(other) = &mut other {
            other.step(DT, &coast, &Assists::OFF, &GROUND);
            touches.push(resolve_cars(&mut car, other).map(|t| t[0]));
        }
        let pushes = touches.into_iter().flatten().map(|t| t.impulse.length());
        let push = pushes.sum::<f64>();
        after.push = after.push.max(push);
        left = left.map(|n| n - 1).or((push > 0.0).then_some(6));
    }
    for (k, car) in [Some(car), other].into_iter().flatten().enumerate() {
        after.speed[k] = car.body.vel.dot(c.car.way());
        after.spin[k] = car.body.spin.y;
    }
    after
}

/// Prints the whole table: speeds a tenth of a second after in mph, turning
/// in degrees a second, and the hardest push of a step in kN·s and, over that
/// step, in kN.
#[test]
fn a_hard_hit_costs_its_speed_and_a_light_one_lets_it_race_on() {
    let mut wrong = String::new();
    for entry in catalogue().iter().filter(|e| !e.fixture) {
        let spec = entry.spec();
        for k in 0..crashes(&spec, 100.0).len() {
            for mph in [30.0, 60.0, 100.0, 150.0, 170.0] {
                let c = crashes(&spec, mph).swap_remove(k);
                let a = crash(&spec, &c);
                let [car, other] = a.speed.map(|v| v / MPH);
                let [turns, its] = a.spin.map(f64::to_degrees);
                println!(
                    "{:<11}{:<32}{mph:4.0} mph | {car:4.0} mph {turns:5.0}/s | {other:4.0} mph \
                     {its:5.0}/s | {:6.1} kN·s {:6.0} kN",
                    entry.id,
                    c.name,
                    a.push / 1e3,
                    a.push / DT / 1e3
                );
                if !(c.keeps[0]..=c.keeps[1]).contains(&(car / mph)) {
                    wrong += &format!("{}, {} at {mph}: keeps {car:.0} mph\n", entry.id, c.name);
                }
            }
        }
    }
    assert!(wrong.is_empty(), "\n{wrong}");
}

/// How far the car's nose points beside the way it goes, degrees.
fn slide(car: &Car) -> f64 {
    let v = car.body.rot.inverse() * car.body.vel;
    v.x.atan2(-v.z).to_degrees()
}

#[test]
fn a_driver_nudged_at_a_rear_corner_catches_the_car() {
    for spec in catalogue().iter().filter(|e| !e.fixture).map(|e| e.spec()) {
        for (mph, closing) in [60.0, 100.0, 150.0]
            .into_iter()
            .flat_map(|mph| [2.0, 5.0].map(|c| (mph, c)))
        {
            // Hands off, or pressing against the turn a quarter of a second
            // later.
            for presses in [false, true] {
                let v = mph * MPH;
                let half = spec.half_extents;
                let deg = f64::asin(closing / v).to_degrees();
                let mut car = At::corner(&spec, deg, v).before(&spec);
                let ahead = At {
                    x: half.y - 0.8,
                    z: half.x,
                    right: 0.0,
                    speed: v,
                };
                let mut other = ahead.before(&spec);
                let (mut since, mut key, mut most) = (0.0, 0.0, 0.0_f64);
                for _ in 0..(3.0 / DT) as usize {
                    let help = Assists::at(Level::Street);
                    let mut keys = [&car, &other].map(|c| Controls {
                        throttle: cruise(&c.telemetry(), v),
                        ..Default::default()
                    });
                    let turns = other.body.spin.y;
                    if since > 0.25 && turns.abs() > 0.15 {
                        key = -turns.signum();
                    } else if turns.abs() < 0.05 {
                        key = 0.0;
                    }
                    keys[1].steer = if presses { key } else { 0.0 };
                    if since > 0.0 {
                        // The one who did it falls back.
                        (keys[0].throttle, keys[0].brake) = (0.0, 0.3);
                    }
                    car.step(DT, &keys[0], &help, &GROUND);
                    other.step(DT, &keys[1], &help, &GROUND);
                    let touched = resolve_cars(&mut car, &mut other).is_some();
                    since += if touched || since > 0.0 { DT } else { 0.0 };
                    most = most.max(slide(&other).abs());
                }
                let told = format!("{} {mph} mph, {closing} m/s, presses {presses}", spec.id);
                println!("{told}: slides {most:.0} deg");
                assert!(since > 1.0, "{told}: never met");
                assert!((1.0..20.0).contains(&most), "{told}: slid {most:.0} deg");
                let (left, turns) = (slide(&other).abs(), other.body.spin.y.to_degrees());
                let straight = left < 3.0 && turns.abs() < 5.0;
                assert!(straight, "{told}: slides {left:.1} deg, turns {turns:.0}/s");
                let alone = v.min(spec.speed_limit);
                assert!(other.body.vel.length() > 0.85 * alone, "{told}: slowed");
            }
        }
    }
}

#[test]
fn two_side_by_side_lean_on_each_other_and_race_on() {
    for spec in catalogue().iter().filter(|e| !e.fixture).map(|e| e.spec()) {
        for (mph, ahead) in [60.0, 100.0, 150.0]
            .into_iter()
            .flat_map(|mph| [-1.5, 0.0, 1.5].map(|a| (mph, a)))
        {
            let v = mph * MPH;
            let beside = |x: f64, side: f64| {
                let at = At {
                    x,
                    z: side * (spec.half_extents.x + 0.1),
                    right: 0.0,
                    speed: v,
                };
                at.before(&spec)
            };
            let (mut car, mut other) = (beside(ahead, -1.0), beside(0.0, 1.0));
            let (mut touching, mut most, mut high) = (0, 0.0_f64, 0.0_f64);
            for i in 0..(4.0 / DT) as usize {
                let t = i as f64 * DT;
                let mut keys = [&car, &other].map(|c| Controls {
                    throttle: cruise(&c.telemetry(), v),
                    ..Default::default()
                });
                // One steers into the other for 1.5 s, then away for a third
                // of a second.
                keys[0].steer = match t {
                    t if t < 1.5 => -1.0,
                    t if t < 1.85 => 1.0,
                    _ => 0.0,
                };
                car.step(DT, &keys[0], &Assists::at(Level::Street), &GROUND);
                other.step(DT, &keys[1], &Assists::at(Level::Street), &GROUND);
                touching += usize::from(resolve_cars(&mut car, &mut other).is_some());
                for c in [&car, &other] {
                    most = most.max(slide(c).abs());
                    high = high.max(c.telemetry().pos.y);
                }
            }
            let told = format!("{} {mph} mph, {ahead} m ahead", spec.id);
            let speeds = [&car, &other].map(|c| c.body.vel.length() / v);
            println!("{told}: touch {touching} steps, slide {most:.0} deg, keep {speeds:.2?}");
            assert!(touching > 20, "{told}: they hardly met");
            assert!(
                most < 10.0 && high < 0.1,
                "{told}: {most:.0} deg, {high:.2} m up"
            );
            let alone = v.min(spec.speed_limit) / v;
            assert!(
                speeds.iter().all(|&s| s > 0.85 * alone),
                "{told}: {speeds:?}"
            );
            assert!(!overlap(&car, &other), "{told}: in each other");
            let room = (car.body.pos.z - other.body.pos.z).abs() - 2.0 * spec.half_extents.x;
            assert!(room > 0.05, "{told}: {room:.2} m apart");
        }
    }
}
