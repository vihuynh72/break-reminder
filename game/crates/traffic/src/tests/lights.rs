//! Lights that notice who comes: a car and the player at a red light, and
//! every signal of the baked road graph. Those are not run in CI, since they need the pack:
//!
//! `PITSTOP_ROADS=<osm/roads.bin> cargo test --release -p pitstop-traffic lights_on -- --ignored --nocapture`

use super::real::downtown;
use super::*;
use crate::lights::{tests::clashes, NOTICED};
use crate::net::Net;
use crate::vehicle::Edge;
use pitstop_map::fixtures::grid_city;
use std::time::Instant;

/// The lane that comes to the only light of a small city from the north, and
/// its way straight on.
fn from_the_north(g: &RoadGraph) -> (LaneId, ConnId) {
    let node = g.signals[0].node;
    let from = |c: &ConnId| {
        let c = &g.connections[*c as usize];
        let path = &g.lanes[c.from as usize].path;
        c.node == node && c.turn == Turn::Straight && (path[1] - path[0]).z > 1.0
    };
    let c = (0..g.connections.len() as ConnId).find(from).unwrap();
    (g.connections[c as usize].from, c)
}

#[test]
fn a_light_turns_for_a_car_when_nobody_crosses() {
    let waited = |fixed: bool| {
        let mut sim = manual(grid_city(2));
        sim.lights.fixed = fixed;
        let (lane, on) = from_the_north(&sim.net.g);
        let id = place(&mut sim, lane, 64.0, 10.0, calm(), Some(on));
        let mut through = None;
        run(&mut sim, 0.0, 40.0, &player_at(-300.0, -300.0), |sim, t| {
            if car(sim, id).d.edge == Edge::Conn(on) {
                through = through.or(Some(t));
            }
        });
        through.unwrap()
    };
    // The street across has the green for 20 s in the plan.
    assert!(waited(true) > 24.0);
    assert!(waited(false) < 14.0, "{:.1} s", waited(false));
}

#[test]
fn a_light_turns_for_the_player_from_40_m_before_the_line() {
    let green_at = |before: f64| {
        let mut sim = manual(grid_city(2));
        let (lane, on) = from_the_north(&sim.net.g);
        let end = sim.net.g.lanes[lane as usize].path[1];
        let mut player = player_at(end.x, end.z - before - 2.3);
        player.yaw = std::f64::consts::PI;
        let mut green = None;
        run(&mut sim, 0.0, 19.0, &player, |sim, t| {
            if sim.net.g.signals[0].light(on, t) == Light::Green {
                green = green.or(Some(t));
            }
        });
        green
    };
    assert!(green_at(NOTICED - 1.0).is_some_and(|t| t < 12.0));
    assert_eq!(green_at(NOTICED + 1.0), None);
}

/// Every signal of the map through ten minutes.
#[test]
#[ignore]
fn lights_on_the_map_never_clash() {
    let Some(g) = downtown() else { return };
    let signals = g.signals.len();
    let found = clashes(&Net::new(g));
    assert!(found.is_empty(), "{:?}", &found[..found.len().min(9)]);
    println!("{signals} signals, no two crossing greens at once");
}

/// The value a share `q` of the way through, sorted.
fn quantile(of: impl IntoIterator<Item = f64>, q: f64) -> f64 {
    let mut all: Vec<f64> = of.into_iter().collect();
    all.sort_by(f64::total_cmp);
    all[((all.len() - 1) as f64 * q) as usize]
}

/// What the lights cost of a step at 17:30, downtown.
#[test]
#[ignore]
fn lights_on_the_map_cost_little() {
    let Some(g) = downtown() else { return };
    let mut sim = TrafficSim::new(g, config(TrafficLevel::Real));
    let (mut steps, mut lights) = (Vec::new(), Vec::new());
    for k in 0..120 * 60 {
        let t = f64::from(k) * DT;
        let start = Instant::now();
        sim.step(DT, t, 17.5, &player_at(0.0, 0.0));
        steps.push(start.elapsed().as_secs_f64() * 1e6);
        if k % 6 == 0 {
            let start = Instant::now();
            sim.run_lights(t, 17.5, &player_at(0.0, 0.0), 0);
            lights.push(start.elapsed().as_secs_f64() * 1e6);
        }
    }
    // The middle ones, as other work on the computer slows some. The lights
    // run every sixth step.
    let (step, lights) = (quantile(steps, 0.5), quantile(lights, 0.5) / 6.0);
    let share = 100.0 * lights / step;
    println!("{step:.0} us a step, {lights:.1} us or {share:.2}% of it lights");
    assert!(share < 5.0);
}
