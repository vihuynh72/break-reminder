//! The La Cañada Building in Los Gatos (1891 to 1905), on the corner of Main
//! Street and North Santa Cruz Avenue: two floors of red brick over shops,
//! trimmed in cream, with a round bay under a tall ribbed witch's hat of a
//! roof on the corner. The lodge hall at its north end has arched windows
//! under a low gable, and two more old fronts follow it up the avenue.
//!
//! Sources: the outlines are Santa Clara County's as the map has them,
//! simplified to half a meter, checked against OpenStreetMap's (ways
//! 206147386, 206147385, 206147387 and 206147390; © OpenStreetMap
//! contributors, ODbL). The bays and storeys are as the National Register
//! of Historic Places form for the Los Gatos Historic Commercial District
//! describes them. The heights are from the USGS lidar survey of 2020 (public
//! domain); the shapes on the fronts and the colors are by eye from
//! photographs on Wikimedia Commons (category "La Cañada Building"), for
//! shape and color only.

use super::first_street::{glass, plan, spot, Front, ROOF};
use super::kit::{circle, dir, rect, Finish, Kit, Room, Shapes};
use super::{Landmark, Replace};

pub const LA_CANADA: Landmark = Landmark {
    name: "La Cañada Building",
    // The middle of the round bay.
    at: (37.222698, -121.983994),
    replaces: &[
        Replace::Named("La Cañada"),
        Replace::Containing(37.223263, -121.983875),
        Replace::Containing(37.223324, -121.983865),
    ],
    bounds: [[-26.0, -2.5, -78.0], [30.0, 17.0, 4.0]],
    build,
};

const BRICK: Finish = Finish::Brick(0x8F3F32);
/// The corbels under the parapet, in their own shade.
const CORBEL: Finish = Finish::Ink {
    rgb: 0x53201A,
    under: 0x8F3F32,
    rough: 0.85,
    metal: 0.0,
};
const CREAM: Finish = Finish::Paint(0xEAE6DA, 0.85, 0.0);
/// The lintels, the panels on the piers and the shop fronts.
const BEIGE: Finish = Finish::Paint(0xBDB396, 0.85, 0.0);
/// The ribbed metal of the pointed roof and its seams.
const HAT: Finish = Finish::Paint(0xA59B84, 0.6, 0.1);
const SEAM: Finish = Finish::Paint(0x7C735E, 0.6, 0.1);
const LETTERS: Finish = Finish::Paint(0x7A5228, 0.6, 0.2);
const CANVAS: Finish = Finish::Paint(0x1E1F24, 0.9, 0.0);
const WHITE: Finish = Finish::Paint(0xF2F0EA, 0.6, 0.0);
const GREEN: Finish = Finish::Paint(0x27402F, 0.7, 0.0);
/// The glass of the shops and of the rooms over them.
const SHOPS: Finish = glass(Room::Shop, 3.4, SILL as f32);
const ROOMS: Finish = glass(Room::Office, 3.4, SILL as f32);
/// The next two fronts up the avenue.
const RUSSET: Finish = Finish::Stucco(0x98503E);
const IRON: Finish = Finish::Paint(0x2A2626, 0.6, 0.4);
const TILE: Finish = Finish::Tile(0xA5533B);
const UMBER: Finish = Finish::Paint(0x5C4238, 0.9, 0.0);
const PLUM: Finish = Finish::Stucco(0x743B56);
const LIME: Finish = Finish::Paint(0x86A23C, 0.8, 0.0);

/// The bearing of North Santa Cruz Avenue away from Main Street, and those
/// the fronts on the avenue and on Main Street face.
pub(super) const UP: f64 = 21.2;
pub(super) const EAST: f64 = UP + 90.0;
pub(super) const SOUTH: f64 = UP + 180.0;
/// How far out of the bay's middle the front on the avenue stands, and the
/// one on Main Street.
const AVENUE: f64 = 0.9;
const MAIN: f64 = -1.0;
/// How far back from them the two floors go.
const BACK: f64 = -19.9;
/// Where the lodge hall starts and ends, and the ends of its neighbours.
const LODGE: [f64; 2] = [46.5, 58.0];
const SECOND: f64 = 65.4;
const THIRD: f64 = 72.8;
/// The top of the shops, the sills upstairs, the foot of the parapet and
/// its top, and the top of the piers.
const SHOP: f64 = 3.9;
const SILL: f64 = 5.15;
const WALL: f64 = 8.65;
const TOP: f64 = 9.6;

fn build(kit: &mut Kit) {
    let front = Front {
        foot: spot(UP, [0.0, AVENUE]),
        facing: EAST,
    };
    let side = Front {
        foot: spot(UP, [MAIN, 0.0]),
        facing: SOUTH,
    };
    kit.solid(&plan(UP, &GROUND));
    for (outline, wall, top) in [
        (&CORNER[..], WALL, TOP),
        (&block([29.4, 36.5], [-28.9, BACK])[..], 8.0, 8.8),
        (&block([MAIN, 29.4], [-24.9, BACK])[..], 4.4, 4.9),
        (&block([36.5, 57.5], [-26.0, BACK])[..], 4.4, 4.9),
    ] {
        let outline = plan(UP, outline);
        kit.body.extrude(&outline, 0.0, wall, BRICK, ROOF);
        kit.body.extrude(&outline, wall, top, CREAM, ROOF);
    }
    avenue(&mut kit.fine, &front);
    main_street(&mut kit.fine, &side);
    lodge(kit, &front);
    bay(kit);
    neighbours(kit, &front);
}

/// The corners of a block between spans along the avenue and out toward it.
pub(super) fn block([u0, u1]: [f64; 2], [v0, v1]: [f64; 2]) -> [[f64; 2]; 4] {
    [[u0, v0], [u1, v0], [u1, v1], [u0, v1]]
}

/// The cream courses over the shops and at the sills, and the brick corbels
/// under the parapet, along a front.
fn courses(f: &mut Shapes, front: &Front, span: [f64; 2]) {
    front.block(f, span, [SHOP, 4.3], 0.22, CREAM);
    front.block(f, span, [4.75, 4.95], 0.12, CREAM);
    front.block(f, span, [WALL - 0.75, WALL - 0.6], 0.08, BRICK);
    front.beat(
        f,
        span,
        [WALL - 0.55, WALL - 0.15],
        0.0,
        [0.45, 0.17],
        CORBEL,
    );
    front.block(f, span, [WALL - 0.15, WALL], 0.14, BRICK);
}

/// A cream pier from `from` m up to over the parapet, with a panel in it.
fn pier(f: &mut Shapes, front: &Front, u: f64, from: f64) {
    front.block(f, [u - 0.38, u + 0.38], [from, TOP + 0.35], 0.26, CREAM);
    let panel = [[-0.2, 8.7], [0.2, 8.7], [0.2, 9.3], [-0.2, 9.3]];
    f.pane(&panel, front.on(u, 0.0, 0.28), front.facing, BEIGE);
}

/// A sash upstairs under a lintel that turns down at its ends.
fn sash(f: &mut Shapes, front: &Front, u: f64, trim: Finish) {
    front.window(f, u, SILL, [0.95, 2.15], 0.12, [CREAM, ROOMS]);
    front.block(f, [u - 0.78, u + 0.78], [7.42, 7.72], 0.08, trim);
    let ears = [-0.67, 0.67].map(|e| [[e, 7.2], [e, 7.45]]);
    f.strokes(front.on(u, 0.0, 0.08), front.facing, &ears, 0.22, trim);
}

/// The front on the avenue up to the lodge hall.
fn avenue(f: &mut Shapes, front: &Front) {
    courses(f, front, [1.3, LODGE[0]]);
    for u in [1.75, 9.7, 11.3, 19.3, 46.1] {
        pier(f, front, u, 0.0);
    }
    for u in [
        3.2, 5.4, 7.6, 10.5, 12.8, 14.3, 16.4, 17.9, 21.6, 25.4, 27.2, 32.8, 38.4, 40.2, 44.0,
    ] {
        sash(f, front, u, BEIGE);
    }
    for span in [[2.2, 9.3], [11.7, 18.9], [19.7, 28.2], [28.8, 37.0]] {
        front.shops(f, span, 3.6, 3.6, [BEIGE, SHOPS]);
    }
    front.shops(f, [37.6, 45.7], 3.6, 2.7, [GREEN, SHOPS]);
    for u in [28.5, 37.3] {
        front.block(f, [u - 0.3, u + 0.3], [0.0, SHOP], 0.26, CREAM);
    }
    // The stairs to the rooms over the shops, between the double piers.
    front.window(f, 10.5, 0.1, [0.8, 2.9], 0.4, [CREAM, ROOMS]);
    for (span, name) in [
        ([11.8, 18.8], "TOYS"),
        ([19.8, 28.1], "PIZZA"),
        ([28.9, 36.9], "SHOES"),
    ] {
        front.awning(f, span, SHOP - 0.05, 1.35, CANVAS);
        let u = (span[0] + span[1]) / 2.0;
        f.letters(front.on(u, 2.84, 1.37), EAST, name, 0.24, WHITE);
    }
    let sign = front.on(41.6, 3.05, 0.35);
    f.sign(sign, EAST, [4.2, 0.65, 0.12], "BOOKS", 0.36, [GREEN, WHITE]);
}

/// The side on Main Street, blank but for a few windows below the courses.
fn main_street(f: &mut Shapes, side: &Front) {
    courses(f, side, [BACK, -1.0]);
    for v in [BACK + 0.4, -11.5, -2.5] {
        pier(f, side, v, 6.6);
    }
    side.block(f, [BACK, BACK + 0.8], [0.0, TOP], 0.12, CREAM);
    side.block(f, [-1.5, -0.7], [0.0, TOP], 0.12, CREAM);
    for v in [-17.8, -16.3, -14.5, -13.0, -10.3, -7.3, -5.8, -3.8] {
        sash(f, side, v, CREAM);
    }
    // Under the courses, a wide arched window and two small ones.
    side.window(f, -15.6, 0.7, [2.7, 2.3], 0.5, [CREAM, SHOPS]);
    side.block(f, [-17.2, -14.0], [3.05, 3.35], 0.08, CREAM);
    for v in [-12.9, -10.3] {
        side.window(f, v, 2.5, [0.85, 0.95], 0.12, [CREAM, SHOPS]);
    }
}

/// The lodge hall's front: arched windows between piers under a low gable.
fn lodge(kit: &mut Kit, front: &Front) {
    let [from, to] = LODGE;
    let middle = (from + to) / 2.0;
    let half = (to - from) / 2.0;
    let hall = plan(UP, &block(LODGE, [-17.5, AVENUE]));
    kit.body.extrude(&hall, 0.0, 9.6, BRICK, ROOF);
    let roof = spot(UP, [middle, (AVENUE - 17.5) / 2.0]);
    let size = [AVENUE + 17.4, 2.0 * half - 0.1];
    kit.body
        .roof(roof, size, EAST, [9.6, 12.0], false, [ROOF, BRICK]);
    let gable = [
        [-half, 9.7],
        [half, 9.7],
        [half, 10.7],
        [0.0, 12.4],
        [-half, 10.7],
    ];
    kit.body
        .upright(&gable, front.on(middle, 0.0, 0.05), EAST, 0.4, CREAM);
    let f = &mut kit.fine;
    let crest = [[-1.9, 10.75], [1.9, 10.75], [0.0, 11.8]];
    f.pane(&crest, front.on(middle, 0.0, 0.27), EAST, BEIGE);
    front.block(f, [from, to], [SHOP, 4.3], 0.22, CREAM);
    front.block(f, [from, to], [4.75, 4.95], 0.12, CREAM);
    front.block(f, [from, to], [9.6, 10.1], 0.35, CREAM);
    front.beat(f, [from, to], [9.0, 9.45], 0.0, [0.45, 0.17], CORBEL);
    for k in 0..5 {
        let u = from + 0.4 + f64::from(k) * (to - from - 0.8) / 4.0;
        front.block(f, [u - 0.3, u + 0.3], [4.95, 9.6], 0.2, CREAM);
        if k < 4 {
            let u = u + (to - from - 0.8) / 8.0;
            front.window(f, u, SILL, [1.15, 2.9], 0.57, [CREAM, ROOMS]);
        }
    }
    for u in [from + 0.4, middle, to - 0.4] {
        front.block(f, [u - 0.35, u + 0.35], [0.0, SHOP], 0.26, CREAM);
    }
    front.shops(f, [from + 0.8, middle - 0.4], 3.6, 2.5, [CREAM, SHOPS]);
    front.shops(f, [middle + 0.4, to - 0.8], 3.6, 2.5, [CREAM, SHOPS]);
    front.awning(f, [from + 0.9, middle - 0.5], SHOP - 0.05, 1.35, CANVAS);
    let sign = front.on(middle + 2.7, 3.05, 0.35);
    f.sign(
        sign,
        EAST,
        [4.0, 0.6, 0.12],
        "JEWELER",
        0.34,
        [WHITE, CANVAS],
    );
}

/// The round bay on the corner: a glazed shop front, a cream drum with the
/// building's name round it, and the pointed roof with its finial.
fn bay(kit: &mut Kit) {
    const MIDDLE: [f64; 2] = [0.0, 0.0];
    const DRUM: f64 = 1.55;
    /// The way out of the corner, between the two streets.
    const OUT: f64 = EAST + 45.0;
    let b = &mut kit.body;
    let foot = circle(MIDDLE, 1.45, 8);
    b.extrude(&foot, 0.0, 0.6, CREAM, CREAM);
    b.extrude(&circle(MIDDLE, 1.36, 8), 0.6, SHOP, SHOPS, SHOPS);
    let drum = [
        [1.75, SHOP],
        [1.75, 4.2],
        [1.42, 4.3],
        [DRUM, 4.5],
        [DRUM, 5.05],
        [1.65, 5.1],
        [DRUM, 5.2],
        [DRUM, 7.7],
        [1.65, 7.8],
        [DRUM, 7.9],
        [DRUM, 8.95],
        [1.8, 9.2],
        [1.95, 9.35],
        [1.95, 9.6],
        [1.6, 9.75],
    ];
    b.turned(MIDDLE, &drum, 16, OUT, CREAM);
    b.turned(
        MIDDLE,
        &[[1.75, 9.65], [1.45, 10.0], [0.1, 14.5]],
        16,
        OUT,
        HAT,
    );
    kit.signature.turned(
        MIDDLE,
        &[
            [0.1, 14.4],
            [0.2, 14.6],
            [0.09, 14.8],
            [0.05, 15.2],
            [0.14, 15.35],
            [0.05, 15.5],
            [0.03, 16.3],
        ],
        6,
        OUT,
        HAT,
    );

    let f = &mut kit.fine;
    for [x, z] in circle(MIDDLE, 1.42, 8) {
        f.bar([x, 0.4, z], [x, SHOP, z], 0.14, CREAM);
    }
    f.extrude(&circle(MIDDLE, 1.44, 8), 2.8, 2.95, CREAM, CREAM);
    for k in 0..16 {
        let turn = dir(OUT + 22.5 * f64::from(k));
        let (low, high) = (turn * 1.46, turn * 0.12);
        f.bar([low.x, 10.02, low.y], [high.x, 14.45, high.y], 0.07, SEAM);
    }
    let on = |turn: f64, radius: f64| Front {
        foot: (dir(OUT + turn) * radius).to_array(),
        facing: OUT + turn,
    };
    for turn in [-61.5, -20.5, 20.5, 61.5] {
        on(turn, DRUM).window(f, 0.0, 5.3, [0.72, 2.0], 0.15, [WHITE, ROOMS]);
    }
    for k in -5..=5 {
        let turn = 20.0 * f64::from(k);
        let bracket = rect((dir(OUT + turn) * DRUM).to_array(), [0.4, 0.14], OUT + turn);
        f.extrude(&bracket, 7.95, 9.1, BEIGE, BEIGE);
        let panel = [[-0.14, 8.2], [0.14, 8.2], [0.14, 8.65], [-0.14, 8.65]];
        let between = on(turn + 10.0, DRUM);
        f.pane(&panel, between.on(0.0, 0.0, 0.02), between.facing, BEIGE);
    }
    // One letter at a time round the drum, from its left as one reads.
    let name = "LA CANADA BLDG";
    for (k, c) in name.chars().enumerate() {
        let turn = (name.len() as f64 / 2.0 - 0.5 - k as f64) * 10.8;
        let face = on(turn, DRUM + 0.05);
        let [x, y, z] = face.on(0.0, 4.55, 0.0);
        f.weighted_letters([x, y, z], face.facing, &c.to_string(), 0.38, 0.16, LETTERS);
        if k == 5 {
            let tilde = [[[-0.1, 0.45], [0.1, 0.49]]];
            f.strokes([x, y, z], face.facing, &tilde, 0.06, LETTERS);
        }
    }
}

/// The two fronts north of the lodge hall: russet plaster under a tiled pent
/// roof, and a low plum one with a green shop front.
fn neighbours(kit: &mut Kit, front: &Front) {
    let [from, to] = [LODGE[1], SECOND];
    for (u, back, top, walls) in [
        ([from, to], -22.6, 8.3, RUSSET),
        ([to, THIRD], -21.5, 5.9, PLUM),
    ] {
        let outline = plan(UP, &block(u, [back, AVENUE]));
        kit.solid(&outline);
        kit.body.extrude(&outline, 0.0, top, walls, ROOF);
    }
    let pent = plan(UP, &block([from, to], [AVENUE - 0.6, AVENUE + 0.7]));
    kit.body.slab(&pent, [7.8, 8.8], EAST + 180.0, 0.15, TILE);

    let f = &mut kit.fine;
    // Three tall arched windows over an iron balcony.
    for u in [-1.8, 0.0, 1.8] {
        let u = (from + to) / 2.0 + u;
        front.window(f, u, 4.6, [1.05, 2.4], 0.52, [IRON, ROOMS]);
    }
    let rail = [from + 0.8, to - 0.8];
    front.block(f, rail, [4.35, 4.45], 0.6, IRON);
    front.block(f, rail, [5.2, 5.28], 0.6, IRON);
    front.beat(f, rail, [4.4, 5.25], 0.56, [0.3, 0.06], IRON);
    front.shops(f, [from + 0.4, to - 0.4], 3.4, 2.3, [UMBER, SHOPS]);
    front.awning(f, [from + 0.2, to - 0.2], 3.9, 1.3, UMBER);
    let middle = (from + to) / 2.0;
    f.letters(front.on(middle, 2.93, 1.32), EAST, "COFFEE", 0.24, WHITE);

    front.shops(f, [to + 0.4, THIRD - 0.4], 3.3, 2.3, [LIME, SHOPS]);
    front.block(f, [to, THIRD], [3.3, 4.1], 0.25, LIME);
    f.letters(
        front.on((to + THIRD) / 2.0, 3.5, 0.27),
        EAST,
        "TAQUERIA",
        0.4,
        WHITE,
    );
    front.block(f, [to, THIRD], [5.6, 6.3], 0.3, PLUM);
    front.beat(f, [to, THIRD], [4.4, 5.3], 0.0, [0.62, 0.3], LIME);
}

// Outlines as corners along the avenue from the bay's middle and out toward
// it.

/// The ground floors of the corner building and the lodge hall.
const GROUND: [[f64; 2]; 10] = [
    [MAIN, -0.1],
    [0.1, AVENUE],
    [LODGE[1], AVENUE],
    [LODGE[1], -23.4],
    [54.8, -25.7],
    [50.2, -28.9],
    [29.4, -28.9],
    [29.4, -23.0],
    [17.9, -23.0],
    [MAIN, -24.9],
];
/// The two floors on the corner, cut off behind the round bay.
const CORNER: [[f64; 2]; 5] = [
    [MAIN, -0.1],
    [0.1, AVENUE],
    [LODGE[0], AVENUE],
    [LODGE[0], BACK],
    [MAIN, BACK],
];
