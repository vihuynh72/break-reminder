//! A demo world until map packs exist: the test grid city on flat ground at
//! downtown San José's height.

use super::WorldSource;
use bevy::math::DVec3;
use pitstop_map::{
    fixtures::grid_city,
    graph::RoadGraph,
    tile::{HeightGrid, Tile},
};
use std::sync::Arc;

pub const GROUND: f64 = 26.0;
/// Tiles further than this from the origin, in either axis, are off the map.
const EXTENT: i32 = 4;
const SAMPLES: u16 = 33;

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
            buildings: Vec::new(),
            trees: Vec::new(),
            lights: Vec::new(),
        })
    }
}
