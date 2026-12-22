//! Terrain tiles resampled from the USGS elevation grid.

use std::collections::HashMap;

use glam::{DVec2, DVec3};
use pitstop_map::graph::RoadGraph;
use pitstop_map::ground::{inside, MapGround, Patch};
use pitstop_map::street::LIFT;
use pitstop_map::tile::{tile_of, HeightGrid, Tile, TILE_SIZE};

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

/// Where the land of `tiles` comes up over the drawn pavement of a road, a
/// bridge or an intersection, looked at every meter or less: the place and by
/// how much.
pub fn over_pavement(graph: &RoadGraph, roads: &MapGround, tiles: &[Tile]) -> Vec<(DVec3, f64)> {
    let tiles: HashMap<_, _> = (tiles.iter())
        .map(|tile| ((tile.tx, tile.tz), &tile.terrain))
        .collect();
    let land = |p: DVec2| {
        let (tx, tz) = tile_of(p.x, p.y);
        let grid = tiles.get(&(tx, tz))?;
        let at = (p - DVec2::new(f64::from(tx), f64::from(tz)) * TILE_SIZE) / CELL;
        let cell = at.floor().min(DVec2::splat(f64::from(grid.n) - 2.0));
        let k = cell.y as usize * usize::from(grid.n) + cell.x as usize;
        let corners = [0, 1, grid.n.into(), usize::from(grid.n) + 1];
        Some(top(
            corners.map(|c| f64::from(grid.heights[k + c])),
            at - cell,
        ))
    };
    let mut found = Vec::new();
    let mut look = |p: DVec2, y: f64| {
        let Some(h) = land(p).filter(|h| h - y > LIFT) else {
            return;
        };
        // Another road may lie over this one.
        let on = roads.road_near(p.x, p.y, h, f64::MIN_POSITIVE);
        if on.is_none_or(|(road, _)| h - road > LIFT) {
            found.push((DVec3::new(p.x, h, p.y), h - y));
        }
    };
    for segment in &graph.segments {
        let half = f64::from(segment.width) / 2.0 - 0.05;
        let lanes = half.ceil();
        for w in segment.centerline.windows(2) {
            let (a, along) = (w[0], w[1] - w[0]);
            let right = DVec2::new(-along.z, along.x).normalize_or_zero();
            let steps = along.length().ceil();
            for k in 0..=steps as usize {
                let on = a + along * (k as f64 / steps.max(1.0));
                for side in -(lanes as i32)..=lanes as i32 {
                    let off = right * half * f64::from(side) / lanes;
                    look(DVec2::new(on.x, on.z) + off, on.y);
                }
            }
        }
    }
    for (n, node) in graph.nodes.iter().enumerate() {
        let Some(&first) = node.outline.first() else {
            continue;
        };
        let patch = Patch::new(graph, n as u32);
        let (lo, hi) =
            (node.outline.iter()).fold((first, first), |(a, b), &p| (a.min(p), b.max(p)));
        let across = (hi - lo).ceil();
        for k in 0..((across.x + 1.0) * (across.y + 1.0)) as usize {
            let wide = across.x as usize + 1;
            let p = lo + DVec2::new((k % wide) as f64, (k / wide) as f64);
            if inside(&node.outline, p) {
                look(p, patch.height(p));
            }
        }
    }
    found
}
