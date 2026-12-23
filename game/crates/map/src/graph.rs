//! The lane-level road graph. Every id is an index into the matching list.

use crate::index::{flat, Grid};
use crate::street::Walks;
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
    #[serde(skip)]
    pub filed: Filed,
}

/// Where the segments, nodes, connections and lanes lie, and which streets
/// have walks, once `file` has noted it. A copy has none, as it may be changed.
#[derive(Default)]
pub struct Filed(Option<([Grid; 4], Walks)>);

impl Clone for Filed {
    fn clone(&self) -> Self {
        Self::default()
    }
}

impl PartialEq for Filed {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl std::fmt::Debug for Filed {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str("Filed")
    }
}

impl RoadGraph {
    /// What is wrong with it, if anything: an id of something it does not have, or a line of
    /// fewer than two points.
    pub fn check(&self) -> Result<(), String> {
        let within = |id: u32, all: usize| (id as usize) < all;
        let (nodes, segments) = (self.nodes.len(), self.segments.len());
        let (lanes, conns) = (self.lanes.len(), self.connections.len());
        let wrong = |what: &str, k: usize| Err(format!("{what} {k} is damaged"));
        for (k, n) in self.nodes.iter().enumerate() {
            let lit = match n.control {
                Control::Signal(id) => within(id, self.signals.len()),
                _ => true,
            };
            if !lit || !n.segments.iter().all(|&s| within(s, segments)) {
                return wrong("node", k);
            }
        }
        for (k, s) in self.segments.iter().enumerate() {
            let mut on = s.lanes_fwd.iter().chain(&s.lanes_back);
            let ends = within(s.from, nodes) && within(s.to, nodes);
            if !ends || s.centerline.len() < 2 || !on.all(|&l| within(l, lanes)) {
                return wrong("segment", k);
            }
        }
        for (k, l) in self.lanes.iter().enumerate() {
            let on = l.outgoing.iter().all(|&c| within(c, conns));
            if !on || !within(l.segment, segments) || l.path.len() < 2 {
                return wrong("lane", k);
            }
        }
        for (k, c) in self.connections.iter().enumerate() {
            let ends = within(c.from, lanes) && within(c.to, lanes) && within(c.node, nodes);
            if !ends || c.path.len() < 2 || !c.yields_to.iter().all(|&o| within(o, conns)) {
                return wrong("connection", k);
            }
        }
        for (k, s) in self.signals.iter().enumerate() {
            let mut on = s.phases.iter().flat_map(|p| &p.connections);
            if !within(s.node, nodes) || !on.all(|&c| within(c, conns)) {
                return wrong("signal", k);
            }
        }
        Ok(())
    }

    /// Files what is where, for what looks near a place to look only there. The graph must not
    /// be changed after.
    pub fn file(mut self) -> Self {
        fn grid(boxes: impl Iterator<Item = (DVec2, DVec2)>) -> Grid {
            let boxes = boxes.enumerate();
            Grid::new(
                64.0,
                &boxes
                    .map(|(id, (lo, hi))| (id as u32, lo, hi))
                    .collect::<Vec<_>>(),
            )
        }
        let line = |path: &[DVec3], by: f64| {
            let empty = (DVec2::INFINITY, DVec2::NEG_INFINITY);
            let points = path.iter().map(|&p| flat(p));
            let (lo, hi) = points.fold(empty, |(lo, hi), p| (lo.min(p), hi.max(p)));
            (lo - by, hi + by)
        };
        let half = |s: &Segment| f64::from(s.width) / 2.0;
        let joint = |n: &Node| {
            let (at, points) = (flat(n.pos), n.outline.iter());
            points.fold((at, at), |(lo, hi), &p| (lo.min(p), hi.max(p)))
        };
        let grids = [
            grid(self.segments.iter().map(|s| line(&s.centerline, half(s)))),
            grid(self.nodes.iter().map(joint)),
            grid(self.connections.iter().map(|c| line(&c.path, 0.0))),
            grid(self.lanes.iter().map(|l| line(&l.path, 0.0))),
        ];
        self.filed = Filed(Some((grids, Walks::new(&self))));
        self
    }

    /// The roads that may reach into the box from `lo` to `hi`, in order: all
    /// there are unless they are filed.
    pub fn segments_near(&self, lo: DVec2, hi: DVec2) -> Vec<SegId> {
        self.within(0, self.segments.len(), lo, hi)
    }

    /// The same for the joints with their outlines.
    pub fn nodes_near(&self, lo: DVec2, hi: DVec2) -> Vec<NodeId> {
        self.within(1, self.nodes.len(), lo, hi)
    }

    /// The same for the middles of the ways through the joints.
    pub fn connections_near(&self, lo: DVec2, hi: DVec2) -> Vec<ConnId> {
        self.within(2, self.connections.len(), lo, hi)
    }

    /// The same for the middles of the lanes.
    pub fn lanes_near(&self, lo: DVec2, hi: DVec2) -> Vec<LaneId> {
        self.within(3, self.lanes.len(), lo, hi)
    }

    fn within(&self, kind: usize, all: usize, lo: DVec2, hi: DVec2) -> Vec<u32> {
        match &self.filed.0 {
            Some((grids, _)) => grids[kind].within(lo, hi),
            None => (0..all as u32).collect(),
        }
    }

    /// Which streets have walks.
    pub fn walks(&self) -> Walks {
        let filed = self.filed.0.as_ref();
        filed.map_or_else(|| Walks::new(self), |(_, walks)| walks.clone())
    }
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
    #[serde(with = "crate::short::point")]
    pub pos: DVec3,
    pub control: Control,
    /// The intersection area on the ground plane, as `(x, z)` points.
    #[serde(with = "crate::short::line")]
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
    #[serde(with = "crate::short::line")]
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
    #[serde(with = "crate::short::line")]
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
    #[serde(with = "crate::short::line")]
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

#[cfg(test)]
mod tests {
    use crate::fixtures::shaped_city;
    use crate::index::flat;
    use glam::{DVec2, DVec3};

    #[test]
    fn a_filed_graph_finds_near_a_place_all_that_is_there() {
        let plain = shaped_city(6);
        let filed = plain.clone().file();
        // What has a corner in the box must be found, whatever else is.
        let mut left_out = false;
        for k in 0..40 {
            let lo = DVec2::new(
                f64::from(k * 37 % 800) - 400.0,
                f64::from(k * 91 % 800) - 400.0,
            );
            let hi = lo + f64::from(k % 5) * 60.0;
            let inside = |p: DVec2| p.cmpge(lo).all() && p.cmple(hi).all();
            let on = |path: &[DVec3]| path.iter().any(|&p| inside(flat(p)));
            let there: [Vec<bool>; 4] = [
                plain.segments.iter().map(|s| on(&s.centerline)).collect(),
                (plain.nodes.iter())
                    .map(|n| inside(flat(n.pos)) || n.outline.iter().any(|&p| inside(p)))
                    .collect(),
                plain.connections.iter().map(|c| on(&c.path)).collect(),
                plain.lanes.iter().map(|l| on(&l.path)).collect(),
            ];
            let found = [
                filed.segments_near(lo, hi),
                filed.nodes_near(lo, hi),
                filed.connections_near(lo, hi),
                filed.lanes_near(lo, hi),
            ];
            for (there, found) in there.iter().zip(&found) {
                assert!(found.windows(2).all(|w| w[0] < w[1]));
                let mut must = (0..).zip(there).filter(|(_, &on)| on);
                assert!(must.all(|(id, _)| found.contains(&id)));
                left_out |= found.len() < there.len();
            }
        }
        assert!(left_out);
        // One that may have been changed looks through everything again.
        let far = DVec2::splat(1e6);
        let copy = filed.clone();
        assert_eq!(copy.lanes_near(far, far).len(), copy.lanes.len());
    }
}
