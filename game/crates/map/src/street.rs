//! The street's cross-section, one rule for drawing a street and for
//! driving on it. The pavement stands `LIFT` above the road's base, which
//! the terrain meets. A street with walks has a curb `CURB` high along each
//! edge of the road with the walk behind it, from one intersection to the
//! next and round the corners of each intersection between the streets
//! entering it, kept off other roads and out of the way of turning cars.

use crate::graph::{Control, NodeId, RoadClass, RoadGraph, SegId, Segment};
use crate::ground::{inside, Patch};
use crate::index::{flat, Grid};
use crate::tile::tile_of;
use glam::{DVec2, DVec3};
use pitstop_core::ground::{Contact, Surface};
use std::collections::HashMap;
use std::sync::Arc;

/// Height of the pavement above the road's base.
pub const LIFT: f64 = 0.04;
/// How deep a bridge's deck reaches below its road.
pub const DECK: f64 = 1.2;
/// Height of a curb above the road beside it.
pub const CURB: f64 = 0.15;
/// Height of a walk above the road's base.
pub const WALK: f64 = LIFT + CURB;
/// At a signal or stop sign a crosswalk this wide (10 ft) runs across the
/// road where it meets the intersection, and lanes end at a stop line this
/// far (4 ft) before it (MUTCD 3B.16, 3B.18).
pub const CROSSWALK: f64 = 3.0;
pub const STOP_GAP: f64 = 1.2;
/// The paved ground is felt through a ball this round, the size of a
/// car's wheel, so a curb is climbed rather than stepped through.
// shortcut: one size for every wheel; pass each tire's radius to the
// ground when cars with much smaller or larger wheels arrive.
pub const WHEEL: f64 = 0.32;
/// Most meters between cross-sections along a road.
const STEP: f64 = 8.0;
/// A segment end this close to the middle of an outline edge enters there.
const MOUTH: f64 = 0.6;
/// Streets with this many signals within `BUSY_REACH` meters are downtown.
const BUSY: usize = 3;
const BUSY_REACH: f64 = 250.0;

/// Which streets have walks, and how wide.
// shortcut: nearby signals stand in for downtown until roads know the
// buildings around them.
#[derive(Clone)]
pub struct Walks(Arc<(Vec<DVec2>, Grid)>);

impl Walks {
    pub fn new(graph: &RoadGraph) -> Self {
        let signals = graph.nodes.iter();
        let signals = signals.filter(|n| matches!(n.control, Control::Signal(_)));
        let at: Vec<DVec2> = signals.map(|n| flat(n.pos)).collect();
        let boxes = at.iter().enumerate().map(|(k, &p)| (k as u32, p, p));
        let grid = Grid::new(BUSY_REACH, &boxes.collect::<Vec<_>>());
        Self(Arc::new((at, grid)))
    }

    /// How many signals are near `p`.
    fn signals(&self, p: DVec2) -> usize {
        let (at, grid) = &*self.0;
        let near = grid.within(p - BUSY_REACH, p + BUSY_REACH).into_iter();
        near.filter(|&k| at[k as usize].distance(p) < BUSY_REACH)
            .count()
    }

    /// A planting strip next to the curb, then the paved walk, in meters.
    /// Residential streets downtown are paved to the curb.
    pub fn of(&self, segment: &Segment) -> Option<(f64, f64)> {
        if segment.bridge {
            return None;
        }
        match segment.class {
            RoadClass::Arterial => Some((0.0, 3.6)),
            RoadClass::Collector => Some((0.0, 3.0)),
            RoadClass::Residential => {
                let middle = flat(middle(&segment.centerline));
                Some(if self.signals(middle) >= BUSY {
                    (0.0, 3.0)
                } else {
                    (1.2, 1.5)
                })
            }
            _ => None,
        }
    }
}

/// The horizontal unit vector to the right of travel from `a` to `b`.
fn right_of(a: DVec3, b: DVec3) -> DVec3 {
    let d = (b - a).with_y(0.0).normalize_or_zero();
    DVec3::new(-d.z, 0.0, d.x)
}

/// The point halfway along `line`, measured on the ground plane.
pub fn middle(line: &[DVec3]) -> DVec3 {
    let length: f64 = line.windows(2).map(|w| flat(w[1] - w[0]).length()).sum();
    let mut left = length / 2.0;
    for w in line.windows(2) {
        let len = flat(w[1] - w[0]).length();
        if left <= len && len > 0.0 {
            return w[0].lerp(w[1], left / len);
        }
        left -= len;
    }
    line[line.len() - 1]
}

/// Points along `line` at most `STEP` apart, each with the vector to its
/// right, lengthened at bends so offsets keep their distance from the line.
/// `None` when the line has no length.
pub fn stations(line: &[DVec3]) -> Option<Vec<(DVec3, DVec3)>> {
    let mut points = line.to_vec();
    points.dedup_by(|a, b| (*a - *b).with_y(0.0).length() < 1e-3);
    if points.len() < 2 {
        return None;
    }
    let mut out = Vec::new();
    for k in 0..points.len() - 1 {
        let (a, b) = (points[k], points[k + 1]);
        let right = right_of(a, b);
        let bend = if k == 0 {
            right
        } else {
            let mid = (right_of(points[k - 1], a) + right).normalize_or_zero();
            mid / mid.dot(right).max(0.5)
        };
        out.push((a, bend));
        let pieces = ((b - a).with_y(0.0).length() / STEP).ceil().max(1.0);
        for i in 1..pieces as usize {
            out.push((a.lerp(b, i as f64 / pieces), right));
        }
    }
    let n = points.len();
    out.push((points[n - 1], right_of(points[n - 2], points[n - 1])));
    Some(out)
}

/// The curbs round the corners of intersection `id`: each run of its
/// outline between two roads entering it, as a line at the height of its
/// pavement with the walk to its right, and the walk's width, the wider of
/// those two roads' walks. Runs without a walk are left out.
pub fn corners(graph: &RoadGraph, id: NodeId, walks: &Walks) -> Vec<(Vec<DVec3>, f64)> {
    let node = &graph.nodes[id as usize];
    let outline = &node.outline;
    let n = outline.len();
    if n < 3 {
        return Vec::new();
    }
    let ends: Vec<(DVec2, f64)> = node
        .segments
        .iter()
        .map(|&s| {
            let segment = &graph.segments[s as usize];
            let line = &segment.centerline;
            let end = if segment.to == id {
                line[line.len() - 1]
            } else {
                line[0]
            };
            let width = walks
                .of(segment)
                .map_or(0.0, |(strip, paved)| strip + paved);
            (flat(end), width)
        })
        .collect();
    let mouth: Vec<Option<f64>> = (0..n)
        .map(|k| {
            let middle = (outline[k] + outline[(k + 1) % n]) / 2.0;
            ends.iter()
                .find(|(end, _)| end.distance(middle) < MOUTH)
                .map(|&(_, width)| width)
        })
        .collect();
    let Some(first) = mouth.iter().position(Option::is_some) else {
        return Vec::new();
    };
    // Seen from above, a counter-clockwise outline has its outside on the right.
    let area: f64 = (0..n)
        .map(|k| outline[k].perp_dot(outline[(k + 1) % n]))
        .sum();
    let patch = Patch::new(graph, id);
    let mut runs = Vec::new();
    let mut k = first;
    loop {
        let mut curb = vec![outline[(k + 1) % n]];
        let mut j = (k + 1) % n;
        while mouth[j].is_none() {
            j = (j + 1) % n;
            curb.push(outline[j]);
        }
        let width = mouth[k].unwrap_or(0.0).max(mouth[j].unwrap_or(0.0));
        if area > 0.0 {
            curb.reverse();
        }
        if width > 0.0 {
            let line = curb.iter().map(|&p| DVec3::new(p.x, patch.height(p), p.y));
            runs.push((line.collect(), width));
        }
        k = j;
        if k == first {
            break;
        }
    }
    runs
}

/// One walk along a curb line: its cross-sections, the side of the line it
/// lies on (1 right, -1 left), how far out the road's edge is, and at each
/// cross-section how far out along the cross-section's vector the curb
/// stands, the planting strip ends and the walk ends. Where a walk would
/// run onto a road, or where cars drive through a turn, it stops or starts
/// clear of them, so no walk is ever in the way; pavement fills the gap
/// between the road's edge and a curb set back.
pub struct Walk {
    pub stations: Vec<(DVec3, DVec3)>,
    pub side: f64,
    pub edge: f64,
    pub across: Vec<[f64; 3]>,
}

impl Walk {
    /// Whether the walk runs on between cross-sections `k` and `k + 1`:
    /// where it was cut away at either, or passes from one side of a road
    /// that crosses it to the other, pavement takes its place.
    pub fn kept(&self, k: usize) -> bool {
        let [a, b] = [k, k + 1].map(|j| self.across[j]);
        a[2] - a[0] > 1e-6 && b[2] - b[0] > 1e-6 && a[0].max(b[0]) < a[2].min(b[2])
    }
}

/// The walks along `segments` and round the corners of `nodes`.
pub fn walks(graph: &RoadGraph, segments: &[SegId], nodes: &[NodeId]) -> Vec<Walk> {
    let rule = graph.walks();
    let mut lines = Vec::new();
    for &id in segments {
        let segment = &graph.segments[id as usize];
        let (Some((strip, paved)), Some(stations)) =
            (rule.of(segment), stations(&segment.centerline))
        else {
            continue;
        };
        let edge = f64::from(segment.width) / 2.0;
        for side in [-1.0, 1.0] {
            let nominal = [edge, edge + strip, edge + strip + paved];
            lines.push((stations.clone(), side, nominal, id));
        }
    }
    for &id in nodes {
        for (line, width) in corners(graph, id, &rule) {
            if let Some(stations) = stations(&line) {
                lines.push((stations, 1.0, [0.0, 0.0, width], OUTLINE | id));
            }
        }
    }
    let (lo, hi) = lines
        .iter()
        .flat_map(|(stations, side, w, _)| {
            stations.iter().map(move |&(p, r)| (p, r * *side * w[2]))
        })
        .fold(
            (DVec2::INFINITY, DVec2::NEG_INFINITY),
            |(lo, hi), (p, out)| {
                let (p, q) = (flat(p), flat(p + out));
                (lo.min(p).min(q), hi.max(p).max(q))
            },
        );
    let roads = Surfaces::new(graph, lo, hi);
    lines
        .into_iter()
        .map(|(coarse, side, nominal, own)| {
            let reach =
                |&(p, r): &(DVec3, DVec3)| [nominal[0], nominal[2]].map(|x| flat(p + r * side * x));
            let ids = roads.near(&reach(&coarse[0]));
            let mut stations = vec![coarse[0]];
            let mut across = vec![roads.clear(coarse[0], side, nominal, &ids)];
            // A road can cross between two cross-sections: look every
            // `FINE` meters, and keep those where the walk changes there.
            for w in coarse.windows(2) {
                let ids = roads.near(&[reach(&w[0]), reach(&w[1])].concat());
                // Only another road can come between them.
                let alone = ids.iter().all(|&i| roads.owner(i) == own);
                let cut = |&station: &(DVec3, DVec3)| roads.clear(station, side, nominal, &ids);
                let ((a, ra), (b, rb)) = (w[0], w[1]);
                let n = if alone {
                    1
                } else {
                    ((b - a).with_y(0.0).length() / FINE).ceil().max(1.0) as usize
                };
                let fine: Vec<_> = (1..n)
                    .map(|i| i as f64 / n as f64)
                    .map(|t| (a.lerp(b, t), ra.lerp(rb, t)))
                    .collect();
                let cuts: Vec<[f64; 3]> = fine.iter().map(cut).collect();
                let (start, end) = (across[across.len() - 1], cut(&w[1]));
                let straight = cuts.iter().enumerate().all(|(i, c)| {
                    let t = (i + 1) as f64 / n as f64;
                    (0..3).all(|k| (c[k] - start[k] - (end[k] - start[k]) * t).abs() < 0.05)
                });
                if !straight {
                    stations.extend(fine);
                    across.extend(cuts);
                }
                stations.push(w[1]);
                across.push(end);
            }
            // Where a driveway cuts the walk, its paving lies at the road's
            // height beside it, though a walk round a corner stands at its
            // intersection's.
            for station in &mut stations {
                if let Some(y) = roads.driveway(*station, side, nominal) {
                    station.0.y = y;
                }
            }
            Walk {
                stations,
                side,
                edge: nominal[0],
                across,
            }
        })
        .collect()
}

/// Meters between the cross-sections a walk is checked at for roads.
const FINE: f64 = 1.0;
/// A road's edge counts this far in, so a walk can meet it, m.
const INSET: f64 = 0.05;
/// Roads closer in height than this keep walks off each other, m; a bridge
/// over a street clears it by more.
const LEVEL: f64 = 3.0;
/// Cars driving through a turn need this much room either side of its
/// path, m.
const ROOM: f64 = 1.2;
/// Marks the corridors of turns, and of driveways, which are nobody's own.
const TURN: u32 = u32::MAX;
const DRIVEWAY: u32 = u32::MAX - 1;
/// Side of the squares roads are filed by, m.
const CELL: f64 = 8.0;
/// Marks a node's id where segment and node ids mix.
const OUTLINE: u32 = 1 << 31;

/// The road surfaces near a place, and the room cars need through turns:
/// pieces of road or turn as (start, end, half width, owner), and
/// intersection areas.
struct Surfaces<'a> {
    graph: &'a RoadGraph,
    /// Owned by the segment of the road, or by no one for a turn.
    pieces: Vec<(DVec3, DVec3, f64, SegId)>,
    nodes: Vec<NodeId>,
    /// Pieces by index, then nodes after them.
    grid: Grid,
}

impl<'a> Surfaces<'a> {
    /// The roads reaching into the box from `lo` to `hi`.
    fn new(graph: &'a RoadGraph, lo: DVec2, hi: DVec2) -> Self {
        let meets = |a: DVec2, b: DVec2| a.x <= hi.x && b.x >= lo.x && a.y <= hi.y && b.y >= lo.y;
        let mut pieces = Vec::new();
        let mut boxes = Vec::new();
        for id in graph.segments_near(lo, hi) {
            let segment = &graph.segments[id as usize];
            let half = f64::from(segment.width) / 2.0;
            for w in segment.centerline.windows(2) {
                let (a, b) = (flat(w[0].min(w[1])) - half, flat(w[0].max(w[1])) + half);
                if meets(a, b) {
                    boxes.push((pieces.len() as u32, a, b));
                    pieces.push((w[0], w[1], half - INSET, id));
                }
            }
        }
        // A driveway keeps the walks off its whole width, as a turn does
        // off the room its cars need.
        for d in &graph.driveways {
            let half = d.width / 2.0;
            let (a, b) = (flat(d.from.min(d.to)) - half, flat(d.from.max(d.to)) + half);
            if meets(a, b) {
                boxes.push((pieces.len() as u32, a, b));
                pieces.push((d.from, d.to, half, DRIVEWAY));
            }
        }
        let turns = graph.connections_near(lo - ROOM, hi + ROOM).into_iter();
        for (path, owner) in turns.map(|c| (&graph.connections[c as usize].path, TURN)) {
            for w in path.windows(2) {
                let (a, b) = (flat(w[0].min(w[1])) - ROOM, flat(w[0].max(w[1])) + ROOM);
                if meets(a, b) {
                    boxes.push((pieces.len() as u32, a, b));
                    pieces.push((w[0], w[1], ROOM, owner));
                }
            }
        }
        let mut nodes = Vec::new();
        for id in graph.nodes_near(lo, hi) {
            let node = &graph.nodes[id as usize];
            let (a, b) = node
                .outline
                .iter()
                .fold((DVec2::INFINITY, DVec2::NEG_INFINITY), |(lo, hi), &p| {
                    (lo.min(p), hi.max(p))
                });
            if !node.outline.is_empty() && meets(a, b) {
                boxes.push(((pieces.len() + nodes.len()) as u32, a, b));
                nodes.push(id);
            }
        }
        Self {
            graph,
            pieces,
            nodes,
            grid: Grid::new(CELL, &boxes),
        }
    }

    /// The segment, or the node marked by `OUTLINE`, that road `id` comes from.
    fn owner(&self, id: u32) -> u32 {
        match self.pieces.get(id as usize) {
            Some(piece) => piece.3,
            None => OUTLINE | self.nodes[id as usize - self.pieces.len()],
        }
    }

    /// The roads that may reach into the box round `points`.
    fn near(&self, points: &[DVec2]) -> Vec<u32> {
        let (lo, hi) = points.iter().fold((points[0], points[0]), |(lo, hi), &p| {
            (lo.min(p), hi.max(p))
        });
        let steps = ((hi - lo) / CELL).ceil().as_uvec2();
        let mut ids = Vec::new();
        for i in 0..=steps.x {
            for j in 0..=steps.y {
                let c = (lo + DVec2::new(f64::from(i), f64::from(j)) * CELL).min(hi);
                ids.extend_from_slice(self.grid.at(c.x, c.y));
            }
        }
        ids.sort_unstable();
        ids.dedup();
        ids
    }

    /// The cross-section `nominal` out from `station` to its `side`, cut
    /// to the part that starts clear of the roads `ids` at about its
    /// height and runs until it meets one.
    fn clear(&self, (s, v): (DVec3, DVec3), side: f64, nominal: [f64; 3], ids: &[u32]) -> [f64; 3] {
        let [from, strip, to] = nominal;
        let (o, d) = (flat(s), flat(v) * side);
        let mut blocked = Vec::new();
        for i in ids.iter().map(|&i| i as usize) {
            if let Some(&(a, b, r, _)) = self.pieces.get(i) {
                let t = ((o - flat(a)).dot(flat(b - a)) / flat(b - a).length_squared().max(1e-12))
                    .clamp(0.0, 1.0);
                if (a.y + (b.y - a.y) * t - s.y).abs() < LEVEL {
                    blocked.extend(capsule(o, d, flat(a), flat(b), r));
                }
            } else {
                let node = &self.graph.nodes[self.nodes[i - self.pieces.len()] as usize];
                if (node.pos.y - s.y).abs() < LEVEL {
                    blocked.extend(crossing(o, d, &node.outline, from, to));
                }
            }
        }
        blocked.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut inner = from;
        for &(lo, hi) in &blocked {
            if lo <= inner + 1e-6 && hi > inner {
                inner = hi;
            }
        }
        let inner = inner.min(to);
        let outer = blocked
            .iter()
            .filter(|&&(lo, _)| lo > inner + 1e-6)
            .fold(to, |outer, &(lo, _)| outer.min(lo));
        [inner, strip.clamp(inner, outer), outer]
    }

    /// The road's height at the driveway crossing the cross-section
    /// `nominal` out from `station` to its `side`, if one does.
    fn driveway(&self, (s, v): (DVec3, DVec3), side: f64, nominal: [f64; 3]) -> Option<f64> {
        let (o, d) = (flat(s), flat(v) * side);
        self.pieces
            .iter()
            .filter(|piece| piece.3 == DRIVEWAY)
            .find_map(|&(a, b, r, _)| {
                let (lo, hi) = capsule(o, d, flat(a), flat(b), r)?;
                (lo < nominal[2] && hi > nominal[0]).then(|| {
                    let t = ((o - flat(a)).dot(flat(b - a))
                        / flat(b - a).length_squared().max(1e-12))
                    .clamp(0.0, 1.0);
                    a.y + (b.y - a.y) * t
                })
            })
    }
}

/// Where along the line `o + d x` it is within `r` of the piece from `a`
/// to `b`, if anywhere.
fn capsule(o: DVec2, d: DVec2, a: DVec2, b: DVec2, r: f64) -> Option<(f64, f64)> {
    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
    let mut add = |t0: f64, t1: f64| {
        if t0 <= t1 {
            (lo, hi) = (lo.min(t0), hi.max(t1));
        }
    };
    let qa = d.length_squared();
    for c in [a, b] {
        let m = o - c;
        let (qb, qc) = (2.0 * m.dot(d), m.length_squared() - r * r);
        let disc = qb * qb - 4.0 * qa * qc;
        if disc >= 0.0 && qa > 0.0 {
            add(
                (-qb - disc.sqrt()) / (2.0 * qa),
                (-qb + disc.sqrt()) / (2.0 * qa),
            );
        }
    }
    let length = a.distance(b);
    if length > 1e-9 {
        let u = (b - a) / length;
        // Between `min` and `max` along a direction where the line runs from `p0` at `p1` per unit.
        let slab = |p0: f64, p1: f64, min: f64, max: f64| {
            if p1.abs() < 1e-12 {
                (min..=max)
                    .contains(&p0)
                    .then_some((f64::NEG_INFINITY, f64::INFINITY))
            } else {
                let (t0, t1) = ((min - p0) / p1, (max - p0) / p1);
                Some((t0.min(t1), t0.max(t1)))
            }
        };
        let m = o - a;
        let along = slab(m.dot(u), d.dot(u), 0.0, length);
        let across = slab(m.dot(u.perp()), d.dot(u.perp()), -r, r);
        if let (Some(s), Some(t)) = (along, across) {
            add(s.0.max(t.0), s.1.min(t.1));
        }
    }
    (lo <= hi).then_some((lo, hi))
}

/// The stretches of the line `o + d x`, for `x` from `from` to `to`, inside
/// `polygon`.
fn crossing(o: DVec2, d: DVec2, polygon: &[DVec2], from: f64, to: f64) -> Vec<(f64, f64)> {
    let start = from + 1e-6;
    let mut xs: Vec<f64> = (0..polygon.len())
        .filter_map(|k| {
            let (p, e) = (polygon[k], polygon[(k + 1) % polygon.len()] - polygon[k]);
            let den = d.perp_dot(e);
            let (x, t) = ((p - o).perp_dot(e) / den, (p - o).perp_dot(d) / den);
            (den.abs() > 1e-12 && (0.0..1.0).contains(&t) && x > start && x < to).then_some(x)
        })
        .collect();
    xs.sort_by(f64::total_cmp);
    let mut stretches = Vec::new();
    let mut entered = inside(polygon, o + d * start).then_some(from);
    for x in xs {
        match entered.take() {
            Some(lo) => stretches.push((lo, x)),
            None => entered = Some(x),
        }
    }
    stretches.extend(entered.map(|lo| (lo, to)));
    stretches
}

/// The walks felt under the wheels, cut where their cross-sections are,
/// built for each tile as it loads.
pub(crate) struct Paving {
    /// The segments and intersections whose walks may reach into each tile.
    reach: Arc<HashMap<(i32, i32), (Vec<SegId>, Vec<NodeId>)>>,
    tiles: HashMap<(i32, i32), (Vec<Piece>, Grid)>,
}

/// One tile's walks, worked out apart from the paving they join.
#[derive(Debug, PartialEq)]
pub(crate) struct TileWalks {
    id: (i32, i32),
    pieces: Vec<Piece>,
    grid: Grid,
}

/// Farther out from a curb line than a walk reaches, m.
const BEYOND: f64 = 5.0;

impl Paving {
    pub(crate) fn new(graph: &RoadGraph) -> Paving {
        let mut reach: HashMap<(i32, i32), (Vec<SegId>, Vec<NodeId>)> = HashMap::new();
        let mut file =
            |lo: DVec2, hi: DVec2, add: &mut dyn FnMut(&mut (Vec<SegId>, Vec<NodeId>))| {
                let ((x0, z0), (x1, z1)) = (tile_of(lo.x, lo.y), tile_of(hi.x, hi.y));
                for tx in x0..=x1 {
                    for tz in z0..=z1 {
                        add(reach.entry((tx, tz)).or_default());
                    }
                }
            };
        for (id, segment) in graph.segments.iter().enumerate() {
            let grow = f64::from(segment.width) / 2.0 + BEYOND;
            let (lo, hi) = segment
                .centerline
                .iter()
                .fold((DVec2::INFINITY, DVec2::NEG_INFINITY), |(lo, hi), &p| {
                    (lo.min(flat(p)), hi.max(flat(p)))
                });
            file(lo - grow, hi + grow, &mut |e| e.0.push(id as SegId));
        }
        for (id, node) in graph.nodes.iter().enumerate() {
            if let Some(&first) = node.outline.first() {
                let (lo, hi) = node
                    .outline
                    .iter()
                    .fold((first, first), |(lo, hi), &p| (lo.min(p), hi.max(p)));
                file(lo - BEYOND, hi + BEYOND, &mut |e| e.1.push(id as NodeId));
            }
        }
        Paving {
            reach: Arc::new(reach),
            tiles: HashMap::new(),
        }
    }

    /// The same with no walks built yet.
    pub(crate) fn another(&self) -> Paving {
        Paving {
            reach: self.reach.clone(),
            tiles: HashMap::new(),
        }
    }

    /// The walks of tile `(tx, tz)`: the pieces whose middle is in it, and
    /// their grid; none where no walk reaches it. Only reads, so a loader
    /// thread can work it out with its own copy before [`Self::insert`].
    pub(crate) fn walks(&self, graph: &RoadGraph, tx: i32, tz: i32) -> Option<TileWalks> {
        let (segments, nodes) = self.reach.get(&(tx, tz))?;
        let pieces: Vec<Piece> = walks(graph, segments, nodes)
            .iter()
            .flat_map(Piece::along)
            .filter(|p| {
                let middle = (p.corners[0] + p.corners[2]) / 2.0;
                tile_of(middle.x, middle.y) == (tx, tz)
            })
            .collect();
        let boxes: Vec<_> = pieces
            .iter()
            .enumerate()
            .map(|(i, p)| {
                // The apron too: where the walk is cut away it is all there is.
                let (lo, hi) = p
                    .corners
                    .iter()
                    .chain(&p.apron)
                    .fold((DVec2::INFINITY, DVec2::NEG_INFINITY), |(lo, hi), &c| {
                        (lo.min(c), hi.max(c))
                    });
                (i as u32, lo - WHEEL, hi + WHEEL)
            })
            .collect();
        Some(TileWalks {
            id: (tx, tz),
            pieces,
            grid: Grid::new(16.0, &boxes),
        })
    }

    pub(crate) fn insert(&mut self, walks: TileWalks) {
        self.tiles.insert(walks.id, (walks.pieces, walks.grid));
    }

    pub(crate) fn remove(&mut self, tx: i32, tz: i32) {
        self.tiles.remove(&(tx, tz));
    }

    /// The heights of the walks drawn over `p`, and of the pavement before them.
    pub(crate) fn drawn(&self, p: DVec2) -> Vec<(Surface, f64)> {
        let near = self.near(p);
        let near = near.iter().filter_map(|id| self.tiles.get(id));
        near.flat_map(|(pieces, grid)| grid.at(p.x, p.y).iter().map(|&i| &pieces[i as usize]))
            .filter_map(|piece| {
                let (gap, _, base) = piece.reach(p);
                if piece.kept && gap <= 0.0 {
                    Some((Surface::Sidewalk, base + WALK))
                } else {
                    inside(&piece.apron, p).then_some((Surface::Asphalt, base + LIFT))
                }
            })
            .collect()
    }

    /// The tiles whose walks may reach `p`: a piece reaches less than
    /// `BEYOND` plus half a station from its middle.
    fn near(&self, p: DVec2) -> Vec<(i32, i32)> {
        let mut near = [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)]
            .map(|(x, z)| tile_of(p.x + x * 2.0 * BEYOND, p.y + z * 2.0 * BEYOND))
            .to_vec();
        near.sort_unstable();
        near.dedup();
        near
    }

    /// `ground`, the surface at `p` on the ground level, or a walk where a
    /// wheel there rests on one: on top of it, or on its edge when the
    /// wheel's middle is past the edge but within `WHEEL` of it. Walks more
    /// than `level` meters off the ground level are on another level.
    pub(crate) fn felt(&self, p: DVec2, ground: Contact, level: f64) -> Contact {
        let mut best = ground;
        // The height of the wheel's middle resting at `p`.
        let mut rest = ground.height + WHEEL;
        for (pieces, grid) in self.near(p).iter().filter_map(|id| self.tiles.get(id)) {
            for &i in grid.at(p.x, p.y) {
                let piece = &pieces[i as usize];
                let (gap, near, base) = piece.reach(p);
                if (base - ground.height).abs() > level {
                    continue;
                }
                // On a road already, such as a ramp that comes in beside the
                // street, its own pavement holds.
                if ground.surface != Surface::Asphalt
                    && base + LIFT > best.height
                    && inside(&piece.apron, p)
                {
                    best = Contact {
                        height: base + LIFT,
                        normal: piece.normal,
                        surface: Surface::Asphalt,
                    };
                    rest = rest.max(best.height + WHEEL);
                }
                if !piece.kept || gap >= WHEEL {
                    continue;
                }
                let top = base + WALK;
                let on = top + (WHEEL * WHEEL - gap * gap).sqrt();
                if on <= rest {
                    continue;
                }
                rest = on;
                best = if gap <= 0.0 {
                    Contact {
                        height: top,
                        normal: piece.normal,
                        surface: piece.surface(p),
                    }
                } else {
                    let middle = DVec3::new(p.x, on, p.y);
                    Contact {
                        height: on - WHEEL,
                        normal: (middle - DVec3::new(near.x, top, near.y)) / WHEEL,
                        surface: Surface::Sidewalk,
                    }
                };
            }
        }
        best
    }
}

/// The walk between two cross-sections of a curb line, a four-sided patch.
#[derive(Debug, PartialEq)]
struct Piece {
    /// The line's points at the two cross-sections, on the road's base.
    a: DVec3,
    b: DVec3,
    /// The walk's corners, round its edge: curb side at a and at b, back at
    /// b and at a.
    corners: [DVec2; 4],
    /// Where the planting strip ends, at a and at b.
    strip: [DVec2; 2],
    /// Whether there is a walk here, or only pavement.
    kept: bool,
    /// Pavement from the road's edge to a curb set back, or to the back of
    /// a walk cut here: edge at a and at b, curb at b and at a.
    apron: [DVec2; 4],
    normal: DVec3,
}

impl Piece {
    /// The pieces of a walk with any width, or pavement before it.
    fn along(walk: &Walk) -> Vec<Piece> {
        let out = |k: usize, x: f64| {
            let (p, r) = walk.stations[k];
            flat(p + r * walk.side * x)
        };
        let at = |k: usize, x: usize| out(k, walk.across[k][x]);
        (0..walk.stations.len() - 1)
            .filter(|&k| (k..=k + 1).any(|j| walk.across[j][2] - walk.edge > 1e-6))
            .map(|k| {
                let (a, b) = (walk.stations[k].0, walk.stations[k + 1].0);
                let rise = b - a;
                let kept = walk.kept(k);
                let curb = if kept { 0 } else { 2 };
                Piece {
                    a,
                    b,
                    kept,
                    corners: [at(k, 0), at(k + 1, 0), at(k + 1, 2), at(k, 2)],
                    strip: [at(k, 1), at(k + 1, 1)],
                    apron: [
                        out(k, walk.edge),
                        out(k + 1, walk.edge),
                        at(k + 1, curb),
                        at(k, curb),
                    ],
                    normal: DVec3::new(-rise.z, 0.0, rise.x)
                        .cross(rise)
                        .normalize_or(DVec3::Y),
                }
            })
            .collect()
    }

    /// How far `p` lies outside the walk (0 inside), the nearest point of
    /// the walk to it, and the road's base height beside it.
    fn reach(&self, p: DVec2) -> (f64, DVec2, f64) {
        let d = flat(self.b - self.a);
        let t = ((p - flat(self.a)).dot(d) / d.length_squared().max(1e-12)).clamp(0.0, 1.0);
        let base = self.a.y + (self.b.y - self.a.y) * t;
        if inside(&self.corners, p) {
            return (0.0, p, base);
        }
        let mut best = (f64::INFINITY, p);
        for k in 0..4 {
            let (c, e) = (self.corners[k], self.corners[(k + 1) % 4] - self.corners[k]);
            let q = c + e * ((p - c).dot(e) / e.length_squared().max(1e-12)).clamp(0.0, 1.0);
            if p.distance(q) < best.0 {
                best = (p.distance(q), q);
            }
        }
        (best.0, best.1, base)
    }

    /// Grass between the curb and the end of the planting strip, else paving.
    fn surface(&self, p: DVec2) -> Surface {
        let strip = [
            self.corners[0],
            self.corners[1],
            self.strip[1],
            self.strip[0],
        ];
        if inside(&strip, p) {
            Surface::Grass
        } else {
            Surface::Sidewalk
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::{grid_city, shaped_city};
    use crate::ground::MapGround;
    use crate::tile::{HeightGrid, Tile};
    use pitstop_core::ground::Ground;
    use std::sync::Arc;

    /// On the map pack at `PITSTOP_PACK`, how many drive lanes and turns
    /// touch a walk anywhere, and how long a tile's walks take. Run with
    /// `cargo test --release -p pitstop-map -- --ignored downtown`.
    #[test]
    #[ignore]
    fn downtown_walks_keep_off_lanes_and_turns() {
        let pack = crate::pack::Pack::open(std::env::var("PITSTOP_PACK").unwrap()).unwrap();
        let graph = pack.graph();
        let mut ground = MapGround::paved(graph.clone());
        let tiles: std::collections::HashSet<_> = graph
            .nodes
            .iter()
            .map(|n| tile_of(n.pos.x, n.pos.z))
            .collect();
        let start = std::time::Instant::now();
        for &(tx, tz) in &tiles {
            if let Some(tile) = pack.tile(tx, tz) {
                ground.add_tile(&tile);
            }
        }
        let each = start.elapsed() / tiles.len() as u32;
        let on_walk = |p: DVec3| {
            ground
                .contact(p.x, p.z, p.y + 0.1)
                .is_some_and(|c| c.surface != Surface::Asphalt && c.height > p.y + LIFT + 0.02)
        };
        let crosses = |path: &[DVec3]| {
            path.windows(2)
                .any(|w| (0..4).any(|k| on_walk(w[0].lerp(w[1], f64::from(k) / 4.0))))
        };
        let lanes: Vec<_> = graph
            .lanes
            .iter()
            .filter(|l| l.kind == crate::graph::LaneKind::Drive)
            .collect();
        let bad_lanes = lanes.iter().filter(|l| crosses(&l.path)).count();
        let bad_turns = graph
            .connections
            .iter()
            .filter(|c| crosses(&c.path))
            .count();
        eprintln!(
            "{bad_lanes} of {} drive lanes and {bad_turns} of {} turns touch a walk; {each:?} a tile",
            lanes.len(),
            graph.connections.len()
        );
        assert!(bad_lanes * 100 < lanes.len() && bad_turns * 200 < graph.connections.len());
    }

    /// `graph` paved, on flat ground at height 0 over the four tiles round the origin.
    fn paved(graph: RoadGraph) -> MapGround {
        let mut ground = MapGround::paved(Arc::new(graph));
        for (tx, tz) in [(-1, -1), (0, -1), (-1, 0), (0, 0)] {
            ground.add_tile(&Tile {
                tx,
                tz,
                terrain: HeightGrid {
                    n: 2,
                    cell: 512.0,
                    heights: vec![0.0; 4],
                },
                buildings: Vec::new(),
                trees: Vec::new(),
                lights: Vec::new(),
                areas: Vec::new(),
                rails: Vec::new(),
            });
        }
        ground
    }

    #[test]
    fn a_wheel_climbs_the_curb_and_rests_on_the_walk() {
        // The first street runs east along z = -60, 6.6 m wide, with a
        // 1.2 m planting strip and 1.5 m of paving behind each curb.
        let ground = paved(grid_city(1));
        let at = |dz: f64| ground.contact(0.0, -60.0 + dz, 0.1).unwrap();
        let (edge, out) = (3.3, 6.0);
        // Road widths are stored in single precision.
        let near = |a: f64, b: f64| (a - b).abs() < 1e-5;
        assert!(near(at(0.0).height, LIFT) && at(0.0).surface == Surface::Asphalt);
        assert!(near(at(edge - WHEEL - 0.01).height, LIFT));
        assert!(near(at(edge + 0.5).height, WALK) && at(edge + 0.5).surface == Surface::Grass);
        assert!(near(at(out - 0.5).height, WALK) && at(out - 0.5).surface == Surface::Sidewalk);
        assert_eq!(at(0.0).normal, DVec3::Y);
        assert_eq!(at(edge + 1.0).normal, DVec3::Y);

        // Across the curb the wheel's height rises without a jump, over
        // the run a ball its size needs to roll onto a step its height,
        // leaning back from the curb as it climbs.
        let run = (2.0 * WHEEL * CURB - CURB * CURB).sqrt();
        let mut last = at(edge - run - 0.01).height;
        assert!(near(last, LIFT));
        for k in 0..=1000 {
            let dz = edge - run - 0.005 + run * f64::from(k) / 1000.0;
            let c = at(dz);
            assert!(c.height >= last - 1e-12, "falls at {dz}");
            assert!(c.height - last < CURB / 20.0, "jumps at {dz}");
            if dz > edge - run + 0.01 && dz < edge - 0.02 {
                assert!(
                    c.normal.z < -0.05 && c.normal.y > 0.5,
                    "{} at {dz}",
                    c.normal
                );
            }
            last = c.height;
        }
        assert!(near(at(edge).height, WALK));

        // Off the walk's back the wheel rolls down its edge again.
        let behind = at(out + WHEEL / 2.0).height;
        assert!(behind < WALK && behind > at(out + WHEEL + 0.01).height);
    }

    /// The first street, along z = -60, as an arterial, with a ramp 3.3 m
    /// wide, `y` high, that comes in over its wider walk at 11 degrees.
    fn with_a_ramp(y: f64) -> MapGround {
        let mut graph = grid_city(1);
        graph.segments[0].class = RoadClass::Arterial;
        let ramp = crate::graph::Segment {
            class: RoadClass::Ramp,
            width: 3.3,
            centerline: vec![DVec3::new(-20.0, y, -50.0), DVec3::new(20.0, y, -58.0)],
            ..graph.segments[0].clone()
        };
        graph.segments.push(ramp);
        paved(graph)
    }

    /// The heights under a car's middle and wheels along that ramp, up to
    /// where the street's own pavement starts.
    fn along_the_ramp(ground: &MapGround) -> Vec<f64> {
        let points = (0..150).flat_map(|k| [-0.8, 0.0, 0.8].map(|side| (k, side)));
        let points = points.map(|(k, side)| (-20.0 + 0.2 * f64::from(k), side));
        let points = points.map(|(x, side)| (x, -50.0 - 0.2 * (x + 20.0) + side));
        points
            .filter(|&(_, z)| z > -56.6)
            .map(|(x, z)| ground.contact(x, z, 0.1).unwrap().height)
            .collect()
    }

    #[test]
    fn a_walk_stops_where_a_ramp_comes_in_over_it() {
        let heights = along_the_ramp(&with_a_ramp(0.0));
        assert!(
            heights.iter().all(|h| (h - LIFT).abs() < 1e-6),
            "{heights:?}"
        );
    }

    #[test]
    fn a_streets_pavement_before_a_walk_does_not_lie_over_a_ramp() {
        let heights = along_the_ramp(&with_a_ramp(-0.2));
        let low = LIFT - 0.2;
        assert!(
            heights.iter().all(|h| (h - low).abs() < 1e-6),
            "{heights:?}"
        );
    }

    #[test]
    fn a_driveway_leaves_a_gap_in_the_walk_with_no_curb() {
        // A drive 4 m wide south off the first street, at x = 20.
        let mut graph = grid_city(1);
        graph.driveways.push(crate::graph::Driveway {
            from: DVec3::new(20.0, 0.0, -60.0),
            to: DVec3::new(20.0, 0.0, -50.0),
            width: 4.0,
        });
        let ground = paved(graph);
        let at = |x: f64, dz: f64| ground.contact(x, -60.0 + dz, 0.1).unwrap();
        let near = |a: f64, b: f64| (a - b).abs() < 1e-5;
        // Across the drive, the wheel stays at the road's height from the
        // road's middle to the back of the walk, 6 m out.
        for k in 0..=80 {
            let dz = 5.9 * f64::from(k) / 80.0;
            assert!(
                near(at(20.0, dz).height, LIFT),
                "at {dz}: {}",
                at(20.0, dz).height
            );
        }
        // Beside it the walk stands behind its curb as before.
        assert!(near(at(14.0, 5.0).height, WALK));
        assert!(near(at(26.0, 5.0).height, WALK));
        // The walk on the street's far side is untouched.
        assert!(near(at(20.0, -5.0).height, WALK));
    }

    #[test]
    fn a_driveway_round_a_corner_is_paved_at_the_road_beside_it() {
        let mut graph = shaped_city(1);
        // The middle is given 10 cm above the roads that meet there; the
        // pavement and the walk round its corner lie at the roads' height.
        graph.nodes[0].pos.y = 0.1;
        let (n, out) = (
            graph.nodes[0].pos.with_y(0.0),
            DVec3::new(1.0, 0.0, 1.0).normalize(),
        );
        graph.driveways.push(crate::graph::Driveway {
            from: n + out * 3.0,
            to: n + out * 10.0,
            width: 3.0,
        });
        let ground = paved(graph.clone());
        // From the turning road out across the cut walk, no step.
        let at = |d: f64| {
            let p = n + out * d;
            ground.contact(p.x, p.z, 0.2).unwrap().height
        };
        let mut last = at(4.0);
        for k in 1..=60 {
            let d = 4.0 + 3.0 * f64::from(k) / 60.0;
            assert!(
                (at(d) - last).abs() < 0.03,
                "a step at {d}: {last} to {}",
                at(d)
            );
            last = at(d);
        }
        // Without the drive, the corner's walk stands a curb above the road.
        graph.driveways.clear();
        let plain = paved(graph);
        let p = n + out * 6.8;
        let walk = plain.contact(p.x, p.z, 0.2).unwrap().height;
        assert!((walk - WALK).abs() < 1e-5, "{walk}");
    }

    #[test]
    fn walks_run_round_the_corners_of_intersections() {
        let graph = shaped_city(2);
        let ground = paved(graph.clone());
        let near = |a: f64, b: f64| (a - b).abs() < 1e-5;
        for node in &graph.nodes {
            let c = |dx: f64, dz: f64| ground.contact(node.pos.x + dx, node.pos.z + dz, 0.1);
            // The middle of each intersection is road.
            let middle = c(0.0, 0.0).unwrap();
            assert!(near(middle.height, LIFT) && middle.surface == Surface::Asphalt);
            for (sx, sz) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                // Past each curb corner, on the walk round it.
                let corner = c(sx * 4.8, sz * 4.8);
                let Some(corner) = corner else { continue };
                assert!(
                    near(corner.height, WALK),
                    "{} at the corner {sx},{sz} of {}",
                    corner.height,
                    node.pos
                );
                // Inside the corner, the road where cars turn.
                let inside = c(sx * 2.8, sz * 2.8).unwrap();
                assert!(
                    near(inside.height, LIFT),
                    "{} at {}",
                    inside.height,
                    node.pos
                );
            }
        }
        // Halfway along each turn the road is flat under the car.
        for conn in &graph.connections {
            let p = conn.path[conn.path.len() / 2];
            let c = ground.contact(p.x, p.z, 0.1).unwrap();
            assert!(near(c.height, LIFT), "{:?} turn at {p}", conn.turn);
        }
    }

    #[test]
    fn stations_keep_offsets_square_at_bends() {
        let line = [
            DVec3::ZERO,
            DVec3::new(10.0, 0.0, 0.0),
            DVec3::new(20.0, 0.0, 10.0),
        ];
        let s = stations(&line).unwrap();
        // At the bend, an offset lies its distance from both pieces.
        let (p, r) = s.iter().find(|(p, _)| p.x == 10.0).copied().unwrap();
        let q = p + r * 2.0;
        assert!((q.z - 2.0).abs() < 1e-9, "{q}");
        let across = DVec3::new(1.0, 0.0, 1.0).normalize();
        let from_second = (q - line[1]).cross(across).y.abs();
        assert!((from_second - 2.0).abs() < 1e-9, "{from_second}");
        assert!(s.windows(2).all(|w| w[0].0.distance(w[1].0) <= STEP + 1e-9));
    }

    #[test]
    fn walks_by_class_and_downtown() {
        let mut graph = grid_city(2);
        let walks = Walks::new(&graph);
        // Signals only in the middle: residential streets out of downtown.
        assert_eq!(walks.of(&graph.segments[0]), Some((1.2, 1.5)));
        graph.segments[0].class = RoadClass::Arterial;
        assert_eq!(walks.of(&graph.segments[0]), Some((0.0, 3.6)));
        graph.segments[0].bridge = true;
        assert_eq!(walks.of(&graph.segments[0]), None);
        graph.segments[0].bridge = false;
        graph.segments[0].class = RoadClass::Motorway;
        assert_eq!(walks.of(&graph.segments[0]), None);
    }
}
