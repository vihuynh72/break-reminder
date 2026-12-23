//! Where cars drive, which no trunk may stand in: a last look at every tree of
//! a pack, whatever put it there.

use std::collections::HashMap;

use glam::{DVec2, DVec3};
use pitstop_map::graph::{LaneKind, RoadGraph};

use super::site::{flat, Filed};

/// Half the room a car and a trunk need through a turn, m.
const TURN: f64 = 1.2;
/// A bridge this much higher than a tree's foot goes over it, m.
const LEVEL: f64 = 3.0;

/// The middles of the lanes and of the ways through the junctions, each with
/// half its width.
pub struct Ways(Filed<(DVec3, DVec3, f64)>);

impl Ways {
    pub fn new(graph: &RoadGraph) -> Ways {
        let mut ways = Filed(HashMap::new());
        let lanes = graph.lanes.iter().filter(|l| l.kind == LaneKind::Drive);
        let lanes = lanes.map(|l| (&l.path, f64::from(l.width) / 2.0));
        let turns = graph.connections.iter().map(|c| (&c.path, TURN));
        for (path, half) in lanes.chain(turns) {
            for w in path.windows(2) {
                ways.add(&[flat(w[0]), flat(w[1])], half, (w[0], w[1], half));
            }
        }
        Ways(ways)
    }

    /// Whether a tree with its foot at `p` stands where cars drive.
    pub fn blocked(&self, p: DVec3) -> bool {
        self.across(flat(p)).any(|y| (y - p.y).abs() < LEVEL)
    }

    /// How high each way over `p` lies.
    pub(super) fn across(&self, p: DVec2) -> impl Iterator<Item = f64> + '_ {
        self.0.near(p).filter_map(move |(a, b, half)| {
            let (from, to) = (flat(a), flat(b));
            let t = (p - from).dot(to - from) / (to - from).length_squared().max(1e-9);
            let on = a.lerp(b, t.clamp(0.0, 1.0));
            (flat(on).distance(p) < half).then_some(on.y)
        })
    }
}
