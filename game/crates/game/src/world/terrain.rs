//! Terrain: one grid of heights per tile.

use super::Geometry;
use bevy::{math::DVec3, prelude::*};
use pitstop_map::tile::HeightGrid;

pub fn build(grid: &HeightGrid, corner: DVec3) -> Geometry {
    let n = usize::from(grid.n);
    let cell = f64::from(grid.cell);
    let height = |i: usize, j: usize| grid.heights[j * n + i];
    let mut geometry = Geometry::new(corner);
    for j in 0..n {
        for i in 0..n {
            // The slope across the neighbouring samples.
            let dx = height(i.saturating_sub(1), j) - height((i + 1).min(n - 1), j);
            let dz = height(i, j.saturating_sub(1)) - height(i, (j + 1).min(n - 1));
            let p = corner + DVec3::new(i as f64 * cell, f64::from(height(i, j)), j as f64 * cell);
            let normal = Vec3::new(dx, 2.0 * grid.cell, dz).normalize();
            geometry.vertex(p, normal, Vec2::ZERO, Color::WHITE);
        }
    }
    let at = |i: usize, j: usize| (j * n + i) as u32;
    for j in 0..n - 1 {
        for i in 0..n - 1 {
            geometry.quad([at(i, j), at(i, j + 1), at(i + 1, j + 1), at(i + 1, j)]);
        }
    }
    geometry
}
