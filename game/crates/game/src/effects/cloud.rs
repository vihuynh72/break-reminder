//! The sheets of smoke and dust as the main camera sees them.
//!
//! What sheets cost is the pixels they cover, over and over, so they are
//! rationed by that: all of them together may cover the picture so many
//! times (see [`ration`]). One right before the lens, which would cover all
//! of it, thins out. Those that are left are lit through each other, shade
//! the ground, and are drawn the furthest first.

use super::{air::Bit, smoothstep, Corner, Kind, Quad, CORNERS};
use bevy::{math::DVec3, prelude::*};

/// How much of the sun's and of the sky's light a sheet as deep as one takes
/// from those behind it.
const SHADES: [f32; 2] = [0.55, 0.35];
/// The share of the sheets whose shadow is drawn on the ground.
const SHADOWS: f32 = 0.35;

/// The main camera: where it is, how it is turned, and how high and wide it
/// sees at 1 m, either way from its middle.
pub struct Eye {
    pub at: DVec3,
    pub turned: Quat,
    pub sees: Vec2,
}

/// A sheet as it is about to be drawn.
struct Sheet {
    bit: Bit,
    radius: f32,
    /// How deep it is drawn.
    depth: f32,
    /// How far before the eye, m, and how much of the picture it covers.
    far: f32,
    covers: f32,
}

/// The sheets the eye sees, as deep as they are drawn, the furthest first.
fn seen(bits: &[Bit], eye: &Eye, most: f32) -> Vec<Sheet> {
    let back = eye.turned.inverse();
    let sheets = bits.iter().filter(|b| b.sheet());
    let mut sheets: Vec<Sheet> = sheets
        .filter_map(|bit| {
            let to = back * (bit.at - eye.at).as_vec3();
            let (radius, far) = (bit.radius(), -to.z);
            if far < 0.05 {
                return None;
            }
            let lens = smoothstep(0.35, 1.0, to.length() / (radius + 0.6));
            let edge = |c: f32, sees: f32| {
                let side = |r: f32| ((c + r) / (far * sees)).clamp(-1.0, 1.0);
                (side(radius) - side(-radius)) / 2.0
            };
            let sheet = Sheet {
                bit: *bit,
                radius,
                depth: bit.depth() * lens,
                far,
                covers: edge(to.x, eye.sees.x) * edge(to.y, eye.sees.y),
            };
            (sheet.depth > 0.004 && sheet.covers > 0.0).then_some(sheet)
        })
        .collect();
    ration(&mut sheets, most);
    sheets.retain(|s| s.depth > 0.0);
    sheets.sort_unstable_by(|a, b| b.far.total_cmp(&a.far));
    sheets
}

/// The quads of the sheets among `bits` that the eye sees, measured from it,
/// with the light coming from `sun`: first their shadows on the ground.
/// Together they cover the picture no more than `most` times.
pub fn quads(bits: &[Bit], eye: &Eye, sun: Vec3, most: f32) -> Vec<Quad> {
    let from = |at: DVec3| (at - eye.at).as_vec3();
    let sheets = seen(bits, eye, most);
    // How much of the sun's and the sky's light gets to each past the
    // others, of which no more than so many are asked.
    let every = sheets.len() / 100 + 1;
    let lit = |sheet: &Sheet| {
        // Half of itself is always before it, and counts for nothing.
        let mut deep = [-0.5 * sheet.depth; 2];
        for other in sheets.iter().step_by(every) {
            let to = (other.bit.at - sheet.bit.at).as_vec3() / other.radius;
            for (deep, toward) in deep.iter_mut().zip([sun, Vec3::Y]) {
                let along = to.dot(toward);
                let off = to.length_squared() - along * along;
                let before = 0.5 * (along + 1.0).clamp(0.0, 2.0);
                *deep += every as f32 * (1.0 - off).max(0.0) * before * other.depth;
            }
        }
        Vec2::from(deep).max(Vec2::ZERO) * Vec2::from(SHADES)
    };
    let mut quads = Vec::with_capacity(2 * sheets.len());
    // Their shadows on the ground, unless the sun is so low that they
    // would be somewhere else. They are as large on screen as the sheets
    // and all soft, so a few of them stand for all.
    let high = smoothstep(0.1, 0.25, sun.y) / SHADOWS;
    if high > 0.0 {
        let across = sun.cross(Vec3::Y).normalize_or(Vec3::X);
        // By another number than they are thinned out by.
        let some = |s: &&Sheet| (s.bit.seed * 23.0).fract() < SHADOWS;
        for sheet in sheets.iter().filter(some) {
            let bit = &sheet.bit;
            let side = across - bit.up * across.dot(bit.up);
            let on = side.cross(bit.up) * (1.0 / sun.y).min(2.5);
            let over = (bit.at.y - bit.floor) as f32 * bit.up.y;
            let middle = from(bit.at) - sun * (over / sun.dot(bit.up).max(0.05));
            let middle = middle + bit.up * 0.02;
            quads.push(CORNERS.map(|uv| Corner {
                at: middle + (side * uv.x + on * uv.y) * sheet.radius * 1.1,
                size: Vec3::ZERO,
                uv,
                look: Vec4::new(Kind::Shade as u32 as f32, 0.0, 0.0, sheet.depth * high),
            }));
        }
    }
    for sheet in &sheets {
        let bit = &sheet.bit;
        let [sunlit, skylit] = (-lit(sheet)).exp().to_array();
        let floor = (bit.floor - eye.at.y) as f32;
        quads.push(CORNERS.map(|uv| Corner {
            at: from(bit.at),
            size: Vec3::new(sheet.radius, floor, skylit),
            uv,
            look: Vec4::new(bit.look(), bit.age / bit.life, sunlit, sheet.depth),
        }));
    }
    quads
}

/// Thins `sheets` out until they cover the picture no more than `most` times.
/// The more of it one covers, the less likely it stays, and those that do are
/// deeper by as much, so a cloud keeps its size and its depth. What is still
/// over goes by the faintest first.
fn ration(sheets: &mut [Sheet], most: f32) {
    let covers =
        |sheets: &[Sheet], each: f32| -> f32 { sheets.iter().map(|s| s.covers.min(each)).sum() };
    let goal = 0.85 * most;
    if covers(sheets, 1.0) > goal {
        // How much of the picture each may cover, by its chance to stay.
        let (mut low, mut high) = (0.0, 1.0);
        for _ in 0..12 {
            let middle = (low + high) / 2.0;
            if covers(sheets, middle) > goal {
                high = middle;
            } else {
                low = middle;
            }
        }
        for sheet in &mut *sheets {
            let stays = (low / sheet.covers).min(1.0);
            let left = ((1.15 * stays - sheet.bit.seed) / 0.15).clamp(0.0, 1.0);
            sheet.depth *= left / stays.max(0.25);
        }
    }
    sheets.sort_unstable_by(|a, b| b.depth.total_cmp(&a.depth));
    let mut covered = 0.0;
    for sheet in sheets {
        covered += sheet.covers;
        sheet.depth *= ((most - covered) / (0.15 * most)).clamp(0.0, 1.0);
    }
}

#[cfg(test)]
mod tests {
    use super::super::air::tests::spun;
    use super::*;
    use pitstop_core::ground::Surface;

    /// Seen from behind, 7 m off.
    fn eye() -> Eye {
        Eye {
            at: DVec3::new(0.0, 28.0, 7.0),
            turned: Quat::from_rotation_x(-0.2),
            sees: Vec2::new(0.9, 0.55),
        }
    }

    /// How many times over they cover the picture.
    fn covered(sheets: &[Sheet]) -> f32 {
        sheets.iter().map(|s| s.covers).sum()
    }

    #[test]
    fn sheets_cover_no_more_of_the_picture_than_they_may() {
        // As if eight cars burned side by side.
        let one = spun(4.0, Surface::Asphalt);
        let cars = (0..8).flat_map(|k| one.iter().map(move |bit| (k, *bit)));
        let beside = cars.map(|(k, mut bit)| {
            bit.at.x += f64::from(k) - 4.0;
            bit.seed = (bit.seed + 0.137 * k as f32).fract();
            bit
        });
        let bits: Vec<Bit> = beside.collect();
        for most in [0.9, 3.0, 5.0] {
            let sheets = seen(&bits, &eye(), most);
            let covered = covered(&sheets);
            assert!((0.5 * most..=most).contains(&covered), "{covered}");
            assert!(sheets.is_sorted_by(|a, b| a.far >= b.far));
        }
    }

    #[test]
    fn a_rationed_cloud_is_as_large_and_as_deep() {
        let bits = spun(4.0, Surface::Asphalt);
        let cloud = |most: f32| {
            let sheets = seen(&bits, &eye(), most);
            let high = sheets.iter().map(|s| s.bit.at.y).fold(0.0, f64::max);
            let deep: f32 = sheets.iter().map(|s| s.covers * s.depth).sum();
            (covered(&sheets), high, deep)
        };
        // All of it, and what is left of it when it may cover a third.
        let all = cloud(1e3);
        let left = cloud(all.0 / 3.0);
        assert!(left.0 <= all.0 / 3.0, "{all:?} {left:?}");
        assert!((left.1 - all.1).abs() < 0.8, "{all:?} {left:?}");
        assert!(left.2 > 0.6 * all.2, "{all:?} {left:?}");
    }

    #[test]
    fn a_sheet_before_the_lens_thins_out() {
        let bits = spun(1.5, Surface::Asphalt);
        let mut bit = bits[bits.len() - 1];
        (bit.age, bit.life) = (0.5, 3.0);
        let deep = |away: f64| {
            let eye = Eye {
                at: bit.at + DVec3::Z * away,
                turned: Quat::IDENTITY,
                ..eye()
            };
            let sheets = seen(&[bit], &eye, 1e3);
            sheets.iter().map(|s| s.depth).sum::<f32>()
        };
        assert!(deep(6.0) > 0.1 && deep(0.2) < 0.05 * deep(6.0));
    }
}
