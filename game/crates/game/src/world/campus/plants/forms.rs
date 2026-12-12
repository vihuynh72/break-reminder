//! The campus's low planting, built straight into a tile's detail mesh in
//! world meters, so all of a tile's shrubs, roses and hedges draw as one
//! mesh: low-poly, with smooth normals so they read round. Every surface is
//! a flat paint, as the facade shader takes it.

use crate::world::facade::{tag, Pattern, Surface};
use crate::world::roads::hash;
use crate::world::Geometry;
use bevy::{math::DVec3, prelude::*};
use std::f64::consts::TAU;

/// The facade shader's tag for leaves or flowers of `rgb`.
fn paint(rgb: u32) -> Color {
    let surface = Surface::Paint {
        rgb,
        rough: 0.9,
        metal: 0.0,
        pattern: Pattern::Flat,
    };
    tag(0, 0, surface)
}

const SHRUBS: [u32; 3] = [0x3E5A2C, 0x4A6533, 0x55683A];
const ROSE_LEAVES: u32 = 0x35502A;
const ROSE: u32 = 0xF2F0E8;

/// A shrub or a stretch of hedge: a low mound `radius` m round and
/// `height` m tall.
pub fn mound(g: &mut Geometry, base: DVec3, radius: f64, height: f64) {
    let seed = (base.x * 10.0) as i64 as u64 ^ ((base.z * 10.0) as i64 as u64) << 20;
    shrub(
        g,
        base,
        radius,
        height,
        seed,
        SHRUBS[(hash(seed) * 3.0) as usize % 3],
    );
}

/// A rose bush: a mound of dark leaves dotted with white flowers over its
/// top and sides.
pub fn roses(g: &mut Geometry, base: DVec3, radius: f64, height: f64) {
    let seed = (base.x * 10.0) as i64 as u64 ^ ((base.z * 10.0) as i64 as u64) << 20;
    shrub(g, base, radius, height, seed, ROSE_LEAVES);
    let white = paint(ROSE);
    for k in 0..(6.0 * radius * radius).ceil() as u64 {
        let a = hash(seed ^ (k + 31)) * TAU;
        let up = 0.45 + 0.5 * hash(seed ^ (k + 57));
        let d = DVec3::new(a.cos(), 0.0, a.sin()) * radius * (1.0 - up * up).sqrt();
        flower(g, base + d * 1.02 + DVec3::Y * height * up, 0.09, white);
    }
}

/// A mound `radius` m round and `height` m tall in leaves of `rgb`.
fn shrub(g: &mut Geometry, base: DVec3, radius: f64, height: f64, seed: u64, rgb: u32) {
    let color = paint(rgb);
    const SIDES: usize = 6;
    let ring = |g: &mut Geometry, y: f64, r: f64| -> Vec<u32> {
        (0..SIDES)
            .map(|k| {
                let a = (k as f64 + hash(seed ^ k as u64) * 0.4) * TAU / SIDES as f64;
                let d = DVec3::new(a.cos(), 0.0, -a.sin());
                let normal = (d * height + DVec3::Y * y.max(0.2 * height)).normalize();
                g.vertex(
                    base + d * r + DVec3::Y * y,
                    normal.as_vec3(),
                    Vec2::ZERO,
                    color,
                )
            })
            .collect()
    };
    let foot = ring(g, -0.1, radius * 0.8);
    // Full at the waist and rounded over the top, as a clipped shrub is.
    let waist = ring(g, height * 0.55, radius);
    let shoulder = ring(g, height * 0.88, radius * 0.65);
    let top = g.vertex(base + DVec3::Y * height, Vec3::Y, Vec2::ZERO, color);
    for k in 0..SIDES {
        let n = (k + 1) % SIDES;
        g.quad([foot[k], foot[n], waist[n], waist[k]]);
        g.quad([waist[k], waist[n], shoulder[n], shoulder[k]]);
        g.triangle(shoulder[k], shoulder[n], top);
    }
}

/// A clipped hedge `width` m wide and `height` m tall from `a` to `b`, each
/// end standing on the ground there.
pub fn hedge(g: &mut Geometry, a: DVec3, b: DVec3, width: f64, height: f64) {
    let along = (b - a).with_y(0.0).normalize_or_zero();
    if along == DVec3::ZERO {
        return;
    }
    let side = DVec3::new(-along.z, 0.0, along.x) * width / 2.0;
    let color = paint(SHRUBS[0]);
    let low = |p: DVec3| p - DVec3::Y * 0.2;
    let high = |p: DVec3| p + DVec3::Y * height;
    // Clockwise seen from above, so each side's quad faces out.
    let corners = [a + side, b + side, b - side, a - side];
    // The four sides, then the top, each with its own normal.
    for k in 0..4 {
        let (p, q) = (corners[k], corners[(k + 1) % 4]);
        let normal = (q - p).cross(DVec3::Y).normalize().as_vec3();
        let ids =
            [low(p), low(q), high(q), high(p)].map(|v| g.vertex(v, normal, Vec2::ZERO, color));
        g.quad(ids);
    }
    let ids = [0, 1, 2, 3].map(|k| g.vertex(high(corners[k]), Vec3::Y, Vec2::ZERO, color));
    g.quad(ids);
}

/// A flower as a small eight-sided bead `size` m from its middle to each
/// tip.
fn flower(g: &mut Geometry, middle: DVec3, size: f64, color: Color) {
    let tips = [DVec3::X, DVec3::NEG_Z, DVec3::NEG_X, DVec3::Z];
    let (top, bottom) = (middle + DVec3::Y * size, middle - DVec3::Y * size);
    let ids: Vec<u32> = tips
        .iter()
        .map(|&d| g.vertex(middle + d * size, d.as_vec3(), Vec2::ZERO, color))
        .collect();
    let top = g.vertex(top, Vec3::Y, Vec2::ZERO, color);
    let bottom = g.vertex(bottom, Vec3::NEG_Y, Vec2::ZERO, color);
    for k in 0..4 {
        let n = (k + 1) % 4;
        g.triangle(ids[k], ids[n], top);
        g.triangle(ids[n], ids[k], bottom);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rose_bush_is_a_mound_with_flowers() {
        let mut shrub = Geometry::new(DVec3::ZERO);
        mound(&mut shrub, DVec3::new(5.0, 26.0, 9.0), 1.0, 1.2);
        let mut rose = Geometry::new(DVec3::ZERO);
        roses(&mut rose, DVec3::new(5.0, 26.0, 9.0), 1.0, 1.2);
        assert_eq!(shrub.indices.len() / 3, 30);
        assert!(rose.indices.len() > shrub.indices.len() + 5 * 24);
    }
}
