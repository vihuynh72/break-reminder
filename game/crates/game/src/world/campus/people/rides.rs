//! What riders ride, built in code as the figures are and sized for a
//! person `TALL`: a bike whose wheels and cranks turn, a skateboard and a
//! kick scooter, facing -z with the rider standing or sitting at the
//! origin.

use super::figure::{rgb, ring, Skin};
use bevy::{
    math::{Vec2, Vec3},
    prelude::*,
};
use pitstop_crowd::Ride;

/// Where a bike's cranks turn, how long they are, and how far out to the
/// side the pedals are, m.
pub const CRANK: Vec3 = Vec3::new(0.0, 0.28, 0.0);
pub const CRANK_ARM: f32 = 0.17;
pub const PEDAL: f32 = 0.12;
/// The top of a bike's saddle, m.
pub const SADDLE: Vec3 = Vec3::new(0.0, 0.9, 0.2);

/// A ride drawn: its frame or deck; its wheel and the axles it turns on,
/// with its radius; and a bike's cranks, which turn about `CRANK`.
pub struct Parts {
    pub frame: Mesh,
    pub wheel: Mesh,
    pub axles: Vec<Vec3>,
    pub radius: f32,
    pub cranks: Option<Mesh>,
}

/// How high the top of a board's or a scooter's deck is, m.
pub fn deck(ride: Ride) -> f32 {
    match ride {
        Ride::Board => 0.11,
        _ => 0.1,
    }
}

/// `ride` in `paint`, finely or coarsely made.
pub fn parts(ride: Ride, paint: [f32; 4], fine: bool) -> Parts {
    let sides = if fine { 8 } else { 5 };
    let dark = rgb(0.05, 0.05, 0.05);
    let metal = rgb(0.55, 0.56, 0.58);
    let mut s = Skin::default();
    let mut wheel = Skin::default();
    // A tube from `a` to `b`, its rings level if it is steep, else across z.
    let rod = |s: &mut Skin, a: Vec3, b: Vec3, r: f32, color| {
        let steep = (b - a).y.abs() > (b - a).z.abs();
        let ends = [a, b].map(|p| ring(p, Vec2::splat(r), color, 0));
        s.tube(&ends, sides, steep);
    };
    let blob = |s: &mut Skin, at: Vec3, size: Vec3, color| {
        s.ball(at, size, (-80.0, 80.0), 5, sides, color, 0, |_| f32::MIN);
    };
    let (axles, radius, cranks) = match ride {
        Ride::Bike => {
            let (rear, front) = (Vec3::new(0.0, 0.34, 0.42), Vec3::new(0.0, 0.34, -0.62));
            let (seat, head) = (Vec3::new(0.0, 0.8, 0.15), Vec3::new(0.0, 0.84, -0.49));
            let low_head = Vec3::new(0.0, 0.62, -0.52);
            rod(&mut s, CRANK, seat, 0.016, paint);
            rod(&mut s, seat, head, 0.016, paint);
            rod(&mut s, CRANK, low_head, 0.02, paint);
            rod(&mut s, low_head, head, 0.02, paint);
            for side in [-1.0f32, 1.0] {
                let x = Vec3::X * side * 0.045;
                rod(&mut s, CRANK + x * 0.6, rear + x, 0.011, paint);
                rod(&mut s, seat + x * 0.5, rear + x, 0.01, paint);
                rod(&mut s, low_head + x * 0.5, front + x, 0.012, paint);
            }
            let bar = Vec3::new(0.0, 0.98, -0.46);
            rod(&mut s, seat, SADDLE - Vec3::Y * 0.02, 0.013, metal);
            rod(&mut s, head, bar, 0.014, metal);
            blob(&mut s, bar, Vec3::new(0.23, 0.012, 0.012), dark);
            blob(&mut s, SADDLE, Vec3::new(0.065, 0.025, 0.13), dark);
            // The cranks at rest: the right one down, the left one up.
            let mut c = Skin::default();
            c.wheel(CRANK + Vec3::X * 0.05, 0.09, 0.008, metal, 14, 4);
            for side in [-1.0f32, 1.0] {
                let foot = CRANK + Vec3::new(side * PEDAL, -side * CRANK_ARM, 0.0);
                rod(
                    &mut c,
                    CRANK + Vec3::X * side * 0.07,
                    foot.with_x(side * 0.07),
                    0.012,
                    metal,
                );
                blob(&mut c, foot, Vec3::new(0.05, 0.01, 0.045), dark);
            }
            wheel.wheel(Vec3::ZERO, 0.32, 0.018, dark, 18, sides.min(6));
            wheel.wheel(Vec3::ZERO, 0.3, 0.008, metal, 18, 4);
            blob(&mut wheel, Vec3::ZERO, Vec3::new(0.05, 0.03, 0.03), metal);
            (vec![rear, front], 0.34, Some(rigid(c)))
        }
        Ride::Board => {
            blob(&mut s, Vec3::Y * 0.095, Vec3::new(0.1, 0.014, 0.41), paint);
            for z in [-0.28, 0.28] {
                blob(
                    &mut s,
                    Vec3::new(0.0, 0.055, z),
                    Vec3::new(0.075, 0.014, 0.018),
                    metal,
                );
            }
            for x in [-0.08, 0.08] {
                wheel.wheel(Vec3::X * x, 0.022, 0.012, rgb(0.9, 0.88, 0.8), 10, 4);
            }
            let axles = [-0.28, 0.28].map(|z| Vec3::new(0.0, 0.034, z)).to_vec();
            (axles, 0.034, None)
        }
        Ride::Scooter => {
            let (stem, bar) = (Vec3::new(0.0, 0.1, -0.25), Vec3::new(0.0, 0.98, -0.3));
            blob(
                &mut s,
                Vec3::new(0.0, 0.085, 0.04),
                Vec3::new(0.065, 0.016, 0.3),
                dark,
            );
            rod(&mut s, stem, bar, 0.018, paint);
            rod(&mut s, stem, Vec3::new(0.0, 0.07, -0.3), 0.015, paint);
            rod(
                &mut s,
                Vec3::new(0.0, 0.08, 0.3),
                Vec3::new(0.0, 0.07, 0.36),
                0.015,
                paint,
            );
            blob(&mut s, bar, Vec3::new(0.21, 0.014, 0.014), dark);
            wheel.wheel(Vec3::ZERO, 0.05, 0.018, dark, 14, sides.min(6));
            let axles = vec![Vec3::new(0.0, 0.068, -0.3), Vec3::new(0.0, 0.068, 0.36)];
            (axles, 0.068, None)
        }
    };
    Parts {
        frame: rigid(s),
        wheel: rigid(wheel),
        axles,
        radius,
        cranks,
    }
}

/// A mesh that follows no bones.
fn rigid(s: Skin) -> Mesh {
    let mut mesh = s.into_mesh();
    mesh.remove_attribute(Mesh::ATTRIBUTE_JOINT_INDEX);
    mesh.remove_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT);
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::mesh::VertexAttributeValues;

    #[test]
    fn rides_stand_on_their_wheels() {
        for ride in [Ride::Bike, Ride::Board, Ride::Scooter] {
            let p = parts(ride, [1.0; 4], true);
            let Some(VertexAttributeValues::Float32x3(w)) =
                p.wheel.attribute(Mesh::ATTRIBUTE_POSITION)
            else {
                panic!("no wheel");
            };
            // The wheel's lowest point, on each axle, is on the ground.
            let low = w.iter().map(|v| v[1]).fold(f32::MAX, f32::min);
            for axle in &p.axles {
                assert!((axle.y + low).abs() < 0.01, "{ride:?} {axle} {low}");
                assert!((axle.y - p.radius).abs() < 0.01, "{ride:?}");
            }
            let Some(VertexAttributeValues::Float32x3(f)) =
                p.frame.attribute(Mesh::ATTRIBUTE_POSITION)
            else {
                panic!("no frame");
            };
            assert!(f.iter().all(|v| v[1] > 0.0 && v[2].abs() < 0.8), "{ride:?}");
            assert!(p.frame.attribute(Mesh::ATTRIBUTE_JOINT_INDEX).is_none());
        }
    }
}
