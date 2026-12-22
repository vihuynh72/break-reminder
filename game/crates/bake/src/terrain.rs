//! Terrain tiles resampled from the USGS elevation grid.

use glam::DVec2;
use pitstop_map::ground::{MapGround, REACH, VERGE};
use pitstop_map::tile::{HeightGrid, TILE_SIZE};

use crate::sources::Dem;

/// Samples per tile side. The last row and column lie on the next tile's
/// first, so neighbouring tiles agree along their shared edge.
pub const SAMPLES: u16 = 129;
/// Meters between samples.
pub const CELL: f64 = TILE_SIZE / (SAMPLES - 1) as f64;

/// The terrain of tile `(tx, tz)`, sampled at whole multiples of `CELL` in
/// world meters.
pub fn tile_terrain(dem: &Dem, tx: i32, tz: i32) -> HeightGrid {
    let corner = DVec2::new(f64::from(tx), f64::from(tz)) * TILE_SIZE;
    let n = usize::from(SAMPLES);
    HeightGrid {
        n: SAMPLES,
        cell: CELL as f32,
        heights: (0..n * n)
            .map(|k| {
                let offset = DVec2::new((k % n) as f64, (k / n) as f64) * CELL;
                height(dem, corner + offset) as f32
            })
            .collect(),
    }
}

/// The elevation at a world position, blended from the four nearest samples.
/// Positions beyond the grid take its nearest edge. Needs 2 by 2 samples or more.
pub fn height(dem: &Dem, p: DVec2) -> f64 {
    let last = DVec2::new((dem.cols - 1) as f64, (dem.rows - 1) as f64);
    let f = ((p - dem.origin) / dem.spacing).clamp(DVec2::ZERO, last);
    let (c, r) = (
        (f.x as usize).min(dem.cols - 2),
        (f.y as usize).min(dem.rows - 2),
    );
    let (u, v) = (f.x - c as f64, f.y - r as f64);
    let h = |c: usize, r: usize| f64::from(dem.heights[r * dem.cols + c]);
    let north = h(c, r) + (h(c + 1, r) - h(c, r)) * u;
    let south = h(c, r + 1) + (h(c + 1, r + 1) - h(c, r + 1)) * u;
    north + (south - north) * v
}

/// Meters past a road edge where the terrain still takes the road's height,
/// and the meters after that over which it blends back to the elevation.
const SHOULDER: f64 = 1.0;
const BLEND: f64 = 8.0;

/// Fits the terrain of tile `(tx, tz)` to the roads at ground level, so it
/// neither pokes through a road nor leaves one floating. The ground under
/// bridges keeps its own height, as far as it stays under them.
pub fn fit_to_roads(grid: &mut HeightGrid, tx: i32, tz: i32, roads: &MapGround) {
    let corner = DVec2::new(f64::from(tx), f64::from(tz)) * TILE_SIZE;
    let n = usize::from(grid.n);
    let cell = f64::from(grid.cell);
    for (k, h) in grid.heights.iter_mut().enumerate() {
        let p = corner + DVec2::new((k % n) as f64, (k / n) as f64) * cell;
        let ground = f64::from(*h);
        if let Some((road, outside)) = roads.verge_near(p.x, p.y, ground, REACH) {
            let t = ((outside - SHOULDER) / BLEND).clamp(0.0, 1.0);
            *h = (road + (ground - road) * t) as f32;
        }
        if let Some(top) = roads.ceiling(p.x, p.y, f64::from(*h), SHOULDER + VERGE) {
            *h = h.min(top as f32);
        }
    }
}
