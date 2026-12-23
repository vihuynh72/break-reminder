//! San Pedro Square Market on West Saint John Street, the corrugated hall
//! with its name and a clock on the roof, and beside it the Peralta Adobe of
//! 1797, the city's oldest house, and the Fallon House of 1855.
//!
//! Sources: the outlines are OpenStreetMap's (ways 1061223387, 39018505,
//! 39018501 and 183386613 for the market and the adobe; 347004805 for the
//! Fallon House; © OpenStreetMap contributors, ODbL), given here as spans
//! along and across the streets to a tenth of a meter. Heights are its
//! `height` or its roof elevation `ele` less the ground's, where it has them.
//! The rest is by eye from photographs on Wikimedia Commons (categories "San
//! Pedro Square", "Peralta Adobe" and "Thomas Fallon House"), for shape and
//! color only.

use super::kit::{dir, rect, Dome, Finish, Kit};
use super::san_pedro_parts::{
    at, block, bulbs, glazed, lettering, plan, spread, table, up, BRICK, DARK, DINING, EAST,
    FLAT_ROOF, NORTH, ROOMS, SOUTH, TERRACOTTA, WEST, WHITE_FRAME,
};
use super::trim::bands;
use super::{Landmark, Replace};

pub const MARKET: Landmark = Landmark {
    name: "San Pedro Square Market",
    // In the front hall, on Saint John Street.
    at: (37.336673, -121.894479),
    replaces: &[
        Replace::Named("El Dorado Building"),
        Replace::Named("San Pedro Square Market Hall"),
    ],
    bounds: [[-68.0, -1.5, -36.0], [38.0, 9.5, 60.0]],
    build: market,
};

pub const PERALTA_ADOBE: Landmark = Landmark {
    name: "Peralta Adobe",
    at: (37.336386, -121.894764),
    // The map has it and the market hall as one building.
    replaces: &[Replace::Named("San Pedro Square Market Hall")],
    bounds: [[-12.0, -1.5, -12.0], [12.0, 6.0, 12.0]],
    build: adobe,
};

pub const FALLON_HOUSE: Landmark = Landmark {
    name: "Fallon House",
    at: (37.336898, -121.894909),
    replaces: &[Replace::Named("Carmel and Thomas Fallon House")],
    bounds: [[-16.0, -1.5, -17.0], [18.0, 13.0, 18.0]],
    build: fallon_house,
};

/// The market's corrugated metal, its red steel and its red letters.
const CORRUGATED: Finish = Finish::Panels {
    rgb: 0xAEB3B7,
    size: [0.2, 12.0],
    joint: 0.06,
    tone: 0.25,
};
const GALVANIZED: Finish = Finish::Paint(0xBFC4C6, 0.45, 0.5);
const RED_STEEL: Finish = Finish::Paint(0x5E1F22, 0.6, 0.2);
const RED: Finish = Finish::Paint(0xB3262C, 0.5, 0.0);
const CLOCK: Finish = Finish::Paint(0xF4F4F0, 0.5, 0.0);
const RED_CORE: Finish = Finish::Paint(0x5A3036, 0.6, 0.0);
const HALL_GRAY: Finish = Finish::Stucco(0x6C716C);
/// The adobe's whitewash and shakes.
const WHITEWASH: Finish = Finish::Stucco(0xF1EEE6);
const SHAKES: Finish = Finish::Paint(0x6A5B4C, 0.95, 0.0);
/// The Fallon House's clapboards, trim, base and red roof edge.
const CLAPBOARD: Finish = Finish::Panels {
    rgb: 0xEFE9D8,
    size: [60.0, 0.24],
    joint: 0.03,
    tone: 0.35,
};
const CREAM: Finish = Finish::Paint(0xEFE9D8, 0.8, 0.0);
const UMBER: Finish = Finish::Paint(0x3E2F2A, 0.8, 0.0);
const ROOF_EDGE: Finish = Finish::Paint(0x7A2F2C, 0.7, 0.0);

/// The market: the corrugated front hall with its name on the roof, the
/// yard of tables beside it, and the two plain halls round the yard.
fn market(kit: &mut Kit) {
    front_hall(kit);
    let el_dorado = block([-18.0, 23.2], [11.2, 30.8]);
    let hall = plan(&[[-62.4, 29.0], [-42.2, 29.0], [-42.3, -14.0], [-66.7, -13.9]]);
    let b = &mut kit.body;
    b.extrude(&el_dorado, 0.0, 6.2, HALL_GRAY, FLAT_ROOF);
    bands(b, &el_dorado, [5.9, 6.4], 0.3, -0.15, DARK);
    b.sloped(&hall, 0.0, [4.9, 6.2], WEST, HALL_GRAY, FLAT_ROOF);
    kit.solid(&el_dorado);
    kit.solid(&hall);
    for v in [14.6, 20.8, 27.0] {
        glazed(
            kit,
            up(23.2, 0.3, v),
            EAST,
            [4.4, 3.2],
            [4, 3],
            [DINING, DARK],
        );
        glazed(
            kit,
            up(-18.0, 0.3, v),
            WEST,
            [3.4, 3.0],
            [4, 4],
            [DINING, WHITE_FRAME],
        );
    }
    for u in [-61.0, -54.5, -48.0] {
        glazed(
            kit,
            up(u, 0.3, -14.0),
            NORTH,
            [4.0, 3.0],
            [4, 4],
            [DINING, WHITE_FRAME],
        );
    }
    // The yard's tables and the bulbs over them, between the halls.
    for (u, v, umbrella) in [
        (-24.5, 6.0, true),
        (-24.0, 10.5, false),
        (-24.5, 15.0, true),
        (-24.0, 19.5, false),
        (-24.5, 24.0, true),
        (-28.0, 32.0, true),
        (-34.0, 34.0, false),
        (-40.0, 33.0, true),
    ] {
        table(kit, u, v, umbrella);
    }
    for v in [4.0, 11.0, 18.0, 25.0] {
        bulbs(
            &mut kit.fine,
            up(-18.1, 4.6, v),
            up(-42.1, 5.2, v + 1.5),
            0.9,
        );
    }
}

/// The front hall's wall, its roof's edge toward the street and that
/// edge's height.
const HALL_WALL: f64 = -2.0;
const EAVE: f64 = -6.2;
const EAVE_UP: f64 = 5.8;

/// The front hall: corrugated metal under a shed roof that rises toward
/// Saint John Street and runs out as a canopy on nine red steel posts,
/// glazed roll-up doors, an open bay at its west end, and along the roof's
/// edge the market's name in red either side of a clock.
fn front_hall(kit: &mut Kit) {
    const ENDS: [f64; 2] = [-18.1, 23.0];
    let posts: Vec<f64> = (0..9).map(|k| 22.6 - 5.03 * f64::from(k)).collect();
    let wall = block(ENDS, [HALL_WALL, 11.2]);
    let b = &mut kit.body;
    b.sloped(&wall, 0.0, [4.0, 5.1], NORTH, CORRUGATED, GALVANIZED);
    b.slab(
        &block([ENDS[0] - 0.3, ENDS[1] + 0.3], [EAVE, 11.3]),
        [4.3, EAVE_UP],
        NORTH,
        0.28,
        GALVANIZED,
    );
    for &u in &posts {
        b.extrude(
            &rect(at(u, -5.0), [0.28, 0.28], EAST),
            0.0,
            5.1,
            RED_STEEL,
            RED_STEEL,
        );
        b.bar(
            up(u, 4.98, HALL_WALL),
            up(u, 5.32, EAVE + 0.2),
            0.32,
            RED_STEEL,
        );
    }
    kit.solid(&wall);
    let feet: Vec<[f64; 2]> = posts.iter().map(|&u| at(u, -5.0)).collect();
    kit.posts(&feet, 0.2);

    // The wall's bays, from San Pedro Street west.
    let bay = |k: usize| (posts[k] + posts[k + 1]) / 2.0;
    for k in [1, 2, 3] {
        let glass = [DINING, WHITE_FRAME];
        let p = |y: f64| up(bay(k), y, HALL_WALL);
        glazed(kit, p(0.05), NORTH, [3.3, 2.9], [4, 5], glass);
        glazed(kit, p(3.2), NORTH, [3.3, 1.2], [3, 1], glass);
    }
    for k in [0, 5] {
        let u = bay(k);
        kit.fine.doors(
            up(u, 0.0, HALL_WALL - 0.08),
            NORTH,
            [1.9, 2.4],
            [RED_STEEL, DINING],
        );
        for du in [-1.0, 1.0] {
            glazed(
                kit,
                up(u + du, 3.4, HALL_WALL),
                NORTH,
                [1.1, 0.9],
                [2, 1],
                [DINING, RED_STEEL],
            );
        }
    }
    // The open bay: the dark of the hall behind.
    glazed(
        kit,
        up((posts[6] + ENDS[0]) / 2.0, 0.0, HALL_WALL),
        NORTH,
        [9.0, 4.4],
        [2, 1],
        [DINING, RED_STEEL],
    );

    // The name, read from the street: its plane runs west as it is read.
    let edge = |y: f64, out: f64| up(0.0, y, EAVE - out);
    let foot = EAVE_UP + 0.2;
    let clock = -(posts[5] + posts[6]) / 2.0;
    let mut name = spread("San Pedro Square", [-22.6, -posts[5] - 0.6], foot, 0.9);
    name.extend(spread("Market", [-posts[6] + 0.6, 17.9], foot, 0.9));
    lettering(&mut kit.signature, edge(0.0, 0.1), NORTH, &name, 0.2, RED);
    lettering(&mut kit.fine, edge(0.0, 0.13), NORTH, &name, 0.09, RED_CORE);
    let face = |out: f64| up(-clock, foot + 1.0, EAVE - out);
    kit.body.disc(face(0.0), NORTH, 1.08, 0.24, DARK);
    kit.body.disc(face(0.0), NORTH, 1.0, 0.3, CLOCK);
    let hands = [[[0.0, 0.0], [0.16, 0.5]], [[0.0, 0.0], [0.62, 0.42]]];
    kit.fine.strokes(face(0.17), NORTH, &hands, 0.06, DARK);
    for (text, u, y) in [
        ("12", 0.0, 0.6),
        ("3", 0.74, -0.12),
        ("6", 0.0, -0.86),
        ("9", -0.74, -0.12),
    ] {
        let p = up(-clock - u, foot + 1.0 + y, EAVE - 0.17);
        kit.fine.letters(p, NORTH, text, 0.24, DARK);
    }
    let f = &mut kit.fine;
    for k in 0..6 {
        let y = EAVE_UP + 0.15 + 0.22 * f64::from(k);
        f.bar(
            up(ENDS[0], y, EAVE + 0.05),
            up(ENDS[1], y, EAVE + 0.05),
            0.04,
            GALVANIZED,
        );
    }
    for &u in &posts {
        f.bar(
            up(u, EAVE_UP - 0.05, EAVE + 0.1),
            up(u, 7.3, EAVE + 0.1),
            0.12,
            TERRACOTTA,
        );
    }
    // Tables on the forecourt under bulbs strung from the roof's edge.
    for (k, u) in [16.0, 11.5, 7.0, 2.5, -2.0, -6.5].into_iter().enumerate() {
        table(kit, u, -9.6, k % 2 == 0);
        table(kit, u - 2.2, -13.2, k % 2 == 1);
    }
    for [a, b] in [[22.6, 9.2], [9.2, -4.2], [-4.2, -17.6]] {
        bulbs(
            &mut kit.fine,
            up(a, 5.5, EAVE - 0.05),
            up(b, 5.5, EAVE - 0.05),
            0.7,
        );
    }
}

/// The bearing the adobe's ridge runs, a little off the streets' grid: it
/// is older than they are.
const RIDGE: f64 = 140.5;

/// The Peralta Adobe: one storey of whitewashed adobe under a brown shake
/// roof that runs out over a porch along the yard, dark boards up its gables
/// and a domed oven at its north end.
fn adobe(kit: &mut Kit) {
    // `s` m down the ridge toward the south, `t` m toward the yard.
    let on = |s: f64, t: f64| {
        let p = dir(RIDGE) * s + dir(RIDGE - 90.0) * t;
        [p.x, p.y]
    };
    let high = |s: f64, y: f64, t: f64| {
        let [x, z] = on(s, t);
        [x, y, z]
    };
    let house = rect(on(0.0, -1.3), [12.8, 6.4], RIDGE);
    let b = &mut kit.body;
    b.gabled(
        on(0.0, -1.3),
        [12.8, 6.4],
        RIDGE,
        [2.7, 4.5],
        WHITEWASH,
        SHAKES,
    );
    b.slab(
        &rect(on(0.0, 3.2), [13.6, 2.8], RIDGE),
        [2.25, 2.85],
        RIDGE + 90.0,
        0.14,
        SHAKES,
    );
    kit.solid(&house);
    let feet: Vec<[f64; 2]> = (0..6)
        .map(|k| on(-6.4 + 2.56 * f64::from(k), 4.3))
        .collect();
    kit.posts(&feet, 0.12);
    for &p in &feet {
        kit.fine
            .extrude(&rect(p, [0.18, 0.18], RIDGE), 0.0, 2.2, UMBER, UMBER);
    }
    kit.fine
        .bar(high(-6.6, 2.12, 4.3), high(6.6, 2.12, 4.3), 0.18, UMBER);
    let facing = RIDGE - 90.0;
    for (s, y, size) in [
        (-4.6, 0.0, [1.0, 2.0]),
        (-1.6, 0.8, [0.8, 1.2]),
        (1.4, 0.0, [1.0, 2.0]),
        (4.4, 0.8, [0.8, 1.2]),
    ] {
        glazed(kit, high(s, y, 1.9), facing, size, [2, 3], [ROOMS, UMBER]);
    }
    // Dark boards up the gables, and the attic's opening over its sill.
    let north = RIDGE + 180.0;
    for (s, out) in [(-6.4, north), (6.4, RIDGE)] {
        kit.fine
            .barge(high(s, 2.72, -1.3), out, [3.35, 1.85], 0.2, UMBER);
    }
    let attic = [[-0.4, 0.0], [0.4, 0.0], [0.4, 1.0], [-0.4, 1.0]];
    kit.fine
        .upright(&attic, high(-6.44, 2.75, -1.5), north, 0.1, UMBER);
    kit.fine
        .bar(high(-6.7, 2.7, -2.1), high(-6.7, 2.7, -0.9), 0.14, UMBER);
    let oven = on(-7.7, -1.2);
    let plinth = rect(oven, [1.8, 2.2], RIDGE);
    kit.fine.extrude(&plinth, 0.0, 0.5, WHITEWASH, WHITEWASH);
    kit.fine.dome(
        &Dome {
            center: oven,
            radius: 0.85,
            base: 0.5,
            rise: 0.95,
        },
        WHITEWASH,
    );
    kit.posts(&[oven], 1.0);
}

/// The Fallon House: a box of cream clapboards two tall storeys high on a
/// brick base, under a bracketed cornice with a red edge and two chimneys;
/// hooded windows and a bay in dark umber; a one-storey wing to the west
/// behind a porch; and a cream picket fence along Saint John Street.
fn fallon_house(kit: &mut Kit) {
    const W: f64 = -2.6;
    const E: f64 = 11.3;
    const N: f64 = -7.1;
    const S: f64 = 8.0;
    const FLOOR: f64 = 0.9;
    let house = block([W, E], [N, S]);
    let wing = block([-9.3, W], [-6.4, 0.1]);
    let porch = block([-8.7, W], [0.1, 3.5]);
    let b = &mut kit.body;
    b.extrude(
        &block([W - 0.06, E + 0.06], [N - 0.06, S + 0.06]),
        0.0,
        FLOOR,
        BRICK,
        UMBER,
    );
    b.extrude(&house, FLOOR, 9.7, CLAPBOARD, FLAT_ROOF);
    b.extrude(&wing, 0.0, 4.9, CLAPBOARD, FLAT_ROOF);
    b.extrude(&porch, 0.0, FLOOR, UMBER, UMBER);
    // Each roof: a deep dark cornice under a thin red edge.
    for ([u0, u1], [v0, v1], y, out) in [
        ([W, E], [N, S], 9.7, 0.9),
        ([-9.3, W], [-6.4, 0.1], 4.7, 0.5),
        ([-8.7, W], [0.1, 3.5], 4.0, 0.4),
    ] {
        let eaves = |by: f64| block([u0 - by, u1 + by], [v0 - by, v1 + by]);
        b.extrude(&eaves(out - 0.15), y, y + 0.45, UMBER, UMBER);
        b.extrude(&eaves(out), y + 0.45, y + 0.6, ROOF_EDGE, ROOF_EDGE);
    }
    bands(b, &house, [9.0, 9.2], 0.12, 0.1, UMBER);
    for (u, v) in [(1.6, 2.6), (8.6, -2.6)] {
        b.extrude(&rect(at(u, v), [0.9, 0.7], EAST), 10.2, 12.2, CREAM, CREAM);
    }
    // The bay on the street, under the wide window.
    b.extrude(
        &block([-0.6, 1.9], [S - 0.1, S + 0.7]),
        0.6,
        5.0,
        UMBER,
        UMBER,
    );
    let hood = block([-0.85, 2.15], [S - 0.1, S + 0.95]);
    b.extrude(&hood, 5.0, 5.2, UMBER, ROOF_EDGE);
    for outline in [&house, &wing, &porch] {
        kit.solid(outline);
    }

    let glass = [ROOMS, UMBER];
    glazed(
        kit,
        up(0.65, 1.7, S + 0.7),
        SOUTH,
        [2.0, 2.6],
        [2, 2],
        glass,
    );
    let mut hooded = |p: [f64; 3], facing: f64, width: f64, height: f64| {
        let columns = if width > 1.4 { 2 } else { 1 };
        glazed(kit, p, facing, [width, height], [columns, 2], glass);
        let out = dir(facing) * 0.12;
        kit.fine.extrude(
            &rect([p[0] + out.x, p[2] + out.y], [0.24, width + 0.5], facing),
            p[1] + height,
            p[1] + height + 0.25,
            UMBER,
            UMBER,
        );
    };
    for (u, width) in [(0.65, 1.7), (4.6, 1.0), (9.0, 1.0)] {
        hooded(up(u, 5.9, S), SOUTH, width, 2.3);
        hooded(up(u, 5.9, N), NORTH, width, 2.3);
    }
    for v in [5.6, 1.6] {
        hooded(up(W, 5.9, v), WEST, 1.0, 2.3);
    }
    for v in [-3.6, 0.5, 4.6] {
        hooded(up(E, 5.9, v), EAST, 1.0, 2.3);
        hooded(up(E, 1.7, v), EAST, 1.0, 2.5);
    }
    for v in [-4.6, -1.6] {
        hooded(up(-9.3, 1.5, v), WEST, 1.0, 2.4);
    }
    for u in [-7.4, -5.4, -3.6] {
        hooded(up(u, FLOOR, 0.1), SOUTH, 1.0, 2.5);
    }

    let f = &mut kit.fine;
    // Brackets under the cornice toward the street and the wing.
    for k in 0..14 {
        let u = W + 0.5 + f64::from(k);
        f.extrude(
            &block([u - 0.08, u + 0.08], [S, S + 0.55]),
            9.35,
            9.7,
            UMBER,
            UMBER,
        );
    }
    for k in 0..15 {
        let v = N + 0.5 + f64::from(k);
        f.extrude(
            &block([W - 0.55, W], [v - 0.08, v + 0.08]),
            9.35,
            9.7,
            UMBER,
            UMBER,
        );
    }
    let posts = [-8.5, -6.6, -4.7, -2.8].map(|u| at(u, 3.35));
    f.columns(&posts, 0.18, FLOOR, 4.0, UMBER);
    for y in [FLOOR + 0.15, FLOOR + 0.85] {
        f.bar(up(-6.6, y, 3.35), up(-2.7, y, 3.35), 0.09, UMBER);
    }
    let balusters: Vec<[[f64; 2]; 2]> = (0..19)
        .map(|k| -1.95 + 0.215 * f64::from(k))
        .map(|u| [[u, 0.15], [u, 0.85]])
        .collect();
    f.strokes(up(-4.65, FLOOR, 3.36), SOUTH, &balusters, 0.08, CREAM);
    for k in 0..4 {
        let y = FLOOR * f64::from(4 - k) / 5.0;
        let v = 3.5 + 0.3 * f64::from(k);
        f.extrude(&block([-8.4, -6.8], [v, v + 0.3]), 0.0, y, UMBER, UMBER);
    }

    // The fence on the pavement's edge.
    const FENCE: f64 = 9.3;
    let run = [-12.0, 12.6];
    for y in [0.35, 0.95] {
        f.bar(up(run[0], y, FENCE), up(run[1], y, FENCE), 0.07, CREAM);
    }
    for k in 0..=10 {
        let u = run[0] + 2.46 * f64::from(k);
        f.extrude(
            &rect(at(u, FENCE), [0.16, 0.16], EAST),
            0.0,
            1.45,
            CREAM,
            CREAM,
        );
        f.cone(at(u, FENCE), 0.12, 1.45, 0.25, 4, CREAM);
    }
    let pickets: Vec<[[f64; 2]; 2]> = (0..123)
        .map(|k| run[0] + 0.1 + 0.2 * f64::from(k))
        .map(|u| [[u, 0.15], [u, 1.15]])
        .collect();
    f.strokes(up(0.0, 0.0, FENCE + 0.05), SOUTH, &pickets, 0.08, CREAM);
    kit.solid(&block(run, [FENCE - 0.1, FENCE + 0.1]));
}
