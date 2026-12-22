//! Terrain tiles resampled from the USGS elevation grid.

use glam::DVec2;
use pitstop_map::ground::MapGround;
use pitstop_map::tile::{HeightGrid, TILE_SIZE};

use crate::sources::Dem;

/// Samples per tile side. The last row and column lie on the next tile's
/// first, so neighbouring tiles agree along their shared edge.
pub const SAMPLES: u16 = 129;
/// Meters between samples.
pub const CELL: f64 = TILE_SIZE / (SAMPLES - 1) as f64;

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

/// The terrain of tile `(tx, tz)`, sampled at whole multiples of `CELL` in
/// world meters and fitted to the roads at ground level, so it neither pokes
/// through a road nor leaves one floating.
pub fn tile_terrain(dem: &Dem, tx: i32, tz: i32, roads: &MapGround) -> HeightGrid {
    // With the cells round the tile, so that neighbouring tiles agree on what
    // is lowered along their shared edge.
    let (n, side) = (usize::from(SAMPLES), usize::from(SAMPLES) + 2);
    let corner = DVec2::new(f64::from(tx), f64::from(tz)) * TILE_SIZE - CELL;
    let at = |k: usize| corner + DVec2::new((k % side) as f64, (k / side) as f64) * CELL;
    let laid: Vec<(f64, f64)> = (0..side * side)
        .map(at)
        .map(|p| roads.land(p.x, p.y, height(dem, p)))
        .collect();
    let mut lower = vec![0.0_f64; side * side];
    for k in (0..side * (side - 1)).filter(|k| k % side < side - 1) {
        let corners = [k, k + 1, k + side, k + side + 1];
        if corners.iter().any(|&c| laid[c].1 < CELL) {
            let over = over(at(k), corners.map(|c| laid[c].0), roads);
            for c in corners {
                lower[c] = lower[c].max(over);
            }
        }
    }
    let inner = (0..n * n).map(|k| (k / n + 1) * side + k % n + 1);
    HeightGrid {
        n: SAMPLES,
        cell: CELL as f32,
        heights: inner.map(|k| (laid[k].0 - lower[k]) as f32).collect(),
    }
}

/// How far the land in the cell at `corner`, straight between the heights of
/// its corners, comes up over a road that dips or bends there.
fn over(corner: DVec2, corners: [f64; 4], roads: &MapGround) -> f64 {
    let steps = 2 * CELL as usize;
    let inside = (1..steps * steps).filter_map(|k| {
        let part = DVec2::new((k % steps) as f64, (k / steps) as f64) / steps as f64;
        let (h, p) = (top(corners, part), corner + part * CELL);
        let road = roads.road_near(p.x, p.y, h, f64::MIN_POSITIVE)?.0;
        Some(h - road)
    });
    inside.fold(0.0, f64::max)
}

/// The land at `(u, v)`, 0 to 1 across a cell with these corners: the higher
/// of what is drawn, in two halves, and what is felt, one curved piece.
fn top([nw, ne, sw, se]: [f64; 4], DVec2 { x: u, y: v }: DVec2) -> f64 {
    let split = if v > u {
        (sw - nw) * v + (se - sw) * u
    } else {
        (ne - nw) * u + (se - ne) * v
    };
    let curved = (nw * (1.0 - u) + ne * u) * (1.0 - v) + (sw * (1.0 - u) + se * u) * v;
    (nw + split).max(curved)
}
