//! What lies on the ground beside freeways and ramps: low plants on the banks
//! and concrete on the slopes under bridges. The rest is the grass of the
//! open ground.

use super::{flat, Verge, SEE};
use crate::world::ground::{campus, Paving};
use crate::world::landcover::noise;
use crate::world::{corner, Geometry};
use bevy::math::{DVec2, DVec3, Vec2};
use bevy::prelude::Color;
use std::collections::HashMap;

/// How far from the pavement the plants start and end, and how near anything
/// else they come, m.
const FROM: f64 = 1.0;
const TO: f64 = 26.0;
const OTHERS: f64 = 0.3;
/// A bank is steeper than this, and a slope lined under a bridge than that,
/// or than that so many points of the ground from it.
const BANK: f64 = 0.25;
const LINED: f64 = 0.2;
const AROUND: usize = 2;
/// How far past the sides of a bridge its lining goes, and how far from the
/// roads below it ends, m.
const PAST: f64 = 1.0;
const SHORT: f64 = 0.5;
/// How far it lies over the ground, m.
const LIFT: f64 = 0.04;

/// The color and the texture coordinates of the plants: a bed's far from any
/// of its edges.
pub fn plants() -> (Color, Vec2) {
    const INNER: f64 = 9.0;
    let color = campus(Paving::Bed, [INNER; 2], INNER);
    (color, Vec2::splat(INNER as f32))
}

/// Draws all of it in the verge's tile.
pub fn build(geometry: &mut Geometry, verge: &Verge) {
    // How far inside the plants a place is where the ground is so steep, and
    // less than 0 out of them.
    let bank = |p: DVec3, steep: f64| {
        let patch = (noise(p, 34.0) - 0.5) * 6.0 + (steep - BANK) * 40.0;
        // Only there is it worth looking for what is near.
        if patch <= 0.0 {
            return patch;
        }
        let room = verge.land.room(flat(p));
        let free = (room.fast - FROM).min(TO - room.fast);
        free.min(room.others() - OTHERS).min(patch)
    };
    let lining = |p: DVec3, steep: f64| {
        if steep <= LINED {
            return -SEE;
        }
        let (bridge, road) = verge.land.under(flat(p));
        (PAST - bridge).min(road - SHORT)
    };
    lay(geometry, verge, plants(), 0, bank);
    let concrete = campus(Paving::Concrete, [0.0; 2], 0.0);
    lay(geometry, verge, (concrete, Vec2::ZERO), AROUND, lining);
}

/// Lays a color on the triangles of the tile's ground where `depth` is more
/// than 0, given each point of the ground and how steep it is at most within
/// `around` points of it.
fn lay(
    geometry: &mut Geometry,
    verge: &Verge,
    (color, uv): (Color, Vec2),
    around: usize,
    depth: impl Fn(DVec3, f64) -> f64,
) {
    let grid = &verge.tile.terrain;
    let (n, cell) = (usize::from(grid.n), f64::from(grid.cell));
    let corner = corner(verge.id());
    let height = |i: usize, j: usize| f64::from(grid.heights[j * n + i]);
    let point = |(i, j): (usize, usize)| {
        corner + DVec3::new(i as f64 * cell, height(i, j) + LIFT, j as f64 * cell)
    };
    let slope = |(i, j): (usize, usize)| {
        let (west, east) = (i.saturating_sub(1), (i + 1).min(n - 1));
        let (north, south) = (j.saturating_sub(1), (j + 1).min(n - 1));
        let x = (height(east, j) - height(west, j)) / ((east - west) as f64 * cell);
        let z = (height(i, south) - height(i, north)) / ((south - north) as f64 * cell);
        DVec2::new(x, z)
    };
    let slopes: Vec<f64> = (0..n * n).map(|k| slope((k % n, k / n)).length()).collect();
    let depths = (0..n * n).map(|k| {
        let (i, j) = (k % n, k / n);
        let p = point((i, j));
        if !verge.land.fast_near(flat(p)) {
            return -SEE;
        }
        let near = |i: usize| i.saturating_sub(around)..=(i + around).min(n - 1);
        let near = near(j).flat_map(|j| near(i).map(move |i| j * n + i));
        depth(p, near.map(|k| slopes[k]).fold(0.0, f64::max))
    });
    let depths: Vec<f64> = depths.collect();
    let mut shared = HashMap::new();
    for (i, j) in (0..n - 1).flat_map(|j| (0..n - 1).map(move |i| (i, j))) {
        let [a, b, c, d] = [(i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j)];
        for ring in [[a, b, c], [a, c, d]] {
            let deep = ring.map(|(i, j)| depths[j * n + i]);
            let mut vertex = |at: DVec3, slope: DVec2| {
                let normal = DVec3::new(-slope.x, 1.0, -slope.y).normalize();
                geometry.vertex(at, normal.as_vec3(), uv, color)
            };
            // The part of the triangle that is inside.
            let mut part = Vec::new();
            for (k, m) in [(0, 1), (1, 2), (2, 0)] {
                let (p, q) = (ring[k], ring[m]);
                if deep[k] > 0.0 {
                    let new = || vertex(point(p), slope(p));
                    part.push(*shared.entry(p).or_insert_with(new));
                }
                if (deep[k] > 0.0) != (deep[m] > 0.0) {
                    let t = deep[k] / (deep[k] - deep[m]);
                    let at = point(p).lerp(point(q), t);
                    part.push(vertex(at, slope(p).lerp(slope(q), t)));
                }
            }
            for m in 2..part.len() {
                geometry.triangle(part[0], part[m - 1], part[m]);
            }
        }
    }
}
