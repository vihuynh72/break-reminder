//! The campus's fountains, monuments and flagpoles: each one of a kind.
//!
//! - The paseo fountain where Paseo de San Carlos crosses Paseo de César
//!   Chávez: a stone bowl on a tapered, fluted square pedestal with a
//!   stone ball on top, water spilling from notches in its rim, in a ring
//!   of stone cube seats with four stone balls outside it.
//! - The Tower Lawn fountain: jets rising from the paving of its round
//!   plaza.
//! - The Silva Family Fountain before the César Chávez arch: a bronze bowl
//!   on a square pedestal.
//! - The César E. Chávez Monument, the Arch of Dignity, Equality and
//!   Justice: drawn as a stand-in of its size and outline, a white flared
//!   wall with a pointed opening, two arched niches in an earth color and a
//!   stepped band of green tile above, not a copy of the artist's work.
//! - The Victory Salute statue of Tommie Smith and John Carlos: drawn as a
//!   stand-in that marks the place, two plain dark figures of its height
//!   with one fist raised on a three-step podium whose second step stands
//!   empty, with no faces or likeness.
//! - The flagpoles where OpenStreetMap maps them, flying the flag it names.
//!
//! The water stands still. The arch's pier walls, the statue's podium and
//! the flagpoles stop the car; the car fits through the arch.
//!
//! Sources: where each stands is OpenStreetMap's (© OpenStreetMap
//! contributors, ODbL): fountains 6680815492 and 2410181845 and their
//! basins, 7802235493, the monument 835902732, the statue's plaza 411543648
//! and flagpoles 6399772543 to 6399772547. Looks are by eye from the
//! photographs "Fountain (San José State University) - DSC03933.JPG", "Las
//! esculturas logo de SJSU - panoramio.jpg", "Gate (San José State
//! University) - DSC03929.JPG" and "Pro-Palestine Protest at SJSU.jpg" on
//! Wikimedia Commons, for shape and color only; the statue's height and
//! empty second step from its Wikipedia article. Which way the statue faces
//! is a guess: east, toward Paseo de César Chávez.

use super::{point, Lot};
use crate::world::landmarks::kit::{arch as arch_outline, dir, rect, Dome, Finish, Kit, Shapes};
use bevy::math::DVec2;

const STONE: Finish = Finish::Paint(0xCDB48A, 0.8, 0.0);
const CUBE: Finish = Finish::Paint(0xBDB3A3, 0.85, 0.0);
/// Falling water, white with the light in it.
const WATER: Finish = Finish::Paint(0xBFD3DC, 0.05, 0.1);
const BRONZE: Finish = Finish::Paint(0x8A6A3E, 0.4, 0.7);
const WHITE: Finish = Finish::Stucco(0xEDEBE4);
const EARTH: Finish = Finish::Paint(0xB08A62, 0.9, 0.0);
const GREEN: Finish = Finish::Paint(0x5E9C84, 0.3, 0.1);
const CONCRETE: Finish = Finish::Stucco(0x9C978E);
/// The figures' dark blue tile.
const NAVY: Finish = Finish::Paint(0x1F2738, 0.5, 0.1);
const POLE: Finish = Finish::Paint(0xD8DADC, 0.3, 0.8);
const GILT: Finish = Finish::Paint(0xC9A23A, 0.3, 0.8);
const RED: Finish = Finish::Paint(0xB22234, 0.8, 0.0);
const FLAG_WHITE: Finish = Finish::Paint(0xF4F4F0, 0.8, 0.0);
const FLAG_BLUE: Finish = Finish::Paint(0x2B3A75, 0.8, 0.0);

const PASEO_FOUNTAIN: [f32; 2] = [816.2, 46.4];
/// The bearing Paseo de San Carlos runs toward 10th Street.
const PASEO: f64 = 58.6;
const LAWN_FOUNTAIN: [f32; 2] = [583.6, 32.7];
const SILVA_FOUNTAIN: [f32; 2] = [760.6, -88.0];
/// The arch's middle, and the bearing its face looks toward the fountain.
const ARCH: ([f32; 2], f64) = ([768.3, -92.7], 224.0);
const STATUE: ([f32; 2], f64) = ([658.6, -55.1], 75.0);

/// Flagpoles, and the flag each flies.
#[derive(Clone, Copy, PartialEq)]
enum Flag {
    None,
    Nation,
    State,
}

const FLAGPOLES: &[([f32; 2], Flag)] = &[
    ([899.4, 214.5], Flag::Nation),
    ([899.3, 212.7], Flag::State),
    ([560.5, 229.2], Flag::None),
    ([564.3, 227.0], Flag::State),
    ([568.2, 224.4], Flag::Nation),
];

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
    make(ARCH.0, &|kit| arch(kit, ARCH.1));
    make(STATUE.0, &|kit| statue(kit, STATUE.1));
    for &(at, flag) in FLAGPOLES {
        make(at, &|kit| flagpole(kit, flag));
    }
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

/// The arch's face toward `facing`: a white wall flaring out toward its
/// top, a pointed opening the car fits through, two arched niches and a
/// stepped band of green tile.
fn arch(kit: &mut Kit, facing: f64) {
    let (top, thick) = (6.8, 1.1);
    // u runs to the right seen from the front; the wall's two halves meet
    // over the opening.
    for side in [-1.0, 1.0] {
        let half: Vec<[f64; 2]> = [
            [1.5, 0.0],
            [3.85, 0.0],
            [3.7, 2.6],
            [3.85, 4.6],
            [4.15, top],
            [0.0, top],
            [0.0, 4.6],
            [0.35, 4.6],
            [1.5, 3.1],
        ]
        .iter()
        .map(|&[u, v]| [side * u, v])
        .collect();
        kit.body
            .upright(&half, [0.0, 0.0, 0.0], facing, thick, WHITE);
        let pier = rect(on(facing, side * 2.7, 0.0), [2.4, thick], facing + 90.0);
        kit.solid(&pier);
        let plinth = rect(
            on(facing, side * 2.7, 0.0),
            [2.6, thick + 0.3],
            facing + 90.0,
        );
        kit.body.extrude(&plinth, 0.0, 0.25, WHITE, WHITE);
        // A niche in each face of each pier, in place of the mosaics.
        for (front, t) in [(facing, thick / 2.0), (facing + 180.0, -thick / 2.0)] {
            let [x, z] = on(facing, side * 2.7, t);
            let niche = arch_outline(1.2, [0.7, 2.8], 0.6);
            kit.fine.upright(&niche, [x, 0.0, z], front, 0.04, EARTH);
        }
    }
    // The green band steps in as it falls, on both faces.
    for (k, half) in [3.6, 3.0, 2.3, 1.5].iter().enumerate() {
        let v = top - 0.65 - 0.4 * k as f64;
        let band = [[-half, v - 0.38], [*half, v - 0.38], [*half, v], [-half, v]];
        kit.fine
            .upright(&band, [0.0, 0.0, 0.0], facing, thick + 0.06, GREEN);
    }
}

/// A point `s` m to the right of a face looking toward `facing`, `t` m out
/// in front of it.
fn on(facing: f64, s: f64, t: f64) -> [f64; 2] {
    let p = dir(facing - 90.0) * s + dir(facing) * t;
    [p.x, p.y]
}

/// The statue: a three-step podium, the first step in the middle, the
/// second to the figures' right standing empty, and on the first and third
/// a plain dark figure with one fist raised, facing `facing`.
fn statue(kit: &mut Kit, facing: f64) {
    let steps = [(0.0, 1.0), (-1.4, 0.7), (1.4, 0.45)];
    for &(s, height) in &steps {
        let block = rect(on(facing, s, 0.0), [1.4, 1.2], facing + 90.0);
        kit.body.extrude(&block, 0.0, height, CONCRETE, CONCRETE);
    }
    kit.solid(&rect([0.0, 0.0], [4.2, 1.2], facing + 90.0));
    // The winner raises the right fist straight up, the third the left,
    // the arm crooked.
    figure(&mut kit.fine, on(facing, 0.0, 0.0), 1.0, facing, [1.0, 0.0]);
    figure(
        &mut kit.fine,
        on(facing, 1.4, 0.0),
        0.45,
        facing,
        [-1.0, 0.3],
    );
}

/// A plain standing figure about 5.8 m tall to its raised fist, on `base`
/// m at `c`, facing `facing`: `arm` is the raised arm's side (1 its right)
/// and how far its elbow juts out, m.
fn figure(s: &mut Shapes, c: [f64; 2], base: f64, facing: f64, [hand, crook]: [f64; 2]) {
    let at = |side: f64, up: f64, out: f64| {
        let p = DVec2::from(c) + dir(facing + 90.0) * side + dir(facing) * out;
        [p.x, base + up, p.y]
    };
    for side in [-0.22, 0.22] {
        s.bar(at(side, 0.0, 0.0), at(side * 0.9, 2.35, 0.0), 0.38, NAVY);
    }
    s.bar(at(0.0, 2.2, 0.0), at(0.0, 4.05, 0.0), 0.9, NAVY);
    s.bar(
        at(-0.55 * hand, 3.9, 0.0),
        at(-0.6 * hand, 2.4, 0.05),
        0.24,
        NAVY,
    );
    let elbow = at((0.55 + crook) * hand, 4.85, 0.0);
    s.bar(at(0.55 * hand, 3.9, 0.0), elbow, 0.24, NAVY);
    let fist = at(0.55 * hand, 5.7, 0.0);
    s.bar(elbow, fist, 0.22, NAVY);
    ball(s, [fist[0], fist[2]], 0.16, fist[1] - 0.05, NAVY);
    // The head bowed a little forward.
    let head = at(0.0, 4.1, 0.12);
    ball(s, [head[0], head[2]], 0.32, head[1], NAVY);
}

/// A flagpole 9 m tall with a gilt ball, flying `flag`.
fn flagpole(kit: &mut Kit, flag: Flag) {
    kit.body
        .frustum([0.0, 0.0], [0.09, 0.05], [0.0, 9.0], 8, [POLE, POLE]);
    ball(&mut kit.fine, [0.0, 0.0], 0.09, 9.0, GILT);
    kit.posts(&[[0.0, 0.0]], 0.1);
    let (w, h, top) = (1.8, 1.0, 8.8);
    // The flag hangs still to the west of the pole, its faces north and
    // south; `upright` from the south has u running east.
    let hoist = -0.06;
    let mut stripe = |[u0, u1]: [f64; 2], [v0, v1]: [f64; 2], depth: f64, ink: Finish| {
        let band = [[u0, v0], [u1, v0], [u1, v1], [u0, v1]];
        kit.fine.upright(&band, [0.0, 0.0, 0.0], 180.0, depth, ink);
    };
    let row = h / 13.0;
    match flag {
        Flag::None => {}
        Flag::Nation => {
            stripe([-w, hoist], [top - h, top], 0.02, FLAG_WHITE);
            for k in 0..7 {
                let v = top - h + 2.0 * row * f64::from(k);
                stripe([-w, hoist], [v, v + row], 0.024, RED);
            }
            // The canton at the hoist, before the stripes, without stars.
            let canton = [hoist - 0.75, hoist];
            stripe(canton, [top - 7.0 * row, top], 0.03, FLAG_BLUE);
        }
        Flag::State => {
            stripe([-w, hoist], [top - h, top], 0.02, FLAG_WHITE);
            stripe([-w, hoist], [top - h, top - h * 0.82], 0.024, RED);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pitstop_map::tile::{tile_of, HeightGrid, Tile};

    #[test]
    fn the_car_fits_through_the_arch_and_not_through_its_piers() {
        let c = point(ARCH.0);
        let (tx, tz) = tile_of(c.x, c.y);
        let tile = Tile {
            tx,
            tz,
            terrain: HeightGrid {
                n: 129,
                cell: 4.0,
                heights: vec![27.0; 129 * 129],
            },
            buildings: Vec::new(),
            trees: Vec::new(),
            lights: Vec::new(),
            areas: Vec::new(),
            rails: Vec::new(),
        };
        let (outlines, _) = super::super::solids(&tile);
        let across = dir(ARCH.1 - 90.0);
        let piers: Vec<f64> = outlines
            .iter()
            .flatten()
            .filter(|p| p.distance(c) < 5.0)
            .map(|&p| (p - c).dot(across))
            .collect();
        assert!(piers.len() >= 8, "{piers:?}");
        assert!(piers.iter().all(|s| s.abs() > 1.4), "{piers:?}");
    }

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
