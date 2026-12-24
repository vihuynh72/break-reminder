//! The parts that go on a car: tires, with brakes that can use them, and an
//! engine, with the clutch and the gearbox it needs. Each is a street or a
//! race part, and any two make a car that drives.

use crate::spec::{CarSpec, TireSpec};
use serde::{Deserialize, Serialize};

/// Which of the two parts of its kind is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    #[default]
    Street,
    Race,
}

/// The parts on a car. A car as built has neither ([`CarSpec::fitted`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Tune {
    pub tires: Stage,
    pub engine: Stage,
}

impl Tune {
    pub const STREET: Self = Self {
        tires: Stage::Street,
        engine: Stage::Street,
    };
    pub const RACE: Self = Self {
        tires: Stage::Race,
        engine: Stage::Race,
    };
}

/// What only this car's parts are like, the street part first.
#[derive(Debug, Clone)]
pub struct Kit {
    pub engine: [Power; 2],
    /// Brake torque with the tires of that stage, the handbrake's too, as a
    /// multiple of the car's as built: more only where it cannot lock them.
    pub brakes: [f64; 2],
}

/// A tuned engine, and what comes with it.
#[derive(Debug, Clone, Copy)]
pub struct Power {
    /// Torque where the engine makes most power, as a multiple of what it
    /// makes as built.
    pub torque: f64,
    /// The most torque the clutch slips through as the car pulls away, N·m: a
    /// driveline takes only so much at a standstill.
    pub launch: f64,
    /// Geared for the speed it reaches.
    pub final_drive: f64,
}

/// Friction along and across at the nominal load, slip ratio and slip angle
/// (degrees) at the peak, grip when sliding, and how much it falls with load:
/// a good summer tire, and a semi-slick.
const TIRES: [[f64; 6]; 2] = [
    [1.24, 1.10, 0.10, 7.0, 0.82, 0.11],
    [1.40, 1.24, 0.09, 6.5, 0.80, 0.10],
];
/// Of its gain a tuned engine has this share at idle, and all of it where it
/// makes most power.
const LOW: f64 = 0.25;
/// The tuned gearbox's time from gear to gear, and its clutch's to close
/// after, s; and where the clutch starts to bite, as a share of the redline.
const SHIFT_TIME: f64 = 0.12;
const CLOSE_TIME: f64 = 0.05;
const LAUNCH: f64 = 0.5;

impl CarSpec {
    /// This car, as built, with the parts of `tune` on it.
    pub fn fitted(mut self, tune: Tune) -> Self {
        self.fit_tires(tune.tires as usize);
        self.fit_engine(tune.engine as usize);
        self
    }

    fn fit_tires(&mut self, stage: usize) {
        let [mu_x, mu_y, peak_slip, angle, slide, load_sensitivity] = TIRES[stage];
        for axle in [&mut self.front, &mut self.rear] {
            axle.tire = TireSpec {
                mu_x,
                mu_y,
                peak_slip,
                peak_angle: angle.to_radians().tan(),
                slide,
                load_sensitivity,
                ..axle.tire
            };
            axle.brake_torque *= self.kit.brakes[stage];
            axle.handbrake_torque *= self.kit.brakes[stage];
        }
    }

    fn fit_engine(&mut self, stage: usize) {
        let part = self.kit.engine[stage];
        let engine = &mut self.engine;
        let power = |p: &(f64, f64)| p.0 * p.1;
        let best = engine.torque_curve.iter().copied();
        let best = best.max_by(|a, b| power(a).total_cmp(&power(b)));
        let top = best.map_or(engine.redline_rpm, |p| p.0);
        for (rpm, torque) in &mut engine.torque_curve {
            let up = ((*rpm - engine.idle_rpm) / (top - engine.idle_rpm)).clamp(0.0, 1.0);
            *torque *= 1.0 + (part.torque - 1.0) * (LOW + (1.0 - LOW) * up);
        }
        if self.turbo.max_boost_bar > 0.0 {
            // The gain is boost: without any it makes what it did.
            engine.na_fraction /= part.torque;
            self.turbo.max_boost_bar *= part.torque;
            self.turbo.holds = true;
        }
        self.clutch.torque *= part.torque;
        self.clutch.slipping = part.launch / self.clutch.torque;
        self.clutch.close_time = CLOSE_TIME;
        self.clutch.launch_rpm = LAUNCH * engine.redline_rpm;
        self.gearbox.final_drive = part.final_drive;
        self.gearbox.shift_time = SHIFT_TIME;
        self.speed_limit = f64::INFINITY;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cars::catalogue;
    use crate::tests::{DT, GROUND};
    use crate::{Assists, Car, Controls, Level};
    use glam::DVec3;

    const TUNES: [Tune; 4] = [
        Tune::STREET,
        Tune {
            tires: Stage::Race,
            ..Tune::STREET
        },
        Tune {
            engine: Stage::Race,
            ..Tune::STREET
        },
        Tune::RACE,
    ];

    #[test]
    fn every_car_drives_with_any_two_parts_and_never_slips_its_clutch() {
        for entry in catalogue() {
            for tune in TUNES {
                let spec = entry.spec().fitted(tune);
                let mut car = Car::new(spec.clone(), DVec3::ZERO, 0.0);
                let mut drive = |throttle: f64, brake: f64, seconds: f64| {
                    let keys = Controls {
                        throttle,
                        brake,
                        ..Default::default()
                    };
                    for _ in 0..(seconds / DT) as usize {
                        car.step(DT, &keys, &Assists::at(Level::Street), &GROUND);
                    }
                    car.telemetry()
                };
                let fast = drive(1.0, 0.0, 8.0);
                let who = format!("{} {tune:?}", entry.id);
                assert!(fast.speed > 20.0, "{who}: {} m/s", fast.speed);
                assert!(fast.rpm < spec.engine.redline_rpm + 100.0, "{who}");
                assert!(drive(0.0, 1.0, 6.0).speed < 0.1, "{who} did not stop");
                // The clutch holds all the engine gives.
                let most = spec.engine.torque_curve.iter().map(|p| p.1);
                let most = most.fold(0.0, f64::max);
                assert!(spec.clutch.torque > 1.1 * most, "{who}: {most} N·m");
            }
        }
    }

    #[test]
    fn a_part_changes_only_its_own_numbers() {
        let spec = catalogue()[0].spec().fitted(Tune::STREET);
        let tires = catalogue()[0].spec().fitted(TUNES[1]);
        let engine = catalogue()[0].spec().fitted(TUNES[2]);
        assert!(tires.rear.tire.mu_y > spec.rear.tire.mu_y);
        assert_eq!(tires.engine.torque_curve, spec.engine.torque_curve);
        assert_eq!(engine.rear.tire.mu_y, spec.rear.tire.mu_y);
        assert!(engine.engine.torque_curve[8].1 > spec.engine.torque_curve[8].1);
        // Tires keep the car's own size.
        assert_eq!(tires.rear.tire.radius, spec.rear.tire.radius);
    }

    #[test]
    fn parts_change_on_the_move() {
        let entry = &catalogue()[0];
        let mut car = Car::new(entry.spec().fitted(Tune::STREET), DVec3::ZERO, 0.0);
        car.roll(30.0, 3);
        let gas = Controls {
            throttle: 1.0,
            ..Default::default()
        };
        let before = car.telemetry();
        car.fit(entry.spec().fitted(Tune::RACE));
        let mut last = before.speed;
        for _ in 0..120 {
            car.step(DT, &gas, &Assists::at(Level::Street), &GROUND);
            let speed = car.telemetry().speed;
            assert!((speed - last).abs() < 0.5, "a jolt from {last} to {speed}");
            last = speed;
        }
        assert!(last > before.speed + 5.0, "{last} m/s");
    }
}
