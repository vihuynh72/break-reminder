//! The two old houses at the north end of Castro Street in Mountain View:
//! the station, built after the depot of 1888, in cream clapboard under gray
//! shingles, two storeys at its west end and an open waiting shelter on
//! braced posts at its east; and across the tracks the adobe of 1934, white
//! walls under one long roof of clay tile with a porch on square piers and a
//! stepped chimney.
//!
//! Sources: the outlines are OpenStreetMap's (ways 152945040, 514004565,
//! 258934309 and 392332703, © OpenStreetMap contributors, ODbL); the roofs'
//! eaves, ridges and gables are measured, to a quarter of a meter, in the
//! public survey from the air of 2020 (USGS 3DEP, Santa Clara County).
//! Posts, doors, signs and colors are by eye from photographs on Wikimedia
//! Commons (categories "Downtown Mountain View station" and "Mountain View
//! Adobe"), for shape and color only.

use super::kit::{Finish, Kit, Room};
use super::office_walls::Frame;
use super::trim::bands;
use super::{Landmark, Replace};

pub const STATION: Landmark = Landmark {
    name: "Mountain View Station",
    at: (37.394913, -122.077668),
    replaces: &[Replace::Containing(37.394947, -122.077718)],
    bounds: [[-28.0, -2.5, -20.0], [20.0, 11.5, 16.0]],
    build: station,
};

pub const ADOBE: Landmark = Landmark {
    name: "Mountain View Adobe",
    at: (37.396001, -122.077159),
    replaces: &[
        // The map has it and the plain hall behind it as one building.
        Replace::Containing(37.396162, -122.077110),
        Replace::Containing(37.395881, -122.077319),
    ],
    bounds: [[-24.0, -2.5, -64.0], [46.0, 9.0, 24.0]],
    build: adobe,
};

/// Both stand along the tracks: u runs east-south-east, v toward the town.
const EAST: f64 = 116.4;
const AXES: Frame = Frame {
    origin: [0.0, 0.0],
    bearing: EAST,
};
const SOUTH: f64 = EAST + 90.0;
const NORTH: f64 = EAST - 90.0;
const WEST: f64 = EAST + 180.0;

const CLAPBOARD: Finish = Finish::Panels {
    rgb: 0xD9CCA3,
    size: [60.0, 0.21],
    joint: 0.03,
    tone: 0.35,
};
const TRIM: Finish = Finish::Paint(0x837A6A, 0.85, 0.0);
const SHINGLES: Finish = Finish::Paint(0x6C7068, 0.95, 0.0);
const DOOR: Finish = Finish::Paint(0xA9A28C, 0.8, 0.0);
const WHITE: Finish = Finish::Paint(0xF1EFE6, 0.8, 0.0);
const BLACK: Finish = Finish::Paint(0x24221F, 0.7, 0.0);
const ROOMS: Finish = Finish::Glass {
    room: Room::Residence,
    tint: 0x262C2E,
    floor: 3.2,
    ground: 3.6,
};
const ADOBE_WALL: Finish = Finish::Stucco(0xEAE3D3);
const CLAY: Finish = Finish::Tile(0x9A5A40);
const BRICK: Finish = Finish::Brick(0xA06A4C);
const REDWOOD: Finish = Finish::Paint(0x6E3B30, 0.8, 0.0);

fn up(u: f64, y: f64, v: f64) -> [f64; 3] {
    let [x, z] = AXES.at(u, v);
    [x, y, z]
}

/// A panel `size` = [width, height] m flat on a wall, the middle of its foot
/// at `p`.
fn panel(kit: &mut Kit, p: [f64; 3], facing: f64, [width, height]: [f64; 2], finish: Finish) {
    let half = width / 2.0;
    let sheet = [[-half, 0.0], [half, 0.0], [half, height], [-half, height]];
    kit.fine.pane(&sheet, p, facing, finish);
}

/// A window in a gray border.
fn window(kit: &mut Kit, [u, y, v]: [f64; 3], facing: f64, size: [f64; 2]) {
    let out = super::kit::dir(facing) * 0.03;
    let [x, _, z] = up(u, y, v);
    let border = [size[0] + 0.3, size[1] + 0.3];
    panel(kit, [x + out.x, y - 0.15, z + out.y], facing, border, TRIM);
    panel(
        kit,
        [x + 2.0 * out.x, y, z + 2.0 * out.y],
        facing,
        size,
        ROOMS,
    );
}

/// Ornamental cresting along a ridge from `a` to `b`, each [u, y, v].
fn cresting(kit: &mut Kit, a: [f64; 3], b: [f64; 3]) {
    let at = |t: f64, y: f64| {
        let p = [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t);
        up(p[0], p[1] + y, p[2])
    };
    let count = ((b[0] - a[0]).hypot(b[2] - a[2]) / 1.3).round();
    kit.fine.bar(at(0.0, 0.38), at(1.0, 0.38), 0.1, TRIM);
    for k in 0..=count as usize {
        let t = k as f64 / count;
        kit.fine.bar(at(t, -0.05), at(t, 0.38), 0.08, TRIM);
    }
}

/// The long roof's eaves and ridge, and the middle it is hung about.
const EAVE: f64 = 3.45;
const RIDGE: f64 = 5.9;
const MIDDLE: f64 = -1.4;
/// Its ends, and its walls'.
const ENDS: [f64; 2] = [-24.4, 15.7];
const WALLS: [[f64; 2]; 2] = [[-22.8, 5.3], [-5.6, 2.8]];

fn station(kit: &mut Kit) {
    let hall = AXES.block(WALLS[0], WALLS[1]);
    let b = &mut kit.body;
    b.extrude(&hall, 0.0, EAVE + 0.45, CLAPBOARD, SHINGLES);
    b.extrude(
        &AXES.block([-22.95, 5.4], [-5.75, 2.95]),
        0.0,
        0.5,
        TRIM,
        TRIM,
    );
    b.roof(
        AXES.at((ENDS[0] + ENDS[1]) / 2.0, MIDDLE),
        [ENDS[1] - ENDS[0], 11.7],
        EAST,
        [EAVE, RIDGE],
        false,
        [SHINGLES, CLAPBOARD],
    );
    // Upstairs: a gable to the plaza and the tracks at the west end, and a
    // lower one along the ridge behind it.
    b.extrude(
        &AXES.block([-23.2, -14.2], [-5.5, 3.2]),
        3.0,
        7.0,
        CLAPBOARD,
        SHINGLES,
    );
    b.extrude(
        &AXES.block([-14.3, -8.2], [-4.4, 1.6]),
        3.0,
        6.8,
        CLAPBOARD,
        SHINGLES,
    );
    let pitched = [CLAPBOARD, SHINGLES];
    let [ends, slopes] = pitched;
    b.roof(
        AXES.at(-18.7, -1.15),
        [11.2, 11.5],
        SOUTH,
        [6.7, 9.0],
        false,
        [slopes, ends],
    );
    b.roof(
        AXES.at(-13.2, MIDDLE),
        [11.4, 8.2],
        EAST,
        [6.6, 8.2],
        false,
        [slopes, ends],
    );
    b.extrude(
        &AXES.block([-10.4, -9.4], [-1.9, -0.9]),
        7.0,
        9.3,
        BRICK,
        TRIM,
    );
    b.extrude(
        &AXES.block([-10.6, -9.2], [-2.1, -0.7]),
        9.3,
        9.7,
        TRIM,
        TRIM,
    );
    kit.solid(&hall);
    cresting(kit, [-7.0, RIDGE, MIDDLE], [ENDS[1], RIDGE, MIDDLE]);
    cresting(kit, [-18.7, 9.0, -6.7], [-18.7, 9.0, 4.4]);
    // Boards up the gables.
    let f = &mut kit.fine;
    f.barge(
        up(ENDS[1] + 0.05, EAVE - 0.05, MIDDLE),
        EAST,
        [5.9, 2.5],
        0.28,
        TRIM,
    );
    f.barge(
        up(ENDS[0] - 0.05, EAVE - 0.05, MIDDLE),
        WEST,
        [5.9, 2.5],
        0.28,
        TRIM,
    );
    f.barge(up(-18.7, 6.65, 4.5), SOUTH, [5.8, 2.35], 0.28, TRIM);
    f.barge(up(-18.7, 6.65, -6.8), NORTH, [5.8, 2.35], 0.28, TRIM);

    // Posts up the walls, a curved brace from each to the eave, and doors.
    for k in 0..=9 {
        let u = WALLS[0][0] + 0.1 + 3.1 * f64::from(k);
        for (v, out) in [(WALLS[1][1], 1.0), (WALLS[1][0], -1.0)] {
            let f = &mut kit.fine;
            f.bar(
                up(u, 0.3, v + 0.05 * out),
                up(u, EAVE + 0.5, v + 0.05 * out),
                0.2,
                TRIM,
            );
            f.bar(
                up(u, 2.2, v + 0.1 * out),
                up(u, EAVE + 0.1, v + 1.35 * out),
                0.16,
                TRIM,
            );
        }
    }
    for (u, height) in [(-15.2, 2.3), (-12.0, 2.3), (-6.0, 2.3), (0.4, 2.3)] {
        for (v, facing) in [(WALLS[1][1] + 0.05, SOUTH), (WALLS[1][0] - 0.05, NORTH)] {
            let [x, _, z] = up(u, 0.0, v);
            panel(kit, [x, 0.2, z], facing, [1.35, height], TRIM);
            let out = super::kit::dir(facing) * 0.03;
            panel(
                kit,
                [x + out.x, 0.2, z + out.y],
                facing,
                [1.0, height - 0.2],
                DOOR,
            );
            kit.fine.door_drawn([x, 0.0, z], facing, 1.0);
        }
    }
    for u in [-21.4, -18.7, -16.0] {
        window(kit, [u, 4.9, 3.25], SOUTH, [0.95, 1.6]);
        window(kit, [u, 4.9, -5.55], NORTH, [0.95, 1.6]);
    }
    for u in [-12.6, -10.4] {
        window(kit, [u, 5.1, 1.65], SOUTH, [0.9, 1.4]);
    }
    for v in [-3.8, -1.4, 1.0] {
        window(kit, [WALLS[0][0] - 0.05, 0.9, v], WEST, [1.6, 2.0]);
        window(kit, [-23.25, 4.9, v], WEST, [1.0, 1.5]);
    }
    shelter(kit);
    // The name on the roof, both ways, and in the open gable.
    let s = &mut kit.signature;
    for (v, facing) in [(2.1, SOUTH), (-4.9, NORTH)] {
        s.sign(
            up(-4.2, 4.55, v),
            facing,
            [5.4, 0.85, 0.15],
            "MOUNTAIN VIEW",
            0.52,
            [WHITE, BLACK],
        );
    }
    s.sign(
        up(ENDS[1] + 0.2, 3.75, MIDDLE),
        EAST,
        [4.2, 0.75, 0.12],
        "MOUNTAIN VIEW",
        0.42,
        [WHITE, BLACK],
    );
}

/// The open waiting shelter under the roof's east end: posts cased to the
/// waist, a beam over them and braces every way.
fn shelter(kit: &mut Kit) {
    let mut feet = Vec::new();
    for v in [-5.3, 2.5] {
        for u in [6.6, 10.6, 14.6] {
            let square = |by: f64| AXES.block([u - by, u + by], [v - by, v + by]);
            let b = &mut kit.body;
            b.extrude(&square(0.3), 0.0, 1.1, CLAPBOARD, TRIM);
            b.extrude(&square(0.17), 1.1, EAVE + 0.3, TRIM, TRIM);
            for (du, dv) in [
                (1.0, 0.0),
                (-1.0, 0.0),
                (0.0, if v > 0.0 { 1.3 } else { -1.3 }),
            ] {
                let head = up(u + du, EAVE + 0.05, v + dv);
                kit.fine.bar(up(u, 2.2, v), head, 0.16, TRIM);
            }
            feet.push(AXES.at(u, v));
        }
        kit.fine
            .bar(up(5.3, EAVE - 0.1, v), up(15.0, EAVE - 0.1, v), 0.28, TRIM);
    }
    // Across the open end: a beam and a pair of raking struts.
    let f = &mut kit.fine;
    f.bar(
        up(14.6, EAVE - 0.1, -5.3),
        up(14.6, EAVE - 0.1, 2.5),
        0.28,
        TRIM,
    );
    f.bar(up(14.6, 0.2, -3.2), up(14.6, EAVE, -1.9), 0.22, TRIM);
    f.bar(up(14.6, 0.2, 0.4), up(14.6, EAVE, -0.9), 0.22, TRIM);
    kit.posts(&feet, 0.35);
}

/// The adobe, the plain hall behind it and the small brick house beside it.
fn adobe(kit: &mut Kit) {
    const TILES: [f64; 2] = [2.95, 5.95];
    let house = AXES.block([-7.6, 5.9], [-6.3, 10.4]);
    let rooms = AXES.block([-10.2, -7.6], [-6.3, 1.7]);
    let b = &mut kit.body;
    b.extrude(&house, 0.0, 3.05, ADOBE_WALL, CLAY);
    b.extrude(&rooms, 0.0, 3.05, ADOBE_WALL, CLAY);
    b.roof(
        AXES.at(-2.2, 2.1),
        [17.4, 17.6],
        SOUTH,
        TILES,
        false,
        [CLAY, ADOBE_WALL],
    );
    // The chimney up the south gable, stepping in twice, under an iron cap.
    for (half, deep, from, to) in [
        (1.45, 1.3, 0.0, 3.2),
        (1.05, 1.15, 3.2, 5.3),
        (0.8, 1.05, 5.3, 6.9),
    ] {
        let step = AXES.block([-1.5 - half, -1.5 + half], [10.3, 10.4 + deep]);
        b.extrude(&step, from, to, ADOBE_WALL, ADOBE_WALL);
    }
    b.extrude(
        &AXES.block([-2.4, -0.6], [10.25, 11.55]),
        6.9,
        7.15,
        BRICK,
        BRICK,
    );
    b.extrude(
        &AXES.block([-2.2, -0.8], [10.4, 11.4]),
        7.6,
        7.75,
        BLACK,
        BLACK,
    );
    for (u, v) in [(-2.1, 10.5), (-0.9, 10.5), (-2.1, 11.3), (-0.9, 11.3)] {
        kit.fine.bar(up(u, 7.1, v), up(u, 7.65, v), 0.08, BLACK);
    }
    // The porch's piers, and what is on the walls behind them.
    let mut feet = Vec::new();
    for v in [2.1, 4.75, 7.4, 10.0] {
        let pier = AXES.block([-10.3, -9.4], [v - 0.45, v + 0.45]);
        kit.body.extrude(&pier, 0.0, 3.1, ADOBE_WALL, ADOBE_WALL);
        feet.push(AXES.at(-9.85, v));
    }
    kit.posts(&feet, 0.6);
    for v in [4.0, 8.4] {
        let [x, y, z] = up(-7.66, 0.05, v);
        panel(kit, [x, y, z], WEST, [1.5, 2.3], REDWOOD);
        kit.fine.door_drawn([x, 0.0, z], WEST, 1.5);
    }
    for v in [-4.2, -0.6] {
        window(kit, [-10.26, 1.2, v], WEST, [0.8, 1.0]);
    }
    for v in [-3.0, 7.5] {
        window(kit, [5.96, 1.1, v], EAST, [1.1, 1.3]);
    }
    kit.solid(&house);
    kit.solid(&rooms);

    let hall = AXES.plan(&[
        [-13.5, -8.9],
        [-14.4, -49.5],
        [-9.0, -49.6],
        [-9.3, -60.7],
        [15.4, -61.1],
        [16.5, -9.1],
    ]);
    let plain = Finish::Stucco(0xD6CCB6);
    kit.body.extrude(&hall, 0.0, 5.0, plain, Finish::Deck(1));
    bands(&mut kit.body, &hall, [4.75, 5.1], 0.2, -0.1, TRIM);
    kit.solid(&hall);

    let lodge = AXES.block([-9.4, -3.2], [14.8, 22.0]);
    let b = &mut kit.body;
    b.extrude(&lodge, 0.0, 2.7, BRICK, CLAY);
    b.roof(
        AXES.at(-6.3, 18.4),
        [8.2, 7.2],
        SOUTH,
        [2.6, 4.0],
        false,
        [CLAY, BRICK],
    );
    kit.solid(&lodge);
}
