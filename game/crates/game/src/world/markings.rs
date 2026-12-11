//! Pavement markings in US practice, drawn along the lanes themselves: a
//! double yellow line between opposing directions, broken white lines
//! between lanes going the same way, solid white beside parking and bike
//! lanes, edge lines on freeways, and white stop lines and crosswalks at
//! controlled intersections, kept inside the intersection outline.

use super::shape::{band, length, right_of};
use super::{roads, Geometry};
use bevy::{
    math::{DVec2, DVec3},
    prelude::*,
};
use pitstop_map::graph::{Control, Lane, LaneId, LaneKind, NodeId, RoadClass, RoadGraph, SegId};

const LIFT: f64 = roads::LIFT + 0.01;
const LINE: f64 = 0.12;
/// Broken lines: 10 ft dashes with 30 ft gaps.
const DASH: f64 = 3.0;
const GAP: f64 = 9.0;
/// Between the two lines of a double line.
const DOUBLE_GAP: f64 = 0.1;
/// Space between the directions' inner lanes narrower than this is one
/// boundary; up to the second value it is a shared left-turn lane.
const SHARED_LANE: (f64, f64) = (1.5, 4.8);
const STOP_LINE: f64 = 0.45;
/// Crosswalk bars run along the road, this far past where the lanes stop.
const CROSSWALK: (f64, f64) = (0.6, 3.6);
const BAR: f64 = 0.6;

const WHITE: Color = Color::srgb(0.92, 0.92, 0.9);
const YELLOW: Color = Color::srgb(0.95, 0.7, 0.12);

pub fn build(geometry: &mut Geometry, graph: &RoadGraph, segments: &[SegId]) {
    for &id in segments {
        let segment = &graph.segments[id as usize];
        let line = &segment.centerline;
        // Each direction's lanes from left to right as its drivers see them;
        // the lists themselves are not in that order.
        let order = |ids: &[LaneId], sign: f64| {
            let mut lanes: Vec<(&Lane, f64)> = ids
                .iter()
                .map(|&l| &graph.lanes[l as usize])
                .map(|l| (l, sign * side(line, at(&l.path, length(&l.path) / 2.0))))
                .collect();
            lanes.sort_by(|a, b| a.1.total_cmp(&b.1));
            lanes
        };
        let (fwd, back) = (
            order(&segment.lanes_fwd, 1.0),
            order(&segment.lanes_back, -1.0),
        );
        for lanes in [&fwd, &back] {
            for pair in lanes.windows(2) {
                let ((a, x), (b, y)) = (pair[0], pair[1]);
                // Only lanes side by side; a gap between them is no lane's.
                if (y - x - f64::from(a.width + b.width) / 2.0).abs() > 0.5 {
                    continue;
                }
                let edge = f64::from(a.width) / 2.0;
                if a.kind == LaneKind::Drive && b.kind == LaneKind::Drive {
                    dashed(geometry, &a.path, edge, WHITE);
                } else {
                    solid(geometry, &a.path, edge, WHITE);
                }
            }
        }
        if let (Some(&(f, _)), Some(&(b, _))) = (fwd.first(), back.first()) {
            center(geometry, f, b);
        }
        if matches!(segment.class, RoadClass::Motorway | RoadClass::Ramp) {
            for lanes in [&fwd, &back] {
                if let Some(&(last, _)) = lanes.last() {
                    solid(geometry, &last.path, f64::from(last.width) / 2.0, WHITE);
                }
            }
            if back.is_empty() {
                if let Some(&(first, _)) = fwd.first() {
                    solid(geometry, &first.path, -f64::from(first.width) / 2.0, YELLOW);
                }
            }
        }
        for (node, arriving) in [(segment.to, &fwd), (segment.from, &back)] {
            if matches!(
                graph.nodes[node as usize].control,
                Control::Stop | Control::AllWayStop | Control::Signal(_)
            ) {
                stop(geometry, arriving.iter().map(|&(l, _)| l));
                crosswalk(geometry, graph, id, node);
            }
        }
    }
}

/// The line between the two directions, from their inner lanes: a double
/// yellow line where they meet, else solid yellow beside each, with the
/// broken inner line of a shared left-turn lane when there is room for one.
fn center(geometry: &mut Geometry, f: &Lane, b: &Lane) {
    let p = at(&f.path, length(&f.path) / 2.0);
    let apart = distance(&b.path, p) - f64::from(f.width + b.width) / 2.0;
    let edge = -f64::from(f.width) / 2.0;
    if apart < SHARED_LANE.0 {
        let middle = edge - apart.max(0.0) / 2.0;
        for side in [-1.0, 1.0] {
            solid(
                geometry,
                &f.path,
                middle + side * (LINE + DOUBLE_GAP) / 2.0,
                YELLOW,
            );
        }
        return;
    }
    for lane in [f, b] {
        let edge = -f64::from(lane.width) / 2.0 - LINE / 2.0;
        solid(geometry, &lane.path, edge, YELLOW);
        if apart <= SHARED_LANE.1 {
            dashed(geometry, &lane.path, edge - LINE - DOUBLE_GAP, YELLOW);
        }
    }
}

/// Stop lines across the drive and bike lanes ending at a node.
fn stop<'a>(geometry: &mut Geometry, arriving: impl Iterator<Item = &'a Lane>) {
    for lane in arriving.filter(|l| l.kind != LaneKind::Parking) {
        let len = length(&lane.path);
        band(
            geometry,
            &lane.path,
            len - STOP_LINE,
            len,
            0.0,
            f64::from(lane.width),
            LIFT,
            WHITE,
        );
    }
}

/// A continental crosswalk curb to curb, just inside the intersection past
/// where the lanes stop, each bar cut where it leaves the outline.
fn crosswalk(geometry: &mut Geometry, graph: &RoadGraph, id: SegId, node: NodeId) {
    let segment = &graph.segments[id as usize];
    let line = &segment.centerline;
    let (end, before) = if segment.to == node {
        (line[line.len() - 1], line[line.len() - 2])
    } else {
        (line[0], line[1])
    };
    // Straight on into the intersection, level with its pavement.
    let y = graph.nodes[node as usize].pos.y;
    let into = (end - before).with_y(0.0).normalize_or_zero();
    let path = [end.with_y(y), (end + into).with_y(y)];
    let right = right_of(path[0], path[1]);
    let outline = roads::outline(graph, node);
    let flat = |p: DVec3| DVec2::new(p.x, p.z);
    let bars = (f64::from(segment.width) / (2.0 * BAR)).floor();
    for k in 0..bars as i32 {
        let offset = (f64::from(k) - (bars - 1.0) / 2.0) * 2.0 * BAR;
        let from = flat(end + right * offset);
        // Within the near half, clear of the crosswalk across the way.
        let reach = (exit(&outline, from, flat(into), f64::INFINITY) / 2.0 - 0.3).min(CROSSWALK.1);
        if reach > CROSSWALK.0 + BAR {
            band(
                geometry,
                &path,
                CROSSWALK.0,
                reach,
                offset,
                BAR,
                LIFT,
                WHITE,
            );
        }
    }
}

/// How far from `from` along `dir` the ray first leaves `outline`, or
/// `limit` when it does not within that distance.
fn exit(outline: &[DVec2], from: DVec2, dir: DVec2, limit: f64) -> f64 {
    let n = outline.len();
    let mut nearest = limit;
    for k in 0..n {
        let (a, b) = (outline[k], outline[(k + 1) % n]);
        let edge = b - a;
        let denom = dir.perp_dot(edge);
        if denom.abs() < 1e-9 {
            continue;
        }
        let t = (a - from).perp_dot(edge) / denom;
        let u = (a - from).perp_dot(dir) / denom;
        // Past the mouth the ray starts on, within the edge.
        if t > 0.05 && (0.0..=1.0).contains(&u) {
            nearest = nearest.min(t);
        }
    }
    nearest
}

fn solid(geometry: &mut Geometry, line: &[DVec3], offset: f64, color: Color) {
    band(geometry, line, 0.0, length(line), offset, LINE, LIFT, color);
}

/// A broken line whose rhythm follows the world position along the road,
/// so the pieces a road is split into keep one pattern.
fn dashed(geometry: &mut Geometry, line: &[DVec3], offset: f64, color: Color) {
    let len = length(line);
    let dir = (line[line.len() - 1] - line[0])
        .with_y(0.0)
        .normalize_or_zero();
    let period = DASH + GAP;
    let mut s = -line[0].dot(dir).rem_euclid(period);
    while s < len {
        band(
            geometry,
            line,
            s.max(0.0),
            (s + DASH).min(len),
            offset,
            LINE,
            LIFT,
            color,
        );
        s += period;
    }
}

/// The point at arc length `s` along `line`.
fn at(line: &[DVec3], s: f64) -> DVec3 {
    let mut left = s;
    for w in line.windows(2) {
        let len = (w[1] - w[0]).with_y(0.0).length();
        if left <= len {
            return w[0].lerp(w[1], left / len.max(1e-9));
        }
        left -= len;
    }
    line[line.len() - 1]
}

/// How far `p` lies right of the nearest piece of `line`; negative to its left.
fn side(line: &[DVec3], p: DVec3) -> f64 {
    let nearest = line
        .windows(2)
        .min_by(|a, b| distance(a, p).total_cmp(&distance(b, p)))
        .expect("a line has a piece");
    (p - nearest[0])
        .with_y(0.0)
        .dot(right_of(nearest[0], nearest[1]))
}

/// Horizontal distance from `p` to the nearest point of `line`.
fn distance(line: &[DVec3], p: DVec3) -> f64 {
    let flat = |q: DVec3| DVec2::new(q.x, q.z);
    line.windows(2)
        .map(|w| {
            let (a, b, p) = (flat(w[0]), flat(w[1]), flat(p));
            let d = b - a;
            let t = ((p - a).dot(d) / d.length_squared().max(1e-9)).clamp(0.0, 1.0);
            p.distance(a + d * t)
        })
        .fold(f64::INFINITY, f64::min)
}

#[cfg(test)]
mod tests {
    use super::*;
    use pitstop_map::fixtures::grid_city;
    use pitstop_map::graph::{Node, Segment};
    use std::collections::BTreeMap;

    /// A one-way road 60 m long running north along x = 0: parking, two
    /// drive lanes and parking from left to right, listed drive lanes first
    /// as the map lists them.
    fn one_way() -> RoadGraph {
        let line = |x: f64| vec![DVec3::new(x, 0.0, 0.0), DVec3::new(x, 0.0, -60.0)];
        let lane = |x: f64, kind, width: f32, index| Lane {
            segment: 0,
            forward: true,
            index,
            kind,
            width,
            path: line(x),
            length: 60.0,
            outgoing: Vec::new(),
        };
        let node = |z: f64| Node {
            pos: DVec3::new(0.0, 0.0, z),
            control: Control::None,
            outline: Vec::new(),
            segments: vec![0],
        };
        RoadGraph {
            nodes: vec![node(0.0), node(-60.0)],
            segments: vec![Segment {
                from: 0,
                to: 1,
                name: "North 1st Street".into(),
                class: RoadClass::Arterial,
                speed_limit: 11.0,
                oneway: true,
                centerline: line(0.0),
                width: 11.4,
                lanes_fwd: vec![0, 1, 2, 3],
                lanes_back: Vec::new(),
                bridge: false,
                way_id: 0,
            }],
            lanes: vec![
                lane(-1.65, LaneKind::Drive, 3.3, 0),
                lane(1.65, LaneKind::Drive, 3.3, 1),
                lane(-4.5, LaneKind::Parking, 2.4, 2),
                lane(4.5, LaneKind::Parking, 2.4, 3),
            ],
            connections: Vec::new(),
            signals: Vec::new(),
        }
    }

    /// The painted lines of a road running along z: each line's middle in
    /// x, in centimeters, and the meters of road it covers.
    fn lines(g: &Geometry) -> BTreeMap<i64, f64> {
        let mut lines = BTreeMap::new();
        for quad in g.indices.chunks(6) {
            let p = |k: usize| Vec3::from(g.positions[quad[k] as usize]);
            let middle = ((p(0).x + p(1).x) / 2.0 * 100.0).round() as i64;
            *lines.entry(middle).or_default() += f64::from((p(0).z - p(2).z).abs());
        }
        lines
    }

    #[test]
    fn lanes_are_lined_where_they_meet_whatever_order_the_map_lists_them() {
        let mut g = Geometry::new(DVec3::ZERO);
        build(&mut g, &one_way(), &[0]);
        let lines = lines(&g);
        assert_eq!(lines.keys().copied().collect::<Vec<_>>(), [-330, 0, 330]);
        // Solid beside the parking, broken between the two drive lanes.
        assert!((lines[&-330] - 60.0).abs() < 0.1 && (lines[&330] - 60.0).abs() < 0.1);
        assert!(lines[&0] > 10.0 && lines[&0] < 20.0, "{}", lines[&0]);
    }

    #[test]
    fn broken_lines_keep_their_rhythm_across_pieces_of_a_road() {
        let at = |z: f64| DVec3::new(5.0, 0.0, z);
        let ends = |pieces: &[[f64; 2]]| {
            let mut g = Geometry::new(DVec3::ZERO);
            for &[a, b] in pieces {
                dashed(&mut g, &[at(a), at(b)], 0.0, WHITE);
            }
            let mut ends: Vec<i64> = g
                .positions
                .iter()
                .map(|p| (p[2] * 100.0).round() as i64)
                .filter(|&z| z != -2_500)
                .collect();
            ends.sort();
            ends.dedup();
            ends
        };
        // Split mid-dash, the next piece finishes the dash.
        assert_eq!(ends(&[[0.0, -61.0]]), ends(&[[0.0, -25.0], [-25.0, -61.0]]));
    }

    #[test]
    fn crosswalks_stay_inside_the_intersection() {
        let graph = grid_city(2);
        let all: Vec<SegId> = (0..graph.segments.len() as SegId).collect();
        let mut g = Geometry::new(DVec3::ZERO);
        build(&mut g, &graph, &all);
        let boxes: Vec<(DVec2, DVec2)> = (0..graph.nodes.len() as NodeId)
            .map(|id| {
                let outline = roads::outline(&graph, id);
                outline
                    .iter()
                    .fold((DVec2::INFINITY, DVec2::NEG_INFINITY), |(lo, hi), &p| {
                        (lo.min(p), hi.max(p))
                    })
            })
            .collect();
        let mut bars = 0;
        for quad in g.indices.chunks(6) {
            let corners: Vec<DVec2> = quad
                .iter()
                .map(|&k| g.positions[k as usize])
                .map(|p| DVec2::new(f64::from(p[0]), f64::from(p[2])))
                .collect();
            for &(lo, hi) in &boxes {
                let within = |p: &DVec2| p.cmpge(lo - 1e-3).all() && p.cmple(hi + 1e-3).all();
                let inner = |p: &DVec2| p.cmpgt(lo + 1e-3).all() && p.cmplt(hi - 1e-3).all();
                if corners.iter().any(inner) {
                    assert!(corners.iter().all(within), "a mark leaves {lo}..{hi}");
                    bars += 1;
                }
            }
        }
        assert!(bars > 0, "no crosswalks drawn");
    }
}
