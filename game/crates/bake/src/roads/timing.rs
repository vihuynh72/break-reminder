//! When each signal shows green: a cycle long enough for every phase's
//! least green, and splits by Webster's rule above those.
//!
//! Open data has no counts or timing sheets, so flows are assumed by road
//! class. Clearance follows the ITE kinematic formulas, crosswalk times the
//! MUTCD walking speed.

use glam::DVec2;
use pitstop_map::graph::{ConnId, Control, NodeId, Phase, RoadClass, RoadGraph, Signal};

/// Oncoming traffic this fast (45 mph) leaves too few safe gaps to turn left across.
pub(super) const FAST: f32 = 20.0;
/// Webster's flow ratio for a lane that only turns.
pub(super) const TURN_LOAD: f32 = 0.06;
/// The shortest cycle: long enough for a car to cross on foot.
const SHORTEST: f32 = 60.0;

/// One phase before timing.
pub(super) struct Draft {
    pub connections: Vec<ConnId>,
    pub yellow: f32,
    pub all_red: f32,
    pub min_green: f32,
    /// Webster's flow ratio for its busiest lane.
    pub load: f32,
}

/// The phases nodes close together share.
pub(super) struct Plan {
    pub members: Vec<NodeId>,
    pub phases: Vec<Draft>,
    pub centre: DVec2,
}

/// Yellow by the ITE kinematic formula: a second to react, then braking at
/// 3.05 m/s² (10 ft/s²); at least the MUTCD's 3 s.
pub(super) fn yellow(speed: f32) -> f32 {
    (1.0 + speed / (2.0 * 3.05)).max(3.0)
}

/// All red long enough for a car at `speed` to clear a path `across` meters
/// long and its own length.
pub(super) fn all_red(across: f32, speed: f32) -> f32 {
    ((across + 6.0) / speed.max(1.0)).clamp(1.0, 3.0)
}

/// Green beside a crosswalk `crossing` meters long: 7 s of walk, then
/// flashing don't-walk at 1.07 m/s (3.5 ft/s); yellow and all red make the
/// buffer after it.
pub(super) fn walk(crossing: f32) -> f32 {
    7.0 + crossing / 1.07
}

/// Green for the queue in a lane `storage` meters long to clear: 2 s to
/// start, then a car every 2.2 s, for the three or four cars an afternoon
/// cycle brings.
pub(super) fn queue_clears(storage: f32) -> f32 {
    2.0 + 2.2 * (storage / 7.5).clamp(3.0, 4.0)
}

/// Webster's flow ratio for a road's busiest lane in the afternoon: flow
/// per lane over a saturation flow of 1800 cars an hour.
pub(super) fn load(class: RoadClass) -> f32 {
    match class {
        RoadClass::Motorway | RoadClass::Ramp | RoadClass::Arterial => 0.2,
        RoadClass::Collector => 0.15,
        RoadClass::Residential | RoadClass::Service => 0.08,
    }
}

/// The shortest cycle a plan works in: every phase's least green and
/// clearance. Webster's optimum, (1.5 L + 5) / (1 - Y), would need counted
/// flows; with the assumed ones it gives 35 to 75 s, inside this range.
fn need(plan: &Plan) -> f32 {
    plan.phases
        .iter()
        .map(|p| p.min_green + p.yellow + p.all_red)
        .sum()
}

/// Green per phase in `cycle`: its least, and the time to spare shared by
/// flow ratio, as Webster splits it.
fn greens(plan: &Plan, cycle: f32) -> Vec<f32> {
    let spare = (cycle - need(plan)).max(0.0);
    let total = plan.phases.iter().map(|p| p.load).sum::<f32>().max(1e-6);
    plan.phases
        .iter()
        .map(|p| p.min_green + spare * p.load / total)
        .collect()
}

pub(super) fn time(graph: &mut RoadGraph, plans: Vec<Plan>) {
    for plan in &plans {
        let cycle = ((need(plan) / 5.0).ceil() * 5.0).max(SHORTEST);
        let greens = greens(plan, cycle);
        let c = plan.centre;
        // Signals start anywhere in their cycle.
        let scatter = ((c.x * 12.9898 + c.y * 78.233).sin() * 43758.5453).rem_euclid(1.0);
        let offset = (scatter * f64::from(cycle)) as f32;
        for &n in &plan.members {
            let phases = plan
                .phases
                .iter()
                .zip(&greens)
                .map(|(d, &green)| Phase {
                    green,
                    yellow: d.yellow,
                    all_red: d.all_red,
                    connections: d
                        .connections
                        .iter()
                        .copied()
                        .filter(|&c| graph.connections[c as usize].node == n)
                        .collect(),
                })
                .collect();
            graph.signals.push(Signal {
                node: n,
                phases,
                offset,
            });
            graph.nodes[n as usize].control = Control::Signal((graph.signals.len() - 1) as u32);
        }
    }
}
