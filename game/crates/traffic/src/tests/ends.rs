//! The freeways of a wide map from end to end, driven with the traffic. Not
//! run in CI, since it needs the pack:
//!
//! `PITSTOP_ROADS=<osm/roads.bin> PITSTOP_ROUTE="I 280" cargo test --release -p pitstop-traffic freeways_end_to_end -- --ignored --nocapture`

use super::freeway::in_pieces;
use super::real::downtown;
use super::*;
use crate::freeway::is_freeway;
use crate::net::{apart, flat, flat_dist, yaw_of};
use crate::vehicle::{Cause, Edge};
use crate::Event;
use std::collections::{BTreeMap, HashMap, HashSet};

const ROUTES: [&str; 8] = [
    "US 101", "I 280", "I 880", "I 680", "CA 85", "CA 87", "CA 17", "CA 237",
];

/// How far along a drive, how fast the traffic goes there, m/s, and where.
type Pace = (f64, f64, DVec3);

/// The pieces of the motorway `route` in the order they are driven: the
/// longest run of them and the longest one that shares none with it, which is
/// the other way.
fn runs(g: &RoadGraph, route: &str) -> Vec<Vec<SegId>> {
    let seg = |l: LaneId| g.lanes[l as usize].segment;
    let on = |s: SegId| {
        let s = &g.segments[s as usize];
        s.class == RoadClass::Motorway && s.route.split(';').any(|r| r.trim() == route)
    };
    let mut next: BTreeMap<SegId, Vec<SegId>> = (0..g.segments.len() as SegId)
        .filter(|&s| on(s))
        .map(|s| (s, vec![]))
        .collect();
    for c in &g.connections {
        let (a, b) = (seg(c.from), seg(c.to));
        if a != b && on(a) && on(b) && !next[&a].contains(&b) {
            next.get_mut(&a).unwrap().push(b);
        }
    }
    let led_to: HashSet<SegId> = next.values().flatten().copied().collect();
    let long = |r: &[SegId]| -> f32 {
        let of = |&s: &SegId| path_length(&g.segments[s as usize].centerline);
        r.iter().map(of).sum()
    };
    let mut all: Vec<Vec<SegId>> = Vec::new();
    for &start in next.keys().filter(|s| !led_to.contains(s)) {
        let mut run = vec![start];
        while let Some(&s) = next[run.last().unwrap()]
            .iter()
            .filter(|s| !run.contains(s))
            .max_by_key(|s| next[s].len().min(1))
        {
            run.push(s);
        }
        all.push(run);
    }
    all.sort_by(|a, b| long(b).total_cmp(&long(a)));
    let mut kept: Vec<Vec<SegId>> = Vec::new();
    for run in all {
        if kept.len() < 2 && kept.iter().flatten().all(|s| !run.contains(s)) {
            kept.push(run);
        }
    }
    kept
}

/// Drives `run` in its second lane at the pace of the cars around, and prints
/// how well the traffic flows and the places where it stands. Returns that
/// pace every half second, with how far along it was, and how many cars touched.
fn drive(g: &Arc<RoadGraph>, label: &str, run: &[SegId], hour: f32) -> (Vec<Pace>, usize) {
    let line: Vec<DVec3> = run
        .iter()
        .flat_map(|&s| {
            let lanes = &g.segments[s as usize].lanes_fwd;
            let lane = lanes[1.min(lanes.len() - 1)];
            g.lanes[lane as usize].path.iter().copied()
        })
        .collect();
    // As the game sets it.
    let cfg = TrafficConfig {
        radius_m: 400.0,
        max_vehicles: 250,
        ..config(TrafficLevel::Real)
    };
    let mut sim = TrafficSim::new(g.clone(), cfg);
    let (mut i, mut into, mut speed, mut gone) = (0, 0.0, 0.0f64, 0.0);
    let (mut hard, mut there, mut met) = (0, vec![], HashSet::new());
    let mut flow: Vec<Pace> = Vec::new();
    let mut stood: HashMap<u32, f64> = HashMap::new();
    let mut waits: BTreeMap<String, HashSet<u32>> = BTreeMap::new();
    let (mut brakes, mut meets) = (BTreeMap::new(), BTreeMap::new());
    let spot = |p: DVec3| {
        let near = |x: f64| (x / 50.0).round() * 50.0;
        format!("({:.0}, {:.0})", near(p.x), near(p.z))
    };
    let mut t = 0.0;
    let mut dead = 0;
    while i + 2 < line.len() {
        while i + 2 < line.len() && into > line[i].distance(line[i + 1]) {
            into -= line[i].distance(line[i + 1]);
            i += 1;
        }
        let dir = (line[i + 1] - line[i]).normalize_or(DVec3::X);
        let player = PlayerObs {
            pos: line[i] + dir * into,
            vel: dir * speed,
            yaw: yaw_of(dir),
            half_extents: DVec3::new(0.9, 0.7, 2.3),
            ..PlayerObs::default()
        };
        let before: HashMap<u32, f64> = sim.vehicles().iter().map(|v| (v.id, v.speed)).collect();
        let events = sim.step(DT, t, hour, &player).to_vec();
        for v in sim.vehicles() {
            // Harder than any car brakes: held at the bumper ahead.
            let was = before.get(&v.id).copied().unwrap_or(0.0);
            dead += usize::from(t > 15.0 && was - v.speed > 10.0 * DT);
        }
        let k = (t * 60.0).round() as u32;
        t += DT;
        let ahead = |v: &&Vehicle| DVec3::new(-v.yaw.sin(), 0.0, -v.yaw.cos()).dot(dir) > 0.9;
        let near = |v: &&Vehicle| apart(v.pos, player.pos) < 120.0;
        let with: Vec<f64> = sim
            .vehicles()
            .iter()
            .filter(|v| near(v) && ahead(v))
            .map(|v| v.speed)
            .collect();
        let pace = match with.len() {
            0 => 29.0,
            n => with.iter().sum::<f64>() / n as f64,
        };
        // Fifteen seconds of settling, as the game runs before its first frame.
        if k < 900 {
            continue;
        }
        // Never quite still, so that every drive gets to its end.
        let wish = pace.clamp(2.0, 29.0) - speed;
        speed += wish.clamp(-3.0 * DT, 2.0 * DT);
        into += speed * DT;
        gone += speed * DT;
        for e in events {
            let Event::HardBrake(id) = e else { continue };
            let v = car(&sim, id);
            let l = match v.d.edge {
                Edge::Lane(l) => l,
                Edge::Conn(c) => sim.net.to(c),
            };
            if is_freeway(sim.net.class(l)) && v.d.cause != Cause::Player {
                hard += 1;
                *brakes
                    .entry(format!("{} on {:?}", spot(v.pos), v.d.edge))
                    .or_insert(0) += 1;
            }
        }
        if k % 30 != 0 {
            continue;
        }
        flow.push((gone, pace, player.pos));
        there.push(sim.spawn.pools[0].cars as f64 / sim.spawn.pools[0].target.max(1.0));
        let cars = sim.vehicles();
        let by_id: HashMap<u32, &Vehicle> = cars.iter().map(|v| (v.id, v)).collect();
        for (a, b) in touching(cars) {
            if met.insert((a.min(b), a.max(b))) {
                let (a, b) = (&by_id[&a], &by_id[&b]);
                let (e, f) = (format!("{:?}", a.d.edge), format!("{:?}", b.d.edge));
                let at = format!("{} on {} and {}", spot(a.pos), (&e).min(&f), (&e).max(&f));
                *meets.entry(at).or_insert(0) += 1;
            }
        }
        stood.retain(|id, _| by_id.get(id).is_some_and(|v| v.speed < 0.5));
        for v in cars.iter().filter(|v| v.speed < 0.5) {
            let Edge::Lane(l) = v.d.edge else { continue };
            let since = *stood.entry(v.id).or_insert(t);
            if t - since < 10.0 || sim.net.class(l) != RoadClass::Motorway {
                continue;
            }
            // The head of the queue it stands in.
            let mut head = v;
            for _ in 0..100 {
                match head.d.cause {
                    Cause::Car(id) if head.d.room < 12.0 => match by_id.get(&id) {
                        Some(next) => head = next,
                        None => break,
                    },
                    _ => break,
                }
            }
            let (p, d) = (head.pos, &head.d);
            let why = match d.cause {
                Cause::Line(_) => "a line",
                Cause::End => "the end of its lane",
                Cause::Player => "the player",
                _ => "a merge",
            };
            let at = format!("{} for {why}", spot(p));
            waits.entry(at).or_default().insert(v.id);
        }
    }
    let n = flow.len().max(1) as f64;
    let share = there.iter().sum::<f64>() / n;
    // By the way driven, not the time.
    let time: f64 = flow.windows(2).map(|w| w[1].0 - w[0].0).sum::<f64>() / flow.len() as f64 * 2.0;
    let slow = |v: f64| {
        let far = flow.windows(2).filter(|w| w[0].1 < v);
        far.map(|w| w[1].0 - w[0].0).sum::<f64>() / 1000.0
    };
    println!(
        "{label} at {hour:.1}: {:.1} km, mean {time:.1} m/s, {:.1} km under 15 m/s, {:.1} km under 5, share {share:.2}, {hard} brake hard, {dead} stop dead, {} touch, {} places stand",
        gone / 1000.0, slow(15.0), slow(5.0), met.len(), waits.len()
    );
    for [from, to, secs, least] in slow_stretches(&flow) {
        let at = |far: f64| flow[flow.partition_point(|f| f.0 < far)].2;
        let (a, b, long) = (at(from), at(to), to - from);
        println!("    slow for {long:.0} m and {secs:.0} s, {:.0} m/s and {least:.0} at least, from ({:.0}, {:.0}) to ({:.0}, {:.0}), km {:.1}", long / secs, a.x, a.z, b.x, b.z, from / 1000.0);
    }
    let mut waits: Vec<_> = waits.into_iter().collect();
    waits.sort_by_key(|w| std::cmp::Reverse(w.1.len()));
    for (at, who) in waits.iter().take(8) {
        println!("    {} cars stand behind {at}", who.len());
    }
    for (what, places) in [("touch", meets), ("brake hard", brakes)] {
        let mut places: Vec<(String, u32)> = places.into_iter().collect();
        places.sort_by_key(|p| std::cmp::Reverse(p.1));
        for (at, n) in places.iter().take(8) {
            println!("    {n} {what} at {at}");
        }
    }
    (flow, met.len())
}

/// Where a drive goes slower than 20 m/s for 300 m or more, faster for no
/// longer than a wave: from and to so far along it, for how many seconds, and
/// the least speed.
fn slow_stretches(flow: &[Pace]) -> Vec<[f64; 4]> {
    let mut found: Vec<[f64; 4]> = Vec::new();
    for w in flow.windows(2).filter(|w| w[1].1 < 20.0) {
        let (from, to, v) = (w[0].0, w[1].0, w[1].1);
        match found.last_mut().filter(|f| from - f[1] < 300.0) {
            Some(f) => *f = [f[0], to, 0.0, f[3].min(v)],
            None => found.push([from, to, 0.0, v]),
        }
    }
    found.retain(|f| f[1] - f[0] >= 300.0);
    for f in &mut found {
        f[2] = flow.iter().filter(|x| x.0 > f[0] && x.0 <= f[1]).count() as f64 / 2.0;
    }
    found
}

/// On the way home, south and east, the traffic is slow in places at half past
/// five, for little over a minute each, and flows freely between them; earlier
/// it does all the way.
#[test]
fn the_evening_rush_comes_in_stretches() {
    let mut g = Arc::unwrap_or_clone(in_pieces(70, 200.0, false));
    for s in &mut g.segments {
        s.route = "I 280".into();
    }
    let (g, run) = (Arc::new(g), (0..70).collect::<Vec<SegId>>());
    let (evening, touch) = drive(&g, "evening", &run, 17.5);
    assert_eq!(touch, 0);
    let slow = slow_stretches(&evening);
    assert!(slow.len() == 2, "{slow:?}");
    for [from, to, secs, least] in slow {
        assert!((700.0..1400.0).contains(&(to - from)), "{:.0} m", to - from);
        assert!(secs < 100.0 && least > 2.0, "{secs:.0} s, {least:.1} m/s");
    }
    let free = evening.iter().filter(|f| f.1 > 24.0).count();
    assert!(free * 2 > evening.len(), "{free} of {}", evening.len());
    let noon = slow_stretches(&drive(&g, "noon", &run, 14.0).0);
    assert!(noon.is_empty(), "{noon:?}");
}

#[test]
#[ignore]
fn freeways_end_to_end() {
    let Some(g) = downtown() else { return };
    let var = |name: &str| std::env::var(name).ok();
    for route in ROUTES
        .iter()
        .filter(|r| var("PITSTOP_ROUTE").is_none_or(|x| x == **r))
    {
        for run in runs(&g, route) {
            let ends = [run[0], run[run.len() - 1]].map(|s| g.segments[s as usize].centerline[0]);
            let way = flat(ends[1] - ends[0]);
            let label = match (way.x.abs() > way.y.abs(), way.x > 0.0, way.y > 0.0) {
                (true, true, _) => "east",
                (true, false, _) => "west",
                (_, _, true) => "south",
                _ => "north",
            };
            let label = format!("{route} {label}");
            println!(
                "{label}: {} pieces, {:.1} km apart",
                run.len(),
                flat_dist(ends[0], ends[1]) / 1000.0
            );
            for hour in [8.0, 14.0, 17.5] {
                if var("PITSTOP_HOUR").is_none_or(|h| h.parse() == Ok(hour)) {
                    let _ = drive(&g, &label, &run, hour);
                }
            }
        }
    }
}

/// Every place where a motorway lane runs out, with a player parked on the
/// shoulder there for four minutes of the evening: how fast the traffic comes
/// up to it, and how long the lane was since a ramp led into it.
#[test]
#[ignore]
fn lanes_that_end() {
    let Some(g) = downtown() else { return };
    let net = crate::net::Net::new(g.clone());
    let var = |name: &str, or: &str| std::env::var(name).unwrap_or(or.into());
    // `PITSTOP_PART=1/4` takes a quarter of them, `PITSTOP_AT=x,z` those near.
    let part = var("PITSTOP_PART", "0/1");
    let (part, of) = part.split_once('/').unwrap();
    let (part, of): (usize, usize) = (part.parse().unwrap(), of.parse().unwrap());
    let at = var("PITSTOP_AT", "");
    let at = at
        .split_once(',')
        .map(|(x, z)| DVec2::new(x.parse().unwrap(), z.parse().unwrap()));
    let secs: u32 = var("PITSTOP_SECS", "240").parse().unwrap();
    let mut seen = HashSet::new();
    let ending: Vec<LaneId> = (0..g.lanes.len() as LaneId)
        .filter(|&l| net.class(l) == RoadClass::Motorway && net.freeway.ends[l as usize] == 0.0)
        .filter(|&l| seen.insert(g.connections[g.lanes[l as usize].outgoing[0] as usize].node))
        .filter(|&l| {
            let end = g.lanes[l as usize].path[g.lanes[l as usize].path.len() - 1];
            at.is_none_or(|at| flat(end).distance(at) < 300.0)
        })
        .collect();
    let mut slow = [0; 3];
    for &lane in ending.iter().skip(part).step_by(of) {
        // Back along the lane to where a ramp leads into it.
        let (mut l, mut room, mut ramp) = (lane, 0.0, false);
        while room < 600.0 && !ramp {
            room += net.len(Edge::Lane(l));
            let into: Vec<LaneId> = net.into[l as usize]
                .iter()
                .map(|&c| g.connections[c as usize].from)
                .collect();
            ramp = into.iter().any(|&f| net.class(f) == RoadClass::Ramp);
            match into.iter().find(|&&f| net.class(f) == RoadClass::Motorway) {
                Some(&f) => l = f,
                None => break,
            }
        }
        let l = &g.lanes[lane as usize];
        let seg = &g.segments[l.segment as usize];
        let outer = &g.lanes[*seg.lanes_fwd.last().unwrap() as usize].path;
        let (a, b) = (outer[outer.len() - 2], outer[outer.len() - 1]);
        let dir = (b - a).normalize_or(DVec3::X);
        let shoulder = DVec3::new(-dir.z, 0.0, dir.x) * 4.5;
        let player = PlayerObs {
            pos: b + shoulder + dir * 60.0,
            yaw: yaw_of(dir),
            half_extents: DVec3::new(0.9, 0.7, 2.3),
            ..PlayerObs::default()
        };
        let cfg = TrafficConfig {
            radius_m: 400.0,
            max_vehicles: 250,
            ..config(TrafficLevel::Real)
        };
        let mut sim = TrafficSim::new(g.clone(), cfg);
        let mut paces: Vec<f64> = Vec::new();
        let (mut sum, mut n, mut hard, mut met) = (0.0, 0, 0, HashSet::new());
        for k in 0..secs * 60 {
            let events = sim.step(DT, f64::from(k) * DT, 17.5, &player);
            hard += events
                .iter()
                .filter(|e| matches!(e, Event::HardBrake(_)))
                .count();
            if k % 30 == 0 {
                for v in sim.vehicles() {
                    let to = b - v.pos;
                    let way = DVec3::new(-v.yaw.sin(), 0.0, -v.yaw.cos());
                    let on = matches!(v.d.edge, Edge::Lane(l) if sim.net.class(l) == RoadClass::Motorway);
                    if on && apart(v.pos, b) < 300.0 && to.dot(dir) > 0.0 && way.dot(dir) > 0.8 {
                        (sum, n) = (sum + v.speed, n + 1);
                    }
                }
                met.extend(touching(sim.vehicles()));
            }
            if k % 1800 == 1799 {
                paces.push(sum / f64::from(n.max(1)));
                (sum, n) = (0.0, 0);
            }
        }
        let least = paces.iter().skip(1).copied().fold(f64::MAX, f64::min);
        for (count, v) in slow.iter_mut().zip([3.0, 8.0, 15.0]) {
            *count += usize::from(least < v);
        }
        let from = if ramp {
            format!("{room:.0} m after a ramp")
        } else {
            "a lane drop".into()
        };
        let paces: Vec<String> = paces.iter().map(|p| format!("{p:.0}")).collect();
        println!("{least:4.1} m/s at least, {} at ({:.0}, {:.0}), lane {} of {}, {from}: {} m/s, {hard} brake hard, {} touch, lane {lane} way {}", seg.route, b.x, b.z, l.index + 1, seg.lanes_fwd.len(), paces.join(" "), met.len(), seg.way_id);
    }
    println!(
        "{} of {} places, {} under 3 m/s, {} under 8, {} under 15",
        ending.iter().skip(part).step_by(of).count(),
        ending.len(),
        slow[0],
        slow[1],
        slow[2]
    );
}

/// The lanes that stay empty as the map has another on top of them.
#[test]
#[ignore]
fn closed_lanes() {
    let Some(g) = downtown() else { return };
    let net = crate::net::Net::new(g.clone());
    let (mut n, mut long) = (0, 0.0);
    for (l, lane) in g.lanes.iter().enumerate().filter(|&(l, _)| net.closed[l]) {
        let s = &g.segments[lane.segment as usize];
        let p = lane.path[0];
        println!(
            "lane {l} {:?} {} of way {} {}, {:.0} m from ({:.0}, {:.0})",
            s.class,
            lane.index + 1,
            s.way_id,
            s.name,
            lane.length,
            p.x,
            p.z
        );
        (n, long) = (n + 1, long + lane.length);
    }
    println!("{n} lanes, {long:.0} m");
    let used = |l: LaneId| !net.closed[l as usize];
    for (a, b) in crate::net::stacked(&g) {
        if used(a) && used(b) {
            let [a, b] = [a, b].map(|l| {
                let s = &g.segments[g.lanes[l as usize].segment as usize];
                let p = g.lanes[l as usize].path[0];
                format!(
                    "lane {l} of way {} {} from ({:.0}, {:.0})",
                    s.way_id, s.name, p.x, p.z
                )
            });
            println!("still on one another: {a} and {b}");
        }
    }
}
