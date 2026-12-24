//! The numbers that describe a car. Each car's are in `cars`.
//!
//! Body axes: x right, y up, z back, so the car faces -z. The origin is the
//! center of mass.

use crate::tune::Kit;
use glam::{DVec2, DVec3};

pub use crate::cars::coupe90::spec as coupe90;

pub const GRAVITY: f64 = 9.81;

#[derive(Debug, Clone)]
pub struct CarSpec {
    /// The car's id in the catalogue, which also gives its name.
    pub id: &'static str,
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
    pub clutch: ClutchSpec,
    pub gearbox: GearboxSpec,
    pub drive: Drive,
    /// Each driven axle's differential.
    pub diff: DiffSpec,
    pub steering: SteeringSpec,
    pub front: AxleSpec,
    pub rear: AxleSpec,
    /// The parts made for it.
    pub kit: Kit,
}

/// The wheels the engine turns.
#[derive(Debug, Clone)]
pub enum Drive {
    Rear,
    Front,
    /// Both axles, through a center differential that sends `front` of the
    /// torque to the front axle and locks as `center` says.
    All {
        front: f64,
        center: DiffSpec,
    },
}

impl CarSpec {
    /// The axle that takes the most of the engine's torque.
    pub fn driven_axle(&self) -> &AxleSpec {
        if self.drive.split()[0] > 0.5 {
            &self.front
        } else {
            &self.rear
        }
    }
}

impl Drive {
    /// The share of the engine's torque the front and the rear axle take.
    pub fn split(&self) -> [f64; 2] {
        match *self {
            Drive::Rear => [0.0, 1.0],
            Drive::Front => [1.0, 0.0],
            Drive::All { front, .. } => [front, 1.0 - front],
        }
    }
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
    /// Whether the boost stays while the pedal is down and a gear change or a
    /// helper holds the throttle back: the spark is cut then, not the air.
    pub holds: bool,
}

/// The clutch, and how the automatic clutch works it.
#[derive(Debug, Clone)]
pub struct ClutchSpec {
    /// Torque it carries fully engaged, N·m, and the share of that it carries
    /// at most while it slips to pull away, rather than dumping the flywheel's
    /// speed into the tires.
    pub torque: f64,
    pub slipping: f64,
    /// Time it takes to close after a gear change, s.
    pub close_time: f64,
    /// Engine speed it starts to bite at with the throttle down, rpm: where
    /// this engine pulls, as built where it first makes 85% of its most
    /// torque.
    pub launch_rpm: f64,
}

#[derive(Debug, Clone)]
pub struct GearboxSpec {
    /// First to top, as many as the car has.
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
