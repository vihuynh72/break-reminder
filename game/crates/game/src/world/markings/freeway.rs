//! The lines of freeways and ramps, as California paints them: 12 ft dashes
//! with 36 ft gaps and a reflective marker in each gap; short wide dashes
//! beside a lane that is about to leave, solid just before it does; edge
//! lines, yellow on the left; and where roads part or join, wide white lines
//! round the gore between them, with chevrons in one that traffic parts at.
//! The lines run on through the joints between pieces of road.

use super::super::shape::{band, length, right_of};
use super::{at, broken, ordered, side, Dashes, LIFT, WHITE, YELLOW};
use crate::world::Geometry;
use bevy::math::{DVec2, DVec3};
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
/// Edge lines closer than this where two roads meet have a gore between them.
const TOUCHING: f64 = 1.0;
/// Meters between the points of a line painted across two pavements.
const STEP: f64 = 4.0;
/// Chevrons: meters between them, their strokes' width, and the narrowest
/// gore that has them.
const CHEVRONS: f64 = 6.0;
const CHEVRON: f64 = 0.3;
const NARROW: f64 = 1.2;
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

/// The lane that carries `lane` on past the joint at its end.
fn ahead<'a>(graph: &'a RoadGraph, lane: &'a Lane) -> Option<&'a Lane> {
    if !joins(graph, graph.segments[lane.segment as usize].to) {
        return None;
    }
    let way = |a: DVec3, b: DVec3| (b - a).with_y(0.0).normalize_or_zero();
    let [.., before, end] = lane.path[..] else {
        return None;
    };
    // Round a bend it starts halfway between the ways the two lanes head.
    let off = |next: &Lane| {
        let there = way(before, end) + way(next.path[0], next.path[1]);
        side(&[end, end + there], next.path[0]).abs()
    };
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

/// One edge of a lane: `-1` its left, `1` its right.
#[derive(Clone, Copy)]
struct Edge<'a> {
    lane: &'a Lane,
    side: f64,
    /// The pavement past it.
    shoulder: f64,
}

impl Edge<'_> {
    fn offset(&self) -> f64 {
        self.side * f64::from(self.lane.width) / 2.0
    }

    /// The point `s` meters along it.
    fn at(&self, s: f64) -> DVec3 {
        super::ground(&self.lane.path, s, self.offset())
    }

    /// How far past this edge `p` lies.
    fn past(&self, p: DVec3) -> f64 {
        side(&self.lane.path, p) * self.side - f64::from(self.lane.width) / 2.0
    }
}

/// The outer edges of a road's lanes, left then right.
fn edges(graph: &RoadGraph, id: SegId) -> Option<[Edge<'_>; 2]> {
    let half = f64::from(graph.segments[id as usize].width) / 2.0;
    let lanes = lanes(graph, id);
    let (first, last) = (lanes.first()?, lanes.last()?);
    Some([(first, -1.0), (last, 1.0)].map(|(&(lane, x), side)| Edge {
        lane,
        side,
        shoulder: half - side * x - f64::from(lane.width) / 2.0,
    }))
}

/// The gore between `edge` and the road beside it at the start (or end) of
/// its own: how far along the edge it begins, past any of it in the other
/// road's lanes, and points along the edge from there to where the pavements
/// part, on the higher of the two, each with the point across from it.
fn gore(graph: &RoadGraph, edge: Edge, start: bool) -> (f64, Vec<(DVec3, DVec3)>) {
    let segment = &graph.segments[edge.lane.segment as usize];
    let len = length(&edge.lane.path);
    let from = |d: f64| if start { d } else { len - d };
    let node = if start { segment.from } else { segment.to };
    let beside = graph.nodes[node as usize]
        .segments
        .iter()
        .filter(|&&s| s != edge.lane.segment)
        .filter(|&&s| {
            let other = &graph.segments[s as usize];
            is_freeway(other) && node == if start { other.from } else { other.to }
        })
        .filter_map(|&s| edges(graph, s))
        .map(|[left, right]| {
            if edge.side < 0.0 {
                [right, left]
            } else {
                [left, right]
            }
        })
        .find(|[near, far]| {
            let p = edge.at(from(0.0));
            near.past(p) < TOUCHING && far.past(p) < 0.0
        });
    let mut points = Vec::new();
    let Some([other, _]) = beside else {
        return (0.0, points);
    };
    let mut d = 0.0;
    while d < len && other.past(edge.at(from(d))) < -WIDE {
        d += 1.0;
    }
    let begins = d.min(len);
    while d < len {
        let p = edge.at(from(d));
        let apart = other.past(p);
        if apart > edge.shoulder + other.shoulder {
            break;
        }
        let right = right_of(edge.at(from(d) - 0.5), edge.at(from(d) + 0.5));
        let q = p + right * edge.side * apart;
        let y = p.y.max(nearest(&other.lane.path, p).y);
        points.push((p.with_y(y), q.with_y(y)));
        d += STEP;
    }
    (begins, points)
}

/// The point of `line` nearest `p`.
fn nearest(line: &[DVec3], p: DVec3) -> DVec3 {
    line.windows(2)
        .map(|w| {
            let d = w[1] - w[0];
            let t = (p - w[0]).with_y(0.0).dot(d) / d.with_y(0.0).length_squared().max(1e-9);
            w[0] + d * t.clamp(0.0, 1.0)
        })
        .min_by(|a, b| {
            let away = |q: &DVec3| (*q - p).with_y(0.0).length();
            away(a).total_cmp(&away(b))
        })
        .expect("a line has a piece")
}

/// The lines along one piece of freeway or ramp.
pub fn along(geometry: &mut Geometry, graph: &RoadGraph, id: SegId) {
    for pair in lanes(graph, id).windows(2) {
        let (a, b) = (pair[0].0, pair[1].0);
        let offset = f64::from(a.width) / 2.0;
        between(geometry, &a.path, offset, parting(graph, a, b));
    }
    for edge in edges(graph, id).into_iter().flatten() {
        let len = length(&edge.lane.path);
        let gores = [true, false].map(|start| gore(graph, edge, start));
        let [from, to] = gores.each_ref().map(|(begins, gore)| {
            let line: Vec<DVec3> = gore.iter().map(|g| g.0).collect();
            let run = if line.len() > 1 { length(&line) } else { 0.0 };
            band(geometry, &line, 0.0, run, 0.0, WIDE, LIFT, WHITE);
            begins + run
        });
        let color = if edge.side < 0.0 { YELLOW } else { WHITE };
        let line = &edge.lane.path;
        band(
            geometry,
            line,
            from,
            len - to,
            edge.offset(),
            LINE,
            LIFT,
            color,
        );
        // Once for the two roads.
        if edge.side < 0.0 {
            chevrons(geometry, &gores[0].1);
        }
    }
}

/// Chevrons across a gore that traffic parts at, pointing at it.
fn chevrons(geometry: &mut Geometry, gore: &[(DVec3, DVec3)]) {
    let (near, far): (Vec<DVec3>, Vec<DVec3>) = gore.iter().copied().unzip();
    if near.len() < 2 {
        return;
    }
    let mut s = CHEVRONS;
    while s < length(&near) {
        let (a, b) = (at(&near, s), at(&far, s));
        let wide = (b - a).length();
        let ahead = (at(&near, s + 0.5) - at(&near, s - 0.5)).normalize_or_zero();
        s += CHEVRONS;
        if wide < NARROW {
            continue;
        }
        let tip = (a + b) / 2.0 - ahead * wide / 4.0;
        for end in [a, b] {
            // Clear of the line it runs to.
            let end = end + (tip - end).normalize_or_zero() * CHEVRON + ahead * wide / 4.0;
            let run = (end - tip).with_y(0.0).length();
            band(geometry, &[tip, end], 0.0, run, 0.0, CHEVRON, LIFT, WHITE);
        }
    }
}

/// The lines through a joint between pieces of freeway, on its surface.
pub fn through(
    geometry: &mut Geometry,
    graph: &RoadGraph,
    id: NodeId,
    height: impl Fn(DVec2) -> f64,
) {
    if !joins(graph, id) {
        return;
    }
    let segments = &graph.nodes[id as usize].segments;
    let ends = |out: bool| {
        segments.iter().copied().filter(move |&s| {
            let segment = &graph.segments[s as usize];
            id == if out { segment.from } else { segment.to }
        })
    };
    for (from, to) in ends(false).flat_map(|a| ends(true).map(move |b| (a, b))) {
        let (a, b) = (lanes(graph, from), lanes(graph, to));
        let pairs: Vec<(usize, usize)> = (0..a.len())
            .filter_map(|i| {
                let next = ahead(graph, a[i].0)?;
                Some((i, b.iter().position(|t| std::ptr::eq(t.0, next))?))
            })
            .collect();
        for w in pairs.windows(2) {
            let ((i, j), (k, l)) = (w[0], w[1]);
            if (k, l) == (i + 1, j + 1) {
                let (x, y) = (a[i].0, b[j].0);
                let line = curve(x, y, 1.0, &height);
                let parting = parting(graph, x, a[k].0) - length(&x.path);
                between(geometry, &line, 0.0, parting);
            }
        }
        let (Some(&(i, j)), Some(&(k, l))) = (pairs.first(), pairs.last()) else {
            continue;
        };
        // Past the outermost lanes that run through, lanes that end or start
        // here belong to this road, unless they are another road's.
        let others: Vec<_> = ends(false)
            .filter(|&s| s != from)
            .flat_map(|s| lanes(graph, s))
            .collect();
        let leaves = |x: &(&Lane, f64)| onward(graph, x.0).any(|t| t.segment != to);
        let enters = |y: &(&Lane, f64)| {
            let feeds = |x: &(&Lane, f64)| onward(graph, x.0).any(|t| std::ptr::eq(t, y.0));
            others.iter().any(feeds)
        };
        let left = a[..i].iter().any(leaves) || b[..j].iter().any(enters);
        let right = a[k + 1..].iter().any(leaves) || b[l + 1..].iter().any(enters);
        let (i, j) = if left { (i, j) } else { (0, 0) };
        let (k, l) = if right {
            (k, l)
        } else {
            (a.len() - 1, b.len() - 1)
        };
        for (x, y, side, gore) in [(a[i].0, b[j].0, -1.0, left), (a[k].0, b[l].0, 1.0, right)] {
            let line = curve(x, y, side, &height);
            let (width, color) = match (gore, side < 0.0) {
                (true, _) => (WIDE, WHITE),
                (false, true) => (LINE, YELLOW),
                (false, false) => (LINE, WHITE),
            };
            band(geometry, &line, 0.0, length(&line), 0.0, width, LIFT, color);
        }
    }
}

/// A smooth line over a joint, from the end of one edge of lane `a` to the
/// start of the same edge of `b`.
fn curve(a: &Lane, b: &Lane, side: f64, height: impl Fn(DVec2) -> f64) -> Vec<DVec3> {
    let n = a.path.len();
    let edge = |p: DVec3, from: DVec3, to: DVec3, lane: &Lane| {
        p + right_of(from, to) * side * f64::from(lane.width) / 2.0
    };
    let (p, q) = (
        edge(a.path[n - 1], a.path[n - 2], a.path[n - 1], a),
        edge(b.path[0], b.path[0], b.path[1], b),
    );
    let apart = (q - p).with_y(0.0).length();
    let (u, v) = (
        (a.path[n - 1] - a.path[n - 2]).normalize_or_zero() * apart,
        (b.path[1] - b.path[0]).normalize_or_zero() * apart,
    );
    let steps = (apart / STEP).ceil().max(1.0);
    (0..=steps as usize)
        .map(|k| {
            let t = k as f64 / steps;
            let w = 1.0 - t;
            let c = p * (w * w * (1.0 + 2.0 * t)) + u * (w * w * t) + q * (t * t * (1.0 + 2.0 * w))
                - v * (t * t * w);
            c.with_y(height(c.xz()))
        })
        .collect()
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use bevy::math::DQuat;
    use pitstop_map::graph::{Connection, LaneId, LaneKind, Node, Turn};

    /// Two lanes running 500 m north that part past a 10 m joint: the left
    /// one stays on the freeway, the right one leaves on a ramp.
    pub fn exit() -> RoadGraph {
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
            route: String::new(),
            exit: String::new(),
            toward: Vec::new(),
            places: Vec::new(),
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
            filed: Default::default(),
        }
    }

    #[test]
    fn lines_close_before_an_exit_and_run_on_round_its_gore() {
        let graph = exit();
        assert_eq!(parting(&graph, &graph.lanes[0], &graph.lanes[1]), 500.0);
        let mut g = Geometry::new(DVec3::ZERO);
        super::super::build(&mut g, &graph, &[0, 1, 2], &[0, 1, 2]);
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
        // Long gaps far off, short dashes nearer, solid at the end, and on
        // through the joint.
        let far: f64 = (0..9).map(|k| painted(f64::from(k) * 10.0)).sum();
        assert!((20.0..27.0).contains(&far), "{far} m of the first 90");
        assert!((200..400)
            .step_by(10)
            .all(|s| (1.5..4.0).contains(&painted(f64::from(s)))));
        assert!((440..510).step_by(10).all(|s| painted(f64::from(s)) > 9.9));
        // The ramp's left line is white by the gore and yellow past it.
        let left = |yellow: bool| {
            let color = if yellow { YELLOW } else { WHITE }
                .to_linear()
                .to_f32_array();
            let near = |p: &[f32; 3]| (f64::from(-p[2]) - 510.0) / 10.0 - f64::from(p[0]);
            let on = |(p, c): &(&[f32; 3], &[f32; 4])| {
                **c == color && near(p).abs() < 0.2 && p[2] < -511.0
            };
            let z = g
                .positions
                .iter()
                .zip(&g.colors)
                .filter(on)
                .map(|(p, _)| -p[2]);
            z.fold([f32::MAX, f32::MIN], |r, z| [r[0].min(z), r[1].max(z)])
        };
        let ([_, white], [yellow, end]) = (left(false), left(true));
        assert!(white > 530.0 && white < 570.0, "white to {white}");
        assert!(
            (yellow - white).abs() < 1.0 && end > 709.0,
            "yellow {yellow}..{end}"
        );
        // Only a gore that traffic parts at has chevrons.
        let mut merged = Geometry::new(DVec3::ZERO);
        chevrons(
            &mut merged,
            &gore(&graph, edges(&graph, 2).unwrap()[0], false).1,
        );
        assert!(merged.positions.is_empty());
    }

    /// The lanes of [`exit`], but through a joint 60 m long that bends right
    /// with a radius of 200 m. Both run on round it, or the left one goes
    /// straight on where they part.
    fn bend(part: bool) -> RoadGraph {
        let mut graph = exit();
        for (k, x) in [(2, -1.8), (3, 1.8)] {
            let straight = part && k == 2;
            let turn = DQuat::from_rotation_y(if straight { 0.0 } else { -0.3 });
            let start = DVec3::X * 200.0 + turn * DVec3::X * (x - 200.0);
            let start = start - DVec3::Z * if straight { 560.0 } else { 500.0 };
            graph.lanes[k].path = vec![start, start + turn * DVec3::NEG_Z * 200.0];
        }
        if !part {
            graph.lanes[3].segment = 1;
            graph.segments[1].lanes_fwd = vec![2, 3];
            graph.segments[2].lanes_fwd.clear();
            graph.nodes[1].segments = vec![0, 1];
        }
        graph
    }

    #[test]
    fn lines_run_on_round_a_bend_and_none_into_a_lane() {
        for part in [false, true] {
            let graph = bend(part);
            let mut g = Geometry::new(DVec3::ZERO);
            through(&mut g, &graph, 1, |_| 0.0);
            let paint = || g.positions.iter().map(|p| Vec3::from_array(*p).as_dvec3());
            for (a, b) in [(0, 2), (1, 3)] {
                let way = curve(&graph.lanes[a], &graph.lanes[b], 0.0, |_| 0.0);
                let near = paint().map(|p| nearest(&way, p).distance(p));
                let near = near.fold(f64::INFINITY, f64::min);
                assert!((1.5..2.1).contains(&near), "{near} m from lane {b}");
            }
            let round = |p: DVec3| p.distance(DVec3::new(200.0, 0.0, -500.0)) - 200.0;
            let between = paint().any(|p| p.z < -520.0 && round(p).abs() < 0.2);
            assert!(between || part, "no line between the lanes");
        }
    }

    #[test]
    fn no_edge_line_lies_in_another_roads_lane() {
        for inside in [0.0, 0.9, 1.5, 3.0] {
            let mut graph = exit();
            graph.lanes[3].path[0].x -= inside;
            for p in &mut graph.segments[2].centerline[..1] {
                p.x -= inside;
            }
            let mut g = Geometry::new(DVec3::ZERO);
            along(&mut g, &graph, 1);
            along(&mut g, &graph, 2);
            for p in &g.positions {
                let p = Vec3::from_array(*p).as_dvec3();
                for lane in &graph.lanes[2..] {
                    let within = f64::from(lane.width) / 2.0 - side(&lane.path, p).abs();
                    assert!(within < 1.5 * WIDE, "{within} m in a lane at {p}, {inside}");
                }
            }
            // The ramp still has its line past there.
            let left = -200.0 * 0.5 - 510.0;
            assert!(g.positions.iter().any(|p| p[2] < left && p[0] > 5.0));
        }
    }
}
