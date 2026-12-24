//! A 1990 two-seat roadster: a 1.6 litre twin-cam four in front, a short
//! five-speed and the rear wheels, under a tonne, even front to rear.

use crate::spec::{
    AxleSpec, CarSpec, ClutchSpec, DiffSpec, Drive, EngineSpec, GearboxSpec, SteeringSpec,
    TireSpec, TurboSpec, GRAVITY,
};
use crate::tune::{Kit, Power};
use glam::{DVec2, DVec3};

const MPH: f64 = 0.44704;

pub fn spec() -> CarSpec {
    // 960 kg at the curb, and the driver.
    let mass = 1035.0;
    let wheelbase = 2.265;
    let front_share = 0.50;
    let cg_height = 0.44;
    let static_length = 0.09;
    // 185/60R14 on 14-inch rims.
    let radius = 14.0 * 0.0254 / 2.0 + 0.185 * 0.60;
    let tire = TireSpec {
        radius,
        mu_x: 0.95,
        mu_y: 0.93,
        peak_slip: 0.11,
        // A tall sidewall needs more slip angle to reach its peak.
        peak_angle: 0.14,
        slide: 0.85,
        load_sensitivity: 0.10,
        nominal_load: 2400.0,
        relax_x: 0.25,
        relax_y: 0.50,
        damp_x: 1500.0,
        damp_y: 3200.0,
        rolling_resistance: 0.013,
    };
    let axle = |z: f64, half_track: f64, share: f64, spring: f64| {
        let load = mass * GRAVITY * share / 2.0;
        AxleSpec {
            z,
            half_track,
            mount_y: radius + static_length - cg_height,
            spring,
            free_length: static_length + load / spring,
            travel: static_length + 0.10,
            bump: 1500.0,
            rebound: 2300.0,
            anti_roll: 0.0,
            tire: tire.clone(),
            wheel_inertia: 0.8,
            brake_torque: 0.0,
            handbrake_torque: 0.0,
        }
    };
    CarSpec {
        id: "roadster90",
        mass,
        inertia: DVec3::new(1150.0, 1250.0, 320.0),
        cg_height,
        half_extents: DVec2::new(0.8375, 1.975),
        box_offset: 0.0375,
        // Top down: Cd about 0.46 on 1.65 m².
        drag_area: 0.76,
        // No governor; this is above what the engine can reach.
        speed_limit: 130.0 * MPH,
        engine: EngineSpec {
            idle_rpm: 850.0,
            redline_rpm: 7200.0,
            stall_rpm: 350.0,
            inertia: 0.10,
            // 136 N·m at 5,500 rpm and 86 kW at 6,500.
            torque_curve: vec![
                (500.0, 80.0),
                (1000.0, 98.0),
                (2000.0, 112.0),
                (3000.0, 120.0),
                (4000.0, 127.0),
                (4500.0, 131.0),
                (5000.0, 134.5),
                (5500.0, 136.0),
                (6000.0, 133.0),
                (6500.0, 126.3),
                (7000.0, 116.0),
                (7500.0, 100.0),
            ],
            na_fraction: 1.0,
            friction: [6.0, 0.005],
        },
        turbo: TurboSpec {
            max_boost_bar: 0.0,
            spool_rpm: [1000.0, 3000.0],
            spool_up: 1.0,
            spool_down: 1.0,
            holds: false,
        },
        clutch: ClutchSpec {
            torque: 300.0,
            slipping: 0.85,
            close_time: 0.10,
            launch_rpm: 2450.0,
        },
        gearbox: GearboxSpec {
            ratios: vec![3.136, 1.888, 1.330, 1.000, 0.814],
            reverse: 3.758,
            final_drive: 4.300,
            efficiency: 0.85,
            shift_time: 0.18,
        },
        drive: Drive::Rear,
        // The optional limited-slip differential.
        diff: DiffSpec {
            bias_ratio: 2.0,
            preload: 20.0,
        },
        steering: SteeringSpec {
            max_angle: 0.55,
            ratio: 15.0,
            wheelbase,
        },
        front: AxleSpec {
            anti_roll: 14_000.0,
            brake_torque: 1200.0,
            ..axle(
                -wheelbase * (1.0 - front_share),
                0.7025,
                front_share,
                20_000.0,
            )
        },
        rear: AxleSpec {
            anti_roll: 6_000.0,
            wheel_inertia: 0.9,
            brake_torque: 550.0,
            handbrake_torque: 900.0,
            ..axle(wheelbase * front_share, 0.710, 1.0 - front_share, 16_000.0)
        },
        kit: Kit {
            engine: [
                Power {
                    torque: 1.90,
                    launch: 300.0,
                    final_drive: 4.3,
                },
                Power {
                    torque: 3.25,
                    launch: 215.0,
                    final_drive: 3.75,
                },
            ],
            brakes: [1.2, 1.4],
        },
    }
}

/// Figures against period road tests of the 1.6 litre five-speed car, 1989 to 1990.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{DT, G, GROUND};
    use crate::{Assists, Car, Controls, Telemetry};

    /// Full throttle from rest in first, up a gear at the limiter, as a road test runs it.
    fn full_throttle(seconds: f64) -> Vec<Telemetry> {
        let assists = Assists::default();
        let mut car = Car::new(spec(), DVec3::ZERO, 0.0);
        let first = Controls {
            gear: Some(1),
            ..Default::default()
        };
        for _ in 0..60 {
            car.step(DT, &first, &assists, &GROUND);
        }
        let top = spec().gearbox.ratios.len() as i8;
        let mut run = vec![car.telemetry()];
        for _ in 0..(seconds / DT) as usize {
            let t = car.telemetry();
            let shift_up = t.rpm >= 7100.0 && t.shift_progress == 0.0 && t.gear < top;
            car.step(
                DT,
                &Controls {
                    throttle: 1.0,
                    shift_up,
                    ..first
                },
                &assists,
                &GROUND,
            );
            run.push(car.telemetry());
        }
        run
    }

    fn when(run: &[Telemetry], target: f64, key: impl Fn(&Telemetry) -> f64) -> f64 {
        let i = run
            .iter()
            .position(|t| key(t) >= target)
            .expect("never got there");
        let (a, b) = (key(&run[i - 1]), key(&run[i]));
        (i as f64 - 1.0 + (target - a) / (b - a)) * DT
    }

    #[test]
    fn zero_to_sixty_as_magazines_time_it() {
        // 8.9 to 9.2 s in period road tests, timed after a one-foot rollout.
        let run = full_throttle(15.0);
        let sixty = when(&run, 60.0 * MPH, |t| t.speed);
        let rolled = when(&run, 0.3048, |t| (t.pos - run[0].pos).length());
        let timed = sixty - rolled;
        assert!(
            (8.6..=9.4).contains(&timed),
            "0 to 60 mph in {timed} s after rollout"
        );
    }

    #[test]
    fn top_speed() {
        // 114 to 116 mph in period road tests.
        let top = full_throttle(90.0)
            .iter()
            .map(|t| t.speed)
            .fold(0.0, f64::max)
            / MPH;
        assert!((113.0..=118.0).contains(&top), "top speed {top} mph");
    }

    #[test]
    fn top_speed_in_each_gear() {
        // At the 7,200 rpm limiter: 36, 60, 85 and 113 mph in first to fourth on 185/60R14s,
        // read as the speedometer reads it, from the driven wheels.
        let run = full_throttle(40.0);
        let radius = spec().rear.tire.radius;
        for (gear, mph) in [(1, 36.1), (2, 60.0), (3, 85.1), (4, 113.3)] {
            let most = run
                .iter()
                .filter(|t| t.gear == gear && t.shift_progress == 0.0)
                .map(|t| (t.wheels[2].omega + t.wheels[3].omega) / 2.0 * radius / MPH)
                .fold(0.0, f64::max);
            assert!((most / mph - 1.0).abs() < 0.03, "{most} mph in gear {gear}");
        }
    }

    #[test]
    fn brakes_60_to_0() {
        // About 140 ft in period tests (148 ft in one), on 185/60R14s without ABS.
        let mut car = Car::new(spec(), DVec3::ZERO, 0.0);
        car.roll(60.0 * MPH, 3);
        let start = car.telemetry().pos;
        let brake = Controls {
            brake: 1.0,
            clutch: 1.0,
            ..Default::default()
        };
        for _ in 0..1200 {
            car.step(DT, &brake, &Assists::default(), &GROUND);
            if car.telemetry().speed < 0.05 {
                break;
            }
        }
        let feet = (car.telemetry().pos - start).length() / 0.3048;
        assert!((130.0..=150.0).contains(&feet), "60 to 0 mph in {feet} ft");
    }

    #[test]
    fn holds_the_skidpad() {
        // 0.80 to 0.91 g quoted in period tests.
        let target = 20.0;
        let mut car = Car::new(spec(), DVec3::ZERO, 0.0);
        car.roll(target, 3);
        let (mut lateral, mut peak) = (0.0, 0.0_f64);
        let mut vel = car.telemetry().vel;
        for i in 0..1500 {
            let t = car.telemetry();
            let controls = Controls {
                throttle: (0.4 + 0.5 * (target - t.speed)).clamp(0.0, 1.0),
                steer: (i as f64 / 1200.0).min(1.0) * 0.4,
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
        assert!((0.80..=0.91).contains(&g), "peak lateral {g} g");
    }
}
