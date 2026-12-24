//! The sheets of smoke as the main camera sees them.
//!
//! One right before the lens, which would cover all of the picture, thins
//! out. They are drawn the furthest first.

use super::{air::Bit, smoothstep, Corner, Quad, CORNERS};
use bevy::{math::DVec3, prelude::*};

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
    /// How far before the eye, m.
    far: f32,
}

/// The sheets the eye sees, as deep as they are drawn, the furthest first.
fn seen(bits: &[Bit], eye: &Eye) -> Vec<Sheet> {
    let back = eye.turned.inverse();
    let mut sheets: Vec<Sheet> = bits
        .iter()
        .filter_map(|bit| {
            let to = back * (bit.at - eye.at).as_vec3();
            let (radius, far) = (bit.radius(), -to.z);
            if far < 0.05 {
                return None;
            }
            let lens = smoothstep(0.35, 1.0, to.length() / (radius + 0.6));
            let sheet = Sheet {
                bit: *bit,
                radius,
                depth: bit.depth() * lens,
                far,
            };
            let beside =
                to.x.abs() - radius > far * eye.sees.x || to.y.abs() - radius > far * eye.sees.y;
            (sheet.depth > 0.004 && !beside).then_some(sheet)
        })
        .collect();
    sheets.sort_unstable_by(|a, b| b.far.total_cmp(&a.far));
    sheets
}

/// The quads of the sheets the eye sees, measured from it.
pub fn quads(bits: &[Bit], eye: &Eye) -> Vec<Quad> {
    let sheets = seen(bits, eye);
    let quad = |sheet: &Sheet| {
        let bit = &sheet.bit;
        CORNERS.map(|uv| Corner {
            at: (bit.at - eye.at).as_vec3(),
            size: Vec3::new(sheet.radius, (bit.floor - eye.at.y) as f32, 0.0),
            uv,
            look: Vec4::new(bit.look(), bit.age / bit.life, 0.0, sheet.depth),
        })
    };
    sheets.iter().map(quad).collect()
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
            let sheets = seen(&[bit], &eye);
            sheets.iter().map(|s| s.depth).sum::<f32>()
        };
        assert!(deep(6.0) > 0.1 && deep(0.2) < 0.05 * deep(6.0));
    }
}
