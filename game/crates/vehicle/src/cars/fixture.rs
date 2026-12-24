//! A test rig, plainly no real car: light, front-wheel drive, a small
//! engine without a turbo and five gears, so a swap from the coupe changes
//! everything the spec can.

use crate::spec::{
    AxleSpec, CarSpec, ClutchSpec, DiffSpec, Drive, EngineSpec, GearboxSpec, SteeringSpec,
    TireSpec, TurboSpec, GRAVITY,
};
use crate::tune::{Kit, Power};
use glam::{DVec2, DVec3};

pub fn spec() -> CarSpec {
    let mass = 900.0;
    let wheelbase = 2.30;
    let front_share = 0.60;
    let cg_height = 0.45;
    let static_length = 0.09;
    let spring = 22_000.0;
    let radius = 0.30;
    let axle = |z: f64, share: f64| {
        let load = mass * GRAVITY * share / 2.0;
        AxleSpec {
            z,
            half_track: 0.78,
            mount_y: radius + static_length - cg_height,
            spring,
            free_length: static_length + load / spring,
            travel: static_length + 0.10,
            bump: 1500.0,
            rebound: 2300.0,
            anti_roll: 12_000.0,
            tire: TireSpec {
                radius,
                mu_x: 1.05,
                mu_y: 0.95,
                peak_slip: 0.10,
                peak_angle: 0.13,
                slide: 0.80,
                load_sensitivity: 0.12,
                nominal_load: 2500.0,
                relax_x: 0.25,
                relax_y: 0.45,
                damp_x: 1500.0,
                damp_y: 3000.0,
                rolling_resistance: 0.013,
            },
            wheel_inertia: 0.8,
            brake_torque: 0.0,
            handbrake_torque: 0.0,
        }
    };
    let front_z = -wheelbase * (1.0 - front_share);
    CarSpec {
        id: "fixture",
        mass,
        inertia: DVec3::new(1100.0, 1250.0, 350.0),
        cg_height,
        half_extents: DVec2::new(0.88, 1.88),
        // The box is centered half way between the axles.
        box_offset: front_z + wheelbase / 2.0,
        drag_area: 0.45 * 1.6,
        speed_limit: 100.0 * 0.44704,
        engine: EngineSpec {
            idle_rpm: 900.0,
            redline_rpm: 7000.0,
            stall_rpm: 400.0,
            inertia: 0.12,
            torque_curve: vec![
                (500.0, 80.0),
                (1500.0, 115.0),
                (3000.0, 135.0),
                (4500.0, 150.0),
                (5500.0, 148.0),
                (6500.0, 135.0),
                (7000.0, 125.0),
                (7500.0, 100.0),
            ],
            na_fraction: 1.0,
            friction: [10.0, 0.008],
        },
        turbo: TurboSpec {
            max_boost_bar: 0.0,
            spool_rpm: [1000.0, 2000.0],
            spool_up: 1.0,
            spool_down: 1.0,
            holds: false,
        },
        clutch: ClutchSpec {
            torque: 300.0,
            slipping: 0.85,
            close_time: 0.10,
            launch_rpm: 2438.0,
        },
        gearbox: GearboxSpec {
            ratios: vec![3.25, 1.95, 1.36, 1.03, 0.82],
            reverse: 3.15,
            final_drive: 4.06,
            efficiency: 0.9,
            shift_time: 0.25,
        },
        drive: Drive::Front,
        diff: DiffSpec {
            bias_ratio: 1.5,
            preload: 20.0,
        },
        steering: SteeringSpec {
            max_angle: 0.60,
            ratio: 15.0,
            wheelbase,
        },
        front: AxleSpec {
            brake_torque: 1500.0,
            ..axle(front_z, front_share)
        },
        rear: AxleSpec {
            brake_torque: 700.0,
            handbrake_torque: 1200.0,
            anti_roll: 6000.0,
            ..axle(wheelbase * front_share, 1.0 - front_share)
        },
        kit: Kit {
            engine: [
                Power {
                    torque: 1.30,
                    launch: 200.0,
                    final_drive: 4.06,
                },
                Power {
                    torque: 1.60,
                    launch: 200.0,
                    final_drive: 4.06,
                },
            ],
            brakes: [1.0, 1.0],
        },
    }
}
