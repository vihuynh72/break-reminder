//! Forks and merges on freeways.

use super::*;

/// Adds a one-way road whose lanes run along `lanes`, from left to right,
/// between two nodes.
fn road(
    g: &mut RoadGraph,
    class: RoadClass,
    ends: (u32, u32),
    lanes: &[[DVec3; 2]],
) -> Vec<LaneId> {
    let segment = g.segments.len() as SegId;
    let first = g.lanes.len() as LaneId;
    for (index, path) in lanes.iter().enumerate() {
        g.lanes.push(Lane {
            segment,
            forward: true,
            index: index as u8,
            kind: LaneKind::Drive,
            width: 3.6,
            length: path_length(path),
            path: path.to_vec(),
            outgoing: Vec::new(),
        });
    }
    let ids: Vec<LaneId> = (first..g.lanes.len() as LaneId).collect();
    g.segments.push(Segment {
        from: ends.0,
        to: ends.1,
        name: String::new(),
        class,
        speed_limit: if class == RoadClass::Ramp { 15.6 } else { 29.0 },
        oneway: true,
        centerline: lanes[0].to_vec(),
        width: 3.6 * lanes.len() as f32,
        lanes_fwd: ids.clone(),
        lanes_back: Vec::new(),
        bridge: false,
        way_id: 0,
    });
    for n in [ends.0, ends.1] {
        g.nodes[n as usize].segments.push(segment);
    }
    ids
}

/// Joins every lane of `from` to every lane of `to` at node 1, as the map
/// does where freeways fork and merge.
fn join(g: &mut RoadGraph, from: &[LaneId], to: &[LaneId]) {
    for &a in from {
        for &b in to {
            let path = vec![g.lanes[a as usize].path[1], g.lanes[b as usize].path[0]];
            g.lanes[a as usize]
                .outgoing
                .push(g.connections.len() as ConnId);
            g.connections.push(Connection {
                from: a,
                to: b,
                node: 1,
                turn: Turn::Straight,
                length: path_length(&path),
                path,
                yields_to: Vec::new(),
                stop: false,
            });
        }
    }
}

fn nodes(n: u32) -> RoadGraph {
    let node = |k| Node {
        pos: DVec3::new(600.0 * f64::from(k), 0.0, 0.0),
        control: Control::None,
        outline: Vec::new(),
        segments: Vec::new(),
    };
    RoadGraph {
        nodes: (0..n).map(node).collect(),
        ..RoadGraph::default()
    }
}

/// A lane east from `x0` to `x1`, `z0` meters south of the line there and
/// `z1` at its end.
fn east(x0: f64, z0: f64, x1: f64, z1: f64) -> [DVec3; 2] {
    [DVec3::new(x0, 0.0, z0), DVec3::new(x1, 0.0, z1)]
}

/// Three lanes in, two on and one off to the right: each lane has one way
/// on, and none crosses another.
#[test]
fn an_exit_takes_only_the_lane_beside_it() {
    let mut g = nodes(4);
    let along = |x0: f64, x1: f64, n: u32| {
        let lane = |k| east(x0, 3.6 * f64::from(k), x1, 3.6 * f64::from(k));
        (0..n).map(lane).collect::<Vec<_>>()
    };
    let main = road(&mut g, RoadClass::Motorway, (0, 1), &along(0.0, 598.0, 3));
    let on = road(
        &mut g,
        RoadClass::Motorway,
        (1, 2),
        &along(602.0, 1200.0, 2),
    );
    let off = road(
        &mut g,
        RoadClass::Ramp,
        (1, 3),
        &[east(602.0, 7.2, 1200.0, 90.0)],
    );
    join(&mut g, &main, &on);
    join(&mut g, &main, &off);
    let net = manual(g).net;
    let taken: Vec<(LaneId, LaneId)> = net
        .g
        .connections
        .iter()
        .zip(&net.freeway.barred)
        .filter(|(_, &barred)| !barred)
        .map(|(c, _)| (c.from, c.to))
        .collect();
    assert_eq!(
        taken,
        [(main[0], on[0]), (main[1], on[1]), (main[2], off[0])]
    );
}

/// Cars from a ramp and cars in the lane it joins take turns at speed.
#[test]
fn a_ramp_merges_without_stopping_anyone() {
    let mut g = nodes(4);
    let main = road(
        &mut g,
        RoadClass::Motorway,
        (0, 1),
        &[east(0.0, 0.0, 598.0, 0.0)],
    );
    let ramp = road(
        &mut g,
        RoadClass::Ramp,
        (3, 1),
        &[east(100.0, 60.0, 598.0, 3.0)],
    );
    let on = road(
        &mut g,
        RoadClass::Motorway,
        (1, 2),
        &[east(602.0, 0.0, 2000.0, 0.0)],
    );
    join(&mut g, &main, &on);
    join(&mut g, &ramp, &on);
    let mut sim = manual(g);
    for k in 0..5 {
        let back = 50.0 * f64::from(k);
        place(&mut sim, main[0], 300.0 - back, 27.0, calm(), Some(0));
        if k < 3 {
            place(&mut sim, ramp[0], 250.0 - back, 18.0, calm(), Some(1));
        }
    }
    let (mut slowest, mut through) = (f64::MAX, 0);
    run(&mut sim, 0.0, 40.0, &player_far(), |sim, t| {
        assert_eq!(overlapping(sim.vehicles()), None, "cars touch at {t:.1} s");
        let joined = |v: &&Vehicle| v.pos.x > 700.0;
        through = through.max(sim.vehicles().iter().filter(joined).count());
        let now = sim.vehicles().iter().filter(|v| v.pos.x < 1900.0);
        slowest = now.map(|v| v.speed).fold(slowest, f64::min);
    });
    assert_eq!(through, 8);
    assert!(slowest > 12.0, "a car slowed to {slowest:.1} m/s");
}
