//! The "Arvena V6": an early-90s mid-engined two-seater with a 3.0 litre
//! naturally aspirated V6 behind the seats, a five-speed manual and rear
//! drive. The engine's place shows in the axle loads (42% front) and a
//! smaller yaw inertia than a front-engined car of its weight.

use crate::spec::{
    AxleSpec, CarSpec, ClutchSpec, DiffSpec, Drive, EngineSpec, GearboxSpec, SteeringSpec,
    TireSpec, TurboSpec, GRAVITY,
};
use crate::tune::{Kit, Power};
use glam::{DVec2, DVec3};

pub fn spec() -> CarSpec {
    let mass = 1370.0;
    let wheelbase = 2.53;
    let front_share = 0.42;
    let cg_height = 0.44;
    let static_length = 0.09;
    let tire = |radius: f64| TireSpec {
        radius,
        mu_x: 1.08,
        mu_y: 0.97,
        peak_slip: 0.10,
        peak_angle: 0.123,
        slide: 0.82,
        load_sensitivity: 0.12,
        nominal_load: 3500.0,
        relax_x: 0.25,
        relax_y: 0.45,
        damp_x: 1800.0,
        damp_y: 4000.0,
        rolling_resistance: 0.012,
    };
    let axle = |z: f64, half_track: f64, share: f64, radius: f64, spring: f64| {
        let load = mass * GRAVITY * share / 2.0;
        AxleSpec {
            z,
            half_track,
            mount_y: radius + static_length - cg_height,
            spring,
            free_length: static_length + load / spring,
            travel: static_length + 0.10,
            bump: 2000.0,
            rebound: 3200.0,
            anti_roll: 0.0,
            tire: tire(radius),
            wheel_inertia: 0.9,
            brake_torque: 0.0,
            handbrake_torque: 0.0,
        }
    };
    CarSpec {
        id: "wedge91",
        mass,
        inertia: DVec3::new(1900.0, 2050.0, 450.0),
        cg_height,
        half_extents: DVec2::new(0.905, 2.215),
        // The body runs further behind the axles than ahead of them.
        box_offset: -0.12,
        drag_area: 0.32 * 1.78,
        // No speed limiter.
        speed_limit: 90.0,
        engine: EngineSpec {
            idle_rpm: 800.0,
            redline_rpm: 8000.0,
            stall_rpm: 400.0,
            inertia: 0.13,
            // Variable valve timing lifts the top end past 5,000 rpm.
            torque_curve: vec![
                (500.0, 150.0),
                (1000.0, 205.0),
                (1500.0, 228.0),
                (2000.0, 240.0),
                (2500.0, 248.0),
                (3000.0, 254.0),
                (3500.0, 258.0),
                (4000.0, 262.0),
                (4500.0, 268.0),
                (5000.0, 280.0),
                (5300.0, 284.7),
                (5800.0, 283.0),
                (6300.0, 279.0),
                (6800.0, 275.0),
                (7100.0, 270.8),
                (7500.0, 250.0),
                (8000.0, 228.0),
                (8500.0, 200.0),
            ],
            na_fraction: 1.0,
            friction: [12.0, 0.009],
        },
        turbo: TurboSpec {
            max_boost_bar: 0.0,
            spool_rpm: [1000.0, 2000.0],
            spool_up: 1.0,
            spool_down: 1.0,
            holds: false,
        },
        clutch: ClutchSpec {
            torque: 460.0,
            slipping: 0.85,
            close_time: 0.10,
            launch_rpm: 2125.0,
        },
        gearbox: GearboxSpec {
            ratios: vec![3.071, 1.727, 1.230, 0.967, 0.771],
            reverse: 3.186,
            final_drive: 4.062,
            // Gears, joints and the tires' own losses.
            efficiency: 0.85,
            shift_time: 0.20,
        },
        drive: Drive::Rear,
        diff: DiffSpec {
            bias_ratio: 2.0,
            preload: 30.0,
        },
        steering: SteeringSpec {
            // 3.2 turns lock to lock at about 19.5:1.
            max_angle: 0.515,
            ratio: 19.5,
            wheelbase,
        },
        front: AxleSpec {
            anti_roll: 30_000.0,
            brake_torque: 2000.0,
            ..axle(
                -wheelbase * (1.0 - front_share),
                0.755,
                front_share,
                tire_radius(15.0, 205.0, 0.50),
                28_000.0,
            )
        },
        rear: AxleSpec {
            anti_roll: 14_000.0,
            bump: 2600.0,
            rebound: 4000.0,
            wheel_inertia: 1.1,
            brake_torque: 1200.0,
            handbrake_torque: 1800.0,
            ..axle(
                wheelbase * front_share,
                0.765,
                1.0 - front_share,
                tire_radius(16.0, 225.0, 0.50),
                40_000.0,
            )
        },
        kit: Kit {
            engine: [
                Power {
                    torque: 1.48,
                    launch: 306.0,
                    final_drive: 4.062,
                },
                Power {
                    torque: 2.04,
                    launch: 385.0,
                    final_drive: 3.8,
                },
            ],
            brakes: [1.0, 1.0],
        },
    }
}

/// Radius of a tire from its rim (inches), width (mm) and aspect ratio, m.
fn tire_radius(rim: f64, width: f64, aspect: f64) -> f64 {
    rim * 0.0254 / 2.0 + width / 1000.0 * aspect
}

/// Figures against the published ones for the car this one is like.
#[cfg(test)]
mod tests {
    use super::spec;
    use crate::engine::{Engine, RPM};
    use crate::gearbox::Gearbox;
    use crate::tests::{cruise, forward, DT, G, GROUND};
    use crate::{Assists, Car, Controls, Telemetry};
    use glam::DVec3;

    const MPH: f64 = 0.44704;
    /// Magazines start the clock once the car has rolled one foot.
    const ROLLOUT: f64 = 0.3048;
    const SHIFT_RPM: f64 = 7900.0;

    #[test]
    fn engine_makes_its_rated_power_and_torque() {
        // 270 hp at 7,100 rpm and 210 lb-ft at 5,300 rpm.
        let spec = spec().engine;
        let torque = Engine::full_torque(&spec, 5300.0, 0.0);
        assert!((torque / 284.7 - 1.0).abs() < 0.01, "torque {torque}");
        let power = Engine::full_torque(&spec, 7100.0, 0.0) * 7100.0 * RPM;
        assert!((power / 201_300.0 - 1.0).abs() < 0.01, "power {power}");
        for rpm in (1000..=8000).step_by(50).map(f64::from) {
            let t = Engine::full_torque(&spec, rpm, 0.0);
            assert!(
                t <= torque + 1e-9 && t * rpm * RPM <= power + 1e-6,
                "{rpm} rpm"
            );
        }
    }

    /// Full throttle from rest in first, shifting up just short of the limiter.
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
        let top = car.spec.gearbox.ratios.len() as i8;
        let mut run = vec![car.telemetry()];
        for _ in 0..(seconds / DT) as usize {
            let t = car.telemetry();
            let shift_up = t.rpm >= SHIFT_RPM && t.shift_progress == 0.0 && t.gear < top;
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

    fn when(run: &[Telemetry], target: f64, key: impl Fn(&Telemetry) -> f64) -> f64 {
        let i = run
            .iter()
            .position(|t| key(t) >= target)
            .expect("never got there");
        let (a, b) = (key(&run[i - 1]), key(&run[i]));
        (i as f64 - 1.0 + (target - a) / (b - a)) * DT
    }

    /// 0 to 60 mph after a one-foot rollout.
    fn zero_to_sixty() -> f64 {
        let run = full_throttle(10.0);
        let sixty = when(&run, 60.0 * MPH, |t| t.speed);
        sixty - when(&run, ROLLOUT, |t| (t.pos - run[0].pos).length())
    }

    #[test]
    fn sixty_mph_in_five_and_a_half_seconds() {
        // Magazine tests of the five-speed car ran 5.2 to 5.7 s.
        let t = zero_to_sixty();
        assert!((5.0..=5.8).contains(&t), "0 to 60 mph in {t} s");
    }

    /// Fastest the car goes held flat out in `gear` for `seconds`, m/s.
    fn flat_out(gear: i8, from: f64, seconds: f64) -> f64 {
        let mut car = Car::new(spec(), DVec3::ZERO, 0.0);
        car.roll(from, gear);
        let full = Controls {
            throttle: 1.0,
            ..Default::default()
        };
        let mut top: f64 = 0.0;
        for _ in 0..(seconds / DT) as usize {
            car.step(DT, &full, &Assists::default(), &GROUND);
            top = top.max(car.telemetry().speed);
        }
        top
    }

    #[test]
    fn top_speed_in_each_gear() {
        // The limiter at 8,000 rpm on the rear tires sets the first four;
        // fifth is held back by the air at 168 mph.
        let s = spec();
        let radius = s.rear.tire.radius;
        for gear in 1..=4 {
            let limit = s.engine.redline_rpm * RPM * radius / Gearbox::ratio_of(&s.gearbox, gear);
            let top = flat_out(gear, limit * 0.6, 45.0);
            assert!(
                (top / limit - 1.0).abs() < 0.02,
                "gear {gear}: {:.1} mph, the limiter's {:.1}",
                top / MPH,
                limit / MPH
            );
        }
        let top = flat_out(5, 55.0, 90.0) / MPH;
        assert!((164.0..=172.0).contains(&top), "top speed {top} mph");
    }

    /// Distance from `speed` to rest under full brake, m.
    fn stop(speed: f64) -> f64 {
        let mut car = Car::new(spec(), DVec3::ZERO, 0.0);
        car.roll(speed, 3);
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
        (car.telemetry().pos - start).dot(dir)
    }

    #[test]
    fn brakes_60_to_0() {
        // Published stops from 60 mph ran 115 to 128 ft.
        let d = stop(60.0 * MPH);
        assert!((35.0..=39.0).contains(&d), "{d} m");
    }

    /// Peak sideways grip on a widening circle at a steady 20 m/s, g.
    fn skidpad() -> f64 {
        let target = 20.0;
        let mut car = Car::new(spec(), DVec3::ZERO, 0.0);
        car.roll(target, 3);
        let (mut lateral, mut peak) = (0.0, 0.0_f64);
        let mut vel = car.telemetry().vel;
        for i in 0..1500 {
            let t = car.telemetry();
            let controls = Controls {
                throttle: cruise(&t, target),
                steer: (i as f64 / 1200.0).min(1.0) * 0.45,
                ..Default::default()
            };
            car.step(DT, &controls, &Assists::OFF, &GROUND);
            let t = car.telemetry();
            let a = ((t.vel - vel) / DT).dot(t.rot * DVec3::X);
            vel = t.vel;
            lateral += (a.abs() - lateral) * DT / 0.5;
            peak = peak.max(lateral);
        }
        peak / G
    }

    #[test]
    fn steady_cornering() {
        // Skidpad tests of the car on its 1991 tires gave 0.86 to 0.91 g.
        let g = skidpad();
        assert!((0.85..=0.93).contains(&g), "{g} g");
    }

    #[test]
    #[ignore]
    fn report() {
        eprintln!("0-60 mph: {:.2} s after rollout", zero_to_sixty());
        let s = spec();
        for gear in 1..=4 {
            let limit = s.engine.redline_rpm * RPM * s.rear.tire.radius
                / Gearbox::ratio_of(&s.gearbox, gear);
            eprintln!(
                "gear {gear}: {:.1} mph",
                flat_out(gear, limit * 0.6, 45.0) / MPH
            );
        }
        eprintln!("top: {:.1} mph", flat_out(5, 55.0, 90.0) / MPH);
        eprintln!("60-0 mph: {:.1} m", stop(60.0 * MPH));
        eprintln!("skidpad: {:.3} g", skidpad());
    }
}
