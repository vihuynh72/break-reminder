use super::*;
use crate::net::Way;

/// Two crossing malls, with a quiet path either side of the east-west one
/// joined to it at both ends, and two doors off the quiet paths.
fn campus() -> Walkways {
    let way = |points: &[(f64, f64)], width, busy| Way {
        points: points.iter().map(|&(x, z)| DVec2::new(x, z)).collect(),
        width,
        busy,
    };
    Walkways::new(&[
        way(&[(-200.0, 0.0), (200.0, 0.0)], 6.0, 1.0),
        way(&[(0.0, -200.0), (0.0, 200.0)], 6.0, 1.0),
        way(&[(-200.0, 40.0), (200.0, 40.0)], 2.4, 0.25),
        way(&[(-200.0, -40.0), (200.0, -40.0)], 2.4, 0.25),
        way(&[(-100.0, -40.0), (-100.0, 40.0)], 2.4, 0.25),
        way(&[(100.0, -40.0), (100.0, 40.0)], 2.4, 0.25),
        way(&[(50.0, 40.0), (50.0, 50.0)], 2.4, 0.25),
        way(&[(-50.0, -40.0), (-50.0, -50.0)], 2.4, 0.25),
    ])
}

/// A car facing east at `x` on the east-west mall, at `speed`.
fn car(x: f64, speed: f64) -> Car {
    Car {
        pos: DVec2::new(x, 0.0),
        yaw: -PI / 2.0,
        speed,
        half: DVec2::new(0.95, 2.3),
    }
}

fn crowd() -> Crowd {
    let cfg = Config {
        most: 200,
        radius: 160.0,
        seed: 7,
    };
    Crowd::new(campus(), cfg)
}

#[test]
fn the_ways_near_the_car_fill_busier_on_the_malls() {
    let mut c = crowd();
    c.step(1.0 / 60.0, &car(0.0, 0.0));
    let n = c.people().len();
    assert!(n >= c.wanted && n < c.wanted + 3, "{n} of {}", c.wanted);
    assert!(n > 60, "{n}");
    let on = |z: f64| {
        let near = |p: &&Person| (p.pos.y - z).abs() < 4.0 && p.pos.x.abs() > 10.0;
        c.people().iter().filter(near).count()
    };
    let (mall, quiet) = (on(0.0), on(40.0).max(on(-40.0)));
    assert!(mall > 2 * quiet, "{mall} on the mall, {quiet} on a path");
    assert!(c
        .people()
        .iter()
        .all(|p| p.pos.distance(DVec2::ZERO) < 175.0));
    assert!(c.people().iter().any(|p| p.leader.is_some()));
}

#[test]
fn the_same_seed_gives_the_same_crowd() {
    let run = || {
        let mut c = crowd();
        for k in 0..900 {
            c.step(1.0 / 60.0, &car(-100.0 + f64::from(k) * 0.1, 6.0));
        }
        let people = c.people().iter();
        people.map(|p| (p.id, p.pos, p.phase)).collect::<Vec<_>>()
    };
    assert_eq!(run(), run());
}

#[test]
fn people_come_out_of_doors_or_from_out_of_sight_and_go_in_at_the_ends() {
    let mut c = crowd();
    let dt = 1.0 / 60.0;
    // Near the east ends of the ways.
    let at = car(150.0, 0.0);
    c.step(dt, &at);
    let first = c.next_id;
    let mut seen: Vec<u32> = c.people().iter().map(|p| p.id).collect();
    let mut gone = 0;
    for _ in 0..7200 {
        let before: Vec<(u32, DVec2)> = c.people().iter().map(|p| (p.id, p.pos)).collect();
        c.step(dt, &at);
        let new: Vec<&Person> = c
            .people()
            .iter()
            .filter(|p| p.id >= first && !seen.contains(&p.id))
            .collect();
        for p in new {
            seen.push(p.id);
            let d = p.pos.distance(at.pos);
            let door = c
                .net
                .ends
                .iter()
                .any(|&n| c.net.nodes[n as usize].distance(p.pos) < 1.0);
            let friend = p.leader.is_some();
            assert!(d >= DOOR - 1.0, "{} appeared {d} m from the car", p.id);
            assert!(
                door || friend || d > 0.75 * 160.0 - 5.0,
                "{} at {:?}",
                p.id,
                p.pos
            );
        }
        for (id, pos) in before {
            if c.find(id).is_none() && pos.distance(at.pos) < 140.0 {
                gone += 1;
                let end = c
                    .net
                    .ends
                    .iter()
                    .map(|&n| c.net.nodes[n as usize].distance(pos));
                assert!(
                    end.fold(f64::MAX, f64::min) < 6.0,
                    "{id} vanished at {pos:?}"
                );
            }
        }
    }
    let came = seen.iter().filter(|&&id| id >= first).count();
    assert!(came > 10 && gone > 5, "{came} came, {gone} went");
}
