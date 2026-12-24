//! Task 13: following, signals, spawning.

use super::*;
use crate::personality::Personality;
use crate::vehicle::{Cause, Edge, Hold};
use crate::Kind;
use pitstop_map::fixtures::grid_city;
use pitstop_map::graph::{ConnId, Connection, Control, LaneId, Light, Turn};
use std::sync::Arc;

#[test]
fn follows_without_touching() {
    let mut sim = manual(grid_city(3));
    let lane = sim.net.g.segments[0].lanes_fwd[0];
    let slow = Personality {
        speed: 0.3,
        ..Personality::new(0.0, 0.5)
    };
    sim.add(lane, 60.0, 3.0, Kind::Sedan, slow);
    sim.add(lane, 20.0, 11.0, Kind::Pickup, Personality::new(0.0, 0.5));
    run(&mut sim, 0.0, 20.0, &player_at(-500.0, -500.0), |sim, t| {
        assert_eq!(overlapping(sim.vehicles()), None, "at {t:.2} s");
    });
    assert!(sim.vehicles()[1].speed < 5.0);
}

#[test]
fn level_none_is_empty() {
    let mut sim = TrafficSim::new(Arc::new(grid_city(6)), config(TrafficLevel::None));
    run(&mut sim, 0.0, 60.0, &player_at(60.0, 60.0), |sim, _| {
        assert!(sim.vehicles().is_empty());
    });
}

#[test]
fn count_never_exceeds_max() {
    let cfg = TrafficConfig {
        level: TrafficLevel::Heavy,
        max_vehicles: 20,
        ..TrafficConfig::default()
    };
    let mut sim = TrafficSim::new(Arc::new(grid_city(6)), cfg);
    let mut most = 0;
    run(&mut sim, 0.0, 60.0, &player_at(60.0, 60.0), |sim, _| {
        most = most.max(sim.vehicles().len());
        assert!(sim.vehicles().len() <= 20);
    });
    assert_eq!(most, 20);
}

#[test]
fn same_seed_same_run() {
    let poses = || {
        let mut sim = TrafficSim::new(Arc::new(grid_city(4)), config(TrafficLevel::Real));
        run(&mut sim, 0.0, 30.0, &player_at(60.0, 60.0), |_, _| {});
        let cars = sim.vehicles();
        assert!(!cars.is_empty());
        cars.iter()
            .map(|v| (v.id, v.pos, v.yaw))
            .collect::<Vec<_>>()
    };
    assert_eq!(poses(), poses());
}

#[test]
fn looking_only_near_the_player_changes_no_car() {
    let cars = |graph: RoadGraph| {
        let mut sim = TrafficSim::new(Arc::new(graph), config(TrafficLevel::Heavy));
        run(&mut sim, 0.0, 10.0, &player_at(-600.0, -500.0), |_, _| {});
        let cars = sim.vehicles().iter();
        cars.map(|v| (v.id, v.pos)).collect::<Vec<_>>()
    };
    let all = cars(grid_city(20));
    assert!(!all.is_empty());
    assert_eq!(all, cars(grid_city(20).file()));
}

/// Real traffic comes and goes with the hour and queues in the evening. The
/// other levels are as full at three at night as in the afternoon.
#[test]
fn only_real_traffic_follows_the_hour() {
    use crate::spawn::density;
    use TrafficLevel::{Heavy, Light, None, Real};
    let at = |level, hour| density(RoadClass::Arterial, hour, level);
    for level in [None, Light, Heavy] {
        assert_eq!(at(level, 3.0), at(level, 14.0));
        assert_eq!(at(level, 3.0), at(level, 17.5));
    }
    assert!(at(Real, 3.0) < 0.1 * at(Real, 14.0) && at(Real, 14.0) < at(Real, 17.0));
    assert!(at(Light, 14.0) < at(Real, 14.0) && at(Real, 17.0) < at(Heavy, 17.0));
    let mut sim = manual(two_lane_road());
    for (level, rush) in [(Real, 1.0), (Heavy, 0.0)] {
        sim.set_level(level);
        sim.step(DT, 0.0, 17.5, &player_far());
        assert_eq!(sim.busy, rush, "{level:?}");
    }
}

#[test]
fn ten_minutes_no_collisions() {
    let mut sim = TrafficSim::new(Arc::new(grid_city(6)), config(TrafficLevel::Real));
    let mut most = 0;
    run(&mut sim, 0.0, 600.0, &player_at(60.0, 60.0), |sim, t| {
        most = most.max(sim.vehicles().len());
        assert_eq!(overlapping(sim.vehicles()), None, "at {t:.2} s");
    });
    assert!(most > 50, "only {most} cars");
}

#[test]
fn a_turning_car_waits_while_its_turn_is_held_and_goes_when_it_clears() {
    let graph = grid_city(2);
    // A left or right turn into the middle crossing, from the west.
    let (lane, turn) = graph
        .lanes
        .iter()
        .enumerate()
        .flat_map(|(l, lane)| lane.outgoing.iter().map(move |&c| (l as LaneId, c)))
        .find(|&(_, c)| {
            let conn = &graph.connections[c as usize];
            let at = graph.nodes[conn.node as usize].pos;
            at.length() < 1.0 && conn.turn != Turn::Straight
        })
        .unwrap();
    let len = graph.lanes[lane as usize].length as f64;
    let mut sim = manual(graph);
    let id = place(&mut sim, lane, len - 40.0, 8.0, calm(), Some(turn));
    sim.hold(&[turn]);
    let player = PlayerObs::default();
    let on_turn = |sim: &TrafficSim| matches!(car(sim, id).d.edge, Edge::Conn(c) if c == turn);
    for k in 0..900 {
        sim.step(DT, f64::from(k) * DT, HOUR, &player);
        assert!(!on_turn(&sim), "took the held turn at {k}");
    }
    assert!(car(&sim, id).speed < 0.1, "still moving");
    sim.hold(&[]);
    let mut went = false;
    for k in 900..1800 {
        sim.step(DT, f64::from(k) * DT, HOUR, &player);
        went |= on_turn(&sim) || car(&sim, id).d.edge != Edge::Lane(lane);
    }
    assert!(went, "never went once the turn was clear");
}

/// A crossing is another car's as soon as the one on it is past its way, and
/// not while its tail still stands there.
#[test]
fn a_crossing_is_free_once_the_car_on_it_is_past() {
    let graph = grid_city(2);
    let node = graph.signals[0].node;
    let straight = |way: DVec3| {
        let is = |c: &Connection| {
            let along = (c.path[c.path.len() - 1] - c.path[0]).normalize();
            c.node == node && c.turn == Turn::Straight && along.dot(way) > 0.9
        };
        graph.connections.iter().position(is).unwrap() as ConnId
    };
    let (east, south) = (straight(DVec3::X), straight(DVec3::Z));
    // The one going east holds the crossing with its front so far along it.
    let taken = |front: f64| {
        let mut sim = manual(graph.clone());
        let lane = graph.connections[east as usize].from;
        place(&mut sim, lane, 60.0, 0.0, calm(), None);
        sim.holders[east as usize] = 1;
        let (len, leave) = (sim.net.len(Edge::Conn(east)), sim.net.leave[east as usize]);
        let v = &mut sim.vehicles[0];
        (v.d.edge, v.d.s) = (Edge::Conn(east), front);
        v.d.held.push(Hold {
            conn: east,
            enter: 0.0,
            leave: leave + f64::from(v.length),
        });
        assert!(leave > len, "let go with its tail on the crossing");
        sim.step(DT, 0.0, HOUR, &player_far());
        sim.taken(east, south, 0)
    };
    // The ways cross about 6.4 m along, and a car is 4.7 m long.
    assert!(taken(1.0) && taken(7.0) && taken(12.0));
    assert!(!taken(14.5));
}

/// A car too far off to mind another as the crow flies is not looked up along
/// its route: no route is shorter.
#[test]
fn no_way_to_a_spot_is_shorter_than_the_straight_line() {
    let mut sim = TrafficSim::new(Arc::new(grid_city(6)), config(TrafficLevel::Heavy));
    let mut rng = fastrand::Rng::with_seed(5);
    let mut checked = 0;
    run(&mut sim, 0.0, 60.0, &player_at(60.0, 60.0), |sim, t| {
        let lane = rng.u32(..sim.net.g.lanes.len() as u32);
        let s = rng.f64() * sim.net.len(Edge::Lane(lane));
        let at = sim.net.at(Edge::Lane(lane), s).0;
        for v in sim.vehicles() {
            let here = v.d.edge == Edge::Lane(lane);
            if let Some(d) = sim.until(v, lane).filter(|_| !here) {
                let line = crate::spawn::beeline(v, at);
                assert!(line <= d + s + 1e-6, "{line} over {} at {t:.1} s", d + s);
                checked += 1;
            }
        }
    });
    assert!(checked > 1000, "only {checked}");
}

/// A driver who has stood at a line for 40 s with the way on full takes
/// another that is open; one who has not waits.
#[test]
fn a_driver_takes_another_way_when_its_own_stays_full() {
    let mut graph = grid_city(2);
    // No light, so that nothing but the full road holds the car.
    let node = graph.signals[0].node;
    graph.nodes[node as usize].control = Control::None;
    let on = |c: &Connection| c.node == node && c.turn == Turn::Straight;
    let straight = graph.connections.iter().position(on).unwrap() as ConnId;
    let (lane, to) = {
        let c = &graph.connections[straight as usize];
        (c.from, c.to)
    };
    let mut sim = manual(graph);
    let id = place(&mut sim, lane, 95.0, 5.0, calm(), Some(straight));
    // Cars that stand for good, right after the crossing.
    let stands = Personality {
        speed: 0.0,
        ..calm()
    };
    place(&mut sim, to, 6.0, 0.0, stands, None);
    let mut left = None;
    run(&mut sim, 0.0, 60.0, &player_far(), |sim, t| {
        match car(sim, id).d.edge {
            Edge::Conn(c) => {
                assert_ne!(c, straight, "drove into a full road");
                left = left.or(Some(t));
            }
            Edge::Lane(_) => {}
        }
        assert_eq!(overlapping(sim.vehicles()), None, "at {t:.1} s");
    });
    let left = left.expect("never left");
    assert!((40.0..50.0).contains(&left), "at {left:.1} s");
}

/// Two cars do not wait for each other: one that stands behind another is not
/// in its way, though it already holds the crossing whose path comes near.
#[test]
fn a_car_that_waits_for_another_is_not_in_its_way() {
    let graph = grid_city(2);
    let conn = graph.signals[0].phases[0].connections[0];
    let lane = graph.connections[conn as usize].from;
    let mut sim = manual(graph);
    let first = place(&mut sim, lane, 60.0, 0.0, calm(), None);
    place(&mut sim, lane, 40.0, 0.0, calm(), None);
    let len = sim.net.len(Edge::Conn(conn));
    let v = &mut sim.vehicles[1];
    (v.d.edge, v.d.s) = (Edge::Conn(conn), 5.0);
    v.d.held.push(Hold {
        conn,
        enter: 0.0,
        leave: len + 5.0,
    });
    sim.holders[conn as usize] = 1;
    sim.step(DT, 0.0, HOUR, &player_far());
    sim.vehicles[1].speed = 0.0;
    sim.vehicles[1].d.cause = Cause::Nothing;
    assert!(sim.in_use(conn, len, 0));
    sim.vehicles[1].d.cause = Cause::Car(first);
    assert!(!sim.in_use(conn, len, 0));
}

#[test]
fn stops_at_red() {
    let graph = Arc::new(grid_city(6));
    let mut sim = TrafficSim::new(graph.clone(), config(TrafficLevel::Real));
    let player = player_at(60.0, 60.0);
    let mut was = Vec::new();
    let mut checked = 0;
    for k in 0..300 * 60 {
        let t = f64::from(k) * DT;
        was.clear();
        was.extend(sim.vehicles().iter().map(|v| (v.id, v.d.edge)));
        sim.step(DT, t, HOUR, &player);
        for v in sim.vehicles() {
            let Edge::Conn(c) = v.d.edge else { continue };
            let entered = was
                .iter()
                .any(|&(id, e)| id == v.id && matches!(e, Edge::Lane(_)));
            let node = graph.connections[c as usize].node;
            if let (true, Control::Signal(s)) = (entered, graph.nodes[node as usize].control) {
                // A car too close to stop when yellow ends goes on: it was
                // yellow when the car last could.
                let light = graph.signals[s as usize].light(c, t - 0.6);
                assert_ne!(light, Light::Red, "car {} entered on red at {t:.2} s", v.id);
                checked += 1;
            }
        }
    }
    assert!(checked > 200, "only {checked} entries");
}

#[test]
fn keeps_under_limit() {
    let mut sim = TrafficSim::new(Arc::new(grid_city(6)), config(TrafficLevel::Real));
    let (mut sum, mut n) = (0.0, 0);
    run(&mut sim, 0.0, 300.0, &player_at(60.0, 60.0), |sim, t| {
        for v in sim.vehicles() {
            let Edge::Lane(_) = v.d.edge else { continue };
            let to_end = sim.net.len(v.d.edge) - v.d.s;
            // Free flow: nothing ahead before the end of the lane, so no red light either.
            let free = v.d.room > to_end.max(80.0);
            if t > 30.0 && free && to_end > 50.0 && v.d.acc.abs() < 0.2 {
                sum += v.speed / sim.net.limit(v.d.edge, v.d.s);
                n += 1;
            }
        }
    });
    let mean = sum / f64::from(n);
    assert!(n > 1000, "only {n} free-flow samples");
    assert!(
        (0.9..1.1).contains(&mean),
        "mean free-flow speed is {mean} of the limit"
    );
}

/// A benchmark, not run in CI:
/// `cargo test --release -p pitstop-traffic steps_fast -- --ignored --nocapture`
#[test]
#[ignore]
fn steps_fast() {
    let cfg = TrafficConfig {
        level: TrafficLevel::Heavy,
        radius_m: 900.0,
        max_vehicles: 300,
        seed: 7,
    };
    let mut sim = TrafficSim::new(Arc::new(grid_city(10)), cfg);
    let player = player_at(60.0, 60.0);
    run(&mut sim, 0.0, 30.0, &player, |_, _| {});
    let steps = 6000;
    let start = std::time::Instant::now();
    run(&mut sim, 30.0, f64::from(steps) * DT, &player, |_, _| {});
    let per_step = start.elapsed() / steps;
    println!("{} cars: {per_step:?} per step", sim.vehicles().len());
    assert_eq!(sim.vehicles().len(), 300);
}

#[test]
fn sees_a_red_light_across_short_lanes() {
    let n = 24;
    let mut sim = manual(chain_to_red(n, 5.0));
    let id = place(&mut sim, 0, 4.7, 13.0, calm(), Some(0));
    let (mut hardest, mut events) = (0.0_f64, Vec::new());
    for k in 0..60 * 30 {
        events.extend_from_slice(sim.step(DT, f64::from(k) * DT, HOUR, &player_far()));
        let v = car(&sim, id);
        hardest = hardest.max(-v.d.acc);
        assert_ne!(v.d.edge, Edge::Conn(n - 1), "ran the red light");
    }
    let v = car(&sim, id);
    let to_line = sim.net.len(v.d.edge) - v.d.s;
    assert_eq!(v.d.edge, Edge::Lane(n - 1));
    assert!(
        v.speed < 0.1 && to_line < 4.0,
        "{to_line:.2} m short going {:.2} m/s",
        v.speed
    );
    assert!(hardest < 3.0, "braked at {hardest:.2} m/s²");
    assert!(events.is_empty(), "{events:?}");
}
