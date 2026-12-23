//! West Main Street in Los Gatos from the old railroad crossing to
//! University Avenue: the orange old bank (1920) under a hipped
//! roof of clay tile, with a carved white doorway between tall arched
//! windows; the Ford Opera House (1904), three floors of red brick under a
//! white cornice with a pediment and balustrades; and the low half-timbered
//! shops on the corner, with the river-rock bungalow behind them.
//!
//! Sources: the outlines are Santa Clara County's as the map has them,
//! parted as OpenStreetMap's are (ways 206146961, 206146962, 206146969,
//! 206146970, 206146973 and 206146974; © OpenStreetMap contributors, ODbL).
//! The heights are from the USGS lidar survey of 2020 (public domain), which
//! has the buildings behind the corner far lower than the map. What each is
//! made of is as the National Register of Historic Places form for the Los
//! Gatos Historic Commercial District describes it; the shapes on the fronts
//! and the colors are by eye from photographs on Wikimedia Commons ("USA-Los
//! Gatos-160 West Main Street" and "USA-Los Gatos-140 West Main Street"),
//! for shape and color only.

use super::first_street::{glass, plan, spot, Front, ROOF};
use super::kit::{arch, Finish, Kit, Room};
use super::la_canada::block;
use super::park_vista::tiled_eaves;
use super::{Landmark, Replace};

pub const OPERA_HOUSE: Landmark = Landmark {
    name: "Ford Opera House",
    at: (37.222425, -121.98321),
    replaces: &[
        Replace::Containing(37.222554, -121.983253),
        Replace::Containing(37.222544, -121.982983),
    ],
    bounds: [[-23.0, -2.5, -47.5], [38.0, 16.0, 18.0]],
    build: opera_house,
};
pub const CORNER_SHOPS: Landmark = Landmark {
    name: "Ford Opera House, the shops east of it",
    at: (37.222303, -121.982952),
    replaces: &[
        Replace::Containing(37.222329, -121.982941),
        Replace::Containing(37.222442, -121.98291),
        Replace::Containing(37.222415, -121.982827),
        Replace::Containing(37.222533, -121.982757),
    ],
    bounds: [[-15.0, -2.5, -39.0], [29.0, 10.5, 15.0]],
    build: corner_shops,
};

/// The bank's painted brick, its dark green trim and its white doorway.
const ORANGE: Finish = Finish::Stucco(0xAD5A40);
const BOTTLE: Finish = Finish::Paint(0x22382F, 0.7, 0.0);
const CARVED: Finish = Finish::Paint(0xE6E0D2, 0.85, 0.0);
const SHADE: Finish = Finish::Paint(0xA79F8D, 0.9, 0.0);
const CLAY: Finish = Finish::Tile(0xB0643F);
const OAK: Finish = Finish::Paint(0x7A4524, 0.6, 0.0);
/// The opera house.
const BRICK: Finish = Finish::Brick(0x8E4132);
const WHITE: Finish = Finish::Paint(0xF0EFEA, 0.7, 0.0);
const SIDE: Finish = Finish::Stucco(0xDCD6C8);
const INK: Finish = Finish::Paint(0x23262A, 0.8, 0.0);
const IRON: Finish = Finish::Ink {
    rgb: 0x25262A,
    under: 0x8E4132,
    rough: 0.6,
    metal: 0.4,
};
const POSTS: Finish = Finish::Paint(0xE4E3DE, 0.7, 0.0);
const BLACK: Finish = Finish::Paint(0x1E1F24, 0.9, 0.0);
const SHINGLE: Finish = Finish::Paint(0xC9C6BC, 0.9, 0.0);
/// The shops on the corner and what stands behind them.
const PLASTER: Finish = Finish::Stucco(0xDCC9A4);
const TIMBER: Finish = Finish::Paint(0x4A3326, 0.85, 0.0);
const SHAKES: Finish = Finish::Roof(40);
const RIVER_ROCK: Finish = Finish::Panels {
    rgb: 0x9A8F80,
    size: [0.26, 0.2],
    joint: 0.045,
    tone: 0.45,
};
const DINING: Finish = glass(Room::Dining, 3.6, 4.4);
const STORE: Finish = glass(Room::Shop, 3.6, 4.4);
const OFFICE: Finish = glass(Room::Office, 2.8, 4.4);
const HOME: Finish = glass(Room::Residence, 3.0, 4.0);

/// The bearing of Main Street here, going down toward the freeway, and the
/// one its north side faces.
const DOWN: f64 = 120.8;
const SOUTH: f64 = DOWN + 90.0;
/// How far out of the points the fronts stand.
const LINE: f64 = 8.0;

/// The front on Main Street whose middle is `u` m along it from the point.
fn street(u: f64) -> Front {
    Front {
        foot: spot(DOWN, [u, LINE]),
        facing: SOUTH,
    }
}

fn opera_house(kit: &mut Kit) {
    let site = [[-17.0, 16.5], [-42.8, LINE]];
    kit.solid(&plan(DOWN, &block(site[0], site[1])));
    bank(kit);
    // The white shingled shop between the two.
    let shop = [-4.2, 1.8];
    let between = plan(DOWN, &block(shop, [-42.8, LINE]));
    kit.body.extrude(&between, 0.0, 5.7, SIDE, ROOF);
    let front = street(-1.2);
    let slope = plan(DOWN, &block(shop, [LINE - 0.1, LINE + 0.75]));
    kit.body
        .sloped(&slope, 3.3, [3.45, 5.9], SOUTH + 180.0, SHINGLE, SHINGLE);
    let f = &mut kit.fine;
    front.shops(f, [-2.8, 2.8], 3.2, 2.8, [BLACK, STORE]);
    front.block(f, [-3.0, 3.0], [6.65, 6.8], 0.0, WHITE);
    front.beat(f, [-3.0, 3.0], [5.8, 6.7], -0.12, [0.3, 0.1], POSTS);

    house(kit);
}

/// The bank: arched windows either side of a carved doorway, and four more
/// down its side by the old crossing.
fn bank(kit: &mut Kit) {
    const WIDE: [f64; 2] = [-17.0, -4.2];
    const DEEP: [f64; 2] = [-20.0, LINE];
    let b = &mut kit.body;
    b.extrude(&plan(DOWN, &block(WIDE, DEEP)), 0.0, 8.0, ORANGE, ROOF);
    let behind = block([WIDE[0], WIDE[1] - 0.6], [-42.8, DEEP[0]]);
    b.extrude(&plan(DOWN, &behind), 0.0, 7.6, ORANGE, ROOF);
    tiled_eaves(b, DOWN, [WIDE, DEEP], [7.85, 9.2], 1.7, CLAY);

    let front = street((WIDE[0] + WIDE[1]) / 2.0);
    let side = Front {
        foot: spot(DOWN, [WIDE[0], (DEEP[0] + DEEP[1]) / 2.0]),
        facing: DOWN + 180.0,
    };
    let f = &mut kit.fine;
    for (wall, half) in [(&front, 6.4), (&side, 14.0)] {
        for (y, out) in [
            ([7.35, 7.85], 0.35),
            ([6.75, 6.9], 0.08),
            ([0.75, 0.95], 0.08),
        ] {
            wall.block(f, [-half, half], y, out, BOTTLE);
        }
    }
    let windows = [(&front, -4.2), (&front, 4.2)]
        .into_iter()
        .chain([-10.0, -3.4, 3.4, 10.0].map(|u| (&side, u)));
    for (wall, u) in windows {
        let surround = arch(2.5, [0.95, 4.55], 1.25);
        f.upright(&surround, wall.on(u, 0.0, 0.0), wall.facing, 0.16, CARVED);
        let ahead = wall.ahead(0.07);
        ahead.window(f, u, 1.1, [1.75, 4.3], 0.875, [BOTTLE, DINING]);
        ahead.block(f, [u - 0.9, u + 0.9], [3.95, 4.35], 0.08, BOTTLE);
        // A carved scene of a mission fills the arch over the glass.
        let scene = arch(1.7, [4.35, 4.55], 0.85);
        f.pane(&scene, ahead.on(u, 0.0, 0.08), wall.facing, CARVED);
    }

    // The doorway: columns either side, a grille over oak doors, and a
    // shell of rays in the arch over them.
    front.block(f, [-1.95, 1.95], [0.0, 4.75], 0.3, CARVED);
    front.block(f, [-2.2, 2.2], [4.5, 4.95], 0.55, CARVED);
    let shell = arch(3.3, [4.9, 4.95], 1.6);
    f.upright(&shell, front.on(0.0, 0.0, 0.1), SOUTH, 0.45, CARVED);
    let rays: Vec<_> = (1..8)
        .map(|k| (std::f64::consts::PI * f64::from(k) / 8.0).sin_cos())
        .map(|(sin, cos)| [[0.45 * cos, 5.0 + 0.45 * sin], [1.3 * cos, 5.0 + 1.3 * sin]])
        .collect();
    f.strokes(front.on(0.0, 0.0, 0.34), SOUTH, &rays, 0.12, SHADE);
    for u in [-1.55, 1.55] {
        let [x, _, z] = front.on(u, 0.0, 0.42);
        f.columns(&[[x, z]], 0.42, 0.0, 4.5, CARVED);
    }
    f.doors(front.on(0.0, 0.0, 0.42), SOUTH, [1.7, 2.6], [OAK, DINING]);
    let grille = [[-1.0, 3.0], [1.0, 3.0], [1.0, 4.2], [-1.0, 4.2]];
    f.pane(&grille, front.on(0.0, 0.0, 0.32), SOUTH, DINING);
    let bars: Vec<_> = (0..=8)
        .map(|k| -1.0 + 0.25 * f64::from(k))
        .map(|u| [[u, 3.0], [u, 4.2]])
        .chain([[[-1.0, 3.6], [1.0, 3.6]]])
        .collect();
    f.strokes(front.on(0.0, 0.0, 0.34), SOUTH, &bars, 0.09, CARVED);
    // The clock on the corner.
    front.block(f, [-6.5, -5.7], [3.9, 6.4], 0.55, BOTTLE);
    f.disc(front.on(-6.1, 4.6, 0.58), SOUTH, 0.3, 0.08, WHITE);
}

/// The opera house: sashes with keystones, three of them together in the
/// middle over an iron rail, and the name across the white cornice.
fn house(kit: &mut Kit) {
    const HALF: f64 = 7.35;
    let middle = 1.8 + HALF;
    let outline = block([1.8, middle + HALF], [-42.8, LINE]);
    let b = &mut kit.body;
    b.extrude(&plan(DOWN, &outline), 0.0, 11.7, SIDE, ROOF);
    let front = street(middle);
    front.block(b, [-HALF, HALF], [0.0, 10.0], 0.1, BRICK);
    front.block(b, [-HALF, HALF], [10.0, 11.7], 0.3, WHITE);
    front.block(b, [-HALF - 0.3, HALF + 0.3], [11.7, 12.05], 0.75, WHITE);
    let gable = [[-3.6, 12.0], [3.6, 12.0], [0.0, 14.2]];
    b.upright(&gable, front.on(0.0, 0.0, 0.2), SOUTH, 0.5, WHITE);

    let front = front.ahead(0.1);
    let f = &mut kit.fine;
    let inner = [[-2.6, 12.3], [2.6, 12.3], [0.0, 13.8]];
    f.pane(&inner, front.on(0.0, 0.0, 0.37), SOUTH, SIDE);
    f.disc(front.on(0.0, 12.85, 0.38), SOUTH, 0.35, 0.08, WHITE);
    for side in [-1.0, 1.0] {
        let span = if side < 0.0 { [-7.6, -3.4] } else { [3.4, 7.6] };
        front.block(f, span, [13.0, 13.14], 0.5, WHITE);
        front.beat(f, span, [12.05, 13.05], 0.44, [0.32, 0.13], POSTS);
        let u = side * 7.45;
        front.block(f, [u - 0.18, u + 0.18], [12.05, 13.4], 0.55, WHITE);
    }
    let name = front.on(0.0, 10.4, 0.22);
    f.weighted_letters(name, SOUTH, "OPERA HOUSE", 0.92, 0.17, INK);
    for (sill, height) in [(5.0, 2.05), (7.8, 1.75)] {
        for u in [-5.4, -1.9, 0.0, 1.9, 5.4] {
            front.window(f, u, sill, [1.05, height], 0.0, [WHITE, OFFICE]);
            let head = sill + height;
            front.block(f, [u - 0.8, u + 0.8], [head + 0.1, head + 0.36], 0.1, WHITE);
            front.block(
                f,
                [u - 0.14, u + 0.14],
                [head + 0.05, head + 0.48],
                0.16,
                WHITE,
            );
        }
    }
    // The iron rail before the middle windows, over the shop fronts' band.
    front.block(f, [-3.0, 3.0], [5.3, 5.38], 0.4, INK);
    front.beat(f, [-3.0, 3.0], [4.5, 5.35], 0.36, [0.22, 0.05], IRON);
    front.block(f, [-HALF, HALF], [3.5, 4.5], 0.35, WHITE);
    for u in [-7.0, -2.4, 2.4, 7.0] {
        front.block(f, [u - 0.35, u + 0.35], [0.0, 3.5], 0.2, BRICK);
    }
    for span in [[-6.6, -2.8], [-2.0, 2.0], [2.8, 6.6]] {
        front.shops(f, span, 3.4, 4.0, [INK, STORE]);
    }
}

/// The corner: a front with a bay window under a gable, and a low one under
/// a steep shingled slope that turns up University Avenue, where two small
/// shops and the bungalow stand behind it.
fn corner_shops(kit: &mut Kit) {
    const GABLE: [f64; 2] = [-9.9, -1.4];
    const LOW: [f64; 2] = [-1.4, 10.0];
    const DEEP: [f64; 2] = [-10.2, LINE];
    /// The bungalow's middle and size, its ridge running from the street.
    const HOUSE: [f64; 2] = [0.4, -33.0];
    const SIZE: [f64; 2] = [16.4, 9.8];
    for (outline, top, walls) in [
        (block(GABLE, DEEP), 7.0, PLASTER),
        (block(LOW, DEEP), 4.1, PLASTER),
        (block([-0.6, 8.8], [-19.8, DEEP[0]]), 4.4, PLASTER),
        (block([-9.9, 8.8], [-27.9, -19.8]), 4.1, WHITE),
    ] {
        let outline = plan(DOWN, &outline);
        kit.solid(&outline);
        kit.body.extrude(&outline, 0.0, top, walls, ROOF);
    }
    let b = &mut kit.body;
    tiled_eaves(b, DOWN, [LOW, DEEP], [3.7, 6.5], 1.7, SHAKES);
    b.gabled(
        spot(DOWN, HOUSE),
        SIZE,
        DOWN,
        [3.3, 6.4],
        RIVER_ROCK,
        SHAKES,
    );
    let front = street((GABLE[0] + GABLE[1]) / 2.0);
    let peak = [[-4.25, 6.9], [4.25, 6.9], [0.0, 9.2]];
    b.upright(&peak, front.on(0.0, 0.0, 0.05), SOUTH, 0.4, PLASTER);
    front.block(b, [-1.9, 1.9], [3.7, 6.7], 0.9, PLASTER);
    let [u, v] = HOUSE;
    let [long, wide] = SIZE.map(|m| m / 2.0);
    kit.solid(&plan(
        DOWN,
        &block([u - long, u + long], [v - wide, v + wide]),
    ));

    let f = &mut kit.fine;
    f.barge(front.on(0.0, 6.9, 0.3), SOUTH, [4.5, 2.35], 0.28, TIMBER);
    let timbers = [
        [[-4.1, 6.9], [4.1, 6.9]],
        [[0.0, 6.9], [0.0, 8.9]],
        [[-2.0, 6.9], [-0.1, 8.2]],
        [[2.0, 6.9], [0.1, 8.2]],
        [[-4.1, 3.9], [-4.1, 6.9]],
        [[4.1, 3.9], [4.1, 6.9]],
        [[-3.0, 3.9], [-3.0, 6.9]],
        [[3.0, 3.9], [3.0, 6.9]],
        [[-4.1, 3.9], [4.1, 3.9]],
    ];
    f.strokes(front.on(0.0, 0.0, 0.27), SOUTH, &timbers, 0.2, TIMBER);
    let bay = front.ahead(0.9);
    for u in [-1.15, 0.0, 1.15] {
        bay.window(f, u, 4.5, [0.95, 1.7], 0.0, [TIMBER, OFFICE]);
    }
    front.shops(f, [-3.9, 3.9], 3.3, 2.6, [TIMBER, STORE]);
    front.awning(f, [-3.8, -1.3], 3.6, 1.1, BLACK);

    let low = street((LOW[0] + LOW[1]) / 2.0);
    let side = Front {
        foot: spot(DOWN, [LOW[1], (DEEP[0] + DEEP[1]) / 2.0]),
        facing: DOWN,
    };
    for (wall, half) in [(&low, 5.3), (&side, 8.7)] {
        wall.shops(f, [-half, half], 3.0, 2.7, [TIMBER, STORE]);
    }
    let sign = low.on(0.0, 2.95, 0.55);
    f.sign(
        sign,
        SOUTH,
        [3.6, 0.6, 0.1],
        "BOUTIQUE",
        0.36,
        [BLACK, CARVED],
    );

    // Up University Avenue: the two shops' windows, and the bungalow's
    // gable over its porch.
    let up = Front {
        foot: spot(DOWN, [8.8, 0.0]),
        facing: DOWN,
    };
    for (span, frame) in [([10.9, 19.2], TIMBER), ([20.4, 27.3], INK)] {
        up.shops(f, span, 2.9, 2.6, [frame, STORE]);
    }
    let gable = Front {
        foot: spot(DOWN, [u + long, v]),
        facing: DOWN,
    };
    f.barge(gable.on(0.0, 3.3, 0.1), DOWN, [4.95, 3.13], 0.24, WHITE);
    for u in [-2.9, 2.9] {
        gable.window(f, u, 1.0, [1.8, 1.5], 0.0, [WHITE, HOME]);
    }
    gable.window(f, 0.0, 3.8, [1.4, 1.0], 0.0, [WHITE, HOME]);
    f.doors(gable.on(0.0, 0.0, 0.1), DOWN, [1.1, 2.2], [WHITE, HOME]);
}
