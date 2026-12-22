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
        .map(|k| lay(at(k), height(dem, at(k)), roads))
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

/// The height of the land at `p`, `ground` before the roads, and how far it
/// lies past the edge of one. The ground under bridges keeps its own height,
/// as far as it stays under them.
fn lay(p: DVec2, ground: f64, roads: &MapGround) -> (f64, f64) {
    let (mut h, mut past) = (ground, f64::INFINITY);
    if let Some((road, outside)) = roads.verge_near(p.x, p.y, ground, REACH) {
        let t = ((outside - SHOULDER) / BLEND).clamp(0.0, 1.0);
        (h, past) = (road + (ground - road) * t, outside);
    }
    let top = roads.ceiling(p.x, p.y, h, SHOULDER + VERGE);
    (top.map_or(h, |top| h.min(top)), past)
}

/// How far the land in the cell at `corner`, straight between the heights of
/// its corners, comes up over a road that dips or bends there.
fn over(corner: DVec2, [nw, ne, sw, se]: [f64; 4], roads: &MapGround) -> f64 {
    let steps = CELL as usize;
    let inside = (1..steps * steps).filter_map(|k| {
        let (u, v) = ((k % steps) as f64 / CELL, (k / steps) as f64 / CELL);
        // As drawn, in two halves, and as one curved piece.
        let split = nw
            + if v > u {
                (sw - nw) * v + (se - sw) * u
            } else {
                (ne - nw) * u + (se - ne) * v
            };
        let curved = (nw * (1.0 - u) + ne * u) * (1.0 - v) + (sw * (1.0 - u) + se * u) * v;
        let (h, p) = (split.max(curved), corner + DVec2::new(u, v) * CELL);
        let road = roads.road_near(p.x, p.y, h, f64::MIN_POSITIVE)?.0;
        Some(h - road)
    });
    inside.fold(0.0, f64::max)
}
