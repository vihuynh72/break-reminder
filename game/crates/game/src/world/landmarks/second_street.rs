//! The Jose Theatre on South 2nd Street (William Binder, 1904), known by
//! its upright sign and the marquee under it: tan brick between heavy
//! corner bays, three arched windows over an iron balcony and a tiled eave.
//!
//! The map outlines its whole block as one building, so its neighbours are
//! drawn too: the white glazed front to its north and the old brick hotel
//! on San Fernando Street, and the plainer ones as walls of windows.
//!
//! Sources: the outlines and heights are OpenStreetMap's (ways 43737917,
//! 43737988, 43737989, 355058981 to 355058987 and 972052897 to 972052904;
//! © OpenStreetMap contributors, ODbL), simplified to half a meter. The
//! shapes on the fronts, their heights and the colors are by eye from
//! photographs on Wikimedia Commons, for shape and color only.

use super::first_street::{glass, plan, spot, Front, DOWN, ROOF, WEST};
use super::kit::{arch, Finish, Kit, Room, Shapes};
use super::{Landmark, Replace};
use crate::world::buildings::Kind;

pub const JOSE_THEATRE: Landmark = Landmark {
    name: "Jose Theatre",
    at: (37.335674, -121.88819),
    replaces: &[Replace::Containing(37.335674, -121.88819)],
    bounds: [[-60.5, -1.5, -78.5], [81.0, 17.0, 79.5]],
    build: jose,
};

/// The dark glass of shops, lobbies and rooms upstairs.
const STORES: Finish = glass(Room::Shop, 4.2, 5.0);
const LOBBY: Finish = glass(Room::Lobby, 4.2, 5.0);
const UPSTAIRS: Finish = glass(Room::Office, 4.2, 5.0);

/// The outline of the block between spans along the street and out to it.
fn block([u0, u1]: [f64; 2], [v0, v1]: [f64; 2]) -> Vec<[f64; 2]> {
    plan(DOWN, &[[u0, v0], [u1, v0], [u1, v1], [u0, v1]])
}

/// Plain neighbours, each its spans along the street and out to it, its
/// height and its walls.
pub(super) fn neighbours(kit: &mut Kit, all: &[([f64; 2], [f64; 2], f64, Finish)]) {
    for &(u, v, top, walls) in all {
        let outline = block(u, v);
        kit.solid(&outline);
        kit.body.extrude(&outline, 0.0, top, walls, ROOF);
    }
}

/// Rows of windows on a neighbour's walls, over shops.
pub(super) const fn rows(kind: Kind, look: u8) -> Finish {
    Finish::Windows {
        kind,
        look,
        floor: 3.2,
        ground: 4.4,
    }
}

/// The theatre's tan brick, its terracotta and its tiled eave.
const TAN: Finish = Finish::Brick(0xC08F60);
const TERRA: Finish = Finish::Paint(0xBC8655, 0.85, 0.0);
/// The shadow inside its moldings.
const MOLDING: Finish = Finish::Paint(0x8A5F3C, 0.85, 0.0);
const TILE: Finish = Finish::Tile(0x8E4A36);
const EAVE: Finish = Finish::Paint(0x2F3A30, 0.8, 0.0);
const IRON: Finish = Finish::Paint(0x25262A, 0.6, 0.4);
/// The marquee's and the upright sign's enamel, and its letters.
const MAROON: Finish = Finish::Paint(0x6B1B30, 0.6, 0.0);
const AQUA: Finish = Finish::Paint(0x4FA39A, 0.45, 0.1);
const PEACH: Finish = Finish::Paint(0xF4DDB4, 0.5, 0.0);
const PLASTER: Finish = Finish::Paint(0xCDB994, 0.9, 0.0);
const PALE_GREEN: Finish = Finish::Paint(0xC9D8AE, 0.6, 0.0);
/// White window frames and the marquee's boards.
const CHALK: Finish = Finish::Paint(0xF0EEE8, 0.6, 0.0);
const RAIL: Finish = Finish::Ink {
    rgb: 0x6E6A66,
    under: 0xF0EEE8,
    rough: 0.6,
    metal: 0.0,
};
/// The white glazed brick next door and its tan trim.
const GLAZED: Finish = Finish::Brick(0xE4E1D8);
const TRIM: Finish = Finish::Paint(0xB99B6E, 0.85, 0.0);
const FLUTE: Finish = Finish::Ink {
    rgb: 0x7D6647,
    under: 0xB99B6E,
    rough: 0.85,
    metal: 0.0,
};
/// The brick of the old hotel on San Fernando Street, its bands and the
/// black tile of its shops.
const BLACK: Finish = Finish::Paint(0x101114, 0.9, 0.0);
const HOTEL_RED: Finish = Finish::Brick(0x9A4030);
const BAND: Finish = Finish::Paint(0xDDD6C6, 0.85, 0.0);
const CRIMSON: Finish = Finish::Paint(0x9C1F2A, 0.85, 0.0);

fn jose(kit: &mut Kit) {
    neighbours(
        kit,
        &[
            ([-57.6, -11.4], [13.6, 33.3], 13.1, GLAZED),
            ([-11.4, 9.8], [-7.0, 33.3], 11.4, TAN),
            ([-11.4, 9.8], [-7.0, 26.0], 13.1, TAN),
            ([9.8, 37.5], [-5.0, 33.2], 14.9, rows(Kind::Mixed, 40)),
            ([20.2, 37.8], [-16.2, -5.0], 14.9, rows(Kind::Apartment, 40)),
            ([37.5, 48.7], [2.2, 33.2], 10.1, rows(Kind::Mixed, 60)),
            ([48.7, 69.6], [6.1, 33.2], 7.2, rows(Kind::Shop, 20)),
            ([51.4, 69.6], [-13.3, 6.1], 10.1, HOTEL_RED),
            ([42.2, 69.6], [-30.5, -13.3], 10.1, HOTEL_RED),
            (
                [37.7, 69.5],
                [-51.0, -30.5],
                14.1,
                rows(Kind::Apartment, 90),
            ),
            (
                [-34.9, 35.1],
                [-47.2, -26.7],
                14.1,
                rows(Kind::Apartment, 120),
            ),
            (
                [-56.6, -37.7],
                [-51.4, -17.5],
                14.1,
                rows(Kind::Apartment, 120),
            ),
            ([-56.6, -11.4], [-3.6, 13.6], 8.5, rows(Kind::Mixed, 60)),
            ([-56.6, -45.7], [-17.5, -3.6], 6.1, rows(Kind::Shop, 20)),
        ],
    );
    let front = Front {
        foot: spot(DOWN, [0.0, 33.3]),
        facing: WEST,
    };
    theatre(kit, &front);
    jose_sign(kit, &front);
    glazed_front(&mut kit.fine, &front);
    red_hotel(&mut kit.fine);
}

/// The middle of the theatre's front.
const MIDDLE: f64 = -0.8;

/// The theatre's front: end bays under heavy cornices, and between them
/// three arched windows over a balcony and under a tiled eave.
fn theatre(kit: &mut Kit, front: &Front) {
    for ends in [[-11.4, -6.2], [4.6, 9.8]] {
        front.block(&mut kit.body, ends, [0.0, 13.1], 0.3, TAN);
    }
    let eave = block([-6.2, 4.6], [26.0, 34.2]);
    kit.body.slab(&eave, [11.6, 13.4], WEST - 180.0, 0.3, TILE);

    let f = &mut kit.fine;
    let bay = front.ahead(0.3);
    for (ends, u) in [([-11.4, -6.2], -8.8), ([4.6, 9.8], 7.2)] {
        bay.block(f, ends, [5.2, 5.6], 0.35, TERRA);
        bay.block(f, ends, [12.2, 12.5], 0.35, TERRA);
        bay.block(f, ends, [12.7, 13.3], 0.6, TERRA);
        bay.window(f, u, 6.2, [2.2, 3.1], 0.0, [MOLDING, TERRA]);
        let inner = bay.ahead(0.09);
        inner.window(f, u, 6.4, [1.7, 2.7], 0.0, [CHALK, UPSTAIRS]);
        inner.beat(f, [u - 0.5, u + 0.5], [6.4, 9.1], 0.06, [1.0, 0.1], CHALK);
        bay.block(f, [u - 1.3, u + 1.3], [9.35, 9.65], 0.35, TERRA);
        railing(f, &bay, [u - 1.5, u + 1.5]);
    }
    front.beat(f, [-6.2, 4.6], [10.9, 11.4], 0.0, [0.6, 0.2], EAVE);
    front.block(f, [-6.2, 4.6], [11.35, 11.6], 0.7, EAVE);
    let inner = front.ahead(0.09);
    for k in -1..=1 {
        let u = MIDDLE + 3.6 * f64::from(k);
        front.window(f, u, 6.2, [2.3, 4.2], 1.15, [MOLDING, TERRA]);
        inner.window(f, u, 6.3, [1.7, 2.7], 0.0, [CHALK, UPSTAIRS]);
        inner.beat(f, [u - 0.5, u + 0.5], [6.3, 9.0], 0.06, [1.0, 0.1], CHALK);
    }
    for u in [MIDDLE - 1.8, MIDDLE + 1.8] {
        front.window(f, u, 7.0, [0.8, 3.0], 0.4, [MOLDING, TAN]);
    }
    railing(f, front, [-5.9, 4.3]);

    // The shops: doors and glass under maroon awnings, with a sunburst of
    // maroon and pale green over each.
    for [u0, u1] in [[-11.2, -4.8], [3.2, 9.6]] {
        let sun = front.ahead(0.4);
        sun.shops(f, [u0, u1], 3.2, 3.2, [PALE_GREEN, STORES]);
        let sheet = [[u0, 3.3], [u1, 3.3], [u1, 5.0], [u0, 5.0]];
        f.pane(&sheet, sun.on(0.0, 0.0, 0.03), WEST, PALE_GREEN);
        let u = (u0 + u1) / 2.0;
        for (a, b) in [(-3.2, -2.0), (-0.6, 0.6), (2.0, 3.2)] {
            let ray = [
                [u + a * 0.25, 3.3],
                [u + b * 0.25, 3.3],
                [u + b, 5.0],
                [u + a, 5.0],
            ];
            f.pane(&ray, sun.on(0.0, 0.0, 0.06), WEST, MAROON);
        }
        sun.awning(f, [u0, u1], 3.5, 1.2, MAROON);
    }
    // The way in, under the marquee, between plaster walls with posters.
    let entry = [[-4.8, 0.0], [3.2, 0.0], [3.2, 3.6], [-4.8, 3.6]];
    f.pane(&entry, front.on(0.0, 0.0, 0.04), WEST, LOBBY);
    for side in [-1.0, 1.0] {
        let door = front.on(MIDDLE + side * 0.95, 0.0, 0.14);
        f.doors(door, WEST, [1.7, 2.6], [BAND, LOBBY]);
        let wall = MIDDLE + side * 3.0;
        front.block(f, [wall - 1.0, wall + 1.0], [0.0, 3.6], 0.5, PLASTER);
        for u in [wall - 0.5, wall + 0.5] {
            front.block(f, [u - 0.4, u + 0.4], [0.9, 2.5], 0.55, BLACK);
            front.block(f, [u - 0.32, u + 0.32], [1.0, 2.4], 0.58, AQUA);
        }
    }
}

/// An iron balcony before windows 6 m up, from `u0` to `u1`.
fn railing(s: &mut Shapes, front: &Front, [u0, u1]: [f64; 2]) {
    front.block(s, [u0, u1], [5.85, 6.05], 0.9, TERRA);
    let rail = |u: f64| front.on(u, 7.0, 0.8);
    s.bar(rail(u0), rail(u1), 0.08, IRON);
    front.beat(s, [u0, u1], [6.05, 7.0], 0.8, [0.3, 0.05], IRON);
}

/// The marquee, coming to a point over the sidewalk, and the upright sign
/// standing out from the wall above it.
fn jose_sign(kit: &mut Kit, front: &Front) {
    let s = &mut kit.signature;
    let marquee = [
        [MIDDLE - 4.4, 33.2],
        [MIDDLE - 4.4, 34.2],
        [MIDDLE - 0.7, 36.6],
        [MIDDLE + 0.7, 36.6],
        [MIDDLE + 4.4, 34.2],
        [MIDDLE + 4.4, 33.2],
    ];
    s.extrude(&plan(DOWN, &marquee), 3.6, 5.9, MAROON, MAROON);
    // A white board in an aqua frame on each side of the point.
    let turn = (2.4_f64 / 3.7).atan().to_degrees();
    for side in [-1.0, 1.0] {
        let board = Front {
            foot: spot(DOWN, [MIDDLE + side * 2.55, 35.4]),
            facing: WEST - side * turn,
        };
        board.block(s, [-2.05, 2.05], [3.8, 5.7], 0.1, AQUA);
        board.block(s, [-1.9, 1.9], [3.95, 5.55], 0.16, CHALK);
        // The rails its letters stand on.
        let rails = [4.35, 4.75, 5.15].map(|y| [[-1.9, y], [1.9, y]]);
        s.strokes(board.on(0.0, 0.0, 0.19), board.facing, &rails, 0.05, RAIL);
        board.block(s, [-1.9, 1.9], [5.9, 6.4], 0.05, MAROON);
    }
    // The upright sign, its broad sides up and down the street.
    let middle = front.on(MIDDLE, 0.0, 1.6);
    s.upright(&arch(1.7, [6.4, 13.7], 0.85), middle, DOWN, 0.5, MAROON);
    s.upright(&arch(1.9, [6.3, 13.7], 0.95), middle, DOWN, 0.3, AQUA);
    for facing in [DOWN, DOWN + 180.0] {
        let side = Front {
            foot: [middle[0], middle[2]],
            facing,
        };
        for (letter, y) in [("J", 12.2), ("O", 10.5), ("S", 8.8), ("E", 7.1)] {
            s.weighted_letters(side.on(0.0, y, 0.28), facing, letter, 1.3, 0.17, PEACH);
        }
    }
}

/// The white building north of the theatre: nine bays of fluted tan piers
/// and shop glass, with triple windows in tan frames on two floors.
fn glazed_front(f: &mut Shapes, front: &Front) {
    const SPAN: [f64; 2] = [-57.6, -11.4];
    front.shops(f, SPAN, 4.6, 5.13, [BLACK, STORES]);
    for k in 0..=9 {
        let u = (SPAN[0] + 5.13 * f64::from(k)).clamp(SPAN[0] + 0.55, SPAN[1] - 0.55);
        front.block(f, [u - 0.55, u + 0.55], [0.0, 4.6], 0.3, TRIM);
        front.beat(f, [u - 0.45, u + 0.45], [0.6, 4.2], 0.3, [0.3, 0.08], FLUTE);
    }
    for (y, out) in [([4.6, 5.0], 0.3), ([6.3, 6.5], 0.2), ([12.2, 13.1], 0.5)] {
        front.block(f, SPAN, y, out, TRIM);
    }
    let over = front.ahead(0.1);
    for k in 0..9 {
        let u = SPAN[0] + 5.13 * (f64::from(k) + 0.5);
        front.block(f, [u - 1.85, u + 1.85], [6.5, 11.9], 0.1, TRIM);
        for sill in [6.7, 9.6] {
            for (du, width) in [(-1.25, 0.8), (0.0, 1.3), (1.25, 0.8)] {
                over.window(f, u + du, sill, [width, 2.1], 0.0, [TRIM, UPSTAIRS]);
            }
        }
    }
}

/// The old brick hotel on San Fernando Street: windows in threes between
/// brick piers over tiled shops, under two pale bands.
fn red_hotel(f: &mut Shapes) {
    let front = Front {
        foot: spot(DOWN, [69.6, 0.0]),
        facing: DOWN,
    };
    const SPAN: [f64; 2] = [-6.1, 30.5];
    front.shops(f, SPAN, 4.2, 5.2, [BLACK, STORES]);
    front.block(f, SPAN, [3.5, 4.4], 0.12, BLACK);
    for (y, out) in [([4.4, 4.75], 0.15), ([8.4, 8.65], 0.3), ([9.8, 10.2], 0.4)] {
        front.block(f, SPAN, y, out, BAND);
    }
    for (bay, cloth) in [(0, BLACK), (1, BLACK), (4, CRIMSON), (5, CRIMSON)] {
        let u = SPAN[0] + 5.23 * f64::from(bay);
        front.awning(f, [u + 0.3, u + 4.9], 3.6, 1.3, cloth);
    }
    for k in 0..7 {
        let u = SPAN[0] + 5.23 * (f64::from(k) + 0.5);
        for du in [-1.45, 0.0, 1.45] {
            front.window(f, u + du, 5.1, [1.05, 2.3], 0.0, [BAND, UPSTAIRS]);
        }
        // Pale capitals on the brick between the windows.
        front.beat(
            f,
            [u - 1.45, u + 1.45],
            [6.9, 7.5],
            0.05,
            [1.45, 0.28],
            BAND,
        );
        front.block(f, [u - 2.85, u - 2.35], [4.75, 10.7], 0.35, HOTEL_RED);
    }
}
