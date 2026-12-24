//! Task 14: lane changes, yielding, the player.

use super::*;
use crate::net::flat;
use crate::personality::Personality;
use crate::vehicle::Edge;
use crate::{Blinker, Event};
use pitstop_map::fixtures::grid_city;
use pitstop_map::graph::{Control, Turn};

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

/// A car at 11 m/s in the right lane, and the player cutting in `gap` meters
/// ahead at 6 m/s: the events over three seconds, and whether they touched.
fn cut_in(gap: f64) -> (Vec<Event>, bool) {
    let mut sim = manual(two_lane_road());
    let id = place(&mut sim, 1, 50.0, 11.0, calm(), None);
    let mut player = player_east(50.0 + gap + 2.3, 1.65, 6.0);
    let (mut events, mut touched) = (Vec::new(), false);
    for k in 0..180 {
        events.extend_from_slice(sim.step(DT, f64::from(k) * DT, HOUR, &player));
        player.pos += player.vel * DT;
        touched |= boxes_overlap(body(car(&sim, id)), player_box(&player));
    }
    (events, touched)
}

#[test]
fn brakes_for_cut_in() {
    let (events, touched) = cut_in(8.0);
    assert!(events.contains(&Event::HardBrake(0)), "{events:?}");
    assert!(!events.contains(&Event::Honk(0)), "{events:?}");
    assert!(!touched);
}

#[test]
fn honks_when_cut_off() {
    let (events, touched) = cut_in(4.0);
    assert!(events.contains(&Event::Honk(0)), "{events:?}");
    assert!(!touched);
}

/// A car in the right lane with the player just ahead in the left lane,
/// signalling right: the gap from the car to the player now and after 3 s,
/// and the events.
fn merge(me: Personality) -> (f64, f64, Vec<Event>) {
    let mut sim = manual(two_lane_road());
    let id = place(&mut sim, 1, 100.0, 12.0, me, None);
    let mut player = PlayerObs {
        signal_right: true,
        ..player_east(100.0 + 2.0 + 2.3, -1.65, 12.0)
    };
    let gap = |sim: &TrafficSim, p: &PlayerObs| {
        let v = car(sim, id);
        p.pos.x - p.half_extents.z - (v.pos.x + f64::from(v.length) / 2.0)
    };
    let before = gap(&sim, &player);
    let mut events = Vec::new();
    for k in 0..180 {
        events.extend_from_slice(sim.step(DT, f64::from(k) * DT, HOUR, &player));
        player.pos += player.vel * DT;
    }
    (before, gap(&sim, &player), events)
}

#[test]
fn signal_opens_gap() {
    let (before, after, events) = merge(calm());
    assert!(after > before + 1.0, "calm: {before:.2} m to {after:.2} m");
    assert_eq!(events, [Event::Flash(0)]);
    let (before, after, events) = merge(aggressive());
    assert!(after <= before, "aggressive: {before:.2} m to {after:.2} m");
    assert!(events.is_empty());
}

#[test]
fn passes_a_slow_car() {
    let mut sim = manual(two_lane_road());
    let slow = Personality {
        speed: 0.3,
        ..calm()
    };
    let slow = place(&mut sim, 1, 150.0, 4.0, slow, None);
    let fast = place(&mut sim, 1, 60.0, 12.0, calm(), None);
    let mut signalled = false;
    run(&mut sim, 0.0, 25.0, &player_far(), |sim, t| {
        assert_eq!(overlapping(sim.vehicles()), None, "at {t:.2} s");
        signalled |= car(sim, fast).signal == Blinker::Left;
    });
    let (slow, fast) = (car(&sim, slow), car(&sim, fast));
    assert!(
        fast.pos.x > slow.pos.x + 10.0,
        "{} behind {}",
        fast.pos.x,
        slow.pos.x
    );
    assert!(fast.pos.z < 0.0 && signalled);
}

#[test]
fn bumped_car_recovers() {
    let mut sim = manual(two_lane_road());
    let id = place(&mut sim, 1, 100.0, 8.0, calm(), None);
    run(&mut sim, 0.0, 1.0, &player_far(), |_, _| {});
    // Shoved sideways at 3 m/s.
    let at = car(&sim, id).pos;
    sim.bump_at(id, DVec3::new(0.0, 0.0, 4500.0), at);
    let (mut off, mut stopped, mut moved) = (0.0_f64, None, None);
    run(&mut sim, 1.0, 20.0, &player_far(), |sim, t| {
        let v = car(sim, id);
        off = off.max((v.pos.z - 1.65).abs());
        if v.speed == 0.0 && stopped.is_none() {
            stopped = Some(t);
        }
        if v.speed > 0.0 && stopped.is_some() && moved.is_none() {
            moved = Some(t);
        }
    });
    assert!(off > 1.0, "only {off:.2} m off the lane");
    let waited = moved.unwrap() - stopped.unwrap();
    assert!((4.9..5.2).contains(&waited), "waited {waited:.2} s");
    let v = car(&sim, id);
    assert!(
        (v.pos.z - 1.65).abs() < 0.01 && v.speed > 5.0,
        "at z {:.2}",
        v.pos.z
    );
}

/// A car held up by a slow one goes round it, but not in front of somebody who
/// comes from behind at 170 mph, in its lane or the next. One coming the other
/// way, or no faster than the car, keeps it from nothing.
#[test]
fn nobody_moves_over_in_front_of_a_fast_car() {
    // Whether it moved over within 4 s, and if so whether the player, from `x`
    // on, was past it by then.
    let after = |x: f64, z: f64, speed: f64| {
        let mut sim = manual(two_lane_road());
        place(&mut sim, 1, 460.0, 5.0, calm(), None);
        let id = place(&mut sim, 1, 400.0, 13.0, calm(), None);
        let mut player = player_east(x, z, speed);
        for k in 0..240 {
            sim.step(DT, f64::from(k) * DT, HOUR, &player);
            player.pos += player.vel * DT;
            let v = car(&sim, id);
            if v.d.from_lane.is_some() {
                return Some(player.pos.x > v.pos.x);
            }
        }
        None
    };
    assert!(after(-5000.0, 1.65, 0.0).is_some(), "alone");
    for z in [-1.65, 1.65] {
        assert_ne!(after(130.0, z, 76.0), Some(false), "in front of one at {z}");
        assert!(after(330.0, z, 13.0).is_some(), "for one as fast as itself");
    }
    assert!(after(900.0, -1.65, -60.0).is_some(), "for one coming at it");
}

/// A player who runs into a car and stays on the throttle behind it keeps it
/// from nothing: it waits its time and drives off.
#[test]
fn a_car_the_player_leans_on_drives_off() {
    let mut sim = manual(two_lane_road());
    let id = place(&mut sim, 1, 60.0, 0.0, calm(), None);
    run(&mut sim, 0.0, DT, &player_far(), |_, _| {});
    let from = car(&sim, id).pos;
    sim.bump_at(id, DVec3::new(3000.0, 0.0, 0.0), from);
    // About 4,000 N, passed on when it comes to a tenth of a meter a second.
    for k in 0..600 {
        if k % 3 == 0 {
            let at = car(&sim, id).pos;
            sim.bump_at(id, DVec3::new(200.0, 0.0, 0.0), at);
        }
        run(&mut sim, f64::from(k) * DT, DT, &player_far(), |_, _| {});
    }
    let gone = car(&sim, id).pos.x - from.x;
    assert!(gone > 15.0, "{gone:.1} m on after 10 s");
}

#[test]
fn two_way_stop_lets_the_major_road_flow() {
    // The middle of the grid becomes a two-way stop: east-west runs on and
    // north-south stops.
    let mut g = grid_city(2);
    let node = 4;
    g.nodes[node].control = Control::Stop;
    for k in 0..g.connections.len() {
        let c = &g.connections[k];
        let p = &g.lanes[c.from as usize].path;
        let north_south = (p[1] - p[0]).x.abs() < 1.0;
        g.connections[k].stop = c.node as usize == node && north_south;
    }
    let mut sim = manual(g);
    let g = sim.net.g.clone();
    let lanes = sim.net.node_in[node].clone();
    let heading =
        |l: LaneId| flat(g.lanes[l as usize].path[1] - g.lanes[l as usize].path[0]).normalize();
    let straight = |l: LaneId| {
        let out = &g.lanes[l as usize].outgoing;
        *out.iter()
            .find(|&&c| g.connections[c as usize].turn == Turn::Straight)
            .unwrap()
    };
    let east = *lanes.iter().find(|&&l| heading(l).x > 0.9).unwrap();
    let south = *lanes.iter().find(|&&l| heading(l).y > 0.9).unwrap();
    let (major, minor) = (straight(east), straight(south));
    let len = sim.net.len(Edge::Lane(east));
    let waiting = place(&mut sim, south, len - 3.0, 0.0, calm(), Some(minor));
    let flowing: Vec<u32> = [24.0, 54.0, 84.0]
        .map(|ahead| place(&mut sim, east, len - ahead, 11.0, calm(), Some(major)))
        .into();
    let (mut slowest, mut crossed, mut waited) = (f64::INFINITY, Vec::new(), None);
    run(&mut sim, 0.0, 25.0, &player_far(), |sim, t| {
        assert_eq!(overlapping(sim.vehicles()), None, "at {t:.2} s");
        for &id in &flowing {
            let v = car(sim, id);
            if v.d.edge == Edge::Lane(east) && sim.net.len(v.d.edge) - v.d.s < 40.0 {
                slowest = slowest.min(v.speed);
            }
            if v.d.edge == Edge::Conn(major) && !crossed.contains(&id) {
                crossed.push(id);
            }
        }
        let v = car(sim, waiting);
        if v.d.edge == Edge::Conn(minor) && waited.is_none() {
            waited = Some((t, crossed.len()));
        }
    });
    assert!(slowest > 9.0, "the major road slowed to {slowest:.2} m/s");
    assert_eq!(waited.map(|(_, n)| n), Some(3), "crossed before the gap");
}

#[test]
fn a_stop_sign_waits_for_the_player_on_the_major_road() {
    // The two-way stop above, with the player driving east through it at
    // 11 m/s and a car waiting at the stop line to cross its path.
    let mut g = grid_city(2);
    let node = 4;
    g.nodes[node].control = Control::Stop;
    for k in 0..g.connections.len() {
        let c = &g.connections[k];
        let p = &g.lanes[c.from as usize].path;
        let north_south = (p[1] - p[0]).x.abs() < 1.0;
        g.connections[k].stop = c.node as usize == node && north_south;
    }
    let mut sim = manual(g);
    let g = sim.net.g.clone();
    let lanes = sim.net.node_in[node].clone();
    let heading =
        |l: LaneId| flat(g.lanes[l as usize].path[1] - g.lanes[l as usize].path[0]).normalize();
    let east = *lanes.iter().find(|&&l| heading(l).x > 0.9).unwrap();
    let south = *lanes.iter().find(|&&l| heading(l).y > 0.9).unwrap();
    let minor = *g.lanes[south as usize]
        .outgoing
        .iter()
        .find(|&&c| g.connections[c as usize].turn == Turn::Straight)
        .unwrap();
    let len = sim.net.len(Edge::Lane(east));
    let line = sim.net.len(Edge::Lane(south)) - 3.0;
    let waiting = place(&mut sim, south, line, 0.0, calm(), Some(minor));
    let (start, dir) = sim.net.at(Edge::Lane(east), len - 40.0);
    let speed = 11.0;
    let player_at = |t: f64| PlayerObs {
        pos: start + dir * speed * t,
        vel: dir * speed,
        yaw: (-dir.x).atan2(-dir.z),
        half_extents: DVec3::new(0.9, 0.65, 2.26),
        ..Default::default()
    };
    // The minor road's path, where the player's crosses it.
    let across = g.connections[minor as usize].path[g.connections[minor as usize].path.len() / 2];
    let passed = (flat(across - start).dot(flat(dir)) + 2.26 + 1.0) / speed;
    let mut entered = None;
    for k in 0..(12.0 / DT) as usize {
        let t = k as f64 * DT;
        sim.step(DT, t, HOUR, &player_at(t));
        if car(&sim, waiting).d.edge == Edge::Conn(minor) && entered.is_none() {
            entered = Some(t);
        }
    }
    let entered = entered.expect("the car crosses once the player has passed");
    assert!(
        entered > passed,
        "crossed at {entered:.2} s, the player passed at {passed:.2} s"
    );
}

/// Somebody running a crossing at 170 mph hits nobody: a driver coming to it
/// from anywhere, patient or not, lets that one by and goes on.
#[test]
fn cars_let_somebody_through_a_crossing_at_170_mph() {
    let far = (1..20).map(|k| 4.0 * f64::from(k));
    let all = far.flat_map(|back| {
        [(true, calm()), (true, aggressive()), (false, calm())].map(|c| (back, c))
    });
    // Where one that does not wait would be on the crossing just then.
    let tight = (0..32).map(|k| (40.0 + 0.5 * f64::from(k), (false, aggressive())));
    let mut hits = Vec::new();
    for (back, (stop, me)) in all.chain(tight) {
        let mut g = grid_city(8);
        let node = 40;
        g.nodes[node].control = if stop {
            Control::AllWayStop
        } else {
            Control::None
        };
        for c in g.connections.iter_mut().filter(|c| c.node as usize == node) {
            c.stop = stop;
        }
        let mut sim = manual(g);
        let g = sim.net.g.clone();
        let toward = |way: DVec2| {
            let with = |l: &&LaneId| {
                let p = &g.lanes[**l as usize].path;
                flat(p[1] - p[0]).normalize().dot(way) > 0.9
            };
            *sim.net.node_in[node].iter().find(with).unwrap()
        };
        let (east, south) = (toward(DVec2::X), toward(DVec2::Y));
        let on = |c: &&ConnId| g.connections[**c as usize].turn == Turn::Straight;
        let c = *g.lanes[south as usize].outgoing.iter().find(on).unwrap();
        let s = sim.net.len(Edge::Lane(south)) - back;
        let id = place(
            &mut sim,
            south,
            s,
            if back < 20.0 { 5.0 } else { 11.0 },
            me,
            Some(c),
        );
        let z = sim.net.at(Edge::Lane(east), 0.0).0.z;
        let mut player = player_east(-440.0, z, 76.0);
        for k in 0..1500 {
            sim.step(DT, f64::from(k) * DT, HOUR, &player);
            player.pos += player.vel * DT;
            if boxes_overlap(body(car(&sim, id)), player_box(&player)) {
                hits.push((stop, back));
                break;
            }
        }
        let across = car(&sim, id).pos.z > 0.0 || !hits.is_empty();
        assert!(across, "never crossed from {back} m, stop {stop}");
    }
    assert!(hits.is_empty(), "{hits:?}");
}

/// A car driving to the end of the two-lane road, a dead end, with the
/// player facing west at `x`. Returns, for each second, whether the car is
/// still there and how far it is from the end.
fn to_the_end(sim: &mut TrafficSim, t0: f64, secs: u32, player: &PlayerObs) -> Vec<Option<f64>> {
    let mut seen = Vec::new();
    for k in 0..secs * 60 {
        sim.step(DT, t0 + f64::from(k) * DT, HOUR, player);
        if k % 60 == 59 {
            seen.push(sim.vehicles().first().map(|v| 600.0 - v.d.s));
        }
    }
    seen
}

#[test]
fn cars_drive_on_where_the_freeway_leaves_the_map() {
    let mut graph = two_lane_road();
    graph.segments[0].class = RoadClass::Motorway;
    graph.segments[0].speed_limit = 29.0;
    let cfg = TrafficConfig {
        level: TrafficLevel::None,
        radius_m: 5000.0,
        ..TrafficConfig::default()
    };
    let mut sim = TrafficSim::new(Arc::new(graph), cfg);
    sim.add(0, 400.0, 28.0, crate::Kind::Sedan, calm());
    let (mut slowest, mut last) = (f64::MAX, 0.0);
    // From beside the end of the road.
    run(&mut sim, 0.0, 10.0, &player_at(600.0, 20.0), |sim, _| {
        for v in sim.vehicles() {
            (slowest, last) = (slowest.min(v.speed), v.d.s);
        }
    });
    assert!(sim.vehicles().is_empty());
    assert!(
        slowest > 25.0 && last > 595.0,
        "{slowest:.1} m/s, {last:.0} m"
    );
}

#[test]
fn dead_ends_empty_out_of_sight() {
    let cfg = TrafficConfig {
        level: TrafficLevel::None,
        radius_m: 5000.0,
        ..TrafficConfig::default()
    };
    let facing_west = |x: f64| PlayerObs {
        yaw: std::f64::consts::FRAC_PI_2,
        ..player_at(x, 0.0)
    };
    // Unseen, the car is gone once it reaches the end.
    let mut sim = TrafficSim::new(Arc::new(two_lane_road()), cfg);
    sim.add(1, 520.0, 12.0, crate::Kind::Sedan, calm());
    let seen = to_the_end(&mut sim, 0.0, 15, &facing_west(-200.0));
    assert_eq!(seen.last(), Some(&None), "{seen:?}");
    // Watched, it stops at the end and waits, then goes once out of sight.
    let mut sim = TrafficSim::new(Arc::new(two_lane_road()), cfg);
    sim.add(1, 520.0, 12.0, crate::Kind::Sedan, calm());
    let seen = to_the_end(&mut sim, 0.0, 30, &facing_west(700.0));
    let left = seen
        .last()
        .copied()
        .flatten()
        .expect("removed while in sight");
    assert!(left < 4.0, "{left:.2} m from the end");
    let looking_away = PlayerObs {
        yaw: -std::f64::consts::FRAC_PI_2,
        ..facing_west(700.0)
    };
    assert_eq!(to_the_end(&mut sim, 30.0, 1, &looking_away), [None]);
}

/// Runs `sim` for `secs` seconds around the player's car standing still, and
/// returns how far car `id`'s front is from its box along the road east.
fn stand(sim: &mut TrafficSim, id: u32, player: &PlayerObs, secs: f64) -> f64 {
    let along = if player.yaw == 0.0 {
        player.half_extents.x
    } else {
        player.half_extents.z
    };
    run(sim, 0.0, secs, player, |sim, t| {
        assert_eq!(overlapping(sim.vehicles()), None, "at {t:.1} s");
        for v in sim.vehicles() {
            let touching = (v.pos.y - player.pos.y).abs() < 2.0;
            let hit = touching && boxes_overlap(body(v), player_box(player));
            assert!(!hit, "car {} touches the player at {t:.1} s", v.id);
        }
    });
    let v = car(sim, id);
    player.pos.x - along - (v.pos.x + f64::from(v.length) / 2.0)
}

#[test]
fn a_car_on_a_deck_ignores_the_player_under_it() {
    let mut sim = manual(two_lane_road());
    let id = place(&mut sim, 1, 50.0, 12.0, calm(), None);
    let mut player = player_at(150.0, 1.65);
    player.pos.y = -6.0;
    run(&mut sim, 0.0, 10.0, &player, |sim, t| {
        let speed = car(sim, id).speed;
        assert!(speed > 11.0, "{speed:.1} m/s at {t:.1} s");
    });
    assert!(car(&sim, id).pos.x > 165.0);
}

/// Behind a player standing across a ramp with one lane, the cars back up
/// one after the other until it can turn.
#[test]
fn cars_back_away_from_a_player_across_a_ramp() {
    let mut g = two_lane_road();
    g.segments[0].class = RoadClass::Ramp;
    g.segments[0].lanes_fwd = vec![1];
    let mut sim = manual(g);
    let ids = [180.0, 172.0, 164.0].map(|s| place(&mut sim, 1, s, 0.0, calm(), None));
    let gap = stand(&mut sim, ids[0], &player_at(182.5, 1.65), 20.0);
    assert!(gap > 7.0, "only {gap:.1} m of room");
}

#[test]
fn a_car_goes_round_a_stopped_player() {
    let mut sim = manual(two_lane_road());
    let id = place(&mut sim, 1, 60.0, 12.0, calm(), None);
    let past = -stand(&mut sim, id, &player_east(150.0, 1.65, 0.0), 40.0);
    assert!(past > 10.0, "{past:.1} m past the player");
}

/// A player waiting at a light like everyone else is not backed away from.
#[test]
fn a_queue_at_a_light_holds_still() {
    let mut sim = manual(chain_to_red(2, 120.0));
    let id = place(&mut sim, 1, 60.0, 10.0, calm(), Some(1));
    let line = sim.net.g.lanes[1].path[1].x;
    let player = player_east(line - 4.0, 1.65, 0.0);
    let early = stand(&mut sim, id, &player, 15.0);
    let late = stand(&mut sim, id, &player, 15.0);
    assert!(
        early < 4.0 && (early - late).abs() < 0.1,
        "{early:.1} m then {late:.1} m"
    );
}

/// A car that a player ran into at a light, knocked past the line, drives on
/// when the light turns green: it does not back away from the player who
/// stands against it, by then where it waited itself.
#[test]
fn a_struck_car_does_not_back_into_the_player_behind_it() {
    let mut g = chain_to_red(1, 120.0);
    g.signals[0].phases[0].connections = vec![0];
    g.signals[0].offset = 5.0;
    let mut sim = manual(g);
    let id = place(&mut sim, 0, 119.0, 0.0, calm(), Some(0));
    run(&mut sim, 5.0, 1.0, &player_far(), |_, _| {});
    let at = car(&sim, id).pos;
    sim.bump_at(id, DVec3::new(8000.0, 0.0, 0.0), at);
    run(&mut sim, 6.0, 1.5, &player_far(), |_, _| {});
    let v = car(&sim, id);
    let at = v.pos.x;
    assert!(at + f64::from(v.length) / 2.0 > 121.0, "not past the line");
    let player = player_east(at - f64::from(v.length) / 2.0 - 2.31, 1.65, 0.0);
    run(&mut sim, 7.5, 60.0, &player, |sim, t| {
        let x = sim.vehicles().iter().find(|v| v.id == id).map(|v| v.pos.x);
        assert!(x.is_none_or(|x| x > at - 0.01), "back to {x:?} at {t:.1} s");
    });
    assert!(
        sim.vehicles().iter().all(|v| v.pos.x > at + 20.0),
        "never left"
    );
}

/// A car makes way for one backing up ahead of it, but not onto the player
/// standing behind it, however far to its side.
#[test]
fn a_car_does_not_back_into_the_player() {
    let mut sim = manual(two_lane_road());
    let ahead = place(&mut sim, 1, 106.0, 0.0, calm(), None);
    let id = place(&mut sim, 1, 100.0, 0.0, calm(), None);
    run(&mut sim, 0.0, DT, &player_far(), |_, _| {});
    let find = |id| sim.vehicles.iter().position(|v| v.id == id).unwrap();
    let (i, first) = (find(id), find(ahead));
    sim.vehicles[first].d.back = 1.5;
    let rear = 100.0 - f64::from(sim.vehicles[i].length);
    let mut back = |player: &PlayerObs| {
        let ahead = (1.0, crate::vehicle::Cause::Car(ahead));
        sim.things = vec![*player];
        sim.make_way(i, 1.0, 0, None, ahead).1
    };
    assert!(back(&player_far()) > 0.0);
    assert!(back(&player_east(rear - 8.0, 1.65, 0.0)) > 0.0);
    for aside in [-1.7, -0.9, 0.0, 0.9, 1.7] {
        let player = player_east(rear - 2.31, 1.65 + aside, 0.0);
        assert_eq!(back(&player), 0.0, "{aside} m to its side");
    }
}
