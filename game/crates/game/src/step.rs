//! The order of a fixed step, and the cars as those who drive see them.

use bevy::math::{DVec2, DVec3};
use bevy::prelude::*;
use pitstop_race::CarId;

/// The parts of a step, in their order: the first five in `FixedUpdate`, the
/// others in `FixedPostUpdate`. A crash is so solved, judged and heard in
/// the step it happens in.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Step {
    /// The clocks, and what a car touched in the last step is forgotten.
    Clock,
    Player,
    /// The other real cars' drivers look round and say what they want.
    Drivers,
    /// The other real cars drive.
    Others,
    /// Real cars against each other.
    Touch,
    /// Real cars against the traffic, and the traffic drives.
    Traffic,
    People,
    /// The chase, then the race.
    Judge,
    /// What the cars did, for those who draw and sound it.
    Tell,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Who {
    Car(CarId),
    Traffic(u32),
}

/// A car by the middle of its box, at road height.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Seen {
    pub who: Who,
    pub pos: DVec3,
    pub vel: DVec3,
    pub yaw: f64,
    pub half: DVec2,
    /// How many times it was set down elsewhere.
    pub puts: u32,
}

/// All cars as the last step left them, real ones first. One that was just
/// set down is not among them.
#[derive(Resource, Debug, Clone, Default)]
pub struct Eyes(pub Vec<Seen>);

/// What a car touched; a post by its radius, m.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Against {
    Wall,
    Post(f64),
    Car(CarId),
    Traffic(u32),
    Person,
}
