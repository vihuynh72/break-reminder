//! The lane-level road graph. Every id is an index into the matching list.

use glam::{DVec2, DVec3};
use serde::{Deserialize, Serialize};

pub type NodeId = u32;
pub type SegId = u32;
pub type LaneId = u32;
pub type ConnId = u32;
pub type SignalId = u32;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RoadGraph {
    pub nodes: Vec<Node>,
    pub segments: Vec<Segment>,
    pub lanes: Vec<Lane>,
    pub connections: Vec<Connection>,
    pub signals: Vec<Signal>,
    /// Not in a map pack: added by the game to the graph it drives on.
    #[serde(skip)]
    pub driveways: Vec<Driveway>,
}

/// Where a drive or a pedestrian mall leaves a street across its walk: the
/// walk leaves a gap there, paved at the road's height, so a car rolls
/// through without a curb.
#[derive(Debug, Clone, PartialEq)]
pub struct Driveway {
    /// From the road's middle to past the back of its walk, at the road's
    /// height.
    pub from: DVec3,
    pub to: DVec3,
    pub width: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Control {
    None,
    Yield,
    Stop,
    AllWayStop,
    Signal(SignalId),
    /// The road is closed here: the edge of the mapped area.
    Closure,
}

/// A place where segments meet.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Node {
    pub pos: DVec3,
    pub control: Control,
    /// The intersection area on the ground plane, as `(x, z)` points.
    pub outline: Vec<DVec2>,
    pub segments: Vec<SegId>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RoadClass {
    Motorway,
    Ramp,
    Arterial,
    Collector,
    Residential,
    Service,
}

/// A stretch of road between two nodes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Segment {
    pub from: NodeId,
    pub to: NodeId,
    pub name: String,
    pub class: RoadClass,
    /// Meters per second.
    pub speed_limit: f32,
    pub oneway: bool,
    /// From `from` to `to`, trimmed where the intersections begin.
    pub centerline: Vec<DVec3>,
    pub width: f32,
    /// Lanes running `from` to `to`, nearest the centerline first.
    pub lanes_fwd: Vec<LaneId>,
    /// Lanes running `to` to `from`, nearest the centerline first.
    pub lanes_back: Vec<LaneId>,
    pub bridge: bool,
    /// The OpenStreetMap way this came from, or 0.
    pub way_id: i64,
    /// The number of the route it is part of, such as "I 280", or empty.
    pub route: String,
    /// The number of the exit it starts at, or empty.
    pub exit: String,
    /// The routes its signs lead to, such as "CA 82".
    pub toward: Vec<String>,
    /// The cities or streets its signs lead to.
    pub places: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LaneKind {
    Drive,
    Parking,
    Bike,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Lane {
    pub segment: SegId,
    /// True when the lane runs in the segment's `from` to `to` direction.
    pub forward: bool,
    /// 0 is the lane nearest the centerline.
    pub index: u8,
    pub kind: LaneKind,
    pub width: f32,
    /// The middle of the lane, in the direction of travel.
    pub path: Vec<DVec3>,
    pub length: f32,
    pub outgoing: Vec<ConnId>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Turn {
    Straight,
    Left,
    Right,
    UTurn,
}

/// A path through an intersection from the end of one lane to the start of another.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Connection {
    pub from: LaneId,
    pub to: LaneId,
    pub node: NodeId,
    pub turn: Turn,
    pub path: Vec<DVec3>,
    pub length: f32,
    /// Connections that have priority over this one when both may go.
    pub yields_to: Vec<ConnId>,
    /// The driver must come to a full stop before taking it.
    pub stop: bool,
}

/// Seconds of green, yellow and all-red for one group of connections.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Phase {
    pub green: f32,
    pub yellow: f32,
    pub all_red: f32,
    pub connections: Vec<ConnId>,
}

impl Phase {
    pub fn duration(&self) -> f32 {
        self.green + self.yellow + self.all_red
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Signal {
    pub node: NodeId,
    pub phases: Vec<Phase>,
    /// Seconds this signal runs ahead of world time.
    pub offset: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Light {
    Green,
    Yellow,
    Red,
}

impl Signal {
    pub fn cycle(&self) -> f32 {
        self.phases.iter().map(Phase::duration).sum()
    }

    /// The light a connection sees at world time `t` seconds. It depends on
    /// time alone, so traffic and drawing agree without sharing state.
    /// A connection listed in no phase always sees red, and one listed in
    /// the next phase too stays green through the change between them.
    pub fn light(&self, conn: ConnId, t: f64) -> Light {
        let cycle = f64::from(self.cycle());
        if cycle <= 0.0 {
            return Light::Red;
        }
        let mut at = (t + f64::from(self.offset)).rem_euclid(cycle) as f32;
        for (k, phase) in self.phases.iter().enumerate() {
            let next = &self.phases[(k + 1) % self.phases.len()];
            if at >= phase.duration() {
                at -= phase.duration();
            } else if !phase.connections.contains(&conn) {
                return Light::Red;
            } else if at < phase.green || next.connections.contains(&conn) {
                return Light::Green;
            } else if at < phase.green + phase.yellow {
                return Light::Yellow;
            } else {
                return Light::Red;
            }
        }
        Light::Red
    }
}

pub fn path_length(path: &[DVec3]) -> f32 {
    path.windows(2).map(|w| w[0].distance(w[1])).sum::<f64>() as f32
}
