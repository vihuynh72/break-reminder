//! The Axis, a tower of flats between Almaden Boulevard and Notre Dame
//! Avenue: an L of 22 floors in silver-blue glass with concrete frames
//! standing on it, stacks of dark balconies, a green glass box hung at the
//! boulevard corner, and set back on top two floors of glass under a flat
//! dark roof that oversails them. A row of low houses on Notre Dame Avenue
//! is drawn with it.
//!
//! Sources: the outlines and the height are OpenStreetMap's (ways 347429047
//! and 347429049; © OpenStreetMap contributors, ODbL), simplified to half a
//! meter. The rest is by eye from a photograph on Wikimedia Commons of the
//! north-west side, for shape and color only; the boulevard side, which it
//! does not show, repeats it.

use super::kit::{inset, Finish, Kit};
use super::tower::{
    balconies, entrance, mirror, precast, strip, walls, windows, Grid, Tower, DARK, LOBBY, ROOF,
    SHOP,
};
use super::{Landmark, Replace};

pub const THE_AXIS: Landmark = Landmark {
    name: "The Axis",
    at: (37.33478, -121.89557),
    // Unnamed in the map, which has it twice as large as it is.
    replaces: &[Replace::Containing(37.33478, -121.89557)],
    bounds: [[-48.0, -1.5, -46.0], [46.0, 72.0, 47.0]],
    build,
};

/// The Almaden Boulevard side, the south end, the two sides to the yard,
/// the north-east end and the north-west side.
const PLAN: [[f64; 2]; 6] = [
    [-43.3, -11.5],
    [-10.9, 43.4],
    [6.8, 32.9],
    [-13.6, -1.5],
    [15.5, -18.7],
    [3.4, -39.1],
];
const HOUSES: [[f64; 2]; 4] = [[15.0, -27.4], [38.8, 13.8], [43.6, 11.0], [19.7, -30.1]];
const FROM: f64 = 4.6;
const FLOOR: f64 = 3.05;
/// The top of its 19 like floors, and of the glass set back over them.
const TOP: f64 = FROM + 19.0 * FLOOR;
const ROOF_FOOT: f64 = 68.4;

const TINT: u32 = 0x8FB0D0;
const CONCRETE: Finish = Finish::Paint(0xBDB3A4, 0.85, 0.0);
const FRAMES: Grid = Grid {
    every: 2,
    band: CONCRETE,
    pier: CONCRETE,
    sill: Finish::Paint(0x857868, 0.7, 0.1),
};

fn build(kit: &mut Kit) {
    kit.solid(&PLAN);
    kit.solid(&HOUSES);
    kit.body.extrude(&PLAN, 0.0, FROM, FRAMES.sill, ROOF);
    for wall in walls(&PLAN) {
        windows(&mut kit.fine, wall, [0.5, 3.6], [4.6, 5.0], LOBBY);
    }
    entrance(kit, [PLAN[0], PLAN[1]], 0.5);
    let tower = Tower {
        plan: &PLAN,
        from: FROM,
        floors: 19,
        floor: FLOOR,
        top: TOP + 0.6,
        walls: mirror(TINT, FLOOR, FROM),
        slab: DARK,
        rail: Finish::Paint(0x5F737D, 0.2, 0.2),
        lining: DARK,
        frame: Some((
            Finish::Ink {
                rgb: 0x5A5C5E,
                under: TINT,
                rough: 0.5,
                metal: 0.2,
            },
            [0.2, 0.12, 2.9],
        )),
        // Before the frames and in the slots between them, and up the
        // north-east end.
        bays: &[
            balconies(0, [19.6, 22.6], 1.9, 1, 0),
            balconies(0, [32.0, 35.0], 1.5, 1, 0),
            balconies(1, [8.0, 12.0], 1.5, 1, 0),
            balconies(4, [18.6, 22.6], 1.6, 1, 0),
            balconies(5, [19.6, 22.6], 1.9, 1, 0),
            balconies(5, [31.0, 34.0], 1.5, 1, 0),
        ],
    };
    tower.build(kit);
    for (side, along) in [
        (0, [12.0, 32.0]),
        (0, [35.0, 47.0]),
        (2, [6.0, 26.0]),
        (3, [8.0, 28.0]),
        (5, [11.0, 31.0]),
        (5, [34.0, 46.0]),
    ] {
        let [a, b, ..] = tower.block(side, along, 0.0);
        FRAMES.on(kit, [a, b], [0.0, TOP + 0.6], [FLOOR, 2.9]);
    }
    crown(kit, &tower);
    // The green box, a hand clear of the wall, over a low frame at its foot.
    let green = mirror(0x2F9A78, FLOOR, FROM);
    let corner = tower.block(5, [48.6, 55.4], -1.4);
    kit.body.extrude(&corner, 16.8, 59.5, green, DARK);
    let [a, b, ..] = tower.block(5, [46.0, 54.2], 0.0);
    FRAMES.on(kit, [a, b], [0.0, 13.8], [FLOOR, 2.9]);

    kit.body
        .extrude(&HOUSES, 0.0, 10.0, precast(3.1, 3.6), ROOF);
    for wall in walls(&HOUSES) {
        windows(&mut kit.fine, wall, [0.5, 2.9], [2.6, 5.2], SHOP);
    }
}

/// Glass set back behind columns, the flat roof over it, and the glass
/// shaft of the stairs and lifts that rises through the roof.
fn crown(kit: &mut Kit, tower: &Tower) {
    let set_back = inset(&PLAN, 3.4);
    kit.body
        .extrude(&set_back, TOP, ROOF_FOOT, tower.walls, ROOF);
    let mut roof = inset(&PLAN, -0.9);
    // It stops short of the north-east end.
    let end = strip([PLAN[4], PLAN[5]], [-0.9, 24.6], 4.0);
    (roof[4], roof[5]) = (end[3], end[2]);
    kit.body
        .extrude(&roof, ROOF_FOOT, ROOF_FOOT + 0.6, DARK, DARK);
    for (side, from, columns) in [(0, 9.0, 8), (5, 14.0, 4)] {
        for k in 0..columns {
            let u = from + 6.0 * f64::from(k);
            let column = tower.block(side, [u, u + 0.6], 0.6);
            kit.body
                .extrude(&column, TOP, ROOF_FOOT, CONCRETE, CONCRETE);
        }
    }
    let shaft = tower.block(5, [34.0, 45.0], 8.0);
    kit.body.extrude(&shaft, TOP, 71.0, tower.walls, ROOF);
}
