//! The Spartan Athletics Center (2023), the east side of San José State
//! University's football stadium: two tall floors of glass between white
//! bands under a thin white roof, straight along the field and curved round
//! the back toward the soccer fields, with a gold-framed box of suites
//! over the middle carrying the university's and the team's names. In
//! front of it a lawn slopes to the field across low seat walls, with tables
//! under blue umbrellas along the top; four light towers stand behind.
//!
//! Sources: the outline is OpenStreetMap's (way 1077880724; © OpenStreetMap
//! contributors, ODbL). The university's project pages give two floors of
//! 55,000 sq ft and the turf-covered seating; their renderings, and the
//! photograph of the opening, the glass, the white bands and roof, the gold
//! frame and gold walls, the umbrellas and the light towers, for shape and
//! color only. Heights by eye from the renderings, set on the ground of
//! USGS 3DEP elevations (public domain).

use super::kit::{inset, Finish, Kit, Room};
use super::stadium::{
    at, block, light_tower, path, AXIS, BLUE, CONCRETE, FIELD, GRANDSTAND, STEEL, WHITE,
};
use super::Landmark;
use crate::world::buildings::Kind;

pub const ATHLETICS_CENTER: Landmark = Landmark {
    name: "Spartan Athletics Center",
    at: FIELD,
    replaces: GRANDSTAND,
    bounds: [[-20.0, -1.5, -95.0], [115.0, 45.0, 60.0]],
    build,
};

const GLASS: Finish = Finish::Windows {
    kind: Kind::Tower,
    look: 9,
    floor: 4.75,
    ground: FLOOR as f32,
};
const ROOF: Finish = Finish::Deck(0);
const GRASS: Finish = Finish::Paint(0x5B8B3C, 0.95, 0.0);
const GOLD: Finish = Finish::Paint(0xF0B62A, 0.6, 0.0);
/// The suites' glass, onto the suites' lounges.
const DARK_GLASS: Finish = Finish::Glass {
    room: Room::Office,
    tint: 0x26323C,
    floor: 4.75,
    ground: FLOOR as f32,
};

/// The front of the terraces, at the edge of the field, and their back.
const FRONT: f64 = 33.5;
const PATIO: f64 = 44.0;
/// The building's face toward the field.
const FACE: f64 = 47.0;
/// Its floor, at the top of the terraces, the line between its floors and
/// its roof.
const FLOOR: f64 = 6.5;
const SECOND: f64 = 11.25;
const TOP: f64 = 16.0;
/// Its ends down the field.
const ENDS: [f64; 2] = [-55.5, 54.3];

/// The outline, straight along the field and curved round the back.
fn outline() -> Vec<[f64; 2]> {
    path(&[
        [FACE, ENDS[0]],
        [FACE, ENDS[1]],
        [59.2, 54.4],
        [59.3, 49.3],
        [63.5, 45.3],
        [67.5, 39.9],
        [71.5, 33.5],
        [74.7, 27.5],
        [77.2, 21.0],
        [79.1, 13.9],
        [80.1, 7.1],
        [80.5, -0.9],
        [80.1, -7.3],
        [79.3, -14.4],
        [77.1, -21.7],
        [74.3, -28.6],
        [70.8, -35.6],
        [66.4, -42.2],
        [60.2, -49.5],
        [60.1, ENDS[0]],
    ])
}

fn build(kit: &mut Kit) {
    terraces(kit);
    let walls = outline();
    kit.solid(&walls);
    let b = &mut kit.body;
    b.extrude(&walls, 0.0, TOP, GLASS, ROOF);
    // White bands at the floor, between the floors and the roof's edge,
    // standing a little proud of the glass.
    for (from, to) in [(FLOOR - 0.6, FLOOR + 0.2), (SECOND - 0.5, SECOND + 0.4)] {
        b.extrude(&inset(&walls, -0.25), from, to, WHITE, WHITE);
    }
    b.extrude(&inset(&walls, -1.6), TOP, TOP + 0.7, WHITE, ROOF);
    // Air handlers on the roof, back from its edge.
    for (u, v) in [(62.0, -30.0), (64.0, -6.0), (64.0, 16.0), (60.0, 36.0)] {
        let unit = block([u, u + 7.0], [v, v + 9.0]);
        b.extrude(&unit, TOP + 0.7, TOP + 2.6, STEEL, STEEL);
    }
    // Gold walls at the entrances on the back.
    for [u, v] in [[78.6, -16.5], [77.8, 18.0]] {
        let side = block([u - 1.0, u + 3.2], [v - 3.5, v + 3.5]);
        b.extrude(&side, 0.0, SECOND + 0.4, GOLD, ROOF);
    }
    suites(kit);
    for v in [-50.0, -14.0, 14.0, 50.0] {
        light_tower(kit, at(86.0, v), 40.0, AXIS + 90.0);
    }
}

/// The lawn: a grass slope from the field up to a patio along the
/// building, crossed by seat walls, a blue wall at its foot, and tables
/// under umbrellas.
fn terraces(kit: &mut Kit) {
    let [north, south] = [ENDS[0] + 1.0, 52.0];
    let rise = [1.2, 5.8];
    let lawn = block([FRONT, PATIO], [north, south]);
    kit.body
        .slab(&lawn, rise, AXIS - 90.0, rise[0] + 1.0, GRASS);
    // Two low seat walls across the slope.
    for u in [37.0, 40.5] {
        let top = rise[0] + (rise[1] - rise[0]) * (u + 0.5 - FRONT) / (PATIO - FRONT) + 0.45;
        let wall = block([u, u + 0.5], [north + 1.0, south - 1.0]);
        kit.fine.extrude(&wall, 0.0, top, CONCRETE, CONCRETE);
    }
    kit.body.extrude(
        &block([PATIO, FACE + 0.5], [north, south]),
        0.0,
        FLOOR,
        CONCRETE,
        CONCRETE,
    );
    kit.solid(&block([FRONT, FACE], [north, south]));
    kit.fine.extrude(
        &block([FRONT - 0.12, FRONT], [north, south]),
        0.0,
        1.1,
        BLUE,
        BLUE,
    );
    for k in 0..9 {
        let [x, z] = at(45.4, -44.0 + 11.0 * f64::from(k));
        kit.fine
            .bar([x, FLOOR, z], [x, FLOOR + 2.5, z], 0.08, STEEL);
        kit.fine.cone([x, z], 1.5, FLOOR + 2.0, 0.7, 8, BLUE);
        kit.fine
            .cylinder([x, z], 0.55, FLOOR + 0.75, FLOOR + 0.8, WHITE, WHITE);
    }
}

/// The suites over the middle: a box framed in gold standing out over the
/// patio, glass within, a blue band over it with the names toward the
/// field.
fn suites(kit: &mut Kit) {
    let span = [-11.5, 11.5];
    let out = FACE - 3.0;
    kit.body.extrude(
        &block([out, FACE + 1.0], span),
        SECOND - 0.9,
        TOP + 1.2,
        GOLD,
        GOLD,
    );
    kit.fine.extrude(
        &block([out - 0.1, out], [span[0] + 0.8, span[1] - 0.8]),
        SECOND - 0.1,
        TOP - 1.2,
        DARK_GLASS,
        DARK_GLASS,
    );
    kit.fine.extrude(
        &block([out - 0.15, out], [span[0] + 0.8, span[1] - 0.8]),
        TOP - 1.0,
        TOP + 0.6,
        BLUE,
        BLUE,
    );
    let [x, z] = at(out - 0.17, 0.0);
    kit.fine.letters(
        [x, TOP - 0.7, z],
        AXIS + 90.0,
        "SAN JOSE STATE SPARTANS",
        0.95,
        WHITE,
    );
}
