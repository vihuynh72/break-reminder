//! The south side of West Main Street in Los Gatos, from the plaza down to
//! the bridge. The Rankin Block (1902) leads it, a Mission front of tan
//! plaster over dark shop windows between red brick piers: a scrolled gable
//! with a quatrefoil in its middle, tiled pent roofs either side of it, and
//! a tower under a hipped tile roof on each corner. After it come five low
//! stores under striped awnings, a pair of plain offices, an orange
//! clapboard false front, and an old store with its first windows.
//!
//! Sources: the outlines are Santa Clara County's as the map has them,
//! parted as OpenStreetMap's are (ways 206169517 to 206169521; ©
//! OpenStreetMap contributors, ODbL). The heights are from the USGS lidar
//! survey of 2020 (public domain). The buildings are as the National
//! Register of Historic Places form for the Los Gatos Historic Commercial
//! District describes them; the shapes and colors are by eye from
//! photographs on Wikimedia Commons (category "West Main street, Los Gatos,
//! California") and Flickr ("Business", CC BY-SA), for shape and color
//! only.

use super::first_street::{glass, plan, spot, Front, ROOF};
use super::kit::{Finish, Kit, Room, Shapes};
use super::la_canada::block;
use super::los_gatos_theatre::{low_shops, Shop};
use super::{Landmark, Replace};

pub const RANKIN: Landmark = Landmark {
    name: "Rankin Block",
    at: (37.222056, -121.9833),
    replaces: &[Replace::Containing(37.222038, -121.983273)],
    bounds: [[-23.0, -2.5, -18.0], [18.0, 14.0, 24.0]],
    build: rankin,
};
const STORES: &[Replace] = &[Replace::Containing(37.221883, -121.98309)];
pub const STORES_WEST: Landmark = Landmark {
    name: "Rankin Block, the stores next to it",
    at: (37.222041, -121.983072),
    replaces: STORES,
    bounds: [[-21.0, -2.5, -8.0], [10.0, 8.0, 26.0]],
    build: stores_west,
};
pub const STORES_EAST: Landmark = Landmark {
    name: "Rankin Block, the stores down the street",
    at: (37.221971, -121.98293),
    replaces: STORES,
    bounds: [[-21.0, -2.5, -8.0], [10.0, 8.0, 26.0]],
    build: stores_east,
};
pub const OFFICES: Landmark = Landmark {
    name: "Rankin Block, the offices down the street",
    at: (37.221861, -121.98278),
    replaces: &[Replace::Containing(37.221796, -121.982829)],
    bounds: [[-22.0, -2.5, -11.0], [13.0, 11.0, 24.0]],
    build: offices,
};
pub const OLD_FRONTS: Landmark = Landmark {
    name: "Rankin Block, the old fronts by the bridge",
    at: (37.221716, -121.982446),
    replaces: &[
        Replace::Containing(37.221706, -121.98254),
        Replace::Containing(37.221618, -121.982431),
    ],
    bounds: [[-22.0, -3.5, -12.0], [15.0, 9.5, 24.0]],
    build: old_fronts,
};

/// The Rankin Block's plaster, its dark woodwork and its tile.
const TAN: Finish = Finish::Stucco(0xBDA795);
const SMOOTH: Finish = Finish::Paint(0xC4AF9D, 0.85, 0.0);
const SLATE: Finish = Finish::Paint(0x2B2F3B, 0.6, 0.1);
const TILE: Finish = Finish::Tile(0x94402F);
const EAVES: Finish = Finish::Paint(0x2E2724, 0.8, 0.0);
const RED_BRICK: Finish = Finish::Brick(0x8C332C);
const MAROON: Finish = Finish::Paint(0x74252A, 0.8, 0.0);
const SASH: Finish = Finish::Paint(0xD9D2C4, 0.6, 0.0);
/// The stores.
const WHITE: Finish = Finish::Stucco(0xE8E6E0);
const CREAM: Finish = Finish::Stucco(0xDDD2B8);
const BUFF: Finish = Finish::Stucco(0xCDBB9C);
const CHALK: Finish = Finish::Paint(0xF1EFE8, 0.6, 0.0);
const FRAME: Finish = Finish::Paint(0x3A322C, 0.6, 0.1);
const PEWTER: Finish = Finish::Paint(0x5C616B, 0.9, 0.0);
const STRIPE: Finish = Finish::Paint(0xC9C6C0, 0.9, 0.0);
const BOTTLE: Finish = Finish::Paint(0x28453A, 0.9, 0.0);
const RUST: Finish = Finish::Paint(0x6A2E28, 0.7, 0.1);
const SHAKES: Finish = Finish::Roof(40);
/// The false front's boards and the shadows between them.
const ORANGE: Finish = Finish::Paint(0x9E5440, 0.85, 0.0);
const LAPS: Finish = Finish::Ink {
    rgb: 0x6E3829,
    under: 0x9E5440,
    rough: 0.9,
    metal: 0.0,
};
const SHOP: Finish = glass(Room::Shop, 3.4, 5.5);
const CAFE: Finish = glass(Room::Dining, 3.4, 5.5);
const ROOMS: Finish = glass(Room::Office, 3.4, 5.5);

/// Plans run up the street toward the plaza, to the right as seen from it,
/// and out toward it.
const UP: f64 = 301.4;
const NORTH: f64 = UP + 90.0;
const INWARD: f64 = NORTH + 180.0;

/// The front `line` m out from the point.
fn front(line: f64) -> Front {
    Front {
        foot: spot(UP, [0.0, line]),
        facing: NORTH,
    }
}

fn rankin(kit: &mut Kit) {
    const WIDE: [f64; 2] = [-10.4, 10.0];
    const LINE: f64 = 10.0;
    const REAR: f64 = -16.9;
    // The corner is cut off at the ground, for the way in.
    let ground = [
        [WIDE[0], LINE],
        [7.6, LINE],
        [WIDE[1], 7.6],
        [WIDE[1], REAR],
        [WIDE[0], REAR],
    ];
    let ground = plan(UP, &ground);
    kit.solid(&ground);
    let b = &mut kit.body;
    b.extrude(&ground, 0.0, 4.2, TAN, TAN);
    b.extrude(&plan(UP, &block(WIDE, [REAR, LINE])), 4.2, 9.2, TAN, ROOF);
    for (u, v) in [
        ([5.3, 10.6], [5.3, 10.6]),
        ([-10.7, -6.4], [6.3, 10.5]),
        ([6.2, 10.4], [-7.4, -3.2]),
    ] {
        b.extrude(&plan(UP, &block(u, v)), 4.1, 9.9, TAN, ROOF);
        let middle = spot(UP, [(u[0] + u[1]) / 2.0, (v[0] + v[1]) / 2.0]);
        let side = u[1] - u[0] + 1.6;
        b.roof(middle, [side, side], UP, [9.8, 12.4], true, [TILE, EAVES]);
    }
    // Tile between the towers and the gable, and down the side street.
    for (u, v, inward) in [
        ([2.9, 5.4], [LINE - 0.5, LINE + 0.8], INWARD),
        ([-6.5, -2.9], [LINE - 0.5, LINE + 0.8], INWARD),
        ([WIDE[1] - 0.5, WIDE[1] + 0.8], [-3.3, 5.4], UP + 180.0),
        ([WIDE[1] - 0.5, WIDE[1] + 0.8], [REAR, -7.3], UP + 180.0),
    ] {
        b.slab(&plan(UP, &block(u, v)), [8.8, 10.0], inward, 0.16, TILE);
    }
    let street = front(LINE);
    let side = Front {
        foot: spot(UP, [WIDE[1], 0.0]),
        facing: UP,
    };
    gable(kit, &street);
    ground_floor(&mut kit.fine, &street, &side);
    upstairs(&mut kit.fine, &street, &side);
}

/// The scrolled gable over the middle of the front, with its quatrefoil,
/// between two stubby piers with balls on them.
fn gable(kit: &mut Kit, street: &Front) {
    let half = [
        [2.7, 8.6],
        [2.7, 9.25],
        [2.35, 9.45],
        [2.0, 9.3],
        [1.75, 9.45],
        [1.6, 9.95],
        [1.35, 10.4],
        [1.0, 10.6],
        [0.8, 10.85],
        [0.8, 11.35],
        [1.0, 11.45],
        [1.0, 11.7],
    ];
    let mut outline: Vec<[f64; 2]> = half.to_vec();
    outline.extend(half.iter().rev().map(|&[u, v]| [-u, v]));
    kit.body
        .upright(&outline, street.on(0.0, 0.0, 0.05), NORTH, 0.5, TAN);
    let f = &mut kit.fine;
    // The molding along its edge.
    let edge: Vec<_> = outline.windows(2).map(|w| [w[0], w[1]]).collect();
    f.strokes(street.on(0.0, 0.0, 0.32), NORTH, &edge, 0.16, SMOOTH);
    for (u, v) in [(0.0, 0.26), (0.0, -0.26), (0.26, 0.0), (-0.26, 0.0)] {
        f.disc(street.on(u, 9.9 + v, 0.33), NORTH, 0.26, 0.08, SLATE);
    }
    for u in [-2.8, 2.8] {
        street.block(f, [u - 0.28, u + 0.28], [4.2, 10.5], 0.3, SMOOTH);
        street.block(f, [u - 0.36, u + 0.36], [10.3, 10.5], 0.38, SMOOTH);
        let [x, z] = spot(UP, [u, 10.05]);
        f.turned(
            [x, z],
            &[[0.12, 10.5], [0.24, 10.75], [0.0, 11.0]],
            8,
            NORTH,
            EAVES,
        );
    }
}

/// The shops: dark woodwork and glass between piers of red brick, on both
/// streets, and the door across the corner.
fn ground_floor(f: &mut Shapes, street: &Front, side: &Front) {
    for (wall, spans) in [
        (street, &[[-10.1, -6.2], [-5.6, -0.4], [0.2, 7.2]][..]),
        (side, &[[-7.2, -1.6], [-1.0, 4.6]][..]),
    ] {
        for &[u0, u1] in spans {
            wall.shops(f, [u0, u1], 3.7, 2.4, [SLATE, CAFE]);
            wall.block(f, [u0, u1], [0.0, 1.0], 0.1, SLATE);
            for u in [u0 - 0.1, u1 + 0.1] {
                wall.block(f, [u - 0.3, u + 0.3], [0.0, 3.8], 0.24, RED_BRICK);
            }
        }
        wall.block(
            f,
            [spans[0][0], spans[spans.len() - 1][1]],
            [3.75, 4.0],
            0.2,
            SMOOTH,
        );
        wall.block(
            f,
            [spans[0][0], spans[spans.len() - 1][1]],
            [5.45, 5.6],
            0.1,
            SMOOTH,
        );
    }
    let corner = Front {
        foot: spot(UP, [8.8, 8.8]),
        facing: NORTH - 45.0,
    };
    let sill = corner.on(0.0, 0.0, 0.12);
    f.doors(sill, corner.facing, [1.8, 2.6], [MAROON, CAFE]);
    let word = street.on(0.0, 4.35, 0.05);
    f.weighted_letters(word, NORTH, "BAKERY", 0.62, 0.18, MAROON);
    let word = street.on(-7.9, 4.4, 0.05);
    f.weighted_letters(word, NORTH, "BAGELS", 0.5, 0.17, SLATE);
}

/// Upstairs: arched sashes, wide windows of small panes on the corner
/// tower, and the dark brackets under the tile.
fn upstairs(f: &mut Shapes, street: &Front, side: &Front) {
    for (wall, at) in [
        (street, &[-4.6, -1.3, 1.3, 4.2][..]),
        (side, &[-2.6, -0.4, 1.8, 10.5, 13.0, 15.5][..]),
    ] {
        for &u in at {
            wall.window(f, u, 6.0, [1.3, 2.0], 0.3, [SLATE, ROOMS]);
            wall.block(f, [u - 0.85, u + 0.85], [5.75, 5.88], 0.12, SMOOTH);
            let mullion = [[[u, 6.0], [u, 7.7]]];
            f.strokes(wall.on(0.0, 0.0, 0.09), wall.facing, &mullion, 0.14, SLATE);
        }
    }
    // The towers' windows: two streets each on the big one.
    for (wall, u, out, wide) in [
        (street, 7.95, 0.6, 3.4),
        (side, -7.95, 0.6, 3.4),
        (street, -8.55, 0.5, 2.4),
        (side, 5.3, 0.4, 2.4),
    ] {
        let wall = wall.ahead(out);
        let ends = [u - wide / 2.0, u + wide / 2.0];
        let sheet = [
            [ends[0], 6.0],
            [ends[1], 6.0],
            [ends[1], 8.3],
            [ends[0], 8.3],
        ];
        f.pane(&sheet, wall.on(0.0, 0.0, 0.03), wall.facing, ROOMS);
        let mut bars: Vec<_> = [6.0, 7.5, 8.3]
            .map(|y| [[ends[0], y], [ends[1], y]])
            .to_vec();
        bars.extend([ends[0], u, ends[1]].map(|u| [[u, 6.0], [u, 8.3]]));
        f.strokes(wall.on(0.0, 0.0, 0.06), wall.facing, &bars, 0.14, SLATE);
        let panes = (wide / 0.55).round();
        let lattice: Vec<_> = (0..panes as u32)
            .map(|k| ends[0] + wide * f64::from(k) / panes)
            .flat_map(|u| {
                let step = wide / panes;
                [[[u, 7.5], [u + step, 8.3]], [[u, 8.3], [u + step, 7.5]]]
            })
            .collect();
        f.strokes(wall.on(0.0, 0.0, 0.06), wall.facing, &lattice, 0.05, SASH);
        let half = wide / 2.0 + 0.7;
        wall.beat(
            f,
            [u - half, u + half],
            [9.4, 9.75],
            0.02,
            [0.5, 0.2],
            EAVES,
        );
    }
    for (wall, span) in [
        (street, [-6.4, -3.1]),
        (street, [3.1, 5.3]),
        (side, [-5.3, 3.2]),
        (side, [7.4, 16.9]),
    ] {
        wall.beat(f, span, [8.45, 8.85], 0.02, [0.5, 0.2], EAVES);
    }
}

/// Three of the low stores: white plaster or none over a deep awning of
/// striped cloth or metal.
fn stores(kit: &mut Kit, stores: [([f64; 2], f64, Finish, Finish, &'static str); 3]) {
    const LINE: f64 = 1.0;
    let front = front(LINE);
    for (span, top, walls, cloth, name) in stores {
        let outline = plan(UP, &block(span, [-21.6, LINE]));
        kit.solid(&outline);
        kit.body.extrude(&outline, 0.0, 4.9, walls, ROOF);
        front.block(&mut kit.body, span, [4.8, top], 0.05, walls);
        let f = &mut kit.fine;
        let [u0, u1] = span;
        front.block(f, span, [top - 0.15, top + 0.05], 0.15, CHALK);
        front.shops(f, [u0 + 0.4, u1 - 0.4], 3.0, 2.4, [FRAME, SHOP]);
        // The awning, cut into stripes along its edge.
        let edge = [u0 + 0.15, u1 - 0.15];
        front.awning(f, edge, 4.5, 1.5, cloth);
        front.beat(f, edge, [3.4, 3.65], 1.5, [0.5, 0.22], STRIPE);
        let word = front.on((u0 + u1) / 2.0, 4.6, 0.07);
        f.weighted_letters(word, NORTH, name, 0.4, 0.16, FRAME);
    }
}

fn stores_west(kit: &mut Kit) {
    stores(
        kit,
        [
            ([2.6, 7.6], 6.0, WHITE, PEWTER, "TRATTORIA"),
            ([-2.4, 2.6], 5.4, BUFF, RUST, "ROASTERY"),
            ([-7.3, -2.4], 5.4, BUFF, RUST, "TEAS"),
        ],
    );
}

fn stores_east(kit: &mut Kit) {
    stores(
        kit,
        [
            ([2.5, 7.5], 5.6, BUFF, PEWTER, "CANTINA"),
            ([-2.5, 2.5], 5.6, CREAM, PEWTER, "SALON"),
            ([-7.5, -2.5], 6.2, WHITE, BOTTLE, "STATIONER"),
        ],
    );
}

/// Two gabled halves of plain plaster with a lower part between them.
fn offices(kit: &mut Kit) {
    const LINE: f64 = 1.2;
    let site = plan(UP, &block([-10.1, 10.2], [-18.2, LINE]));
    kit.solid(&site);
    kit.body.extrude(&site, 0.0, 6.9, CREAM, ROOF);
    let front = front(LINE);
    for u in [-6.9, 7.0] {
        let half = plan(UP, &block([u - 3.2, u + 3.2], [-10.0, LINE + 0.02]));
        kit.body.extrude(&half, 0.0, 7.6, CREAM, ROOF);
        let middle = spot(UP, [u, -4.4]);
        kit.body.roof(
            middle,
            [12.4, 7.4],
            NORTH,
            [7.5, 9.8],
            false,
            [SHAKES, CREAM],
        );
        let f = &mut kit.fine;
        f.barge(front.on(u, 7.5, 0.7), NORTH, [3.7, 2.3], 0.22, CHALK);
        for d in [-1.4, 1.4] {
            front.window(f, u + d, 4.9, [1.5, 1.8], 0.0, [CHALK, ROOMS]);
        }
    }
    let f = &mut kit.fine;
    for d in [-1.6, 1.6] {
        front.window(f, d, 4.9, [1.7, 1.5], 0.0, [CHALK, ROOMS]);
    }
    front.block(f, [-10.1, 10.2], [4.1, 4.35], 0.15, CHALK);
    let shops: &[Shop] = &[
        ([-10.0, -3.7], CHALK, Some(BOTTLE), "FITNESS"),
        ([-3.7, 3.8], CHALK, None, "LINGERIE"),
        ([3.8, 10.1], CHALK, Some(BOTTLE), "MARKET"),
    ];
    low_shops(f, &front, shops, 3.55);
}

/// By the bridge: a house of orange boards behind a square false front, and
/// a low store under a curved parapet with red doors.
fn old_fronts(kit: &mut Kit) {
    const LINE: f64 = 2.0;
    /// The false front's span and the store's.
    const FALSE: [f64; 2] = [1.5, 11.2];
    const STORE: [f64; 2] = [-12.4, 1.5];
    let house = plan(UP, &block(FALSE, [-12.0, LINE]));
    let store = plan(UP, &block(STORE, [-15.0, LINE - 0.8]));
    for (outline, top, walls) in [(&house, 5.6, ORANGE), (&store, 5.2, CREAM)] {
        kit.solid(outline);
        kit.body.extrude(outline, 0.0, top, walls, ROOF);
    }
    let street = front(LINE);
    let b = &mut kit.body;
    street.block(b, FALSE, [0.0, 7.7], 0.05, ORANGE);
    b.roof(
        spot(UP, [6.35, -5.4]),
        [12.6, 10.3],
        NORTH,
        [5.5, 7.2],
        false,
        [SHAKES, ORANGE],
    );
    let side = Front {
        foot: spot(UP, [FALSE[1], -5.0]),
        facing: UP,
    };
    side.block(b, [-1.5, 3.0], [5.0, 7.0], 0.05, ORANGE);

    let f = &mut kit.fine;
    let laps = |ends: [f64; 2], [from, to]: [f64; 2]| -> Vec<_> {
        let count = ((to - from) / 0.27) as u32;
        (0..count)
            .map(|k| from + 0.27 * f64::from(k))
            .map(|y| [[ends[0], y], [ends[1], y]])
            .collect()
    };
    let boards = laps(FALSE, [3.9, 7.6]);
    f.strokes(street.on(0.0, 0.0, 0.07), NORTH, &boards, 0.05, LAPS);
    let boards = laps([-7.0, 7.0], [0.3, 5.5]);
    f.strokes(side.on(0.0, 0.0, 0.02), UP, &boards, 0.05, LAPS);
    let ahead = street.ahead(0.06);
    for (u, y) in [
        ([FALSE[0], FALSE[1]], [7.6, 7.8]),
        ([FALSE[0], FALSE[0] + 0.2], [0.0, 7.7]),
        ([FALSE[1] - 0.2, FALSE[1]], [0.0, 7.7]),
        ([FALSE[0], FALSE[1]], [3.5, 3.75]),
    ] {
        ahead.block(f, u, y, 0.1, CHALK);
    }
    for u in [4.4, 7.6] {
        ahead.window(f, u, 4.8, [1.1, 1.7], 0.0, [CHALK, ROOMS]);
        for d in [-0.95, 0.95] {
            ahead.block(f, [u + d - 0.2, u + d + 0.2], [4.8, 6.5], 0.06, CHALK);
        }
    }
    ahead.shops(f, [1.9, 8.6], 3.3, 3.4, [CHALK, SHOP]);
    let door = ahead.on(9.7, 0.0, 0.1);
    f.doors(door, NORTH, [1.0, 2.2], [FRAME, SHOP]);
    f.weighted_letters(
        ahead.on(8.8, 3.95, 0.04),
        NORTH,
        "GALLERIA",
        0.5,
        0.18,
        CHALK,
    );
    for (u, sill) in [(-4.6, 1.2), (-1.4, 1.2), (2.6, 1.2), (0.0, 5.3), (1.5, 5.3)] {
        side.window(f, u, sill, [1.0, 1.4], 0.0, [CHALK, ROOMS]);
    }

    // The store: a curved parapet, and red frames round its first glass.
    let store = front(LINE - 0.8);
    let half = (STORE[1] - STORE[0]) / 2.0;
    let middle = (STORE[0] + STORE[1]) / 2.0;
    let mut curve = vec![[-half, 4.9], [-half, 5.6], [-3.4, 5.6]];
    curve.extend((0..=8).map(|k| {
        let turn = std::f64::consts::PI * f64::from(k) / 8.0;
        [-3.0 * turn.cos(), 5.8 + 1.1 * turn.sin()]
    }));
    curve.extend([[3.4, 5.6], [half, 5.6], [half, 4.9]]);
    kit.body
        .upright(&curve, store.on(middle, 0.0, 0.0), NORTH, 0.4, CREAM);
    let f = &mut kit.fine;
    store.block(f, STORE, [4.5, 4.7], 0.2, CHALK);
    store.shops(
        f,
        [STORE[0] + 0.5, STORE[1] - 0.5],
        4.2,
        3.0,
        [MAROON, SHOP],
    );
}
