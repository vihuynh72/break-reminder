//! The Tech Interactive (Ricardo Legorreta, 1998), the science museum at
//! South Market Street and Park Avenue, across Market from Plaza de San
//! José: a flat-roofed box of mango stucco with the dome theater at the
//! corner, a drum of cobalt tile under a blue metal dome. Tall openings in
//! the Market Street and Park Avenue walls show the drum, a beam spanning
//! the one by the main entrance, and a lilac cone over the atrium skylight
//! stands on the roof beside the dome.
//!
//! Sources: the outlines of the box, the dome and the blocks to the south,
//! and the box's 13.7 m height, are OpenStreetMap's (way 25967139, ways
//! 783472470, 986088656, 986088660, 986088662, 986088664 and 986088665 of
//! relation 13253220; © OpenStreetMap contributors, ODbL), simplified to
//! half a meter; the dome's crown, 22.7 m up, is from the elevation
//! OpenStreetMap gives the dome. Legorreta Arquitectos' page on the project
//! gives the tiled cylinder under a metal dome at the corner and the beam
//! over the Market Street entrance, the Pacific Coast Architecture Database
//! the blue cone and hemisphere on the roof. The hoarding follows the map
//! pack's outline. The rest is by eye from photographs on Wikimedia
//! Commons, for shape and color only.

use super::kit::{band, dir, rect, Dome, Finish, Kit, Shapes};
use super::{Landmark, Replace};
use crate::world::facade::{tag, Surface};
use bevy::math::{DVec3, Vec2, Vec3};
use bevy::prelude::Color;
use std::f64::consts::TAU;

pub const TECH_MUSEUM: Landmark = Landmark {
    name: "The Tech Interactive",
    // The middle of the dome.
    at: (37.331643, -121.890187),
    replaces: &[Replace::Named("The Tech Interactive")],
    bounds: [[-91.0, -1.5, -25.0], [44.0, 23.0, 105.0]],
    build,
};

/// Legorreta's mango stucco.
const MANGO: Finish = Finish::Paint(0xD4803E, 0.85, 0.0);
/// The drum's glazed cobalt tile, streaked with red-brown tile.
const TILE: Finish = Finish::Paint(0x3340B8, 0.2, 0.0);
const RED_TILE: Finish = Finish::Paint(0x7A2A24, 0.25, 0.0);
/// The dome's blue metal and its standing seams.
const DOME_METAL: Finish = Finish::Paint(0x1F5AB8, 0.4, 0.25);
const SEAM: Finish = Finish::Paint(0x24489C, 0.6, 0.0);
/// The pink stone base along the streets.
const STONE: Finish = Finish::Paint(0xC8957A, 0.8, 0.0);
const GLASS: Finish = Finish::Paint(0x1C2630, 0.08, 0.85);
/// The flat roof's grey membrane.
const ROOF: Finish = Finish::Paint(0x77756F, 0.95, 0.0);
/// Machinery on the roof.
const PLANT: Finish = Finish::Paint(0xB4B8BA, 0.6, 0.3);
/// The blue letters over the entrance.
const INK: Finish = Finish::Paint(0x2B3A9C, 0.5, 0.0);
/// Painted plywood round the building site next door.
const HOARDING: Finish = Finish::Paint(0x46524A, 0.9, 0.0);
/// The atrium's cone and its glass lid, as rgb, roughness and metalness.
const LILAC: (u32, f32, f32) = (0x6C58B4, 0.5, 0.0);
const SKYLIGHT: (u32, f32, f32) = (0xA0B4C4, 0.1, 0.6);

/// The parapet of the box.
const ROOF_TOP: f64 = 13.7;
/// The underside of the beams over the tall openings.
const BEAM: f64 = 8.8;
/// The theater: a drum of tile reaching just past the roof, under a dome.
const DRUM: f64 = 16.3;
const DOME: Dome = Dome {
    center: [0.0, 0.0],
    radius: DRUM,
    base: 14.6,
    rise: 8.1,
};
/// The bearing the Market Street wall runs from the corner at Park Avenue.
const MARKET: f64 = 149.2;
/// The corner of Market Street and Park Avenue.
const CORNER: [f64; 2] = [5.7, -24.0];

/// The tall opening on Market Street, the slot on Park Avenue and the main
/// entrance beside the opening: from and to, in meters from the corner.
const OPENING: [f64; 2] = [9.0, 26.0];
const SLOT: [f64; 2] = [9.0, 13.5];
const ENTRANCE: [f64; 2] = [27.5, 33.5];
const SIDE_DOOR: [f64; 2] = [47.0, 55.0];
/// How deep the openings reach in, to the drum, and the entrance's.
const DEEP: f64 = 4.0;
const DOORWAY: [f64; 2] = [1.5, 3.8];
/// The roof terrace over Market Street.
const TERRACE: [f64; 2] = [51.6, 61.5];

fn build(kit: &mut Kit) {
    the_box(kit);
    theater(kit);
    roof(kit);
    street_faces(kit);
    building_site(kit);
}

/// A point `along` m down the Market Street wall from the corner and `out`
/// m in front of it.
fn market(along: f64, out: f64) -> [f64; 2] {
    let p = dir(MARKET) * along + dir(MARKET - 90.0) * out;
    [CORNER[0] + p.x, CORNER[1] + p.y]
}

/// A point `along` m down the Park Avenue wall from the corner and `out` m
/// in front of it.
fn park(along: f64, out: f64) -> [f64; 2] {
    let p = dir(MARKET + 90.0) * along + dir(MARKET + 180.0) * out;
    [CORNER[0] + p.x, CORNER[1] + p.y]
}

/// The box's outline with cuts into its street walls, each [from, to,
/// depth] m: those on Park Avenue in `park_cuts`, those on Market Street in
/// `market_cuts`, both in order away from the corner.
fn cut(park_cuts: &[[f64; 3]], market_cuts: &[[f64; 3]]) -> Vec<[f64; 2]> {
    let mut outline = BOX[..4].to_vec();
    for &[from, to, depth] in park_cuts.iter().rev() {
        outline.extend([
            park(to, 0.0),
            park(to, -depth),
            park(from, -depth),
            park(from, 0.0),
        ]);
    }
    outline.push(CORNER);
    for &[from, to, depth] in market_cuts {
        outline.extend([
            market(from, 0.0),
            market(from, -depth),
            market(to, -depth),
            market(to, 0.0),
        ]);
    }
    outline.extend_from_slice(&BOX[5..]);
    outline
}

/// The box: up to the beams with the openings and the entrance cut in,
/// above them whole but for the roof terrace, and the blocks to the south.
fn the_box(kit: &mut Kit) {
    let b = &mut kit.body;
    let [opening, slot] = [OPENING, SLOT].map(|[from, to]| [from, to, DEEP]);
    let entrance = [ENTRANCE[0], ENTRANCE[1], DOORWAY[0]];
    b.extrude(&cut(&[slot], &[opening, entrance]), 0.0, BEAM, MANGO, ROOF);
    let terrace = [TERRACE[0], TERRACE[1], 5.0];
    b.extrude(&cut(&[], &[terrace]), BEAM, ROOF_TOP, MANGO, ROOF);
    let doorway = strip(ENTRANCE, [-DOORWAY[0], 0.0]);
    b.extrude(&doorway, DOORWAY[1], BEAM, MANGO, ROOF);
    // The terrace's wall on the street: a sill and a lintel.
    let front = strip(TERRACE, [-1.0, 0.0]);
    b.extrude(&front, BEAM, BEAM + 1.1, MANGO, ROOF);
    b.extrude(&front, ROOF_TOP - 1.2, ROOF_TOP, MANGO, ROOF);
    b.extrude(&SOUTH_BLOCK, 0.0, 17.0, MANGO, ROOF);
    // OpenStreetMap has the pier at 21.8 m, but from the air it stands
    // level with the roof.
    b.extrude(&PIER, 0.0, 15.5, MANGO, ROOF);
    b.extrude(&SOUTH_WING, 0.0, 6.0, MANGO, ROOF);
}

/// A piece of the Market Street wall from `along` [from, to] m and `out`
/// [from, to] m.
fn strip([a, b]: [f64; 2], [near, far]: [f64; 2]) -> Vec<[f64; 2]> {
    vec![
        market(a, far),
        market(a, near),
        market(b, near),
        market(b, far),
    ]
}

/// The theater: the tiled drum, its dome, the seams of the dome and the
/// red streaks in the tile where the openings show it.
fn theater(kit: &mut Kit) {
    kit.body
        .cylinder(DOME.center, DRUM, 0.0, DOME.base, TILE, ROOF);
    kit.body.dome(&DOME, DOME_METAL);
    kit.fine.ribs(&DOME, 48, [0.12, 0.06], SEAM);
    // The drum has 32 faces, the first from north; a streak runs up the
    // middle of every one the openings show.
    let face = |k: usize| 360.0 * (k as f64 + 0.5) / 32.0;
    let flat = DRUM * (TAU / 64.0).cos();
    for k in (2..8).chain(30..32) {
        let bearing = face(k);
        let d = dir(bearing) * (flat + 0.03);
        let streak = rect([d.x, d.y], [0.06, 0.5], bearing);
        kit.fine
            .extrude(&streak, 0.3, BEAM - 0.2, RED_TILE, RED_TILE);
    }
}

/// The roof: the cone over the atrium and two boxes of machinery.
fn roof(kit: &mut Kit) {
    // Placed by eye from photographs from the plaza and from the south.
    const CONE: [f64; 2] = [1.0, 34.0];
    let point = point(&kit.body, &DOME);
    let paint = |(rgb, rough, metal)| {
        tag(
            0,
            0,
            Surface::Paint {
                rgb,
                rough,
                metal,
                pattern: crate::world::facade::Pattern::Flat,
            },
        )
    };
    frustum(
        &mut kit.body,
        point + DVec3::new(CONE[0], 0.0, CONE[1]),
        [6.5, 4.4],
        [ROOF_TOP - 0.3, ROOF_TOP + 6.0],
        [paint(LILAC), paint(SKYLIGHT)],
    );
    let b = &mut kit.body;
    b.extrude(
        &rect([14.0, 30.0], [7.0, 3.5], MARKET),
        13.0,
        15.8,
        PLANT,
        PLANT,
    );
    b.extrude(
        &rect([-24.0, 5.0], [5.0, 4.0], MARKET),
        13.0,
        16.2,
        PLANT,
        PLANT,
    );
}

/// The stone base, the glass of the entrances and windows, and the name
/// over the main entrance.
fn street_faces(kit: &mut Kit) {
    let f = &mut kit.fine;
    let base = |path: &[[f64; 2]]| band(path, 0.24);
    let end = 0.05;
    for path in [
        vec![park(60.0, 0.0), park(SIDE_DOOR[1] + end, 0.0)],
        vec![park(SIDE_DOOR[0] - end, 0.0), park(SLOT[1] + end, 0.0)],
        vec![
            park(SLOT[0] - end, 0.0),
            CORNER,
            market(OPENING[0] - end, 0.0),
        ],
        vec![
            market(OPENING[1] + end, 0.0),
            market(ENTRANCE[0] - end, 0.0),
        ],
        vec![market(ENTRANCE[1] + end, 0.0), market(63.5, 0.0)],
    ] {
        f.extrude(&base(&path), 0.0, 1.4, STONE, STONE);
    }
    let glass = strip(ENTRANCE, [-DOORWAY[0] - 0.06, -DOORWAY[0] + 0.06]);
    f.extrude(&glass, 0.0, DOORWAY[1] - 0.05, GLASS, GLASS);
    // The secondary entrance on Park Avenue.
    let [a, b] = SIDE_DOOR;
    let side_door = [park(a, -0.06), park(a, 0.06), park(b, 0.06), park(b, -0.06)];
    f.extrude(&side_door, 0.0, 3.4, GLASS, GLASS);
    // Square windows down Market Street past the entrance.
    for along in [38.0, 42.5, 47.0] {
        let window = strip([along, along + 2.0], [-0.06, 0.06]);
        f.extrude(&window, 5.0, 7.0, GLASS, GLASS);
    }
    let middle = (ENTRANCE[0] + ENTRANCE[1]) / 2.0;
    let [x, z] = market(middle, 0.09);
    let facing = MARKET - 90.0;
    f.sign(
        [x, 5.3, z],
        facing,
        [7.6, 1.6, 0.16],
        "THE TECH",
        1.15,
        [MANGO, INK],
    );
    f.sign(
        [x, 4.4, z],
        facing,
        [7.6, 0.8, 0.16],
        "INTERACTIVE",
        0.55,
        [MANGO, INK],
    );
}

/// The map's outline for the museum takes in the lot of the old exhibition
/// hall next door, now a building site, and the car stops at it: a hoarding
/// stands round it.
fn building_site(kit: &mut Kit) {
    kit.fine
        .extrude(&band(&SITE, 0.2), 0.0, 2.4, HOARDING, HOARDING);
}

/// Where the landmark's point is, in world meters, once `dome` is drawn.
/// The kit keeps it to itself, but the body's highest corner is the dome's
/// crown, straight over its middle.
fn point(shapes: &Shapes, dome: &Dome) -> DVec3 {
    let g = &shapes.geometry;
    let crown = g
        .positions
        .iter()
        .max_by(|a, b| a[1].total_cmp(&b[1]))
        .expect("a dome");
    let top = DVec3::new(dome.center[0], dome.base + dome.rise, dome.center[1]);
    g.corner + Vec3::from(*crown).as_dvec3() - top
}

/// A cone cut off flat: round `middle` in world meters, from a circle of
/// radius [lower, upper] m at [base, top] m up, its sides and its lid in
/// the two colors.
fn frustum(
    shapes: &mut Shapes,
    middle: DVec3,
    [lower, upper]: [f64; 2],
    [base, top]: [f64; 2],
    [side, lid]: [Color; 2],
) {
    const N: usize = 24;
    let g = &mut shapes.geometry;
    let at = |r: f64, y: f64, j: usize| {
        let d = dir(360.0 * j as f64 / N as f64) * r;
        middle + DVec3::new(d.x, y, d.y)
    };
    let slope = (lower - upper) / (top - base);
    let normal = |j: usize| {
        let d = dir(360.0 * j as f64 / N as f64);
        DVec3::new(d.x, slope, d.y).normalize().as_vec3()
    };
    let uv = |y: f64| Vec2::new(0.0, y as f32);
    let bottom: Vec<u32> = (0..N)
        .map(|j| g.vertex(at(lower, base, j), normal(j), uv(base), side))
        .collect();
    let upper_ring: Vec<u32> = (0..N)
        .map(|j| g.vertex(at(upper, top, j), normal(j), uv(top), side))
        .collect();
    for j in 0..N {
        let k = (j + 1) % N;
        g.quad([bottom[k], bottom[j], upper_ring[j], upper_ring[k]]);
    }
    for (y, r, up, color) in [(top, upper, true, lid), (base, lower, false, side)] {
        let n = if up { Vec3::Y } else { Vec3::NEG_Y };
        let m = g.vertex(middle + DVec3::Y * y, n, uv(y), color);
        let rim: Vec<u32> = (0..N)
            .map(|j| g.vertex(at(r, y, j), n, uv(y), color))
            .collect();
        for j in 0..N {
            let k = (j + 1) % N;
            if up {
                g.triangle(m, rim[k], rim[j]);
            } else {
                g.triangle(m, rim[j], rim[k]);
            }
        }
    }
}

// Outlines from OpenStreetMap, in meters from the middle of the dome.

/// Way 986088665, the box at 13.7 m round the dome: its Park Avenue wall
/// runs from the fourth corner to the fifth, its Market Street wall from
/// the fifth to the sixth. Its south-east wall is moved a meter in, onto the
/// map's outline, where the car stops.
const BOX: [[f64; 2]; 18] = [
    [-22.8, 39.1],
    [-33.6, 21.4],
    [-37.0, 23.3],
    [-46.3, 7.0],
    CORNER,
    [38.4, 30.9],
    [40.2, 29.8],
    [42.7, 34.2],
    [40.9, 35.2],
    [40.5, 34.5],
    [34.3, 38.2],
    [35.0, 39.5],
    [36.0, 38.9],
    [36.5, 39.8],
    [8.8, 56.2],
    [7.1, 53.3],
    [0.7, 57.1],
    [-13.4, 33.5],
];
/// Way 986088664, the block to the south at 17 m.
const SOUTH_BLOCK: [[f64; 2]; 10] = [
    [-13.7, 54.2],
    [-22.7, 39.1],
    [-13.4, 33.5],
    [0.7, 57.1],
    [-0.4, 57.8],
    [1.9, 61.6],
    [2.8, 61.1],
    [4.8, 64.4],
    [-0.3, 67.4],
    [-7.0, 55.8],
];
/// Way 986088660, a pier between them.
const PIER: [[f64; 2]; 5] = [
    [0.7, 57.1],
    [7.1, 53.3],
    [8.8, 56.2],
    [1.9, 61.6],
    [-0.4, 57.8],
];
/// Way 986088656, the low wing at the south end.
const SOUTH_WING: [[f64; 2]; 6] = [
    [2.5, 72.0],
    [-0.3, 67.4],
    [4.8, 64.4],
    [2.8, 61.1],
    [8.8, 56.2],
    [14.1, 65.1],
];
/// The map's outline round the old hall's lot, from the box to the south
/// wing.
const SITE: [[f64; 2]; 21] = [
    [-37.0, 23.3],
    [-61.9, 37.8],
    [-65.0, 32.6],
    [-69.0, 35.0],
    [-67.8, 37.1],
    [-69.1, 37.9],
    [-70.2, 35.9],
    [-90.0, 47.7],
    [-88.9, 49.6],
    [-89.5, 50.0],
    [-75.5, 73.9],
    [-70.3, 70.8],
    [-54.4, 97.9],
    [-58.7, 100.5],
    [-56.7, 104.0],
    [-21.7, 83.3],
    [-17.2, 84.4],
    [-12.7, 85.5],
    [-0.6, 78.3],
    [-2.5, 74.5],
    [2.5, 72.0],
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_point_is_found_from_the_crown() {
        let origin = DVec3::new(300.0, 25.0, -200.0);
        let mut kit = Kit::new(origin, DVec3::new(256.0, 0.0, -256.0), None);
        kit.body.dome(&DOME, DOME_METAL);
        assert!(point(&kit.body, &DOME).distance(origin) < 1e-3);
    }
}
