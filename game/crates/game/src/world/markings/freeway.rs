//! The lines of freeways and ramps, as California paints them: 12 ft dashes
//! with 36 ft gaps and a reflective marker in each gap; short wide dashes
//! beside a lane that is about to leave, solid just before it does; and edge
//! lines, yellow on the left.

use super::super::shape::{band, length, right_of};
use super::{at, broken, ordered, side, Dashes, LIFT, WHITE, YELLOW};
use crate::world::Geometry;
use bevy::math::DVec3;
use bevy::prelude::*;
use pitstop_map::graph::{Control, Lane, NodeId, RoadClass, RoadGraph, SegId, Segment};

const LANE: Dashes = Dashes {
    on: 3.66,
    off: 10.97,
    width: LINE,
};
/// Beside a lane that leaves, from `WARNED` meters before to `CLOSED`.
const LEAVING: Dashes = Dashes {
    on: 0.91,
    off: 2.74,
    width: WIDE,
};
const WARNED: f64 = 400.0;
const CLOSED: f64 = 60.0;
const LINE: f64 = 0.15;
const WIDE: f64 = 0.2;
/// A lane carries on in the one that starts at most this far to its side.
const ALIGNED: f64 = 1.8;
/// A reflective marker's side and height.
const MARKER: (f64, f64) = (0.1, 0.02);

pub fn is_freeway(segment: &Segment) -> bool {
    matches!(segment.class, RoadClass::Motorway | RoadClass::Ramp)
}

/// Whether `node` only joins pieces of freeway, so its lines run through it.
fn joins(graph: &RoadGraph, node: NodeId) -> bool {
    let node = &graph.nodes[node as usize];
    let freeway = |&s: &SegId| is_freeway(&graph.segments[s as usize]);
    node.control == Control::None && node.segments.iter().all(freeway)
}

fn lanes(graph: &RoadGraph, id: SegId) -> Vec<(&Lane, f64)> {
    let segment = &graph.segments[id as usize];
    ordered(graph, &segment.centerline, &segment.lanes_fwd, 1.0)
}

/// The lanes `lane` leads to at its end.
fn onward<'a>(graph: &'a RoadGraph, lane: &'a Lane) -> impl Iterator<Item = &'a Lane> {
    lane.outgoing
        .iter()
        .map(|&c| &graph.lanes[graph.connections[c as usize].to as usize])
}

/// The lane straight ahead of `lane` past the joint at its end.
fn ahead<'a>(graph: &'a RoadGraph, lane: &'a Lane) -> Option<&'a Lane> {
    if !joins(graph, graph.segments[lane.segment as usize].to) {
        return None;
    }
    let off = |next: &Lane| side(&lane.path[lane.path.len() - 2..], next.path[0]).abs();
    onward(graph, lane)
        .min_by(|a, b| off(a).total_cmp(&off(b)))
        .filter(|next| off(next) < ALIGNED)
}

/// Meters from the start of neighbors `a` and `b` to where they lead to
/// different roads, looked for as far past their end as a driver is warned.
fn parting<'a>(graph: &'a RoadGraph, mut a: &'a Lane, mut b: &'a Lane) -> f64 {
    let (mut run, far) = (0.0, length(&a.path) + WARNED);
    while run < far {
        run += length(&a.path);
        let (Some(x), Some(y)) = (ahead(graph, a), ahead(graph, b)) else {
            break;
        };
        if x.segment != y.segment {
            return run;
        }
        run += (x.path[0] - a.path[a.path.len() - 1]).length();
        (a, b) = (x, y);
    }
    f64::INFINITY
}

/// The line between two lanes along `line`, `offset` to its right, whose
/// lanes part `parting` meters from its start.
fn between(geometry: &mut Geometry, line: &[DVec3], offset: f64, parting: f64) {
    let len = length(line);
    let warned = (parting - WARNED).clamp(0.0, len);
    let closed = (parting - CLOSED).clamp(0.0, len);
    broken(geometry, line, [0.0, warned], offset, &LANE, WHITE);
    markers(geometry, line, warned, offset);
    broken(geometry, line, [warned, closed], offset, &LEAVING, WHITE);
    band(geometry, line, closed, len, offset, WIDE, LIFT, WHITE);
}

/// A reflective marker in the middle of each gap of a lane line's first
/// `end` meters: a low wedge that faces traffic from both ways.
fn markers(geometry: &mut Geometry, line: &[DVec3], end: f64, offset: f64) {
    let (half, high) = (MARKER.0 / 2.0, MARKER.1);
    for s in LANE
        .starts(line)
        .map(|s| s + (LANE.on + LANE.off + LANE.on) / 2.0)
    {
        if s > end {
            break;
        }
        let along = (at(line, s + 0.5) - at(line, s - 0.5)).normalize_or_zero();
        let right = right_of(DVec3::ZERO, along) * half;
        let p = at(line, s) + right / half * offset + DVec3::Y * LIFT;
        let ridge = p + DVec3::Y * high;
        for way in [along * half, -along * half] {
            let normal = (way / half * high + DVec3::Y * half).normalize().as_vec3();
            let across = if way.dot(along) > 0.0 { right } else { -right };
            let corners = [
                ridge - across,
                ridge + across,
                p + way + across,
                p + way - across,
            ];
            let [a, b, c, d] = corners.map(|q| geometry.vertex(q, normal, Vec2::ZERO, WHITE));
            geometry.quad([d, c, b, a]);
        }
    }
}

/// The lines along one piece of freeway or ramp.
pub fn along(geometry: &mut Geometry, graph: &RoadGraph, id: SegId) {
    let lanes = lanes(graph, id);
    for pair in lanes.windows(2) {
        let (a, b) = (pair[0].0, pair[1].0);
        let offset = f64::from(a.width) / 2.0;
        between(geometry, &a.path, offset, parting(graph, a, b));
    }
    for (end, side, color) in [(lanes.first(), -1.0, YELLOW), (lanes.last(), 1.0, WHITE)] {
        if let Some(&(lane, _)) = end {
            let offset = side * f64::from(lane.width) / 2.0;
            let len = length(&lane.path);
            band(geometry, &lane.path, 0.0, len, offset, LINE, LIFT, color);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pitstop_map::graph::{Connection, LaneId, LaneKind, Node, Turn};

    /// Two lanes running 500 m north that part past a 10 m joint: the left
    /// one stays on the freeway, the right one leaves on a ramp.
    fn exit() -> RoadGraph {
        let lane = |segment, x: [f64; 2], z: [f64; 2], outgoing| Lane {
            segment,
            forward: true,
            index: 0,
            kind: LaneKind::Drive,
            width: 3.6,
            path: vec![DVec3::new(x[0], 0.0, z[0]), DVec3::new(x[1], 0.0, z[1])],
            length: 0.0,
            outgoing,
        };
        let segment = |from, class, lanes: &[LaneId], line: &Lane, off: f64, width| Segment {
            from,
            to: from + 1,
            name: String::new(),
            class,
            speed_limit: 29.0,
            oneway: true,
            centerline: line.path.iter().map(|p| *p + DVec3::X * off).collect(),
            width,
            lanes_fwd: lanes.to_vec(),
            lanes_back: Vec::new(),
            bridge: false,
            way_id: 0,
        };
        let lanes = vec![
            lane(0, [-1.8, -1.8], [0.0, -500.0], vec![0]),
            lane(0, [1.8, 1.8], [0.0, -500.0], vec![1]),
            lane(1, [-1.8, -1.8], [-510.0, -710.0], Vec::new()),
            lane(2, [1.8, 21.8], [-510.0, -710.0], Vec::new()),
        ];
        let turn = |k: usize| Connection {
            from: k as u32,
            to: k as u32 + 2,
            node: 1,
            turn: Turn::Straight,
            path: vec![lanes[k].path[1], lanes[k + 2].path[0]],
            length: 10.0,
            yields_to: Vec::new(),
            stop: false,
        };
        let node = |z, segments: &[SegId]| Node {
            pos: DVec3::new(0.0, 0.0, z),
            control: Control::None,
            outline: Vec::new(),
            segments: segments.to_vec(),
        };
        RoadGraph {
            nodes: vec![
                node(0.0, &[0]),
                node(-505.0, &[0, 1, 2]),
                node(-710.0, &[1, 2]),
            ],
            segments: vec![
                segment(0, RoadClass::Motorway, &[0, 1], &lanes[0], 1.8, 13.2),
                segment(1, RoadClass::Motorway, &[2], &lanes[2], 0.0, 9.6),
                segment(1, RoadClass::Ramp, &[3], &lanes[3], 0.0, 7.2),
            ],
            connections: vec![turn(0), turn(1)],
            lanes,
            signals: Vec::new(),
            driveways: Vec::new(),
        }
    }

    #[test]
    fn lines_close_before_an_exit() {
        let graph = exit();
        assert_eq!(parting(&graph, &graph.lanes[0], &graph.lanes[1]), 500.0);
        let mut g = Geometry::new(DVec3::ZERO);
        super::super::build(&mut g, &graph, &[0, 1, 2]);
        // Meters painted along the line between the lanes, by 10 m of road.
        let painted = |from: f64| {
            let mut spans: Vec<[f64; 2]> = g
                .indices
                .chunks(3)
                .map(|t| [0, 1, 2].map(|k| g.positions[t[k] as usize]))
                .filter(|t| t.iter().all(|p| p[0].abs() < 0.11))
                .map(|t| t.map(|p| -f64::from(p[2])))
                .map(|z| [z[0].min(z[1]).min(z[2]), z[0].max(z[1]).max(z[2])])
                .collect();
            spans.sort_by(|a, b| a[0].total_cmp(&b[0]));
            let mut done = from;
            let mut sum = 0.0;
            for [a, b] in spans {
                let (a, b) = (a.max(done), b.min(from + 10.0));
                if b > a {
                    (sum, done) = (sum + b - a, b);
                }
            }
            sum
        };
        // Long gaps far off, short dashes nearer, and solid at
        // the end.
        let far: f64 = (0..9).map(|k| painted(f64::from(k) * 10.0)).sum();
        assert!((20.0..27.0).contains(&far), "{far} m of the first 90");
        assert!((200..400)
            .step_by(10)
            .all(|s| (1.5..4.0).contains(&painted(f64::from(s)))));
        assert!((440..500).step_by(10).all(|s| painted(f64::from(s)) > 9.9));
    }
}
