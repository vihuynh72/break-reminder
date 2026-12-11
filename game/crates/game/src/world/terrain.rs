//! Terrain: one grid of heights per tile, drawn twice, from every sample for
//! near tiles and from every fourth for far ones. A skirt hangs from the
//! edges of both, so where a near tile meets a far one no crack opens.

use super::Geometry;
use bevy::{math::DVec3, prelude::*};
use pitstop_map::tile::HeightGrid;

/// Samples from one vertex to the next in the far mesh.
pub const FAR_STEP: usize = 4;
/// How far the skirt hangs below the edge. On the downtown pack a far edge
/// strays at most 4.4 m from the near one.
const SKIRT: f64 = 6.0;

/// Adds the ground of the tile at `corner` from every `step`th sample, or
/// from every one when `step` does not divide the grid.
pub fn build(geometry: &mut Geometry, grid: &HeightGrid, corner: DVec3, step: usize) {
    let n = usize::from(grid.n);
    let step = if (n - 1) % step == 0 { step } else { 1 };
    // Vertices per side, and the meters between them.
    let m = (n - 1) / step + 1;
    let cell = f64::from(grid.cell) * step as f64;
    let height = |i: usize, j: usize| f64::from(grid.heights[(j * n + i) * step]);
    let point =
        |i: usize, j: usize| corner + DVec3::new(i as f64 * cell, height(i, j), j as f64 * cell);
    // The slope across the neighbouring vertices; one-sided at the edges, so
    // the two tiles of a seam agree on a plane.
    let normal = |i: usize, j: usize| {
        let (w, e) = (i.saturating_sub(1), (i + 1).min(m - 1));
        let (n, s) = (j.saturating_sub(1), (j + 1).min(m - 1));
        let dx = (height(e, j) - height(w, j)) / ((e - w) as f64 * cell);
        let dz = (height(i, s) - height(i, n)) / ((s - n) as f64 * cell);
        Vec3::new(-dx as f32, 1.0, -dz as f32).normalize()
    };
    let first = geometry.vertex_count();
    for j in 0..m {
        for i in 0..m {
            geometry.vertex(point(i, j), normal(i, j), Vec2::ZERO, Color::WHITE);
        }
    }
    let at = |(i, j): (usize, usize)| first + (j * m + i) as u32;
    for j in 0..m - 1 {
        for i in 0..m - 1 {
            geometry.quad([
                at((i, j)),
                at((i, j + 1)),
                at((i + 1, j + 1)),
                at((i + 1, j)),
            ]);
        }
    }
    // Around the edge counter-clockwise seen from above, so the skirt faces out.
    let last = m - 1;
    let ring: Vec<(usize, usize)> = (0..last)
        .map(|j| (0, j))
        .chain((0..last).map(|i| (i, last)))
        .chain((1..=last).rev().map(|j| (last, j)))
        .chain((1..=last).rev().map(|i| (i, 0)))
        .collect();
    let hem = geometry.vertex_count();
    for &(i, j) in &ring {
        let p = point(i, j) - DVec3::Y * SKIRT;
        geometry.vertex(p, normal(i, j), Vec2::ZERO, Color::WHITE);
    }
    for k in 0..ring.len() {
        let next = (k + 1) % ring.len();
        geometry.quad([
            hem + k as u32,
            hem + next as u32,
            at(ring[next]),
            at(ring[k]),
        ]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A bumpy 17 by 17 grid with 4 m cells.
    fn grid() -> HeightGrid {
        HeightGrid {
            n: 17,
            cell: 4.0,
            heights: (0..17 * 17)
                .map(|k| 20.0 + ((k % 17) as f32 * 0.7).sin() + (k / 17) as f32 * 0.3)
                .collect(),
        }
    }

    fn ground(step: usize) -> Geometry {
        let mut geometry = Geometry::new(DVec3::ZERO);
        build(&mut geometry, &grid(), DVec3::ZERO, step);
        geometry
    }

    #[test]
    fn ground_faces_up_and_skirts_face_out() {
        for step in [1, FAR_STEP] {
            let g = ground(step);
            let side = 16 / step;
            assert_eq!(g.indices.len() / 3, 2 * side * side + 8 * side);
            let middle = Vec3::new(32.0, 0.0, 32.0);
            for t in g.indices.chunks(3) {
                let [a, b, c] = [0, 1, 2].map(|k| Vec3::from(g.positions[t[k] as usize]));
                let normal = (b - a).cross(c - a);
                if normal.y.abs() > 1e-3 {
                    assert!(normal.y > 0.0, "ground faces down at {a}");
                } else {
                    let out = ((a + b + c) / 3.0 - middle).with_y(0.0);
                    assert!(normal.dot(out) > 0.0, "skirt faces in at {a}");
                }
            }
        }
    }

    #[test]
    fn far_edges_lie_on_near_edges() {
        let (near, far) = (ground(1), ground(FAR_STEP));
        // The ground's vertices come before the skirt's.
        let on_edge = |p: &&[f32; 3]| [p[0], p[2]].iter().any(|&c| c == 0.0 || c == 64.0);
        let edge: Vec<_> = far.positions[..25].iter().filter(on_edge).collect();
        assert_eq!(edge.len(), 16);
        for p in edge {
            assert!(
                near.positions[..289].contains(p),
                "{p:?} is off the near edge"
            );
        }
    }
}
