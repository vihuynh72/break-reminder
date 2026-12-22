//! Faults in the pavement along the lanes: steps that jolt a car, and places
//! where what is drawn is not what its wheels feel.

use crate::graph::{LaneKind, RoadGraph};
use crate::ground::MapGround;
use crate::street::LIFT;
use glam::DVec3;
use pitstop_core::ground::{Ground, Surface};
use std::collections::HashMap;

/// Meters between the points looked at along a lane, the most the pavement
/// may rise or drop from one to the next, and the most the drawn pavement may
/// lie over or under the wheels.
const RUN: f64 = 0.25;
const STEP: f64 = 0.05;
/// How far a car's wheels run to each side of its lane's middle, m.
const TRACK: f64 = 0.8;
/// Faults this close are one place, m.
const PLACE: f64 = 6.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// The pavement a wheel stands on steps up or down.
    Felt,
    /// What is drawn there lies over or under the wheel.
    Seen(Surface),
}

/// A fault under a wheel, or the middle of the car, that follows a lane.
#[derive(Clone, Copy, Debug)]
pub struct Fault {
    pub kind: Kind,
    pub at: DVec3,
    /// How far up the step goes, or the drawn pavement lies, m.
    pub by: f64,
    /// The way of the lane, or of the lane a turn leaves.
    pub way: i64,
    pub turn: bool,
}

/// Every fault along the drive lanes of `graph` and the turns between them,
/// on `ground`, which is paved.
pub fn faults(graph: &RoadGraph, ground: &MapGround) -> Vec<Fault> {
    let drive = |l: u32| graph.lanes[l as usize].kind == LaneKind::Drive;
    let way = |l: u32| graph.segments[graph.lanes[l as usize].segment as usize].way_id;
    let lanes = (0..graph.lanes.len() as u32)
        .filter(|&l| drive(l))
        .map(|l| (&graph.lanes[l as usize].path, way(l), false));
    let turns = (graph.connections.iter())
        .filter(|c| drive(c.from) && drive(c.to))
        .map(|c| (&c.path, way(c.from), true));
    let mut found = Vec::new();
    for (path, way, turn) in lanes.chain(turns) {
        for side in [0.0, -TRACK, TRACK] {
            let mut last = None;
            let mut next = 0.0;
            for w in path.windows(2) {
                let d = (w[1] - w[0]).with_y(0.0);
                let long = d.length();
                let right = DVec3::new(-d.z, 0.0, d.x) / long.max(1e-9);
                while next <= long {
                    let p = w[0].lerp(w[1], next / long.max(1e-9)) + right * side;
                    next += RUN;
                    let near = last.unwrap_or(p.y + LIFT);
                    let felt = ground.contact(p.x, p.z, near).map(|c| c.height);
                    let drawn = felt.and_then(|y| ground.drawn(p.x, p.z, y));
                    let step = last.zip(felt).map(|(y, to)| (Kind::Felt, y, to));
                    let gap = felt.zip(drawn).map(|(y, (s, to))| (Kind::Seen(s), y, to));
                    for (kind, from, to) in step.into_iter().chain(gap) {
                        if (to - from).abs() > STEP {
                            found.push(Fault {
                                kind,
                                at: p.with_y(from),
                                by: to - from,
                                way,
                                turn,
                            });
                        }
                    }
                    last = felt;
                }
                next -= long;
            }
        }
    }
    found
}

/// The worst fault of each place: faults follow each other at most `PLACE`
/// apart there. The worst places come first.
pub fn places(faults: &[Fault]) -> Vec<Fault> {
    let cell = |p: DVec3| [p.x, p.z].map(|v| (v / PLACE).floor() as i32);
    let mut cells: HashMap<[i32; 2], Vec<usize>> = HashMap::new();
    for (i, f) in faults.iter().enumerate() {
        cells.entry(cell(f.at)).or_default().push(i);
    }
    let mut seen = vec![false; faults.len()];
    let mut worst = Vec::new();
    for first in 0..faults.len() {
        if seen[first] {
            continue;
        }
        seen[first] = true;
        let (mut place, mut open) = (faults[first], vec![first]);
        while let Some(i) = open.pop() {
            let f = faults[i];
            if f.by.abs() > place.by.abs() {
                place = f;
            }
            let [x, z] = cell(f.at);
            for near in (x - 1..=x + 1).flat_map(|x| (z - 1..=z + 1).map(move |z| [x, z])) {
                for &j in cells.get(&near).into_iter().flatten() {
                    let gap = (faults[j].at - f.at).with_y(0.0).length();
                    if !seen[j] && gap < PLACE {
                        seen[j] = true;
                        open.push(j);
                    }
                }
            }
        }
        worst.push(place);
    }
    worst.sort_by(|a, b| b.by.abs().total_cmp(&a.by.abs()));
    worst
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{fixtures::grid_city, pack::Pack, tile::tile_of, tile::HeightGrid, tile::Tile};
    use std::{collections::HashSet, sync::Arc};

    #[test]
    fn a_road_with_another_drawn_over_it_is_a_fault() {
        let mut graph = grid_city(1);
        let kinds = |graph: &RoadGraph| {
            let mut ground = MapGround::paved(Arc::new(graph.clone()));
            for (tx, tz) in [(-1, -1), (0, -1), (-1, 0), (0, 0)] {
                ground.add_tile(&Tile {
                    tx,
                    tz,
                    terrain: HeightGrid {
                        n: 2,
                        cell: 512.0,
                        heights: vec![0.0; 4],
                    },
                    buildings: Vec::new(),
                    trees: Vec::new(),
                    lights: Vec::new(),
                    areas: Vec::new(),
                    rails: Vec::new(),
                });
            }
            let found = faults(graph, &ground);
            [Kind::Felt, Kind::Seen(Surface::Asphalt)]
                .map(|k| found.iter().filter(|f| f.kind == k).count())
        };
        assert_eq!(kinds(&graph), [0, 0]);
        // Beside the first street and half over its south lane, 20 cm up: the
        // wheels go by the street, whose middle is nearer.
        let mut over = graph.segments[0].clone();
        for p in &mut over.centerline {
            *p += DVec3::new(0.0, 0.2, 5.0);
        }
        (over.lanes_fwd, over.lanes_back) = (Vec::new(), Vec::new());
        graph.segments.push(over);
        let [felt, seen] = kinds(&graph);
        assert_eq!(felt, 0);
        assert!(seen > 300, "{seen}");
    }

    /// Prints the places with faults on the map pack at `PITSTOP_PACK`:
    /// `cargo test -p pitstop-map faults_on_the_map -- --ignored --nocapture`.
    #[test]
    #[ignore = "needs a map pack"]
    fn faults_on_the_map() {
        let pack = Pack::open(std::env::var("PITSTOP_PACK").unwrap()).unwrap();
        let graph = pack.graph();
        let mut ground = MapGround::paved(graph.clone());
        let points = graph.segments.iter().flat_map(|s| &s.centerline);
        let tiles: HashSet<(i32, i32)> = points.map(|p| tile_of(p.x, p.z)).collect();
        for (tx, tz) in tiles {
            ground.add_tile(&pack.tile(tx, tz).unwrap());
        }
        let found = faults(&graph, &ground);
        let seen = [Surface::Asphalt, Surface::Sidewalk, Surface::Grass].map(Kind::Seen);
        for kind in [Kind::Felt].into_iter().chain(seen) {
            let places = places(
                &found
                    .iter()
                    .copied()
                    .filter(|f| f.kind == kind)
                    .collect::<Vec<_>>(),
            );
            let over = |by: f64| places.iter().filter(|f| f.by.abs() > by).count();
            println!(
                "{kind:?}: {} places, {} over 0.1 m, {} over 0.2 m, {} over 0.5 m",
                places.len(),
                over(0.1),
                over(0.2),
                over(0.5)
            );
            for f in &places {
                let turn = if f.turn { "turn" } else { "lane" };
                println!("  {:+.2} m at {:.1}, {turn} of way {}", f.by, f.at, f.way);
            }
        }
    }
}
