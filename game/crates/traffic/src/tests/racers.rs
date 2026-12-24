//! Several racers at once: the drivers look out for each of them.

use super::*;
use crate::react::covers;
use crate::spawn::visible;
use crate::vehicle::Edge;
use crate::Racer;
use pitstop_map::fixtures::grid_city;

/// A car goes round whichever racer stands in its way and is hit by whichever
/// one is there, wherever that one is in the list.
#[test]
fn drivers_see_every_racer() {
    for k in 0..3 {
        let mut racers = [0, 1, 2].map(|who| Racer {
            who,
            car: player_far(),
        });
        racers[k].car = player_east(150.0, 1.65, 0.0);
        let mut sim = manual(two_lane_road());
        let id = place(&mut sim, 1, 60.0, 12.0, calm(), None);
        for step in 0..2400 {
            sim.step_for(DT, f64::from(step) * DT, HOUR, &racers);
            let hit = boxes_overlap(body(car(&sim, id)), player_box(&racers[k].car));
            assert!(!hit, "ran into racer {k}");
        }
        let past = car(&sim, id).pos.x - 150.0;
        assert!(past > 10.0, "{past:.1} m past racer {k}");
        // Hit by that one, off its middle, a car turns.
        let v = car(&sim, id);
        let (at, yaw, mass) = (v.pos, v.yaw, v.kind.mass());
        racers[k].car.pos = at + DVec3::new(-4.6, 0.0, 1.0);
        sim.make_room_for(&racers);
        sim.bump(id, DVec3::X * 9.0 * mass);
        sim.step_for(DT, 40.0, HOUR, &racers);
        assert!(car(&sim, id).yaw > yaw, "did not turn for racer {k}");
    }
}

/// Cars come and go around the player, and none comes where another racer sees
/// it, nor stays under one that is put somewhere.
#[test]
fn no_car_appears_before_a_racer() {
    let mut sim = TrafficSim::new(Arc::new(grid_city(12)), config(TrafficLevel::Heavy));
    let mut player = player_east(-300.0, 1.65, 14.0);
    let mut other = player_east(0.0, 121.65, 14.0);
    let mut known = 0;
    for k in 0..1200 {
        if k == 600 {
            // Put down on the car nearest to it.
            let near = |v: &&Vehicle| v.pos.distance(other.pos) as i64;
            other.pos = sim.vehicles().iter().min_by_key(near).unwrap().pos;
        }
        let racers = [(7, other), (0, player)].map(|(who, car)| Racer { who, car });
        sim.step_for(DT, f64::from(k) * DT, 14.0, &racers);
        let cars = sim.vehicles();
        let under = cars
            .iter()
            .filter(|v| covers(&other, other.pos, v.pos, 0.0));
        assert_eq!(under.count(), 0, "one under a racer at step {k}");
        for v in cars.iter().filter(|v| k > 0 && v.id >= known) {
            // It is put down by its front and has driven for a step since.
            let at = |r: &PlayerObs| v.pos + (v.pos - r.pos).normalize() * 3.0;
            let seen = [player, other].iter().any(|r| visible(r, at(r), false));
            assert!(!seen, "one came at {} in step {k}", v.pos);
        }
        known = cars.iter().map(|v| v.id + 1).max().unwrap_or(0).max(known);
        for r in [&mut player, &mut other] {
            r.pos += r.vel * DT;
        }
    }
    assert!(known > 60, "only {known} cars came");
}

/// Racers are known by their numbers: when one leaves the list or joins it, in
/// any order, only the one who joins counts as just put there.
#[test]
fn a_racer_who_leaves_or_joins_moves_nobody_else() {
    let mut sim = TrafficSim::new(Arc::new(grid_city(12)), config(TrafficLevel::Real));
    let mut put = |racers: &[Racer]| {
        let put = sim
            .take_in(racers)
            .iter()
            .map(|p| p.pos.x)
            .collect::<Vec<_>>();
        sim.step_for(DT, 0.0, 14.0, racers);
        put
    };
    let at = |who, x| Racer {
        who,
        car: player_east(x, 1.65, 0.0),
    };
    let [a, b, c] = [at(0, 0.0), at(1, 240.0), at(2, -240.0)];
    assert_eq!(put(&[a, b, c]), [0.0, 240.0, -240.0]);
    assert!(put(&[a, b, c]).is_empty());
    assert!(put(&[c, a]).is_empty());
    assert_eq!(put(&[b, c, a]), [240.0]);
}

/// A density of its own is the same at any level and hour, and gives the roads
/// back to both.
#[test]
fn a_density_of_its_own_stands_for_level_and_hour() {
    let mut sim = TrafficSim::new(Arc::new(grid_city(12)), config(TrafficLevel::Light));
    let wanted = |sim: &mut TrafficSim, level, hour: f32| {
        sim.set_level(level);
        sim.step(DT, 0.0, hour, &player_at(0.0, 0.0));
        (sim.spawn.pools[1].target, sim.busy)
    };
    let light = wanted(&mut sim, TrafficLevel::Light, 17.5).0;
    sim.set_density(Some(0.8));
    for (level, hour) in [(TrafficLevel::Real, 17.5), (TrafficLevel::None, 3.0)] {
        let (own, busy) = wanted(&mut sim, level, hour);
        assert!(
            (own - 2.0 * light).abs() < 1e-6 * light,
            "{own}, light {light}"
        );
        assert_eq!(busy, 0.0);
    }
    sim.set_density(None);
    assert_eq!(wanted(&mut sim, TrafficLevel::Light, 17.5).0, light);
}

/// Drivers go another way where the one they meant to take is shut, wait at the
/// line where it is the only one, and go on once it is open, whatever turns are
/// held for people meanwhile.
#[test]
fn a_shut_way_is_taken_by_nobody() {
    let run = |ways: usize, open: bool| {
        let mut g = grid_city(4);
        let node = 12;
        g.nodes[node].control = Control::None;
        let to = |c: &ConnId| g.connections[*c as usize].node as usize == node;
        let mut lanes = (0..).zip(&g.lanes);
        let lane = lanes.find(|(_, l)| l.outgoing.iter().any(to)).unwrap().0 as LaneId;
        let turns = |c: &ConnId| g.connections[*c as usize].turn != Turn::Straight;
        let mut out = g.lanes[lane as usize].outgoing.clone();
        out.sort_by_key(turns);
        let shut = out[0];
        g.lanes[lane as usize].outgoing = out[..ways].to_vec();
        let mut sim = manual(g);
        let s = sim.net.len(Edge::Lane(lane)) - 60.0;
        let id = place(&mut sim, lane, s, 10.0, calm(), Some(shut));
        sim.shut(&[shut]);
        let mut took = None;
        for k in 0..1800 {
            if open && k == 1200 {
                sim.shut(&[]);
            }
            sim.hold(&[]);
            sim.step(DT, f64::from(k) * DT, HOUR, &player_far());
            if let (Edge::Conn(c), None) = (car(&sim, id).d.edge, took) {
                took = Some((c == shut, k));
            }
        }
        took
    };
    assert!(
        matches!(run(3, false), Some((false, 0..1200))),
        "another way"
    );
    assert_eq!(run(1, false), None, "the only way");
    assert!(matches!(run(1, true), Some((true, 1200..))), "open again");
}

/// Filled anew with the same seed the roads have the same cars in the same
/// places, whatever was there before, and none of them on its way to a turn
/// that is shut.
#[test]
fn the_same_seed_fills_the_roads_the_same() {
    let mut sim = TrafficSim::new(Arc::new(grid_city(12)), config(TrafficLevel::Real));
    let player = player_east(0.0, 1.65, 0.0);
    let shut: Vec<ConnId> = (0..sim.net.g.connections.len() as ConnId)
        .step_by(3)
        .collect();
    let mut fill = |seed, secs| {
        run(&mut sim, 0.0, secs, &player, |_, _| {});
        sim.refill(seed, Some(0.7), &shut);
        assert!(sim.vehicles().is_empty() && sim.holders.iter().all(|&n| n == 0));
        sim.step(DT, 100.0, 14.0, &player);
        let bound = |v: &Vehicle| v.d.route.front().is_some_and(|c| shut.contains(c));
        let stuck = |v: &&Vehicle| bound(v) && v.d.route.len() > 0;
        let only = |v: &Vehicle| match v.d.edge {
            Edge::Lane(l) => sim.net.g.lanes[l as usize]
                .outgoing
                .iter()
                .all(|c| shut.contains(c)),
            Edge::Conn(_) => false,
        };
        assert!(sim.vehicles().iter().filter(stuck).all(only));
        let place = |v: &Vehicle| (v.kind, v.pos, v.speed);
        sim.vehicles().iter().map(place).collect::<Vec<_>>()
    };
    let first = fill(5, 10.0);
    assert!(first.len() > 50, "only {} cars", first.len());
    assert!(first == fill(5, 3.0) && first != fill(6, 3.0));
}

/// A car taken out is gone from the road with all it held, and says where it
/// was and how fast.
#[test]
fn a_car_can_be_taken_out() {
    let mut sim = TrafficSim::new(Arc::new(grid_city(6)), config(TrafficLevel::Heavy));
    run(&mut sim, 0.0, 20.0, &player_at(60.0, 60.0), |_, _| {});
    let crossing = |v: &&Vehicle| !v.d.held.is_empty() && v.speed > 3.0;
    let v = sim.vehicles().iter().find(crossing).unwrap().clone();
    let taken = sim.take(v.id).unwrap();
    assert_eq!((taken.pos, taken.velocity()), (v.pos, v.velocity()));
    assert!(sim.take(v.id).is_none());
    let held: usize = sim.vehicles().iter().map(|v| v.d.held.len()).sum();
    let holders: usize = sim.holders.iter().map(|&n| usize::from(n)).sum();
    assert_eq!(held, holders);
}

/// To shut for a course straight through a crossing: all that turns onto it or
/// crosses it, and nothing that only passes beside it.
#[test]
fn a_course_shuts_what_crosses_it() {
    let sim = manual(grid_city(2));
    let g = &sim.net.g;
    let heading = |l: LaneId| {
        let p = &g.lanes[l as usize].path;
        let way = (p[1] - p[0]).normalize();
        match (way.x.round() as i32, way.z.round() as i32) {
            (1, 0) => "east",
            (-1, 0) => "west",
            (0, 1) => "south",
            _ => "north",
        }
    };
    let straight =
        |c: &&Connection| c.node == 4 && c.turn == Turn::Straight && heading(c.from) == "east";
    let c = g.connections.iter().find(straight).unwrap();
    let ways = sim.across(&[c.from, c.to]);
    let mut there: Vec<_> = (ways.iter().map(|&c| &g.connections[c as usize]))
        .filter(|c| c.node == 4)
        .map(|c| (heading(c.from), format!("{:?}", c.turn)))
        .collect();
    there.sort();
    let wanted = [
        ("north", "Left"),
        ("north", "Right"),
        ("north", "Straight"),
        ("south", "Left"),
        ("south", "Straight"),
        ("west", "Left"),
    ];
    assert_eq!(there, wanted.map(|(from, turn)| (from, turn.to_string())));
}

/// The player sees what is close and what is ahead, not what is behind or far
/// away.
#[test]
fn the_player_sees_what_is_close_or_ahead() {
    let mut sim = manual(two_lane_road());
    sim.step(DT, 0.0, HOUR, &player_east(100.0, 0.0, 10.0));
    let seen = |x: f64| sim.visible(DVec3::new(x, 0.0, 0.0));
    assert!(seen(50.0) && seen(300.0) && !seen(10.0) && !seen(450.0));
}
