//! The numbers that describe a car, and the first car.
//!
//! Body axes: x right, y up, z back, so the car faces -z. The origin is the
//! center of mass.

use glam::{DVec2, DVec3};

pub const GRAVITY: f64 = 9.81;

#[derive(Debug, Clone)]
pub struct CarSpec {
    pub id: &'static str,
    pub name: &'static str,
    /// kg
    pub mass: f64,
    /// Moments of inertia about the body's x, y and z axes, kg·m².
    pub inertia: DVec3,
    /// Center of mass above flat ground at rest, m.
    pub cg_height: f64,
    /// Footprint half width (x) and half length (z) for collisions, m.
    pub half_extents: DVec2,
    /// Footprint center behind the center of mass, m.
    pub box_offset: f64,
    /// Drag coefficient times frontal area, m².
    pub drag_area: f64,
    /// Speed above which the engine computer cuts fuel, m/s.
    pub speed_limit: f64,
    pub engine: EngineSpec,
    pub turbo: TurboSpec,
    /// Torque the clutch carries fully engaged, N·m.
    pub clutch_torque: f64,
    pub gearbox: GearboxSpec,
    pub diff: DiffSpec,
    pub steering: SteeringSpec,
    pub front: AxleSpec,
    /// The driven axle.
    pub rear: AxleSpec,
}

#[derive(Debug, Clone)]
pub struct EngineSpec {
    pub idle_rpm: f64,
    pub redline_rpm: f64,
    /// Below this the engine stops.
    pub stall_rpm: f64,
    /// Crank, flywheel and clutch, kg·m².
    pub inertia: f64,
    /// (rpm, N·m) at the flywheel, full throttle, full boost.
    pub torque_curve: Vec<(f64, f64)>,
    /// Share of the full-boost torque the engine makes with no boost.
    pub na_fraction: f64,
    /// Friction torque: a + b·rpm, N·m.
    pub friction: [f64; 2],
}

#[derive(Debug, Clone)]
pub struct TurboSpec {
    pub max_boost_bar: f64,
    /// Exhaust flow starts spinning the turbos here and is enough for full boost here.
    pub spool_rpm: [f64; 2],
    /// Time constants for the turbine to spin up and to coast down, s.
    pub spool_up: f64,
    pub spool_down: f64,
}

#[derive(Debug, Clone)]
pub struct GearboxSpec {
    /// First to sixth.
    pub ratios: Vec<f64>,
    pub reverse: f64,
    pub final_drive: f64,
    /// Share of the engine's torque that reaches the wheels.
    pub efficiency: f64,
    /// Time the lever takes from one gear to the next, s.
    pub shift_time: f64,
}

#[derive(Debug, Clone)]
pub struct DiffSpec {
    /// Torque-sensing limited slip: the most torque one side can take over the other.
    pub bias_ratio: f64,
    /// Locking torque with no input torque, N·m.
    pub preload: f64,
}

#[derive(Debug, Clone)]
pub struct SteeringSpec {
    /// Road wheel angle at full lock, rad.
    pub max_angle: f64,
    /// Steering wheel turns per road wheel turn.
    pub ratio: f64,
    pub wheelbase: f64,
}

#[derive(Debug, Clone)]
pub struct AxleSpec {
    /// Axle position along the body z axis, m.
    pub z: f64,
    pub half_track: f64,
    /// Top of each strut's travel in body y, m.
    pub mount_y: f64,
    /// Wheel rate, N/m.
    pub spring: f64,
    /// Strut length at which the spring would carry nothing, m.
    pub free_length: f64,
    /// Strut length at full droop; zero is full bump, m.
    pub travel: f64,
    /// Damping in compression and extension, N·s/m.
    pub bump: f64,
    pub rebound: f64,
    /// Force per meter of difference between the two sides, N/m.
    pub anti_roll: f64,
    pub tire: TireSpec,
    /// Wheel, tire, brake disc and half shaft, kg·m².
    pub wheel_inertia: f64,
    /// Brake torque per wheel at full pedal, N·m.
    pub brake_torque: f64,
    pub handbrake_torque: f64,
}

#[derive(Debug, Clone)]
pub struct TireSpec {
    pub radius: f64,
    /// Peak friction along and across the tire at the nominal load.
    pub mu_x: f64,
    pub mu_y: f64,
    /// Slip ratio and slip angle tangent where grip peaks.
    pub peak_slip: f64,
    pub peak_angle: f64,
    /// Grip when fully sliding, as a share of peak.
    pub slide: f64,
    /// Fall in friction per unit of extra load over nominal.
    pub load_sensitivity: f64,
    pub nominal_load: f64,
    /// Distance rolled for slip to build up, m.
    pub relax_x: f64,
    pub relax_y: f64,
    /// Carcass damping, N·s/m.
    pub damp_x: f64,
    pub damp_y: f64,
    pub rolling_resistance: f64,
}

/// The "Supero 3.0": a 90s twin-turbo coupe with a six-speed manual.
pub fn coupe90() -> CarSpec {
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
        name: "Supero 3.0",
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
        },
        clutch_torque: 650.0,
        gearbox: GearboxSpec {
            ratios: vec![3.827, 2.360, 1.685, 1.312, 1.000, 0.793],
            reverse: 3.280,
            final_drive: 3.133,
            efficiency: 0.88,
            shift_time: 0.22,
        },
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
    }
}

/// Radius of a tire on a 17-inch rim from its width (mm) and aspect ratio, m.
fn tire_radius(width: f64, aspect: f64) -> f64 {
    17.0 * 0.0254 / 2.0 + width / 1000.0 * aspect
}
