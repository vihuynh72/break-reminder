//! Traffic simulation on the lane graph: drivers follow their lanes, keep
//! their distance, obey signals and stop signs, and react to the player.

mod crash;
mod freeway;
mod idm;
mod lanechange;
mod lights;
mod net;
mod personality;
mod react;
mod rush;
mod signals;
mod sim;
mod soon;
mod spawn;
mod tracks;
mod vehicle;
mod yield_;

#[cfg(test)]
mod tests;

pub use lights::Crossing;
pub use net::{dead_ends, no_way_out};
pub use sim::TrafficSim;
pub use vehicle::{Blinker, Kind, Vehicle};

use glam::DVec3;
use pitstop_core::ipc::TrafficLevel;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TrafficConfig {
    pub level: TrafficLevel,
    /// Cars exist within this many meters of the player.
    pub radius_m: f64,
    pub max_vehicles: usize,
    /// The same seed gives the same traffic.
    pub seed: u64,
}

impl Default for TrafficConfig {
    fn default() -> Self {
        Self {
            level: TrafficLevel::Real,
            radius_m: 500.0,
            max_vehicles: 300,
            seed: 1,
        }
    }
}

/// What the traffic sees of the player's car.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct PlayerObs {
    /// The middle of the car's box at road height.
    pub pos: DVec3,
    /// Meters per second.
    pub vel: DVec3,
    /// 0 faces north (−Z); positive turns left.
    pub yaw: f64,
    /// Half the width, height and length of the car's box.
    pub half_extents: DVec3,
    pub signal_left: bool,
    pub signal_right: bool,
    pub horn: bool,
}

/// Somebody the traffic looks out for: the player or another racer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Racer {
    /// A number of its own for as long as it is there; the player's is 0.
    pub who: u32,
    pub car: PlayerObs,
}

/// Something a car did this step that the game should play, by vehicle id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    Honk(u32),
    Flash(u32),
    HardBrake(u32),
}
