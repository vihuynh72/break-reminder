//! The land of a pack wider than one box: what lies near the freeways and what
//! they ring.

use std::collections::BTreeSet;

use glam::DVec2;
use pitstop_core::geo::{to_latlon, to_local};
use pitstop_map::tile::{tile_of, TILE_SIZE};

use crate::sources::DEM_SPACING;
use crate::Bbox;

/// Tiles as `(tz, tx)`, so they come row by row from the north-west.
pub type TileSet = BTreeSet<(i32, i32)>;

/// Land this near a freeway is in the area, m.
const LAND: f64 = 1000.0;
/// Roads are closed this far inside the last tiles, so there is land past the
/// closure, m.
const EDGE: f64 = 40.0;

/// A box in local meters: its north-west and south-east corners.
fn corners(b: &Bbox) -> [DVec2; 2] {
    [to_local(b.n, b.w), to_local(b.s, b.e)]
}

fn tiles_from(lo: DVec2, hi: DVec2) -> impl Iterator<Item = (i32, i32)> {
    let ((x0, z0), (x1, z1)) = (tile_of(lo.x, lo.y), tile_of(hi.x, hi.y));
    (z0..=z1).flat_map(move |tz| (x0..=x1).map(move |tx| (tz, tx)))
}

/// Every tile the box touches.
pub fn whole(b: &Bbox) -> TileSet {
    let [lo, hi] = corners(b);
    tiles_from(lo, hi).collect()
}

/// Whether a box touches any of `tiles` or their edge.
pub fn touches(tiles: &TileSet, b: &Bbox) -> bool {
    let [lo, hi] = corners(b);
    tiles_from(lo - EDGE, hi + EDGE).any(|t| tiles.contains(&t))
}

/// `b` with its north-west corner moved by less than a sample, so that its
/// elevation samples lie in the grid of those of `to`.
pub fn aligned(b: &Bbox, to: &Bbox) -> Bbox {
    let [from, _] = corners(to);
    let samples = ((corners(b)[0] - from) / DEM_SPACING).round();
    let (n, w) = to_latlon(from + samples * DEM_SPACING);
    Bbox { n, w, ..*b }
}

/// The tiles wholly inside `b` that lie near a freeway, and those they ring.
pub fn ring(freeways: &[Vec<DVec2>], b: &Bbox) -> TileSet {
    let [lo, hi] = corners(b);
    let inner = |v: DVec2| (v / TILE_SIZE).ceil() * TILE_SIZE;
    // One tile more each way, for the outside to go round.
    let (first, last) = (inner(lo) - TILE_SIZE, -inner(-hi));
    let mut near = TileSet::new();
    for p in freeways.iter().flat_map(|line| along(line, LAND / 10.0)) {
        for (tz, tx) in tiles_from(p - LAND, p + LAND) {
            let corner = DVec2::new(f64::from(tx), f64::from(tz)) * TILE_SIZE;
            let inside = corner.cmpge(first + TILE_SIZE).all() && corner.cmplt(last).all();
            if inside && p.clamp(corner, corner + TILE_SIZE).distance(p) <= LAND {
                near.insert((tz, tx));
            }
        }
    }
    let all: TileSet = tiles_from(first, last).collect();
    let mut open: Vec<(i32, i32)> = all.first().copied().into_iter().collect();
    let mut outside = TileSet::new();
    while let Some((tz, tx)) = open.pop() {
        let t = (tz, tx);
        if all.contains(&t) && !near.contains(&t) && outside.insert(t) {
            open.extend([(tz - 1, tx), (tz + 1, tx), (tz, tx - 1), (tz, tx + 1)]);
        }
    }
    &all - &outside
}

/// Points at most `step` apart along a line.
fn along(line: &[DVec2], step: f64) -> impl Iterator<Item = DVec2> + '_ {
    let between = move |w: &[DVec2]| {
        let (a, b) = (w[0], w[1]);
        let n = (a.distance(b) / step).ceil().max(1.0) as usize;
        (0..n).map(move |k| a.lerp(b, k as f64 / n as f64))
    };
    line.windows(2)
        .flat_map(between)
        .chain(line.last().copied())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sources::{dem_grid, Dem};

    /// A box from `lo` to `hi` in local meters.
    fn bbox(lo: DVec2, hi: DVec2) -> Bbox {
        let ((n, w), (s, e)) = (to_latlon(lo), to_latlon(hi));
        Bbox { s, w, n, e }
    }

    #[test]
    fn the_area_is_the_land_along_the_freeways_and_inside_them() {
        let half = 6000.0;
        let corner = |x: f64, z: f64| DVec2::new(x, z) * half;
        let square = [
            (-1.0, -1.0),
            (1.0, -1.0),
            (1.0, 1.0),
            (-1.0, 1.0),
            (-1.0, -1.0),
        ];
        let freeway: Vec<DVec2> = square.map(|(x, z)| corner(x, z)).to_vec();
        let b = bbox(DVec2::splat(-10_000.0), DVec2::splat(6500.0));
        let tiles = ring(&[freeway], &b);
        let has = |x: f64, z: f64| {
            let (tx, tz) = tile_of(x, z);
            tiles.contains(&(tz, tx))
        };
        // Beside it, inside it, too far out, and past the edge of the box.
        assert!(has(-6900.0, 0.0) && has(0.0, 0.0));
        assert!(!has(-7700.0, 0.0) && !has(6900.0, 0.0));
        assert!(touches(&tiles, &bbox(DVec2::ZERO, DVec2::splat(10.0))));
        assert!(!touches(
            &tiles,
            &bbox(DVec2::splat(-9000.0), DVec2::splat(-8000.0))
        ));
    }

    #[test]
    fn elevation_of_a_box_inside_another_stands_where_it_was() {
        let inner = bbox(DVec2::new(31.3, -8.9), DVec2::new(61.3, 11.1));
        let outer = aligned(&bbox(DVec2::splat(-50.0), DVec2::splat(99.0)), &inner);
        let dem = |b: &Bbox, height: f32| {
            let (nw, cols, rows) = dem_grid(b);
            Dem {
                origin: nw + DVec2::splat(DEM_SPACING / 2.0),
                spacing: DEM_SPACING,
                cols,
                rows,
                heights: vec![height; cols * rows],
            }
        };
        let (mut all, part) = (dem(&outer, 0.0), dem(&inner, 7.0));
        all.lay(&part);
        let laid: Vec<usize> = (0..all.heights.len())
            .filter(|&i| all.heights[i] == 7.0)
            .collect();
        assert_eq!(laid.len(), part.heights.len());
        let first = DVec2::new((laid[0] % all.cols) as f64, (laid[0] / all.cols) as f64);
        let at = all.origin + first * DEM_SPACING;
        assert!(at.distance(part.origin) < 1e-6, "{at}");
    }
}
