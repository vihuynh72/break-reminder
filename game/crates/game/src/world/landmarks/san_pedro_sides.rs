//! The two sides of the closed block of North San Pedro Street: low
//! restaurant fronts and a white and rust apartment house on the west, a
//! garage with a round ramp and small stucco fronts on the east, with strings
//! of bulbs between them.
//!
//! Sources: the outlines are OpenStreetMap's (ways 158248756, 158248760,
//! 157805308 and 694301933 on the west side; relation 14155999 and ways
//! 496342668, 45727893 and 1061223377 on the east; © OpenStreetMap
//! contributors, ODbL), given here as spans along and across the streets to
//! half a meter. Heights and the rest are by eye from photographs on
//! Wikimedia Commons (category "San Pedro Square"), for shape and color only.

use super::kit::{circle, Finish, Kit, Render, Room};
use super::san_pedro_parts::{at, block, bulbs, glazed, plan, table, up, EAST, SOUTH, WEST};
use super::{Landmark, Replace};
use crate::world::buildings::Kind;

pub const WEST_SIDE: Landmark = Landmark {
    name: "San Pedro Square, west side",
    at: (37.336169, -121.894185),
    replaces: &[
        Replace::Containing(37.336130, -121.894156),
        Replace::Containing(37.335380, -121.893865),
    ],
    bounds: [[-50.0, -1.5, -46.0], [76.0, 30.5, 114.0]],
    build: west_side,
};

pub const EAST_SIDE: Landmark = Landmark {
    name: "San Pedro Square, east side",
    // The corner of San Pedro and Santa Clara Streets, across from the
    // Farmers Union Building.
    at: (37.335207, -121.892975),
    replaces: &[Replace::Containing(37.336233, -121.893234)],
    bounds: [[-98.0, -1.5, -212.0], [64.0, 24.0, 4.0]],
    build: east_side,
};

const ROOF: Finish = Finish::Deck(0);
/// The west side's grey brick, white stucco and rust panels.
const GREY_BRICK: Finish = Finish::Brick(0x6B6562);
const WHITE_ROOMS: Finish = Finish::Rendered {
    kind: Kind::Apartment,
    look: 12,
    floor: 3.1,
    ground: 8.0,
    render: Render::Cream,
};
const WHITE: Finish = Finish::Stucco(0xE9E8E4);
const RUST: Finish = Finish::Paint(0x8E3B2C, 0.8, 0.0);
const TAN: Finish = Finish::Stucco(0xCDB184);
const CHARCOAL: Finish = Finish::Stucco(0x34373A);
const STRAW: Finish = Finish::Stucco(0xD8C48E);
const OCHRE: Finish = Finish::Stucco(0xB8965C);
const MAROON: Finish = Finish::Paint(0x55292A, 0.8, 0.0);
const BLACK: Finish = Finish::Paint(0x26282A, 0.6, 0.2);
const RAIL: Finish = Finish::Paint(0x3A3F43, 0.4, 0.2);
const TIMBER: Finish = Finish::Paint(0x7A4A2E, 0.8, 0.0);
const DINING: Finish = Finish::Glass {
    room: Room::Dining,
    tint: 0x20262A,
    floor: 4.0,
    ground: 4.4,
};
const ROOMS: Finish = Finish::Glass {
    room: Room::Residence,
    tint: 0x3A4C55,
    floor: 3.1,
    ground: 8.0,
};
/// The garage's open floors and its ramp's banded drum.
const DECKS: Finish = Finish::Windows {
    kind: Kind::Garage,
    look: 10,
    floor: 3.05,
    ground: 3.8,
};
const DRUM: Finish = Finish::Panels {
    rgb: 0x8C9395,
    size: [2.9, 0.55],
    joint: 0.05,
    tone: 0.3,
};
const CONCRETE: Finish = Finish::Paint(0xB9B7B0, 0.85, 0.0);

/// The west side of the closed street, north to south: cream and charcoal
/// one-storey restaurant fronts under a common cornice with timber fences
/// round their tables, the tan stucco front with a maroon parapet, and the
/// apartment house, white with rust panels over two storeys of grey brick.
/// The cars stop at the fences: the street's middle stays clear.
fn west_side(kit: &mut Kit) {
    let low = plan(&[
        [28.9, -21.9],
        [28.9, -5.9],
        [27.1, -5.9],
        [27.1, 19.0],
        [-34.3, 19.3],
        [-34.6, -11.2],
        [-8.8, -11.3],
        [-8.8, -18.1],
        [9.7, -18.2],
        [9.7, -21.8],
    ]);
    let factory = block([-26.2, 27.4], [22.2, 40.0]);
    let b = &mut kit.body;
    b.extrude(&low, 0.0, 5.8, CONCRETE, ROOF);
    // Fronts a little taller than the roof behind, by house.
    for (us, vs, top, finish) in [
        ([27.9, 29.1], [-21.9, -11.6], 6.9, STRAW),
        ([27.9, 29.1], [-11.6, -5.9], 6.9, STRAW),
        ([26.1, 27.3], [-5.9, 5.2], 6.9, CHARCOAL),
        ([26.1, 27.3], [5.2, 19.0], 6.7, CHARCOAL),
    ] {
        b.extrude(&block(us, vs), 0.0, top, finish, ROOF);
        b.extrude(
            &block([us[1] - 0.1, us[1] + 0.3], [vs[0] + 0.1, vs[1] - 0.1]),
            top - 1.1,
            top - 0.85,
            finish,
            finish,
        );
    }
    b.extrude(&factory, 0.0, 7.4, TAN, ROOF);
    b.extrude(&block([26.4, 27.6], [22.2, 36.0]), 0.0, 8.7, TAN, TAN);
    b.extrude(&block([26.4, 27.7], [36.0, 40.0]), 0.0, 9.3, TAN, MAROON);
    b.extrude(&block([26.3, 27.8], [35.9, 40.1]), 8.3, 9.4, MAROON, MAROON);
    kit.solid(&low);
    kit.solid(&factory);
    apartments(kit);

    let dark = [DINING, BLACK];
    for (u, v, width) in [
        (29.1, -18.6, 4.0),
        (29.1, -13.8, 2.6),
        (29.1, -8.8, 3.6),
        (27.3, -2.6, 4.4),
        (27.3, 2.4, 4.0),
        (27.3, 8.2, 4.8),
        (27.3, 14.8, 5.6),
        (27.6, 25.0, 3.4),
        (27.6, 30.0, 3.4),
        (27.6, 34.0, 2.2),
    ] {
        glazed(kit, up(u, 0.3, v), EAST, [width, 2.9], [4, 3], dark);
    }
    for v in [24.0, 27.6, 31.2, 34.6] {
        for dv in [-0.45, 0.45] {
            glazed(
                kit,
                up(27.6, 5.6, v + dv),
                EAST,
                [0.75, 1.6],
                [1, 2],
                [DINING, MAROON],
            );
        }
    }
    // The timber fences and the tables inside them.
    for (u, [v0, v1]) in [
        (29.1, [-21.0, -15.6]),
        (29.1, [-12.4, -6.4]),
        (27.3, [-5.0, 4.4]),
        (27.3, [6.0, 18.4]),
        (27.6, [23.0, 32.0]),
    ] {
        let outer = 32.4;
        for y in [0.1, 0.4, 0.7] {
            kit.fine.extrude(
                &block([outer - 0.06, outer + 0.06], [v0, v1]),
                y,
                y + 0.24,
                TIMBER,
                TIMBER,
            );
        }
        kit.solid(&block([u, outer + 0.06], [v0, v1]));
        let tables = ((v1 - v0) / 3.4) as u32;
        for k in 0..tables {
            let v = v0 + 1.7 + 3.4 * f64::from(k);
            table(kit, outer - 1.4, v, k % 2 == 0);
        }
    }
    // Bulbs across the street, from front to front.
    for (u, v) in [
        (29.1, -18.0),
        (29.1, -7.0),
        (27.3, 4.6),
        (27.3, 16.4),
        (27.6, 28.0),
        (27.7, 39.4),
        (28.2, 51.0),
        (28.2, 62.6),
    ] {
        bulbs(&mut kit.fine, up(u, 5.6, v), up(46.8, 5.6, v), 0.7);
    }
}

/// The apartment house on the west side: two storeys of grey brick and
/// glass to the street, and five of white stucco with rust panels round
/// its windows set back over them, in wings round a courtyard.
fn apartments(kit: &mut Kit) {
    let base = plan(&[
        [26.9, 40.8],
        [28.2, 48.7],
        [28.2, 70.1],
        [-2.0, 70.2],
        [-3.7, 80.3],
        [-3.7, 95.0],
        [-38.7, 95.3],
        [-50.9, 96.8],
        [-51.4, 41.4],
    ]);
    let wings = [
        ([-6.0, 26.4], [46.0, 69.0]),
        ([-50.2, -32.0], [42.6, 95.6]),
        ([-32.0, -6.0], [42.6, 57.0]),
        ([-32.0, -5.0], [80.6, 94.2]),
    ];
    let b = &mut kit.body;
    b.extrude(&base, 0.0, 8.0, GREY_BRICK, ROOF);
    for (us, vs) in wings {
        b.extrude(&block(us, vs), 8.0, 24.2, WHITE_ROOMS, ROOF);
    }
    // The blank grey stair wall on the street wing's south side, and the
    // white frame round its corner.
    b.extrude(
        &block([2.0, 15.0], [62.0, 69.5]),
        8.0,
        25.8,
        GREY_BRICK,
        ROOF,
    );
    b.extrude(&block([24.0, 26.9], [44.8, 69.6]), 23.6, 24.8, WHITE, ROOF);
    // The rail of the terrace over the shops, and their dark canopy.
    b.extrude(&block([27.9, 28.1], [48.8, 70.0]), 8.0, 9.1, RAIL, RAIL);
    b.extrude(&block([28.0, 29.2], [49.4, 69.4]), 3.9, 4.3, BLACK, BLACK);
    kit.solid(&base);
    let balcony = block([26.4, 27.9], [64.6, 69.0]);
    for k in 0..5 {
        let y = 11.0 + 3.1 * f64::from(k);
        kit.body.extrude(&balcony, y, y + 0.25, BLACK, BLACK);
    }
    for k in 0..5 {
        let y = 8.6 + 3.1 * f64::from(k);
        for j in 0..5 {
            let v = 48.4 + 3.4 * f64::from(j) + if k % 2 == 0 { 0.5 } else { 0.0 };
            if (k + j) % 2 == 0 {
                kit.fine.extrude(
                    &block([26.3, 26.52], [v - 1.4, v + 1.4]),
                    y - 0.3,
                    y + 2.5,
                    RUST,
                    RUST,
                );
            }
            let glass = up(26.52, y, v);
            glazed(kit, glass, EAST, [1.9, 2.0], [2, 1], [ROOMS, BLACK]);
        }
    }
    for (y, height) in [(0.3, 3.4), (4.6, 2.4)] {
        let end = up(25.4, y, 70.1);
        glazed(kit, end, SOUTH, [3.2, height], [3, 2], [DINING, BLACK]);
        for v in [52.4, 59.2, 66.0] {
            glazed(
                kit,
                up(28.2, y, v),
                EAST,
                [5.4, height],
                [5, 2],
                [DINING, BLACK],
            );
        }
        for k in 0..8 {
            let v = 45.3 + 6.8 * f64::from(k);
            let u = -51.45 + 0.5 * (v - 41.4) / 55.4;
            let foot = up(u, y, v);
            glazed(
                kit,
                foot,
                WEST - 0.5,
                [5.4, height],
                [5, 2],
                [DINING, BLACK],
            );
        }
    }
}

/// The east side of the closed street: the ochre offices under a deep black
/// roof on the corner across from the Farmers Union Building, low stucco
/// shops, and the public garage with its ramp in a round drum at the corner
/// of Saint John Street.
fn east_side(kit: &mut Kit) {
    let offices = block([9.2, 35.9], [-14.4, 0.6]);
    let wing = block([9.2, 35.9], [-21.6, -14.4]);
    let garage = plan(&[[9.0, -68.4], [67.8, -68.9], [66.9, -195.0], [8.0, -194.4]]);
    let inner = block([35.9, 68.4], [-68.8, 0.2]);
    let ramp = at(27.7, -204.6);
    let b = &mut kit.body;
    b.extrude(&offices, 0.0, 12.4, OCHRE, ROOF);
    b.extrude(&wing, 0.0, 8.6, OCHRE, ROOF);
    b.extrude(&block([7.9, 37.0], [-15.6, 1.9]), 12.4, 13.1, BLACK, BLACK);
    b.extrude(&block([8.2, 36.6], [-22.4, -14.4]), 8.6, 9.1, BLACK, BLACK);
    b.extrude(&block([8.8, 36.0], [-14.4, 1.0]), 3.6, 4.3, BLACK, BLACK);
    for (vs, height, finish) in [
        ([-36.0, -21.6], 6.0, STRAW),
        ([-45.6, -36.0], 8.6, WHITE),
        ([-55.8, -45.6], 6.4, TAN),
        ([-68.4, -55.8], 6.8, CHARCOAL),
    ] {
        let shop = block([9.1, 35.9], vs);
        b.extrude(&shop, 0.0, height, finish, ROOF);
    }
    // The garage's part behind the shops, as tall as the rest.
    b.extrude(&inner, 0.0, 16.0, DECKS, ROOF);
    b.extrude(&garage, 0.0, 16.0, DECKS, ROOF);
    b.cylinder(ramp, 11.3, 0.0, 17.4, DRUM, CONCRETE);
    b.cylinder(ramp, 11.45, 12.6, 13.1, CONCRETE, CONCRETE);
    b.cylinder(ramp, 11.45, 16.4, 17.5, CONCRETE, CONCRETE);
    for (us, vs, top) in [
        ([8.8, 12.6], [-74.4, -68.2], 18.1),
        ([7.8, 11.7], [-194.6, -188.0], 18.9),
        ([60.2, 63.4], [-195.2, -191.0], 21.4),
    ] {
        b.extrude(&block(us, vs), 0.0, top, CONCRETE, ROOF);
    }
    // The shops stand wall to wall.
    let shops = block([9.1, 35.9], [-68.4, -21.6]);
    for outline in [&offices, &wing, &shops, &garage, &inner] {
        kit.solid(outline);
    }
    kit.solid(&circle(ramp, 11.3, 24));

    let dark = [DINING, BLACK];
    for v in [-18.0, -11.6, -7.4, -3.2] {
        glazed(kit, up(9.2, 0.4, v), WEST, [3.0, 2.8], [2, 2], dark);
        glazed(kit, up(9.2, 5.4, v), WEST, [1.1, 2.2], [1, 2], dark);
    }
    for u in [12.0, 17.0, 22.0, 27.0, 32.0] {
        glazed(kit, up(u, 0.4, 0.6), SOUTH, [3.4, 2.8], [3, 2], dark);
        glazed(kit, up(u, 5.4, 0.6), SOUTH, [2.2, 2.0], [2, 1], dark);
        glazed(kit, up(u, 9.0, 0.6), SOUTH, [2.2, 2.0], [2, 1], dark);
    }
    for v in [-11.6, -7.4, -3.2] {
        glazed(kit, up(9.2, 9.0, v), WEST, [1.1, 2.2], [1, 2], dark);
    }
    for v in [-25.2, -32.0, -40.8, -48.2, -53.0, -59.0, -65.0] {
        glazed(kit, up(9.1, 0.3, v), WEST, [3.8, 3.0], [4, 2], dark);
    }
}
