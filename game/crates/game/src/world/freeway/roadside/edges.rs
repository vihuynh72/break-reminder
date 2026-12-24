//! The edges of the pavement of freeways and ramps, each on from road to
//! road, and from where along them drivers look at the signs.

use super::super::signs::Sign;
use super::flat;
use crate::world::shape::{length, right_of, station};
use crate::world::{roads, TileId};
use bevy::math::{DVec2, DVec3};
use pitstop_map::{
    graph::{NodeId, RoadClass, RoadGraph, SegId},
    street::LIFT,
    tile::tile_of,
};
use std::collections::{BTreeMap, HashMap, HashSet};

/// Meters from one place on an edge to the next.
pub const STEP: f64 = 5.0;
/// Before a street an edge has nothing on it this far, m: who comes off a
/// ramp there looks along the street.
const OPEN: f64 = 25.0;
/// Nothing hides a sign from this far before it, looked at every so often,
/// m, from this high, and from this far off the edges of the pavement.
const SEEN: f64 = 400.0;
const LOOK: f64 = 40.0;
const EYE: f64 = 1.15;
const LANE: f64 = 5.0;
/// How far before a ramp joins a freeway its driver's eyes are, and a car on
/// the freeway they must see, m.
const MERGE: [(f64, f64); 3] = [(40.0, 40.0), (40.0, 80.0), (20.0, 60.0)];
/// The nearest road to a sign's post is within this, m.
const NEAR: f64 = 16.0;

/// A place on the edge of a freeway's or a ramp's pavement.
#[derive(Clone, Copy, Debug)]
pub struct Place {
    /// At the height of the pavement.
    pub at: DVec3,
    /// Off the pavement, and the way of the traffic.
    pub out: DVec2,
    pub way: DVec2,
    /// Whether the edge is the left one of a freeway.
    pub inner: bool,
    /// Whether the land is there for something to stand on: it is not on a
    /// bridge, nor just before a street.
    pub open: bool,
}

/// What a driver must see along: from the eyes to a corner of a sign, or to
/// a car on the freeway they merge into.
pub struct View {
    pub eye: DVec3,
    pub to: DVec3,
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
    views: HashMap<TileId, Vec<View>>,
}

fn fast(graph: &RoadGraph, id: SegId) -> bool {
    roads::freeway(graph.segments[id as usize].class)
}

/// Whether only freeways and ramps meet at a node.
pub fn joint(graph: &RoadGraph, id: NodeId) -> bool {
    let mut arms = graph.nodes[id as usize].segments.iter();
    arms.all(|&s| fast(graph, s))
}

/// The roads of a class that come to `node`.
fn into(graph: &RoadGraph, node: NodeId, class: RoadClass) -> impl Iterator<Item = SegId> + '_ {
    let arms = graph.nodes[node as usize].segments.iter().copied();
    arms.filter(move |&s| {
        let segment = &graph.segments[s as usize];
        segment.to == node && segment.class == class
    })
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
    /// `signs`: those along the freeways, which must be seen.
    pub fn new<'a>(graph: &RoadGraph, signs: impl Iterator<Item = &'a Sign>) -> Self {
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
        for sign in signs {
            edges.look(graph, sign);
        }
        edges.merges(graph);
        edges
    }

    /// Files the views of `sign` by the tiles they pass over.
    fn look(&mut self, graph: &RoadGraph, sign: &Sign) {
        let foot = flat(sign.foot);
        let [right, left] = sign.corners();
        let right = (right - left).normalize();
        // The freeway it stands to the right of.
        let near = graph.segments_near(foot - NEAR, foot + NEAR).into_iter();
        let to = near.filter_map(|id| {
            let segment = &graph.segments[id as usize];
            let edge: Vec<DVec3> = corners(graph, id, 1.0).collect();
            let along = edge.windows(2).map(|w| {
                let (far, t) = super::off(flat(w[0]), flat(w[1]), foot);
                let same = right_of(w[0], w[1]).dot(right) > 0.9;
                (if same { far } else { f64::INFINITY }, w[0].lerp(w[1], t))
            });
            let (far, p) = along.min_by(|a, b| a.0.total_cmp(&b.0))?;
            (segment.class == RoadClass::Motorway && far < NEAR).then_some((far, id, p))
        });
        let Some((_, id, p)) = to.min_by(|a, b| a.0.total_cmp(&b.0)) else {
            return;
        };
        // Back along the freeway from the sign.
        let (mut last, mut gone, mut next) = (p, 0.0, LOOK);
        let (mut road, mut eyes) = (Some(id), Vec::new());
        while let Some(id) = road.filter(|_| gone < SEEN) {
            let segment = &graph.segments[id as usize];
            let wide = f64::from(segment.width);
            road = into(graph, segment.from, RoadClass::Motorway).next();
            let mut back: Vec<DVec3> = corners(graph, id, 1.0).collect();
            back.reverse();
            for q in back {
                let step = q - last;
                // On from the sign, on its own road.
                if gone == 0.0 && step.dot(DVec3::Y.cross(right)) > 0.0 {
                    continue;
                }
                let long = flat(step).length();
                while next <= (gone + long).min(SEEN) {
                    let at = last + step * ((next - gone) / long) + DVec3::Y * EYE;
                    let left = -right_of(q, last);
                    eyes.extend([LANE, wide - LANE].map(|off| at + left * off));
                    next += LOOK;
                }
                (last, gone) = (q, gone + long);
            }
        }
        for (eye, to) in eyes.iter().flat_map(|&e| sign.corners().map(|c| (e, c))) {
            self.show(eye, to);
        }
    }

    /// Files what a driver on each ramp sees of the freeway behind them
    /// before they merge.
    fn merges(&mut self, graph: &RoadGraph) {
        let back = |id: SegId, far: f64| {
            let line = &graph.segments[id as usize].centerline;
            let along = length(line) - far;
            (along > 0.0).then(|| station(line, along).0 + DVec3::Y * EYE)
        };
        for node in 0..graph.nodes.len() as NodeId {
            for ramp in into(graph, node, RoadClass::Ramp) {
                for road in into(graph, node, RoadClass::Motorway) {
                    for (eye, car) in MERGE {
                        if let Some((eye, car)) = back(ramp, eye).zip(back(road, car)) {
                            self.show(eye, car);
                        }
                    }
                }
            }
        }
    }

    /// Keeps the view from `eye` to `to` free, in every tile it passes over.
    pub fn show(&mut self, eye: DVec3, to: DVec3) {
        let steps = (eye.distance(to) / 50.0).ceil();
        let mut tiles: Vec<TileId> = (0..=steps as u32)
            .map(|k| eye.lerp(to, f64::from(k) / steps))
            .map(|p| tile_of(p.x, p.z))
            .collect();
        tiles.dedup();
        for tile in tiles {
            self.views.entry(tile).or_default().push(View { eye, to });
        }
    }

    pub fn views(&self, tile: TileId) -> &[View] {
        self.views.get(&tile).map_or(&[], Vec::as_slice)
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
                                way,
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
