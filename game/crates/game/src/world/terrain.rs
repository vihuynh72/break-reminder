//! Terrain: one grid of heights per tile, drawn twice, from every sample for
//! near tiles and from every fourth for far ones, which lie on or under the
//! near ones so that they never rise through a road between their samples. A
//! skirt hangs from the edges of both, so where a near tile meets a far one
//! no crack opens.

use super::landcover::Cover;
use super::Geometry;
use bevy::{
    math::{DVec2, DVec3},
    prelude::*,
};
use pitstop_map::ground::inside;
use pitstop_map::tile::{HeightGrid, Tile};

/// Samples from one vertex to the next in the far mesh.
pub const FAR_STEP: usize = 4;
/// How far the skirt hangs below the edge. On the downtown pack a far edge
/// strays at most 4.4 m from the near one.
const SKIRT: f64 = 6.0;
/// How far the ground is lowered under a joint or intersection, m.
const DIP: f32 = 0.1;

/// One drawing of a tile's ground: `m` by `m` vertices `cell` meters apart.
struct Grid {
    heights: Vec<f64>,
    corner: DVec3,
    m: usize,
    cell: f64,
}

impl Grid {
    /// From every `step`th sample, or from every one when `step` does not
    /// divide the grid. Each takes the lowest sample of the cells round it.
    fn new(raw: &HeightGrid, corner: DVec3, step: usize) -> Self {
        let n = usize::from(raw.n);
        let step = if (n - 1) % step == 0 { step } else { 1 };
        let m = (n - 1) / step + 1;
        let reach = step - 1;
        let near = |k: usize| (k * step).saturating_sub(reach)..=(k * step + reach).min(n - 1);
        let lowest = |i: usize, j: usize| {
            near(j)
                .flat_map(|z| near(i).map(move |x| f64::from(raw.heights[z * n + x])))
                .fold(f64::INFINITY, f64::min)
        };
        Self {
            heights: (0..m * m).map(|k| lowest(k % m, k / m)).collect(),
            corner,
            m,
            cell: f64::from(raw.cell) * step as f64,
        }
    }

    fn height(&self, i: usize, j: usize) -> f64 {
        self.heights[j * self.m + i]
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

/// Adds the ground of the tile at `corner`, marked with its cover, from
/// every `step`th sample, or from every one when `step` does not divide the
/// grid, and a little lower under the joints and intersections of `outlines`.
pub fn build<'a>(
    geometry: &mut Geometry,
    tile: &Tile,
    corner: DVec3,
    step: usize,
    outlines: impl Iterator<Item = &'a Vec<DVec2>>,
) {
    let cover = Cover::new(tile, corner);
    let first = geometry.vertex_count();
    let grid = paint(geometry, &tile.terrain, corner, step, |p| {
        let ground = cover.at(p);
        (ground.uv, ground.shares)
    });
    dip(geometry, first as usize, &grid, outlines);
}

/// Lowers the vertices of the `grid` that starts at vertex `first` where they
/// lie under the pavement of one of `outlines`, so that between two of them
/// the ground does not come up through a pavement that curves.
fn dip<'a>(
    geometry: &mut Geometry,
    first: usize,
    grid: &Grid,
    outlines: impl Iterator<Item = &'a Vec<DVec2>>,
) {
    let cell = |p: DVec2| (p - DVec2::new(grid.corner.x, grid.corner.z)) / grid.cell;
    for outline in outlines.filter(|o| !o.is_empty()) {
        let lo = outline
            .iter()
            .fold(DVec2::INFINITY, |lo, &p| lo.min(cell(p)));
        let hi = outline
            .iter()
            .fold(DVec2::NEG_INFINITY, |hi, &p| hi.max(cell(p)));
        let across =
            |lo: f64, hi: f64| lo.ceil() as usize..(hi.floor() + 1.0).min(grid.m as f64) as usize;
        for j in across(lo.y, hi.y) {
            for i in across(lo.x, hi.x) {
                let p = grid.point(i, j);
                if inside(outline, DVec2::new(p.x, p.z)) {
                    geometry.positions[first + j * grid.m + i][1] -= DIP;
                }
            }
        }
    }
}

/// The ground from `heights`, each vertex given the uv and color of the
/// point it lies at or hangs from.
fn paint(
    geometry: &mut Geometry,
    heights: &HeightGrid,
    corner: DVec3,
    step: usize,
    data: impl Fn(DVec3) -> (Vec2, Color),
) -> Grid {
    let grid = Grid::new(heights, corner, step);
    let first = geometry.vertex_count();
    for ((i, j), hem) in grid.vertices() {
        let at = grid.point(i, j);
        let p = at - DVec3::Y * if hem { SKIRT } else { 0.0 };
        let (uv, color) = data(at);
        geometry.vertex(p, grid.normal(i, j), uv, color);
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
    grid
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
        // Red to the east, so each color says where its vertex is.
        paint(&mut geometry, &grid(), DVec3::ZERO, step, |p| {
            (Vec2::ZERO, Color::linear_rgb(p.x as f32 / 64.0, 0.0, 0.0))
        });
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
    fn the_ground_dips_under_a_joint_and_nowhere_else() {
        let (mut g, before) = (ground(1), ground(1));
        let joint = [(7.0, 7.0), (21.0, 7.0), (21.0, 13.0), (7.0, 13.0)];
        // One that only reaches this ground from the tile to the north-west.
        let beside = [(-9.0, -9.0), (-1.0, -9.0), (-1.0, -1.0)];
        let outlines = [
            joint.map(DVec2::from).to_vec(),
            beside.map(DVec2::from).to_vec(),
        ];
        let raw = grid();
        let grid = Grid::new(&raw, DVec3::ZERO, 1);
        dip(&mut g, 0, &grid, outlines.iter());
        for (p, q) in g.positions[..289].iter().zip(&before.positions) {
            let under = (7.0..21.0).contains(&p[0]) && (7.0..13.0).contains(&p[2]);
            assert_eq!(q[1] - p[1] > 0.05, under, "{p:?} was {q:?}");
        }
    }

    #[test]
    fn far_ground_lies_on_or_under_near_ground_within_its_skirt() {
        let (raw, step) = (grid(), FAR_STEP as f64);
        let far = Grid::new(&raw, DVec3::ZERO, FAR_STEP);
        for (k, &near) in raw.heights.iter().enumerate() {
            let (x, z) = ((k % 17) as f64 / step, (k / 17) as f64 / step);
            let (i, j) = ((x as usize).min(3), (z as usize).min(3));
            let (u, v) = (x - i as f64, z - j as f64);
            // As drawn: two triangles from the north-west corner.
            let h = |a: usize, b: usize| far.height(i + a, j + b);
            let drawn = if v > u {
                h(0, 0) + (h(0, 1) - h(0, 0)) * v + (h(1, 1) - h(0, 1)) * u
            } else {
                h(0, 0) + (h(1, 0) - h(0, 0)) * u + (h(1, 1) - h(1, 0)) * v
            };
            let under = f64::from(near) - drawn;
            assert!(
                (-1e-6..SKIRT).contains(&under),
                "{under} under at sample {k}"
            );
        }
    }

    #[test]
    fn colors_follow_the_vertices() {
        for step in [1, FAR_STEP] {
            let g = ground(step);
            for (c, p) in g.colors.iter().zip(&g.positions) {
                assert!((c[0] - p[0] / 64.0).abs() < 1e-6);
            }
        }
    }
}
