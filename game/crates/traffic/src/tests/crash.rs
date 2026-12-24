//! Cars that were hit: how they move, where they end up, and what the others
//! make of them.

use super::*;

/// A sedan driving east at `speed` in the right lane, hit with a change of
/// speed of `push` by a player whose middle is at (`x`, `z`) from its own.
fn struck(speed: f64, push: DVec3, [x, z]: [f64; 2]) -> (TrafficSim, u32) {
    let mut sim = manual(two_lane_road());
    let id = place(&mut sim, 1, 100.0, speed, calm(), None);
    let v = car(&sim, id);
    let (mut player, mass) = (player_east(v.pos.x + x, v.pos.z + z, 0.0), v.kind.mass());
    player.yaw = v.yaw;
    sim.make_room(&player);
    sim.bump(id, push * mass);
    (sim, id)
}

/// It goes where the blow sent it, not where its nose points: asked for that
/// again, a car hit head-on moves off the one that hit it.
#[test]
fn a_struck_car_moves_as_it_was_knocked() {
    for push in [
        DVec3::X * -25.0,
        DVec3::Z * 9.0,
        DVec3::new(-20.0, 0.0, 7.0),
    ] {
        let (mut sim, id) = struck(10.0, push, [0.0, 0.0]);
        let (from, vel) = (car(&sim, id).pos, car(&sim, id).velocity());
        assert!((vel - DVec3::X * 10.0 - push).length() < 1e-6, "{vel}");
        sim.step(DT, 0.0, HOUR, &player_far());
        let went = (car(&sim, id).pos - from).with_y(0.0) / DT;
        assert!((went - vel).length() < 0.2, "{went} for {vel}");
    }
}

/// Struck at a corner from behind it turns that corner forward, struck in the
/// middle it does not turn.
#[test]
fn a_blow_turns_the_car_about_its_middle() {
    let turned = |z: f64| {
        let (mut sim, id) = struck(10.0, DVec3::X * 12.0, [-4.6, z]);
        let before = car(&sim, id).yaw;
        run(&mut sim, 0.0, 6.0, &player_far(), |_, _| {});
        assert_eq!(car(&sim, id).speed, 0.0);
        car(&sim, id).yaw - before
    };
    // South of its middle is its right side as it drives east: it turns left.
    assert!(turned(1.0) > 0.2, "{}", turned(1.0));
    assert!(turned(-1.0) < -0.2, "{}", turned(-1.0));
    assert!(turned(0.0).abs() < 1e-9, "{}", turned(0.0));
    // A push of its own, a meter to its right: its lever over the inertia.
    let mut sim = manual(two_lane_road());
    let id = place(&mut sim, 1, 100.0, 0.0, calm(), None);
    let v = car(&sim, id);
    let (at, mass, size) = (
        v.pos,
        v.kind.mass(),
        DVec2::new(v.width.into(), v.length.into()),
    );
    sim.bump_at(id, DVec3::X * 3.0 * mass, at + DVec3::Z);
    let spin = 3.0 / (size.length_squared() / 12.0);
    assert!((car(&sim, id).spin() - spin).abs() < 1e-9);
}

/// A wreck stays where it came to rest with its hazard lights on. The others
/// drive around it, and it goes once nobody can see it.
#[test]
fn a_wreck_stays_until_nobody_sees_it() {
    let (mut sim, id) = struck(10.0, DVec3::X * 9.0, [-4.6, 0.6]);
    let behind = place(&mut sim, 1, 30.0, 12.0, calm(), None);
    run(&mut sim, 0.0, 8.0, &player_far(), |_, _| {});
    let rest = car(&sim, id).pos;
    let mut near = f64::INFINITY;
    run(&mut sim, 8.0, 50.0, &player_far(), |sim, _| {
        let v = car(sim, id);
        assert!(v.hazards && v.speed == 0.0 && v.pos == rest);
        near = near.min(car(sim, behind).pos.distance(rest));
    });
    assert!(near > 2.0, "came within {near:.1} m");
    let past = car(&sim, behind).pos.x - rest.x;
    assert!(past > 20.0, "{past:.1} m past it");
    // Seen from 60 m on, and from 200 m before it, but not from 200 m on.
    sim.spawn.manual = false;
    sim.set_level(TrafficLevel::None);
    let mut gone = |x: f64| {
        sim.step(DT, 60.0, HOUR, &player_east(rest.x + x, 1.65, 10.0));
        sim.vehicles().iter().all(|v| v.id != id)
    };
    assert!(!gone(60.0) && !gone(-200.0));
    assert!(gone(200.0));
}

/// A car knocked across the road stops at the wall there, whichever way round
/// the wall is given, and stays on its side of it.
#[test]
fn a_sliding_car_stops_at_a_wall() {
    let wall = [DVec2::new(-50.0, 6.0), DVec2::new(400.0, 6.0)];
    for wall in [wall, [wall[1], wall[0]]] {
        for push in [DVec3::Z * 15.0, DVec3::new(20.0, 0.0, 12.0)] {
            let (mut sim, id) = struck(10.0, push, [-1.0, -2.0]);
            for k in 0..600 {
                sim.step(DT, f64::from(k) * DT, HOUR, &player_far());
                sim.stop_at_walls(|_, _| vec![wall]);
                let v = car(&sim, id);
                let half = f64::from(v.length) / 2.0 * v.yaw.cos().abs()
                    + f64::from(v.width) / 2.0 * v.yaw.sin().abs();
                assert!(
                    v.pos.z + half < 6.05,
                    "{:.2} m through",
                    v.pos.z + half - 6.0
                );
            }
            let v = car(&sim, id);
            assert_eq!(v.speed, 0.0);
        }
    }
}
