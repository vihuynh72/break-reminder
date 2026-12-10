//! Task 14: lane changes, yielding, the player.

use super::*;
use crate::net::flat;
use crate::vehicle::Edge;
use pitstop_map::fixtures::grid_city;
use pitstop_map::graph::Turn;

#[test]
fn yields_at_stop_sign() {
    let mut sim = manual(grid_city(3));
    let g = sim.net.g.clone();
    // A T junction on the edge of the grid is an all-way stop.
    let node = (0..g.nodes.len())
        .find(|&n| g.nodes[n].segments.len() == 3)
        .unwrap();
    let lanes = sim.net.node_in[node].clone();
    let crosses = |a: ConnId, b: ConnId| sim.net.conflicts[a as usize].contains(&b);
    let out = |k: usize| g.lanes[lanes[k] as usize].outgoing.clone();
    let mut paths = None;
    for a in out(0) {
        for b in out(1) {
            for c in out(2) {
                if crosses(a, b) && crosses(b, c) && crosses(a, c) {
                    paths = Some([a, b, c]);
                }
            }
        }
    }
    let paths = paths.expect("three paths that cross");
    let len = sim.net.len(Edge::Lane(lanes[0]));
    // The first car is in the junction when the other two stop. The last to
    // stop is added before the second, so it would be asked first.
    let first = place(&mut sim, lanes[0], len - 15.0, 10.0, calm(), Some(paths[0]));
    let third = place(&mut sim, lanes[2], len - 45.0, 10.0, calm(), Some(paths[2]));
    let second = place(&mut sim, lanes[1], len - 30.0, 10.0, calm(), Some(paths[1]));
    let cars = [first, second, third];
    let (mut entered, mut stopped) = ([None; 3], [false; 3]);
    run(&mut sim, 0.0, 30.0, &player_far(), |sim, t| {
        assert_eq!(overlapping(sim.vehicles()), None, "at {t:.2} s");
        for k in 0..3 {
            let v = car(sim, cars[k]);
            stopped[k] |= v.d.stopped_at.is_some();
            if v.d.edge == Edge::Conn(paths[k]) && entered[k].is_none() {
                assert!(stopped[k], "car {k} did not stop");
                entered[k] = Some(t);
            }
        }
    });
    let [a, b, c] = entered.map(|t| t.expect("every car crosses"));
    assert!(a < b && b < c, "crossed at {a:.2}, {b:.2} and {c:.2} s");
}

#[test]
fn left_turn_yields_to_oncoming() {
    let mut sim = manual(grid_city(3));
    let g = sim.net.g.clone();
    // The first phase, green from t = 0, runs east and west.
    let node = g.signals[0].node;
    let heading = |l: LaneId| {
        let p = &g.lanes[l as usize].path;
        flat(p[p.len() - 1] - p[0]).normalize()
    };
    let left = (0..g.connections.len() as ConnId)
        .find(|&c| {
            let conn = &g.connections[c as usize];
            conn.node == node && conn.turn == Turn::Left && heading(conn.from).x > 0.9
        })
        .unwrap();
    let oncoming = g.connections[left as usize]
        .yields_to
        .iter()
        .copied()
        .find(|&c| g.connections[c as usize].turn == Turn::Straight)
        .unwrap();
    let (from, len) = (g.connections[left as usize].from, 104.0);
    let turner = place(&mut sim, from, len - 4.0, 0.0, calm(), Some(left));
    let from = g.connections[oncoming as usize].from;
    let other = place(&mut sim, from, len - 45.0, 11.0, calm(), Some(oncoming));
    let (mut turned, mut passed) = (None, None);
    run(&mut sim, 0.0, 15.0, &player_far(), |sim, t| {
        assert_eq!(overlapping(sim.vehicles()), None, "at {t:.2} s");
        if car(sim, other).d.edge == Edge::Conn(oncoming) {
            passed.get_or_insert(t);
        }
        if car(sim, turner).d.edge == Edge::Conn(left) && turned.is_none() {
            assert_eq!(
                sim.holders[oncoming as usize], 0,
                "turned in front of the oncoming car"
            );
            turned = Some(t);
        }
    });
    let (passed, turned) = (passed.unwrap(), turned.expect("never turned"));
    assert!(
        passed < turned,
        "oncoming at {passed:.2} s, turn at {turned:.2} s"
    );
}
