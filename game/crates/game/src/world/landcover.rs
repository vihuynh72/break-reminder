//! What the ground is made of, as the colors the road meshes are painted with.

use bevy::{math::DVec3, prelude::*};

/// Weathered asphalt reflects about a tenth of the light.
pub const ASPHALT: Color = Color::srgb(0.32, 0.32, 0.33);
pub const GUTTER_PAN: Color = Color::srgb(0.5, 0.49, 0.46);
pub const CONCRETE: Color = Color::srgb(0.6, 0.59, 0.56);
pub const CURB_FACE: Color = Color::srgb(0.68, 0.67, 0.64);
pub const GRASS: Color = Color::srgb(0.27, 0.36, 0.15);

// shortcut: the palette tints the road material, and vertex colors multiply
// that tint, so these divide it out; once the material is white, drop the
// division.
const ROAD_TINT: Color = Color::srgb(0.17, 0.17, 0.18);

/// The vertex color that shows `color`, brightened by `tone`, on the road material.
pub fn on_road(color: Color, tone: f64) -> Color {
    over(ROAD_TINT, color, tone)
}

fn over(tint: Color, color: Color, tone: f64) -> Color {
    let (t, c) = (tint.to_linear(), color.to_linear());
    let tone = tone as f32;
    Color::linear_rgb(
        c.red * tone / t.red,
        c.green * tone / t.green,
        c.blue * tone / t.blue,
    )
}

/// Smooth noise in [0, 1] over the ground, changing over about `scale` meters.
pub fn noise(p: DVec3, scale: f64) -> f64 {
    let (x, z) = (p.x / scale, p.z / scale);
    let (i, j) = (x.floor(), z.floor());
    let (u, v) = (smooth(x - i), smooth(z - j));
    let corner = |di: f64, dj: f64| {
        let (a, b) = ((i + di) as i64 as u64, (j + dj) as i64 as u64);
        super::roads::hash(a.wrapping_mul(0x1f1f_1f1f) ^ b.wrapping_mul(0x5bd1_e995))
    };
    let top = corner(0.0, 0.0) + (corner(1.0, 0.0) - corner(0.0, 0.0)) * u;
    let bottom = corner(0.0, 1.0) + (corner(1.0, 1.0) - corner(0.0, 1.0)) * u;
    top + (bottom - top) * v
}

fn smooth(t: f64) -> f64 {
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noise_stays_in_range_and_is_smooth() {
        let mut last = noise(DVec3::ZERO, 10.0);
        for k in 1..2_000 {
            let p = DVec3::new(f64::from(k) * 0.05, 0.0, f64::from(k) * 0.031);
            let v = noise(p, 10.0);
            assert!((0.0..=1.0).contains(&v));
            assert!((v - last).abs() < 0.05, "jumps at {p}");
            last = v;
        }
    }
}
