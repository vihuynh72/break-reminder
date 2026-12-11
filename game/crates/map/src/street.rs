//! The street's cross-section, one rule for drawing a street and for
//! driving on it. The pavement stands `LIFT` above the road's base, which
//! the terrain meets. A street with walks has a curb `CURB` high along each
//! edge of the road with the walk behind it, from one intersection to the
//! next and round the corners of each intersection between the streets
//! entering it, kept off other roads and out of the way of turning cars.

use crate::graph::{Control, NodeId, RoadClass, RoadGraph, SegId, Segment};
use crate::ground::inside;
use crate::index::{flat, Grid};
use glam::{DVec2, DVec3};

/// Height of the pavement above the road's base.
pub const LIFT: f64 = 0.04;
/// Height of a curb above the road beside it.
pub const CURB: f64 = 0.15;
/// Height of a walk above the road's base.
pub const WALK: f64 = LIFT + CURB;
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
pub struct Walks(Vec<DVec2>);

impl Walks {
    pub fn new(graph: &RoadGraph) -> Self {
        Self(
            graph
                .nodes
                .iter()
                .filter(|n| matches!(n.control, Control::Signal(_)))
                .map(|n| flat(n.pos))
                .collect(),
        )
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
                let near = self.0.iter().filter(|s| s.distance(middle) < BUSY_REACH);
                Some(if near.count() >= BUSY {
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
fn middle(line: &[DVec3]) -> DVec3 {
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
/// outline between two roads entering it, as a line at the intersection's
/// height with the walk to its right, and the walk's width, the wider of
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
            let line = curb.iter().map(|p| DVec3::new(p.x, node.pos.y, p.y));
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
    /// where it was cut away at either, pavement takes its place.
    pub fn kept(&self, k: usize) -> bool {
        [k, k + 1]
            .iter()
            .all(|&j| self.across[j][2] - self.across[j][0] > 1e-6)
    }
}

/// The walks along `segments` and round the corners of `nodes`.
pub fn walks(graph: &RoadGraph, segments: &[SegId], nodes: &[NodeId]) -> Vec<Walk> {
    let rule = Walks::new(graph);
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
/// Marks the corridors of turns, which are nobody's own.
const TURN: u32 = u32::MAX;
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
        for (id, segment) in graph.segments.iter().enumerate() {
            let half = f64::from(segment.width) / 2.0;
            for w in segment.centerline.windows(2) {
                let (a, b) = (flat(w[0].min(w[1])) - half, flat(w[0].max(w[1])) + half);
                if meets(a, b) {
                    boxes.push((pieces.len() as u32, a, b));
                    pieces.push((w[0], w[1], half - INSET, id as SegId));
                }
            }
        }
        for (path, owner) in graph.connections.iter().map(|c| (&c.path, TURN)) {
            for w in path.windows(2) {
                let (a, b) = (flat(w[0].min(w[1])) - ROOM, flat(w[0].max(w[1])) + ROOM);
                if meets(a, b) {
                    boxes.push((pieces.len() as u32, a, b));
                    pieces.push((w[0], w[1], ROOM, owner));
                }
            }
        }
        let mut nodes = Vec::new();
        for (id, node) in graph.nodes.iter().enumerate() {
            let (a, b) = node
                .outline
                .iter()
                .fold((DVec2::INFINITY, DVec2::NEG_INFINITY), |(lo, hi), &p| {
                    (lo.min(p), hi.max(p))
                });
            if !node.outline.is_empty() && meets(a, b) {
                boxes.push(((pieces.len() + nodes.len()) as u32, a, b));
                nodes.push(id as NodeId);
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::grid_city;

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
