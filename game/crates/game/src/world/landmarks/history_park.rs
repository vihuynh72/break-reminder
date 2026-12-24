//! History Park in Kelley Park, a small town of a century ago: the half-size
//! replica of the city's electric light tower of 1881, four legs of iron
//! pipe that stand astride the street on arches, tied by squares and hoops
//! up to a lamp under a saucer; the white Empire firehouse with its bell
//! tower; and the Pacific Hotel beside a tan bank with a tiled corner tower.
//!
//! Sources: the tower's place and height (35 m, 115 feet) are
//! OpenStreetMap's node 4122229817, the outlines its way 28503146 and the
//! county's (© OpenStreetMap contributors, ODbL). The tower is too thin for
//! the survey: its levels, its base, half the first tower's 75 feet across,
//! and its arches are by eye from photographs on Wikimedia Commons. The
//! buildings are measured from the USGS 3DEP lidar survey of 2020 (public
//! domain): the firehouse's roof at 12.3 m, its cornice at 13.3 and its
//! tower's top at 19.4, the hotel at 9.2, the bank at 9 and its corner at
//! 11.6. Their fronts are by eye from the photographs.

use super::kit::{arch, arch_curve, circle, dir, rect, Finish, Kit, Room, Shapes};
use super::{Landmark, Replace};
use crate::world::buildings::Kind;
use bevy::math::DVec2;

/// The middle of the tower, over the street.
const AT: (f64, f64) = (37.320463, -121.857704);

pub const LIGHT_TOWER: Landmark = Landmark {
    name: "Electric Light Tower",
    at: AT,
    // The map has no outline for it.
    replaces: &[],
    bounds: [[-9.0, -1.5, -9.0], [9.0, 36.0, 9.0]],
    build: light_tower,
};

pub const HISTORY_PARK: Landmark = Landmark {
    name: "History Park",
    at: AT,
    replaces: &[Replace::Named("Firehouse"), Replace::Named("Pacific Hotel")],
    bounds: [[-82.0, -1.5, -32.0], [18.0, 23.0, 60.0]],
    build: town,
};

const IRON: Finish = Finish::Paint(0x44494C, 0.5, 0.4);
const LAMP: Finish = Finish::Paint(0xD9D9D2, 0.5, 0.1);
/// The firehouse's white clapboard, which the shader's lap siding stands
/// for, and white paint.
const SIDING: Finish = Finish::Wall(Kind::House, 2);
const WHITE: Finish = Finish::Paint(0xECE7DA, 0.7, 0.0);
const MAROON: Finish = Finish::Paint(0x7A2A2C, 0.6, 0.0);
const INK: Finish = Finish::Paint(0x24262A, 0.6, 0.0);
const SHADE: Finish = Finish::Paint(0x3A3630, 0.9, 0.0);
/// The hotel's painted brick, its blue letters and its green shopfront.
const BRICK: Finish = Finish::Brick(0xE4E2DC);
const BLUE: Finish = Finish::Paint(0x6E92AE, 0.7, 0.0);
const GREEN: Finish = Finish::Paint(0x1E7A5C, 0.6, 0.0);
const TAN: Finish = Finish::Stucco(0xB08B68);
const BROWN: Finish = Finish::Paint(0x7D5140, 0.8, 0.0);
const RED_BRICK: Finish = Finish::Paint(0x9C4B38, 0.8, 0.0);
const TILE: Finish = Finish::Tile(0xA5603F);
const DECK: Finish = Finish::Deck(2);
const GLASS: Finish = Finish::Glass {
    room: Room::Residence,
    tint: 0x3E4A54,
    floor: 4.6,
    ground: 4.6,
};
const SHOP: Finish = Finish::Glass {
    room: Room::Shop,
    tint: 0x3E4A54,
    floor: 4.0,
    ground: 4.0,
};
const BAR: Finish = Finish::Ink {
    rgb: 0x2A2D30,
    under: 0x3E4A54,
    rough: 0.6,
    metal: 0.0,
};

/// The bearing of the street, and the ways the hotel and the firehouse
/// face: `u` runs across it from the hotel's side, `v` along it.
const STREET: f64 = 52.0;
const HOTEL: f64 = STREET - 90.0;
const FIREHOUSE: f64 = STREET + 180.0;

fn at(u: f64, v: f64) -> [f64; 2] {
    let p = dir(HOTEL) * u + dir(STREET) * v;
    [p.x, p.y]
}

fn block(u: [f64; 2], v: [f64; 2]) -> Vec<[f64; 2]> {
    let middle = at((u[0] + u[1]) / 2.0, (v[0] + v[1]) / 2.0);
    rect(middle, [(v[1] - v[0]).abs(), (u[1] - u[0]).abs()], STREET)
}

fn panel(half: f64, from: f64, to: f64) -> [[f64; 2]; 4] {
    [[-half, from], [half, from], [half, to], [-half, to]]
}

/// A point `out` m before the wall at `u`, `v` that faces `facing`.
fn on(u: f64, v: f64, facing: f64, out: f64) -> [f64; 3] {
    let p = DVec2::from(at(u, v)) + dir(facing) * out;
    [p.x, 0.0, p.y]
}

/// The tower's legs lean in from `BASE` m either way at the ground to
/// `HEAD` under the lamp, at `CROWN` m.
const BASE: f64 = 5.7;
const HEAD: f64 = 0.5;
const CROWN: f64 = 31.6;
/// Where the squares tie the legs.
const LEVELS: [f64; 9] = [6.1, 9.8, 13.3, 16.5, 19.6, 22.4, 25.1, 27.6, 29.8];

fn light_tower(kit: &mut Kit) {
    let half = |y: f64| BASE + (HEAD - BASE) * y / CROWN;
    // A corner `k` of the square at `y`, and a point along a side of it.
    let corner = |k: usize, y: f64| {
        let [a, b] = [[1.0, 1.0], [1.0, -1.0], [-1.0, -1.0], [-1.0, 1.0]][k % 4];
        let [x, z] = at(a * half(y), b * half(y));
        [x, y, z]
    };
    let along = |k: usize, t: f64, y: f64| {
        let (a, b) = (corner(k, y), corner(k + 1, y));
        [a[0] + (b[0] - a[0]) * t, y, a[2] + (b[2] - a[2]) * t]
    };
    let b = &mut kit.body;
    for k in 0..4 {
        b.bar(corner(k, -0.6), corner(k, CROWN), 0.2, IRON);
        for y in LEVELS {
            b.bar(corner(k, y), corner(k + 1, y), 0.13, IRON);
        }
        // The arch between two legs, leaning in with them.
        let curve = |j: usize| {
            let turn = std::f64::consts::PI * f64::from(j as u32) / 10.0;
            along(k, 0.5 - 0.5 * turn.cos(), 5.95 * turn.sin().powf(0.8) - 0.1)
        };
        for j in 0..10 {
            b.bar(curve(j), curve(j + 1), 0.15, IRON);
        }
    }
    b.bar([0.0, -0.6, 0.0], [0.0, CROWN, 0.0], 0.1, IRON);
    // A hoop in each square, touching its sides.
    for y in LEVELS {
        let sides = if y < 20.0 { 16 } else { 10 };
        let hoop = circle([0.0, 0.0], half(y), sides);
        for k in 0..sides {
            let ([a, c], [d, e]) = (hoop[k], hoop[(k + 1) % sides]);
            kit.fine.bar([a, y, c], [d, y, e], 0.1, IRON);
        }
    }
    // The cage round the lamp, and the saucer over it.
    let cage = rect([0.0, 0.0], [1.3, 1.3], STREET);
    let b = &mut kit.body;
    b.extrude(&cage, CROWN - 0.1, CROWN + 0.05, IRON, IRON);
    b.extrude(
        &rect([0.0, 0.0], [0.7, 0.7], STREET),
        CROWN,
        32.8,
        SHADE,
        SHADE,
    );
    for (a, d) in [(0.6, 0.6), (0.6, -0.6), (-0.6, -0.6), (-0.6, 0.6)] {
        let [x, z] = at(a, d);
        b.bar([x, CROWN, z], [x, 33.0, z], 0.1, IRON);
    }
    b.extrude(&cage, 32.9, 33.05, IRON, IRON);
    let saucer = [
        [0.25, 33.0],
        [0.5, 33.7],
        [1.35, 34.2],
        [1.4, 34.4],
        [0.8, 34.85],
        [0.0, 35.0],
    ];
    b.turned([0.0, 0.0], &saucer, 14, STREET, LAMP);
    let feet: Vec<[f64; 2]> = (0..4)
        .map(|k| corner(k, 0.0))
        .map(|[x, _, z]| [x, z])
        .collect();
    kit.posts(&feet, 0.25);
}

fn town(kit: &mut Kit) {
    firehouse(kit);
    hotel(kit);
    bank(kit);
}

/// The firehouse: two arched maroon doors under its name, two pairs of
/// arched windows, a deep cornice, and an open bell tower with a lantern.
fn firehouse(kit: &mut Kit) {
    let (middle, face) = (54.95, -49.0);
    let hall = block([middle - 4.1, middle + 4.1], [face, -26.7]);
    kit.solid(&hall);
    let b = &mut kit.body;
    b.extrude(&hall, 0.0, 12.4, SIDING, DECK);
    for (u, v, top) in [
        ([46.6, 51.0], [-45.0, -36.0], 6.3),
        ([47.4, 51.0], [-41.0, -35.6], 12.9),
    ] {
        b.extrude(&block(u, v), 0.0, top, SIDING, DECK);
    }
    kit.solid(&block([46.6, 51.0], [-45.0, -36.0]));
    let b = &mut kit.body;
    // The front's trim: corner piers, two courses and the cornice.
    let across = |half: f64| [middle - half, middle + half];
    for (half, from, to, out) in [
        (4.2, 0.0, 0.5, 0.2),
        (4.25, 6.75, 7.2, 0.6),
        (4.2, 5.75, 6.75, 0.15),
        (4.3, 11.4, 12.3, 0.2),
        (4.85, 12.75, 13.1, 0.95),
        (4.55, 12.3, 12.78, 0.6),
    ] {
        let course = block(across(half), [face - out, face + 0.6]);
        b.extrude(&course, from, to, WHITE, WHITE);
    }
    for u in [-3.85, 0.0, 3.85] {
        for (from, to, wide) in [(0.0, 5.8, 0.3), (7.1, 11.5, 0.35)] {
            let pier = block(
                [middle + u - wide, middle + u + wide],
                [face - 0.16, face + 0.1],
            );
            // Between the doors the pier starts over the small one.
            let from = if u == 0.0 && from == 0.0 { 3.4 } else { from };
            b.extrude(&pier, from, to, WHITE, WHITE);
        }
    }
    let f = &mut kit.fine;
    let front = |u: f64, out: f64| on(middle + u, face, FIREHOUSE, out);
    for u in [-2.05, 2.05] {
        f.pane(
            &arch(3.1, [0.0, 3.5], 1.55),
            front(u, 0.03),
            FIREHOUSE,
            WHITE,
        );
        f.pane(
            &arch(2.6, [0.0, 3.5], 1.3),
            front(u, 0.05),
            FIREHOUSE,
            MAROON,
        );
        let seams = [-0.65, 0.0, 0.65].map(|x| [[x, 0.0], [x, 4.4]]);
        f.strokes(front(u, 0.07), FIREHOUSE, &seams, 0.05, INK);
        for step in [-0.62, 0.62] {
            let foot = front(u + step, 0.03);
            f.pane(&arch(1.15, [7.6, 9.9], 0.57), foot, FIREHOUSE, WHITE);
            f.pane(
                &arch(0.85, [7.8, 9.9], 0.42),
                front(u + step, 0.05),
                FIREHOUSE,
                GLASS,
            );
        }
        let hood = arch_curve(3.0, [9.95, 0.95], 8);
        let mut band = hood.clone();
        band.extend(hood.iter().rev().map(|&[x, y]| [x * 0.88, y - 0.2]));
        f.upright(&band, front(u, 0.0), FIREHOUSE, 0.3, WHITE);
    }
    f.pane(&panel(0.5, 0.0, 2.9), front(0.0, 0.03), FIREHOUSE, MAROON);
    f.weighted_letters(
        [front(0.0, 0.18)[0], 5.98, front(0.0, 0.18)[2]],
        FIREHOUSE,
        "EMPIRE",
        0.55,
        0.17,
        INK,
    );
    // The side toward the hotel: windows and a door up the outside stairs.
    for (v, sill, top) in [(-46.6, 7.6, 9.6), (-45.4, 7.6, 9.6)] {
        let foot = on(middle - 4.1, v, FIREHOUSE - 90.0, 0.03);
        f.pane(&panel(0.45, sill, top), foot, FIREHOUSE - 90.0, GLASS);
    }
    bell_tower(kit, at(middle, -46.9));
}

/// The firehouse's bell tower at `c`: a base, four piers with an arch
/// between each pair, a round-headed cornice, and a railed lantern.
fn bell_tower(kit: &mut Kit, c: [f64; 2]) {
    let square = |size: f64| rect(c, [size, size], STREET);
    let b = &mut kit.body;
    for (size, from, to) in [(3.9, 12.3, 13.9), (4.3, 13.85, 14.25), (3.5, 16.95, 17.3)] {
        b.extrude(&square(size), from, to, WHITE, WHITE);
    }
    b.extrude(&square(2.2), 14.2, 14.4, SHADE, SHADE);
    for turn in [0.0, 90.0, 180.0, 270.0] {
        let facing = STREET + turn;
        let half = if turn % 180.0 == 0.0 { 1.5 } else { 1.12 };
        let mut wall = vec![[-half, 14.2]];
        wall.extend(arch_curve(1.5, [15.6, 0.75], 8));
        wall.insert(1, [-0.75, 14.2]);
        wall.extend([[0.75, 14.2], [half, 14.2], [half, 17.0], [-half, 17.0]]);
        let p = DVec2::from(c) + dir(facing) * 1.31;
        kit.body
            .upright(&wall, [p.x, 0.0, p.y], facing, 0.38, WHITE);
        // The round head over each face, with a dial.
        let q = DVec2::from(c) + dir(facing) * 1.42;
        let head = arch(2.3, [17.2, 17.3], 0.95);
        kit.body.upright(&head, [q.x, 0.0, q.y], facing, 0.4, WHITE);
        let dial = q + dir(facing) * 0.22;
        kit.fine
            .disc([dial.x, 17.62, dial.y], facing, 0.38, 0.06, LAMP);
    }
    let b = &mut kit.body;
    b.extrude(&square(2.4), 17.25, 18.2, WHITE, DECK);
    b.extrude(&square(1.5), 18.1, 19.0, WHITE, WHITE);
    b.extrude(&square(1.9), 18.95, 19.15, WHITE, WHITE);
    for (a, d) in [(0.8, 0.8), (0.8, -0.8), (-0.8, -0.8), (-0.8, 0.8)] {
        let p = DVec2::from(c) + dir(HOTEL) * a + dir(STREET) * d;
        kit.fine.extrude(
            &rect(p.to_array(), [0.16, 0.16], STREET),
            19.1,
            19.75,
            WHITE,
            WHITE,
        );
    }
    let [x, z] = c;
    kit.body.bar([x, 19.1, z], [x, 21.8, z], 0.1, WHITE);
}

/// A sash window on a wall facing the street from the hotel's side.
fn sash(s: &mut Shapes, u: f64, v: f64, [half, sill, top]: [f64; 3], trim: Finish) {
    s.pane(
        &panel(half + 0.12, sill - 0.15, top + 0.12),
        on(u, v, HOTEL, 0.02),
        HOTEL,
        trim,
    );
    s.pane(&panel(half, sill, top), on(u, v, HOTEL, 0.04), HOTEL, GLASS);
    let middle = (sill + top) / 2.0;
    let bars = [[[-half, middle], [half, middle]], [[0.0, sill], [0.0, top]]];
    s.strokes(on(u, v, HOTEL, 0.06), HOTEL, &bars, 0.07, BAR);
}

/// The hotel: white painted brick with a bracketed cornice and its name in
/// blue over the middle, a balcony, and a long awning over green shops.
fn hotel(kit: &mut Kit) {
    let (face, v) = (-7.5, [-50.2, -24.1]);
    let walls = block([-30.5, face], v);
    kit.body.extrude(&walls, 0.0, 9.1, BRICK, DECK);
    kit.solid(&walls);
    let b = &mut kit.body;
    b.extrude(
        &block([face - 0.5, face + 0.55], [v[0] - 0.1, v[1]]),
        8.75,
        9.2,
        WHITE,
        WHITE,
    );
    let middle = (v[0] + v[1]) / 2.0 + 1.5;
    let name = block([face - 0.3, face + 0.12], [middle - 4.4, middle + 4.4]);
    b.extrude(&name, 9.1, 10.15, WHITE, WHITE);
    let cover = block([face - 0.05, face + 2.7], v);
    b.slab(&cover, [3.35, 4.3], HOTEL + 180.0, 0.12, WHITE);
    b.extrude(
        &block([face + 2.6, face + 2.72], v),
        3.05,
        3.4,
        WHITE,
        WHITE,
    );
    let [x, _, z] = on(face, middle, HOTEL, 0.14);
    kit.signature
        .weighted_letters([x, 9.28, z], HOTEL, "PACIFIC HOTEL", 0.72, 0.17, BLUE);
    let f = &mut kit.fine;
    for k in 0..26 {
        let v = v[0] + 0.5 + f64::from(k);
        let bracket = block([face - 0.1, face + 0.45], [v - 0.09, v + 0.09]);
        f.extrude(&bracket, 8.3, 8.76, WHITE, WHITE);
    }
    for k in 0..10 {
        let v = v[0] + 1.6 + 2.55 * f64::from(k);
        sash(f, face, v, [0.48, 5.3, 7.5], WHITE);
    }
    for k in 0..8 {
        let v = v[0] + 1.65 + 3.26 * f64::from(k);
        f.pane(
            &panel(1.45, 0.7, 3.2),
            on(face, v, HOTEL, 0.05),
            HOTEL,
            SHOP,
        );
        let bars = [-0.72, 0.0, 0.72].map(|x| [[x, 0.7], [x, 3.2]]);
        f.strokes(on(face, v, HOTEL, 0.07), HOTEL, &bars, 0.07, BAR);
    }
    f.extrude(&block([face - 0.1, face + 0.03], v), 0.0, 3.6, GREEN, GREEN);
    // The iron balcony.
    let deck = block([face - 0.1, face + 1.0], [middle - 3.4, middle + 3.4]);
    f.extrude(&deck, 4.75, 4.9, WHITE, WHITE);
    for y in [5.2, 5.9] {
        let rail = block([face + 0.92, face + 1.0], [middle - 3.4, middle + 3.4]);
        f.extrude(&rail, y, y + 0.07, INK, INK);
    }
    for k in 0..15 {
        let v = middle - 3.35 + 0.48 * f64::from(k);
        let [x, z] = at(face + 0.96, v);
        f.bar([x, 4.85, z], [x, 5.95, z], 0.06, INK);
    }
    let [x, z] = at(-12.0, middle);
    kit.body.bar([x, 9.0, z], [x, 15.5, z], 0.12, WHITE);
    // Its name again on a band round the corner.
    let side = on(-10.8, v[0], STREET + 180.0, 0.03);
    let f = &mut kit.fine;
    f.pane(&panel(2.9, 4.3, 5.2), side, STREET + 180.0, BLUE);
    f.letters(
        [side[0], 4.5, side[2]],
        STREET + 180.0,
        "PACIFIC HOTEL",
        0.5,
        WHITE,
    );
}

/// The bank on the corner by the tower: tan stucco with a tiled eave, a
/// little tower under a hipped roof, and arched openings below.
fn bank(kit: &mut Kit) {
    let (face, v) = (-7.5, [-24.1, -9.4]);
    let walls = block([-19.3, face], v);
    kit.solid(&walls);
    let b = &mut kit.body;
    b.extrude(&walls, 0.0, 9.0, TAN, DECK);
    b.extrude(&block([-19.3, face + 0.06], v), 4.7, 5.0, BROWN, BROWN);
    b.slab(
        &block([face - 0.3, face + 1.0], [v[0], -14.6]),
        [7.75, 8.5],
        HOTEL + 180.0,
        0.18,
        TILE,
    );
    let tower = block([-12.9, face + 0.1], [-14.6, -9.3]);
    b.extrude(&tower, 0.0, 10.9, TAN, DECK);
    b.extrude(
        &block([-13.0, face + 0.2], [-14.7, -9.2]),
        8.3,
        8.55,
        BROWN,
        BROWN,
    );
    b.roof(
        at(-10.15, -11.95),
        [7.0, 7.0],
        STREET,
        [10.85, 11.9],
        true,
        [TILE, BROWN],
    );
    let f = &mut kit.fine;
    for v in [-22.8, -21.0, -17.9, -16.0] {
        sash(f, face, v, [0.62, 5.6, 7.1], BROWN);
    }
    sash(f, face + 0.1, -11.95, [0.95, 5.6, 7.2], BROWN);
    for (v, width) in [(-23.1, 1.1), (-21.1, 1.35), (-17.6, 1.35), (-15.8, 1.35)] {
        let outline = arch(width, [0.9, 2.9], width / 2.0);
        f.pane(&outline, on(face, v, HOTEL, 0.03), HOTEL, SHOP);
    }
    let door = |out: f64| on(face + 0.1, -11.95, HOTEL, out);
    f.upright(
        &arch(2.9, [0.0, 2.6], 1.45),
        door(0.0),
        HOTEL,
        0.24,
        RED_BRICK,
    );
    f.pane(&arch(2.0, [0.0, 2.6], 1.0), door(0.14), HOTEL, SHOP);
    let bars = [
        [[-1.0, 2.5], [1.0, 2.5]],
        [[0.0, 0.0], [0.0, 2.5]],
        [[-0.95, 0.0], [-0.95, 2.6]],
        [[0.95, 0.0], [0.95, 2.6]],
    ];
    f.strokes(door(0.16), HOTEL, &bars, 0.09, BAR);
    // Three blind arches under the little tower's eaves, on both its fronts.
    for (facing, u, v) in [(HOTEL, face + 0.1, -11.95), (STREET, -10.15, -9.3)] {
        for step in [-0.75, 0.0, 0.75] {
            let outline: Vec<[f64; 2]> = arch(0.45, [9.1, 9.9], 0.22)
                .iter()
                .map(|&[x, y]| [x + step, y])
                .collect();
            f.pane(&outline, on(u, v, facing, 0.03), facing, BROWN);
        }
    }
    // The end toward the tower, with a plain pair of windows.
    for u in [-17.0, -11.0] {
        let foot = on(u, v[1], STREET, 0.13);
        f.pane(&panel(0.7, 5.6, 7.1), foot, STREET, GLASS);
        f.pane(&arch(1.3, [0.9, 2.9], 0.65), foot, STREET, SHOP);
    }
}
