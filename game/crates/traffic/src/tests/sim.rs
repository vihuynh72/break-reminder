//! Task 13: following, signals, spawning.

use super::*;
use crate::personality::Personality;
use crate::Kind;
use pitstop_map::fixtures::grid_city;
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
