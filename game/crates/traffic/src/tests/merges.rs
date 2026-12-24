//! Small hand-built junctions: lanes that merge at a shallow angle, turns
//! too tight for two cars, and a main road that bends at a side street.

use super::*;
use crate::net::Net;

/// A one-lane one-way segment along `path`, from node `a` to node `b`.
fn lane(g: &mut RoadGraph, a: NodeId, b: NodeId, path: Vec<DVec3>) -> LaneId {
    let (seg, id) = (g.segments.len() as SegId, g.lanes.len() as LaneId);
    g.lanes.push(Lane {
        segment: seg,
        forward: true,
        index: 0,
        kind: LaneKind::Drive,
        width: 3.3,
        length: path_length(&path),
        path: path.clone(),
        outgoing: Vec::new(),
    });
    g.segments.push(Segment {
        from: a,
        to: b,
        name: format!("Lane {id}"),
        class: RoadClass::Collector,
        speed_limit: 13.4,
        oneway: true,
        centerline: path,
        width: 3.3,
        lanes_fwd: vec![id],
        lanes_back: Vec::new(),
        bridge: false,
        way_id: 0,
        route: String::new(),
        exit: String::new(),
        toward: Vec::new(),
        places: Vec::new(),
    });
    g.nodes[a as usize].segments.push(seg);
    g.nodes[b as usize].segments.push(seg);
    id
}

fn node(g: &mut RoadGraph, x: f64, z: f64) -> NodeId {
    g.nodes.push(Node {
        pos: DVec3::new(x, 0.0, z),
        control: Control::None,
        outline: Vec::new(),
        segments: Vec::new(),
    });
    (g.nodes.len() - 1) as NodeId
}

fn connect(g: &mut RoadGraph, from: LaneId, to: LaneId, at: NodeId, path: Vec<DVec3>) -> ConnId {
    let id = g.connections.len() as ConnId;
    let turn = if path_length(&path) < 10.0 && path.len() > 2 {
        Turn::UTurn
    } else {
        Turn::Straight
    };
    g.connections.push(Connection {
        from,
        to,
        node: at,
        turn,
        length: path_length(&path),
        path,
        yields_to: Vec::new(),
        stop: false,
    });
    g.lanes[from as usize].outgoing.push(id);
    id
}

fn p(x: f64, z: f64) -> DVec3 {
    DVec3::new(x, 0.0, z)
}

#[test]
fn merging_lanes_take_turns() {
    // Two lanes east join one: the second comes in at a shallow angle and
    // runs within a car's width of the first for its last ten meters.
    let mut g = RoadGraph::default();
    let (n0, n1, m, n3) = (
        node(&mut g, 0.0, 0.0),
        node(&mut g, 0.0, 20.0),
        node(&mut g, 101.0, 0.5),
        node(&mut g, 300.0, 0.5),
    );
    let a = lane(&mut g, n0, m, vec![p(0.0, 0.0), p(100.0, 0.0)]);
    let b = lane(
        &mut g,
        n1,
        m,
        vec![p(0.0, 20.0), p(75.0, 6.0), p(100.0, 0.8)],
    );
    let out = lane(&mut g, m, n3, vec![p(102.0, 0.5), p(300.0, 0.5)]);
    let ca = connect(&mut g, a, out, m, vec![p(100.0, 0.0), p(102.0, 0.5)]);
    let cb = connect(&mut g, b, out, m, vec![p(100.0, 0.8), p(102.0, 0.5)]);
    let net = Net::new(Arc::new(g.clone()));
    assert!(net.back[a as usize] > 5.0 && net.back[b as usize] > 5.0);
    for gap in [-6.0, -4.0, -2.0, 0.0, 2.0, 4.0, 6.0] {
        let mut sim = manual(g.clone());
        place(&mut sim, a, 60.0, 12.0, calm(), Some(ca));
        let along_b = sim.net.len(crate::vehicle::Edge::Lane(b)) - 40.0 - gap;
        place(&mut sim, b, along_b, 12.0, calm(), Some(cb));
        run(&mut sim, 0.0, 20.0, &player_far(), |sim, t| {
            assert_eq!(overlapping(sim.vehicles()), None, "gap {gap} at {t:.2} s");
        });
    }
}

#[test]
fn a_tight_u_turn_takes_one_car_at_a_time() {
    // East, a U-turn of 2.5 m radius at a dead end, and a short stub back
    // west on which the first car stops with its rear still in the turn.
    let mut g = RoadGraph::default();
    let (n0, end, n2) = (
        node(&mut g, 0.0, 0.0),
        node(&mut g, 101.0, -2.5),
        node(&mut g, 96.2, -5.0),
    );
    let east = lane(&mut g, n0, end, vec![p(0.0, 0.0), p(100.0, 0.0)]);
    let west = lane(&mut g, end, n2, vec![p(100.0, -5.0), p(96.2, -5.0)]);
    let arc: Vec<DVec3> = (0..=12)
        .map(|k| {
            let a = std::f64::consts::PI * f64::from(k) / 12.0;
            p(100.0 + 2.5 * a.sin(), -2.5 + 2.5 * a.cos())
        })
        .collect();
    let u = connect(&mut g, east, west, end, arc);
    let net = Net::new(Arc::new(g.clone()));
    assert!(net.conflicts[u as usize].contains(&u));
    assert!(net.pocket[east as usize] && !net.pocket[west as usize]);
    let mut sim = manual(g);
    place(&mut sim, east, 92.0, 3.0, calm(), Some(u));
    place(&mut sim, east, 80.0, 3.0, calm(), Some(u));
    run(&mut sim, 0.0, 30.0, &player_far(), |sim, t| {
        assert_eq!(overlapping(sim.vehicles()), None, "at {t:.2} s");
    });
}

#[test]
fn nobody_takes_a_dead_end_while_there_is_another_way() {
    // East to a fork: straight on the road ends, and to the right it leads
    // back round.
    let mut g = RoadGraph::default();
    let (n0, m, n2) = (
        node(&mut g, 0.0, 0.0),
        node(&mut g, 100.0, 0.0),
        node(&mut g, 200.0, 0.0),
    );
    let main = lane(&mut g, n0, m, vec![p(0.0, 0.0), p(100.0, 0.0)]);
    let dead = lane(&mut g, m, n2, vec![p(102.0, 0.0), p(200.0, 0.0)]);
    let bow = vec![p(100.0, 2.0), p(50.0, 60.0), p(0.0, 2.0)];
    let round = lane(&mut g, m, n0, bow);
    connect(&mut g, main, dead, m, vec![p(100.0, 0.0), p(102.0, 0.0)]);
    let right = connect(&mut g, main, round, m, vec![p(100.0, 0.0), p(100.0, 2.0)]);
    connect(&mut g, round, main, n0, vec![p(0.0, 2.0), p(0.0, 0.0)]);
    let net = Net::new(Arc::new(g));
    assert!(net.doomed[dead as usize] && !net.doomed[main as usize]);
    let mut rng = fastrand::Rng::with_seed(7);
    let mut next = |lane| crate::net::pick_next(&net, &mut rng, lane, false, &|_| false);
    assert!((0..1000).all(|_| next(main) == Some(right)));
}

#[test]
fn a_main_road_keeps_most_of_its_traffic_where_it_bends() {
    // An arterial east meets a residential street straight on and turns
    // right as the arterial.
    let mut g = RoadGraph::default();
    let (n0, m, n2, n3) = (
        node(&mut g, 0.0, 0.0),
        node(&mut g, 100.0, 0.0),
        node(&mut g, 200.0, 0.0),
        node(&mut g, 100.0, 100.0),
    );
    let main = lane(&mut g, n0, m, vec![p(0.0, 0.0), p(100.0, 0.0)]);
    let side = lane(&mut g, m, n2, vec![p(102.0, 0.0), p(200.0, 0.0)]);
    let bend = lane(&mut g, m, n3, vec![p(100.0, 2.0), p(100.0, 100.0)]);
    let classes = [
        (main, RoadClass::Arterial),
        (bend, RoadClass::Arterial),
        (side, RoadClass::Residential),
    ];
    for (l, class) in classes {
        let seg = g.lanes[l as usize].segment as usize;
        g.segments[seg].class = class;
    }
    let ahead = connect(&mut g, main, side, m, vec![p(100.0, 0.0), p(102.0, 0.0)]);
    let right = connect(&mut g, main, bend, m, vec![p(100.0, 0.0), p(100.0, 2.0)]);
    g.connections[right as usize].turn = Turn::Right;
    let net = Net::new(Arc::new(g));
    let mut rng = fastrand::Rng::with_seed(7);
    let n = 4000;
    let straight = (0..n)
        .filter(|_| crate::net::pick_next(&net, &mut rng, main, false, &|_| false) == Some(ahead))
        .count();
    // Three to one by turn alone; the side street takes barely half.
    let share = straight as f64 / f64::from(n);
    assert!(share > 0.45 && share < 0.65, "{share}");
}
