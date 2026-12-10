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

impl HeightGrid {
    /// The height `x` meters east and `z` meters south of the tile's north-west
    /// corner, blended from the four nearest samples. Positions off the grid
    /// take the nearest edge. Needs `n >= 2` and `n * n` heights.
    pub fn sample(&self, x: f64, z: f64) -> f64 {
        let n = usize::from(self.n);
        let last = (n - 1) as f64;
        let (fx, fz) = (
            (x / f64::from(self.cell)).clamp(0.0, last),
            (z / f64::from(self.cell)).clamp(0.0, last),
        );
        let (i, j) = ((fx as usize).min(n - 2), (fz as usize).min(n - 2));
        let (u, v) = (fx - i as f64, fz - j as f64);
        let h = |i: usize, j: usize| f64::from(self.heights[j * n + i]);
        let north = h(i, j) + (h(i + 1, j) - h(i, j)) * u;
        let south = h(i, j + 1) + (h(i + 1, j + 1) - h(i, j + 1)) * u;
        north + (south - north) * v
    }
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

    #[test]
    fn height_grid_blends_and_clamps() {
        let grid = HeightGrid {
            n: 2,
            cell: 10.0,
            heights: vec![0.0, 10.0, 20.0, 30.0],
        };
        assert_eq!(grid.sample(5.0, 5.0), 15.0);
        assert_eq!(grid.sample(10.0, 0.0), 10.0);
        assert_eq!(grid.sample(-50.0, 99.0), 20.0);
    }
}
