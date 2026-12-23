//! Pavement markings in US practice, drawn along the lanes themselves: a
//! double yellow line between opposing directions, broken white lines
//! between lanes going the same way, solid white beside parking and bike
//! lanes, edge lines on freeways, a wide solid line and BUS ONLY beside bus
//! lanes, and at signals and stop signs a stop line where the lanes end
//! and a crosswalk beyond it, outside the intersection.

pub(super) mod freeway;

use super::shape::{band, length, right_of};
use super::{roads, Geometry};
use bevy::{
    math::{DVec2, DVec3},
    prelude::*,
};
use pitstop_map::graph::{Control, Lane, LaneId, LaneKind, NodeId, RoadGraph, SegId, Segment};
use pitstop_map::ground::Patch;
use pitstop_map::street::{CROSSWALK, STOP_GAP};

const LIFT: f64 = roads::LIFT + 0.01;
const LINE: f64 = 0.12;
/// A bus lane's solid line, 8 in.
const WIDE_LINE: f64 = 0.2;
/// Broken lines: 10 ft dashes with 30 ft gaps.
const BROKEN: Dashes = Dashes {
    on: 3.0,
    off: 9.0,
    width: LINE,
};
/// Between the two lines of a double line.
const DOUBLE_GAP: f64 = 0.1;
/// Space between the directions' inner lanes narrower than this is one
/// boundary; up to the second value it is a shared left-turn lane.
const SHARED_LANE: (f64, f64) = (1.5, 4.8);
/// Stop lines are 24 in deep, so a driver sees them from the seat.
const STOP_LINE: f64 = 0.6;
/// Crosswalk bars run along the road, this wide with as much between them.
const BAR: f64 = 0.6;
/// Room on a street at least as wide as this that no lane of a direction
/// uses is a bus lane.
const BUS_LANE: f64 = 2.5;
/// Word markings: 8 ft letters stretched along the road, lines of words
/// this far apart, at most this wide per unit of cap height, in strokes
/// this wide in cap heights, stretched with the letter, so bars across the
/// road stay as bold to a driver as strokes along it; and repeated this
/// often along a block.
const LETTER_HEIGHT: f64 = 2.4;
const LETTER_GAP: f64 = 1.5;
const LETTER_ACROSS: f64 = 0.75;
const STROKE: f64 = 0.17;
const LEGEND_EVERY: f64 = 90.0;

/// The paint as laid; the ground shader wears and dirties it.
const WHITE: Color = Color::srgb(0.86, 0.86, 0.83);
const YELLOW: Color = Color::srgb(0.9, 0.64, 0.12);

pub fn build(geometry: &mut Geometry, graph: &RoadGraph, segments: &[SegId], nodes: &[NodeId]) {
    for &id in nodes {
        let patch = Patch::new(graph, id);
        freeway::through(geometry, graph, id, |p| patch.height(p));
    }
    for &id in segments {
        let segment = &graph.segments[id as usize];
        let line = &segment.centerline;
        let (fwd, back) = (
            ordered(graph, line, &segment.lanes_fwd, 1.0),
            ordered(graph, line, &segment.lanes_back, -1.0),
        );
        let freeway = freeway::is_freeway(segment);
        if freeway {
            freeway::along(geometry, graph, id);
        }
        for lanes in [&fwd, &back].into_iter().filter(|_| !freeway) {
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
        let half = f64::from(segment.width) / 2.0;
        let mut buses = Vec::new();
        // The room beside a freeway's lanes is its shoulders.
        if !freeway {
            for lanes in [&fwd, &back] {
                buses.extend(bus_lanes(lanes, half, back.is_empty()));
            }
        }
        for &(lane, offset, width) in &buses {
            bus(geometry, lane, offset, width);
        }
        for (node, arriving) in [(segment.to, &fwd), (segment.from, &back)] {
            let control = graph.nodes[node as usize].control;
            let stops = |l: &&Lane| {
                l.kind != LaneKind::Parking
                    && (matches!(control, Control::Signal(_))
                        || l.outgoing
                            .iter()
                            .any(|&c| graph.connections[c as usize].stop))
            };
            let lines: Vec<&Lane> = arriving.iter().map(|&(l, _)| l).filter(stops).collect();
            let bays = buses.iter().filter(|b| arriving.iter().any(|a| a.0 == b.0));
            stop(geometry, &lines, bays);
            // Every leg of a signal or all-way stop has a crosswalk, and a
            // leg with a stop sign, where its lanes stop short of it.
            let crossed =
                matches!(control, Control::Signal(_) | Control::AllWayStop) || !lines.is_empty();
            let (end, into) = mouth(segment, node);
            let short = |l: &&(&Lane, f64)| {
                let path = &l.0.path;
                l.0.kind != LaneKind::Parking
                    && (end - path[path.len() - 1]).dot(into) < CROSSWALK + STOP_GAP / 2.0
            };
            if crossed && !arriving.iter().any(|l| short(&l)) {
                crosswalk(geometry, segment, end, into);
            }
        }
    }
}

/// One direction's lanes from left to right as its drivers see them, each
/// with how far right of the centerline `line` it lies; the map does not list
/// them in that order. `sign` is -1 for the lanes that run against the line.
fn ordered<'a>(
    graph: &'a RoadGraph,
    line: &[DVec3],
    ids: &[LaneId],
    sign: f64,
) -> Vec<(&'a Lane, f64)> {
    let mut lanes: Vec<(&Lane, f64)> = ids
        .iter()
        .map(|&l| &graph.lanes[l as usize])
        .map(|l| (l, sign * side(line, at(&l.path, length(&l.path) / 2.0))))
        .collect();
    lanes.sort_by(|a, b| a.1.total_cmp(&b.1));
    lanes
}

/// Where `segment` meets `node`, and the level way into the node there.
fn mouth(segment: &Segment, node: NodeId) -> (DVec3, DVec3) {
    let line = &segment.centerline;
    let (end, before) = if segment.to == node {
        (line[line.len() - 1], line[line.len() - 2])
    } else {
        (line[0], line[1])
    };
    (end, (end - before).with_y(0.0).normalize_or_zero())
}

/// A direction's bus lanes: room the width of a lane between its lanes or
/// at its curb that no lane uses, as the lane beside it, how far right of
/// that lane's middle the bus lane's middle is, and its width. `lanes` run
/// left to right with how far right of the centerline each lies, and the
/// road reaches `half` either side; a one-way road's left curb counts too.
fn bus_lanes<'a>(lanes: &[(&'a Lane, f64)], half: f64, oneway: bool) -> Vec<(&'a Lane, f64, f64)> {
    let edge = |&(l, x): &(&Lane, f64), side: f64| x + side * f64::from(l.width) / 2.0;
    let mut out = Vec::new();
    let room =
        |from: f64, to: f64| (to - from >= BUS_LANE).then_some(((from + to) / 2.0, to - from));
    if let (Some(first), Some(last)) = (lanes.first(), lanes.last()) {
        if let Some((mid, w)) = room(edge(last, 1.0), half) {
            out.push((last.0, mid - last.1, w));
        }
        if let Some((mid, w)) = room(-half, edge(first, -1.0)).filter(|_| oneway) {
            out.push((first.0, mid - first.1, w));
        }
    }
    for pair in lanes.windows(2) {
        if let Some((mid, w)) = room(edge(&pair[0], 1.0), edge(&pair[1], -1.0)) {
            out.push((pair[0].0, mid - pair[0].1, w));
        }
    }
    out
}

/// A bus lane beside `lane`, its middle `offset` to the lane's right: a wide
/// solid line between them, and BUS ONLY on it after each intersection and
/// every block's length on.
fn bus(geometry: &mut Geometry, lane: &Lane, offset: f64, width: f64) {
    let path = &lane.path;
    let len = length(path);
    let side = offset.signum();
    band(
        geometry,
        path,
        0.0,
        len,
        side * f64::from(lane.width) / 2.0,
        WIDE_LINE,
        LIFT,
        WHITE,
    );
    let words = 2.0 * LETTER_HEIGHT + LETTER_GAP;
    let mut s = CROSSWALK + 4.0;
    while s + words < len - CROSSWALK - STOP_GAP {
        // Read from the nearest word: BUS, then ONLY beyond it.
        word(geometry, path, s, offset, width, "BUS");
        word(
            geometry,
            path,
            s + LETTER_HEIGHT + LETTER_GAP,
            offset,
            width,
            "ONLY",
        );
        s += LEGEND_EVERY;
    }
}

/// `text` on the pavement along `path`, starting `s` meters along it and
/// centered `offset` to its right, in letters stretched along the road so a
/// driver reads them, fit within `width`.
fn word(geometry: &mut Geometry, path: &[DVec3], s: f64, offset: f64, width: f64, text: &str) {
    use crate::street_names::signs::{advance, strokes};
    let wide: f32 = text.chars().map(advance).sum();
    let across = (LETTER_ACROSS).min((width - 0.6) / f64::from(wide));
    // From the letters' own space, in cap heights across and along, to the
    // road.
    let at =
        |g: DVec2| ground(path, s + g.y * LETTER_HEIGHT, offset + g.x * across) + DVec3::Y * LIFT;
    let mut x = -f64::from(wide) / 2.0;
    for c in text.chars() {
        let (glyph, lines) = strokes(c);
        let left = x + f64::from(advance(c) - glyph) / 2.0;
        for line in lines {
            for w in line.windows(2) {
                let [a, b] =
                    [w[0], w[1]].map(|p| DVec2::new(left + f64::from(p.x), f64::from(p.y)));
                // Squared off half a stroke past each end, so joints close.
                let d = (b - a).normalize_or_zero() * STROKE / 2.0;
                let n = d.perp();
                let corners = [a - d - n, b + d - n, b + d + n, a - d + n].map(at);
                let first = geometry.vertex_count();
                for p in corners {
                    geometry.vertex(p, Vec3::Y, Vec2::ZERO, WHITE);
                }
                let up = (corners[1] - corners[0]).cross(corners[2] - corners[0]).y > 0.0;
                let order = if up { [0, 1, 2, 3] } else { [3, 2, 1, 0] };
                geometry.quad(order.map(|k| first + k));
            }
        }
        x += f64::from(advance(c));
    }
}

/// The point `s` meters along `path` and `x` to its right.
fn ground(path: &[DVec3], s: f64, x: f64) -> DVec3 {
    let p = at(path, s);
    let ahead = at(path, s + 0.5) - at(path, s - 0.5);
    p + DVec3::new(-ahead.z, 0.0, ahead.x).normalize_or_zero() * x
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

/// Stop lines across the lanes that stop at a node, where they end, and
/// across the bus lanes beside them.
fn stop<'a>(
    geometry: &mut Geometry,
    lanes: &[&Lane],
    bays: impl Iterator<Item = &'a (&'a Lane, f64, f64)>,
) {
    let line = |geometry: &mut Geometry, lane: &Lane, offset: f64, width: f64| {
        let len = length(&lane.path);
        band(
            geometry,
            &lane.path,
            len - STOP_LINE,
            len,
            offset,
            width,
            LIFT,
            WHITE,
        );
    };
    for lane in lanes {
        line(geometry, lane, 0.0, f64::from(lane.width));
    }
    for &(lane, offset, width) in bays {
        if lanes.iter().any(|l| std::ptr::eq(*l, lane)) {
            line(geometry, lane, offset, width);
        }
    }
}

/// A continental crosswalk curb to curb across the last `CROSSWALK` meters
/// of `segment` before `end`, where it meets the intersection, `into` it.
fn crosswalk(geometry: &mut Geometry, segment: &Segment, end: DVec3, into: DVec3) {
    let path = [end - into * CROSSWALK, end];
    let bars = (f64::from(segment.width) / (2.0 * BAR)).floor();
    for k in 0..bars as i32 {
        let offset = (f64::from(k) - (bars - 1.0) / 2.0) * 2.0 * BAR;
        band(geometry, &path, 0.0, CROSSWALK, offset, BAR, LIFT, WHITE);
    }
}

fn solid(geometry: &mut Geometry, line: &[DVec3], offset: f64, color: Color) {
    band(geometry, line, 0.0, length(line), offset, LINE, LIFT, color);
}

fn dashed(geometry: &mut Geometry, line: &[DVec3], offset: f64, color: Color) {
    broken(geometry, line, [0.0, length(line)], offset, &BROKEN, color);
}

/// The dashes of a broken line and the gaps between them, m.
struct Dashes {
    on: f64,
    off: f64,
    width: f64,
}

impl Dashes {
    /// Where the dashes start along `line`, without end. Their rhythm follows
    /// the world position along the road, so the pieces a road is split into
    /// keep one pattern.
    fn starts(&self, line: &[DVec3]) -> impl Iterator<Item = f64> {
        let dir = (line[line.len() - 1] - line[0])
            .with_y(0.0)
            .normalize_or_zero();
        let period = self.on + self.off;
        let first = -line[0].dot(dir).rem_euclid(period);
        (0..).map(move |k| first + f64::from(k) * period)
    }
}

/// A broken line along `line` from one arc length to another.
fn broken(
    geometry: &mut Geometry,
    line: &[DVec3],
    [from, to]: [f64; 2],
    offset: f64,
    dashes: &Dashes,
    color: Color,
) {
    for s in dashes.starts(line).take_while(|&s| s < to) {
        let (a, b) = (s.max(from), (s + dashes.on).min(to));
        band(geometry, line, a, b, offset, dashes.width, LIFT, color);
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
    use pitstop_map::graph::{Node, RoadClass, Segment};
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
                route: String::new(),
                exit: String::new(),
                toward: Vec::new(),
                places: Vec::new(),
            }],
            lanes: vec![
                lane(-1.65, LaneKind::Drive, 3.3, 0),
                lane(1.65, LaneKind::Drive, 3.3, 1),
                lane(-4.5, LaneKind::Parking, 2.4, 2),
                lane(4.5, LaneKind::Parking, 2.4, 3),
            ],
            connections: Vec::new(),
            signals: Vec::new(),
            driveways: Vec::new(),
            filed: Default::default(),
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
        build(&mut g, &one_way(), &[0], &[]);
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
    fn stop_lines_then_crosswalks_then_the_intersection() {
        // Every lane into a node stops short of it, as the bake ends them.
        let mut graph = grid_city(2);
        for lane in &mut graph.lanes {
            let (a, b) = (lane.path[0], lane.path[lane.path.len() - 1]);
            let back = (b - a).normalize() * (CROSSWALK + STOP_GAP);
            *lane.path.last_mut().unwrap() = b - back;
        }
        let all: Vec<SegId> = (0..graph.segments.len() as SegId).collect();
        let mut g = Geometry::new(DVec3::ZERO);
        build(&mut g, &graph, &all, &[]);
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
        let (mut bars, mut lines) = (0, 0);
        for quad in g.indices.chunks(6) {
            let corners: Vec<DVec2> = quad
                .iter()
                .map(|&k| g.positions[k as usize])
                .map(|p| DVec2::new(f64::from(p[0]), f64::from(p[2])))
                .collect();
            for &(lo, hi) in &boxes {
                let inner = |p: &DVec2| p.cmpgt(lo + 1e-3).all() && p.cmplt(hi - 1e-3).all();
                assert!(!corners.iter().any(inner), "a mark enters {lo}..{hi}");
            }
            let sides = [
                corners[0].distance(corners[1]),
                corners[1].distance(corners[2]),
            ];
            let near = |a: f64, b: f64| (a - b).abs() < 0.01;
            bars += usize::from(
                sides.iter().any(|&s| near(s, BAR)) && sides.iter().any(|&s| near(s, CROSSWALK)),
            );
            lines += usize::from(sides.iter().any(|&s| near(s, STOP_LINE)));
        }
        assert!(
            bars > 0 && lines > 0,
            "{bars} crosswalk bars, {lines} stop lines"
        );
    }

    #[test]
    fn letters_are_8_ft_long_and_their_bars_as_bold_along_the_road() {
        let path = [DVec3::ZERO, DVec3::new(0.0, 0.0, -60.0)];
        let mut g = Geometry::new(DVec3::ZERO);
        word(&mut g, &path, 10.0, 0.0, 3.3, "E");
        // Running north, so along the road is -z.
        let along = |p: &[f32; 3]| -f64::from(p[2]);
        let (lo, hi) = g
            .positions
            .iter()
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| {
                (lo.min(along(p)), hi.max(along(p)))
            });
        assert!(
            (hi - lo - (1.0 + STROKE) * LETTER_HEIGHT).abs() < 0.01,
            "{lo}..{hi}"
        );
        // Every stroke, the bars across the road too, is at least a stretched
        // stroke long.
        for quad in g.positions.chunks(4) {
            let (a, b) = quad
                .iter()
                .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), p| {
                    (a.min(along(p)), b.max(along(p)))
                });
            assert!(
                b - a > STROKE * LETTER_HEIGHT - 1e-3,
                "a stroke {} long",
                b - a
            );
        }
    }

    #[test]
    fn room_no_lane_uses_beside_a_direction_is_a_bus_lane() {
        let road = one_way();
        let (a, b) = (&road.lanes[0], &road.lanes[1]);
        let lanes = [(a, -1.65), (b, 1.65)];
        // Parking fills a 11.4 m road; on a 13.2 m one the curbs have room.
        assert!(bus_lanes(&lanes, 3.3, true).is_empty());
        let found = bus_lanes(&lanes, 6.6, true);
        assert_eq!(found.len(), 2);
        assert!(std::ptr::eq(found[0].0, b) && (found[0].1 - 3.3).abs() < 1e-6);
        assert!((found[0].2 - 3.3).abs() < 1e-6);
        // A two-way road's middle belongs to both directions.
        assert_eq!(bus_lanes(&lanes, 6.6, false).len(), 1);
    }

    #[test]
    fn a_freeways_shoulders_are_not_bus_lanes() {
        let painted_beside_lanes = |class| {
            let mut road = one_way();
            let segment = &mut road.segments[0];
            segment.class = class;
            segment.lanes_fwd = vec![0, 1];
            segment.width = 2.0 * (3.3 + 3.0);
            let mut g = Geometry::new(DVec3::ZERO);
            build(&mut g, &road, &[0], &[]);
            g.positions.iter().any(|p| p[0].abs() > 3.5)
        };
        assert!(painted_beside_lanes(RoadClass::Arterial));
        assert!(!painted_beside_lanes(RoadClass::Motorway));
        assert!(!painted_beside_lanes(RoadClass::Ramp));
    }
}
