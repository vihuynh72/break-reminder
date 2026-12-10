//! Task 13: following, signals, spawning.

use super::*;
use crate::personality::Personality;
use crate::Kind;
use pitstop_map::fixtures::grid_city;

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
