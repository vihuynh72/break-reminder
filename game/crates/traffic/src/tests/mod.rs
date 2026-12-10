//! Shared helpers for the traffic tests.

mod drivers;
mod sim;

use crate::personality::Personality;
use crate::{Kind, PlayerObs, TrafficConfig, TrafficSim, Vehicle};
use glam::{DVec2, DVec3};
use pitstop_core::ipc::TrafficLevel;
use pitstop_map::graph::{ConnId, LaneId, RoadGraph};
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
    sim.vehicles.last_mut().unwrap().d.next = next;
    id
}

pub(crate) fn car(sim: &TrafficSim, id: u32) -> &Vehicle {
    sim.vehicles().iter().find(|v| v.id == id).unwrap()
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

/// The ids of the first two cars whose boxes overlap, if any.
pub(crate) fn overlapping(cars: &[Vehicle]) -> Option<(u32, u32)> {
    for (i, a) in cars.iter().enumerate() {
        for b in &cars[i + 1..] {
            if a.pos.distance_squared(b.pos) < 36.0 && boxes_overlap(body(a), body(b)) {
                return Some((a.id, b.id));
            }
        }
    }
    None
}
