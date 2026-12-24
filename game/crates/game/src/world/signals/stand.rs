//! Where the signals of a junction stand: for each approach a pole past its
//! line, with an arm reaching left over its lanes.

use crate::ground::SIGNAL_POLE;
use crate::world::decks::Decks;
use bevy::math::{DVec2, DVec3};
use pitstop_map::graph::{LaneId, NodeId, RoadGraph, SegId};
use pitstop_map::street;

/// A pole stands this far behind the curb, at least this far from the
/// middle of a turning car's path.
const BEHIND_CURB: f64 = 0.6;
const TURNING: f64 = 2.5;
/// The farthest a pole stands past the edge of its road, to keep out of the
/// lanes of another, m.
const FARTHER: u32 = 12;

/// Where a signalized approach's mast arm stands: its pole past the
/// intersection on the arriving drivers' right, its arm reaching left over
/// their lanes.
pub struct Mast {
    /// The foot of the pole.
    pub pole: DVec3,
    /// The way arriving drivers face, level, and their right.
    pub ahead: DVec3,
    pub right: DVec3,
    /// From the pole to over the lane nearest the centerline, m.
    pub reach: f64,
    /// That lane.
    pub lane: LaneId,
}

impl Mast {
    /// Whether it would stand up through one of `decks`.
    pub fn pierces(&self, decks: &Decks) -> bool {
        decks.pierced(self.pole, SIGNAL_POLE.1)
    }
}

/// The mast arm for traffic arriving at `node` on `segment`, if it has a
/// lane that goes on. It keeps out of the lanes `decks` knows.
pub fn mast(graph: &RoadGraph, node: NodeId, segment: SegId, decks: &Decks) -> Option<Mast> {
    let id = node;
    let node = &graph.nodes[id as usize];
    let segment = &graph.segments[segment as usize];
    let (arriving, end) = if segment.to == id {
        (
            &segment.lanes_fwd,
            segment.centerline[segment.centerline.len() - 1],
        )
    } else {
        (&segment.lanes_back, segment.centerline[0])
    };
    let lane = *arriving.first()?;
    let path = &graph.lanes[lane as usize].path;
    if graph.lanes[lane as usize].outgoing.is_empty() {
        return None;
    }
    let (last, before) = (path[path.len() - 1], path[path.len() - 2]);
    let ahead = (last - before).with_y(0.0).normalize();
    let right = DVec3::new(-ahead.z, 0.0, ahead.x);
    // On the walk round the corner past the intersection on the drivers'
    // right, as the street rule lays the curbs, a little behind the curb and
    // clear of the roads there and of cars turning.
    let flat = |p: DVec3| DVec2::new(p.x, p.z);
    let near = |p: DVec2, line: &[DVec3]| {
        line.windows(2)
            .map(|w| {
                let (a, b) = (flat(w[0]), flat(w[1]));
                let t = ((p - a).dot(b - a) / (b - a).length_squared().max(1e-9)).clamp(0.0, 1.0);
                p.distance(a + (b - a) * t)
            })
            .fold(f64::INFINITY, f64::min)
    };
    let turns: Vec<&[DVec3]> = node
        .segments
        .iter()
        .map(|&s| &graph.segments[s as usize])
        .flat_map(|s| s.lanes_fwd.iter().chain(&s.lanes_back))
        .flat_map(|&l| &graph.lanes[l as usize].outgoing)
        .map(|&c| &graph.connections[c as usize])
        .filter(|c| c.node == id)
        .map(|c| c.path.as_slice())
        .collect();
    let clear = |p: DVec2| {
        node.segments.iter().all(|&s| {
            let s = &graph.segments[s as usize];
            near(p, &s.centerline) > f64::from(s.width) / 2.0 + BEHIND_CURB / 2.0
        }) && turns.iter().all(|path| near(p, path) > TURNING)
    };
    let corner = ahead + right;
    let mut best: Option<(f64, DVec3)> = None;
    for (curb, width) in street::corners(graph, id, &graph.walks()) {
        let Some(stations) = street::stations(&curb) else {
            continue;
        };
        for (p, out) in stations {
            let foot = p + out * BEHIND_CURB.min(width / 2.0);
            let past = foot - end;
            let score = (foot - node.pos).with_y(0.0).dot(corner);
            let ahead_right = past.dot(ahead) > 0.0 && past.dot(right) > 0.0;
            let open = || clear(flat(foot)) && !decks.in_lane(foot, SIGNAL_POLE.0, SIGNAL_POLE.1);
            if ahead_right && best.is_none_or(|b| score > b.0) && open() {
                best = Some((score, foot));
            }
        }
    }
    // Where no walk turns that corner, just past the road's edge, or the least
    // way off to the right, ahead or back where another road runs there.
    let across = 2.0 * (node.pos - end).dot(ahead);
    let edge = end + ahead * across + right * (f64::from(segment.width) / 2.0 + 1.0);
    let ways = [right, right + ahead, right - ahead, ahead];
    let out = (0..=FARTHER).flat_map(|m| ways.map(|way| edge + way * f64::from(m)));
    let mut out = out.filter(|&p| !decks.in_lane(p, SIGNAL_POLE.0, SIGNAL_POLE.1));
    let pole = best.map(|b| b.1).or_else(|| out.next()).unwrap_or(edge);
    Some(Mast {
        pole,
        ahead,
        right,
        reach: (pole - last).dot(right),
        lane,
    })
}
