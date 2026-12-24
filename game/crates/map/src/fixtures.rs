//! A small synthetic city for tests: a square grid of two-way streets.

use crate::graph::*;
use glam::{DVec2, DVec3};

const BLOCK: f64 = 120.0;
const LANE_WIDTH: f32 = 3.3;
/// Lanes stop this far from a node; connections bridge the gap.
const TRIM: f64 = 8.0;

/// A grid of `blocks` by `blocks` city blocks centered on the origin, with one
/// lane each way, signals where four streets meet and all-way stops elsewhere.
pub fn grid_city(blocks: u32) -> RoadGraph {
    let n = blocks + 1;
    let half = f64::from(blocks) * BLOCK / 2.0;
    let mut graph = RoadGraph::default();
    for j in 0..n {
        for i in 0..n {
            let (x, z) = (f64::from(i) * BLOCK - half, f64::from(j) * BLOCK - half);
            graph.nodes.push(Node {
                pos: DVec3::new(x, 0.0, z),
                control: Control::AllWayStop,
                // The square out to where the lanes stop, wound as the bake
                // winds outlines: by rising angle in (x, z).
                outline: [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
                    .map(|(dx, dz)| DVec2::new(x + dx * TRIM, z + dz * TRIM))
                    .to_vec(),
                segments: Vec::new(),
            });
        }
    }
    let node = |i: u32, j: u32| j * n + i;
    for j in 0..n {
        for i in 0..n {
            if i + 1 < n {
                add_street(&mut graph, node(i, j), node(i + 1, j));
            }
            if j + 1 < n {
                add_street(&mut graph, node(i, j), node(i, j + 1));
            }
        }
    }
    for id in 0..graph.nodes.len() as NodeId {
        connect(&mut graph, id);
    }
    graph
}

/// `grid_city` with outlines shaped as the bake shapes them: each street's
/// cut end, then the corner where its curb meets the next one's.
pub fn shaped_city(blocks: u32) -> RoadGraph {
    let mut graph = grid_city(blocks);
    let half = f64::from(LANE_WIDTH);
    for node in &mut graph.nodes {
        let at = |x: f64, z: f64| DVec2::new(node.pos.x + x, node.pos.z + z);
        node.outline = [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)]
            .iter()
            .flat_map(|&(x, z): &(f64, f64)| {
                // Toward the next arm by rising angle.
                let (tx, tz) = (-z, x);
                [
                    at(x * TRIM - tx * half, z * TRIM - tz * half),
                    at(x * TRIM + tx * half, z * TRIM + tz * half),
                    at((x + tx) * half, (z + tz) * half),
                ]
            })
            .collect();
    }
    graph
}

fn add_street(graph: &mut RoadGraph, from: NodeId, to: NodeId) {
    let (a, b) = (graph.nodes[from as usize].pos, graph.nodes[to as usize].pos);
    let along = (b - a).normalize();
    let (a, b) = (a + along * TRIM, b - along * TRIM);
    let segment = graph.segments.len() as SegId;
    let fwd = add_lane(graph, segment, a, b, true);
    let back = add_lane(graph, segment, b, a, false);
    graph.segments.push(Segment {
        from,
        to,
        name: format!("Street {segment}"),
        class: RoadClass::Residential,
        speed_limit: 11.2,
        oneway: false,
        centerline: vec![a, b],
        width: LANE_WIDTH * 2.0,
        lanes_fwd: vec![fwd],
        lanes_back: vec![back],
        bridge: false,
        way_id: 0,
        route: String::new(),
        exit: String::new(),
        toward: Vec::new(),
        places: Vec::new(),
    });
    graph.nodes[from as usize].segments.push(segment);
    graph.nodes[to as usize].segments.push(segment);
}

/// Adds a lane to the right of the line from `start` to `end`.
fn add_lane(
    graph: &mut RoadGraph,
    segment: SegId,
    start: DVec3,
    end: DVec3,
    forward: bool,
) -> LaneId {
    let along = (end - start).normalize();
    let right = DVec3::new(-along.z, 0.0, along.x) * f64::from(LANE_WIDTH / 2.0);
    let path = vec![start + right, end + right];
    graph.lanes.push(Lane {
        segment,
        forward,
        index: 0,
        kind: LaneKind::Drive,
        width: LANE_WIDTH,
        length: path_length(&path),
        path,
        outgoing: Vec::new(),
    });
    (graph.lanes.len() - 1) as LaneId
}

/// Connects every lane that ends at `node` to every lane that starts there on
/// another street, then adds left-turn priority and a two-phase signal.
fn connect(graph: &mut RoadGraph, node: NodeId) {
    let (mut incoming, mut outgoing) = (Vec::new(), Vec::new());
    for &s in &graph.nodes[node as usize].segments {
        let segment = &graph.segments[s as usize];
        let (ends, starts) = if segment.to == node {
            (&segment.lanes_fwd, &segment.lanes_back)
        } else {
            (&segment.lanes_back, &segment.lanes_fwd)
        };
        incoming.extend(ends.iter().map(|&lane| (s, lane)));
        outgoing.extend(starts.iter().map(|&lane| (s, lane)));
    }

    let first = graph.connections.len() as ConnId;
    let mut headings = Vec::new();
    for &(seg_in, from) in &incoming {
        let path = &graph.lanes[from as usize].path;
        let end = path[path.len() - 1];
        let heading = (end - path[path.len() - 2]).normalize();
        for &(seg_out, to) in &outgoing {
            if seg_out == seg_in {
                continue;
            }
            let path = &graph.lanes[to as usize].path;
            let (start, leaving) = (path[0], (path[1] - path[0]).normalize());
            let cross = heading.x * leaving.z - heading.z * leaving.x;
            let turn = if cross > 0.5 {
                Turn::Right
            } else if cross < -0.5 {
                Turn::Left
            } else {
                Turn::Straight
            };
            // A curve from `end` to `start` that bends at the corner where the two lane lines meet.
            let corner = end + heading * (start - end).dot(heading);
            let path: Vec<DVec3> = (0..=5)
                .map(|k| {
                    let t = f64::from(k) / 5.0;
                    end.lerp(corner, t).lerp(corner.lerp(start, t), t)
                })
                .collect();
            graph.lanes[from as usize]
                .outgoing
                .push(graph.connections.len() as ConnId);
            graph.connections.push(Connection {
                from,
                to,
                node,
                turn,
                length: path_length(&path),
                path,
                yields_to: Vec::new(),
                // Four-way nodes get a signal below; the rest are all-way stops.
                stop: graph.nodes[node as usize].segments.len() != 4,
            });
            headings.push(heading);
        }
    }
    let last = graph.connections.len() as ConnId;
    let heading = |conn: ConnId| headings[(conn - first) as usize];

    for conn in first..last {
        if graph.connections[conn as usize].turn == Turn::Left {
            graph.connections[conn as usize].yields_to = (first..last)
                .filter(|&other| {
                    heading(other).dot(heading(conn)) < -0.5
                        && graph.connections[other as usize].turn != Turn::Left
                })
                .collect();
        }
    }

    if graph.nodes[node as usize].segments.len() == 4 {
        let phase = |east_west: bool| Phase {
            green: 20.0,
            yellow: 3.0,
            all_red: 2.0,
            connections: (first..last)
                .filter(|&conn| (heading(conn).x.abs() > 0.5) == east_west)
                .collect(),
        };
        graph.signals.push(Signal {
            node,
            phases: [phase(true), phase(false)].into_iter().collect(),
            offset: 0.0,
        });
        graph.nodes[node as usize].control = Control::Signal((graph.signals.len() - 1) as SignalId);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_lane_leads_somewhere() {
        let graph = grid_city(3);
        assert_eq!(graph.nodes.len(), 16);
        assert_eq!(graph.signals.len(), 4);
        assert!(graph.lanes.iter().all(|lane| !lane.outgoing.is_empty()));
    }

    #[test]
    fn outlines_wind_like_the_bake() {
        // The bake's outlines have a positive signed area in (x, z).
        for node in &grid_city(2).nodes {
            let o = &node.outline;
            let area: f64 = (0..o.len())
                .map(|i| o[i].perp_dot(o[(i + 1) % o.len()]))
                .sum();
            assert!(area > 0.0, "{area} at {}", node.pos);
        }
    }

    #[test]
    fn lanes_keep_right() {
        // The first street runs east, so its forward lane lies south of the centerline.
        let graph = grid_city(1);
        let lane = &graph.lanes[graph.segments[0].lanes_fwd[0] as usize];
        assert!(lane.path[0].z > graph.segments[0].centerline[0].z);
    }

    #[test]
    fn signal_cycles_green_yellow_red() {
        let graph = grid_city(3);
        let signal = &graph.signals[0];
        let conn = signal.phases[0].connections[0];
        assert_eq!(signal.cycle(), 50.0);
        assert_eq!(signal.light(conn, 1.0), Light::Green);
        assert_eq!(signal.light(conn, 21.0), Light::Yellow);
        assert_eq!(signal.light(conn, 24.0), Light::Red);
        assert_eq!(signal.light(conn, 30.0), Light::Red);
        assert_eq!(signal.light(conn, 51.0), Light::Green);
    }

    #[test]
    fn a_movement_in_two_phases_in_a_row_stays_green_between_them() {
        let graph = grid_city(3);
        let mut signal = graph.signals[0].clone();
        let conn = signal.phases[0].connections[0];
        signal.phases[1].connections.push(conn);
        signal.phases.push(Phase {
            green: 10.0,
            yellow: 3.0,
            all_red: 2.0,
            connections: Vec::new(),
        });
        for t in [1.0, 21.0, 24.0, 30.0, 44.0, 66.0] {
            assert_eq!(signal.light(conn, t), Light::Green, "at {t} s");
        }
        assert_eq!(signal.light(conn, 46.0), Light::Yellow);
        assert_eq!(signal.light(conn, 49.0), Light::Red);
        assert_eq!(signal.light(conn, 60.0), Light::Red);
    }

    #[test]
    fn a_signal_shows_what_it_is_told_and_its_plan_from_there_on() {
        let graph = grid_city(3);
        let signal = &graph.signals[0];
        let [first, second] = [0, 1].map(|k| signal.phases[k].connections[0]);
        // The first phase's green, planned to end at 20 s, ends at 8 s.
        let now = Now {
            phase: 0,
            until: 8.0,
            next: 1,
        };
        signal.show(Some(now));
        assert_eq!(signal.shown(), Some(now));
        for (t, a, b) in [
            (7.9, Light::Green, Light::Red),
            (8.1, Light::Yellow, Light::Red),
            (11.1, Light::Red, Light::Red),
            (13.1, Light::Red, Light::Green),
            (33.1, Light::Red, Light::Yellow),
            (38.1, Light::Green, Light::Red),
        ] {
            assert_eq!((signal.light(first, t), signal.light(second, t)), (a, b));
        }
        // Until further notice.
        let until = f64::INFINITY;
        signal.show(Some(Now { until, ..now }));
        assert_eq!(signal.light(first, 1e6), Light::Green);
        // A copy and a signal let go keep to the plan.
        assert_eq!(signal.clone().light(first, 21.0), Light::Yellow);
        signal.show(None);
        assert_eq!(signal.light(first, 8.1), Light::Green);
    }

    #[test]
    fn left_turns_yield_to_oncoming_traffic() {
        let graph = grid_city(3);
        let left = graph
            .connections
            .iter()
            .find(|c| c.turn == Turn::Left)
            .unwrap();
        let node = &graph.nodes[left.node as usize];
        if node.segments.len() == 4 {
            assert!(!left.yields_to.is_empty());
        }
        assert!(graph
            .connections
            .iter()
            .filter(|c| c.turn != Turn::Left)
            .all(|c| c.yields_to.is_empty()));
    }
}
