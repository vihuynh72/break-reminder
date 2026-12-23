//! The Miro towers, on East Santa Clara Street between 4th and 5th Streets
//! beside City Hall: two staggered towers of 28 floors in silver-blue glass
//! with a pale line at every floor and terraces cut into them, some on
//! every other floor in a checkerboard, warm wood inside; a dark cornice on
//! the west tower, a dark roof standing clear of the east one; glass
//! between white bands over shops on columns joining their feet. The public
//! garage at 4th and Saint John Streets, on the same block, is drawn with
//! them.
//!
//! Sources: the outlines and floors are OpenStreetMap's (ways 936575129,
//! 936575130, 1097897792 and 34852437; © OpenStreetMap contributors, ODbL),
//! simplified to half a meter; it and Wikipedia's list of the city's
//! tallest buildings give the towers 90.8 m. The architects' page describes
//! the checkerboard. The rest is by eye from photographs on Wikimedia
//! Commons, for shape and color only.

use super::kit::{bearing, inset, rect, stations, Finish, Kit, Room};
use super::tower::{entrance, mirror, wall_pane, walls, Bay, Tower, DARK, GLASS_RAIL, ROOF, SHOP};
use super::trim::curtain;
use super::{Landmark, Replace};
use crate::world::buildings::Kind;

pub const MIRO_TOWERS: Landmark = Landmark {
    name: "Miro towers",
    at: (37.3383, -121.8872),
    // One unnamed block in the map, garage and all.
    replaces: &[Replace::Containing(37.3383, -121.8872)],
    bounds: [[-83.0, -1.5, -102.0], [58.0, 95.0, 53.0]],
    build,
};

/// The tops of the podium's shops and of the podium, and the height the
/// towers' floors start at, over a dark recess.
const SHOPS: f64 = 5.5;
const PODIUM_TOP: f64 = 14.2;
const FROM: f64 = 16.0;
const FLOOR: f64 = 3.05;
const FLOORS: usize = 24;
const TOP: f64 = 90.8;

const TINT: u32 = 0x8FB4DC;
const PALE: Finish = Finish::Paint(0xE2E5E5, 0.6, 0.1);
const FRAME: Finish = Finish::Ink {
    rgb: 0xE2E5E5,
    under: TINT,
    rough: 0.5,
    metal: 0.2,
};
/// The terraces' side walls.
const WOOD: Finish = Finish::Paint(0xA9683E, 0.7, 0.0);

const WEST: [[f64; 2]; 8] = [
    [-46.9, -6.1],
    [-42.7, 5.9],
    [-28.3, 30.5],
    [-1.4, 7.8],
    [0.0, 5.9],
    [0.3, 3.1],
    [-9.0, -25.4],
    [-20.5, -22.0],
];
const EAST: [[f64; 2]; 8] = [
    [29.5, -31.2],
    [7.7, -14.2],
    [5.1, -10.0],
    [5.3, -7.6],
    [19.7, 26.9],
    [43.5, 12.7],
    [53.2, 3.7],
    [37.8, -22.6],
];
/// Round both towers and the retail floors between them.
const PODIUM: [[f64; 2]; 12] = [
    [-46.9, -6.1],
    [-42.7, 5.9],
    [-17.1, 49.9],
    [19.7, 26.9],
    [43.5, 12.7],
    [53.2, 3.7],
    [37.8, -22.6],
    [29.5, -31.2],
    [18.5, -49.6],
    [-11.1, -31.8],
    [-9.0, -25.4],
    [-20.5, -22.0],
];
const GARAGE: [[f64; 2]; 6] = [
    [-78.8, -55.3],
    [-49.5, -8.0],
    [16.6, -46.8],
    [20.4, -53.6],
    [-7.1, -99.8],
    [-37.2, -80.3],
];

/// What stands in the recess under each tower, about 2 m behind its walls.
const WEST_CORE: [[f64; 2]; 6] = [
    [-44.0, -5.0],
    [-40.7, 5.2],
    [-27.8, 27.4],
    [-2.6, 6.0],
    [-10.4, -22.8],
    [-19.8, -19.8],
];
const EAST_CORE: [[f64; 2]; 7] = [
    [29.6, -28.6],
    [8.6, -12.2],
    [7.4, -8.2],
    [20.8, 24.0],
    [42.4, 11.0],
    [50.6, 3.4],
    [36.2, -21.2],
];
/// The roof over the north part of the east tower.
const CANOPY: [[f64; 2]; 5] = [
    [29.6, -28.4],
    [6.6, -11.0],
    [16.9, 15.8],
    [44.4, 4.6],
    [37.0, -20.4],
];

/// Terraces on every other floor, from the lowest or the next.
const fn check(side: usize, along: [f64; 2], first: usize) -> Bay {
    Bay {
        side,
        along,
        depth: 2.2,
        every: 2,
        first,
    }
}

/// Terraces on every floor.
const fn stack(side: usize, along: [f64; 2]) -> Bay {
    Bay {
        side,
        along,
        depth: 2.2,
        every: 1,
        first: 0,
    }
}

/// Each tower's terraces by the side they are cut in: the west tower's side
/// 1 is on 4th Street and 2 on Santa Clara Street, the east tower's 3 looks
/// down Santa Clara Street, 4 is on it, and 6 looks to City Hall.
const WEST_BAYS: [Bay; 7] = [
    check(1, [15.5, 19.5], 1),
    check(2, [2.0, 8.0], 0),
    check(2, [8.0, 14.0], 1),
    check(2, [14.0, 20.0], 0),
    check(2, [20.0, 26.0], 1),
    check(2, [26.0, 32.0], 0),
    check(7, [12.0, 17.0], 1),
];
const EAST_BAYS: [Bay; 10] = [
    check(0, [10.0, 15.0], 0),
    check(3, [14.0, 18.5], 0),
    check(3, [18.5, 24.0], 1),
    stack(3, [28.0, 36.8]),
    check(4, [12.0, 17.0], 0),
    check(4, [17.0, 22.0], 1),
    stack(6, [0.6, 6.6]),
    check(6, [6.6, 10.4], 0),
    check(6, [20.0, 23.8], 1),
    stack(6, [23.8, 29.8]),
];

fn build(kit: &mut Kit) {
    podium(kit);
    let tower = |plan, bays| Tower {
        plan,
        from: FROM,
        floors: FLOORS,
        floor: FLOOR,
        top: TOP,
        walls: mirror(TINT, FLOOR, FROM),
        slab: PALE,
        rail: GLASS_RAIL,
        lining: WOOD,
        frame: Some((FRAME, [0.34, 0.16, 2.3])),
        bays,
    };
    let west = tower(&WEST, &WEST_BAYS);
    let east = tower(&EAST, &EAST_BAYS);
    for (tower, core) in [(&west, &WEST_CORE[..]), (&east, &EAST_CORE)] {
        kit.body.extrude(core, PODIUM_TOP, FROM, DARK, DARK);
        tower.build(kit);
    }
    // Pale fins beside dark glass up the north end of the east tower's long
    // side, and the small windows that open, in columns.
    let (a, _, _, facing) = east.side(3);
    let fins: Vec<_> = (0..5)
        .map(|k| 1.2 + 2.6 * f64::from(k))
        .map(|u| [[u, FROM], [u, TOP - 1.6]])
        .collect();
    kit.fine.strokes([a.x, 0.0, a.y], facing, &fins, 0.7, FRAME);
    for (tower, side, column) in [
        (&west, 1, 4.0),
        (&west, 1, 22.0),
        (&west, 1, 26.0),
        (&east, 4, 6.0),
    ] {
        let [p, q, ..] = tower.block(side, [column, column + 0.9], -0.02);
        for k in 0..FLOORS {
            let y = FROM + k as f64 * FLOOR + 1.0;
            wall_pane(&mut kit.fine, [p, q], [0.0, 1.0], [y, y + 1.3], DARK);
        }
    }
    // The west tower's cornice over Santa Clara Street, and the roof that
    // stands on louvres over the east one.
    let cornice = west.block(2, [-0.4, 35.6], -1.8);
    kit.body.extrude(&cornice, 89.6, 91.8, DARK, DARK);
    let louvres = Finish::Slats(0x6A6F72, 0.5, 0.3);
    kit.body
        .extrude(&inset(&CANOPY, 2.5), TOP, 93.8, louvres, ROOF);
    kit.body.extrude(&CANOPY, 93.8, 94.6, DARK, ROOF);
}

/// Shops under an overhang on columns, glass between white bands over them,
/// and the garage behind.
fn podium(kit: &mut Kit) {
    let shops = inset(&PODIUM, 2.0);
    kit.solid(&shops);
    kit.solid(&GARAGE);
    kit.body.extrude(&shops, 0.0, SHOPS, SHOP, ROOF);
    let glass = Finish::Glass {
        room: Room::Office,
        tint: 0x6F92B0,
        floor: 2.9,
        ground: SHOPS as f32,
    };
    kit.body.extrude(&PODIUM, SHOPS, PODIUM_TOP, glass, ROOF);
    for [a, b] in walls(&PODIUM).skip(1).take(6) {
        let facing = bearing(a, b) + 90.0;
        let up = [SHOPS, PODIUM_TOP, PODIUM_TOP];
        curtain(&mut kit.fine, [a, b], facing, up, [3.0, 9.0, 0.24], FRAME);
    }
    for [from, to] in [
        [SHOPS - 0.3, SHOPS + 0.6],
        [PODIUM_TOP - 1.0, PODIUM_TOP + 0.1],
    ] {
        kit.body
            .extrude(&inset(&PODIUM, -0.4), from, to, PALE, ROOF);
    }
    let street = inset(&PODIUM, 0.7);
    let columns = stations(&street[1..7], 8.0);
    kit.posts(&columns, 0.4);
    for p in columns {
        kit.body
            .extrude(&rect(p, [0.7, 0.7], 60.0), 0.0, SHOPS, PALE, PALE);
    }
    entrance(kit, [shops[2], shops[3]], 0.5);
    entrance(kit, [shops[1], shops[2]], 0.4);
    let decks = Finish::Windows {
        kind: Kind::Garage,
        look: 3,
        floor: 3.1,
        ground: 3.6,
    };
    kit.body.extrude(&GARAGE, 0.0, 13.0, decks, ROOF);
}
