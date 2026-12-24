//! One South Market, Santa Clara and Market Streets: a tower of 22 floors of
//! navy glass patched with turquoise, stepping down to a lower block on San
//! Pedro Street. Mint strips three floors tall climb the long side they
//! share to the south-east, a stack of dark balconies is cut into it and
//! into the Santa Clara Street side, and a red line runs up Market Street
//! from the canopy over the door. The old brick block on Post Street, which the map
//! draws as part of the tower, is drawn with it.
//!
//! Sources: the outlines and heights are OpenStreetMap's (ways 338746229,
//! 496341440, 396473530 and 158248767; © OpenStreetMap contributors, ODbL),
//! simplified to half a meter. The rest is by eye from photographs on
//! Wikimedia Commons, for shape and color only; none shows the yard's deck
//! or the brick block, which are plain here.

use super::kit::{Finish, Kit};
use super::tower::{
    entrance, mirror, strip, wall_pane, walls, windows, Bay, Tower, DARK, GLASS_RAIL, LOBBY, ROOF,
    SHOP,
};
use super::{Landmark, Replace};

pub const ONE_SOUTH_MARKET: Landmark = Landmark {
    name: "One South Market",
    // South of the map tiles' edge, which its north side crosses.
    at: (37.3348, -121.8922),
    replaces: &[Replace::Named("One South Market")],
    bounds: [[-46.0, -1.5, -57.0], [54.0, 75.0, 56.0]],
    build,
};

const SITE: [[f64; 2]; 4] = [[-43.5, -24.4], [-9.4, 34.6], [40.5, 4.3], [6.7, -53.5]];
/// The brick block on Post Street.
const POST: [[f64; 2]; 7] = [
    [1.7, 54.2],
    [20.3, 44.1],
    [52.7, 24.5],
    [40.5, 4.3],
    [15.4, 19.5],
    [20.1, 27.4],
    [-5.2, 42.7],
];
/// Both have their sides to San Pedro Street, the south-east, Market Street
/// and Santa Clara Street, in that order.
const TALL: [[f64; 2]; 4] = [[-32.6, -30.7], [-17.3, -5.5], [21.3, -28.5], [6.7, -53.5]];
const LOW: [[f64; 2]; 4] = [[-43.5, -24.4], [-28.6, 1.3], [-17.3, -5.5], [-32.6, -30.7]];

const FROM: f64 = 6.0;
const FLOOR: f64 = 3.15;
/// The lower block's floors, and how far along the tower's south-east side
/// its balconies are: the turquoise is thick over the one and past the other.
const LOW_FLOORS: usize = 14;
const STACK: [f64; 2] = [28.6, 31.6];
const NAVY: u32 = 0x2F5C98;

const TURQUOISE: Finish = Finish::Paint(0x2FA4C0, 0.25, 0.2);
const BRIGHT: Finish = Finish::Paint(0x5CC6DC, 0.25, 0.2);
const STEEL: Finish = Finish::Paint(0x3F80C2, 0.25, 0.2);
const WINDOW: Finish = Finish::Paint(0x122A50, 0.35, 0.0);
const MINT: Finish = Finish::Paint(0xBCF0E6, 0.35, 0.0);
const RED: Finish = Finish::Paint(0xC23A34, 0.5, 0.0);

fn build(kit: &mut Kit) {
    foot(kit);
    let block = |plan, floors, top, bays| Tower {
        plan,
        from: FROM,
        floors,
        floor: FLOOR,
        top,
        walls: mirror(NAVY, FLOOR, FROM),
        slab: Finish::Paint(0x9AA4AC, 0.7, 0.0),
        rail: GLASS_RAIL,
        lining: DARK,
        frame: Some((
            Finish::Ink {
                rgb: 0x9DB2C8,
                under: NAVY,
                rough: 0.4,
                metal: 0.2,
            },
            [0.16, 0.08, 1.65],
        )),
        bays,
    };
    let stack = |side, along| Bay {
        side,
        along,
        depth: 1.7,
        every: 1,
        first: 0,
    };
    let stacks = [stack(1, STACK), stack(3, [13.9, 16.9])];
    let tall = block(&TALL, 21, 73.0, &stacks);
    let low = block(&LOW, LOW_FLOORS, 51.0, &[]);
    tall.build(kit);
    low.build(kit);
    // The south-east balconies stop where the lower block does.
    let shut = strip(
        proud(&tall, 1, STACK, 0.06),
        [0.0, STACK[1] - STACK[0]],
        1.76,
    );
    let low_top = FROM + LOW_FLOORS as f64 * FLOOR - 0.3;
    kit.body.extrude(&shut, low_top, 73.0, tall.walls, ROOF);

    // Each face from the lowest floor that shows over what stands before it.
    for (tower, side, first) in [
        (&tall, 0, LOW_FLOORS),
        (&tall, 1, 0),
        (&tall, 2, 0),
        (&tall, 3, 0),
        (&low, 0, 0),
        (&low, 1, 0),
        (&low, 3, 0),
    ] {
        patches(kit, tower, side, first);
    }
    // The mint strips: how far along, how wide, and the floor they start on.
    let on_low = [(3.9, 1.6, 7), (2.7, 1.6, 0), (9.9, 0.6, 11), (9.1, 0.6, 4)];
    let on_tall = [
        (2.6, 0.6, 8),
        (1.8, 0.6, 1),
        (6.6, 1.5, 11),
        (6.1, 1.5, 4),
        (12.6, 1.5, 7),
        (12.4, 1.5, 0),
        (21.0, 0.6, 7),
        (21.0, 0.6, 0),
        (24.4, 0.6, 10),
        (24.6, 0.6, 3),
    ];
    for (tower, strips) in [(&low, &on_low[..]), (&tall, &on_tall[..])] {
        for &(from, width, floor) in strips {
            let climb = tower.block(1, [from, from + width], -0.1);
            let y = FROM + f64::from(floor) * FLOOR;
            kit.signature
                .extrude(&climb, y, y + 3.4 * FLOOR, MINT, MINT);
        }
    }
    // Market Street: the red line, the canopy it comes from, and small
    // balconies near the corner, by how far along and on which floor.
    let line = tall.block(2, [7.2, 7.6], -0.3);
    kit.signature.extrude(&line, 4.8, 38.0, RED, RED);
    let canopy = tall.block(2, [-3.6, 7.6], -2.8);
    kit.body.extrude(&canopy, 4.4, 4.8, RED, RED);
    for (from, floor) in [
        (23.4, 1),
        (17.6, 3),
        (23.4, 4),
        (19.8, 6),
        (17.6, 8),
        (23.4, 8),
        (22.4, 11),
        (19.8, 12),
        (17.6, 14),
        (23.4, 14),
        (19.8, 17),
    ] {
        let rail = tall.block(2, [from, from + 1.7], -0.45);
        let y = FROM + f64::from(floor) * FLOOR;
        kit.fine.extrude(&rail, y, y + 1.1, GLASS_RAIL, GLASS_RAIL);
    }
}

/// The wall over `along` m of one side, moved `out` m from it.
fn proud(tower: &Tower, side: usize, along: [f64; 2], out: f64) -> [[f64; 2]; 2] {
    let [.., q, p] = tower.block(side, along, -out);
    [p, q]
}

/// Panels of other blues and dark windows scattered over one side, the same
/// every time.
fn patches(kit: &mut Kit, tower: &Tower, side: usize, first: usize) {
    let (_, _, length, _) = tower.side(side);
    // Proud of the frame's lines, which would cross them.
    let wall = proud(tower, side, [0.0, length], 0.03);
    let columns = (length / 1.65).round() as usize;
    for (floor, column) in (first..tower.floors).flat_map(|f| (0..columns).map(move |c| (f, c))) {
        let across = [column, column + 1].map(|c| c as f64 / columns as f64);
        let [u, v] = across.map(|share| share * length);
        let opens = |b: &Bay| {
            let shut = side == 1 && floor >= LOW_FLOORS;
            b.side == side && !shut && v > b.along[0] && u < b.along[1]
        };
        if tower.bays.iter().any(opens) {
            continue;
        }
        let thick =
            tower.floors > LOW_FLOORS && (side != 1 || floor >= LOW_FLOORS || u >= STACK[1]);
        let mixed = ((floor * 97 + column * 4 + side) as u64)
            .wrapping_mul(0x9E37_79B9_7F4A_7C15)
            .rotate_left(23)
            .wrapping_mul(0xBF58_476D_1CE4_E5B9);
        let (fine, paint) = match (mixed >> 40) % 13 {
            0 | 1 => (false, TURQUOISE),
            2 | 3 if thick => (false, BRIGHT),
            4 | 5 if thick => (true, STEEL),
            6..=8 => (true, WINDOW),
            _ => continue,
        };
        let shapes = if fine {
            &mut kit.fine
        } else {
            &mut kit.signature
        };
        let y = FROM + floor as f64 * FLOOR;
        wall_pane(shapes, wall, across, [y + 0.12, y + FLOOR - 0.1], paint);
    }
}

/// The glass ground floor, the deck in the yard behind it and the brick
/// block beyond.
fn foot(kit: &mut Kit) {
    kit.solid(&SITE);
    kit.solid(&POST);
    let steel = Finish::Paint(0x6C7780, 0.5, 0.2);
    kit.body.extrude(&SITE, 0.0, FROM, steel, ROOF);
    for wall in walls(&SITE) {
        windows(&mut kit.fine, wall, [0.4, 3.4], [3.9, 4.4], LOBBY);
        windows(&mut kit.fine, wall, [3.7, 5.6], [3.9, 4.4], STEEL);
    }
    entrance(kit, [SITE[2], SITE[3]], 0.61);
    let concrete = Finish::Paint(0xB3AA9A, 0.85, 0.0);
    let [west, south, east] = [[-28.6, 1.3], SITE[1], SITE[2]];
    for (wall, length) in [
        ([west, south], 38.4),
        ([south, east], 58.4),
        ([east, TALL[2]], 38.0),
    ] {
        let parapet = strip(wall, [0.0, length], 0.4);
        kit.body
            .extrude(&parapet, FROM, FROM + 1.2, concrete, concrete);
    }
    let brick = Finish::Brick(0x9A5F4C);
    kit.body.extrude(&POST, 0.0, 9.8, brick, ROOF);
    for wall in walls(&POST) {
        windows(&mut kit.fine, wall, [0.6, 3.6], [3.2, 4.4], SHOP);
        windows(&mut kit.fine, wall, [5.4, 7.8], [1.4, 3.0], LOBBY);
    }
}
