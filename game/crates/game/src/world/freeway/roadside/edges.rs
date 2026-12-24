//! The edges of the pavement of freeways and ramps, each on from road to
//! road.

use super::flat;
use crate::world::roads;
use crate::world::shape::{length, right_of, station};
use bevy::math::{DVec2, DVec3};
use pitstop_map::{
    graph::{NodeId, RoadClass, RoadGraph, SegId},
    street::LIFT,
};
use std::collections::{BTreeMap, HashMap, HashSet};

/// Meters from one place on an edge to the next.
pub const STEP: f64 = 5.0;
/// Before a street an edge has nothing on it this far, m: who comes off a
/// ramp there looks along the street.
const OPEN: f64 = 25.0;
/// A place on the edge of a freeway's or a ramp's pavement.
#[derive(Clone, Copy, Debug)]
pub struct Place {
    /// At the height of the pavement.
    pub at: DVec3,
    /// Off the pavement.
    pub out: DVec2,
    /// Whether the edge is the left one of a freeway.
    pub inner: bool,
    /// Whether the land is there for something to stand on: it is not on a
    /// bridge, nor just before a street.
    pub open: bool,
}

/// One edge, to the right of the traffic for a side of 1 and to the left for
/// -1: its roads, each with how far along it that begins, and how long it is.
struct Edge {
    side: f64,
    roads: Vec<(SegId, f64)>,
    long: f64,
    /// Whether it starts and ends at a street.
    street: [bool; 2],
}

/// The edges of all freeways and ramps.
#[derive(Default)]
pub struct Edges {
    edges: Vec<Edge>,
    /// The two edges of each road, and which of an edge's roads it is.
    of: HashMap<SegId, [(u32, u32); 2]>,
}

fn fast(graph: &RoadGraph, id: SegId) -> bool {
    roads::freeway(graph.segments[id as usize].class)
}

/// Whether only freeways and ramps meet at a node.
pub fn joint(graph: &RoadGraph, id: NodeId) -> bool {
    let mut arms = graph.nodes[id as usize].segments.iter();
    arms.all(|&s| fast(graph, s))
}

/// The freeway or ramp that goes on from `node`, or comes to it, on the
/// `side` of any other.
fn arm(graph: &RoadGraph, node: NodeId, on: bool, side: f64) -> Option<SegId> {
    let of_it = &graph.nodes[node as usize];
    let arms = of_it.segments.iter().copied().filter(|&s| {
        let segment = &graph.segments[s as usize];
        fast(graph, s) && node == if on { segment.from } else { segment.to }
    });
    // How far to that side its edge is.
    let far = |s: SegId| {
        let segment = &graph.segments[s as usize];
        let line = &segment.centerline;
        let (p, right) = station(line, if on { 0.0 } else { length(line) });
        (p - of_it.pos).dot(right) * side + f64::from(segment.width) / 2.0
    };
    arms.max_by(|&a, &b| far(a).total_cmp(&far(b)))
}

/// The road whose edge carries on that of `id` over the joint at its end.
fn next(graph: &RoadGraph, id: SegId, side: f64) -> Option<SegId> {
    let node = graph.segments[id as usize].to;
    let next = arm(graph, node, true, side).filter(|_| joint(graph, node))?;
    (arm(graph, node, false, side) == Some(id) && next != id).then_some(next)
}

/// The corners of the edge of a road on that side of it.
fn corners(graph: &RoadGraph, id: SegId, side: f64) -> impl Iterator<Item = DVec3> + '_ {
    let segment = &graph.segments[id as usize];
    let (line, half) = (&segment.centerline, f64::from(segment.width) / 2.0 * side);
    let right = move |k: usize| right_of(line[k], line[k + 1]);
    (0..line.len()).map(move |k| {
        let ways = right(k.saturating_sub(1)) + right(k.min(line.len() - 2));
        line[k] + ways.normalize_or_zero() * half + DVec3::Y * LIFT
    })
}

impl Edges {
    pub fn new(graph: &RoadGraph) -> Self {
        let mut edges = Self::default();
        let fast = || (0..graph.segments.len() as SegId).filter(|&s| fast(graph, s));
        for (of, side) in [1.0, -1.0].into_iter().enumerate() {
            let nexts: HashMap<SegId, SegId> = fast()
                .filter_map(|s| Some((s, next(graph, s, side)?)))
                .collect();
            let later: HashSet<SegId> = nexts.values().copied().collect();
            // One that closes on itself starts at any of its roads.
            let starts = fast().filter(|s| !later.contains(s)).chain(fast());
            for first in starts.collect::<Vec<_>>() {
                let n = edges.edges.len() as u32;
                let (mut roads, mut long) = (Vec::new(), 0.0);
                let (mut at, mut last) = (Some(first), None);
                while let Some(id) = at {
                    let place = edges.of.entry(id).or_insert([(u32::MAX, 0); 2]);
                    if place[of].0 != u32::MAX {
                        break;
                    }
                    place[of] = (n, roads.len() as u32);
                    let line: Vec<DVec3> = corners(graph, id, side).collect();
                    long += last.map_or(0.0, |last| flat(line[0]).distance(last));
                    roads.push((id, long));
                    long += length(&line);
                    last = Some(flat(line[line.len() - 1]));
                    at = nexts.get(&id).copied();
                }
                if let (Some(a), Some(b)) = (roads.first(), roads.last()) {
                    let [a, b] = [a, b].map(|r| &graph.segments[r.0 as usize]);
                    let street = [!joint(graph, a.from), !joint(graph, b.to)];
                    edges.edges.push(Edge {
                        side,
                        roads,
                        long,
                        street,
                    });
                }
            }
        }
        edges
    }

    /// The places every `STEP` meters along the edges in the box from `lo` to
    /// `hi`, counted from where each edge starts: a run for each stretch.
    pub fn runs(&self, graph: &RoadGraph, lo: DVec2, hi: DVec2) -> Vec<Vec<Place>> {
        // The first and last road of each edge that may be there.
        let mut spans: BTreeMap<u32, (u32, u32)> = BTreeMap::new();
        for id in graph.segments_near(lo, hi) {
            for &(edge, k) in self.of.get(&id).into_iter().flatten() {
                let span = spans.entry(edge).or_insert((k, k));
                *span = (span.0.min(k), span.1.max(k));
            }
        }
        let mut runs = Vec::new();
        for (edge, (first, last)) in spans {
            let edge = &self.edges[edge as usize];
            let mut run: Vec<Place> = Vec::new();
            let mut from: Option<(DVec3, bool)> = None;
            let mut past = edge.roads[first as usize].1;
            let mut k = (past / STEP).ceil();
            for &(id, _) in &edge.roads[first as usize..=last as usize] {
                let segment = &graph.segments[id as usize];
                let inner = edge.side < 0.0 && segment.class == RoadClass::Motorway;
                for b in corners(graph, id, edge.side) {
                    let Some((a, bridge)) = from.replace((b, segment.bridge)) else {
                        continue;
                    };
                    let long = flat(a).distance(flat(b));
                    let way = flat(b - a).normalize_or_zero();
                    while k * STEP < past + long {
                        let along = k * STEP;
                        let at = a.lerp(b, (along - past) / long);
                        let ends = [along, edge.long - along];
                        let mut ends = ends.iter().zip(edge.street);
                        let p = flat(at);
                        if p.cmpgt(lo).all() && p.cmplt(hi).all() {
                            run.push(Place {
                                at,
                                out: way.perp() * edge.side,
                                inner,
                                open: !bridge
                                    && !segment.bridge
                                    && ends.all(|(&far, street)| !street || far > OPEN),
                            });
                        } else if !run.is_empty() {
                            runs.push(std::mem::take(&mut run));
                        }
                        k += 1.0;
                    }
                    past += long;
                }
            }
            runs.extend((!run.is_empty()).then_some(run));
        }
        runs
    }
}
