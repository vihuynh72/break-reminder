//! A 90s twin-turbo coupe with a six-speed manual, driving the rear wheels.

use crate::spec::{
    AxleSpec, CarSpec, ClutchSpec, DiffSpec, Drive, EngineSpec, GearboxSpec, SteeringSpec,
    TireSpec, TurboSpec, GRAVITY,
};
use crate::tune::{Kit, Power};
use glam::{DVec2, DVec3};

pub fn spec() -> CarSpec {
    let mass = 1549.0;
    let wheelbase = 2.55;
    let front_share = 0.53;
    let cg_height = 0.46;
    let static_length = 0.09;
    let spring = 36_000.0;
    let tire = |radius: f64| TireSpec {
        radius,
        mu_x: 1.18,
        mu_y: 1.05,
        peak_slip: 0.10,
        peak_angle: 0.123,
        slide: 0.82,
        load_sensitivity: 0.12,
        nominal_load: 4000.0,
        relax_x: 0.25,
        relax_y: 0.45,
        damp_x: 2000.0,
        damp_y: 4500.0,
        rolling_resistance: 0.012,
    };
    let axle = |z: f64, half_track: f64, share: f64, radius: f64| {
        let load = mass * GRAVITY * share / 2.0;
        AxleSpec {
            z,
            half_track,
            mount_y: radius + static_length - cg_height,
            spring,
            free_length: static_length + load / spring,
            travel: static_length + 0.10,
            bump: 2300.0,
            rebound: 3500.0,
            anti_roll: 0.0,
            tire: tire(radius),
            wheel_inertia: 1.0,
            brake_torque: 0.0,
            handbrake_torque: 0.0,
        }
    };
    CarSpec {
        id: "coupe90",
        mass,
        inertia: DVec3::new(2400.0, 2600.0, 600.0),
        cg_height,
        half_extents: DVec2::new(0.905, 2.26),
        box_offset: 0.04,
        drag_area: 0.31 * 1.90,
        speed_limit: 155.0 * 0.44704,
        engine: EngineSpec {
            idle_rpm: 750.0,
            redline_rpm: 6800.0,
            stall_rpm: 350.0,
            inertia: 0.18,
            torque_curve: vec![
                (500.0, 250.0),
                (1000.0, 330.0),
                (1500.0, 370.0),
                (2000.0, 400.0),
                (2500.0, 415.0),
                (3000.0, 422.0),
                (3500.0, 426.0),
                (4000.0, 427.0),
                (4500.0, 424.0),
                (5000.0, 418.0),
                (5600.0, 407.55),
                (6000.0, 375.0),
                (6500.0, 340.0),
                (6800.0, 320.0),
                (7500.0, 260.0),
            ],
            na_fraction: 0.62,
            friction: [15.0, 0.010],
        },
        turbo: TurboSpec {
            max_boost_bar: 0.8,
            spool_rpm: [1500.0, 3200.0],
            spool_up: 0.45,
            spool_down: 1.0,
            holds: false,
        },
        clutch: ClutchSpec {
            torque: 650.0,
            slipping: 0.85,
            close_time: 0.10,
            launch_rpm: 1412.0,
        },
        gearbox: GearboxSpec {
            ratios: vec![3.827, 2.360, 1.685, 1.312, 1.000, 0.793],
            reverse: 3.280,
            final_drive: 3.133,
            efficiency: 0.88,
            shift_time: 0.22,
        },
        drive: Drive::Rear,
        diff: DiffSpec {
            bias_ratio: 2.5,
            preload: 40.0,
        },
        steering: SteeringSpec {
            max_angle: 0.55,
            ratio: 14.0,
            wheelbase,
        },
        front: AxleSpec {
            anti_roll: 32_000.0,
            brake_torque: 2500.0,
            ..axle(
                -wheelbase * (1.0 - front_share),
                0.760,
                front_share,
                tire_radius(235.0, 0.45),
            )
        },
        rear: AxleSpec {
            anti_roll: 20_000.0,
            wheel_inertia: 1.3,
            brake_torque: 1150.0,
            handbrake_torque: 2000.0,
            ..axle(
                wheelbase * front_share,
                0.7625,
                1.0 - front_share,
                tire_radius(255.0, 0.40),
            )
        },
        kit: Kit {
            engine: [
                Power {
                    torque: 1.40,
                    launch: 330.0,
                    final_drive: 3.133,
                },
                Power {
                    torque: 1.98,
                    launch: 330.0,
                    final_drive: 3.133,
                },
            ],
            brakes: [1.0, 1.0],
        },
    }
}

/// Radius of a tire on a 17-inch rim from its width (mm) and aspect ratio, m.
fn tire_radius(width: f64, aspect: f64) -> f64 {
    17.0 * 0.0254 / 2.0 + width / 1000.0 * aspect
}
