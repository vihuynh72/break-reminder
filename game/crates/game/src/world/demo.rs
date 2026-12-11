//! A demo world until map packs exist: flat ground at downtown San José's
//! height.

use super::WorldSource;
use pitstop_map::tile::{HeightGrid, Tile};

pub const GROUND: f64 = 26.0;
/// Tiles further than this from the origin, in either axis, are off the map.
const EXTENT: i32 = 4;
const SAMPLES: u16 = 33;

pub struct DemoWorld;

impl WorldSource for DemoWorld {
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
