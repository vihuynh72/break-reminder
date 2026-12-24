//! A car in the traffic: what the game draws, and what its driver knows.

use crate::personality::Personality;
use glam::DVec3;
use pitstop_map::graph::{ConnId, LaneId};
use std::collections::VecDeque;

/// The body style, which sets the size of the box.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Sedan,
    Hatchback,
    Suv,
    Pickup,
    Van,
    /// A truck with a box behind its cab.
    BoxTruck,
    /// A tractor with a trailer, drawn and driven as one stiff box.
    // shortcut: it does not bend at the hitch, which shows only on turns
    // tighter than a freeway's; give it a second pose once trucks drive those.
    Semi,
}

impl Kind {
    /// Length and width in meters.
    pub fn size(self) -> (f32, f32) {
        match self {
            Kind::Sedan => (4.7, 1.8),
            Kind::Hatchback => (4.3, 1.78),
            Kind::Suv => (4.9, 1.95),
            Kind::Pickup => (5.6, 2.0),
            Kind::Van => (5.2, 2.0),
            Kind::BoxTruck => (7.6, 2.4),
            Kind::Semi => (16.8, 2.55),
        }
    }

    /// Mass by body, for sharing a shove, kg.
    pub fn mass(self) -> f64 {
        match self {
            Kind::Sedan => 1450.0,
            Kind::Hatchback => 1250.0,
            Kind::Suv => 2000.0,
            Kind::Pickup => 2300.0,
            Kind::Van => 2200.0,
            Kind::BoxTruck => 6000.0,
            Kind::Semi => 24_000.0,
        }
    }

    /// Whether it is too long for the streets, and keeps to the motorway.
    pub fn is_truck(self) -> bool {
        matches!(self, Kind::BoxTruck | Kind::Semi)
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
    /// How far the nose points up the slope, radians.
    pub pitch: f64,
    /// Meters per second.
    pub speed: f64,
    pub kind: Kind,
    pub length: f32,
    pub width: f32,
    /// Brake lights on.
    pub braking: bool,
    pub signal: Blinker,
    /// Both turn signals blink: it was hit hard and stays where it stands.
    pub hazards: bool,
    pub(crate) d: Driver,
}

/// A lane, or a connection through an intersection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Edge {
    Lane(LaneId),
    Conn(ConnId),
}

/// What holds a car up.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) enum Cause {
    #[default]
    Nothing,
    /// The car with this id, ahead on its route.
    Car(u32),
    /// The stop line before this connection.
    Line(ConnId),
    /// The end of a lane that leads nowhere, or a track that is not clear.
    End,
    /// The player's car.
    Player,
}

/// A connection reserved by a car, with the odometer readings at which its
/// front reaches the connection and its rear is out of it.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Hold {
    pub conn: ConnId,
    pub enter: f64,
    pub leave: f64,
}

#[derive(Debug, Clone)]
pub(crate) struct Driver {
    pub me: Personality,
    pub edge: Edge,
    /// How far the front bumper is along the edge's path.
    pub s: f64,
    /// Meters driven.
    pub odo: f64,
    /// The edges just driven, latest first, where the rear may still be.
    pub trail: [Option<Edge>; 4],
    /// The connections ahead in order. The first is at the end of the lane
    /// the car is on, or of the lane it is heading for.
    pub route: VecDeque<ConnId>,
    /// The connections this car has reserved through intersections.
    pub held: Vec<Hold>,
    /// The connection the car came to a stop at the line of, and when.
    pub stopped_at: Option<(ConnId, f64)>,
    /// The connection the car is waiting its turn for, and since when.
    pub claim: Option<(ConnId, f64)>,
    pub acc: f64,
    /// What the car is closing on or waiting for.
    pub cause: Cause,
    /// How far the car may move this step without reaching what is ahead.
    pub room: f64,
    /// When the driver last honked.
    pub honked: f64,
    /// Making room for the player to merge in.
    pub yielding: bool,
    /// Since when the car stands behind the player's car, which is in the way.
    pub blocked: Option<f64>,
    /// How fast it backs away to make room, m/s.
    pub back: f64,
    /// How far the box sits off the path, eased back to nothing after a lane
    /// change or a knock, and how far it is turned to the left of it, radians.
    pub offset: DVec3,
    pub askew: f64,
    /// The lane the car is moving over from, while it still overlaps it.
    pub from_lane: Option<LaneId>,
    /// Knocked out of its lane, until it drives on.
    pub knock: Option<Knock>,
}

/// How a car moves that was hit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Knock {
    /// Meters per second, and radians per second to the left.
    pub vel: DVec3,
    pub spin: f64,
    /// Seconds it waits once it stands before it drives on, or for good.
    pub wait: f64,
    /// It is out of the traffic in its lane: others see it where it stands.
    pub astray: bool,
}

impl Vehicle {
    /// Which way it goes and how fast, m/s: where its nose points, unless it
    /// backs away or was hit.
    pub fn velocity(&self) -> DVec3 {
        let ahead = DVec3::new(-self.yaw.sin(), 0.0, -self.yaw.cos());
        match &self.d.knock {
            Some(k) => k.vel,
            None if self.d.back > 0.0 => -ahead * self.d.back,
            None => ahead * self.speed,
        }
    }

    /// How fast it turns where it stands or slides, rad/s to the left: only
    /// after a hit off its middle.
    pub fn spin(&self) -> f64 {
        self.d.knock.map_or(0.0, |k| k.spin)
    }

    /// Whether this driver stays in a lane that leaves the freeway.
    pub(crate) fn exits(&self) -> bool {
        let roll = self.id.wrapping_mul(0x9E37_79B1) >> 16;
        !self.kind.is_truck() && f64::from(roll) < crate::freeway::EXITS * 65536.0
    }
}

impl Driver {
    pub fn holds(&self, c: ConnId) -> bool {
        self.held.iter().any(|h| h.conn == c)
    }
}
