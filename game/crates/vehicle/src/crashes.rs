//! Cars sent into each other: what has to hold however two of them meet.

use crate::cars::catalogue;
use crate::collide::{overlap, resolve_cars, Touch};
use crate::tests::DT;
use crate::Car;
use glam::{DQuat, DVec3};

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

#[test]
fn cars_on_two_levels_pass_and_one_in_another_is_told() {
    let car = |y: f64, z: f64| Car::new(crate::coupe90(), DVec3::new(0.0, y, z), 0.0);
    for (y, z, meets) in [(0.0, 4.0, true), (0.0, 5.0, false), (5.0, 4.0, false)] {
        let [mut a, mut b] = [car(0.0, 0.0), car(y, z)];
        assert_eq!(overlap(&a, &b), meets, "{y} m up, {z} m behind");
        assert_eq!(resolve_cars(&mut a, &mut b).is_some(), meets);
    }
}
