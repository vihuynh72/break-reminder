//! Where people walk and sit on the campus: its paths and steps on its
//! grounds, busiest on the main malls, the walks of the streets round it,
//! and its benches, its tables and spots on the Tower Lawn's grass.

use super::super::osm::{AREAS, LINES, PRECINCT};
use super::super::plan::Stroke;
use bevy::math::{DVec2, DVec3};
use pitstop_crowd::{Seat, Walkways, Way};
use pitstop_map::graph::{NodeId, RoadGraph, SegId};
use pitstop_map::street;

/// How far out from the grounds the streets' walks people use run, m.
const STREETS: f64 = 40.0;
/// How busy a street's walk is, beside a main mall's 1.
const STREET_BUSY: f64 = 0.15;
/// The farthest a path's end at the grounds' edge is joined to a walk, m.
const JOIN: f64 = 15.0;

/// The height of a bench's seat, as the campus objects are drawn, m.
const BENCH: f64 = 0.45;
/// The campus's main malls.
const MALLS: [&str; 3] = [
    "Paseo de San Carlos",
    "El Paseo de Cesar E. Chavez",
    "9th Street Mall",
];

/// The campus's paths and steps, the malls the busiest, and the walks of
/// the streets round it, each path that reaches the edge of the grounds
/// joined to the nearest of them.
pub(super) fn walkways(graph: &RoadGraph) -> Walkways {
    let edge: Vec<DVec2> = PRECINCT.iter().map(|&p| super::super::point(p)).collect();
    let mut ways = ways();
    let walks = street_walks(graph, &edge);
    let ends = ways
        .iter()
        .flat_map(|w| [w.points[0], w.points[w.points.len() - 1]]);
    let on_edge: Vec<DVec2> = ends.filter(|&p| outline(&edge, p) < 0.05).collect();
    for p in on_edge {
        let nearest = walks.iter().flat_map(|w| w.points.windows(2)).map(|w| {
            let d = w[1] - w[0];
            w[0] + d * ((p - w[0]).dot(d) / d.length_squared().max(1e-9)).clamp(0.0, 1.0)
        });
        let to = nearest.min_by(|a, b| a.distance(p).total_cmp(&b.distance(p)));
        if let Some(to) = to.filter(|to| to.distance(p) < JOIN) {
            ways.push(Way {
                points: vec![p, to],
                width: 2.4,
                busy: 0.3,
                crossing: None,
            });
        }
    }
    ways.extend(walks);
    Walkways::new(&ways).with_streets(&edge)
}

/// The middle of each walk along the streets and round the corners near
/// the outside of `edge`, both sides of each street, as the streets draw
/// them.
fn street_walks(graph: &RoadGraph, edge: &[DVec2]) -> Vec<Way> {
    let rings = [edge.to_vec()];
    let near = |p: DVec3| {
        let p = DVec2::new(p.x, p.z);
        !pitstop_map::tile::inside(&rings, p) && outline(edge, p) < STREETS
    };
    let segments: Vec<SegId> = (0..graph.segments.len() as SegId)
        .filter(|&s| {
            graph.segments[s as usize]
                .centerline
                .iter()
                .any(|&p| near(p))
        })
        .collect();
    let nodes: Vec<NodeId> = (0..graph.nodes.len() as NodeId)
        .filter(|&n| near(graph.nodes[n as usize].pos))
        .collect();
    let mut ways = Vec::new();
    for walk in street::walks(graph, &segments, &nodes) {
        let middle = |k: usize| {
            let ((at, right), across) = (walk.stations[k], walk.across[k]);
            let p = at + right * walk.side * (across[1] + across[2]) / 2.0;
            DVec2::new(p.x, p.z)
        };
        let width = (walk.across[0][2] - walk.across[0][1]).clamp(1.5, 4.0);
        let mut run: Vec<DVec2> = Vec::new();
        for k in 0..walk.stations.len().saturating_sub(1) {
            if walk.kept(k) {
                if run.is_empty() {
                    run.push(middle(k));
                }
                run.push(middle(k + 1));
            } else if run.len() > 1 {
                ways.push((std::mem::take(&mut run), width));
            } else {
                run.clear();
            }
        }
        if run.len() > 1 {
            ways.push((run, width));
        }
    }
    ways.into_iter()
        .map(|(points, width)| Way {
            points,
            width,
            busy: STREET_BUSY,
            crossing: None,
        })
        .collect()
}

/// How far `p` is from the outline `edge`.
fn outline(edge: &[DVec2], p: DVec2) -> f64 {
    (0..edge.len())
        .map(|k| apart(p, edge[k], edge[(k + 1) % edge.len()]))
        .fold(f64::MAX, f64::min)
}

/// The campus's paths and steps on its grounds, so people come and go at
/// its doors and where its malls meet the streets.
fn ways() -> Vec<Way> {
    let grounds = [PRECINCT
        .iter()
        .map(|&p| super::super::point(p))
        .collect::<Vec<_>>()];
    LINES
        .iter()
        .filter(|l| matches!(l.stroke, Stroke::Path | Stroke::Steps))
        .flat_map(|l| {
            let busy = if MALLS.contains(&l.name) {
                1.0
            } else if !l.name.is_empty() || l.width >= 5.0 {
                0.6
            } else if l.width >= 3.0 {
                0.4
            } else {
                0.25
            };
            let path: Vec<DVec2> = l.path.iter().map(|&p| super::super::point(p)).collect();
            let width = f64::from(l.width).max(1.5);
            on_grounds(&path, &grounds)
                .into_iter()
                .map(move |points| Way {
                    points,
                    width,
                    busy,
                    crossing: None,
                })
        })
        .collect()
}

/// The parts of `path` inside `grounds`.
fn on_grounds(path: &[DVec2], grounds: &[Vec<DVec2>; 1]) -> Vec<Vec<DVec2>> {
    let ring = &grounds[0];
    let (mut runs, mut run) = (Vec::new(), Vec::<DVec2>::new());
    for w in path.windows(2) {
        let (a, b) = (w[0], w[1]);
        let mut cuts: Vec<f64> = (0..ring.len())
            .filter_map(|k| crossing(a, b, ring[k], ring[(k + 1) % ring.len()]))
            .chain([0.0, 1.0])
            .collect();
        cuts.sort_by(f64::total_cmp);
        for c in cuts.windows(2) {
            let (p, q) = (a.lerp(b, c[0]), a.lerp(b, c[1]));
            let inside = pitstop_map::tile::inside(grounds, p.lerp(q, 0.5));
            if inside && run.last() == Some(&p) {
                run.push(q);
                continue;
            }
            if run.len() > 1 {
                runs.push(std::mem::take(&mut run));
            }
            run = if inside { vec![p, q] } else { Vec::new() };
        }
    }
    if run.len() > 1 {
        runs.push(run);
    }
    runs
}

/// How far along the piece from `a` to `b` it crosses the one from `c` to
/// `d`, if it does.
fn crossing(a: DVec2, b: DVec2, c: DVec2, d: DVec2) -> Option<f64> {
    let (r, s) = (b - a, d - c);
    let across = r.perp_dot(s);
    let t = (c - a).perp_dot(s) / across;
    let u = (c - a).perp_dot(r) / across;
    (across.abs() > 1e-12 && t > 0.0 && t < 1.0 && (0.0..=1.0).contains(&u)).then_some(t)
}

/// Where people sit: on the campus's benches and at its tables, and in
/// twos on the grass of the Tower Lawn.
pub(super) fn seats() -> Vec<Seat> {
    let benches = super::super::objects::seats()
        .into_iter()
        .map(|(at, yaw)| Seat {
            at: super::super::point(at),
            yaw: f64::from(yaw),
            height: BENCH,
        });
    benches.chain(lawn()).collect()
}

/// Spots on the Tower Lawn, clear of its paths, two by two.
fn lawn() -> Vec<Seat> {
    let paths: Vec<Vec<DVec2>> = LINES
        .iter()
        .map(|l| l.path.iter().map(|&p| super::super::point(p)).collect())
        .collect();
    let mut seats = Vec::new();
    let mut k = 0;
    for area in AREAS.iter().filter(|a| a.name == "Tower Lawn") {
        let ring: Vec<DVec2> = area
            .outline
            .iter()
            .map(|&p| super::super::point(p))
            .collect();
        let (lo, hi) = super::super::bounds(ring.iter().copied());
        let edge: Vec<DVec2> = ring.iter().copied().chain([ring[0]]).collect();
        let rings = [ring];
        for i in 0..((hi.x - lo.x) / 5.0) as u32 {
            for j in 0..((hi.y - lo.y) / 5.0) as u32 {
                k += 1;
                let h = mix(k);
                let jitter = DVec2::new(f64::from(h % 200), f64::from(h / 200 % 200)) / 100.0;
                let p = lo + DVec2::new(f64::from(i), f64::from(j)) * 5.0 + jitter;
                let clear =
                    |line: &Vec<DVec2>, by: f64| line.windows(2).all(|w| apart(p, w[0], w[1]) > by);
                if h % 3 != 0 || !pitstop_map::tile::inside(&rings, p) || !clear(&edge, 2.5) {
                    continue;
                }
                if !paths.iter().all(|l| clear(l, 3.0)) {
                    continue;
                }
                // Side by side, turned a little toward each other.
                let yaw = f64::from(h % 6283) / 1000.0;
                let right = DVec2::new(yaw.cos(), -yaw.sin());
                for side in [-1.0, 1.0] {
                    seats.push(Seat {
                        at: p + right * side * 0.35,
                        yaw: yaw + side * 0.35,
                        height: 0.0,
                    });
                }
            }
        }
    }
    seats
}

/// How far `p` is from the piece from `a` to `b`.
fn apart(p: DVec2, a: DVec2, b: DVec2) -> f64 {
    let d = b - a;
    let t = ((p - a).dot(d) / d.length_squared().max(1e-9)).clamp(0.0, 1.0);
    p.distance(a + d * t)
}

/// Scrambles a number, to pick outfits and habits.
pub(super) fn mix(n: u32) -> u32 {
    let mut x = n.wrapping_mul(0x9e37_79b9) ^ 0x85eb_ca6b;
    x ^= x >> 15;
    x = x.wrapping_mul(0x2c1b_3c6d);
    x ^ (x >> 12)
}

#[cfg(test)]
mod tests {
    use super::*;
    use pitstop_crowd::{Car, Config, Crowd, Doing, Person};

    #[test]
    fn people_walk_the_malls_most_and_sit() {
        let (lawn, seats) = (lawn().len(), seats().len());
        assert!(
            lawn >= 20 && seats >= lawn + 50,
            "{lawn} on the lawn of {seats}"
        );
        let seats = super::seats();
        let mut crowd = Crowd::new(walkways(&RoadGraph::default()), seats, Config::default());
        // Parked on Paseo de San Carlos, between the lawns west of the Student Union.
        let car = Car {
            pos: DVec2::new(670.0, 127.0),
            half: DVec2::new(0.95, 2.3),
            ..Car::default()
        };
        for _ in 0..1200 {
            crowd.step(1.0 / 60.0, &car);
        }
        let people = crowd.people();
        let mall: Vec<Vec<DVec2>> = LINES
            .iter()
            .filter(|l| MALLS.contains(&l.name))
            .map(|l| {
                l.path
                    .iter()
                    .map(|&p| super::super::super::point(p))
                    .collect()
            })
            .collect();
        let on_mall = |p: &&Person| {
            mall.iter()
                .any(|l| l.windows(2).any(|w| apart(p.pos, w[0], w[1]) < 4.0))
        };
        let (n, malls) = (people.len(), people.iter().filter(on_mall).count());
        let walking = people.iter().filter(|p| p.vel.length() > 0.8).count();
        let sitting = people
            .iter()
            .filter(|p| matches!(p.doing, Doing::Sit(_)))
            .count();
        println!("{n} people, {malls} on the malls, {walking} walking, {sitting} sitting");
        assert!(n >= 50, "{n}");
        assert!(malls * 3 > n, "{malls} of {n} on the malls");
        assert!(walking * 2 > n && sitting > 0);
    }

    #[test]
    fn the_ways_stop_at_the_edge_of_the_grounds() {
        let grounds = [PRECINCT
            .iter()
            .map(|&p| super::super::super::point(p))
            .collect::<Vec<_>>()];
        let ring = &grounds[0];
        let edge = |p: DVec2| {
            (0..ring.len())
                .map(|k| apart(p, ring[k], ring[(k + 1) % ring.len()]))
                .fold(f64::MAX, f64::min)
        };
        let ways = ways();
        assert!(ways.len() > 200, "{}", ways.len());
        for p in ways.iter().flat_map(|w| &w.points) {
            assert!(
                pitstop_map::tile::inside(&grounds, *p) || edge(*p) < 1e-6,
                "{p}"
            );
        }
        // The main mall reaches the gates at both of its ends.
        let ends: Vec<DVec2> = ways
            .iter()
            .flat_map(|w| [w.points[0], w.points[w.points.len() - 1]])
            .collect();
        for gate in [DVec2::new(556.2, 210.2), DVec2::new(1082.4, -101.9)] {
            let near = ends
                .iter()
                .map(|p| p.distance(gate))
                .fold(f64::MAX, f64::min);
            assert!(near < 15.0, "{near} m from {gate}");
        }
    }

    #[test]
    fn the_streets_walks_run_behind_their_curbs_on_both_sides() {
        let graph = pitstop_map::fixtures::shaped_city(2);
        // Grounds filling most of the block south-east of the middle.
        // The fixture's blocks are 120 m.
        let (a, b) = (12.0, 120.0 - 12.0);
        let edge = [(a, a), (b, a), (b, b), (a, b)].map(|(x, z)| DVec2::new(x, z));
        let walks = street_walks(&graph, &edge);
        let points: Vec<DVec2> = walks.iter().flat_map(|w| w.points.clone()).collect();
        assert!(walks.len() >= 8, "{} walks", walks.len());
        for p in &points {
            for segment in &graph.segments {
                let road = segment
                    .centerline
                    .windows(2)
                    .map(|w| apart(*p, DVec2::new(w[0].x, w[0].z), DVec2::new(w[1].x, w[1].z)));
                let d = road.fold(f64::MAX, f64::min);
                assert!(
                    d > f64::from(segment.width) / 2.0 + 0.3,
                    "{p} is {d} m from a road"
                );
            }
        }
        // Both sides of the street along the grounds' north edge.
        let north = |z: f64| {
            points
                .iter()
                .any(|p| (p.y - z).abs() < 4.0 && p.x > a && p.x < b)
        };
        assert!(north(-7.0) && north(7.0));
    }
}
