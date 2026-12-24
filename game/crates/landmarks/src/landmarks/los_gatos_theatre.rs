//! The Los Gatos Theatre on North Santa Cruz Avenue: a pale streamlined
//! front stepped up to the middle over a wedge of a marquee between navy
//! fins, with an upright sign standing out from it that is seen all along
//! the avenue, and the low shops either side of it.
//!
//! Sources: the outlines are Santa Clara County's as the map has them,
//! checked against OpenStreetMap's (ways 206147384, 206147388, 206147389,
//! 206165664, 206165665 and 752015223; © OpenStreetMap contributors, ODbL).
//! The heights are from the USGS lidar survey of 2020 (public domain). The
//! shapes on the fronts and the colors are by eye from photographs on
//! Wikimedia Commons ("Los Gatos theater" and "Another view of Santa Cruz
//! Ave Los Gatos"), for shape and color only; the shops farther south that
//! they do not show are drawn plainly.

use super::first_street::{glass, plan, spot, Front, ROOF};
use super::kit::{bearing, dir, rect, Finish, Kit, Room, Shapes};
use super::la_canada::{block, EAST, SOUTH, UP};
use super::{Landmark, Replace};

pub const THEATRE: Landmark = Landmark {
    name: "Los Gatos Theatre",
    at: (37.223832, -121.983454),
    replaces: &[Replace::Named("Los Gatos Theatre")],
    bounds: [[-44.0, -2.5, -24.5], [8.0, 14.0, 10.5]],
    build: theatre,
};
pub const SHOPS_NORTH: Landmark = Landmark {
    name: "Los Gatos Theatre, the shops north of it",
    at: (37.224034, -121.983356),
    replaces: &[Replace::Containing(37.224131, -121.98351)],
    bounds: [[-24.0, -2.5, -26.5], [11.0, 7.0, 18.5]],
    build: shops_north,
};
pub const SHOPS_SOUTH: Landmark = Landmark {
    name: "Los Gatos Theatre, the shops south of it",
    at: (37.22354, -121.983597),
    replaces: &[
        Replace::Containing(37.223463, -121.983887),
        Replace::Containing(37.223656, -121.983668),
    ],
    bounds: [[-51.0, -2.5, -35.5], [14.0, 7.5, 28.0]],
    build: shops_south,
};

/// The theatre's plaster, its marquee's cream and navy, and the metal of
/// its sign.
const PALE: Finish = Finish::Stucco(0xDDDBD6);
const CREAM: Finish = Finish::Paint(0xDCD6B8, 0.6, 0.0);
const RAY: Finish = Finish::Paint(0xC9C29E, 0.6, 0.0);
const NAVY: Finish = Finish::Paint(0x18264A, 0.8, 0.0);
const SILVER: Finish = Finish::Paint(0xB9BCBE, 0.35, 0.6);
const CASE: Finish = Finish::Paint(0x9A988C, 0.5, 0.3);
const WHITE: Finish = Finish::Paint(0xF1F0EC, 0.6, 0.0);
const TILES: Finish = Finish::Paint(0x20222E, 0.35, 0.0);
const POSTER: Finish = Finish::Paint(0x35405A, 0.7, 0.0);
const GROOVE: Finish = Finish::Ink {
    rgb: 0xB5B2AB,
    under: 0xDDDBD6,
    rough: 0.9,
    metal: 0.0,
};
const LOBBY: Finish = glass(Room::Lobby, 3.4, 4.0);
const STORES: Finish = glass(Room::Shop, 3.4, 4.0);
const LOUNGE: Finish = glass(Room::Dining, 3.4, 5.2);
/// The low shops either side.
const TAN: Finish = Finish::Stucco(0xBFA98C);
const SAND: Finish = Finish::Paint(0xCDBB9F, 0.85, 0.0);
const CLAY: Finish = Finish::Tile(0xA5533B);
const BUFF: Finish = Finish::Stucco(0xE3DAC4);
const CHALK: Finish = Finish::Stucco(0xEDEBE6);
const MAROON: Finish = Finish::Paint(0x5A2226, 0.7, 0.0);
const RED_BRICK: Finish = Finish::Brick(0x7E3430);
const FRAME: Finish = Finish::Paint(0x3A3632, 0.6, 0.1);
const GREEN: Finish = Finish::Paint(0x1E5A3C, 0.85, 0.0);
const BLACK: Finish = Finish::Paint(0x1E1F24, 0.9, 0.0);

/// How far out of each landmark's point the fronts stand.
const LINE: f64 = 2.0;
/// The theatre's sides, along the avenue from its point.
const SIDES: [f64; 2] = [-7.9, 7.75];
/// The recess before its doors: from where to where, and how deep.
const RECESS: [f64; 2] = [-3.5, 3.3];
const DOORS: f64 = LINE - 3.0;

/// The front along the avenue, seen from it.
fn avenue() -> Front {
    Front {
        foot: spot(UP, [0.0, LINE]),
        facing: EAST,
    }
}

fn theatre(kit: &mut Kit) {
    let [from, to] = SIDES;
    let ground = [
        [from, LINE],
        [RECESS[0], LINE],
        [RECESS[0], DOORS],
        [RECESS[1], DOORS],
        [RECESS[1], LINE],
        [to, LINE],
        [to, -40.1],
        [-13.3, -40.1],
        [-13.3, -29.9],
        [from, -29.9],
    ];
    let house = [
        [from, LINE],
        [to, LINE],
        [to, -40.1],
        [-13.3, -40.1],
        [-13.3, -29.9],
        [from, -29.9],
    ];
    let ground = plan(UP, &ground);
    kit.solid(&ground);
    let b = &mut kit.body;
    b.extrude(&ground, 0.0, 3.6, PALE, PALE);
    b.extrude(&plan(UP, &house), 3.6, 7.9, PALE, ROOF);
    // The roof over the house, high along its middle.
    let middle = spot(UP, [(from + to) / 2.0, -19.05]);
    b.roof(
        middle,
        [42.0, to - from - 0.1],
        EAST,
        [7.9, 9.7],
        false,
        [ROOF, PALE],
    );
    let front = avenue();
    top(kit, &front);
    entrance(&mut kit.fine, &front);
    marquee(kit);
    blade(kit);
}

/// Over the marquee: a band of windows under a heavy lintel, and the front
/// stepping up to a pylon in its middle.
fn top(kit: &mut Kit, front: &Front) {
    let [from, to] = SIDES;
    let b = &mut kit.body;
    for (span, out, rise) in [
        ([from, to], 0.05, 8.5),
        ([-4.4, 4.4], 0.2, 9.0),
        ([-2.5, 2.5], 0.35, 9.8),
        ([-1.6, 1.6], 0.5, 10.4),
        ([-0.8, 0.8], 0.65, 11.0),
    ] {
        front.block(b, span, [7.75, rise], out, PALE);
    }
    front.block(b, [-4.4, 4.4], [7.2, 7.75], 0.75, PALE);
    front.block(b, [-1.6, 1.6], [6.95, 7.2], 0.85, PALE);
    // Rounded ends to the wings and to the taller part between them.
    for (u, rise) in [
        (from + 0.3, 8.95),
        (-4.4, 9.5),
        (4.4, 9.5),
        (to - 0.3, 8.95),
    ] {
        for (half, top) in [(0.32, rise - 0.12), (0.16, rise)] {
            front.block(b, [u - half, u + half], [rise - 1.7, top], 0.4, PALE);
        }
    }

    let f = &mut kit.fine;
    let sheet = [[-3.4, 5.35], [3.4, 5.35], [3.4, 7.1], [-3.4, 7.1]];
    f.pane(&sheet, front.on(0.0, 0.0, 0.03), EAST, LOUNGE);
    let mut bars = vec![[[-3.4, 5.4], [3.4, 5.4]], [[-3.4, 7.05], [3.4, 7.05]]];
    bars.extend((0..=6).map(|k| {
        let u = -3.4 + 6.8 * f64::from(k) / 6.0;
        [[u, 5.4], [u, 7.05]]
    }));
    f.strokes(front.on(0.0, 0.0, 0.06), EAST, &bars, 0.14, WHITE);
    let grooves = [[from + 0.8, -4.9], [4.9, to - 0.8]];
    for y in [6.3, 6.55, 7.6, 7.85] {
        let lines = grooves.map(|[u0, u1]| [[u0, y], [u1, y]]);
        f.strokes(front.on(0.0, 0.0, 0.08), EAST, &lines, 0.07, GROOVE);
    }
}

/// Round columns on a base of dark tile, a shop at each side, and the
/// doors and posters at the back of the recess between them.
fn entrance(f: &mut Shapes, front: &Front) {
    let [from, to] = SIDES;
    for u in [from + 0.4, RECESS[0], RECESS[1], to - 0.4] {
        let at = spot(UP, [u, LINE - 0.1]);
        f.cylinder(at, 0.42, 0.0, 1.0, TILES, TILES);
        f.cylinder(at, 0.38, 1.0, 3.6, PALE, PALE);
    }
    for span in [[from + 0.8, RECESS[0] - 0.4], [RECESS[1] + 0.4, to - 0.8]] {
        front.shops(f, span, 3.1, 3.4, [WHITE, STORES]);
    }
    let back = Front {
        foot: spot(UP, [0.0, DOORS]),
        facing: EAST,
    };
    back.block(f, RECESS, [0.0, 0.9], 0.05, TILES);
    for u in [-1.0, 1.0] {
        let sill = back.on(u, 0.0, 0.14);
        f.doors(sill, EAST, [1.7, 2.4], [SILVER, LOBBY]);
    }
    for u in [-2.7, 2.6] {
        let sheet = [[-0.45, 1.1], [0.45, 1.1], [0.45, 2.6], [-0.45, 2.6]];
        f.pane(&sheet, back.on(u, 0.0, 0.03), EAST, POSTER);
        let edge = [
            [[-0.45, 1.1], [-0.45, 2.6]],
            [[0.45, 1.1], [0.45, 2.6]],
            [[-0.45, 1.1], [0.45, 1.1]],
            [[-0.45, 2.6], [0.45, 2.6]],
        ];
        f.strokes(back.on(u, 0.0, 0.05), EAST, &edge, 0.09, SILVER);
    }
}

/// The marquee: a wedge with white boards on its two slanting sides, which
/// face up and down the avenue, and the name under a sunburst across its
/// front between navy fins.
fn marquee(kit: &mut Kit) {
    const FOOT: f64 = 3.45;
    const TOP: f64 = 5.0;
    let [from, to] = SIDES;
    let corners = [
        [from + 0.1, LINE],
        [-3.7, LINE + 2.3],
        [3.7, LINE + 2.3],
        [to - 0.1, LINE],
    ];
    let wedge = plan(UP, &corners);
    kit.body.extrude(&wedge, FOOT, TOP, CREAM, CREAM);
    let f = &mut kit.fine;
    // A face of the wedge from one corner to the next, going north.
    let face = |k: usize| {
        let [a, b] = [wedge[k], wedge[k + 1]];
        Front {
            foot: [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0],
            facing: bearing(a, b) + 90.0,
        }
    };
    for (k, lines) in [
        (0, ["NOW PLAYING", "MATINEE TODAY"]),
        (2, ["NOW PLAYING", "MATINEE TODAY"]),
    ] {
        let board = face(k);
        board.block(f, [-2.1, 2.1], [FOOT + 0.1, TOP + 0.1], 0.06, SILVER);
        board.block(f, [-2.0, 2.0], [FOOT + 0.2, TOP], 0.1, WHITE);
        for (text, y) in lines.into_iter().zip([4.35, 3.85]) {
            let at = board.on(0.0, y, 0.12);
            f.weighted_letters(at, board.facing, text, 0.34, 0.15, BLACK);
        }
    }
    let name = face(1);
    for y in [FOOT + 0.1, FOOT + 0.22, FOOT + 0.34] {
        name.block(f, [-3.6, 3.6], [y, y + 0.06], 0.07, SILVER);
    }
    // The sunburst, seven rays round a half circle standing over the edge.
    let ray = |k: u32, r: f64| {
        let (sin, cos) = (std::f64::consts::PI * f64::from(k) / 7.0).sin_cos();
        [-r * cos, 4.35 + r * sin]
    };
    for k in 0..7 {
        let wedge = [[0.0, 4.35], ray(k, 1.55), ray(k + 1, 1.55)];
        let finish = if k % 2 == 0 { RAY } else { CREAM };
        f.upright(&wedge, name.on(0.0, 0.0, 0.05), name.facing, 0.12, finish);
    }
    let at = name.on(0.0, 4.15, 0.14);
    f.weighted_letters(at, name.facing, "LOS GATOS", 0.62, 0.2, NAVY);
    let at = name.on(0.0, 3.5, 0.16);
    f.weighted_letters(at, name.facing, "THEATRE", 0.3, 0.17, NAVY);
    for &[x, z] in &wedge[1..3] {
        let fin = rect([x, z], [0.55, 0.55], UP);
        f.extrude(&fin, FOOT - 0.3, TOP + 0.55, NAVY, NAVY);
        for turn in [-20.0, 20.0] {
            let out = dir(EAST + turn) * 0.3;
            let (x, z) = (x + out.x, z + out.y);
            f.bar([x, FOOT - 0.35, z], [x, TOP + 0.6, z], 0.09, SILVER);
        }
    }
}

/// The upright sign, end on to the avenue: GATOS down each face of a cream
/// panel in a grey case that is rounded off at the top toward the wall,
/// held off the pylon by brackets.
fn blade(kit: &mut Kit) {
    const FOOT: f64 = 6.6;
    /// From where to where it stands out from the point.
    const OUT: [f64; 2] = [LINE + 1.15, LINE + 2.55];
    let s = &mut kit.signature;
    let case = |by: f64| {
        let [near, far] = [OUT[0] + by, OUT[1] - by];
        [
            [near, FOOT + by],
            [far, FOOT + by],
            [far, 12.7 - by],
            [far - 0.25, 12.7 - by],
            [near + 0.55, 12.35 - by],
            [near + 0.18, 11.8 - by],
            [near, 11.0 - by],
        ]
    };
    let [x, z] = spot(UP, [0.0, 0.0]);
    s.upright(&case(0.0), [x, 0.0, z], SOUTH, 0.42, CASE);
    s.upright(&case(0.13), [x, 0.0, z], SOUTH, 0.5, CREAM);
    let middle = (OUT[0] + OUT[1]) / 2.0;
    for (facing, turn) in [(SOUTH, 1.0), (UP, -1.0)] {
        let out = dir(facing) * 0.27;
        for (k, c) in ["G", "A", "T", "O", "S"].into_iter().enumerate() {
            let y = 10.75 - 0.88 * k as f64;
            let [x, z] = spot(UP, [0.0, middle]);
            let at = [x + out.x, y, z + out.y];
            s.weighted_letters(at, facing, c, 0.72, 0.28, NAVY);
            let line = [[
                [turn * (OUT[0] + 0.1), y - 0.1],
                [turn * (OUT[1] - 0.1), y - 0.1],
            ]];
            let at = [out.x, 0.0, out.y];
            s.strokes(at, facing, &line, 0.06, SILVER);
        }
    }
    let [x, z] = spot(UP, [0.0, OUT[1] - 0.12]);
    s.turned(
        [x, z],
        &[[0.05, 12.6], [0.05, 12.95], [0.14, 13.05], [0.05, 13.2]],
        6,
        EAST,
        SILVER,
    );
    for y in [7.3, 8.4, 9.5, 10.6] {
        let [x0, z0] = spot(UP, [0.0, LINE + 0.4]);
        let [x1, z1] = spot(UP, [0.0, OUT[0] + 0.1]);
        s.bar([x0, y, z0], [x1, y, z1], 0.14, CASE);
    }
}

/// One of the low shops: its span along the avenue, its plaster, its
/// awning, and the word over its door.
pub(super) type Shop = ([f64; 2], Finish, Option<Finish>, &'static str);

/// The shop fronts of a low block and what is written over them.
pub(super) fn low_shops(f: &mut Shapes, front: &Front, shops: &[Shop], sign: f64) {
    for &([u0, u1], frame, awning, name) in shops {
        front.shops(f, [u0 + 0.35, u1 - 0.35], 3.1, 2.4, [frame, STORES]);
        let middle = (u0 + u1) / 2.0;
        if let Some(cloth) = awning {
            front.awning(f, [u0 + 0.5, u1 - 0.5], 3.35, 1.2, cloth);
        }
        let ink = if matches!(frame, MAROON) {
            CREAM
        } else {
            BLACK
        };
        let at = front.on(middle, sign, 0.05);
        f.weighted_letters(at, front.facing, name, 0.36, 0.15, ink);
    }
}

/// The six shops north of the theatre: tan plaster between piers with
/// little lantern tops, under a coping of clay tile.
fn shops_north(kit: &mut Kit) {
    let (from, to) = (-16.6, 16.6);
    let outline = plan(
        UP,
        &[
            [from, LINE],
            [to, LINE],
            [to, -24.5],
            [7.1, -24.5],
            [7.1, -17.0],
            [from, -17.0],
        ],
    );
    kit.solid(&outline);
    kit.body.extrude(&outline, 0.0, 4.9, TAN, ROOF);
    let front = avenue();
    let b = &mut kit.body;
    front.block(b, [from, to], [4.7, 5.3], 0.1, TAN);
    let coping = plan(UP, &block([from, to], [LINE - 0.45, LINE + 0.35]));
    b.slab(&coping, [5.2, 5.65], EAST + 180.0, 0.14, CLAY);
    let f = &mut kit.fine;
    let step = (to - from) / 6.0;
    for k in 0..=6 {
        let u = (from + step * f64::from(k)).clamp(from + 0.3, to - 0.3);
        front.block(f, [u - 0.28, u + 0.28], [0.0, 5.8], 0.22, SAND);
        front.block(f, [u - 0.36, u + 0.36], [5.8, 5.95], 0.3, SAND);
        let [x, z] = spot(UP, [u, LINE]);
        f.cone([x, z], 0.3, 5.95, 0.45, 4, SAND);
    }
    let bay = |k: f64| [from + step * k, from + step * (k + 1.0)];
    low_shops(
        f,
        &front,
        &[
            (bay(0.0), SAND, Some(GREEN), "COFFEE SHOP"),
            (bay(1.0), FRAME, None, "RISTORANTE"),
            (bay(2.0), FRAME, None, "PASTA"),
            (bay(3.0), SAND, Some(BLACK), "OPTICIAN"),
            (bay(4.0), FRAME, None, "BICYCLES"),
            (bay(5.0), SAND, Some(GREEN), "PIZZA"),
        ],
        3.75,
    );
}

/// The shops between the theatre and the old fronts by Main Street: a white
/// box with tall panes, and a row of narrow plaster fronts, the last with
/// dark red woodwork on a brick base.
fn shops_south(kit: &mut Kit) {
    const TALL: [f64; 2] = [-26.8, -7.2];
    let front = avenue();
    let box_plan = plan(UP, &block(TALL, [-42.0, LINE]));
    kit.solid(&box_plan);
    kit.body.extrude(&box_plan, 0.0, 6.7, CHALK, ROOF);
    let f = &mut kit.fine;
    for k in 0..3 {
        let u = TALL[0] + 0.8 + 6.1 * f64::from(k);
        let door = if k == 1 { 3.0 } else { 9.0 };
        front.shops(f, [u, u + 5.8], 4.6, door, [WHITE, STORES]);
    }
    front.block(f, TALL, [6.45, 6.75], 0.15, WHITE);

    const ENDS: [f64; 2] = [-7.2, 26.8];
    let step = (ENDS[1] - ENDS[0]) / 6.0;
    let bay = |k: f64| [ENDS[0] + step * k, ENDS[0] + step * (k + 1.0)];
    for (k, (walls, top)) in [
        (BUFF, 5.4),
        (CHALK, 5.7),
        (TAN, 5.3),
        (BUFF, 5.6),
        (CHALK, 5.3),
        (TAN, 5.5),
    ]
    .into_iter()
    .enumerate()
    {
        let outline = plan(UP, &block(bay(k as f64), [-23.0, LINE]));
        kit.solid(&outline);
        kit.body.extrude(&outline, 0.0, 4.3, walls, ROOF);
        front.block(&mut kit.body, bay(k as f64), [4.2, top], 0.05, walls);
        front.block(
            &mut kit.fine,
            bay(k as f64),
            [top - 0.2, top + 0.08],
            0.2,
            walls,
        );
    }
    let f = &mut kit.fine;
    low_shops(
        f,
        &front,
        &[
            (bay(0.0), FRAME, Some(GREEN), "DELI"),
            (bay(1.0), WHITE, Some(BLACK), "GIFTS"),
            (bay(2.0), FRAME, None, "HATS"),
            (bay(3.0), SAND, Some(MAROON), "KITCHEN"),
            (bay(4.0), WHITE, Some(BLACK), "SWEETS"),
            (bay(5.0), MAROON, None, "PATISSERIE"),
        ],
        4.0,
    );
    let last = bay(5.0);
    front.block(f, last, [3.2, 4.6], 0.12, MAROON);
    let name = front.on((last[0] + last[1]) / 2.0, 3.75, 0.14);
    f.weighted_letters(name, EAST, "PATISSERIE", 0.36, 0.15, CREAM);
    front.block(f, last, [0.0, 0.7], 0.1, RED_BRICK);
}
