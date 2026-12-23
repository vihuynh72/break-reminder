//! Terrain tiles resampled from the USGS elevation grid.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

use glam::{DVec2, DVec3};
use pitstop_core::geo::to_local;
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

/// Where the survey caught the pit dug for a building that stands there today,
/// latitude and longitude.
const PITS: [(f64, f64); 8] = [
    (37.32009, -121.9511),
    (37.32012, -121.95242),
    (37.41097, -121.88887),
    (37.38547, -122.05481),
    (37.39866, -122.06204),
    (37.38554, -122.00077),
    (37.33217, -121.89554),
    (37.37335, -121.93079),
];
/// A pit and the land round it lie within this many meters of there.
const AROUND: f64 = 150.0;
/// It is as deep as this at least, and its sides end this far past where it is, m.
const DEEP: f32 = 0.3;
const SIDES: f64 = 6.0;

/// Fills the pits of building sites with land like that around them.
pub fn fill_pits(dem: &mut Dem) {
    PITS.iter()
        .for_each(|&(lat, lon)| fill(dem, to_local(lat, lon)));
}

/// Fills the hollow at `p`, if the grid has the land round it.
fn fill(dem: &mut Dem, p: DVec2) {
    let n = (2.0 * AROUND / dem.spacing) as usize;
    let first = ((p - AROUND - dem.origin) / dem.spacing).round();
    let last = first + n as f64;
    if first.min_element() < 0.0 || last.x >= dem.cols as f64 || last.y >= dem.rows as f64 {
        return;
    }
    let at = |k: usize| (first.y as usize + k / n) * dem.cols + first.x as usize + k % n;
    let land: Vec<f32> = (0..n * n).map(|k| dem.heights[at(k)]).collect();
    let rim = |k: usize| k % n == 0 || k % n == n - 1 || k / n == 0 || k / n == n - 1;
    // How high water would stand, let in from the lowest place on.
    let mut water = vec![f32::INFINITY; n * n];
    let order = |h: f32| Reverse((h * 1000.0) as i64);
    let mut next = BinaryHeap::new();
    for k in (0..n * n).filter(|&k| rim(k)) {
        water[k] = land[k];
        next.push((order(land[k]), k));
    }
    while let Some((_, k)) = next.pop() {
        for q in [k.wrapping_sub(1), k + 1, k.wrapping_sub(n), k + n] {
            if q < n * n && water[q].is_infinite() {
                water[q] = land[q].max(water[k]);
                next.push((order(water[q]), q));
            }
        }
    }
    let middle = n * n / 2 + n / 2;
    if water[middle] - land[middle] < DEEP {
        return;
    }
    let mut pit = vec![middle];
    let mut within = vec![false; n * n];
    let mut i = 0;
    while let Some(&k) = pit.get(i) {
        i += 1;
        for q in [k - 1, k + 1, k - n, k + n] {
            if !rim(q) && !within[q] && water[q] - land[q] > DEEP {
                within[q] = true;
                pit.push(q);
            }
        }
    }
    let place = |k: usize| DVec2::new((k % n) as f64, (k / n) as f64) * dem.spacing;
    let near = |k: usize| pit.iter().any(|&q| place(k).distance(place(q)) <= SIDES);
    let made: Vec<usize> = (0..n * n).filter(|&k| near(k)).collect();
    made.iter().for_each(|&k| within[k] = true);
    let edge: Vec<usize> = (0..n * n)
        .filter(|&k| !within[k] && !rim(k))
        .filter(|&k| [k - 1, k + 1, k - n, k + n].iter().any(|&q| within[q]))
        .collect();
    // The land at its edge, the nearer the more.
    for k in made {
        let (mut sum, mut all) = (0.0, 0.0);
        for &e in &edge {
            let part = place(k).distance_squared(place(e)).recip();
            sum += f64::from(land[e]) * part;
            all += part;
        }
        dem.heights[at(k)] = (sum / all) as f32;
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
    let mut heights: Vec<f64> = laid.iter().map(|&(h, _)| h).collect();
    for k in (0..side * (side - 1)).filter(|k| k % side < side - 1) {
        let corners = [k, k + 1, k + side, k + side + 1];
        if corners.iter().any(|&c| laid[c].1 < CELL) {
            let low = under(at(k), corners.map(|c| laid[c].0), roads);
            for (c, h) in corners.into_iter().zip(low) {
                heights[c] = heights[c].min(h);
            }
        }
    }
    let inner = (0..n * n).map(|k| (k / n + 1) * side + k % n + 1);
    HeightGrid {
        n: SAMPLES,
        cell: CELL as f32,
        heights: inner.map(|k| heights[k] as f32).collect(),
    }
}

/// The corners of the cell at `corner`, lowered so that the land between them
/// stays under every pavement there: to the height beside them of each road
/// the land comes up over, the lower one where two pass over each other, and
/// all by what a dip or bend in it still leaves over it.
fn under(corner: DVec2, corners: [f64; 4], roads: &MapGround) -> [f64; 4] {
    const STEPS: usize = 2 * CELL as usize;
    // Every bit of pavement lies this near a place looked at.
    let reach = CELL / STEPS as f64 * std::f64::consts::FRAC_1_SQRT_2;
    let paved: Vec<_> = (0..(STEPS + 1) * (STEPS + 1))
        .map(|k| DVec2::new((k % (STEPS + 1)) as f64, (k / (STEPS + 1)) as f64) / STEPS as f64)
        .filter_map(|part| Some((part, roads.lowest(corner + part * CELL, reach)?)))
        .collect();
    let mut low = corners;
    for &(part, (road, height)) in &paved {
        if top(low, part) > height {
            for (k, h) in low.iter_mut().enumerate() {
                let p = corner + DVec2::new((k % 2) as f64, (k / 2) as f64) * CELL;
                *h = h.min(roads.height_beside(road, p).unwrap_or(height));
            }
        }
    }
    let over = (paved.iter()).fold(0.0, |over: f64, &(part, (_, height))| {
        over.max(top(low, part) - height)
    });
    low.map(|h| h - over)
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

/// Every place where the land of `tiles` comes up over the drawn pavement of a
/// road, a bridge or an intersection, looked at every meter or less, and by
/// how much.
pub fn over_pavement(graph: &RoadGraph, tiles: &[Tile]) -> Vec<(DVec3, f64)> {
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
        if let Some(h) = land(p).filter(|h| h - y > LIFT) {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pit_is_filled_and_a_creek_is_not() {
        let slope = |x: f64, z: f64| 20.0 + 0.01 * x - 0.02 * z;
        let cols = 200;
        let land = |k: usize| {
            let (x, z) = ((k % cols) as f64 * 2.0, (k / cols) as f64 * 2.0);
            // 40 by 60 m and 4 m deep, and a creek 3 m deep that runs off south.
            let pit = (180.0..220.0).contains(&x) && (170.0..230.0).contains(&z);
            let creek = (260.0..270.0).contains(&x);
            let down = f64::from(u8::from(pit)) * 4.0 + f64::from(u8::from(creek)) * 3.0;
            (slope(x, z) - down) as f32
        };
        let mut dem = Dem {
            origin: DVec2::ZERO,
            spacing: 2.0,
            cols,
            rows: cols,
            heights: (0..cols * cols).map(land).collect(),
        };
        fill(&mut dem, DVec2::new(200.0, 200.0));
        for (x, z) in [
            (200.0, 200.0),
            (182.0, 172.0),
            (216.0, 226.0),
            (100.0, 100.0),
        ] {
            let off = height(&dem, DVec2::new(x, z)) - slope(x, z);
            assert!(off.abs() < 0.3, "{off:.2} m off at {x}, {z}");
        }
        let creek = DVec2::new(264.0, 200.0);
        assert!((height(&dem, creek) - slope(264.0, 200.0) + 3.0).abs() < 0.01);
        fill(&mut dem, creek);
        assert!((height(&dem, creek) - slope(264.0, 200.0) + 3.0).abs() < 0.01);
    }
}
