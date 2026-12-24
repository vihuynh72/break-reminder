//! The rules of a race and of a chase, in numbers alone: who may drive,
//! where a car is put back, which gate comes next, who is how far ahead.
//! The game asks them in every step and draws what they say; nothing here
//! knows the engine or the map.
//!
//! Positions are world meters, x east, y up, z south. A yaw of 0 faces north
//! (-z) and positive turns left. Places on a course are meters along its
//! line.

mod board;
mod chase;
mod event;
mod play;
mod run;

pub use board::{Board, Heat, Mark, Offer, Outcome, Say};
pub use chase::{Call, Chase, Facts, Order, Patrol, Ran, NOTICES, OVER};
pub use event::{Best, Event, Progress, Rival, Win};
pub use play::Play;
pub use run::Race;

use glam::DVec3;
use std::sync::Arc;

/// A car's number: 0 is the player's, rivals and police share the others.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CarId(pub u8);

/// How a car is set down: where, facing which way, and how fast along its
/// nose, m/s.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pose {
    pub pos: DVec3,
    pub yaw: f64,
    pub speed: f64,
}

/// How far a race is.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub enum Stage {
    #[default]
    Free,
    /// The picture is black while the cars are placed.
    Cut,
    /// So many seconds to the start.
    Count(f64),
    On,
    Done,
}

/// What a key or a card asks for: the event of that number, the last one
/// once more, or to be out of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ask {
    Start(usize),
    Again,
    Leave,
}

/// What everybody else goes by in this step.
#[derive(Debug, Clone, PartialEq)]
pub struct Rules {
    /// Neither a race nor a chase.
    pub roam: bool,
    pub chase: bool,
    /// Where the car goes when it is put back; none for the nearest road.
    pub back: Option<Pose>,
    /// So many times the usual traffic; none for what the player set.
    pub traffic: Option<f64>,
    /// The ways shut to traffic.
    pub shut: Arc<[u32]>,
    /// The hour the light is of; none for what the player set.
    pub hour: Option<f32>,
}

impl Default for Rules {
    fn default() -> Self {
        Self {
            roam: true,
            chase: false,
            back: None,
            traffic: None,
            shut: Arc::default(),
            hour: None,
        }
    }
}

/// How a car moved along the line in a step, and whether it is on the course.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Along {
    pub id: CarId,
    pub from: f64,
    pub to: f64,
    pub on: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum News {
    Go,
    Gate(CarId),
    Lap(CarId),
    Missed(CarId),
    /// With its time, s.
    Finish(CarId, f64),
    Over,
}

/// A course as the rules need it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Track {
    /// Tells it apart from every other, and from itself once it is changed.
    pub mark: u64,
    pub length: f64,
    /// 0: once through.
    pub laps: u32,
    pub gates: Vec<f64>,
    /// Where a car is put back from there on, every 400 m at least.
    pub back: Vec<(f64, Pose)>,
    /// The places on the grid, the player's first.
    pub slots: Vec<Pose>,
    pub shut: Arc<[u32]>,
}
