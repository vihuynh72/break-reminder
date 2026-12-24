//! Shared helpers for the traffic tests.

mod crash;
mod drivers;
mod ends;
mod freeway;
mod lights;
mod merges;
mod racers;
mod real;
mod sim;
mod tracks;

use crate::personality::Personality;
use crate::{Kind, PlayerObs, TrafficConfig, TrafficSim, Vehicle};
use glam::{DVec2, DVec3};
use pitstop_core::ipc::TrafficLevel;
use pitstop_map::graph::*;
use std::sync::Arc;

pub(crate) const DT: f64 = 1.0 / 60.0;
/// The evening rush hour.
pub(crate) const HOUR: f32 = 17.0;

/// A simulation where cars are only added by hand.
pub(crate) fn manual(graph: RoadGraph) -> TrafficSim {
    let mut sim = TrafficSim::new(Arc::new(graph), TrafficConfig::default());
    sim.spawn.manual = true;
    sim
}

pub(crate) fn calm() -> Personality {
    Personality::new(0.0, 0.5)
}

/// Adds a sedan by hand, taking connection `next` at the end of its lane.
pub(crate) fn place(
    sim: &mut TrafficSim,
    lane: LaneId,
    s: f64,
    speed: f64,
    me: Personality,
    next: Option<ConnId>,
) -> u32 {
    let id = sim.add(lane, s, speed, Kind::Sedan, me);
    sim.vehicles.last_mut().unwrap().d.route = next.into_iter().collect();
    id
}

pub(crate) fn car(sim: &TrafficSim, id: u32) -> &Vehicle {
    sim.vehicles().iter().find(|v| v.id == id).unwrap()
}

pub(crate) fn aggressive() -> Personality {
    Personality::new(1.0, 0.5)
}

/// A straight one-way road 600 m east with two lanes and a 30 mph limit:
/// lane 0 on the left, lane 1 on the right.
pub(crate) fn two_lane_road() -> RoadGraph {
    let mut g = RoadGraph::default();
    for x in [0.0, 600.0] {
        g.nodes.push(Node {
            pos: DVec3::new(x, 0.0, 0.0),
            control: Control::None,
            outline: Vec::new(),
            segments: vec![0],
        });
    }
    for index in 0..2 {
        let z = 3.3 * f64::from(index) - 1.65;
        let path = vec![DVec3::new(0.0, 0.0, z), DVec3::new(600.0, 0.0, z)];
        g.lanes.push(Lane {
            segment: 0,
            forward: true,
            index,
            kind: LaneKind::Drive,
            width: 3.3,
            length: path_length(&path),
            path,
            outgoing: Vec::new(),
        });
    }
    g.segments.push(Segment {
        from: 0,
        to: 1,
        name: "Test Road".into(),
        class: RoadClass::Arterial,
        speed_limit: 13.4,
        oneway: true,
        centerline: vec![DVec3::ZERO, DVec3::new(600.0, 0.0, 0.0)],
        width: 6.6,
        lanes_fwd: vec![0, 1],
        lanes_back: Vec::new(),
        bridge: false,
        way_id: 0,
        route: String::new(),
        exit: String::new(),
        toward: Vec::new(),
        places: Vec::new(),
    });
    g
}

/// A road east made of `n` lanes `piece` meters long joined by 1 m
/// connections, then a light that is never green for it, then a long lane.
pub(crate) fn chain_to_red(n: u32, piece: f64) -> RoadGraph {
    let mut g = RoadGraph::default();
    let mut x = 0.0;
    for k in 0..=n {
        let len = if k == n { 100.0 } else { piece };
        let (a, b) = (DVec3::new(x, 0.0, 1.65), DVec3::new(x + len, 0.0, 1.65));
        g.nodes.push(Node {
            pos: DVec3::new(x - 0.5, 0.0, 0.0),
            control: Control::None,
            outline: Vec::new(),
            segments: vec![k],
        });
        g.lanes.push(Lane {
            segment: k,
            forward: true,
            index: 0,
            kind: LaneKind::Drive,
            width: 3.3,
            length: len as f32,
            path: vec![a, b],
            outgoing: Vec::new(),
        });
        g.segments.push(Segment {
            from: k,
            to: k + 1,
            name: format!("Piece {k}"),
            class: RoadClass::Arterial,
            speed_limit: 13.4,
            oneway: true,
            centerline: vec![a, b],
            width: 3.3,
            lanes_fwd: vec![k],
            lanes_back: Vec::new(),
            bridge: false,
            way_id: 0,
            route: String::new(),
            exit: String::new(),
            toward: Vec::new(),
            places: Vec::new(),
        });
        if k > 0 {
            let path = vec![g.lanes[k as usize - 1].path[1], a];
            g.lanes[k as usize - 1].outgoing.push(k - 1);
            g.nodes[k as usize].segments.push(k - 1);
            g.connections.push(Connection {
                from: k - 1,
                to: k,
                node: k,
                turn: Turn::Straight,
                length: path_length(&path),
                path,
                yields_to: Vec::new(),
                stop: false,
            });
        }
        x += len + 1.0;
    }
    g.nodes.push(Node {
        pos: DVec3::new(x, 0.0, 0.0),
        control: Control::None,
        outline: Vec::new(),
        segments: vec![n],
    });
    g.signals.push(Signal {
        node: n,
        phases: std::iter::once(Phase {
            green: 30.0,
            yellow: 3.0,
            all_red: 2.0,
            connections: Vec::new(),
        })
        .collect(),
        offset: 0.0,
    });
    g.nodes[n as usize].control = Control::Signal(0);
    g
}

/// The player's car at a point on the two-lane road, driving east.
pub(crate) fn player_east(x: f64, z: f64, speed: f64) -> PlayerObs {
    PlayerObs {
        vel: DVec3::new(speed, 0.0, 0.0),
        yaw: -std::f64::consts::FRAC_PI_2,
        ..player_at(x, z)
    }
}

pub(crate) fn player_box(p: &PlayerObs) -> [DVec2; 4] {
    corners(p.pos, p.yaw, p.half_extents.z, p.half_extents.x)
}

pub(crate) fn config(level: TrafficLevel) -> TrafficConfig {
    TrafficConfig {
        level,
        ..TrafficConfig::default()
    }
}

/// The player's car parked at a point, facing north.
pub(crate) fn player_at(x: f64, z: f64) -> PlayerObs {
    PlayerObs {
        pos: DVec3::new(x, 0.0, z),
        half_extents: DVec3::new(0.9, 0.7, 2.3),
        ..PlayerObs::default()
    }
}

pub(crate) fn player_far() -> PlayerObs {
    player_at(-5000.0, -5000.0)
}

/// Steps `secs` seconds from world time `t0`, calling `check` with the time after each step.
pub(crate) fn run(
    sim: &mut TrafficSim,
    t0: f64,
    secs: f64,
    player: &PlayerObs,
    mut check: impl FnMut(&TrafficSim, f64),
) {
    for k in 0..(secs / DT).round() as u32 {
        let t = t0 + f64::from(k) * DT;
        sim.step(DT, t, HOUR, player);
        check(sim, t);
    }
}

/// The four corners of a box on the ground plane.
pub(crate) fn corners(pos: DVec3, yaw: f64, half_len: f64, half_wid: f64) -> [DVec2; 4] {
    let fwd = DVec2::new(-yaw.sin(), -yaw.cos()) * half_len;
    let right = DVec2::new(-fwd.y, fwd.x).normalize() * half_wid;
    let c = DVec2::new(pos.x, pos.z);
    [
        c + fwd + right,
        c + fwd - right,
        c - fwd - right,
        c - fwd + right,
    ]
}

/// Whether two boxes on the ground plane overlap (separating axis test).
pub(crate) fn boxes_overlap(a: [DVec2; 4], b: [DVec2; 4]) -> bool {
    let axes = [a[1] - a[0], a[3] - a[0], b[1] - b[0], b[3] - b[0]];
    axes.iter().all(|&axis| {
        let span = |pts: &[DVec2; 4]| {
            pts.iter()
                .map(|p| p.dot(axis))
                .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), x| {
                    (lo.min(x), hi.max(x))
                })
        };
        let ((a0, a1), (b0, b1)) = (span(&a), span(&b));
        a1 > b0 && b1 > a0
    })
}

pub(crate) fn body(v: &Vehicle) -> [DVec2; 4] {
    corners(
        v.pos,
        v.yaw,
        f64::from(v.length) / 2.0,
        f64::from(v.width) / 2.0,
    )
}

/// The pairs of cars whose boxes overlap, on the same level.
pub(crate) fn touching(cars: &[Vehicle]) -> Vec<(u32, u32)> {
    let mut order: Vec<&Vehicle> = cars.iter().collect();
    order.sort_by(|a, b| a.pos.x.total_cmp(&b.pos.x));
    let mut found = Vec::new();
    for (i, a) in order.iter().enumerate() {
        let near = order[i + 1..]
            .iter()
            .take_while(|b| b.pos.x - a.pos.x < 17.0);
        let hit =
            |b: &&&Vehicle| (a.pos.y - b.pos.y).abs() < 3.0 && boxes_overlap(body(a), body(b));
        found.extend(near.filter(hit).map(|b| (a.id, b.id)));
    }
    found
}

/// The first of them.
pub(crate) fn overlapping(cars: &[Vehicle]) -> Option<(u32, u32)> {
    touching(cars).first().copied()
}
