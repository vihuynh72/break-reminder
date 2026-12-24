//! Lincoln Avenue, the main street of Willow Glen, south of its theater. On
//! the west side stand the olive stucco shops of the 1920s under a pent roof
//! of tile, with a pointed doorway and orange, teal, blue and yellow
//! awnings, and beside them the long cream front with a band and footings
//! of blue tile. On the east side a slate-gray house of shops with a
//! shingled roof, a green and red restaurant, and the brick-red Spanish
//! building with a timber balcony between two small towers.
//!
//! Sources: the outlines are the county's and OpenStreetMap's (ways
//! 225046572, 560211575, 560211576, 560209797, 225040420, 560201705 and
//! 557585227; © OpenStreetMap contributors, ODbL), squared to the avenue.
//! The fronts' lines and heights are measured from the USGS 3DEP lidar
//! survey of 2020 (public domain): the pent roof from 7 m down to 5.9, the
//! cream front at 7.1, the Spanish building's eaves at 6.4, its ridge at
//! 8.3 and its towers at 9.2. Colors and parts are by eye from photographs
//! on Wikimedia Commons (2021). No shop has its real name.

use super::garden_theater::{
    at, block, gateway, panel, Front, BLACK, BOARD, DECK, FRAME, GRAY, INK, MAROON, OFFICE, PINE,
    RUST, SAND, SHOP, SLATE, SOUTH, TEAL, TILES,
};
use super::kit::{lancet, Finish, Kit, Shapes};
use super::{Landmark, Replace};

/// Where both sides are measured from: the middle of the road.
const AT: (f64, f64) = (37.304550, -121.898050);

pub const WEST_SIDE: Landmark = Landmark {
    name: "Lincoln Avenue",
    at: AT,
    replaces: &[
        Replace::Containing(37.304560, -121.898470),
        Replace::Containing(37.304280, -121.898230),
    ],
    bounds: [[-80.0, -1.5, -20.0], [22.0, 9.0, 95.0]],
    build: west_side,
};

pub const EAST_SIDE: Landmark = Landmark {
    name: "Lincoln Avenue, the east side",
    at: AT,
    replaces: &[
        Replace::Containing(37.305080, -121.898245),
        Replace::Containing(37.304914, -121.898153),
        Replace::Containing(37.304722, -121.897920),
        Replace::Containing(37.304285, -121.897624),
    ],
    bounds: [[-46.0, -1.5, -80.0], [58.0, 11.5, 52.0]],
    build: east_side,
};

const OLIVE: Finish = Finish::Stucco(0x9A8C6E);
const TILE: Finish = Finish::Tile(0xB46C49);
const CORBEL: Finish = Finish::Ink {
    rgb: 0x5F553F,
    under: 0x9A8C6E,
    rough: 0.9,
    metal: 0.0,
};
const CREAM: Finish = Finish::Stucco(0xCDBDA8);
const MOLDING: Finish = Finish::Paint(0xDDD2C0, 0.8, 0.0);
const CREAM_CORBEL: Finish = Finish::Ink {
    rgb: 0x9C8D79,
    under: 0xCDBDA8,
    rough: 0.9,
    metal: 0.0,
};
const BLUE_TILE: Finish = Finish::Paint(0x37648F, 0.4, 0.0);
const ORANGE: Finish = Finish::Paint(0xDD6630, 0.8, 0.0);
const AQUA: Finish = Finish::Paint(0x2F8F97, 0.8, 0.0);
const NAVY: Finish = Finish::Paint(0x1E3588, 0.8, 0.0);
const BLUE: Finish = Finish::Paint(0x2F62C4, 0.8, 0.0);
const YELLOW: Finish = Finish::Paint(0xE3BE58, 0.8, 0.0);
const RED: Finish = Finish::Paint(0xB3302C, 0.8, 0.0);
const LEAF: Finish = Finish::Paint(0x24564A, 0.8, 0.0);
const SHINGLES: Finish = Finish::Paint(0x3F4347, 0.9, 0.0);
/// The Spanish building's walls and its gray-green timber and iron.
const BRICK_RED: Finish = Finish::Stucco(0x7D4131);
const TIMBER: Finish = Finish::Paint(0x474D47, 0.8, 0.0);
const SHADE: Finish = Finish::Paint(0x2A2622, 0.9, 0.0);

/// The walls of a building `deep` m behind a front and `top` m high.
fn walls(kit: &mut Kit, front: Front, deep: f64, top: f64, finish: Finish) {
    let plan = front.strip(-deep, 0.0);
    kit.body.extrude(&plan, 0.0, top, finish, DECK);
    kit.solid(&plan);
}

/// A row of little hanging arches `pitch` m apart under `y` m on a front.
fn corbels(s: &mut Shapes, front: Front, y: f64, pitch: f64, ink: Finish) {
    let length = front.v[1] - front.v[0];
    let count = (length / pitch).round().max(1.0);
    let step = length / count;
    let middle = (front.v[0] + front.v[1]) / 2.0;
    let mut lines = Vec::new();
    for k in 0..count as usize {
        let x = -length / 2.0 + step * k as f64;
        let [a, b, c] = [x, x + step / 2.0, x + step];
        lines.push([[a, y - 0.42], [a, y - 0.12]]);
        lines.push([[a, y - 0.12], [b, y]]);
        lines.push([[b, y], [c, y - 0.12]]);
    }
    s.strokes(front.on(middle, 0.03), front.facing(), &lines, 0.09, ink);
}

/// A sign board `wide` m wide on a front at `v`, `y` m up, with `text`.
fn board(s: &mut Shapes, front: Front, [v, y, wide]: [f64; 3], text: &str, colors: [Finish; 2]) {
    let [x, _, z] = front.on(v, 0.08);
    let size = [wide, 0.7, 0.12];
    s.sign([x, y, z], front.facing(), size, text, 0.36, colors);
}

/// A window `half` m half as wide from `from` to `to` m up, with bars.
fn window(s: &mut Shapes, front: Front, v: f64, [half, from, to]: [f64; 3]) {
    s.pane(
        &panel(half + 0.12, from - 0.12, to + 0.12),
        front.on(v, 0.03),
        front.facing(),
        BLACK,
    );
    s.pane(
        &panel(half, from, to),
        front.on(v, 0.05),
        front.facing(),
        OFFICE,
    );
    let middle = (from + to) / 2.0;
    let bars = [[[0.0, from], [0.0, to]], [[-half, middle], [half, middle]]];
    s.strokes(front.on(v, 0.07), front.facing(), &bars, 0.08, FRAME);
}

fn west_side(kit: &mut Kit) {
    tiled_shops(kit);
    cream_front(kit);
    let line = |u: f64, v: [f64; 2]| Front { u, side: 1.0, v };
    // A gray shop with black trim, and a dark one.
    for (front, wall, top, text) in [
        (line(-18.9, [40.3, 47.6]), GRAY, 5.7, "SHOES"),
        (line(-18.7, [47.6, 57.2]), SHADE, 5.3, "FLOWERS"),
    ] {
        walls(kit, front, 24.0, top, wall);
        kit.body
            .extrude(&front.strip(-0.5, 0.25), top - 0.35, top + 0.05, wall, DECK);
        front.shops(&mut kit.fine, 3, 3.1, wall);
        let middle = (front.v[0] + front.v[1]) / 2.0;
        board(
            &mut kit.fine,
            front,
            [middle, 3.9, 3.0],
            text,
            [BLACK, BOARD],
        );
    }
    gateway(kit, -16.6, 28.0, 1.0);
}

/// The olive shops: a small cream one, one behind a long orange awning
/// under a coping of tile, and the row under the pent roof with its
/// pointed doorway.
fn tiled_shops(kit: &mut Kit) {
    let line = |v: [f64; 2]| Front {
        u: -21.3,
        side: 1.0,
        v,
    };
    let small = line([-32.4, -25.4]);
    walls(kit, small, 26.0, 5.0, SAND);
    small.shops(&mut kit.fine, 2, 2.9, SAND);
    small.awning(&mut kit.fine, [2.7, 4.3], 1.8, AQUA);
    kit.fine
        .extrude(&small.strip(1.72, 1.86), 2.25, 2.5, RED, RED);

    let long = line([-25.4, -12.2]);
    walls(kit, long, 28.0, 5.5, OLIVE);
    kit.body
        .extrude(&long.strip(-0.25, 0.22), 5.45, 5.68, TILE, TILE);
    long.shops(&mut kit.fine, 4, 2.9, TILES);
    corbels(&mut kit.fine, long, 5.3, 0.9, CORBEL);
    long.part(-24.8, -12.8)
        .awning(&mut kit.fine, [2.75, 4.1], 1.6, ORANGE);

    let row = line([-12.2, 15.6]);
    walls(kit, row, 19.5, 6.0, OLIVE);
    // The pent roof, its ridge back on the wall.
    let ridge = row.strip(-0.6, 0.0);
    kit.body.extrude(&ridge, 5.9, 6.95, OLIVE, TILE);
    let cover = row.strip(-0.3, 1.9);
    kit.body
        .slab(&cover, [5.85, 7.15], row.facing() + 180.0, 0.2, TILE);
    corbels(&mut kit.fine, row, 5.45, 0.9, CORBEL);
    let f = &mut kit.fine;
    for (v, bays, awning) in [
        ([-12.0, -7.9], 2, Some(AQUA)),
        ([-4.3, 0.2], 2, Some(NAVY)),
        ([0.4, 8.4], 3, Some(BLUE)),
        ([8.6, 15.4], 3, Some(YELLOW)),
    ] {
        let shop = line(v);
        shop.shops(f, bays, 2.9, TILES);
        if let Some(finish) = awning {
            shop.part(v[0] + 0.4, v[1] - 0.4)
                .awning(f, [2.9, 4.5], 1.2, finish);
        }
    }
    // The pointed doorway: a frame, the dark inside it, and the door.
    let door = |out: f64| row.on(-6.1, out);
    f.pane(
        &lancet(3.3, [0.0, 2.1], 2.3),
        door(0.04),
        row.facing(),
        TILES,
    );
    f.pane(
        &lancet(2.9, [0.0, 2.1], 2.0),
        door(0.06),
        row.facing(),
        SHOP,
    );
    let bars = [
        [[-1.4, 2.3], [1.4, 2.3]],
        [[-0.5, 0.0], [-0.5, 2.3]],
        [[0.5, 0.0], [0.5, 2.3]],
        [[0.0, 2.3], [0.0, 4.0]],
    ];
    f.strokes(door(0.08), row.facing(), &bars, 0.09, FRAME);
    board(f, row, [4.4, 4.7, 4.2], "JEWELER", [BLUE, BOARD]);
    board(
        f,
        line([-24.8, -12.8]),
        [-18.8, 4.35, 3.6],
        "FITNESS",
        [ORANGE, BOARD],
    );
}

/// The cream front: a corbeled parapet a little higher over the middle, a
/// band and footings of blue tile, and wide dark shop windows.
fn cream_front(kit: &mut Kit) {
    let front = Front {
        u: -19.2,
        side: 1.0,
        v: [15.7, 40.3],
    };
    walls(kit, front, 6.0, 6.9, CREAM);
    walls(kit, Front { u: -25.1, ..front }, 44.0, 5.6, CREAM);
    let b = &mut kit.body;
    b.extrude(&front.strip(-0.6, 0.3), 6.75, 7.1, MOLDING, DECK);
    let middle = front.part(23.6, 33.0);
    b.extrude(&middle.strip(-0.8, 0.14), 0.0, 7.3, CREAM, DECK);
    b.extrude(&middle.strip(-0.9, 0.45), 7.2, 7.55, MOLDING, DECK);
    for v in [15.95, 23.8, 32.8, 40.05] {
        let pier = front.part(v - 0.4, v + 0.4);
        b.extrude(&pier.strip(-0.1, 0.32), 0.0, 6.8, CREAM, CREAM);
        b.extrude(&pier.strip(-0.1, 0.4), 0.0, 1.35, BLUE_TILE, BLUE_TILE);
    }
    b.extrude(&front.strip(-0.1, 0.22), 3.3, 3.95, BLUE_TILE, BLUE_TILE);
    b.extrude(&front.strip(-0.1, 0.27), 3.15, 3.32, MOLDING, MOLDING);
    b.extrude(&front.strip(-0.1, 0.27), 3.93, 4.08, MOLDING, MOLDING);
    let f = &mut kit.fine;
    for (v, bays) in [([16.4, 23.3], 3), ([33.3, 39.6], 3)] {
        let shop = front.part(v[0], v[1]);
        shop.shops(f, bays, 3.1, CREAM);
        corbels(f, shop, 6.55, 0.62, CREAM_CORBEL);
        let c = (v[0] + v[1]) / 2.0;
        f.pane(
            &panel(1.9, 4.55, 5.55),
            front.on(c, 0.03),
            front.facing(),
            MOLDING,
        );
        f.pane(
            &panel(1.75, 4.7, 5.4),
            front.on(c, 0.05),
            front.facing(),
            SAND,
        );
        for step in [-2.6, 2.6] {
            let d = 0.26;
            let diamond = [[0.0, 5.75 - d], [d, 5.75], [0.0, 5.75 + d], [-d, 5.75]];
            f.pane(
                &diamond,
                front.on(c + step, 0.04),
                front.facing(),
                BLUE_TILE,
            );
        }
    }
    // The wide way in under the middle.
    let out = Front {
        u: -19.03,
        ..middle
    };
    corbels(f, out.part(24.3, 32.3), 6.85, 0.62, CREAM_CORBEL);
    f.pane(
        &panel(3.9, 0.0, 3.1),
        out.on(28.3, 0.03),
        out.facing(),
        SHADE,
    );
    let sign = super::kit::arch(5.6, [4.4, 5.0], 0.7);
    f.pane(&sign, out.on(28.3, 0.03), out.facing(), MOLDING);
    let inner = super::kit::arch(5.2, [4.55, 4.95], 0.6);
    f.pane(&inner, out.on(28.3, 0.05), out.facing(), SAND);
}

fn east_side(kit: &mut Kit) {
    slate_house(kit);
    restaurant(kit);
    plain_shops(kit);
    spanish_building(kit);
    gateway(kit, -1.6, -48.0, -1.0);
}

/// The slate-gray house of shops: a shingled pent roof over big barred
/// windows either side of a balcony, white doors and a white sign below.
fn slate_house(kit: &mut Kit) {
    let front = Front {
        u: 0.9,
        side: -1.0,
        v: [-67.8, -49.8],
    };
    walls(kit, front, 32.5, 6.9, SLATE);
    let b = &mut kit.body;
    b.extrude(&front.strip(-32.0, -2.4), 6.8, 9.0, SHINGLES, DECK);
    b.slab(
        &front.strip(-2.6, 0.7),
        [6.7, 9.1],
        front.facing() + 180.0,
        0.2,
        SHINGLES,
    );
    let f = &mut kit.fine;
    f.extrude(&front.strip(-0.1, 0.08), 3.1, 3.35, BLACK, BLACK);
    for v in [-64.2, -53.4] {
        window(f, front, v, [1.35, 4.1, 6.2]);
    }
    // The balcony, in shade.
    let c = -58.8;
    f.pane(
        &panel(1.9, 3.5, 6.5),
        front.on(c, 0.03),
        front.facing(),
        SHADE,
    );
    let rail = front.part(c - 2.0, c + 2.0);
    f.extrude(&rail.strip(0.55, 0.62), 4.4, 4.5, BLACK, BLACK);
    f.extrude(&rail.strip(-0.1, 0.65), 3.35, 3.5, BLACK, BLACK);
    let bars: Vec<[[f64; 2]; 2]> = (0..12)
        .map(|k| -1.95 + 0.355 * f64::from(k))
        .map(|x| [[x, 3.5], [x, 4.4]])
        .collect();
    f.strokes(front.on(c, 0.6), front.facing(), &bars, 0.05, FRAME);
    front.shops(f, 5, 2.8, BLACK);
    board(f, front, [-64.0, 3.4, 4.4], "NAIL SALON", [BOARD, INK]);
}

/// The restaurant: a green roof and wall over red and blue awnings.
fn restaurant(kit: &mut Kit) {
    let front = Front {
        u: 1.4,
        side: -1.0,
        v: [-46.6, -31.2],
    };
    walls(kit, front, 25.0, 5.7, LEAF);
    kit.body
        .extrude(&front.strip(-0.6, 0.3), 5.5, 5.9, SAND, DECK);
    let f = &mut kit.fine;
    front.shops(f, 5, 2.8, RED);
    for (v, finish) in [
        ([-46.2, -42.4], BLUE),
        ([-42.0, -38.6], RED),
        ([-38.2, -35.0], BLUE),
        ([-34.6, -31.6], RED),
    ] {
        front.part(v[0], v[1]).awning(f, [2.8, 4.0], 1.3, finish);
    }
    board(f, front, [-40.5, 4.5, 4.6], "NOODLE HOUSE", [BOARD, RED]);
}

/// The plainer buildings between the restaurant and the Spanish one.
fn plain_shops(kit: &mut Kit) {
    let line = |v: [f64; 2]| Front {
        u: 3.4,
        side: -1.0,
        v,
    };
    let offices = line([-31.0, -14.4]);
    walls(kit, offices, 34.0, 7.6, SLATE);
    kit.body
        .extrude(&offices.strip(-0.6, 0.35), 7.5, 8.1, SHINGLES, DECK);
    let f = &mut kit.fine;
    offices.shops(f, 4, 2.9, SLATE);
    for v in [-28.4, -24.6, -20.8, -17.0] {
        window(f, offices, v, [1.3, 4.4, 6.1]);
    }
    for (v, deep, top, wall, shade, text) in [
        ([-14.4, -5.0], 34.0, 6.5, SAND, PINE, "BOOKS"),
        ([-5.0, 4.2], 34.0, 6.5, GRAY, MAROON, "CAFE"),
        ([4.2, 11.4], 24.0, 6.7, RUST, BLACK, "TOYS"),
        ([11.4, 23.0], 8.0, 6.7, SAND, TEAL, "BAKERY"),
        ([23.0, 34.6], 8.0, 6.7, OLIVE, MAROON, "GIFTS"),
    ] {
        let front = line(v);
        walls(kit, front, deep, top, wall);
        kit.body
            .extrude(&front.strip(-0.5, 0.2), top - 0.3, top + 0.1, MOLDING, DECK);
        let f = &mut kit.fine;
        let bays = if v[1] - v[0] > 10.0 { 3 } else { 2 };
        front.shops(f, bays, 2.9, wall);
        front
            .part(v[0] + 0.5, v[1] - 0.5)
            .awning(f, [2.8, 3.8], 1.2, shade);
        let middle = (v[0] + v[1]) / 2.0;
        board(f, front, [middle, 4.5, 2.6], text, [BLACK, BOARD]);
    }
    // The white two-story shop beside the Spanish building.
    let white = Front {
        u: 4.4,
        ..line([34.6, 41.4])
    };
    walls(kit, white, 23.0, 6.9, MOLDING);
    let f = &mut kit.fine;
    white.shops(f, 2, 3.0, BLACK);
    window(f, white, 38.0, [2.4, 4.0, 5.9]);
    board(f, white, [38.0, 3.15, 3.0], "WINE BAR", [BLACK, BOARD]);
}

/// The Spanish building: a timber balcony under a tiled roof between two
/// small towers with tiled caps, a taller block behind.
fn spanish_building(kit: &mut Kit) {
    let front = Front {
        u: 5.2,
        side: -1.0,
        v: [41.4, 53.4],
    };
    walls(kit, front, 22.8, 6.4, BRICK_RED);
    let back = block([13.6, 28.0], [41.6, 53.2]);
    kit.body.extrude(&back, 6.0, 9.8, BRICK_RED, DECK);
    let middle = front.part(43.8, 51.0);
    let cover = middle.strip(-3.4, 1.0);
    let b = &mut kit.body;
    b.slab(&cover, [6.3, 8.4], front.facing() + 180.0, 0.2, TILE);
    b.extrude(&middle.strip(-8.5, -3.3), 6.3, 8.3, BRICK_RED, TILE);
    for v in [42.6, 52.2] {
        spanish_tower(kit, front, v);
    }
    let f = &mut kit.fine;
    for v in [45.4, 47.4, 49.4] {
        window(f, front, v, [0.5, 4.1, 5.9]);
    }
    // The balcony on its beam, its posts and boarded rail.
    let deck = middle.strip(-0.1, 1.15);
    kit.body.extrude(&deck, 3.5, 3.75, TIMBER, TIMBER);
    let rail = middle.strip(1.02, 1.12);
    kit.body.extrude(&rail, 3.7, 4.75, TIMBER, TIMBER);
    for v in [44.0, 46.3, 48.5, 50.8] {
        let post = front.part(v - 0.09, v + 0.09).strip(0.95, 1.13);
        kit.fine.extrude(&post, 3.7, 6.35, TIMBER, TIMBER);
    }
    let f = &mut kit.fine;
    front.part(44.0, 50.8).shops(f, 3, 2.9, BRICK_RED);
    front.part(43.9, 50.9).awning(f, [2.7, 3.4], 1.9, RUST);
}

/// One of the Spanish building's towers, with its middle at `v`: a tall
/// window behind an iron rail, a dark lozenge over it and a tiled cap.
fn spanish_tower(kit: &mut Kit, front: Front, v: f64) {
    let tower = block([4.6, 7.4], [v - 1.25, v + 1.25]);
    kit.solid(&tower);
    let face = Front { u: 4.6, ..front };
    let b = &mut kit.body;
    b.extrude(&tower, 0.0, 8.7, BRICK_RED, DECK);
    let eave = block([4.4, 7.6], [v - 1.45, v + 1.45]);
    b.extrude(&eave, 8.55, 8.8, BRICK_RED, TILE);
    let cap = [3.7, 3.4];
    b.roof(
        at(6.0, v),
        cap,
        SOUTH + 90.0,
        [8.75, 9.7],
        true,
        [TILE, TILE],
    );
    let string = face.part(v - 1.3, v + 1.3).strip(-0.1, 0.12);
    b.extrude(&string, 6.35, 6.55, BRICK_RED, BRICK_RED);
    let f = &mut kit.fine;
    window(f, face, v, [0.45, 4.1, 5.9]);
    let rail = face.part(v - 0.8, v + 0.8);
    f.extrude(&rail.strip(0.0, 0.6), 3.75, 3.87, BLACK, BLACK);
    f.extrude(&rail.strip(0.53, 0.6), 4.65, 4.73, BLACK, BLACK);
    let bars = [-0.75, -0.45, -0.15, 0.15, 0.45, 0.75].map(|x| [[x, 3.85], [x, 4.7]]);
    f.strokes(face.on(v, 0.62), face.facing(), &bars, 0.05, FRAME);
    let lozenge = [[0.0, 7.0], [0.42, 7.5], [0.0, 8.0], [-0.42, 7.5]];
    f.pane(&lozenge, face.on(v, 0.03), face.facing(), TIMBER);
}
