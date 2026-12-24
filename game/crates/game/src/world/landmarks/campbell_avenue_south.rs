//! The south side of East Campbell Avenue between Central Avenue and the
//! railroad: the cream corner building with its curved gable over a green
//! balcony, a row of one-storey shops, and in their middle the temple front
//! of the bank of 1920 that became the town's theatre, two fluted columns
//! deep under a heavy cornice.
//!
//! Sources: plans and heights (corner building 9.3 m, bank 9.4 m, shops 4.6
//! to 6.1 m) are measured from the 2020 USGS 3DEP lidar survey of the
//! county; the end building's outline is OpenStreetMap's (way 206939062; ©
//! OpenStreetMap contributors, ODbL). The fronts and colors are by eye from
//! the city's "Historic Downtown Walking Tour" and Wikimedia Commons, for
//! shape and color only. The shops between, which no picture shows whole,
//! are plain, and their names are made up.

use super::campbell_fronts::{
    lamp_post, name, shell, Face, DINING, FLAT_ROOF, LOBBY, OFFICE, SHOP,
};
use super::kit::{circle, Finish, Kit};
use super::trim::bands;
use super::{Landmark, Replace};

pub const SOUTH_SIDE: Landmark = Landmark {
    name: "Downtown Campbell, south side",
    // On the front line, before the bank.
    at: (37.286971, -121.942982),
    replaces: &[
        Replace::Containing(37.286881, -121.943412),
        Replace::Containing(37.286881, -121.942982),
    ],
    bounds: [[-49.0, -2.0, -4.0], [57.0, 11.5, 34.0]],
    build,
};

const CREAM: Finish = Finish::Stucco(0xE4D9BF);
const CREAM_TRIM: Finish = Finish::Paint(0xEFE7D2, 0.8, 0.0);
const TEAL: Finish = Finish::Paint(0x1F4A48, 0.6, 0.1);
/// The bank's terracotta blocks, its marble foot and its shadows.
const TERRACOTTA: Finish = Finish::Panels {
    rgb: 0xDDD4BE,
    size: [1.1, 0.55],
    joint: 0.025,
    tone: 0.3,
};
const STONE: Finish = Finish::Paint(0xE2D9C4, 0.75, 0.0);
const SHADE: Finish = Finish::Paint(0xA3987F, 0.8, 0.0);
/// The porch's back wall, always out of the sun.
const PORCH_SHADE: Finish = Finish::Paint(0xB3A78E, 0.8, 0.0);
/// The dark under the corner building's upper floor.
const SHADE_IN: Finish = Finish::Paint(0x4A4438, 0.9, 0.0);
const MARBLE: Finish = Finish::Paint(0xBFC1C6, 0.4, 0.0);
const OAK: Finish = Finish::Paint(0x7A5A36, 0.6, 0.0);
const IRON: Finish = Finish::Paint(0x2B2D2C, 0.6, 0.2);
const GLAZED_BRICK: Finish = Finish::Brick(0xE6E4DC);
const SAGE: Finish = Finish::Stucco(0xB9C2B4);
const TAN: Finish = Finish::Stucco(0xCDB796);
const SAND: Finish = Finish::Stucco(0xDCCFB2);
const ROSE: Finish = Finish::Stucco(0xC79A84);
const WHITE: Finish = Finish::Paint(0xE8E6DF, 0.7, 0.0);
const BRICK_RED: Finish = Finish::Brick(0x9A4A34);
const GREEN: Finish = Finish::Paint(0x1F5B45, 0.8, 0.0);
const WINE: Finish = Finish::Paint(0x7C2A33, 0.8, 0.0);

/// The bearings the fronts face: over the avenue, and over Central Avenue.
const NORTH: f64 = 0.0;
const WEST: f64 = 270.0;
const SOUTH: f64 = 180.0;

fn build(kit: &mut Kit) {
    corner(kit);
    shops(kit);
    bank(kit);
    for x in [-36.0, -9.0, 27.0] {
        lamp_post(kit, [x, -2.6], NORTH);
    }
}

/// A wall over the avenue from `from` east of its right end, as one faces
/// it: x runs west.
fn front(east: f64, v: f64) -> Face {
    Face {
        left: [east, v],
        facing: NORTH,
    }
}

/// The corner building: two storeys of cream stucco round a corner cut
/// across, arched windows below and square ones above, and over the corner
/// door a balcony and a curved gable.
fn corner(kit: &mut Kit) {
    const CUT: f64 = 2.7;
    const TOP: f64 = 9.3;
    let plan = [
        [-47.0 + CUT, 0.2],
        [-27.2, 0.2],
        [-27.2, 20.5],
        [-47.0, 20.5],
        [-47.0, 0.2 + CUT],
    ];
    kit.solid(&plan);
    let b = &mut kit.body;
    b.extrude(&plan, 0.0, 8.3, CREAM, FLAT_ROOF);
    bands(b, &plan, [8.0, TOP], 0.4, 0.0, CREAM);
    bands(b, &plan, [8.0, 8.35], 0.9, -0.2, CREAM_TRIM);
    bands(b, &plan, [4.0, 4.4], 0.5, -0.1, CREAM_TRIM);
    let avenue = front(-27.2, 0.2);
    let central = Face {
        left: [-47.0, 0.2 + CUT],
        facing: WEST,
    };
    for face in [avenue, central] {
        for k in 0..6 {
            let x = 1.6 + 2.8 * f64::from(k);
            let arch = [x, 0.7, 2.7];
            let look = [SHOP, TEAL, CREAM_TRIM];
            face.arched(kit, arch, [1.5, 0.75, 0.18], 2, look);
            face.window(kit, [x, 5.3], [1.1, 2.0], [2, 3], [OFFICE, TEAL]);
        }
    }
    // The back: a car port through two wide openings, and a second balcony.
    let back = Face {
        left: [-47.0, 20.5],
        facing: SOUTH,
    };
    for x in [[1.0, 8.6], [9.6, 18.8]] {
        let b = &mut kit.fine;
        back.block(b, x, [0.0, 3.2], [-0.1, 0.05], SHADE_IN);
    }
    for x in [6.4, 9.6, 12.8, 16.0] {
        back.window(kit, [x, 5.3], [1.2, 1.9], [2, 2], [OFFICE, TEAL]);
    }
    balcony(kit, back, 2.6);
    // The cut corner, seen from the middle of the crossing.
    let face = Face {
        left: [-47.0 + CUT, 0.2],
        facing: 315.0,
    };
    let middle = CUT / 2.0_f64.sqrt();
    let look = [SHOP, TEAL, CREAM_TRIM];
    face.arched(kit, [middle, 0.0, 2.4], [2.2, 1.1, 0.2], 2, look);
    face.arched(kit, [middle, 0.0, 2.2], [1.9, 0.1, 0.0], 2, look);
    kit.fine.door_drawn(face.p(middle, 0.0, 0.1), 315.0, 2.0);
    let gable = [
        [-1.9, 8.0],
        [1.9, 8.0],
        [1.9, 9.4],
        [1.5, 9.5],
        [1.15, 9.9],
        [0.75, 10.15],
        [0.35, 10.5],
        [-0.35, 10.5],
        [-0.75, 10.15],
        [-1.15, 9.9],
        [-1.5, 9.5],
        [-1.9, 9.4],
    ];
    kit.body
        .upright(&gable, face.p(middle, 0.0, 0.05), 315.0, 0.5, CREAM);
    let rim: Vec<_> = gable[2..].windows(2).map(|w| [w[0], w[1]]).collect();
    let at = face.p(middle, -0.1, 0.32);
    kit.fine.strokes(at, 315.0, &rim, 0.16, CREAM_TRIM);
    balcony(kit, face, middle);
}

/// A tall window about `x` and the balcony before it, railed in green iron.
fn balcony(kit: &mut Kit, face: Face, x: f64) {
    face.window(kit, [x, 4.7], [2.0, 2.5], [3, 1], [OFFICE, TEAL]);
    let s = &mut kit.fine;
    let middle = x;
    let [x0, x1] = [middle - 1.5, middle + 1.5];
    face.block(s, [x0, x1], [4.35, 4.6], [0.0, 1.0], CREAM_TRIM);
    let rail = |x: f64, y: f64| face.p(x, y, 0.95);
    for y in [4.75, 5.6] {
        s.bar(rail(x0, y), rail(x1, y), 0.07, TEAL);
        for x in [x0, x1] {
            s.bar(face.p(x, y, 0.0), rail(x, y), 0.07, TEAL);
        }
    }
    let bars: Vec<_> = (0..=14)
        .map(|k| f64::from(k) * 0.2 - 1.4)
        .map(|u| [[u, 4.6], [u, 5.6]])
        .collect();
    s.strokes(face.p(middle, 0.0, 0.97), face.facing, &bars, 0.05, TEAL);
}

/// The one-storey shops, west to east.
fn shops(kit: &mut Kit) {
    let dark = IRON;
    // Two under one parapet that steps up between them.
    let pair = [[-25.2, 0.4], [-7.0, 0.4], [-7.0, 25.0], [-25.2, 25.0]];
    shell(kit, &pair, [3.55, 4.2, 4.7], SAND);
    let face = front(-7.0, 0.4);
    let look = [SHOP, WHITE, BRICK_RED];
    face.shop(kit, [0.6, 8.6], [0.6, 3.1], [4, 1], look);
    face.shop(kit, [9.6, 17.6], [0.6, 3.1], [4, 2], look);
    let s = &mut kit.fine;
    face.awning(s, [0.4, 8.8], [2.75, 3.5], 1.3, GREEN);
    face.awning(s, [9.4, 17.8], [2.75, 3.5], 1.3, WINE);
    name(s, face, 4.6, 3.75, "BOOKS", IRON);
    name(s, face, 13.6, 3.75, "FLOWERS", IRON);

    // West of the bank: smooth sage render.
    let sage = [[-7.0, -0.9], [11.0, -0.9], [11.0, 21.5], [-7.0, 21.5]];
    shell(kit, &sage, [3.7, 5.0, 5.9], SAGE);
    let face = front(11.0, -0.9);
    let look = [SHOP, WHITE, SAGE];
    face.shop(kit, [0.8, 8.2], [0.7, 3.2], [3, 1], look);
    face.shop(kit, [9.6, 17.2], [0.7, 3.2], [3, 1], [DINING, WHITE, SAGE]);
    let s = &mut kit.fine;
    face.block(s, [0.0, 18.0], [3.5, 3.8], [-0.1, 0.22], WHITE);
    face.awning(s, [3.4, 5.6], [2.7, 3.4], 1.1, WINE);
    name(s, face, 4.5, 4.2, "TOYS", IRON);
    name(s, face, 13.4, 4.2, "BAKERY", IRON);

    // East of it: white glazed brick with a black cornice.
    let glazed = [[22.0, -0.5], [30.0, -0.5], [30.0, 21.5], [22.0, 21.5]];
    shell(kit, &glazed, [3.6, 5.0, 5.8], GLAZED_BRICK);
    let face = front(30.0, -0.5);
    let look = [SHOP, dark, BRICK_RED];
    face.shop(kit, [0.7, 7.3], [0.8, 3.3], [3, 0], look);
    let s = &mut kit.fine;
    face.block(s, [0.0, 8.0], [4.7, 5.0], [-0.1, 0.35], dark);
    face.block(s, [0.0, 8.0], [3.45, 3.7], [-0.1, 0.22], dark);
    name(s, face, 4.0, 4.0, "HATS", IRON);

    // The end of the row, cut back along the railroad.
    let end = [
        [30.0, -0.2],
        [53.5, -0.2],
        [54.6, 0.9],
        [44.7, 18.6],
        [39.9, 18.7],
        [39.9, 25.7],
        [30.0, 25.8],
    ];
    shell(kit, &end, [3.15, 5.6, 6.1], TAN);
    let face = front(53.5, -0.2);
    for (k, glass) in [DINING, SHOP, DINING].into_iter().enumerate() {
        let x = 0.7 + 7.7 * k as f64;
        let look = [glass, dark, ROSE];
        face.shop(kit, [x, x + 6.8], [0.7, 2.9], [3, k as u32 % 2], look);
    }
    face.block(&mut kit.body, [0.0, 21.5], [2.95, 3.2], [-0.1, 1.0], WHITE);
    name(&mut kit.fine, face, 4.1, 4.0, "COFFEE", IRON);
    name(&mut kit.fine, face, 11.8, 4.0, "RECORDS", IRON);
    name(&mut kit.fine, face, 19.5, 4.0, "GRILL", IRON);
    let track = Face {
        left: [44.7, 18.6],
        facing: 119.2,
    };
    for x in [4.0, 9.0, 14.0] {
        track.window(kit, [x, 0.9], [3.2, 2.0], [3, 1], [DINING, dark]);
    }
}

/// The bank: piers of terracotta blocks with narrow windows on a marble
/// foot, a porch cut in between them behind two columns, a deep cornice on
/// brackets and a pierced parapet.
fn bank(kit: &mut Kit) {
    const WIDE: f64 = 11.0;
    const HALF: f64 = 2.65;
    const PORCH: f64 = 1.7;
    const LINE: f64 = -1.0;
    let face = front(22.0, LINE);
    let middle = 22.0 - WIDE / 2.0;
    let notched = [
        [11.0, LINE],
        [middle - HALF, LINE],
        [middle - HALF, LINE + PORCH],
        [middle + HALF, LINE + PORCH],
        [middle + HALF, LINE],
        [22.0, LINE],
        [22.0, 20.0],
        [11.0, 20.0],
    ];
    let whole = [[11.0, LINE], [22.0, LINE], [22.0, 20.0], [11.0, 20.0]];
    kit.solid(&[[11.0, LINE], [22.0, LINE], [22.0, 32.0], [11.0, 32.0]]);
    let b = &mut kit.body;
    b.extrude(&notched, 0.0, 6.2, TERRACOTTA, FLAT_ROOF);
    b.extrude(&whole, 6.2, 7.9, TERRACOTTA, FLAT_ROOF);
    let back = [[11.0, 19.9], [22.0, 19.9], [22.0, 32.0], [11.0, 32.0]];
    b.extrude(&back, 0.0, 6.4, SAND, FLAT_ROOF);
    // The entablature: a string, the cornice and the parapet behind it.
    face.block(b, [-0.08, WIDE + 0.08], [6.2, 6.45], [-0.2, 0.12], STONE);
    face.block(b, [-0.5, WIDE + 0.5], [7.75, 8.15], [-1.0, 0.75], STONE);
    face.block(b, [0.3, WIDE - 0.3], [8.1, 9.2], [-1.0, -0.1], STONE);
    for x in [[0.3, 2.9], [WIDE - 2.9, WIDE - 0.3]] {
        face.block(b, x, [9.15, 9.45], [-1.0, -0.05], STONE);
    }
    // Two fluted columns, their caps under the frieze.
    for x in [WIDE / 2.0 - 1.95, WIDE / 2.0 + 1.95] {
        let [cx, _, cz] = face.p(x, 0.0, -0.5);
        b.extrude(&circle([cx, cz], 0.44, 12), 0.0, 5.85, STONE, STONE);
        face.block(b, [x - 0.5, x + 0.5], [5.8, 6.25], [-1.0, 0.0], STONE);
        let flutes: Vec<_> = [-0.12, 0.12].map(|u| [[u, 0.3], [u, 5.6]]).to_vec();
        let at = face.p(x, 0.0, -0.05);
        kit.fine.strokes(at, NORTH, &flutes, 0.06, SHADE);
    }
    let s = &mut kit.fine;
    // Brackets under the cornice, and the grooves in the frieze.
    for k in 0..12 {
        let x = 0.25 + (WIDE - 0.5) * f64::from(k) / 11.0;
        face.block(s, [x - 0.17, x + 0.17], [7.5, 7.76], [-0.1, 0.6], STONE);
    }
    for x in [0.9, 1.9, WIDE - 1.9, WIDE - 0.9] {
        let grooves: Vec<_> = [-0.15, 0.0, 0.15].map(|u| [[u, 6.6], [u, 7.3]]).to_vec();
        s.strokes(face.p(x, 0.0, 0.02), NORTH, &grooves, 0.07, SHADE);
    }
    // The pierced panels of the parapet.
    let lattice: Vec<_> = (0..11)
        .map(|k| f64::from(k) * 0.45 - 2.25)
        .flat_map(|u| {
            [
                [[u - 0.2, 8.4], [u + 0.2, 8.95]],
                [[u + 0.2, 8.4], [u - 0.2, 8.95]],
            ]
        })
        .collect();
    s.strokes(face.p(WIDE / 2.0, 0.0, -0.08), NORTH, &lattice, 0.07, SHADE);
    for pier in [[0.0, WIDE / 2.0 - HALF], [WIDE / 2.0 + HALF, WIDE]] {
        face.block(&mut kit.fine, pier, [0.0, 1.45], [-0.1, 0.07], MARBLE);
        let x = (pier[0] + pier[1]) / 2.0;
        let bronze = [LOBBY, IRON];
        face.window(kit, [x, 1.9], [0.85, 2.2], [2, 4], bronze);
        face.window(kit, [x, 4.6], [0.85, 1.25], [2, 2], bronze);
        let sill = [x - 0.6, x + 0.6];
        face.block(&mut kit.fine, sill, [4.2, 4.45], [-0.1, 0.1], STONE);
    }
    // The back of the porch: oak doors under a carved panel and a window.
    let porch = front(22.0, LINE + PORCH);
    let x = WIDE / 2.0;
    let wall = [x - HALF, x + HALF];
    porch.block(&mut kit.fine, wall, [0.0, 6.2], [-0.1, 0.06], PORCH_SHADE);
    kit.fine
        .doors(porch.p(x, 0.0, 0.12), NORTH, [2.1, 2.2], [OAK, LOBBY]);
    porch.block(
        &mut kit.fine,
        [x - 1.3, x + 1.3],
        [2.5, 3.2],
        [-0.1, 0.18],
        STONE,
    );
    let porch = front(22.0, LINE + PORCH - 0.06);
    porch.window(kit, [x, 3.5], [2.0, 2.0], [4, 4], [LOBBY, OAK]);
}
