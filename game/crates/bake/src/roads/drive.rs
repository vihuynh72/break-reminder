//! A drive at the speed limit along real through streets, stopping only for
//! red lights, as a report. Not run in CI, since it needs a baked pack:
//!
//! `PITSTOP_READ=<pack> cargo test --release -p pitstop-bake through_streets -- --ignored --nocapture`

use std::collections::{BTreeMap, HashSet};

use glam::{DVec2, DVec3};
use pitstop_map::graph::{ConnId, Control, LaneId, LaneKind, Light, RoadGraph, Turn};
use pitstop_map::pack::Pack;

use super::lanes::normalize;

/// Streets across downtown, as `street` spells them.
const STREETS: [&str; 8] = [
    "santa clara st",
    "san fernando st",
    "san carlos st",
    "market st",
    "1st st",
    "2nd st",
    "3rd st",
    "4th st",
];
/// Only this far from the origin, around downtown, counts.
const REACH: f64 = 1600.0;
/// Seconds lost to braking from and pulling away back to the limit, at about
/// 3 m/s² down and 2 m/s² up, per meter per second of speed.
const LOST: f64 = 1.0 / 6.0 + 1.0 / 4.0;

type Route = Vec<(LaneId, Option<ConnId>)>;

/// A street's name without its leading direction, so its north and south
/// halves are one street.
fn street(name: &str) -> String {
    let n = normalize(name);
    match n.split_once(' ') {
        Some(("n" | "s" | "e" | "w", rest)) => rest.to_string(),
        _ => n,
    }
}

fn flat(p: DVec3) -> DVec2 {
    DVec2::new(p.x, p.z)
}

/// Drive lanes then connections along `name` heading along `dir`: the
/// longest run within reach, straight on until the street ends.
fn route(g: &RoadGraph, name: &str, dir: DVec2) -> Route {
    let on = |l: LaneId| {
        let lane = &g.lanes[l as usize];
        lane.kind == LaneKind::Drive
            && street(&g.segments[lane.segment as usize].name) == name
            && lane.path.iter().all(|&p| flat(p).length() < REACH)
    };
    let heading = |l: LaneId| {
        let p = &g.lanes[l as usize].path;
        (flat(p[p.len() - 1]) - flat(p[0]))
            .normalize_or_zero()
            .dot(dir)
    };
    let walk = |start: LaneId| {
        let mut out = Vec::new();
        let mut seen = HashSet::new();
        let mut lane = start;
        while seen.insert(lane) {
            // Any lane of this road the same way, as a driver changes lanes
            // along it; straight on first, then a bend that keeps to the street.
            let l = &g.lanes[lane as usize];
            let seg = &g.segments[l.segment as usize];
            let side = if l.forward {
                &seg.lanes_fwd
            } else {
                &seg.lanes_back
            };
            let moves = std::iter::once(lane)
                .chain(side.iter().copied().filter(|&k| on(k)))
                .flat_map(|k| g.lanes[k as usize].outgoing.iter().copied());
            let ok = |c: &ConnId| {
                let c = &g.connections[*c as usize];
                c.turn != Turn::UTurn && on(c.to) && heading(c.to) > 0.0
            };
            let next = moves
                .clone()
                .find(|c| ok(c) && g.connections[*c as usize].turn == Turn::Straight)
                .or_else(|| moves.clone().find(ok));
            out.push((lane, next));
            match next {
                Some(c) => lane = g.connections[c as usize].to,
                None => break,
            }
        }
        out
    };
    let meters = |r: &Route| -> f64 {
        r.iter()
            .map(|&(l, _)| f64::from(g.lanes[l as usize].length))
            .sum()
    };
    (0..g.lanes.len() as LaneId)
        .filter(|&l| on(l) && heading(l) > 0.5)
        .map(walk)
        .max_by(|a, b| meters(a).total_cmp(&meters(b)))
        .unwrap_or_default()
}

/// The way a street runs within reach, from its lanes' headings.
fn axis(g: &RoadGraph, name: &str) -> DVec2 {
    // Doubled angles, so lanes running opposite ways add up.
    let sum: DVec2 = g
        .lanes
        .iter()
        .filter(|l| street(&g.segments[l.segment as usize].name) == name)
        .filter(|l| l.path.iter().all(|&p| flat(p).length() < REACH))
        .map(|l| {
            let d = flat(l.path[l.path.len() - 1]) - flat(l.path[0]);
            let a = 2.0 * d.y.atan2(d.x);
            DVec2::new(a.cos(), a.sin()) * d.length()
        })
        .sum();
    let a = sum.y.atan2(sum.x) / 2.0;
    DVec2::new(a.cos(), a.sin())
}

/// Meters, signals passed, stops, seconds waited and seconds taken for one
/// drive starting at `t0`.
fn drive(g: &RoadGraph, route: &Route, t0: f64) -> (f64, usize, usize, f64, f64) {
    let (mut t, mut meters, mut signals, mut stops, mut waited) = (t0, 0.0, 0, 0, 0.0);
    for &(lane, conn) in route {
        let l = &g.lanes[lane as usize];
        let v = f64::from(g.segments[l.segment as usize].speed_limit);
        t += f64::from(l.length) / v;
        meters += f64::from(l.length);
        let Some(c) = conn else { break };
        let node = g.connections[c as usize].node;
        if let Control::Signal(s) = g.nodes[node as usize].control {
            signals += 1;
            let signal = &g.signals[s as usize];
            if signal.light(c, t) == Light::Red {
                let start = t;
                while signal.light(c, t) != Light::Green && t - start < 600.0 {
                    t += 0.1;
                }
                t += LOST * v;
                stops += 1;
                waited += t - start;
            }
        }
        t += f64::from(g.connections[c as usize].length) / v;
        meters += f64::from(g.connections[c as usize].length);
    }
    (meters, signals, stops, waited, t - t0)
}

#[test]
#[ignore]
fn through_streets() {
    let Ok(dir) = std::env::var("PITSTOP_READ") else {
        eprintln!("set PITSTOP_READ to a pack folder");
        return;
    };
    let g = Pack::open(dir).unwrap().graph();
    // How the signals within reach are timed.
    let near: Vec<_> = g
        .signals
        .iter()
        .filter(|s| flat(g.nodes[s.node as usize].pos).length() < REACH)
        .collect();
    let mut cycles: BTreeMap<u32, usize> = BTreeMap::new();
    let mut phases: BTreeMap<usize, usize> = BTreeMap::new();
    for s in &near {
        *cycles.entry(s.cycle().round() as u32).or_default() += 1;
        *phases.entry(s.phases.len()).or_default() += 1;
    }
    let greens = near.iter().flat_map(|s| s.phases.iter().map(|p| p.green));
    println!(
        "{} signals within reach; cycles {cycles:?}; phases {phases:?}; shortest green {:.1} s",
        near.len(),
        greens.fold(f32::MAX, f32::min)
    );
    println!(
        "{:<16} {:>5} {:>5} {:>7} {:>8} {:>9} {:>5}",
        "street", "way", "km", "signals", "stops/km", "wait s/km", "km/h"
    );
    for name in STREETS {
        let a = axis(&g, name);
        for dir in [a, -a] {
            // Compass words: z runs south.
            let way = match (dir.x.abs() > dir.y.abs(), dir.x > 0.0, dir.y > 0.0) {
                (true, true, _) => "east",
                (true, false, _) => "west",
                (false, _, true) => "south",
                (false, _, false) => "north",
            };
            let r = route(&g, name, dir);
            if r.len() < 3 {
                continue;
            }
            // Every start second over four minutes, so each cycle is sampled evenly.
            let runs: Vec<_> = (0..240).map(|k| drive(&g, &r, f64::from(k))).collect();
            let n = runs.len() as f64;
            let km = runs[0].0 / 1000.0;
            let stops = runs.iter().map(|r| r.2 as f64).sum::<f64>() / n;
            let wait = runs.iter().map(|r| r.3).sum::<f64>() / n;
            let time = runs.iter().map(|r| r.4).sum::<f64>() / n;
            let end = |l: LaneId| flat(g.lanes[l as usize].path[0]);
            println!(
                "{name:<16} {way:>5} {km:5.2} {:>7} {:>8.2} {:>9.1} {:>5.1}  from {:.0} to {:.0}",
                runs[0].1,
                stops / km,
                wait / km,
                3.6 * runs[0].0 / time,
                end(r[0].0),
                end(r[r.len() - 1].0),
            );
        }
    }
}
