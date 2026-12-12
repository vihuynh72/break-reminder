//! The campus plants' shapes, built straight into a tile's mesh in world
//! meters, so the whole planting of a tile draws as one mesh: low-poly,
//! with smooth normals so leaves and trunks read round. Every surface is
//! a flat paint, as the facade shader takes it.

use super::Kind;
use crate::world::facade::{tag, Pattern, Surface};
use crate::world::roads::hash;
use crate::world::Geometry;
use bevy::{math::DVec3, prelude::*};
use std::f64::consts::TAU;

/// The facade shader's tag for leaves, bark or paint of `rgb`.
fn paint(rgb: u32) -> Color {
    let surface = Surface::Paint {
        rgb,
        rough: 0.9,
        metal: 0.0,
        pattern: Pattern::Flat,
    };
    tag(0, 0, surface)
}

/// Greens of the campus's broadleaf trees in sun, from olive to blue.
const LEAVES: [u32; 5] = [0x4B6332, 0x56703A, 0x3F5A30, 0x5E7140, 0x47603A];
const BARK: u32 = 0x5C5046;
const CONIFER: u32 = 0x2F4A30;
const CYPRESS: u32 = 0x2E4A2C;
const PALM_TRUNK: u32 = 0x857563;
const DATE_TRUNK: u32 = 0x6E5B47;
const FAN_FROND: u32 = 0x667E3C;
const DATE_FROND: u32 = 0x47622F;
/// Dead fronds hanging under a fan palm's head.
const SKIRT: u32 = 0x8C7655;
const SHRUBS: [u32; 3] = [0x3E5A2C, 0x4A6533, 0x55683A];
const ROSE_LEAVES: u32 = 0x35502A;
const ROSE: u32 = 0xF2F0E8;

/// A tree's trunk radius at the ground, for what stops the car.
pub fn trunk(kind: Kind, height: f32) -> f64 {
    match kind {
        Kind::DatePalm => 0.4,
        Kind::FanPalm => 0.22,
        Kind::Clump => 0.5,
        Kind::Cypress => 0.2,
        Kind::Broadleaf | Kind::Conifer => 0.1 + 0.012 * f64::from(height),
    }
}

/// A tree of `kind` standing at `base`, `height` m tall with a crown
/// `crown` m wide.
pub fn tree(g: &mut Geometry, kind: Kind, base: DVec3, height: f32, crown: f32) {
    let (h, w) = (f64::from(height), f64::from(crown));
    let seed = (base.x * 10.0) as i64 as u64 ^ ((base.z * 10.0) as i64 as u64) << 20;
    let up = |y: f64| base + DVec3::Y * y;
    match kind {
        Kind::Broadleaf => {
            // Pruned clear of heads under it, the crown down to there.
            let deep = (w * 0.8).min(h * 0.7).min((h - 2.2).max(h * 0.4));
            let low = h - deep;
            let r = trunk(kind, height);
            stem(
                g,
                up(-0.3),
                up(low + deep * 0.5),
                [r, r * 0.6],
                6,
                paint(BARK),
            );
            let green = LEAVES[(hash(seed) * LEAVES.len() as f64) as usize % LEAVES.len()];
            let spin = hash(seed ^ 3) * TAU;
            // A cloud of clumps: a core, three round it low, one on top.
            blob(
                g,
                up(low + deep * 0.55),
                [w * 0.36, deep * 0.42],
                seed,
                paint(green),
            );
            blob(
                g,
                up(low + deep * 0.78),
                [w * 0.24, deep * 0.22],
                seed ^ 11,
                paint(green),
            );
            for k in 0..3 {
                let a = spin + (k as f64 + 0.3 * hash(seed ^ k as u64)) * TAU / 3.0;
                let out = DVec3::new(a.cos(), 0.0, a.sin()) * w * 0.25;
                let shade = LEAVES[(k + (hash(seed ^ 5) * 5.0) as usize) % LEAVES.len()];
                let size = [w * (0.23 + 0.06 * hash(seed ^ 13 ^ k as u64)), deep * 0.32];
                let y = low + deep * (0.3 + 0.2 * hash(seed ^ 17 ^ k as u64));
                blob(g, up(y) + out, size, seed ^ k as u64, paint(shade));
            }
        }
        Kind::Conifer => {
            stem(
                g,
                up(-0.3),
                up(h * 0.6),
                [trunk(kind, height), 0.08],
                6,
                paint(BARK),
            );
            for (from, radius, rise) in [(0.12, 0.5, 0.5), (0.38, 0.38, 0.42), (0.6, 0.24, 0.4)] {
                cone(g, up(h * from), w * radius, h * rise, 8, paint(CONIFER));
            }
        }
        Kind::Cypress => {
            let r = (w / 2.0).clamp(0.6, 1.6);
            let green = paint(CYPRESS);
            stem(g, up(-0.3), up(0.6), [0.15, 0.15], 6, paint(BARK));
            stem(g, up(0.4), up(h * 0.35), [r * 0.8, r], 10, green);
            stem(g, up(h * 0.35), up(h * 0.75), [r, r * 0.7], 10, green);
            cone(g, up(h * 0.75), r * 0.7, h * 0.25, 10, green);
        }
        Kind::FanPalm => {
            let lean = lean(seed, 0.04) * h;
            stem(
                g,
                up(-0.3),
                up(h) + lean,
                [0.22, 0.17],
                6,
                paint(PALM_TRUNK),
            );
            stem(
                g,
                up(h - 1.8) + lean,
                up(h - 0.2) + lean,
                [0.42, 0.5],
                6,
                paint(SKIRT),
            );
            let head = up(h) + lean;
            fronds(g, head, w / 2.0, 15, &FAN, seed, paint(FAN_FROND));
        }
        Kind::DatePalm => {
            let lean = lean(seed, 0.03) * h;
            stem(
                g,
                up(-0.3),
                up(h - 0.8) + lean,
                [0.42, 0.36],
                7,
                paint(DATE_TRUNK),
            );
            blob(g, up(h - 0.8) + lean, [0.7, 0.7], seed, paint(DATE_TRUNK));
            let head = up(h - 0.5) + lean;
            fronds(g, head, w / 2.0, 26, &FEATHER, seed, paint(DATE_FROND));
        }
        Kind::Clump => {
            // Three to five trunks of falling heights leaning out from one
            // root, each under a small head of fans.
            let stems = 3 + (hash(seed ^ 9) * 3.0) as usize;
            let spread = (w / 2.0).clamp(0.6, 1.6);
            for k in 0..stems {
                let a = hash(seed) * TAU + k as f64 * TAU / stems as f64;
                let out = DVec3::new(a.cos(), 0.0, a.sin());
                let top = up(h * (1.0 - 0.13 * k as f64) - 0.4) + out * spread * 0.7;
                stem(
                    g,
                    up(-0.3) + out * 0.15,
                    top,
                    [0.13, 0.11],
                    5,
                    paint(PALM_TRUNK),
                );
                let head = (spread * 0.75).max(0.9);
                fronds(g, top, head, 10, &FAN, seed ^ k as u64, paint(FAN_FROND));
            }
        }
    }
}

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

/// How far a trunk's top stands off its foot, per meter of height.
fn lean(seed: u64, most: f64) -> DVec3 {
    let a = hash(seed ^ 1) * TAU;
    DVec3::new(a.cos(), 0.0, a.sin()) * most * hash(seed ^ 2)
}

/// A tapering trunk or column from `from` to `to`, radius `r0` going to
/// `r1`, open at both ends.
fn stem(g: &mut Geometry, from: DVec3, to: DVec3, [r0, r1]: [f64; 2], sides: usize, color: Color) {
    let axis = (to - from).normalize();
    let side = axis.any_orthonormal_vector();
    let other = axis.cross(side);
    let ring = |g: &mut Geometry, c: DVec3, r: f64| -> Vec<u32> {
        (0..sides)
            .map(|k| {
                let a = k as f64 * TAU / sides as f64;
                let d = side * a.cos() + other * a.sin();
                g.vertex(c + d * r, d.as_vec3(), Vec2::ZERO, color)
            })
            .collect()
    };
    let (low, high) = (ring(g, from, r0), ring(g, to, r1));
    for k in 0..sides {
        let n = (k + 1) % sides;
        g.quad([low[k], low[n], high[n], high[k]]);
    }
}

/// A cone standing on a circle at `base`, closed underneath.
fn cone(g: &mut Geometry, base: DVec3, radius: f64, rise: f64, sides: usize, color: Color) {
    let apex = g.vertex(base + DVec3::Y * rise, Vec3::Y, Vec2::ZERO, color);
    let slope = radius / rise;
    let rim: Vec<(u32, u32)> = (0..sides)
        .map(|k| {
            let a = k as f64 * TAU / sides as f64;
            let d = DVec3::new(a.cos(), 0.0, -a.sin());
            let p = base + d * radius;
            let out = (d + DVec3::Y * slope).normalize().as_vec3();
            (
                g.vertex(p, out, Vec2::ZERO, color),
                g.vertex(p, Vec3::NEG_Y, Vec2::ZERO, color),
            )
        })
        .collect();
    let middle = g.vertex(base, Vec3::NEG_Y, Vec2::ZERO, color);
    for k in 0..sides {
        let n = (k + 1) % sides;
        g.triangle(rim[k].0, rim[n].0, apex);
        g.triangle(rim[n].1, rim[k].1, middle);
    }
}

/// A lumpy ball of leaves round `middle`, `[across, up]` m in radius.
fn blob(g: &mut Geometry, middle: DVec3, [across, up]: [f64; 2], seed: u64, color: Color) {
    let t = (1.0 + 5f64.sqrt()) / 2.0;
    let corners = [
        [-1.0, t, 0.0],
        [1.0, t, 0.0],
        [-1.0, -t, 0.0],
        [1.0, -t, 0.0],
        [0.0, -1.0, t],
        [0.0, 1.0, t],
        [0.0, -1.0, -t],
        [0.0, 1.0, -t],
        [t, 0.0, -1.0],
        [t, 0.0, 1.0],
        [-t, 0.0, -1.0],
        [-t, 0.0, 1.0],
    ];
    let ids: Vec<u32> = corners
        .iter()
        .enumerate()
        .map(|(k, &c)| {
            let d = DVec3::from_array(c).normalize();
            let lump = 0.85 + 0.3 * hash(seed.wrapping_mul(31) ^ k as u64);
            let p = middle + DVec3::new(d.x * across, d.y * up, d.z * across) * lump;
            g.vertex(p, d.as_vec3(), Vec2::ZERO, color)
        })
        .collect();
    for [a, b, c] in ICOSAHEDRON {
        g.triangle(ids[a], ids[b], ids[c]);
    }
}

/// The icosahedron's faces, counter-clockwise seen from outside.
const ICOSAHEDRON: [[usize; 3]; 20] = [
    [0, 11, 5],
    [0, 5, 1],
    [0, 1, 7],
    [0, 7, 10],
    [0, 10, 11],
    [1, 5, 9],
    [5, 11, 4],
    [11, 10, 2],
    [10, 7, 6],
    [7, 1, 8],
    [3, 9, 4],
    [3, 4, 2],
    [3, 2, 6],
    [3, 6, 8],
    [3, 8, 9],
    [4, 9, 5],
    [2, 4, 11],
    [6, 2, 10],
    [8, 6, 7],
    [9, 8, 1],
];

/// How a palm's fronds grow: the slope each tier leaves the head at, how
/// far they bend down by the tip, and a blade's half width at a third, two
/// thirds and the end of its reach, all in reaches.
struct Fronds {
    tiers: &'static [f64],
    droop: f64,
    blade: [f64; 3],
}

/// A Canary Island date palm's fronds: long feathers arching up, out and
/// down into a round head.
const FEATHER: Fronds = Fronds {
    tiers: &[1.0, 0.35, -0.2],
    droop: 0.65,
    blade: [0.1, 0.12, 0.04],
};
/// A fan palm's: stiff stalks ending in a round fan.
const FAN: Fronds = Fronds {
    tiers: &[0.7, 0.15, -0.35],
    droop: 0.3,
    blade: [0.05, 0.26, 0.3],
};

/// `count` fronds from a palm's head at `head`, reaching `reach` m out;
/// each a strip seen from both sides.
fn fronds(
    g: &mut Geometry,
    head: DVec3,
    reach: f64,
    count: usize,
    form: &Fronds,
    seed: u64,
    color: Color,
) {
    let shares = [0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0];
    let widths = [0.03, form.blade[0], form.blade[1], form.blade[2]];
    for k in 0..count {
        let rise = form.tiers[k % form.tiers.len()];
        let a = (k as f64 + 0.4 * hash(seed ^ (k as u64 + 7))) * TAU / count as f64;
        let out = DVec3::new(a.cos(), 0.0, a.sin());
        let side = DVec3::new(-out.z, 0.0, out.x);
        // Rising fronds reach less far out.
        let across = 1.0 - 0.3 * rise.max(0.0);
        // Each section's edges, and the blade's upper face's normal there,
        // square to the frond's curve and its width.
        let points: Vec<(DVec3, DVec3, Vec3)> = shares
            .iter()
            .zip(widths)
            .map(|(&s, half)| {
                let y = rise * s - form.droop * s * s;
                let middle = head + (out * s * across + DVec3::Y * y) * reach;
                let along = out * across + DVec3::Y * (rise - 2.0 * form.droop * s);
                let normal = side.cross(along).normalize().as_vec3();
                let edge = side * half * reach;
                (middle - edge, middle + edge, normal)
            })
            .collect();
        for facing in [1.0f32, -1.0] {
            let ids: Vec<[u32; 2]> = points
                .iter()
                .map(|&(l, r, normal)| {
                    let n = normal * facing;
                    [
                        g.vertex(l, n, Vec2::ZERO, color),
                        g.vertex(r, n, Vec2::ZERO, color),
                    ]
                })
                .collect();
            for w in ids.windows(2) {
                let ([a, b], [c, d]) = (w[0], w[1]);
                if facing > 0.0 {
                    g.quad([a, b, d, c]);
                } else {
                    g.quad([a, c, d, b]);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_icosahedron_faces_out() {
        let t = (1.0 + 5f64.sqrt()) / 2.0;
        let v = |k: usize| {
            let c = [
                [-1.0, t, 0.0],
                [1.0, t, 0.0],
                [-1.0, -t, 0.0],
                [1.0, -t, 0.0],
                [0.0, -1.0, t],
                [0.0, 1.0, t],
                [0.0, -1.0, -t],
                [0.0, 1.0, -t],
                [t, 0.0, -1.0],
                [t, 0.0, 1.0],
                [-t, 0.0, -1.0],
                [-t, 0.0, 1.0],
            ][k];
            DVec3::from_array(c)
        };
        for [a, b, c] in ICOSAHEDRON {
            let normal = (v(b) - v(a)).cross(v(c) - v(a));
            assert!(normal.dot(v(a) + v(b) + v(c)) > 0.0, "{a} {b} {c}");
        }
    }

    #[test]
    fn every_kind_makes_a_small_mesh() {
        for kind in [
            Kind::Broadleaf,
            Kind::FanPalm,
            Kind::DatePalm,
            Kind::Clump,
            Kind::Conifer,
            Kind::Cypress,
        ] {
            let mut g = Geometry::new(DVec3::ZERO);
            tree(&mut g, kind, DVec3::new(5.0, 26.0, 9.0), 12.0, 7.0);
            let triangles = g.indices.len() / 3;
            assert!((20..700).contains(&triangles), "{kind:?}: {triangles}");
        }
    }
}
