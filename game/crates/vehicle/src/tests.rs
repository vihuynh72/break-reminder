//! Whole-car tests against published figures.

use crate::{coupe90, Assists, Car, Controls, Telemetry};
use glam::DVec3;
use pitstop_core::ground::FlatGround;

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
