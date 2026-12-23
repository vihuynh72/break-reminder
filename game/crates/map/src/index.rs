//! Spatial lookups over the road graph on a uniform grid of square cells.

use crate::graph::{LaneId, LaneKind, RoadGraph};
use glam::{DVec2, DVec3};

/// Grids never grow past this many cells, at 4 bytes each; wider maps get
/// bigger cells. A map 45 km square keeps cells of 16 m.
const MAX_CELLS: i64 = 1 << 23;

/// Item ids bucketed by the cells their bounding boxes touch, on the `(x, z)` plane.
#[derive(Debug, PartialEq)]
pub(crate) struct Grid {
    cell: f64,
    origin: DVec2,
    w: i64,
    h: i64,
    /// Where each cell's ids start in `ids`, row by row, and where the last
    /// one's end.
    starts: Vec<u32>,
    ids: Vec<u32>,
}

impl Grid {
    /// `boxes` holds an item id and the low and high corners of one of its boxes.
    pub(crate) fn new(mut cell: f64, boxes: &[(u32, DVec2, DVec2)]) -> Grid {
        let valid = || {
            boxes
                .iter()
                .filter(|(_, a, b)| a.is_finite() && b.is_finite())
        };
        let (mut lo, mut hi) = (DVec2::INFINITY, DVec2::NEG_INFINITY);
        for (_, a, b) in valid() {
            (lo, hi) = (lo.min(*a), hi.max(*b));
        }
        if lo.x > hi.x {
            (lo, hi) = (DVec2::ZERO, DVec2::ZERO);
        }
        let dims = loop {
            let dims = ((hi - lo) / cell).floor() + 1.0;
            if dims.x * dims.y <= MAX_CELLS as f64 {
                break dims.as_i64vec2();
            }
            cell *= 2.0;
        };
        let mut grid = Grid {
            cell,
            origin: lo,
            w: dims.x,
            h: dims.y,
            starts: vec![0; (dims.x * dims.y) as usize + 1],
            ids: Vec::new(),
        };
        // Counts what each cell holds, then files it. An item's boxes that
        // follow one another file it once in a cell.
        let each = |grid: &mut Grid, file: &mut dyn FnMut(&mut Grid, usize, u32)| {
            let mut last = vec![u32::MAX; grid.starts.len()];
            for &(id, a, b) in valid() {
                let ((i0, j0), (i1, j1)) = (grid.key(a.x, a.y), grid.key(b.x, b.y));
                for j in j0..=j1 {
                    for i in i0..=i1 {
                        let k = (j * grid.w + i) as usize;
                        if std::mem::replace(&mut last[k], id) != id {
                            file(grid, k, id);
                        }
                    }
                }
            }
        };
        each(&mut grid, &mut |grid, k, _| grid.starts[k + 1] += 1);
        for k in 1..grid.starts.len() {
            grid.starts[k] += grid.starts[k - 1];
        }
        let mut next = grid.starts.clone();
        grid.ids = vec![0; next[next.len() - 1] as usize];
        each(&mut grid, &mut |grid, k, id| {
            grid.ids[next[k] as usize] = id;
            next[k] += 1;
        });
        grid
    }

    fn key(&self, x: f64, z: f64) -> (i64, i64) {
        (
            ((x - self.origin.x) / self.cell).floor() as i64,
            ((z - self.origin.y) / self.cell).floor() as i64,
        )
    }

    fn cell(&self, i: i64, j: i64) -> &[u32] {
        if (0..self.w).contains(&i) && (0..self.h).contains(&j) {
            let k = (j * self.w + i) as usize;
            &self.ids[self.starts[k] as usize..self.starts[k + 1] as usize]
        } else {
            &[]
        }
    }

    /// The items whose boxes may hold the point.
    pub(crate) fn at(&self, x: f64, z: f64) -> &[u32] {
        let (i, j) = self.key(x, z);
        self.cell(i, j)
    }

    /// The items whose boxes may reach into the box from `lo` to `hi`, in order.
    pub(crate) fn within(&self, lo: DVec2, hi: DVec2) -> Vec<u32> {
        let ((i0, j0), (i1, j1)) = (self.key(lo.x, lo.y), self.key(hi.x, hi.y));
        let mut ids = Vec::new();
        for j in j0.max(0)..=j1.min(self.h - 1) {
            for i in i0.max(0)..=i1.min(self.w - 1) {
                ids.extend_from_slice(self.cell(i, j));
            }
        }
        ids.sort_unstable();
        ids.dedup();
        ids
    }

    /// The item with the smallest `dist`, which returns `None` for items to skip
    /// and must never be less than the item's distance on the `(x, z)` plane.
    pub(crate) fn nearest(
        &self,
        x: f64,
        z: f64,
        mut dist: impl FnMut(u32) -> Option<f64>,
    ) -> Option<u32> {
        let (ci, cj) = self.key(x, z);
        if ci.unsigned_abs().max(cj.unsigned_abs()) > 1 << 40 {
            return None;
        }
        let mut best: Option<(u32, f64)> = None;
        let mut scan = |i: i64, j: i64, best: &mut Option<(u32, f64)>| {
            for &id in self.cell(i, j) {
                if let Some(d) = dist(id) {
                    if best.is_none_or(|(_, b)| d < b) {
                        *best = Some((id, d));
                    }
                }
            }
        };
        // Rings of cells around the point, skipping rings that miss the grid.
        let first = [-ci, ci - (self.w - 1), -cj, cj - (self.h - 1), 0]
            .into_iter()
            .max()
            .unwrap();
        let last = [ci, self.w - 1 - ci, cj, self.h - 1 - cj]
            .into_iter()
            .map(i64::abs)
            .max()
            .unwrap();
        for r in first..=last {
            for j in (cj - r).max(0)..=(cj + r).min(self.h - 1) {
                if j == cj - r || j == cj + r {
                    for i in (ci - r).max(0)..=(ci + r).min(self.w - 1) {
                        scan(i, j, &mut best);
                    }
                } else {
                    scan(ci - r, j, &mut best);
                    scan(ci + r, j, &mut best);
                }
            }
            // Anything not seen yet lies at least `r` whole cells away.
            if best.is_some_and(|(_, b)| b <= r as f64 * self.cell) {
                break;
            }
        }
        best.map(|(id, _)| id)
    }
}

/// One straight piece of a lane path.
struct Piece {
    lane: LaneId,
    a: DVec3,
    b: DVec3,
    /// Meters along the lane where the piece starts.
    along: f64,
}

/// Finds the drive lane under a car.
pub struct LaneIndex {
    pieces: Vec<Piece>,
    grid: Grid,
}

impl LaneIndex {
    pub fn new(graph: &RoadGraph) -> LaneIndex {
        let mut pieces = Vec::new();
        for (id, lane) in graph.lanes.iter().enumerate() {
            if lane.kind != LaneKind::Drive {
                continue;
            }
            let mut along = 0.0;
            for w in lane.path.windows(2) {
                if w[0] != w[1] {
                    pieces.push(Piece {
                        lane: id as LaneId,
                        a: w[0],
                        b: w[1],
                        along,
                    });
                }
                along += w[0].distance(w[1]);
            }
        }
        let boxes: Vec<_> = pieces
            .iter()
            .enumerate()
            .map(|(i, p)| (i as u32, flat(p.a.min(p.b)), flat(p.a.max(p.b))))
            .collect();
        LaneIndex {
            grid: Grid::new(32.0, &boxes),
            pieces,
        }
    }

    /// The closest drive lane running within 90 degrees of `yaw`, and how far
    /// along it the closest point lies. Yaw 0 faces −Z; positive yaw turns left.
    pub fn nearest(&self, pos: DVec3, yaw: f64) -> Option<(LaneId, f32)> {
        let facing = DVec3::new(-yaw.sin(), 0.0, -yaw.cos());
        let t =
            |p: &Piece| ((pos - p.a).dot(p.b - p.a) / p.a.distance_squared(p.b)).clamp(0.0, 1.0);
        let id = self.grid.nearest(pos.x, pos.z, |i| {
            let p = &self.pieces[i as usize];
            ((p.b - p.a).dot(facing) > 0.0).then(|| pos.distance(p.a.lerp(p.b, t(p))))
        })?;
        let p = &self.pieces[id as usize];
        Some((p.lane, (p.along + t(p) * p.a.distance(p.b)) as f32))
    }
}

/// A point on the `(x, z)` plane.
pub(crate) fn flat(p: DVec3) -> DVec2 {
    DVec2::new(p.x, p.z)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::grid_city;
    use std::f64::consts::FRAC_PI_2;

    #[test]
    fn nearest_lane_respects_heading() {
        let graph = grid_city(3);
        let index = LaneIndex::new(&graph);
        // The first street runs east; its midpoint is as near its east lane as its west lane.
        let street = &graph.segments[0];
        let mid = street.centerline[0].lerp(street.centerline[1], 0.5);

        let (lane, along) = index.nearest(mid, -FRAC_PI_2).unwrap();
        assert_eq!(lane, street.lanes_fwd[0]);
        assert!((along - graph.lanes[lane as usize].length / 2.0).abs() < 0.01);

        let (lane, _) = index.nearest(mid, FRAC_PI_2).unwrap();
        assert_eq!(lane, street.lanes_back[0]);
    }

    #[test]
    fn a_map_of_a_whole_region_keeps_its_small_cells() {
        let at = |x: f64, z: f64| (DVec2::new(x, z), DVec2::new(x + 20.0, z + 1.0));
        let (a, b) = (at(0.0, 0.0), at(45_000.0, 45_000.0));
        // Each in the cells its boxes touch, once where two of them do.
        let grid = Grid::new(16.0, &[(7, a.0, a.1), (7, a.0, a.1), (8, b.0, b.1)]);
        assert_eq!(grid.cell, 16.0);
        assert_eq!([grid.at(1.0, 1.0), grid.at(17.0, 1.0)], [&[7], &[7]]);
        assert_eq!(grid.at(45_010.0, 45_000.5), [8]);
        assert!(grid.at(33.0, 1.0).is_empty() && grid.at(-1.0, 0.0).is_empty());
        assert_eq!(grid.nearest(30_000.0, 30_000.0, |_| Some(1.0)), Some(8));
    }

    #[test]
    fn nearest_lane_found_far_outside_the_map() {
        let graph = grid_city(3);
        let index = LaneIndex::new(&graph);
        assert!(index
            .nearest(DVec3::new(5000.0, 0.0, 0.0), FRAC_PI_2)
            .is_some());
        assert_eq!(
            LaneIndex::new(&RoadGraph::default()).nearest(DVec3::ZERO, 0.0),
            None
        );
    }
}
