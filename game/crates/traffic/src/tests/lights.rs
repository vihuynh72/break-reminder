//! Lights that notice who comes: a car and the player at a red light, and
//! what the lights cost the player on trips across the baked road graph.
//! The reports are not run in CI, since they need the pack:
//!
//! `PITSTOP_ROADS=<osm/roads.bin> cargo test --release -p pitstop-traffic lights_on -- --ignored --nocapture`

use super::real::{downtown, root};
use super::*;
use crate::lights::{tests::clashes, NOTICED, QUEUE};
use crate::net::{flat, Net};
use crate::vehicle::Edge;
use pitstop_map::fixtures::grid_city;
use std::collections::BTreeMap;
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

/// Cars that wait before a way that is shut call no light, so a course keeps
/// its green. Filled anew the lights show their plan again.
#[test]
fn a_shut_street_calls_no_light() {
    let mut sim = manual(grid_city(2));
    let (lane, on) = from_the_north(&sim.net.g);
    place(&mut sim, lane, 64.0, 10.0, calm(), Some(on));
    let ways = sim.net.g.lanes[lane as usize].outgoing.clone();
    sim.shut(&ways);
    let green = |sim: &TrafficSim, t| sim.net.g.signals[0].light(on, t) == Light::Green;
    let near = player_at(-300.0, -300.0);
    // The plan lets the north go from 24 s on.
    run(&mut sim, 0.0, 90.0, &near, |sim, t| {
        assert!(!green(sim, t), "green at {t:.1} s");
    });
    let plan = |t: f64| grid_city(2).signals[0].light(on, t) == Light::Green;
    let differs = |sim: &TrafficSim| (0..90).any(|t| green(sim, t.into()) != plan(t.into()));
    assert!(differs(&sim));
    sim.refill(1, None, &[]);
    assert!(!differs(&sim));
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

/// The player's stand-in: a car that wanders the streets, seen from above so
/// that nobody brakes for the player's own car on top of it.
struct Trip {
    id: u32,
    rng: fastrand::Rng,
    /// The line ahead, seconds stood before it and those at a red light.
    line: Option<ConnId>,
    stood: [f64; 2],
}

/// Whether a trip keeps off a road.
fn off_streets(class: RoadClass) -> bool {
    !matches!(
        class,
        RoadClass::Arterial | RoadClass::Collector | RoadClass::Residential
    )
}

impl Trip {
    /// Keeps the car's route 400 m long, off the freeways, by the trip's own
    /// choices.
    fn lead(&mut self, sim: &mut TrafficSim) {
        let i = sim.vehicles.iter().position(|v| v.id == self.id).unwrap();
        let (net, d) = (&sim.net, &mut sim.vehicles[i].d);
        let ways = |lane: LaneId| {
            let out = net.g.lanes[lane as usize].outgoing.iter().copied();
            out.filter(|&c| {
                let to = net.to(c) as usize;
                let shut = net.freeway.barred[c as usize] || net.doomed[to] || net.pocket[to];
                !shut && !off_streets(net.class(to as LaneId))
            })
        };
        let bad = |c: &ConnId| off_streets(net.class(net.to(*c)));
        if let Some(k) = d.route.iter().position(bad).filter(|&k| k > 1) {
            while d.route.len() > k {
                d.route.pop_back();
            }
        }
        let mut last = match d.edge {
            Edge::Lane(l) => l,
            Edge::Conn(c) => net.to(c),
        };
        let mut dist = 0.0;
        for &c in &d.route {
            last = net.to(c);
            dist += net.len(Edge::Conn(c)) + net.len(Edge::Lane(last));
        }
        while dist < 400.0 && d.route.len() < 60 {
            let weight = |c: ConnId| match net.g.connections[c as usize].turn {
                Turn::Straight => 3.0,
                Turn::Left | Turn::Right => 1.0,
                Turn::UTurn => 0.01,
            };
            let mut r = self.rng.f64() * ways(last).map(weight).sum::<f64>();
            let next = ways(last).find(|&c| {
                r -= weight(c);
                r <= 0.0
            });
            let Some(c) = next else { break };
            d.route.push_back(c);
            last = net.to(c);
            dist += net.len(Edge::Conn(c)) + net.len(Edge::Lane(last));
        }
    }

    /// Notes how long it stands before the light ahead, and gives back what it
    /// stood once it is past.
    fn note(&mut self, sim: &TrafficSim, t: f64, dt: f64) -> Option<[f64; 2]> {
        let v = car(sim, self.id);
        // Further off than a queue reaches, or beyond a stop sign, it is held
        // up by something else.
        let mut left = sim.net.len(v.d.edge) - v.d.s;
        let ahead = v.d.route.iter().copied().find(|&c| {
            let lit = sim.lights.lit(&sim.net, c).is_some();
            let found = lit || sim.net.g.connections[c as usize].stop || left > QUEUE;
            left += if found {
                0.0
            } else {
                sim.net.len(Edge::Conn(c))
            };
            left += if found {
                0.0
            } else {
                sim.net.len(Edge::Lane(sim.net.to(c)))
            };
            found
        });
        let at_light = |&c: &ConnId| left <= QUEUE && sim.lights.lit(&sim.net, c).is_some();
        let ahead = ahead.filter(at_light);
        let past = (ahead != self.line).then(|| std::mem::take(&mut self.stood));
        self.line = ahead;
        if let (Some(c), true) = (ahead, v.speed < 0.5) {
            let node = sim.net.g.connections[c as usize].node;
            if let Control::Signal(s) = sim.net.g.nodes[node as usize].control {
                let red = sim.net.g.signals[s as usize].light(c, t) != Light::Green;
                self.stood[0] += dt;
                self.stood[1] += if red { dt } else { 0.0 };
            }
        }
        past.filter(|p| p[0] >= 1.0)
    }
}

/// The value a share `q` of the way through, sorted.
fn quantile(of: impl IntoIterator<Item = f64>, q: f64) -> f64 {
    let mut all: Vec<f64> = of.into_iter().collect();
    all.sort_by(f64::total_cmp);
    all[((all.len() - 1) as f64 * q) as usize]
}

/// The player's waits at lights on 200 trips of 2 to 5 km, by day, in the
/// evening rush and at night, with the lights on their plan and noticing who
/// comes. `PITSTOP_TRIPS` and `PITSTOP_HOUR` ask for fewer trips or one hour.
#[test]
#[ignore]
fn lights_on_trips() {
    let Some(g) = downtown() else { return };
    let asked = |name: &str| {
        let asked = std::env::var(name).ok();
        asked.map(|x| x.parse::<f32>().unwrap())
    };
    let trips = asked("PITSTOP_TRIPS").unwrap_or(200.0) as u64;
    let hours = asked("PITSTOP_HOUR").map_or(vec![14.0, 17.5, 23.0], |h| vec![h]);
    let starts: Vec<LaneId> = (0..g.lanes.len() as LaneId)
        .filter(|&l| {
            let l = &g.lanes[l as usize];
            let class = g.segments[l.segment as usize].class;
            l.kind == LaneKind::Drive && l.length > 40.0 && !off_streets(class)
        })
        .collect();
    let dt = 1.0 / 30.0;
    for (hour, fixed) in hours.iter().flat_map(|&h| [(h, true), (h, false)]) {
        let cfg = TrafficConfig {
            radius_m: 300.0,
            max_vehicles: 150,
            ..config(TrafficLevel::Real)
        };
        let mut sim = TrafficSim::new(g.clone(), cfg);
        sim.lights.fixed = fixed;
        let (mut t, mut secs, mut stood, mut km) = (0.0, 0.0, 0.0, 0.0);
        let mut waits: Vec<([f64; 2], DVec3)> = Vec::new();
        // Seconds stood, by what for and where.
        let mut why: BTreeMap<String, f64> = BTreeMap::new();
        for seed in 0..trips {
            let mut rng = fastrand::Rng::with_seed(seed);
            let far = 2000.0 + 3000.0 * rng.f64();
            let lane = loop {
                let l = starts[rng.usize(..starts.len())];
                let net = &sim.net;
                let shut = net.closed[l as usize] || net.doomed[l as usize];
                if !shut && !net.pocket[l as usize] {
                    break l;
                }
            };
            sim.vehicles.clear();
            sim.holders.fill(0);
            let id = sim.add(lane, 15.0, 0.0, Kind::Sedan, calm());
            sim.lights.stand_in = Some(id);
            let mut trip = Trip {
                id,
                rng,
                line: None,
                stood: [0.0; 2],
            };
            // A car that no light holds for a minute is trapped, as at the
            // edge of the map: its trip ends there.
            let (mut gone, mut trapped, mut last) = (0.0, 0.0, DVec3::ZERO);
            for k in 0..(1500.0 / dt) as u32 {
                trip.lead(&mut sim);
                let (at, yaw) = (car(&sim, id).pos, car(&sim, id).yaw);
                last = at;
                let mut above = player_at(at.x, at.z);
                (above.pos.y, above.yaw) = (at.y + 30.0, yaw);
                t += dt;
                sim.step(dt, t, hour, &above);
                let Some(v) = sim.vehicles.iter().find(|v| v.id == id) else {
                    break;
                };
                gone = v.d.odo;
                secs += dt;
                stood += if v.speed < 0.5 { dt } else { 0.0 };
                if v.speed < 0.5 && k % 30 == 0 {
                    let i = sim.vehicles.iter().position(|v| v.id == id).unwrap();
                    let (spot, what) = root(&sim, i, t);
                    *why.entry(format!("{what} at {spot}")).or_default() += 1.0;
                }
                waits.extend(trip.note(&sim, t, dt).map(|w| (w, at)));
                let v = car(&sim, id);
                trapped = match trip.line {
                    None if v.speed < 0.5 => trapped + dt,
                    _ => 0.0,
                };
                if gone > far || trapped > 60.0 {
                    break;
                }
            }
            // A wait the trip ended in counts for as long as it had lasted.
            if trip.stood[0] >= 1.0 {
                waits.push((trip.stood, last));
            }
            km += gone / 1000.0;
        }
        let of = |k: usize, q: f64| quantile(waits.iter().map(|w| w.0[k]), q);
        println!(
            "{hour:4} h, {}: {} waits in {km:.0} km, median {:.1} s, 90th {:.1} s, longest \
             {:.1} s; red alone {:.1}, {:.1}, {:.1} s; standing {:.0}% of the time",
            if fixed { "on the plan" } else { "noticing" },
            waits.len(),
            of(0, 0.5),
            of(0, 0.9),
            of(0, 1.0),
            of(1, 0.5),
            of(1, 0.9),
            of(1, 1.0),
            100.0 * stood / secs,
        );
        let mut why: Vec<_> = why.into_iter().collect();
        why.sort_by(|a, b| b.1.total_cmp(&a.1));
        for (what, secs) in why.iter().take(8) {
            println!("    stood {secs:.0} s in all for {what}");
        }
        waits.sort_by(|a, b| b.0[0].total_cmp(&a.0[0]));
        for ([all, red], at) in waits.iter().take(5) {
            let p = flat(*at);
            println!(
                "    {all:.0} s, {red:.0} s of it red, at ({:.0}, {:.0})",
                p.x, p.y
            );
        }
    }
}
