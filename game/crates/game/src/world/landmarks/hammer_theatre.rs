//! The Hammer Theatre Center on the Paseo de San Antonio (Holt Hinshaw
//! Jones, 1997): dark blue ribbed metal on a concrete ground floor, its
//! south block leaning back from the plaza, with a red arc, a yellow square
//! and a green blade on it and a pink ring in the grid on its north side.
//!
//! Sources: the outline and the heights of the blocks are OpenStreetMap's
//! (way 26174501, its parts 963329834 to 963329840 and relation 12938987;
//! © OpenStreetMap contributors, ODbL), simplified to half a meter. The
//! lean, the shapes on the metal and the colors are by eye from photographs
//! on Wikimedia Commons, for shape and color only.

use super::first_street::{glass, plan, spot, Front, ROOF, WEST};
use super::kit::{Finish, Kit, Room};
use super::{Landmark, Replace};

pub const HAMMER_THEATRE: Landmark = Landmark {
    name: "Hammer Theatre Center",
    at: (37.333741, -121.886471),
    replaces: &[Replace::Containing(37.333741, -121.886471)],
    bounds: [[-36.0, -1.5, -40.5], [37.0, 29.5, 33.0]],
    build: hammer,
};

/// The glass of its lobby and of the shop at its north corner.
const LOBBY: Finish = glass(Room::Lobby, 4.2, 5.0);
const STORES: Finish = glass(Room::Shop, 4.2, 5.0);
/// The Hammer's metal, ribbed upright every 45 cm.
const NAVY: Finish = Finish::Panels {
    rgb: 0x1B3159,
    size: [0.45, 40.0],
    joint: 0.12,
    tone: 0.35,
};
/// The same metal on its leaning faces and its trim.
const NAVY_FLAT: Finish = Finish::Paint(0x172A4F, 0.8, 0.0);
/// The ribs on the leaning faces.
const RIB: Finish = Finish::Paint(0x17233F, 0.8, 0.0);
const CONCRETE: Finish = Finish::Panels {
    rgb: 0xA5A299,
    size: [2.4, 1.2],
    joint: 0.02,
    tone: 0.25,
};
const FRAME: Finish = Finish::Paint(0x858786, 0.9, 0.0);
const RECESS: Finish = Finish::Paint(0x5B5E60, 0.9, 0.0);
const SIDE: Finish = Finish::Paint(0x5A6684, 0.7, 0.0);
const RED: Finish = Finish::Paint(0xA82C22, 0.7, 0.0);
const YELLOW: Finish = Finish::Paint(0xE0B400, 0.7, 0.0);
const BLADE: Finish = Finish::Paint(0x0F7460, 0.7, 0.0);
const PINK: Finish = Finish::Paint(0xB8489E, 0.5, 0.0);
const SKY: Finish = Finish::Paint(0x2F7FB8, 0.6, 0.0);
const LIME: Finish = Finish::Paint(0x6FAE34, 0.4, 0.0);
/// The frames of the lobby's glass.
const METAL: Finish = Finish::Paint(0x8B9094, 0.5, 0.4);
const BLACK: Finish = Finish::Paint(0x101114, 0.9, 0.0);
/// The café's painted wall over its awnings.
const OLIVE: Finish = Finish::Paint(0x67644F, 0.9, 0.0);
const CHALK: Finish = Finish::Paint(0xF0EEE8, 0.6, 0.0);

/// The bearing along the Hammer's front, which turns from the street's, and
/// the bearing the front faces.
const TURN: f64 = 161.5;
const PLAZA: f64 = TURN + 90.0;
/// Where the metal starts, over a concrete ground floor, and the tops of
/// its north block, its south block and the link between.
const LIFT: f64 = 4.4;
const NORTH: f64 = 24.13;
const SOUTH: f64 = 23.95;
const LINK: f64 = 13.72;
/// The south block's front, at its foot and its roof: it leans back.
const TOE: f64 = 21.2;
const HEAD: f64 = 16.2;

/// How far out the leaning front stands `y` m up.
fn lean(y: f64) -> f64 {
    TOE - (TOE - HEAD) * (y - 4.8) / (SOUTH - 4.8)
}

/// Where the south block's sloping edge passes the link's roof.
fn seam() -> f64 {
    3.3 + 7.3 * (LINK - 4.8) / (SOUTH - 4.8)
}

/// The outline of a leaning face from `low` to `high` m up, between edges
/// at [bottom, top] along the front, seen from above.
fn leaning([a0, a1]: [f64; 2], [b0, b1]: [f64; 2], [low, high]: [f64; 2]) -> Vec<[f64; 2]> {
    let (near, far) = (lean(low), lean(high));
    plan(TURN, &[[a0, near], [b0, near], [b1, far], [a1, far]])
}

fn hammer(kit: &mut Kit) {
    let ground = plan(TURN, &HAMMER_GROUND);
    kit.solid(&ground);
    let b = &mut kit.body;
    b.extrude(&ground, 0.0, 4.77, CONCRETE, ROOF);
    let span = |s: [f64; 2], w: [f64; 2]| {
        plan(
            TURN,
            &[[s[0], w[0]], [s[1], w[0]], [s[1], w[1]], [s[0], w[1]]],
        )
    };
    b.extrude(&span([-16.0, -3.5], [-7.4, 19.2]), LIFT, NORTH, NAVY, ROOF);
    b.extrude(
        &span([-3.5, 10.6], [-7.4, lean(LINK)]),
        LIFT,
        LINK,
        NAVY,
        ROOF,
    );
    b.extrude(&span([-11.9, 24.8], [-17.0, -7.4]), LIFT, 18.7, NAVY, ROOF);
    b.extrude(&span([24.8, 30.1], [-10.9, -7.0]), LIFT, 18.7, NAVY, ROOF);
    b.extrude(&span([3.5, 14.0], [-26.9, -19.2]), LIFT, 8.57, NAVY, ROOF);
    // The south block: upright behind, its north edge sloping in to the
    // roof, and before it the leaning front.
    let [x, z] = spot(TURN, [0.0, (HEAD - 7.4) / 2.0]);
    b.upright(
        &[[3.3, LIFT], [24.8, LIFT], [24.8, SOUTH], [10.6, SOUTH]],
        [x, 0.0, z],
        PLAZA,
        HEAD + 7.4,
        NAVY,
    );
    let back = PLAZA - 180.0;
    let mut face = |a: [f64; 2], b2: [f64; 2], from: f64, y: [f64; 2]| {
        b.sloped(&leaning(a, b2, y), from, y, back, NAVY, NAVY_FLAT);
    };
    // The link's face meets the south block's along its sloping edge.
    face([-3.5, -3.5], [3.3, seam()], LIFT, [4.8, LINK]);
    face([3.3, 10.6], [BOX[0], BOX[0]], LIFT, [4.8, SOUTH]);
    face([BOX[1], BOX[1]], [24.8, 24.8], LIFT, [4.8, SOUTH]);
    face([BOX[0], BOX[0]], [BOX[1], BOX[1]], LIFT, [4.8, 7.9]);
    face([BOX[0], BOX[0]], [BOX[1], BOX[1]], 13.0, [13.3, SOUTH]);
    // The floor of the great window, and its box over the doors.
    b.extrude(&span(BOX, [HEAD, lean(7.9)]), LIFT, 7.9, NAVY, NAVY_FLAT);
    b.extrude(&span([15.4, 21.6], [20.0, 22.8]), 5.4, 7.9, NAVY, NAVY_FLAT);
    for s in BOX {
        // Splayed cheeks, from the box's front up to the face.
        let [x, z] = spot(TURN, [s, 0.0]);
        let cheek = [[-22.8, 7.9], [-lean(7.9), 7.9], [-lean(13.3), 13.3]];
        b.upright(&cheek, [x, 0.0, z], TURN, 0.7, NAVY_FLAT);
    }
    // The parapet that climbs to the blade at the south corner.
    let [x, z] = spot(TURN, [24.5, 0.0]);
    let wing = [
        [-3.0, SOUTH - 0.1],
        [-HEAD, SOUTH - 0.1],
        [-lean(27.6), 27.6],
    ];
    b.upright(&wing, [x, 0.0, z], TURN, 0.5, NAVY);

    hammer_shapes(kit);
    hammer_doors(kit);
}

/// The great window over the doors, along the front.
const BOX: [f64; 2] = [15.7, 21.3];

/// The bright shapes the Hammer is known by.
fn hammer_shapes(kit: &mut Kit) {
    let s = &mut kit.signature;
    let front = Front {
        foot: spot(TURN, [0.0, 19.2]),
        facing: PLAZA,
    };
    // The point `u` m along and `y` m up on the leaning front.
    let on = |u: f64, y: f64, out: f64| {
        let [x, z] = spot(TURN, [u, lean(y) + out]);
        [x, y, z]
    };
    // The red arc, from the sloping edge down and up to the roof.
    let arc = |t: f64| {
        let a = (224.0 + (365.0 - 224.0) * t).to_radians();
        on(13.5 + 6.7 * a.cos(), 23.3 + 6.7 * a.sin(), 0.15)
    };
    const PIECES: usize = 14;
    for k in 0..PIECES {
        let t = |k: usize| k as f64 / PIECES as f64;
        s.bar(arc(t(k)), arc(t(k + 1)), 0.38, RED);
    }
    front.block(s, [-15.3, -13.2], [20.6, 22.7], 0.35, YELLOW);
    s.bar(on(24.9, 7.4, 0.35), on(24.9, 28.4, 0.35), 0.6, BLADE);

    // The north wall: a concrete grid in an opening cut on a slant, with a
    // ring, a bar and a quarter circle in it.
    let north = Front {
        foot: spot(TURN, [-16.0, 0.0]),
        facing: PLAZA + 90.0,
    };
    let ring = |k: usize| {
        let a = (22.5 * k as f64).to_radians();
        north.on(5.3 + 2.2 * a.cos(), 7.7 + 2.2 * a.sin(), 0.35)
    };
    for k in 0..16 {
        s.bar(ring(k), ring(k + 1), 0.32, PINK);
    }
    s.bar(
        north.on(2.6, 15.6, 0.35),
        north.on(4.7, 11.9, 0.35),
        0.4,
        SKY,
    );
    let mut quarter = vec![[0.0, 0.0]];
    quarter.extend((0..=6).map(|k| {
        let a = (90.0 + 15.0 * f64::from(k)).to_radians();
        [2.4 * a.cos(), 2.4 * a.sin()]
    }));
    s.upright(
        &quarter,
        north.on(17.6, 5.0, 0.3),
        north.facing,
        0.3,
        YELLOW,
    );

    let f = &mut kit.fine;
    let opening = [[-7.2, 4.8], [18.8, 4.8], [18.8, 16.8], [0.0, 16.8]];
    f.pane(&opening, north.on(0.0, 0.0, 0.04), north.facing, RECESS);
    for (u, y) in [
        ([0.0, 18.9], [16.2, 16.9]),
        ([-3.6, 18.9], [10.6, 11.2]),
        ([8.8, 9.5], [4.8, 16.2]),
        ([0.9, 1.5], [4.8, 16.2]),
    ] {
        north.block(f, u, y, 0.5, FRAME);
    }
    f.bar(
        north.on(-7.2, 4.8, 0.2),
        north.on(0.0, 16.6, 0.2),
        0.6,
        FRAME,
    );
    // The grid's front post leans out from the wall toward its foot.
    let [x, z] = spot(TURN, [0.0, 18.6]);
    let post = [[-15.9, 4.7], [-15.9, 16.9], [-16.5, 16.9], [-18.0, 4.7]];
    f.upright(&post, [x, 0.0, z], PLAZA, 0.9, FRAME);
    // A small window high on the wall behind the grid.
    north.block(f, [-5.2, -3.8], [14.2, 15.4], 0.12, YELLOW);

    // The ribs, down the leaning faces and clear of the great window.
    let mut rib = |s: f64, from: f64, to: f64| f.bar(on(s, from, 0.0), on(s, to, 0.0), 0.14, RIB);
    for k in 0..33 {
        let s = -3.1 + 0.86 * f64::from(k);
        // The south block's edge slopes in from 3.3 at the foot.
        let roof = if s < seam() {
            LINK
        } else {
            (4.8 + (s - 3.3) * (SOUTH - 4.8) / 7.3).min(SOUTH)
        };
        if (BOX[0]..BOX[1]).contains(&s) {
            rib(s, 13.4, SOUTH);
        } else {
            rib(s, 4.8, roof);
        }
    }

    // The north block's wall over the link's roof, pale behind a strip of
    // the ribbed metal, with a green edge along its top.
    let over = Front {
        foot: spot(TURN, [-3.5, 0.0]),
        facing: TURN,
    };
    let pale = [[-16.6, 23.7], [7.2, 23.7], [7.2, 13.8], [-18.7, 13.8]];
    f.pane(&pale, over.on(0.0, 0.0, 0.03), over.facing, SIDE);
    over.block(f, [-16.6, -4.0], [23.7, 24.13], 0.2, BLADE);
    f.bar(on(-3.4, LINK, -0.3), on(6.4, LINK, -0.3), 0.12, NAVY_FLAT);
    let rail = |s: f64| {
        let [x, z] = spot(TURN, [s, lean(LINK) - 0.4]);
        [x, LINK + 1.1, z]
    };
    f.bar(rail(-3.4), rail(8.0), 0.1, NAVY_FLAT);
    // Two small green windows.
    front.block(f, [8.2, 9.8], [12.0, 12.9], 0.25, LIME);
    front
        .ahead(1.5)
        .block(f, [1.2, 2.2], [6.4, 7.4], 0.25, LIME);
}

/// The Hammer's glass, its doors under the overhang, its name and the
/// ground floor's screen, posters and café front.
fn hammer_doors(kit: &mut Kit) {
    let column = spot(TURN, [13.0, 18.8]);
    kit.posts(&[column], 0.4);
    let f = &mut kit.fine;
    f.cylinder(column, 0.4, 0.0, LIFT, SKY, SKY);
    let doors = Front {
        foot: spot(TURN, [0.0, 15.0]),
        facing: PLAZA,
    };
    doors.shops(f, [11.2, 23.0], 4.3, 3.0, [METAL, LOBBY]);
    let side = Front {
        foot: spot(TURN, [23.0, 0.0]),
        facing: TURN,
    };
    side.shops(f, [-15.0, -1.0], 4.3, 3.5, [METAL, LOBBY]);
    let window = Front {
        foot: spot(TURN, [0.0, HEAD]),
        facing: PLAZA,
    };
    let sheet = [[BOX[0], 7.9], [BOX[1], 7.9], [BOX[1], 13.0], [BOX[0], 13.0]];
    f.pane(&sheet, window.on(0.0, 0.0, 0.04), PLAZA, LOBBY);
    window.block(f, BOX, [10.3, 10.5], 0.1, NAVY_FLAT);
    window.block(f, [18.4, 18.6], [7.9, 13.0], 0.1, NAVY_FLAT);

    let sign = Front {
        foot: spot(TURN, [18.5, 22.8]),
        facing: PLAZA,
    };
    sign.block(f, [-3.0, 3.0], [5.9, 7.5], 0.15, BLACK);
    for (text, y) in [("SUSAN AND PHIL HAMMER", 6.95), ("THEATRE CENTER", 6.2)] {
        f.weighted_letters(sign.on(0.0, y, 0.18), PLAZA, text, 0.35, 0.17, CHALK);
        sign.block(f, [-2.9, 2.9], [y - 0.16, y - 0.07], 0.2, RED);
    }

    let wall = Front {
        foot: spot(TURN, [0.0, 20.5]),
        facing: PLAZA,
    };
    wall.block(f, [4.6, 10.6], [2.9, 4.3], 0.25, BLACK);
    for (u, paint) in [(2.4, RED), (5.6, SKY), (7.6, YELLOW), (9.6, LIME)] {
        wall.block(f, [u - 0.7, u + 0.7], [0.7, 2.6], 0.06, BLACK);
        wall.block(f, [u - 0.55, u + 0.55], [0.85, 2.45], 0.1, paint);
    }
    // The café round the north corner, under black awnings on both sides,
    // and the shop front further back.
    let plaza = Front {
        foot: spot(TURN, [-14.4, 24.85]),
        facing: WEST - 0.5,
    };
    let street = Front {
        foot: spot(TURN, [-27.6, 1.6]),
        facing: PLAZA + 78.7,
    };
    for (front, [u0, u1]) in [
        (&plaza, [-8.2, 6.2]),
        (&street, [14.0, 25.4]),
        (&street, [-17.0, -2.0]),
    ] {
        front.shops(f, [u0, u1], 2.95, 2.4, [BLACK, STORES]);
        front.awning(f, [u0 - 0.2, u1 + 0.2], 3.7, 1.6, BLACK);
    }
    plaza.block(f, [-8.4, 7.0], [3.5, 4.77], 0.06, OLIVE);
}

/// The Hammer's ground floor along and out from its front, simplified from
/// way 26174501, with the glass set back under the overhang.
const HAMMER_GROUND: [[f64; 2]; 14] = [
    [-22.6, 26.7],
    [-6.3, 23.0],
    [-6.3, 20.6],
    [11.0, 20.5],
    [11.0, 15.0],
    [23.0, 15.0],
    [23.0, -7.0],
    [30.1, -7.0],
    [30.1, -10.9],
    [24.8, -11.0],
    [24.8, -16.7],
    [16.0, -16.8],
    [12.3, -32.8],
    [-32.6, -23.5],
];
