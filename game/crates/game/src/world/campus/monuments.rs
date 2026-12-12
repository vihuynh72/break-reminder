//! The campus's fountains, each one of a kind.
//!
//! - The paseo fountain where Paseo de San Carlos crosses Paseo de César
//!   Chávez: a stone bowl on a tapered, fluted square pedestal with a
//!   stone ball on top, water spilling from notches in its rim, in a ring
//!   of stone cube seats with four stone balls outside it.
//! - The Tower Lawn fountain: jets rising from the paving of its round
//!   plaza.
//! - The Silva Family Fountain before the César Chávez arch: a bronze bowl
//!   on a square pedestal.
//!
//! The water stands still. The pedestals stop the car.
//!
//! Sources: where each stands is OpenStreetMap's (© OpenStreetMap
//! contributors, ODbL): fountains 6680815492 and 2410181845 and their
//! basins, and 7802235493. Looks are by eye from the photographs "Fountain
//! (San José State University) - DSC03933.JPG", "Las esculturas logo de
//! SJSU - panoramio.jpg" and "Gate (San José State University) -
//! DSC03929.JPG" on Wikimedia Commons, for shape and color only.

use super::{point, Lot};
use crate::world::landmarks::kit::{dir, rect, Dome, Finish, Kit, Shapes};
use bevy::math::DVec2;

const STONE: Finish = Finish::Paint(0xCDB48A, 0.8, 0.0);
const CUBE: Finish = Finish::Paint(0xBDB3A3, 0.85, 0.0);
/// Falling water, white with the light in it.
const WATER: Finish = Finish::Paint(0xBFD3DC, 0.05, 0.1);
const BRONZE: Finish = Finish::Paint(0x8A6A3E, 0.4, 0.7);

const PASEO_FOUNTAIN: [f32; 2] = [816.2, 46.4];
/// The bearing Paseo de San Carlos runs toward 10th Street.
const PASEO: f64 = 58.6;
const LAWN_FOUNTAIN: [f32; 2] = [583.6, 32.7];
const SILVA_FOUNTAIN: [f32; 2] = [760.6, -88.0];
/// The César Chávez arch's middle, and the bearing its face looks toward
/// the Silva fountain before it.
const ARCH: ([f32; 2], f64) = ([768.3, -92.7], 224.0);

/// The paseo fountain's ring of cube seats: how many, and how far out.
const CUBES: (usize, f64) = (16, 3.0);

pub fn build(lot: &mut Lot) {
    let mut make = |at: [f32; 2], f: &dyn Fn(&mut Kit)| {
        if lot.owns(at) {
            let mut kit = lot.kit(at);
            f(&mut kit);
            lot.keep(kit);
        }
    };
    make(PASEO_FOUNTAIN, &paseo_fountain);
    make(LAWN_FOUNTAIN, &lawn_fountain);
    make(SILVA_FOUNTAIN, &silva_fountain);
}

/// The paseo fountain's cube seats, as [`super::objects::seats`] lists
/// seats: each one's middle in world meters and the yaw a sitter faces,
/// out from the fountain.
pub fn seats() -> Vec<([f32; 2], f32)> {
    let c = point(PASEO_FOUNTAIN);
    cubes()
        .map(|(p, out)| {
            let at = c + p;
            ([at.x as f32, at.y as f32], -out.to_radians() as f32)
        })
        .collect()
}

/// Where each cube seat stands from the fountain's middle, and the bearing
/// out from it.
fn cubes() -> impl Iterator<Item = (DVec2, f64)> {
    let (n, r) = CUBES;
    (0..n).map(move |k| {
        let out = PASEO + 360.0 * k as f64 / n as f64 + 11.25;
        (dir(out) * r, out)
    })
}

/// A ball `r` m round standing on `base` m at `c`.
fn ball(s: &mut Shapes, c: [f64; 2], r: f64, base: f64, finish: Finish) {
    let foot = r * 0.4;
    let dome = Dome {
        center: c,
        radius: foot,
        base,
        rise: r + (r * r - foot * foot).sqrt(),
    };
    s.dome(&dome, finish);
}

fn paseo_fountain(kit: &mut Kit) {
    let c = [0.0, 0.0];
    let s = &mut kit.body;
    s.extrude(&rect(c, [1.5, 1.5], PASEO), 0.0, 0.22, STONE, STONE);
    // The pedestal tapers and is fluted: four slabs leaning in, one a face.
    for k in 0..4 {
        let facing = PASEO + 90.0 * f64::from(k);
        let out = dir(facing);
        for u in [-0.2, 0.2] {
            let side = dir(facing + 90.0) * u;
            let foot = out * 0.44 + side;
            let head = out * 0.27 + side * 0.65;
            s.bar([foot.x, 0.2, foot.y], [head.x, 1.45, head.y], 0.32, STONE);
        }
    }
    s.frustum(c, [0.42, 0.32], [0.2, 1.45], 4, [STONE, STONE]);
    s.frustum(c, [0.3, 0.95], [1.4, 1.78], 16, [STONE, STONE]);
    s.cylinder(c, 0.9, 1.74, 1.79, WATER, WATER);
    ball(&mut kit.signature, c, 0.36, 1.76, STONE);
    // Water spills from four notches in the rim to the paving.
    for k in 0..4 {
        let p = dir(PASEO + 45.0 + 90.0 * f64::from(k));
        let (rim, fall) = (p * 0.95, p * 1.15);
        kit.fine
            .bar([rim.x, 1.76, rim.y], [fall.x, 1.2, fall.y], 0.05, WATER);
        kit.fine.bar(
            [fall.x, 1.2, fall.y],
            [fall.x * 1.04, 0.02, fall.y * 1.04],
            0.035,
            WATER,
        );
    }
    for (p, out) in cubes() {
        let block = rect([p.x, p.y], [0.5, 0.5], out);
        kit.fine.extrude(&block, 0.0, 0.45, CUBE, CUBE);
    }
    for k in 0..4 {
        let p = dir(PASEO + 90.0 * f64::from(k)) * 4.6;
        ball(&mut kit.fine, [p.x, p.y], 0.36, 0.0, STONE);
    }
    kit.solid(&rect(c, [1.6, 1.6], PASEO));
}

/// Jets from the paving: one tall in the middle, eight round it.
fn lawn_fountain(kit: &mut Kit) {
    kit.fine.cylinder([0.0, 0.0], 0.07, 0.0, 1.9, WATER, WATER);
    for k in 0..8 {
        let p = dir(45.0 * f64::from(k)) * 2.2;
        kit.fine.cylinder([p.x, p.y], 0.05, 0.0, 1.1, WATER, WATER);
        kit.fine
            .cylinder([p.x, p.y], 0.12, 0.0, 0.05, BRONZE, BRONZE);
    }
}

/// A bronze bowl on a square pedestal with a jet in it.
fn silva_fountain(kit: &mut Kit) {
    let c = [0.0, 0.0];
    let facing = ARCH.1;
    kit.body
        .extrude(&rect(c, [0.8, 0.8], facing), 0.0, 0.12, STONE, STONE);
    kit.body
        .extrude(&rect(c, [0.55, 0.55], facing), 0.12, 0.62, STONE, STONE);
    kit.body
        .frustum(c, [0.2, 0.68], [0.6, 0.95], 16, [BRONZE, BRONZE]);
    kit.fine.cylinder(c, 0.62, 0.91, 0.94, WATER, WATER);
    kit.fine.cylinder(c, 0.04, 0.94, 1.25, WATER, WATER);
    for k in 0..4 {
        let p = dir(facing + 45.0 + 90.0 * f64::from(k)) * 0.7;
        kit.fine
            .bar([p.x, 0.93, p.y], [p.x * 1.1, 0.02, p.y * 1.1], 0.025, WATER);
    }
    kit.solid(&rect(c, [0.8, 0.8], facing));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cube_seats_ring_the_fountain() {
        let seats = seats();
        assert_eq!(seats.len(), CUBES.0);
        let c = point(PASEO_FOUNTAIN);
        for ([x, z], yaw) in seats {
            let p = DVec2::new(f64::from(x), f64::from(z));
            assert!((p.distance(c) - CUBES.1).abs() < 0.01);
            // Facing out: a step ahead is farther from the middle.
            let ahead = p + dir(-f64::from(yaw).to_degrees()) * 0.5;
            assert!(ahead.distance(c) > p.distance(c));
        }
    }
}
