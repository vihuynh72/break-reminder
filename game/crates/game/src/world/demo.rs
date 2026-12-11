//! A demo world until map packs exist: the test grid city on flat ground at
//! downtown San José's height, with seeded buildings filling the blocks.

use super::WorldSource;
use bevy::math::{DVec2, DVec3};
use pitstop_map::{
    fixtures::grid_city,
    graph::RoadGraph,
    tile::{tile_of, Building, HeightGrid, Tile},
};
use std::sync::Arc;

pub const GROUND: f64 = 26.0;
/// Tiles further than this from the origin, in either axis, are off the map.
const EXTENT: i32 = 4;
const SAMPLES: u16 = 33;
const SIDEWALK: f64 = 3.0;

pub struct DemoWorld {
    graph: Arc<RoadGraph>,
}

impl DemoWorld {
    pub fn new() -> Self {
        let mut graph = grid_city(6);
        let up = DVec3::Y * GROUND;
        for node in &mut graph.nodes {
            node.pos += up;
        }
        let paths = graph.segments.iter_mut().map(|s| &mut s.centerline);
        let paths = paths.chain(graph.lanes.iter_mut().map(|l| &mut l.path));
        for path in paths.chain(graph.connections.iter_mut().map(|c| &mut c.path)) {
            path.iter_mut().for_each(|p| *p += up);
        }
        Self {
            graph: Arc::new(graph),
        }
    }

    /// Two or three lots a side in every block, some left open, each with a
    /// building 6 to 80 m tall, mostly low.
    fn buildings(&self, tile: (i32, i32)) -> Vec<Building> {
        let lines = |axis: fn(DVec3) -> f64| {
            let mut v: Vec<f64> = self.graph.nodes.iter().map(|n| axis(n.pos)).collect();
            v.sort_by(f64::total_cmp);
            v.dedup();
            v
        };
        let (xs, zs) = (lines(|p| p.x), lines(|p| p.z));
        let setback = f64::from(self.graph.segments[0].width) / 2.0 + SIDEWALK;
        let mut buildings = Vec::new();
        for (bx, x) in xs.windows(2).enumerate() {
            for (bz, z) in zs.windows(2).enumerate() {
                let mut rng = Rng((bx * 1_000 + bz) as u64);
                let (x0, z0) = (x[0] + setback, z[0] + setback);
                let (w, d) = (x[1] - x[0] - 2.0 * setback, z[1] - z[0] - 2.0 * setback);
                let (nx, nz) = (rng.below(2) + 2, rng.below(2) + 2);
                for i in 0..nx {
                    for j in 0..nz {
                        let mut inset = || 0.5 + 2.5 * rng.f64();
                        let lo = DVec2::new(
                            x0 + w * i as f64 / nx as f64 + inset(),
                            z0 + d * j as f64 / nz as f64 + inset(),
                        );
                        let hi = DVec2::new(
                            x0 + w * (i + 1) as f64 / nx as f64 - inset(),
                            z0 + d * (j + 1) as f64 / nz as f64 - inset(),
                        );
                        let height = (6.0 + 74.0 * rng.f64().powi(3)) as f32;
                        let center = (lo + hi) / 2.0;
                        if rng.f64() < 0.1 || tile_of(center.x, center.y) != tile {
                            continue;
                        }
                        buildings.push(Building {
                            footprint: vec![lo, DVec2::new(hi.x, lo.y), hi, DVec2::new(lo.x, hi.y)],
                            base_y: GROUND as f32,
                            height,
                        });
                    }
                }
            }
        }
        buildings
    }
}

impl WorldSource for DemoWorld {
    fn graph(&self) -> Arc<RoadGraph> {
        self.graph.clone()
    }

    fn tile(&self, tx: i32, tz: i32) -> Option<Tile> {
        if tx.abs() > EXTENT || tz.abs() > EXTENT {
            return None;
        }
        let terrain = HeightGrid {
            n: SAMPLES,
            cell: (pitstop_map::tile::TILE_SIZE / f64::from(SAMPLES - 1)) as f32,
            heights: vec![GROUND as f32; usize::from(SAMPLES).pow(2)],
        };
        Some(Tile {
            tx,
            tz,
            terrain,
            buildings: self.buildings((tx, tz)),
            trees: Vec::new(),
            lights: Vec::new(),
        })
    }
}

/// SplitMix64: a seeded generator, so the demo city is the same every run.
struct Rng(u64);

impl Rng {
    /// Uniform in [0, 1).
    fn f64(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }

    fn below(&mut self, n: usize) -> usize {
        (self.f64() * n as f64) as usize
    }
}
