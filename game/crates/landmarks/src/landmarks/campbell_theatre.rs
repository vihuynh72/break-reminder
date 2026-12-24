//! The Heritage Theatre in Campbell (1938), the auditorium of the old high
//! school: white walls under red tile, two pavilions with long arched
//! grilles between bands of blue and rust tile, three oak doorways between
//! tall white piers up a flight of red steps, the blank stage tower behind,
//! and before the doors two reflecting pools with glass floats.
//!
//! Sources: the outline is OpenStreetMap's (way 397565235; © OpenStreetMap
//! contributors, ODbL), given here as spans to a tenth of a meter. Heights
//! (eaves 9.3 m, stage tower 13.3 m, wings 4.6 to 5.1 m) and the pools are
//! measured from the 2020 USGS 3DEP lidar survey of the county. The front,
//! the tiles and the colors are by eye from photographs on Wikimedia
//! Commons (category "Heritage Theatre"), for shape and color only.

use super::campbell_fronts::{Face, FLAT_ROOF, LOBBY};
use super::campbell_school::{
    arcade, block, frieze, pavilion, tiled, BLUE_TILE, CLASS, RUST_TILE, SOUTH, SPANISH, STEP,
    TRIM, WHITE,
};
use super::kit::{Finish, Kit};
use super::trim::bands;
use super::{Landmark, Replace};

pub const HERITAGE_THEATRE: Landmark = Landmark {
    name: "Heritage Theatre",
    at: (37.287600, -121.951639),
    replaces: &[Replace::Named("Campbell Heritage Theatre")],
    bounds: [[-66.0, -2.0, -36.0], [29.0, 14.5, 41.0]],
    build,
};

const OAK: Finish = Finish::Paint(0x7A3F22, 0.6, 0.0);
const GRILLE: Finish = Finish::Paint(0xE6DFC8, 0.7, 0.0);
const LANTERN: Finish = Finish::Paint(0x3C3A34, 0.6, 0.3);
const WATER: Finish = Finish::Paint(0x33505C, 0.08, 0.2);
const RIM: Finish = Finish::Paint(0x9C978C, 0.8, 0.0);
const FLOATS: [Finish; 3] = [
    Finish::Paint(0xC9B52A, 0.15, 0.0),
    Finish::Paint(0x7C3F78, 0.15, 0.0),
    Finish::Paint(0xB2622E, 0.15, 0.0),
];

/// Half the hall's width, and its pavilions' inner sides.
const HALF: f64 = 10.2;
const INNER: f64 = 3.6;
/// The fronts of the pavilions and of the doors.
const LINE: f64 = 17.6;
const DOORS: f64 = 18.3;

fn build(kit: &mut Kit) {
    // The hall under a flat-topped tile roof, and the stage tower.
    tiled(
        kit,
        &block([-HALF, HALF], [-17.4, 13.0]),
        [9.3, 10.8],
        4.0,
        SPANISH,
    );
    let tower = block([-HALF - 0.1, HALF + 0.1], [-25.4, -17.3]);
    kit.solid(&tower);
    kit.body.extrude(&tower, 0.0, 12.8, WHITE, FLAT_ROOF);
    bands(&mut kit.body, &tower, [12.6, 13.3], 0.3, 0.0, WHITE);
    for x in [[-HALF, -INNER], [INNER, HALF]] {
        pavilion(kit, x, [4.0, LINE], [9.5, 11.0]);
    }
    fronts(kit);
    doors(kit);
    sides(kit);
    for x in [-9.0, 9.0] {
        pool(kit, x);
    }
}

/// The pavilions' faces: a long arched grille, the tile bands either side
/// of its head, and by the doors a stepped pier with a lantern.
fn fronts(kit: &mut Kit) {
    const WIDE: f64 = HALF - INNER;
    for (left, inner) in [(-HALF, 1.0), (INNER, -1.0)] {
        let face = Face {
            left: [left, LINE],
            facing: SOUTH,
        };
        let middle = WIDE / 2.0;
        let look = [LOBBY, GRILLE, RUST_TILE];
        face.arched(kit, [middle, 3.7, 7.5], [1.15, 0.57, 0.22], 1, look);
        // The grille's rings, as crossed bars.
        let mut bars = Vec::new();
        for k in 0..9 {
            let y = 3.8 + 0.42 * f64::from(k);
            bars.push([[middle - 0.5, y], [middle + 0.5, y + 0.42]]);
            bars.push([[middle + 0.5, y], [middle - 0.5, y + 0.42]]);
        }
        let s = &mut kit.fine;
        s.strokes(face.p(0.0, 0.0, 0.05), SOUTH, &bars, 0.13, GRILLE);
        frieze(s, face, [0.25, middle - 0.85], [8.1, 8.85]);
        frieze(s, face, [middle + 0.85, WIDE - 0.25], [8.1, 8.85]);
        face.block(
            s,
            [middle - 0.8, middle + 0.8],
            [8.55, 8.9],
            [-0.1, 0.05],
            BLUE_TILE,
        );
        // The pier and its lantern, on the side toward the doors.
        let x = middle + inner * (WIDE / 2.0 - 0.75);
        let b = &mut kit.body;
        face.block(b, [x - 0.7, x + 0.7], [0.0, 6.7], [-0.1, 0.55], WHITE);
        face.block(b, [x - 0.5, x + 0.5], [6.6, 7.2], [-0.1, 0.4], WHITE);
        let s = &mut kit.fine;
        face.block(s, [x - 0.16, x + 0.16], [3.9, 5.1], [0.55, 0.9], LANTERN);
    }
}

/// The three doorways between piers, each under a row of small tiles and a
/// round one, up the red steps.
fn doors(kit: &mut Kit) {
    let plan = block([-INNER - 0.1, INNER + 0.1], [12.0, DOORS - 0.5]);
    kit.solid(&plan);
    kit.body.extrude(&plan, 0.0, 6.4, WHITE, FLAT_ROOF);
    let face = Face {
        left: [0.0, DOORS - 0.5],
        facing: SOUTH,
    };
    for x in [-1.2, 1.2] {
        face.block(
            &mut kit.body,
            [x - 0.42, x + 0.42],
            [0.0, 6.7],
            [-0.2, 0.55],
            WHITE,
        );
    }
    for x in [-2.4, 0.0, 2.4] {
        let at = face.p(x, 0.85, 0.08);
        kit.fine.doors(at, SOUTH, [1.45, 2.2], [OAK, LOBBY]);
        face.window(kit, [x, 3.15], [1.5, 0.6], [4, 1], [LOBBY, OAK]);
        let s = &mut kit.fine;
        s.disc(face.p(x, 5.55, 0.02), SOUTH, 0.42, 0.1, RUST_TILE);
        s.disc(face.p(x, 5.55, 0.05), SOUTH, 0.24, 0.1, BLUE_TILE);
        let dots: Vec<_> = (0..6)
            .map(|k| x - 0.6 + 0.24 * f64::from(k))
            .map(|u| [[u, 4.6], [u, 4.6]])
            .collect();
        s.strokes(face.p(0.0, 0.0, 0.03), SOUTH, &dots, 0.15, BLUE_TILE);
        face.block(s, [x - 0.78, x + 0.78], [4.1, 4.3], [-0.1, 0.12], TRIM);
    }
    let edge = [0.0, DOORS + 1.6];
    let landing = block([-5.2, 5.2], [DOORS - 0.6, DOORS + 1.6]);
    kit.body.extrude(&landing, 0.0, 0.85, STEP, STEP);
    kit.fine.flight(edge, SOUTH, 10.4, [0.85, 0.34], 5, STEP);
}

/// The low aisles, the arcades either side and the plain rooms behind.
fn sides(kit: &mut Kit) {
    for (x, z, top) in [
        ([HALF, 13.4], [-5.0, 15.7], 4.6),
        ([-13.7, -HALF], [1.4, 17.5], 4.6),
        ([-19.2, HALF], [-33.3, -25.3], 4.9),
        ([-19.2, -HALF], [-25.4, -6.8], 5.1),
        ([-64.1, -19.1], [-27.1, -11.0], 5.1),
        ([-64.1, -19.1], [-11.1, -6.7], 3.6),
    ] {
        let plan = block(x, z);
        kit.solid(&plan);
        kit.body.extrude(&plan, 0.0, top, WHITE, FLAT_ROOF);
    }
    for x in [-13.7, HALF] {
        let z = if x < 0.0 { 17.5 } else { 15.7 };
        let face = Face {
            left: [x, z],
            facing: SOUTH,
        };
        let look = [LOBBY, TRIM, TRIM];
        face.arched(kit, [1.7, 1.2, 2.7], [1.7, 0.85, 0.0], 3, look);
    }
    let studio = Face {
        left: [-64.1, -6.7],
        facing: SOUTH,
    };
    for k in 0..6 {
        let x = 4.0 + 7.4 * f64::from(k);
        studio.window(kit, [x, 1.0], [4.6, 1.9], [4, 1], [CLASS, TRIM]);
    }
    arcade(kit, [-31.2, -13.6], [3.0, 9.5], 5);
    arcade(kit, [13.3, 26.2], [1.1, 5.5], 4);
}

/// A reflecting pool about `x`, with glass floats on it.
fn pool(kit: &mut Kit, x: f64) {
    let plan = block([x - 3.2, x + 3.2], [27.0, 38.5]);
    kit.solid(&plan);
    // Clear of the ground, which rises toward the street.
    kit.body.extrude(&plan, 0.0, 0.6, RIM, WATER);
    bands(&mut kit.body, &plan, [0.0, 0.75], 0.4, -0.2, RIM);
    let floats = [
        [-1.6, 29.0],
        [0.9, 31.2],
        [-0.4, 33.6],
        [1.7, 35.0],
        [-1.9, 36.6],
    ];
    for (k, [u, z]) in floats.into_iter().enumerate() {
        let r = 0.3 + 0.08 * (k % 3) as f64;
        let ball = [
            [0.0, 0.5],
            [r, 0.6 + r * 0.7],
            [r * 0.7, 0.6 + r * 1.5],
            [0.0, 0.6 + r * 1.8],
        ];
        kit.fine.turned([x + u, z], &ball, 13, 0.0, FLOATS[k % 3]);
    }
}
