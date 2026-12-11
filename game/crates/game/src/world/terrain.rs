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

/// One drawing of a tile's ground: `m` by `m` vertices `cell` meters apart.
struct Grid<'a> {
    heights: &'a HeightGrid,
    corner: DVec3,
    step: usize,
    m: usize,
    cell: f64,
}

impl<'a> Grid<'a> {
    /// From every `step`th sample, or from every one when `step` does not
    /// divide the grid.
    fn new(heights: &'a HeightGrid, corner: DVec3, step: usize) -> Self {
        let n = usize::from(heights.n);
        let step = if (n - 1) % step == 0 { step } else { 1 };
        Self {
            heights,
            corner,
            step,
            m: (n - 1) / step + 1,
            cell: f64::from(heights.cell) * step as f64,
        }
    }

    fn height(&self, i: usize, j: usize) -> f64 {
        let n = usize::from(self.heights.n);
        f64::from(self.heights.heights[(j * n + i) * self.step])
    }

    fn point(&self, i: usize, j: usize) -> DVec3 {
        self.corner
            + DVec3::new(
                i as f64 * self.cell,
                self.height(i, j),
                j as f64 * self.cell,
            )
    }

    /// The slope across the neighbouring vertices; one-sided at the edges,
    /// so the two tiles of a seam agree on a plane.
    fn normal(&self, i: usize, j: usize) -> Vec3 {
        let m = self.m;
        let (w, e) = (i.saturating_sub(1), (i + 1).min(m - 1));
        let (n, s) = (j.saturating_sub(1), (j + 1).min(m - 1));
        let dx = (self.height(e, j) - self.height(w, j)) / ((e - w) as f64 * self.cell);
        let dz = (self.height(i, s) - self.height(i, n)) / ((s - n) as f64 * self.cell);
        Vec3::new(-dx as f32, 1.0, -dz as f32).normalize()
    }

    /// The vertices in mesh order: the grid row by row, then the skirt's
    /// hem around the edge counter-clockwise seen from above, so it faces
    /// out. Each as the grid vertex it lies at or hangs from, and whether
    /// it is on the hem.
    fn vertices(&self) -> impl Iterator<Item = ((usize, usize), bool)> {
        let (m, last) = (self.m, self.m - 1);
        let grid = (0..m * m).map(move |k| ((k % m, k / m), false));
        let ring = (0..last)
            .map(|j| (0, j))
            .chain((0..last).map(move |i| (i, last)))
            .chain((1..=last).rev().map(move |j| (last, j)))
            .chain((1..=last).rev().map(|i| (i, 0)));
        grid.chain(ring.map(|v| (v, true)))
    }
}

/// Adds the ground of the tile at `corner` from every `step`th sample, or
/// from every one when `step` does not divide the grid.
pub fn build(geometry: &mut Geometry, heights: &HeightGrid, corner: DVec3, step: usize) {
    let grid = Grid::new(heights, corner, step);
    let first = geometry.vertex_count();
    for ((i, j), hem) in grid.vertices() {
        let p = grid.point(i, j) - DVec3::Y * if hem { SKIRT } else { 0.0 };
        geometry.vertex(p, grid.normal(i, j), Vec2::ZERO, Color::WHITE);
    }
    let m = grid.m;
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
    let hem = first + (m * m) as u32;
    let ring: Vec<(usize, usize)> = grid.vertices().skip(m * m).map(|(v, _)| v).collect();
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

/// The vertex colors of the ground `build` makes with the same arguments,
/// each from the point it lies at or hangs from.
pub fn colors(
    heights: &HeightGrid,
    corner: DVec3,
    step: usize,
    color: impl Fn(DVec3) -> Color,
) -> Vec<[f32; 4]> {
    let grid = Grid::new(heights, corner, step);
    grid.vertices()
        .map(|((i, j), _)| color(grid.point(i, j)).to_linear().to_f32_array())
        .collect()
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

    #[test]
    fn colors_follow_the_vertices() {
        for step in [1, FAR_STEP] {
            let g = ground(step);
            // Red to the east, so each color says where its vertex is.
            let colors = colors(&grid(), DVec3::ZERO, step, |p| {
                Color::linear_rgb(p.x as f32 / 64.0, 0.0, 0.0)
            });
            assert_eq!(colors.len(), g.positions.len());
            for (c, p) in colors.iter().zip(&g.positions) {
                assert!((c[0] - p[0] / 64.0).abs() < 1e-6);
            }
        }
    }
}
