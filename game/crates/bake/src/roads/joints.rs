//! Where freeways and ramps join, part and gain or lose lanes.
//!
//! The road past a merge or before an exit is as wide as all the lanes that
//! meet there, and lanes open and close away from it.

use std::collections::BTreeMap;

use glam::DVec2;
use pitstop_map::graph::{LaneKind, RoadClass};

use super::geom::{self, right};
use super::lanes::{Layout, Slot};
use super::shoulders::freeway;
use super::topology::{is_clip, Edge};
use super::ways::Way;

/// Meters between the points of a freeway's line.
const STEP: f64 = 10.0;
/// How long the lanes a ramp adds run beside a freeway, and beside a ramp.
const BESIDE: [f64; 2] = [150.0, 80.0];
/// What splitting off such a stretch leaves of a road at least, and the
/// shortest road that is split at its middle instead.
const REST: f64 = 60.0;
/// Ramps shorter than this between splits lie inside a junction.
const INSIDE: f64 = 20.0;

/// The edges into and out of a joint, each side from left to right, and
/// which of each runs straight through.
#[derive(Clone, Default)]
struct Arms {
    ins: Vec<usize>,
    outs: Vec<usize>,
    main: [usize; 2],
}

impl Arms {
    fn sides(&self) -> [&Vec<usize>; 2] {
        [&self.ins, &self.outs]
    }

    /// Whether the roads beside the main one lie on its left.
    fn on_left(&self) -> bool {
        let main_last = |k: usize| {
            let side = self.sides()[k];
            side.len() > 1 && side.last() == Some(&self.main[k])
        };
        main_last(0) || main_last(1)
    }
}

/// One freeway edge's lanes against its line on the map.
struct Road<'a> {
    edges: &'a mut Vec<Edge>,
    layouts: &'a mut Vec<Layout>,
    /// Meters from the line to the left edge of the drive lanes, right positive.
    left: Vec<f64>,
}

impl Road<'_> {
    fn lanes(&self, e: usize) -> usize {
        let drive = |s: &&Slot| s.kind == Some(LaneKind::Drive);
        self.layouts[e].0.iter().filter(drive).count()
    }

    /// The width of the drive lanes, and of the shoulder left of them.
    fn width(&self, e: usize) -> (f64, f64) {
        let slots = &self.layouts[e].0;
        let drive = |s: &Slot| s.kind == Some(LaneKind::Drive);
        let first = slots.iter().position(drive).unwrap_or(0);
        let last = slots.iter().rposition(drive).unwrap_or(0);
        let sum = |s: &[Slot]| s.iter().map(|s| f64::from(s.width)).sum();
        (sum(&slots[first..=last]), sum(&slots[..first]))
    }

    fn widen(&mut self, e: usize, by: usize, on_left: bool) {
        let slots = &mut self.layouts[e].0;
        let drive = |s: &Slot| s.kind == Some(LaneKind::Drive);
        let Some(i) = (if on_left {
            slots.iter().position(drive)
        } else {
            slots.iter().rposition(drive)
        }) else {
            return;
        };
        let lane = slots[i];
        for _ in 0..by {
            slots.insert(i, lane);
        }
        if on_left {
            self.left[e] -= by as f64 * f64::from(lane.width);
        }
    }

    /// Cuts edge `e` in two at `s` meters along it, at a new node `key`; the
    /// second piece becomes a new edge, whose number this returns.
    fn split(&mut self, e: usize, s: f64, key: i64) -> usize {
        let edge = &mut self.edges[e];
        let p = geom::at(&edge.points, s).0;
        let (mut k, mut along) = (1, 0.0);
        while k < edge.points.len() - 1 {
            along += edge.points[k - 1].distance(edge.points[k]);
            if along >= s {
                break;
            }
            k += 1;
        }
        let (mut points, mut osm) = (edge.points.split_off(k), edge.osm.split_off(k));
        edge.points.push(p);
        edge.osm.push(key);
        points.insert(0, p);
        osm.insert(0, key);
        let rest = Edge {
            way: edge.way,
            points,
            osm,
            end_ways: [edge.end_ways[1]; 2],
        };
        self.edges.push(rest);
        self.layouts.push(self.layouts[e].clone());
        self.left.push(self.left[e]);
        self.edges.len() - 1
    }
}

/// Where the end of `edge` at a joint comes from or goes to, `reach` meters
/// out from it.
fn out(edge: &Edge, at_to: bool, reach: f64) -> DVec2 {
    let len = geom::length(&edge.points);
    let s = reach.min(len);
    geom::at(&edge.points, if at_to { len - s } else { s }).0
}

/// The joints among `edges`: nodes where only one-way freeways and ramps
/// meet, all running about the same way. Ramps that split and cross within a
/// few meters are the inside of a junction on a street, not joints.
fn find(edges: &[Edge], ways: &[Way], road: &Road) -> BTreeMap<i64, Arms> {
    let mut at: BTreeMap<i64, Arms> = BTreeMap::new();
    let mut other = std::collections::HashSet::new();
    for (e, edge) in edges.iter().enumerate() {
        let way = &ways[edge.way];
        if !freeway(way.class) || !way.oneway || edge.from() == edge.to() {
            other.extend([edge.from(), edge.to()]);
            continue;
        }
        at.entry(edge.to()).or_default().ins.push(e);
        at.entry(edge.from()).or_default().outs.push(e);
    }
    at.retain(|n, arms| {
        if is_clip(*n) || other.contains(n) || arms.ins.is_empty() || arms.outs.is_empty() {
            return false;
        }
        let node = edges[arms.outs[0]].points[0];
        let heading = |e: usize, at_to: bool| {
            let d = (out(&edges[e], at_to, 2.0 * STEP) - node).normalize_or_zero();
            if at_to {
                -d
            } else {
                d
            }
        };
        let dirs: Vec<DVec2> = (arms.ins.iter().map(|&e| heading(e, true)))
            .chain(arms.outs.iter().map(|&e| heading(e, false)))
            .collect();
        let ahead = dirs.iter().sum::<DVec2>().normalize_or_zero();
        if dirs.iter().any(|d| d.dot(ahead) < 0.75) {
            return false;
        }
        let mut all = arms.ins.iter().chain(&arms.outs);
        if dirs.len() > 2
            && all
                .clone()
                .all(|&e| ways[edges[e].way].class == RoadClass::Ramp)
            && all.any(|&e| geom::length(&edges[e].points) < INSIDE)
        {
            return false;
        }
        // Straight through runs the freeway, then the most lanes, then the
        // straightest way.
        let mut best = (f64::MIN, [0, 0]);
        for &i in &arms.ins {
            for &o in &arms.outs {
                let both = [i, o]
                    .iter()
                    .all(|&e| ways[edges[e].way].class == RoadClass::Motorway);
                let score = 10.0 * f64::from(both)
                    + road.lanes(i).min(road.lanes(o)) as f64
                    + 4.0 * heading(i, true).dot(heading(o, false));
                if score > best.0 {
                    best = (score, [i, o]);
                }
            }
        }
        arms.main = best.1;
        for (side, at_to) in [(&mut arms.ins, true), (&mut arms.outs, false)] {
            let reach = side
                .iter()
                .map(|&e| geom::length(&edges[e].points))
                .fold(60.0, f64::min);
            let across = |e: usize| (out(&edges[e], at_to, reach) - node).dot(right(ahead));
            side.sort_by(|&a, &b| across(a).total_cmp(&across(b)));
        }
        true
    });
    at
}

/// Gives the freeways and ramps among `edges` the lanes they need at their
/// joints, splitting some where lanes a ramp adds begin or end. `placed`
/// grows with `edges`.
pub fn lay(
    edges: &mut Vec<Edge>,
    layouts: &mut Vec<Layout>,
    placed: &mut Vec<Option<f64>>,
    ways: &[Way],
) {
    let mut road = Road {
        edges,
        layouts,
        left: Vec::new(),
    };
    // OpenStreetMap draws a road down the middle of its lanes.
    road.left = (0..road.layouts.len())
        .map(|e| -road.width(e).0 / 2.0)
        .collect();
    let mut at = find(road.edges, ways, &road);
    even_out(&mut road, &mut at, &mut BTreeMap::new(), ways);
    placed.resize(road.edges.len(), None);
}

/// Gives the narrower side of every joint of three roads or more the lanes
/// it lacks, on a stretch of its own where the road is long enough. A road
/// that gets them whole may leave its next joint uneven, so it goes round
/// until none is.
fn even_out(
    road: &mut Road,
    at: &mut BTreeMap<i64, Arms>,
    added: &mut BTreeMap<i64, bool>,
    ways: &[Way],
) {
    let nodes: Vec<i64> = at.keys().copied().collect();
    let mut key = i64::MAX;
    for _ in 0..20 {
        let mut even = true;
        for n in &nodes {
            let arms = at[n].clone();
            if arms.ins.len() + arms.outs.len() < 3 {
                continue;
            }
            let count = |side: &[usize]| side.iter().map(|&e| road.lanes(e)).sum::<usize>();
            let (ins, outs) = (count(&arms.ins), count(&arms.outs));
            if ins == outs {
                continue;
            }
            even = false;
            let into = ins < outs;
            let (e, by) = (arms.main[usize::from(!into)], ins.abs_diff(outs));
            let len = geom::length(&road.edges[e].points);
            let ramp = ways[road.edges[e].way].class == RoadClass::Ramp;
            let mut beside = BESIDE[usize::from(ramp)];
            if len < beside + REST {
                beside = len / 2.0;
            }
            let on_left = arms.on_left();
            if beside < REST {
                road.widen(e, by, on_left);
                continue;
            }
            let rest = road.split(e, if into { len - beside } else { beside }, key);
            // The second piece takes over the first's far end.
            if let Some(far) = at.get_mut(&road.edges[rest].to()) {
                for i in far.ins.iter_mut().chain([&mut far.main[0]]) {
                    if *i == e {
                        *i = rest;
                    }
                }
            }
            at.insert(
                key,
                Arms {
                    ins: vec![e],
                    outs: vec![rest],
                    main: [e, rest],
                },
            );
            added.insert(key, on_left);
            key -= 1;
            road.widen(if into { rest } else { e }, by, on_left);
        }
        if even {
            break;
        }
    }
}
