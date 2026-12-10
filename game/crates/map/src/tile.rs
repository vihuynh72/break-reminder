//! Map tiles: the terrain, buildings and street furniture of one square of the world.

use glam::{DVec2, DVec3};
use serde::{Deserialize, Serialize};

/// Side of a tile in meters.
pub const TILE_SIZE: f64 = 512.0;

/// The tile that contains a world position.
pub fn tile_of(x: f64, z: f64) -> (i32, i32) {
    (
        (x / TILE_SIZE).floor() as i32,
        (z / TILE_SIZE).floor() as i32,
    )
}

/// Terrain heights on a square grid of `n` by `n` samples, row by row from
/// the tile's north-west corner, with `cell` meters between samples.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HeightGrid {
    pub n: u16,
    pub cell: f32,
    pub heights: Vec<f32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Building {
    /// The outline on the ground plane, as `(x, z)` points in world meters.
    pub footprint: Vec<DVec2>,
    pub base_y: f32,
    pub height: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Tree {
    pub pos: DVec3,
    pub height: f32,
    pub crown: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LightPole {
    pub pos: DVec3,
    pub height: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Tile {
    pub tx: i32,
    pub tz: i32,
    pub terrain: HeightGrid,
    pub buildings: Vec<Building>,
    pub trees: Vec<Tree>,
    pub lights: Vec<LightPole>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tile_of_floors_negative_positions() {
        assert_eq!(tile_of(10.0, 600.0), (0, 1));
        assert_eq!(tile_of(-0.5, -512.5), (-1, -2));
    }
}
