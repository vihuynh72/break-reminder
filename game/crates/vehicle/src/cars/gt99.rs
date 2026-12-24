//! The "Raijin 26": a late-90s all-wheel-drive coupe, 2.6 litre twin-turbo
//! straight six, six-speed manual, 1,560 kg.
//!
//! Figures it is checked against, from a period road test of the real car:
//! 0 to 60 mph in 4.9 s and 0 to 100 mph in 12.3 s, first gear to 44 mph,
//! 70 to 0 mph in 151 ft, 0.88 g on the skidpad, 57% of the weight on the
//! front wheels; the export car's limiter at 155 mph; 280 PS quoted, about
//! 330 PS measured. All four wheels pull: about 35% of the torque goes to
//! the front, more when the rear wheels slip.

use crate::spec::{
    AxleSpec, CarSpec, ClutchSpec, DiffSpec, Drive, EngineSpec, GearboxSpec, SteeringSpec,
    TireSpec, TurboSpec, GRAVITY,
};
use crate::tune::{Kit, Power};
use glam::{DVec2, DVec3};

/// 245/40R18 on every corner, m.
const TIRE_RADIUS: f64 = 18.0 * 0.0254 / 2.0 + 0.245 * 0.40;

pub fn spec() -> CarSpec {
    let mass = 1560.0;
    let wheelbase = 2.665;
    let front_share = 0.565;
    let cg_height = 0.48;
    let static_length = 0.09;
    let tire = TireSpec {
        radius: TIRE_RADIUS,
        mu_x: 1.16,
        mu_y: 0.97,
        peak_slip: 0.10,
        peak_angle: 0.12,
        slide: 0.82,
        load_sensitivity: 0.12,
        nominal_load: 4200.0,
        relax_x: 0.25,
        relax_y: 0.45,
        damp_x: 2000.0,
        damp_y: 4500.0,
        rolling_resistance: 0.012,
    };
    let axle = |z: f64, half_track: f64, share: f64, spring: f64| {
        let load = mass * GRAVITY * share / 2.0;
        AxleSpec {
            z,
            half_track,
            mount_y: TIRE_RADIUS + static_length - cg_height,
            spring,
            free_length: static_length + load / spring,
            travel: static_length + 0.10,
            bump: 2500.0,
            rebound: 3800.0,
            anti_roll: 0.0,
            tire: tire.clone(),
            wheel_inertia: 1.1,
            brake_torque: 0.0,
            handbrake_torque: 0.0,
        }
    };
    CarSpec {
        id: "gt99",
        mass,
        inertia: DVec3::new(2600.0, 2850.0, 650.0),
        cg_height,
        half_extents: DVec2::new(0.8925, 2.30),
        // The body's middle is 3 cm behind the wheelbase's, which is behind the
        // center of mass by the nose-heavy weight split.
        box_offset: wheelbase * (front_share - 0.5) + 0.03,
        drag_area: 0.35 * 2.0,
        speed_limit: 155.0 * 0.44704,
        engine: EngineSpec {
            idle_rpm: 850.0,
            redline_rpm: 8000.0,
            stall_rpm: 400.0,
            inertia: 0.17,
            // Strong from 3,000 rpm, peak torque at 4,400, peak power at 6,800-7,000.
            torque_curve: vec![
                (500.0, 230.0),
                (1000.0, 280.0),
                (1500.0, 318.0),
                (2000.0, 350.0),
                (2500.0, 374.0),
                (3000.0, 392.0),
                (3500.0, 405.0),
                (4000.0, 413.0),
                (4400.0, 415.0),
                (5000.0, 408.0),
                (5500.0, 392.0),
                (6000.0, 372.0),
                (6500.0, 355.0),
                (6800.0, 344.0),
                (7000.0, 334.0),
                (7500.0, 300.0),
                (8000.0, 262.0),
                (8500.0, 225.0),
            ],
            na_fraction: 0.60,
            friction: [16.0, 0.011],
        },
        turbo: TurboSpec {
            max_boost_bar: 0.9,
            spool_rpm: [2400.0, 4000.0],
            spool_up: 0.5,
            spool_down: 1.0,
            holds: false,
        },
        clutch: ClutchSpec {
            torque: 700.0,
            slipping: 0.85,
            close_time: 0.10,
            launch_rpm: 2057.0,
        },
        gearbox: GearboxSpec {
            ratios: vec![3.827, 2.360, 1.685, 1.312, 1.000, 0.793],
            reverse: 3.280,
            final_drive: 3.545,
            // The gears, the transfer to the front axle and three differentials.
            efficiency: 0.82,
            shift_time: 0.24,
        },
        drive: Drive::All {
            front: 0.35,
            center: DiffSpec {
                bias_ratio: 2.0,
                preload: 50.0,
            },
        },
        diff: DiffSpec {
            bias_ratio: 2.8,
            preload: 60.0,
        },
        steering: SteeringSpec {
            max_angle: 0.55,
            ratio: 14.0,
            wheelbase,
        },
        front: AxleSpec {
            anti_roll: 36_000.0,
            brake_torque: 2700.0,
            ..axle(
                -wheelbase * (1.0 - front_share),
                0.740,
                front_share,
                40_000.0,
            )
        },
        rear: AxleSpec {
            anti_roll: 20_000.0,
            wheel_inertia: 1.3,
            brake_torque: 1300.0,
            handbrake_torque: 2000.0,
            ..axle(wheelbase * front_share, 0.745, 1.0 - front_share, 36_000.0)
        },
        kit: Kit {
            engine: [
                Power {
                    torque: 1.43,
                    launch: 350.0,
                    final_drive: 3.545,
                },
                Power {
                    torque: 1.92,
                    launch: 375.0,
                    final_drive: 3.545,
                },
            ],
            brakes: [1.0, 1.0],
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::{Engine, RPM};
    use crate::tests::{cruise, forward, DT, G, GROUND};
    use crate::{Assists, Car, Controls, Telemetry};

    const MPH: f64 = 0.44704;
    /// Magazines start the clock once the car has rolled one foot.
    const ROLLOUT: f64 = 0.3048;

    /// At rest in first with the engine idling.
    fn in_first() -> (Car, Controls) {
        let mut car = Car::new(spec(), DVec3::ZERO, 0.0);
        let first = Controls {
            gear: Some(1),
            ..Default::default()
        };
        for _ in 0..60 {
            car.step(DT, &first, &Assists::default(), &GROUND);
        }
        (car, first)
    }

    /// Full throttle from rest, shifting up at the limiter.
    fn full_throttle(seconds: f64) -> Vec<Telemetry> {
        let (mut car, first) = in_first();
        let mut run = vec![car.telemetry()];
        for _ in 0..(seconds / DT) as usize {
            let t = car.telemetry();
            let shift_up = t.rpm >= 7950.0 && t.shift_progress == 0.0 && t.gear < 6;
            let full = Controls {
                throttle: 1.0,
                shift_up,
                ..first
            };
            car.step(DT, &full, &Assists::default(), &GROUND);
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

    /// Prints the run from rest: `cargo test -p pitstop-vehicle -- --ignored gt99 --nocapture`.
    #[test]
    #[ignore]
    fn report() {
        let run = full_throttle(14.0);
        for (i, t) in run.iter().enumerate().step_by(15) {
            let spin = t.wheels[2]
                .slip_ratio
                .abs()
                .max(t.wheels[3].slip_ratio.abs());
            eprintln!(
                "{:5.2} s {:6.1} mph gear {} {:5.0} rpm boost {:.2} spin {:.3}",
                i as f64 * DT,
                t.speed / MPH,
                t.gear,
                t.rpm,
                t.boost,
                spin
            );
        }
    }

    #[test]
    fn engine_makes_its_measured_power() {
        let e = spec().engine;
        let peak = Engine::full_torque(&e, 4400.0, 1.0);
        assert!((peak / 415.0 - 1.0).abs() < 0.02, "torque {peak}");
        let power = |rpm: f64| Engine::full_torque(&e, rpm, 1.0) * rpm * RPM;
        assert!(
            (power(6800.0) / 245_000.0 - 1.0).abs() < 0.02,
            "{} W",
            power(6800.0)
        );
        for rpm in (1000..=8000).step_by(50).map(f64::from) {
            assert!(power(rpm) <= power(6800.0) * 1.005, "{rpm} rpm");
        }
        // The quoted figure, 280 PS, is well under what it makes.
        assert!(power(6800.0) > 206_000.0 * 1.15);
    }

    #[test]
    fn speed_in_each_gear() {
        let s = spec();
        let run = full_throttle(30.0);
        // Read at the rear wheels, as the speedometer does, so slip in the low
        // gears does not count against the gearing.
        let wheels = |t: &Telemetry| (t.wheels[2].omega + t.wheels[3].omega) / 2.0 * TIRE_RADIUS;
        for gear in 1..=4 {
            let ratio = s.gearbox.ratios[gear as usize - 1] * s.gearbox.final_drive;
            let at_redline = s.engine.redline_rpm * RPM / ratio * TIRE_RADIUS;
            let top = run
                .iter()
                .filter(|t| t.gear == gear && t.shift_progress == 0.0)
                .map(wheels)
                .fold(0.0, f64::max);
            assert!(
                (top / at_redline - 1.0).abs() < 0.02,
                "gear {gear}: {} mph against {} mph",
                top / MPH,
                at_redline / MPH
            );
        }
        let first = run
            .iter()
            .filter(|t| t.gear == 1)
            .map(|t| t.speed)
            .fold(0.0, f64::max);
        assert!(
            (first / MPH / 44.0 - 1.0).abs() < 0.04,
            "first to {} mph",
            first / MPH
        );
    }

    #[test]
    fn accelerates_like_the_road_test() {
        let run = full_throttle(20.0);
        let rolled = when(&run, ROLLOUT, |t| (t.pos - run[0].pos).length());
        let sixty = when(&run, 60.0 * MPH, |t| t.speed) - rolled;
        let hundred = when(&run, 100.0 * MPH, |t| t.speed) - rolled;
        assert!((4.6..=5.2).contains(&sixty), "0 to 60 mph in {sixty} s");
        assert!(
            (11.6..=13.0).contains(&hundred),
            "0 to 100 mph in {hundred} s"
        );
    }

    #[test]
    fn top_speed_is_the_limiter() {
        let top = full_throttle(60.0)
            .iter()
            .map(|t| t.speed)
            .fold(0.0, f64::max);
        assert!((153.0..=156.0).contains(&(top / MPH)), "{} mph", top / MPH);
    }

    #[test]
    fn brakes_70_to_0() {
        let mut car = Car::new(spec(), DVec3::ZERO, 0.0);
        car.roll(70.0 * MPH, 4);
        let (start, dir) = (car.telemetry().pos, forward(&car.telemetry()));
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
        let feet = (car.telemetry().pos - start).dot(dir) / 0.3048;
        assert!((143.0..=160.0).contains(&feet), "70 to 0 mph in {feet} ft");
    }

    #[test]
    fn skidpad() {
        let target = 20.0;
        let mut car = Car::new(spec(), DVec3::ZERO, 0.0);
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
        assert!(
            (0.84..=0.93).contains(&(peak / G)),
            "peak lateral {} g",
            peak / G
        );
    }

    #[test]
    fn pulls_away_straight_without_much_wheelspin() {
        let run = full_throttle(2.0);
        let spin = run
            .iter()
            .map(|t| {
                t.wheels[2]
                    .slip_ratio
                    .abs()
                    .max(t.wheels[3].slip_ratio.abs())
            })
            .fold(0.0, f64::max);
        let metre = when(&run, 1.0, |t| (t.pos - run[0].pos).length());
        let strayed = run.iter().map(|t| t.pos.x.abs()).fold(0.0, f64::max);
        assert!(
            spin < 0.25 && metre < 0.9 && strayed < 0.05,
            "spin {spin}, 1 m in {metre} s, {strayed} m off"
        );
    }
}
