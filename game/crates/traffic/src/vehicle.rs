//! A car in the traffic: what the game draws, and what its driver knows.

use crate::personality::Personality;
use glam::DVec3;
use pitstop_map::graph::{ConnId, LaneId};
use std::collections::VecDeque;

/// The body style, which sets the size of the box.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Sedan,
    Suv,
    Pickup,
    Van,
}

impl Kind {
    /// Length and width in meters.
    pub fn size(self) -> (f32, f32) {
        match self {
            Kind::Sedan => (4.7, 1.8),
            Kind::Suv => (4.9, 1.95),
            Kind::Pickup => (5.6, 2.0),
            Kind::Van => (5.2, 2.0),
        }
    }
}

/// The turn signal that is blinking.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Blinker {
    #[default]
    Off,
    Left,
    Right,
}

#[derive(Debug, Clone)]
pub struct Vehicle {
    pub id: u32,
    /// The middle of the box at road height.
    pub pos: DVec3,
    /// 0 faces north (−Z); positive turns left.
    pub yaw: f64,
    /// Meters per second.
    pub speed: f64,
    pub kind: Kind,
    pub length: f32,
    pub width: f32,
    /// Brake lights on.
    pub braking: bool,
    pub signal: Blinker,
    pub(crate) d: Driver,
}

/// A lane, or a connection through an intersection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Edge {
    Lane(LaneId),
    Conn(ConnId),
}

#[derive(Debug, Clone)]
pub(crate) struct Driver {
    pub me: Personality,
    pub edge: Edge,
    /// How far the front bumper is along the edge's path.
    pub s: f64,
    /// The edges just driven, latest first, where the rear may still be.
    pub trail: [Option<Edge>; 4],
    /// The connections ahead in order. The first is at the end of the lane
    /// the car is on, or of the lane it is heading for.
    pub route: VecDeque<ConnId>,
    /// The connection this car has reserved through an intersection.
    pub held: Option<ConnId>,
    /// When the car came to a stop at its stop line.
    pub stopped_at: Option<f64>,
    pub acc: f64,
    /// How far the car may move this step without reaching what is ahead.
    pub room: f64,
    /// When the driver last honked.
    pub honked: f64,
    /// Making room for the player to merge in.
    pub yielding: bool,
    /// How far the box sits off the path, eased back to nothing after a lane
    /// change or a bump.
    pub offset: DVec3,
    /// The lane the car is moving over from, while it still overlaps it.
    pub from_lane: Option<LaneId>,
    /// Sliding after a bump: its velocity, then seconds left to wait once stopped.
    pub bumped: Option<(DVec3, f64)>,
}

impl Driver {
    /// The connection at the end of the lane the car is on.
    pub fn next(&self) -> Option<ConnId> {
        self.route.front().copied()
    }
}
