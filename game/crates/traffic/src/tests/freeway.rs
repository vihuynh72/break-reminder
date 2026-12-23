//! Forks, merges and traffic on freeways. The reports on the baked road graph
//! are not run in CI, since they need the pack:
//!
//! `PITSTOP_ROADS=<osm/roads.bin> cargo test -p pitstop-traffic freeway -- --ignored --nocapture`

use super::real::downtown;
use super::*;
use crate::freeway::is_freeway;
use crate::idm::DECEL_MAX;
use crate::net::{flat, flat_dist, yaw_of};
use crate::vehicle::{Cause, Edge};
use crate::Event;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::time::{Duration, Instant};

/// An hour of usual daytime traffic.
const AFTERNOON: f32 = 14.0;

fn class(g: &RoadGraph, l: LaneId) -> RoadClass {
    g.segments[g.lanes[l as usize].segment as usize].class
}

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
        route: String::new(),
        exit: String::new(),
        toward: Vec::new(),
        places: Vec::new(),
    });
    for n in [ends.0, ends.1] {
        g.nodes[n as usize].segments.push(segment);
    }
    ids
}

/// Joins every lane of `from` to every lane of `to` at `node`, as the map
/// does where freeways fork and merge.
fn join(g: &mut RoadGraph, node: u32, from: &[LaneId], to: &[LaneId]) {
    for &a in from {
        for &b in to {
            let path = vec![g.lanes[a as usize].path[1], g.lanes[b as usize].path[0]];
            g.lanes[a as usize]
                .outgoing
                .push(g.connections.len() as ConnId);
            g.connections.push(Connection {
                from: a,
                to: b,
                node,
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

/// Two roads of two lanes each way whose inner lanes lie on one another: one
/// of those stays empty, and no car meets another head on.
#[test]
fn no_car_meets_another_head_on() {
    let mut g = nodes(4);
    let (class, z) = (RoadClass::Motorway, [0.0, 3.6]);
    let there = z.map(|z| east(0.0, z, 900.0, z));
    let there = road(&mut g, class, (0, 1), &there);
    let back = z.map(|z| east(900.0, 0.5 - z, 0.0, 0.5 - z));
    let back = road(&mut g, class, (2, 3), &back);
    let mut sim = TrafficSim::new(Arc::new(g), config(TrafficLevel::Real));
    let (mut used, mut met) = (HashSet::new(), None);
    for k in 0..60 * 60 {
        sim.step(DT, f64::from(k) * DT, HOUR, &player_at(450.0, 100.0));
        used.extend(sim.vehicles().iter().map(|v| sim.net.key(v.d.edge)));
        met = met.or(overlapping(sim.vehicles()));
    }
    assert_eq!(met, None);
    let inner = [there[0], back[0]].map(|l| used.contains(&l));
    assert!(inner[0] != inner[1] && used.len() == 3, "{used:?}");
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
    join(&mut g, 1, &main, &on);
    join(&mut g, 1, &main, &off);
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
    join(&mut g, 1, &main, &on);
    join(&mut g, 1, &ramp, &on);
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

/// The cars that brake hard in ten seconds on a freeway of four lanes in pieces
/// of 200 m, and the lanes the first one drives in. Each starts in a lane, so
/// far along the freeway, at a speed; one below 15 m/s goes no faster.
fn braking(cars: &[(LaneId, f64, f64)]) -> (Vec<u32>, HashSet<LaneId>) {
    let mut sim = manual(Arc::unwrap_or_clone(in_pieces(8, 200.0, false)));
    for &(k, x, v) in cars {
        let (piece, s) = ((x / 200.0) as LaneId, x % 200.0);
        let speed = if v < 15.0 { v / 29.0 } else { 1.0 };
        let me = Personality { speed, ..calm() };
        place(&mut sim, 4 * piece + k, s, v, me, None);
    }
    let (mut hard, mut lanes) = (Vec::new(), HashSet::new());
    for k in 0..600 {
        for e in sim.step(DT, f64::from(k) * DT, 14.0, &player_far()) {
            if let Event::HardBrake(id) = e {
                hard.push(*id);
            }
        }
        if let Edge::Lane(l) = car(&sim, 0).d.edge {
            lanes.insert(l % 4);
        }
    }
    (hard, lanes)
}

/// A car ten meters behind another as fast as it drops back without a jolt,
/// but one that comes up on a slow car brakes for it.
#[test]
fn a_short_gap_is_opened_gently() {
    let (hard, _) = braking(&[(3, 300.0, 27.0), (3, 285.0, 27.0)]);
    assert!(hard.is_empty(), "{hard:?}");
    assert!(braking(&[(3, 300.0, 10.0), (3, 260.0, 29.0)])
        .0
        .contains(&1));
}

/// A driver behind a slow car sees who comes up in the next lane, on the piece
/// of the road before this one too, and lets it by first.
#[test]
fn a_lane_change_waits_for_a_car_before_the_joint() {
    let (hard, lanes) = braking(&[(3, 417.0, 16.0), (3, 440.0, 12.0), (2, 370.0, 28.0)]);
    assert!(hard.is_empty(), "{hard:?}");
    assert!(lanes.contains(&2), "it stayed in {lanes:?}");
}

/// The right two lanes of a freeway close in on one another and become one,
/// some with a slow car ahead: the cars take turns, and none touches another.
#[test]
fn two_lanes_become_one() {
    let mut g = nodes(3);
    let lanes = |x0: f64, x1: f64, n: u32| {
        let lane = |k| east(x0, 3.6 * f64::from(k), x1, 3.6 * f64::from(k));
        (0..n).map(lane).collect::<Vec<_>>()
    };
    let two = road(&mut g, RoadClass::Motorway, (0, 1), &lanes(0.0, 398.0, 2));
    let one = road(
        &mut g,
        RoadClass::Motorway,
        (1, 2),
        &lanes(440.0, 1200.0, 1),
    );
    join(&mut g, 1, &two, &one);
    let mut rng = fastrand::Rng::with_seed(7);
    for round in 0..100 {
        let mut sim = manual(g.clone());
        let mut slow = calm();
        slow.speed = 0.2 + 0.8 * rng.f64();
        place(&mut sim, one[0], 20.0, 5.0, slow, None);
        for (l, &lane) in two.iter().enumerate() {
            let mut s = 350.0;
            for _ in 0..6 {
                s -= 40.0 * rng.f64();
                let me = Personality::draw(&mut rng);
                place(&mut sim, lane, s, 20.0, me, Some(l as ConnId));
                s -= 25.0;
            }
        }
        run(&mut sim, 0.0, 60.0, &player_far(), |sim, t| {
            let touching = overlapping(sim.vehicles());
            assert_eq!(touching, None, "at {t:.1} s, round {round}");
        });
    }
}

/// Six kilometers of freeway east, four lanes wide, in pieces as on the map.
fn four_lanes() -> Arc<RoadGraph> {
    in_pieces(20, 300.0, true)
}

/// A freeway east, four lanes wide, in `count` pieces `long` meters each,
/// joined lane to lane or, if `across`, every lane to every lane.
pub(super) fn in_pieces(count: u32, long: f64, across: bool) -> Arc<RoadGraph> {
    let mut g = nodes(count + 1);
    let mut before: Vec<LaneId> = Vec::new();
    for n in 0..count {
        let x = long * f64::from(n);
        let z = |k| 3.6 * f64::from(k);
        let lane = |k| east(x + 2.0, z(k), x + long - 2.0, z(k));
        let lanes: Vec<_> = (0..4).map(lane).collect();
        let on = road(&mut g, RoadClass::Motorway, (n, n + 1), &lanes);
        if across {
            join(&mut g, n, &before, &on);
        } else {
            for (&a, &b) in before.iter().zip(&on) {
                join(&mut g, n, &[a], &[b]);
            }
        }
        before = on;
    }
    Arc::new(g)
}

/// Along a freeway cars are kept further out than on streets, and none
/// comes or goes where a player driving it could see.
#[test]
fn freeway_traffic_comes_and_goes_out_of_sight() {
    let mut sim = TrafficSim::new(four_lanes(), config(TrafficLevel::Real));
    let mut seen: HashMap<u32, DVec3> = HashMap::new();
    let mut furthest = 0.0_f64;
    for k in 0..60 * 60 {
        let t = f64::from(k) * DT;
        let player = player_east(1500.0 + 29.0 * t, 3.6, 29.0);
        sim.step(DT, t, HOUR, &player);
        let now: HashMap<u32, DVec3> = sim.vehicles().iter().map(|v| (v.id, v.pos)).collect();
        let hidden = |p: DVec3| {
            let ahead = p.x - player.pos.x;
            !(-150.0..590.0).contains(&ahead)
        };
        if k > 0 {
            for (id, &p) in now.iter().filter(|(id, _)| !seen.contains_key(id)) {
                assert!(hidden(p), "car {id} came at {p} at {t:.1} s");
            }
            for (id, &p) in seen.iter().filter(|(id, _)| !now.contains_key(id)) {
                assert!(hidden(p), "car {id} went at {p} at {t:.1} s");
            }
        }
        let ahead = now.values().map(|p| p.x - player.pos.x);
        furthest = ahead.fold(furthest, f64::max);
        seen = now;
    }
    assert!(
        furthest > 700.0,
        "no car further than {furthest:.0} m ahead"
    );
    assert!(seen.len() > 60, "{} cars", seen.len());
    // Some are trucks, all of them on the right.
    let trucks = || sim.vehicles().iter().filter(|v| v.kind.is_truck());
    let share = trucks().count() as f64 / seen.len() as f64;
    assert!((0.03..0.15).contains(&share), "{share:.2} of them trucks");
    assert!(trucks().all(|v| v.pos.z > 1.5 * 3.6 && v.speed < 27.5));
}

/// `secs` seconds of traffic around a player high above `at`, all of it out of
/// sight: the cars on a freeway that brake hard, those that stand for 10 s with
/// nothing ahead, and those that touch another, each pair once.
fn faults(g: &Arc<RoadGraph>, seed: u64, at: DVec3, secs: u32) -> Vec<String> {
    let cfg = TrafficConfig {
        seed,
        ..config(TrafficLevel::Real)
    };
    let mut sim = TrafficSim::new(g.clone(), cfg);
    let player = PlayerObs {
        pos: at + DVec3::Y * 500.0,
        ..player_at(0.0, 0.0)
    };
    let (mut found, mut met) = (Vec::new(), HashSet::new());
    let mut stood: HashMap<u32, f64> = HashMap::new();
    let on = |sim: &TrafficSim, id: u32| {
        let v = car(sim, id);
        let (x, z) = (v.pos.x, v.pos.z);
        let (e, why, v, old) = (v.d.edge, v.d.cause, v.speed, v.d.odo);
        format!("{id} on {e:?} at ({x:.0}, {z:.0}) for {why:?} at {v:.0} m/s, {old:.0} m old")
    };
    let mut note = |sim: &TrafficSim, id: u32, t: f64, what: String| {
        let lane = match car(sim, id).d.edge {
            Edge::Lane(l) => l,
            Edge::Conn(c) => sim.net.to(c),
        };
        if is_freeway(class(g, lane)) {
            let who = on(sim, id);
            found.push(format!("{who} {what}, seed {seed} after {t:.1} s"));
        }
    };
    for k in 0..secs * 60 {
        let t = f64::from(k) * DT;
        let events = sim.step(DT, t, HOUR, &player).to_vec();
        for e in events {
            if let Event::HardBrake(id) = e {
                note(&sim, id, t, "brakes hard".into());
            }
        }
        if k % 6 != 0 {
            continue;
        }
        for v in sim.vehicles() {
            if v.speed > 0.5 || v.d.cause != Cause::Nothing {
                stood.remove(&v.id);
            } else if t - *stood.entry(v.id).or_insert(t) > 10.0 {
                stood.insert(v.id, f64::INFINITY);
                note(&sim, v.id, t, "waits at a merge".into());
            }
        }
        for (a, b) in touching(sim.vehicles()) {
            if met.insert((a.min(b), a.max(b))) {
                note(&sim, a, t, format!("touches {}", on(&sim, b)));
            }
        }
    }
    found
}

/// Nobody on `g` does any of it.
fn flows(g: &Arc<RoadGraph>) {
    for seed in 0..10 {
        let found = faults(g, seed, DVec3::X * 600.0, 60);
        assert!(found.is_empty(), "{found:#?}");
    }
}

/// There is room for the evening's cars around a player who drives with them,
/// and for the trucks among them.
#[test]
fn a_freeway_is_as_busy_as_the_hour_asks() {
    let g = in_pieces(100, 60.0, false);
    let (mut share, mut trucks, mut n) = (0.0, 0.0, 0.0);
    for seed in 0..5 {
        let cfg = TrafficConfig {
            seed,
            ..config(TrafficLevel::Real)
        };
        let mut sim = TrafficSim::new(g.clone(), cfg);
        for k in 0..90 * 60 {
            let t = f64::from(k) * DT;
            let player = PlayerObs {
                vel: DVec3::X * 29.0,
                yaw: yaw_of(DVec3::X),
                ..player_at(1000.0 + 29.0 * t, 3.6)
            };
            sim.step(DT, t, HOUR, &player);
            let motorway = &sim.spawn.pools[0];
            let cars = sim.vehicles();
            share += motorway.cars as f64 / motorway.target;
            trucks += cars.iter().filter(|v| v.kind.is_truck()).count() as f64 / cars.len() as f64;
            n += 1.0;
        }
    }
    let (share, trucks) = (share / n, trucks / n);
    assert!(share > 0.75, "{share:.2} of the cars there should be");
    assert!(trucks > 0.055, "{trucks:.3} of them trucks");
}

/// Counts it at 40 places on the real freeways, two minutes each.
#[test]
#[ignore]
fn freeway_flow() {
    let Some(g) = downtown() else { return };
    let mut rng = fastrand::Rng::with_seed(7);
    let lanes: Vec<LaneId> = (0..g.lanes.len() as LaneId)
        .filter(|&l| is_freeway(class(&g, l)))
        .collect();
    let mut found = Vec::new();
    for seed in 0..40 {
        let lane = lanes[rng.usize(0..lanes.len())];
        found.extend(faults(&g, seed, g.lanes[lane as usize].path[0], 120));
    }
    for f in &found {
        println!("{f}");
    }
    let count = |what| found.iter().filter(|f| f.contains(what)).count();
    let [touch, wait, brake] = ["touches", "waits", "brakes"].map(count);
    println!("{touch} touch, {wait} wait, {brake} brake hard");
    assert_eq!((touch, wait), (0, 0));
}

/// Cars that appear on a freeway in short pieces leave room for those on the
/// pieces before and after theirs.
#[test]
fn cars_appear_clear_of_those_over_the_next_joint() {
    flows(&in_pieces(20, 60.0, false));
}

/// Where every lane is joined to every lane, a car that came down another
/// lane is not in the way.
#[test]
fn cars_in_other_lanes_block_nobody_at_a_joint() {
    flows(&in_pieces(20, 60.0, true));
}

/// Where a player stands on `lane` a share `at` of the way along it, facing
/// along it.
fn standing(g: &RoadGraph, lane: LaneId, at: f64) -> PlayerObs {
    let path = &g.lanes[lane as usize].path;
    let (mut k, mut into) = (0, at * path_length(path) as f64);
    while k + 2 < path.len() && into > path[k].distance(path[k + 1]) {
        into -= path[k].distance(path[k + 1]);
        k += 1;
    }
    let dir = (path[k + 1] - path[k]).normalize();
    PlayerObs {
        pos: path[k] + dir * into,
        yaw: yaw_of(dir),
        ..player_at(0.0, 0.0)
    }
}

/// A player stands in one lane while the traffic settles for 15 s, then is
/// put in another for 20 s: the cars that touch it, each once, and those that
/// stop for it harder than a car can.
fn run_into(g: &Arc<RoadGraph>, seed: u64, lanes: [LaneId; 2], at: f64) -> Vec<String> {
    let cfg = TrafficConfig {
        // As the game sets it.
        radius_m: 400.0,
        max_vehicles: 250,
        seed,
        ..config(TrafficLevel::Real)
    };
    let mut sim = TrafficSim::new(g.clone(), cfg);
    let spots = lanes.map(|l| standing(g, l, at));
    let (mut found, mut touched) = (Vec::new(), Vec::new());
    for k in 0..35 * 60 {
        let (t, player) = (f64::from(k) * DT, spots[usize::from(k >= 900)]);
        // Contact comes before the step, as in the game.
        sim.make_room(&player);
        for v in sim.vehicles() {
            let level = (v.pos.y - player.pos.y).abs() < 3.0;
            if level && !touched.contains(&v.id) && boxes_overlap(player_box(&player), body(v)) {
                touched.push(v.id);
                found.push(format!(
                    "{} touches it at {t:.1} s, {:.1} m/s",
                    v.id, v.speed
                ));
            }
        }
        let before: HashMap<u32, f64> = sim.vehicles().iter().map(|v| (v.id, v.speed)).collect();
        sim.step(DT, t, AFTERNOON, &player);
        for v in sim.vehicles().iter().filter(|v| v.d.cause == Cause::Player) {
            let slower = before.get(&v.id).map_or(0.0, |b| b - v.speed) / DT;
            if slower > DECEL_MAX + 2.0 {
                found.push(format!("{} brakes at {slower:.0} m/s² at {t:.1} s", v.id));
            }
        }
    }
    found
}

#[test]
fn nobody_runs_into_a_player_standing_in_a_lane() {
    let g = four_lanes();
    for seed in 0..40 {
        // On the tenth piece of the road.
        let lanes = [seed % 4, (seed + 2) % 4].map(|k| 36 + k as LaneId);
        let found = run_into(&g, seed, lanes, 0.6);
        assert!(found.is_empty(), "seed {seed}: {found:?}");
    }
}

/// The same at 300 places on the real freeways.
#[test]
#[ignore]
fn freeway_standing() {
    let Some(g) = downtown() else { return };
    let mut rng = fastrand::Rng::with_seed(7);
    let lanes: Vec<LaneId> = (0..g.lanes.len() as LaneId)
        .filter(|&l| class(&g, l) == RoadClass::Motorway && g.lanes[l as usize].length > 40.0)
        .collect();
    let mut bad = 0;
    for seed in 0..300 {
        let lane = lanes[rng.usize(0..lanes.len())];
        let beside = &g.segments[g.lanes[lane as usize].segment as usize].lanes_fwd;
        let other = beside[rng.usize(0..beside.len())];
        let found = run_into(&g, seed, [lane, other], rng.f64());
        if !found.is_empty() {
            bad += 1;
            println!("  lanes {lane} and {other}: {found:?}");
        }
    }
    println!("{bad} of 300 starts run into");
}

/// The lane line of a drive down the freeway from the motorway lane nearest
/// `from` that heads along `toward`, taking the motorway on at every fork.
fn route(g: &RoadGraph, from: DVec3, toward: DVec3) -> Vec<DVec3> {
    let near = |l: &Lane| {
        l.path
            .iter()
            .map(|&p| flat_dist(p, from))
            .fold(f64::MAX, f64::min)
    };
    let mut lane = (0..g.lanes.len() as LaneId)
        .filter(|&l| class(g, l) == RoadClass::Motorway)
        .filter(|&l| {
            let p = &g.lanes[l as usize].path;
            (p[p.len() - 1] - p[0]).dot(toward) > 0.0
        })
        .min_by(|&a, &b| near(&g.lanes[a as usize]).total_cmp(&near(&g.lanes[b as usize])))
        .unwrap();
    let mut line = Vec::new();
    for _ in 0..80 {
        line.extend(&g.lanes[lane as usize].path);
        let next = g.lanes[lane as usize]
            .outgoing
            .iter()
            .find(|&&c| class(g, g.connections[c as usize].to) == RoadClass::Motorway);
        let Some(&c) = next else { break };
        lane = g.connections[c as usize].to;
    }
    line
}

/// Middle and tenths of a list of numbers.
fn spread(mut v: Vec<f64>) -> String {
    if v.is_empty() {
        return "none".into();
    }
    v.sort_by(f64::total_cmp);
    let at = |q: f64| v[((v.len() - 1) as f64 * q) as usize];
    format!("{:.2} / {:.2} / {:.2}", at(0.1), at(0.5), at(0.9))
}

/// Drives down the freeway for `secs` at `speed` and prints the traffic
/// around the player: how much of what the hour asks for is there, how fast,
/// how close, and where cars came and went.
fn drive(g: &Arc<RoadGraph>, seed: u64, from: DVec3, toward: DVec3, speed: f64, secs: f64) {
    let line = route(g, from, toward);
    // As the game sets it.
    let cfg = TrafficConfig {
        radius_m: 400.0,
        max_vehicles: 250,
        seed,
        ..config(TrafficLevel::Real)
    };
    let mut sim = TrafficSim::new(g.clone(), cfg);
    let (mut i, mut into) = (0, 0.0);
    let mut last: HashMap<u32, (DVec3, bool)> = HashMap::new();
    let (mut ratio, mut headway, mut came, mut went) = (vec![], vec![], vec![], vec![]);
    let mut by_lane: BTreeMap<u8, Vec<f64>> = BTreeMap::new();
    let (mut changes, mut km, mut density, mut took) = (0, 0.0, vec![], Duration::ZERO);
    let (mut most, mut slowest) = (0, Duration::ZERO);
    let (mut overlaps, mut there) = (0, vec![]);
    let steps = (secs / DT) as u32;
    // Fifteen seconds of settling, as the game runs before its first frame.
    for k in 0..steps + 900 {
        if k >= 900 {
            into += speed * DT;
        }
        while i + 2 < line.len() && into > line[i].distance(line[i + 1]) {
            into -= line[i].distance(line[i + 1]);
            i += 1;
        }
        if i + 2 >= line.len() {
            println!("  (ran out of freeway after {:.0} s)", f64::from(k) * DT);
            break;
        }
        let dir = (line[i + 1] - line[i]).normalize_or(DVec3::X);
        let player = PlayerObs {
            pos: line[i] + dir * into,
            vel: dir * if k >= 900 { speed } else { 0.0 },
            yaw: yaw_of(dir),
            half_extents: DVec3::new(0.9, 0.7, 2.3),
            ..PlayerObs::default()
        };
        let start = Instant::now();
        sim.step(DT, f64::from(k) * DT, HOUR, &player);
        let one = start.elapsed();
        if k < 900 {
            last = sim
                .vehicles()
                .iter()
                .map(|v| (v.id, (v.pos, false)))
                .collect();
            continue;
        }
        took += one;
        slowest = slowest.max(one);
        most = most.max(sim.vehicles().len());
        let mut now = HashMap::new();
        let rel = |p: DVec3| {
            let r = flat(p - player.pos);
            (r.length(), r.dot(flat(dir)))
        };
        for v in sim.vehicles() {
            let over = v.d.from_lane.is_some();
            match last.get(&v.id) {
                None => came.push((rel(v.pos), (v.pos.y - player.pos.y).abs() < 6.0)),
                Some(&(_, was)) if over && !was => changes += 1,
                _ => {}
            }
            now.insert(v.id, (v.pos, over));
        }
        for (id, &(p, _)) in &last {
            if !now.contains_key(id) {
                went.push(rel(p));
            }
        }
        last = now;
        if k % 30 != 0 {
            continue;
        }
        overlaps += usize::from(overlapping(sim.vehicles()).is_some());
        let pool = &sim.spawn.pools[0];
        there.push(pool.cars as f64 / pool.target);
        // Only what shares the road: motorway lanes the player's way, 300 m
        // either side of it.
        let (mut meters, mut cars) = (0.0, 0);
        for (l, lane) in g.lanes.iter().enumerate() {
            if class(g, l as LaneId) != RoadClass::Motorway {
                continue;
            }
            let (a, b) = (lane.path[0], lane.path[lane.path.len() - 1]);
            if (a.min(b) - player.pos)
                .max(player.pos - a.max(b))
                .max_element()
                > 300.0
            {
                continue;
            }
            for w in lane.path.windows(2) {
                let n = (w[0].distance(w[1]) / 5.0).ceil();
                for j in 0..n as u32 {
                    if flat_dist(w[0].lerp(w[1], f64::from(j) / n), player.pos) < 300.0 {
                        meters += w[0].distance(w[1]) / n;
                    }
                }
            }
            for (j, e) in sim.range(Edge::Lane(l as LaneId)).iter().enumerate() {
                let v = sim.car(e);
                if flat_dist(v.pos, player.pos) > 300.0 {
                    continue;
                }
                cars += 1;
                let limit = sim.net.limit(Edge::Lane(l as LaneId), 0.0);
                ratio.push(v.speed / limit);
                by_lane.entry(lane.index).or_default().push(v.speed * 2.237);
                km += v.speed * 0.5 / 1000.0;
                if j > 0 && v.speed > 5.0 {
                    let ahead = sim.range(Edge::Lane(l as LaneId))[j - 1];
                    let gap = ahead.s - f64::from(sim.car(&ahead).length) - e.s;
                    headway.push(gap / v.speed);
                }
            }
        }
        if meters > 100.0 {
            density.push(f64::from(cars) / (meters / 1000.0));
        }
    }
    println!(
        "seed {seed}: {most} cars at most, {overlaps} overlaps, {:?} per step, slowest {slowest:?}",
        took / steps
    );
    println!("  cars per lane-km (p10/p50/p90): {}", spread(density));
    println!("  share of the cars there should be: {}", spread(there));
    println!("  share of the limit: {}", spread(ratio));
    println!("  gap to the car ahead, s: {}", spread(headway));
    println!("  lane changes per car-km: {:.2}", f64::from(changes) / km);
    for (l, v) in by_lane {
        println!(
            "  lane {l} from the left: {} mph over {} sightings",
            spread(v.clone()),
            v.len()
        );
    }
    let ahead = |v: &[(f64, f64)]| {
        v.iter()
            .filter(|(d, a)| a > &(0.5 * d))
            .map(|x| x.0)
            .collect::<Vec<_>>()
    };
    let (seen, gone) = (
        came.iter().filter(|c| c.1).map(|c| c.0).collect::<Vec<_>>(),
        went,
    );
    println!(
        "  came on the player's level: {} in all, {} ahead at {} m; nearest {:.0} m",
        seen.len(),
        ahead(&seen).len(),
        spread(ahead(&seen)),
        seen.iter().map(|x| x.0).fold(f64::MAX, f64::min)
    );
    println!(
        "  went: {} in all, {} ahead at {} m",
        gone.len(),
        ahead(&gone).len(),
        spread(ahead(&gone))
    );
}

#[test]
#[ignore]
fn freeway_drive() {
    let Some(g) = downtown() else { return };
    let (sinclair, guadalupe) = ((781.0, 868.0), (-390.0, 905.0));
    for (label, (x, z), toward) in [
        ("west on 280", sinclair, DVec3::new(-1.0, 0.0, 0.4)),
        ("east on 280", sinclair, DVec3::new(1.0, 0.0, -0.3)),
        ("north on 87", guadalupe, DVec3::new(-0.5, 0.0, -1.0)),
        ("south on 87", guadalupe, DVec3::new(0.5, 0.0, 1.0)),
    ] {
        println!("{label} at 65 mph");
        for seed in 1..=3 {
            drive(&g, seed, DVec3::new(x, 37.0, z), toward, 29.0, 90.0);
        }
    }
}

/// Queues at the lines ramps end at, watched for ten minutes from where the
/// ramps of one interchange are all in reach.
#[test]
#[ignore]
fn freeway_ramps() {
    let Some(g) = downtown() else { return };
    for (x, z) in [(860.0, 780.0), (-700.0, 900.0), (2300.0, 400.0)] {
        let mut sim = TrafficSim::new(g.clone(), config(TrafficLevel::Real));
        let player = player_at(x, z);
        // By ramp: the longest queue, the room it has, and each car's wait.
        let mut queues: BTreeMap<SegId, (usize, f64, Vec<f64>)> = BTreeMap::new();
        let mut waits: HashMap<u32, (SegId, f64)> = HashMap::new();
        for k in 0..600 * 60 {
            let t = f64::from(k) * DT;
            sim.step(DT, t, AFTERNOON, &player);
            if k % 30 != 0 || k < 900 {
                continue;
            }
            let mut stopped: BTreeMap<SegId, usize> = BTreeMap::new();
            let mut on = HashMap::new();
            for v in sim.vehicles() {
                let l = match v.d.edge {
                    Edge::Lane(l) => l,
                    Edge::Conn(c) => g.connections[c as usize].from,
                };
                if class(&g, l) != RoadClass::Ramp || flat_dist(v.pos, player.pos) > 380.0 {
                    continue;
                }
                let seg = g.lanes[l as usize].segment;
                if v.speed < 1.0 {
                    *stopped.entry(seg).or_default() += 1;
                }
                let before = waits.get(&v.id).filter(|w| w.0 == seg).map_or(0.0, |w| w.1);
                on.insert(v.id, (seg, before + if v.speed < 1.0 { 0.5 } else { 0.0 }));
            }
            for (id, &(seg, w)) in &waits {
                if on.get(id).is_none_or(|n| n.0 != seg) {
                    queues.entry(seg).or_default().2.push(w);
                }
            }
            waits = on;
            for (seg, n) in stopped {
                let q = queues.entry(seg).or_default();
                q.0 = q.0.max(n);
                q.1 += n as f64;
            }
        }
        println!("ramps around ({x:.0}, {z:.0}):");
        let mut worst: Vec<_> = queues.into_iter().collect();
        worst.sort_by(|a, b| b.1 .1.total_cmp(&a.1 .1));
        for (seg, (most, sum, waited)) in worst.into_iter().take(8) {
            let s = &g.segments[seg as usize];
            let end = g.nodes[s.to as usize].control;
            let p = s.centerline[s.centerline.len() - 1];
            println!("  ramp {seg} to ({:.0}, {:.0}) {end:?}, {:.0} m by {} lanes: {most} stopped at most, {:.1} on average; {} through, waits {} s", p.x, p.z, path_length(&s.centerline), s.lanes_fwd.len(), sum / 1170.0, waited.len(), spread(waited));
        }
    }
}

#[test]
fn a_lane_much_longer_than_cars_are_kept_for_is_filled_near_the_player() {
    let mut graph = two_lane_road();
    let far = |p: &mut DVec3| p.x = (p.x - 300.0) * 10.0;
    graph.nodes.iter_mut().for_each(|n| far(&mut n.pos));
    let segment = &mut graph.segments[0];
    (segment.class, segment.speed_limit) = (RoadClass::Motorway, 29.0);
    segment.centerline.iter_mut().for_each(far);
    for lane in &mut graph.lanes {
        lane.path.iter_mut().for_each(far);
        lane.length = path_length(&lane.path);
    }
    let mut sim = TrafficSim::new(Arc::new(graph), config(TrafficLevel::Real));
    // The lanes' middles are at 0.
    let me = player_at(-1_800.0, 0.0);
    let mut seen: BTreeMap<u32, u32> = BTreeMap::new();
    run(&mut sim, 0.0, 10.0, &me, |sim, _| {
        for v in sim.vehicles() {
            *seen.entry(v.id).or_default() += 1;
        }
    });
    let near = |v: &&Vehicle| v.pos.distance(me.pos) < 500.0;
    assert!(sim.vehicles().iter().filter(near).count() > 10);
    // None comes only to go again.
    let there = |id: &u32| sim.vehicles().iter().any(|v| v.id == *id);
    let mut gone = seen.iter().filter(|(id, _)| !there(id));
    assert!(gone.all(|(_, &steps)| steps > 60), "{seen:?}");
}
