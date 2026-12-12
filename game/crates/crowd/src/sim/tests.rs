use super::*;
use crate::net::Way;
use crate::sim::SIGHT;
use crate::zone::Zone;

/// Two crossing malls, with a quiet path either side of the east-west one
/// joined to it at both ends, and two doors off the quiet paths.
fn campus() -> Walkways {
    let way = |points: &[(f64, f64)], width, busy| Way {
        points: points.iter().map(|&(x, z)| DVec2::new(x, z)).collect(),
        width,
        busy,
        crossing: None,
    };
    let edge = [
        (-200.0, -200.0),
        (200.0, -200.0),
        (200.0, 200.0),
        (-200.0, 200.0),
    ];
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
    .with_streets(&edge.map(|(x, z)| DVec2::new(x, z)))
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

fn crowd(seats: Vec<Seat>) -> Crowd {
    let cfg = Config {
        most: 200,
        riders: 0,
        radius: 160.0,
        seed: 7,
    };
    Crowd::new(campus(), seats, cfg)
}

#[test]
fn the_ways_near_the_car_fill_busier_on_the_malls() {
    let mut c = crowd(Vec::new());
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
    assert!(c.people().iter().any(|p| p.doing == Doing::Stand));
}

#[test]
fn the_same_seed_gives_the_same_crowd() {
    let run = || {
        let mut c = crowd(Vec::new());
        for k in 0..900 {
            c.step(1.0 / 60.0, &car(-100.0 + f64::from(k) * 0.1, 6.0));
        }
        let people = c.people().iter();
        people.map(|p| (p.id, p.pos, p.phase)).collect::<Vec<_>>()
    };
    assert_eq!(run(), run());
}

#[test]
fn people_step_aside_and_wait_for_a_car_then_walk_on() {
    let mut c = crowd(Vec::new());
    let dt = 1.0 / 60.0;
    // At a walk along the busy mall, 25 seconds.
    let mut aside = 0;
    for k in 0..1500 {
        let at = car(-60.0 + f64::from(k) * dt * 2.5, 2.5);
        c.step(dt, &at);
        let zone = Zone::of(&at);
        for p in c.people() {
            let l = zone.local(p.pos).abs();
            assert!(
                l.x > at.half.x || l.y > at.half.y,
                "{} under the car at {:?}",
                p.id,
                p.pos
            );
            if (0.5..at.half.y).contains(&-zone.local(p.pos).y) && l.x < 4.0 {
                aside += 1;
                assert!(l.x > at.half.x + 0.5, "{} too near at {l}", p.id);
            }
        }
    }
    assert!(aside > 100, "nobody was passed: {aside}");
    // Parked, everyone gets going again.
    let ids: Vec<u32> = c.people().iter().map(|p| p.id).collect();
    for _ in 0..180 {
        c.step(dt, &car(2.0, 0.0));
    }
    let walking = c
        .people()
        .iter()
        .filter(|p| ids.contains(&p.id) && p.doing == Doing::Walk && p.leader.is_none());
    let slow: Vec<_> = walking.filter(|p| p.vel.length() < 0.6).collect();
    assert!(slow.len() <= 2, "{} standing about", slow.len());
}

#[test]
fn people_come_and_go_only_at_doors_or_out_of_sight() {
    let mut c = crowd(Vec::new());
    let dt = 1.0 / 60.0;
    // Near the east ends of the ways, where they meet a street.
    let at = car(150.0, 0.0);
    let sight = SIGHT * 160.0;
    c.step(dt, &at);
    let first = c.next_id;
    let mut seen: Vec<u32> = c.people().iter().map(|p| p.id).collect();
    let (mut gone, mut walked_on) = (0, 0);
    // How far `p` is from the nearest door, the ends not on a street.
    let door = |c: &Crowd, p: DVec2| {
        let doors = c
            .net
            .ends
            .iter()
            .filter(|&&n| c.net.streets[n as usize].is_none());
        doors
            .map(|&n| c.net.nodes[n as usize].distance(p))
            .fold(f64::MAX, f64::min)
    };
    for _ in 0..10800 {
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
            let friend = p.leader.is_some();
            assert!(d >= DOOR - 1.0, "{} appeared {d} m from the car", p.id);
            assert!(
                door(&c, p.pos) < 1.0 || friend || d > sight,
                "{} appeared at {:?}",
                p.id,
                p.pos
            );
        }
        for (id, pos) in before {
            let d = pos.distance(at.pos);
            if c.find(id).is_some() || d > 140.0 {
                continue;
            }
            gone += 1;
            assert!(
                door(&c, pos) < 6.0 || d > sight - 2.0,
                "{id} vanished {d} m off at {pos}"
            );
            // Off the ways, along the street beyond the ends.
            if pos.x > 201.0 {
                walked_on += 1;
            }
        }
    }
    let came = seen.iter().filter(|&&id| id >= first).count();
    assert!(came > 10 && gone > 3, "{came} came, {gone} went");
    assert!(walked_on > 0, "nobody went on along the street");
}

#[test]
fn people_sit_and_later_walk_off() {
    let seats: Vec<Seat> = (0..20)
        .map(|k| Seat {
            at: DVec2::new(30.0 + 0.6 * f64::from(k), 6.0),
            yaw: 0.0,
            height: 0.45,
        })
        .collect();
    let mut c = crowd(seats);
    let dt = 1.0 / 60.0;
    let mut sat = Vec::new();
    for _ in 0..(400 * 60) {
        c.step(dt, &car(-20.0, 0.0));
        for p in c.people() {
            if let Doing::Sit(h) = p.doing {
                assert!(h == 0.45 && p.vel == DVec2::ZERO);
                assert!(c.seats.iter().any(|s| s.at == p.pos));
                if !sat.contains(&p.id) {
                    sat.push(p.id);
                }
            }
        }
    }
    assert!(sat.len() > 3, "{} sat", sat.len());
    // Everyone who sat early has since got up.
    let early = sat.iter().filter(|&&id| id < sat[0] + 50);
    let still = early.filter(|&&id| c.find(id).is_some_and(|k| c.people[k].doing != Doing::Walk));
    assert!(still.count() < 3);
    let taken = c.taken.iter().filter(|&&t| t).count();
    let sitting = c
        .people()
        .iter()
        .filter(|p| matches!(p.doing, Doing::Sit(_)))
        .count();
    assert_eq!(taken, sitting);
}

#[test]
fn friends_stand_in_a_ring_facing_in_and_look_at_whoever_speaks() {
    let mut c = crowd(Vec::new());
    for _ in 0..120 {
        c.step(1.0 / 60.0, &car(0.0, 0.0));
    }
    let mut rings = 0;
    let leads = c
        .people()
        .iter()
        .filter(|p| p.doing == Doing::Stand && p.leader.is_none());
    for lead in leads {
        let group: Vec<&Person> = c
            .people()
            .iter()
            .filter(|p| p.id == lead.id || p.leader == Some(lead.id))
            .collect();
        let middle = group.iter().map(|p| p.pos).sum::<DVec2>() / group.len() as f64;
        for p in &group {
            let reach = p.pos.distance(middle);
            assert!((0.3..1.2).contains(&reach), "{} stands {reach} m out", p.id);
            let ahead = DVec2::new(-p.yaw.sin(), -p.yaw.cos());
            let toward = (middle - p.pos).normalize();
            assert!(ahead.dot(toward) > 0.8, "{} faces away", p.id);
            let look = p.look.expect("looks at someone");
            assert!(group
                .iter()
                .any(|q| q.id != p.id && q.pos.distance(look) < 0.5));
        }
        rings += usize::from(group.len() >= 3);
    }
    assert!(rings > 0, "no group of three or more");
}

#[test]
fn riders_pass_people_and_the_car_with_room_and_keep_time_with_the_ground() {
    for seed in [3, 4, 5] {
        let cfg = Config {
            most: 200,
            riders: 8,
            radius: 160.0,
            seed,
        };
        let mut c = Crowd::new(campus(), Vec::new(), cfg);
        let dt = 1.0 / 60.0;
        let mut most = 0;
        for k in 0..5400 {
            // The car drives slowly along the mall for 40 s, then waits there.
            let x = -40.0 + 2.0 * f64::from(k.min(2400)) * dt;
            let at = car(x, if k < 2400 { 2.0 } else { 0.0 });
            let before: Vec<(u32, DVec2, f64)> =
                c.people().iter().map(|p| (p.id, p.pos, p.phase)).collect();
            c.step(dt, &at);
            let zone = Zone::of(&at);
            let riders: Vec<&Person> = c.people().iter().filter(|p| p.ride.is_some()).collect();
            most = most.max(riders.len());
            for p in riders {
                let gap = zone.gap(p.pos);
                assert!(
                    gap > 0.45,
                    "seed {seed}: rider {} {gap} m from the car",
                    p.id
                );
                for q in c.people().iter().filter(|q| q.id != p.id) {
                    let d = p.pos.distance(q.pos);
                    assert!(
                        d > 0.45,
                        "seed {seed} step {k}: rider {} {d} m from {}",
                        p.id,
                        q.id
                    );
                }
                // The cranks or the pushes turn with the distance ridden.
                if let Some(&(_, was, phase)) = before.iter().find(|b| b.0 == p.id) {
                    let ridden = p.pos.distance(was);
                    assert!(((p.phase - phase) * p.stride - ridden).abs() < 1e-9);
                }
            }
        }
        assert!(most > 0 && most <= 8, "seed {seed}: {most} riders");
    }
}

#[test]
fn people_cross_a_street_only_while_its_crosswalk_is_open() {
    let way = |points: &[(f64, f64)], crossing| Way {
        points: points.iter().map(|&(x, z)| DVec2::new(x, z)).collect(),
        width: 3.0,
        busy: 1.0,
        crossing,
    };
    // A walk either side of a street, a crosswalk between them.
    let net = Walkways::new(&[
        way(&[(-60.0, -6.0), (60.0, -6.0)], None),
        way(&[(-60.0, 6.0), (60.0, 6.0)], None),
        way(&[(0.0, -6.0), (0.0, 6.0)], Some(0)),
    ]);
    let cfg = Config {
        most: 60,
        riders: 0,
        radius: 160.0,
        seed: 5,
    };
    let mut c = Crowd::new(net, Vec::new(), cfg);
    let parked = Car {
        pos: DVec2::new(0.0, 40.0),
        ..car(0.0, 0.0)
    };
    let mut crossed = 0;
    for k in 0..7200 {
        let open = k >= 3600;
        c.open(0, open);
        c.step(1.0 / 60.0, &parked);
        let used = !c.crossings_in_use().is_empty();
        assert!(
            open || !used,
            "someone stepped out at {k} while it was shut"
        );
        crossed += usize::from(used);
    }
    assert!(crossed > 60, "nobody crossed once it opened: {crossed}");
}
