//! The west side of the closed block of North San Pedro Street: low
//! restaurant fronts and a white and rust apartment house, with strings of
//! bulbs over the street.
//!
//! Sources: the outlines are OpenStreetMap's (ways 158248756, 158248760,
//! 157805308 and 694301933; © OpenStreetMap contributors, ODbL), given here
//! as spans along and across the streets to half a meter. Heights and the
//! rest are by eye from photographs on Wikimedia Commons (category "San Pedro
//! Square"), for shape and color only.

use super::kit::{Finish, Kit, Render, Room};
use super::san_pedro_parts::{at, block, bulbs, glazed, plan, table, up, EAST, SOUTH};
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
    }
}
