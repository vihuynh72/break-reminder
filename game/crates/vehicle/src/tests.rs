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
