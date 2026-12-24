//! Several racers at once: the drivers look out for each of them.

use super::*;
use crate::react::covers;
use crate::spawn::visible;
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
