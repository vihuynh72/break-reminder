//! The mouth of San Pedro Square on West Santa Clara Street, the block of
//! North San Pedro Street that is closed to cars: the white Farmers Union
//! Building, the red brick house behind it, and the apartments and the Lyndon
//! Building to its west.
//!
//! Sources: the outlines are OpenStreetMap's (ways 158248773, 158248748,
//! 45728162 and 45728076; © OpenStreetMap contributors, ODbL), given here as
//! spans along and across the streets to a tenth of a meter. Heights are its
//! roof elevation `ele` less the ground's, where it has them. The heights of
//! floors and the rest are by eye from photographs on Wikimedia Commons
//! (category "San Pedro Square"), for shape and color only.

use super::kit::{arch, rect, Finish, Kit, Render, Shapes};
use super::san_pedro_parts::{
    at, block, bulbs, glazed, lettering, plan, spread, up, Letter, BRICK, DARK, DINING, EAST,
    FLAT_ROOF, NORTH, ROOMS, SOUTH, TERRACOTTA, WEST, WHITE_FRAME,
};
use super::trim::bands;
use super::{Landmark, Replace};
use crate::world::buildings::Kind;

pub const SAN_PEDRO_SQUARE: Landmark = Landmark {
    name: "San Pedro Square",
    // The middle of the street's mouth.
    at: (37.335207, -121.892975),
    // The map has the whole corner as one building of this name.
    replaces: &[Replace::Named("San Pedro Square Apartments")],
    bounds: [[-88.0, -1.5, -58.0], [9.0, 22.0, 44.0]],
    build: square,
};

/// The signs' letters and their sides.
const LETTER: Finish = Finish::Paint(0xF4F4F0, 0.5, 0.0);
const LETTER_SIDE: Finish = Finish::Paint(0x2B2A2C, 0.6, 0.2);
const TEAL: Finish = Finish::Paint(0x2F8F8A, 0.7, 0.0);
/// The Farmers Union's white stucco, brown shop fronts, frieze and tile.
const STUCCO: Finish = Finish::Stucco(0xEDEBE4);
const MAROON: Finish = Finish::Stucco(0x66332C);
const FRIEZE: Finish = Finish::Panels {
    rgb: 0xA99F86,
    size: [0.3, 0.3],
    joint: 0.03,
    tone: 0.5,
};
const CLAY: Finish = Finish::Tile(0xA8573F);
const AWNING: Finish = Finish::Paint(0x5B3F34, 0.9, 0.0);
const TIMBER: Finish = Finish::Paint(0x9C5F38, 0.8, 0.0);
const TAN: Finish = Finish::Paint(0xBFB299, 0.7, 0.0);
const GOLD: Finish = Finish::Paint(0xB79A5A, 0.5, 0.4);
const IRON: Finish = Finish::Paint(0xC58F7C, 0.7, 0.2);

fn square(kit: &mut Kit) {
    farmers_union(kit);
    brick_house(kit);
    behind(kit);
}

/// The Farmers Union Building: three storeys of white stucco under a frieze
/// of patterned tile, set back behind one-storey shop fronts, brown toward
/// Santa Clara Street and white with a gable and teal trim to the north.
fn farmers_union(kit: &mut Kit) {
    const FACE: f64 = -11.0;
    const FRONT: f64 = -8.3;
    let main = plan(&[
        [-16.4, -0.6],
        [FACE, -0.6],
        [FACE, -44.6],
        [-29.2, -44.6],
        [-29.2, -35.9],
        [-16.4, -35.9],
    ]);
    let west = block([-32.9, -16.4], [-35.9, -2.6]);
    let b = &mut kit.body;
    b.extrude(&west, 0.0, 11.7, STUCCO, FLAT_ROOF);
    bands(b, &west, [11.7, 12.0], 0.7, -0.35, CLAY);
    b.extrude(&main, 0.0, 13.3, STUCCO, FLAT_ROOF);
    bands(b, &main, [13.3, 13.6], 0.7, -0.35, CLAY);
    bands(b, &main, [12.05, 12.95], 0.12, 0.6, FRIEZE);
    bands(b, &main, [11.7, 11.9], 0.2, -0.1, TEAL);
    let brown = block([FACE, FRONT], [-21.5, 2.4]);
    let corner = block([-32.9, FACE], [-0.6, 2.4]);
    let white = block([FACE, FRONT], [-44.6, -21.5]);
    b.extrude(&brown, 0.0, 4.4, MAROON, FLAT_ROOF);
    b.extrude(&corner, 0.0, 4.4, MAROON, FLAT_ROOF);
    b.extrude(&white, 0.0, 4.6, STUCCO, FLAT_ROOF);
    // Tile over the shops, and a gable with an arched window in each half.
    b.slab(
        &block([FACE, FRONT + 0.3], [-21.5, -3.0]),
        [4.45, 5.3],
        WEST,
        0.18,
        CLAY,
    );
    b.slab(
        &block([FACE, FRONT + 0.3], [-44.6, -21.7]),
        [4.65, 5.4],
        WEST,
        0.18,
        CLAY,
    );
    b.gabled(at(-9.6, -9.0), [2.8, 6.2], EAST, [4.4, 6.3], MAROON, CLAY);
    b.gabled(at(-9.6, -33.0), [2.8, 7.4], EAST, [4.6, 6.8], STUCCO, CLAY);
    b.extrude(
        &block([FRONT - 0.1, FRONT + 0.12], [-44.6, -21.6]),
        4.2,
        4.5,
        TEAL,
        TEAL,
    );
    // The blade sign on the corner.
    b.extrude(
        &block([-12.3, -11.9], [-0.6, 0.8]),
        6.0,
        11.2,
        LETTER_SIDE,
        LETTER_SIDE,
    );
    for outline in [&main, &west, &brown, &corner, &white] {
        kit.solid(outline);
    }

    let f = &mut kit.fine;
    f.pane(
        &arch(3.0, [0.0, 0.7], 1.2),
        up(-8.18, 3.4, -9.0),
        EAST,
        DINING,
    );
    f.pane(
        &arch(3.2, [0.0, 0.6], 1.6),
        up(-8.18, 3.6, -33.0),
        EAST,
        TEAL,
    );
    f.pane(
        &arch(2.8, [0.0, 0.6], 1.4),
        up(-8.16, 3.65, -33.0),
        EAST,
        DINING,
    );
    f.frustum(at(-8.8, 1.9), [0.18, 0.32], [4.4, 5.2], 8, [MAROON; 2]);
    // The parapet sweeping up to the wall, and the arches along the street.
    let sweep = [
        [-12.6, 4.4],
        [-9.3, 4.4],
        [-10.6, 4.7],
        [-11.6, 5.3],
        [-12.2, 6.0],
        [-12.6, 6.0],
    ];
    f.upright(&sweep, up(0.0, 0.0, 2.2), SOUTH, 0.3, MAROON);
    for u in [-14.6, -19.2, -23.8, -28.4] {
        f.pane(&arch(2.7, [0.0, 2.0], 1.2), up(u, 0.3, 2.42), SOUTH, DARK);
        f.pane(&arch(2.3, [0.0, 1.9], 1.0), up(u, 0.4, 2.44), SOUTH, DINING);
    }
    f.bar(up(-13.4, 13.3, -4.0), up(-13.4, 20.5, -4.0), 0.1, LETTER);
    // The name up the blade sign, read from its foot.
    let blade: Vec<Letter> = spread("THE FARMERS UNION", [6.3, 10.9], 0.0, 0.3)
        .into_iter()
        .map(|l| Letter {
            foot: [0.19, l.foot[0]],
            lean: -90.0,
            ..l
        })
        .collect();
    lettering(f, up(-11.88, 0.0, 0.1), EAST, &blade, 0.05, GOLD);
    lettering(f, up(-12.32, 0.0, 0.1), WEST, &blade, 0.05, GOLD);

    let room = [ROOMS, DARK];
    for y in [5.9, 9.1] {
        for v in [
            -3.0, -6.6, -12.4, -16.0, -19.6, -24.0, -27.6, -31.2, -36.8, -40.0, -43.0,
        ] {
            glazed(kit, up(FACE, y, v), EAST, [1.25, 1.9], [1, 2], room);
        }
        glazed(kit, up(-14.0, y, -0.6), SOUTH, [1.25, 1.9], [1, 2], room);
        for u in [-18.6, -22.2, -25.8, -29.4] {
            glazed(kit, up(u, y, -2.6), SOUTH, [1.25, 1.9], [1, 2], room);
        }
    }
    for (v, frame) in [
        (-19.4, DARK),
        (-15.0, DARK),
        (-9.0, DARK),
        (-3.6, DARK),
        (-0.2, DARK),
        (-42.0, WHITE_FRAME),
        (-38.6, WHITE_FRAME),
        (-33.0, TEAL),
        (-27.6, WHITE_FRAME),
        (-24.0, WHITE_FRAME),
    ] {
        glazed(
            kit,
            up(FRONT, 0.4, v),
            EAST,
            [2.8, 2.5],
            [3, 3],
            [DINING, frame],
        );
    }
    let f = &mut kit.fine;
    for v in [-19.4, -15.0, -9.0, -3.6] {
        f.slab(
            &block([FRONT, FRONT + 1.2], [v - 1.9, v + 1.9]),
            [2.95, 3.4],
            WEST,
            0.1,
            AWNING,
        );
    }
    for v in [-9.6, -29.6] {
        fire_escape(f, FACE, v);
    }
    for span in [[-44.2, -37.4], [-29.0, -22.4]] {
        pergola(kit, FRONT, span);
    }
}

/// An iron fire escape on the wall at `u` facing San Pedro Street: a
/// landing under each upper floor's window and a flight between them.
fn fire_escape(f: &mut Shapes, u: f64, v: f64) {
    for y in [5.7, 8.9] {
        f.extrude(
            &block([u, u + 1.1], [v - 1.5, v + 1.5]),
            y,
            y + 0.08,
            IRON,
            IRON,
        );
        for h in [0.5, 1.0] {
            let rail = |v: f64| up(u + 1.07, y + h, v);
            f.bar(rail(v - 1.5), rail(v + 1.5), 0.05, IRON);
        }
    }
    for du in [0.5, 1.0] {
        f.bar(
            up(u + du, 5.7, v - 1.2),
            up(u + du, 8.9, v + 1.2),
            0.07,
            IRON,
        );
    }
    f.bar(up(u + 0.1, 8.9, v), up(u + 0.1, 13.9, v), 0.07, IRON);
}

/// A timber pergola over pavement tables, `span` m along the front at `u`,
/// behind a low white wall. The car stops at it: it stands on the pavement,
/// clear of the street's middle.
fn pergola(kit: &mut Kit, u: f64, [v0, v1]: [f64; 2]) {
    let outer = u + 2.3;
    let f = &mut kit.fine;
    for v in [v0, (v0 + v1) / 2.0, v1] {
        f.extrude(
            &rect(at(outer, v), [0.2, 0.2], EAST),
            0.0,
            2.9,
            TIMBER,
            TIMBER,
        );
    }
    f.extrude(
        &block([outer - 0.1, outer + 0.1], [v0 - 0.3, v1 + 0.3]),
        2.9,
        3.2,
        TIMBER,
        TIMBER,
    );
    f.slab(
        &block([u, outer + 0.3], [v0 - 0.3, v1 + 0.3]),
        [3.2, 3.4],
        WEST,
        0.08,
        AWNING,
    );
    f.extrude(
        &block([outer - 0.08, outer + 0.08], [v0, v1]),
        0.0,
        0.95,
        LETTER,
        TIMBER,
    );
    bulbs(f, up(outer, 2.8, v0), up(outer, 2.8, v1), 0.15);
    kit.solid(&block([u, outer + 0.1], [v0, v1]));
}

/// The two-storey red brick house north of the Farmers Union: small arched
/// windows under a terracotta cornice, a glazed lean-to where its front
/// steps back, and the tall tan sign.
fn brick_house(kit: &mut Kit) {
    let house = plan(&[
        [-29.2, -44.6],
        [-8.3, -44.6],
        [-8.3, -54.7],
        [-11.0, -54.7],
        [-11.0, -66.5],
        [-29.2, -66.5],
    ]);
    let lean_to = block([-11.0, -8.3], [-66.5, -54.7]);
    let b = &mut kit.body;
    b.extrude(&house, 0.0, 8.6, BRICK, FLAT_ROOF);
    bands(b, &house, [7.9, 8.4], 0.4, -0.2, TERRACOTTA);
    b.sloped(&lean_to, 0.0, [2.7, 3.9], WEST, DINING, DARK);
    b.extrude(&block([-10.9, -9.5], [-66.2, -65.8]), 3.95, 10.8, TAN, TAN);
    kit.solid(&house);
    kit.solid(&lean_to);
    let f = &mut kit.fine;
    for (u, v) in [
        (-8.3, -46.6),
        (-8.3, -49.7),
        (-8.3, -52.8),
        (-11.0, -56.8),
        (-11.0, -60.2),
        (-11.0, -63.4),
    ] {
        f.pane(
            &arch(1.1, [0.0, 1.4], 0.3),
            up(u + 0.02, 5.2, v),
            EAST,
            DARK,
        );
    }
    let name: Vec<Letter> = "FARMERS UNION"
        .chars()
        .enumerate()
        .map(|(k, c)| Letter {
            c,
            foot: [0.0, 10.05 - 0.48 * k as f64],
            lean: 0.0,
            height: 0.4,
            stretch: 1.0,
        })
        .collect();
    for (facing, v) in [(SOUTH, -65.78), (NORTH, -66.22)] {
        lettering(f, up(-10.2, 0.0, v), facing, &name, 0.07, DARK);
    }
    glazed(
        kit,
        up(-8.3, 0.4, -49.7),
        EAST,
        [8.4, 2.6],
        [6, 2],
        [DINING, DARK],
    );
}

/// The apartments west of the Farmers Union and the Lyndon Building at the
/// corner beyond, plain: they are seen past it from Santa Clara Street.
fn behind(kit: &mut Kit) {
    const APARTMENTS: Finish = Finish::Rendered {
        kind: Kind::Apartment,
        look: 82,
        floor: 3.0,
        ground: 4.2,
        render: Render::Terracotta,
    };
    const SHOPS: Finish = Finish::Windows {
        kind: Kind::Mixed,
        look: 0,
        floor: 4.2,
        ground: 4.6,
    };
    let apartments = plan(&[
        [-55.8, 2.4],
        [-32.9, 2.4],
        [-32.9, -35.9],
        [-29.2, -35.9],
        [-29.2, -47.9],
        [-37.5, -47.9],
        [-37.5, -29.3],
        [-55.8, -29.3],
    ]);
    let lyndon = plan(&[
        [-78.3, 2.4],
        [-55.8, 2.4],
        [-55.8, -36.9],
        [-57.5, -36.9],
        [-57.5, -35.2],
        [-78.0, -35.2],
    ]);
    kit.body
        .extrude(&apartments, 0.0, 13.2, APARTMENTS, FLAT_ROOF);
    kit.body.extrude(&lyndon, 0.0, 9.4, SHOPS, FLAT_ROOF);
    kit.solid(&apartments);
    kit.solid(&lyndon);
}
