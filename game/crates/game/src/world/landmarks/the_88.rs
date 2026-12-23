//! The 88, San Fernando and 3rd Streets: a square tower of flats in white
//! precast with rows of wide dark windows, a broad glass bay banded grey up
//! its south-west face under a tall blank grey penthouse, and a narrow one
//! on the south-east. It stands on a beige podium with deep balconies over
//! a foot of charcoal tile.
//!
//! Sources: the outlines are OpenStreetMap's (ways 44317053 and 435411724;
//! © OpenStreetMap contributors, ODbL), simplified to half a meter; the
//! height is from Wikipedia's list of the city's tallest buildings. The rest
//! is by eye from photographs on Wikimedia Commons, for shape and color
//! only. No photograph shows the two north faces, which are plain here.

use super::kit::{Finish, Kit, Room};
use super::tower::{
    entrance, mirror, wall_pane, walls, windows, Bay, Precast, Tower, DARK, GLASS_RAIL, LOBBY,
    ROOF, SHOP, WHITE,
};
use super::{Landmark, Replace};

pub const THE_88: Landmark = Landmark {
    name: "The 88",
    at: (37.3349, -121.8872),
    replaces: &[Replace::Named("The 88")],
    bounds: [[-67.0, -1.5, -28.0], [34.0, 83.0, 63.0]],
    build,
};

/// Down 2nd Street, along San Fernando Street, up 3rd Street and back.
const PODIUM: [[f64; 2]; 8] = [
    [-65.5, 15.9],
    [-38.2, 61.4],
    [-5.2, 41.6],
    [-6.4, 39.7],
    [32.7, 16.3],
    [7.8, -25.4],
    [2.6, -27.2],
    [-55.9, 7.8],
];
/// The south-east, north-east, north-west and south-west faces.
const PLAN: [[f64; 2]; 4] = [[-8.6, 21.6], [19.1, 5.1], [2.6, -22.6], [-25.1, -6.1]];

const FOOT: f64 = 6.0;
const STOREY: f64 = 3.2;
/// The podium's roof, where the tower's floors start, and its parapet.
const FROM: f64 = 16.6;
const FLOORS: usize = 16;
const FLOOR: f64 = 3.42;
const TOP: f64 = FROM + FLOORS as f64 * FLOOR + 0.6;
const PENTHOUSE: f64 = 81.7;

const PRECAST: Precast = Precast {
    finish: Finish::Panels {
        rgb: 0xEAE6DC,
        size: [5.4, FLOOR as f32],
        joint: 0.05,
        tone: 0.12,
    },
    from: FROM,
    top: TOP,
    floor: FLOOR,
    window: [1.0, 2.67],
};
const BEIGE: Finish = Finish::Panels {
    rgb: 0xBFAE92,
    size: [6.0, STOREY as f32],
    joint: 0.05,
    tone: 0.12,
};
const TILE: Finish = Finish::Panels {
    rgb: 0x44484C,
    size: [1.2, 0.6],
    joint: 0.03,
    tone: 0.4,
};
const BAND: Finish = Finish::Paint(0x54585C, 0.6, 0.1);

fn build(kit: &mut Kit) {
    podium(kit);
    let glass = mirror(0x34506E, FLOOR, FROM);
    let tower = Tower {
        plan: &PLAN,
        from: FROM,
        floors: FLOORS,
        floor: FLOOR,
        top: TOP,
        walls: glass,
        slab: WHITE,
        rail: GLASS_RAIL,
        lining: WHITE,
        frame: None,
        bays: &[],
    };
    tower.build(kit);
    let plain = [
        [1.6, 5.0],
        [8.0, 11.0],
        [12.4, 15.4],
        [16.8, 19.8],
        [21.2, 24.2],
        [27.2, 30.6],
    ];
    let south_east = [
        [1.6, 5.0],
        [7.2, 10.2],
        [11.0, 14.0],
        [14.8, 17.8],
        [18.6, 21.2],
        [29.4, 31.2],
    ];
    // Those left of the third are under the broad bay.
    let south_west = [
        [1.8, 4.8],
        [6.0, 9.0],
        [10.2, 13.2],
        [14.2, 17.0],
        [18.6, 21.2],
        [22.4, 24.8],
        [27.2, 30.6],
    ];
    let faces: [&[[f64; 2]]; 4] = [&south_east, &plain, &plain, &south_west];
    for (wall, columns) in walls(&PLAN).zip(faces) {
        PRECAST.on(kit, wall, columns);
    }

    // The two bays: the broad one starts two floors over the podium.
    let bright = mirror(0x7FA6C4, FLOOR, FROM);
    for (side, [from, to], first, glass) in
        [(3, [0.8, 17.6], 2, bright), (0, [22.0, 28.6], 0, glass)]
    {
        let foot = FROM + first as f64 * FLOOR;
        let bay = tower.block(side, [from, to], -1.3);
        kit.body.extrude(&bay, foot, TOP + 1.2, glass, ROOF);
        let band = tower.block(side, [from - 0.1, to + 0.1], -1.5);
        for k in first..=FLOORS {
            let y = FROM + k as f64 * FLOOR;
            kit.body.extrude(&band, y - 0.35, y + 0.45, BAND, BAND);
        }
        // Its glass in panes, the middle mullion the widest.
        let [_, _, b, a] = bay;
        for k in 1..8 {
            let u = f64::from(k) / 8.0;
            let half = if k == 4 { 0.12 } else { 0.05 } / (to - from);
            let up = [foot, TOP + 1.2];
            wall_pane(&mut kit.fine, [a, b], [u - half, u + half], up, BAND);
        }
    }
    // The penthouse over the broad bay, and the step beside it.
    let metal = Finish::Slats(0xB4B7B7, 0.5, 0.3);
    let penthouse = tower.block(3, [0.8, 18.8], 16.0);
    kit.body
        .extrude(&penthouse, TOP + 0.4, PENTHOUSE, metal, ROOF);
    let step = tower.block(3, [18.8, 26.0], 16.0);
    kit.body
        .extrude(&step, TOP, TOP + 1.6, PRECAST.finish, ROOF);
}

/// Balconies cut deep into the podium's long sides, and wide windows
/// between them.
fn podium(kit: &mut Kit) {
    const LONG: [usize; 5] = [0, 1, 3, 4, 6];
    const CUTS: [[f64; 2]; 2] = [[6.6, 17.6], [29.6, 36.4]];
    kit.solid(&PODIUM);
    kit.body.extrude(&PODIUM, 0.0, FOOT, TILE, ROOF);
    let bays: Vec<Bay> = LONG
        .into_iter()
        .flat_map(|side| {
            CUTS.map(|along| Bay {
                side,
                along,
                depth: 1.8,
                every: 1,
                first: 0,
            })
        })
        .collect();
    let block = Tower {
        plan: &PODIUM,
        from: FOOT,
        floors: 3,
        floor: STOREY,
        top: FROM,
        walls: BEIGE,
        slab: BAND,
        rail: GLASS_RAIL,
        lining: BEIGE,
        frame: None,
        bays: &bays,
    };
    block.build(kit);
    let glass = Finish::Glass {
        room: Room::Residence,
        tint: 0x3A5878,
        floor: STOREY as f32,
        ground: FOOT as f32,
    };
    for side in LONG {
        let length = block.side(side).2;
        for k in 0..3 {
            let y = FOOT + f64::from(k) * STOREY;
            for u in [2.4, 18.8, 25.2, 37.6, 44.0, 50.4, 56.8, 63.2] {
                if u + 4.0 < length {
                    let [a, b, ..] = block.block(side, [u, u + 3.2], 0.0);
                    wall_pane(&mut kit.fine, [a, b], [0.0, 1.0], [y + 0.5, y + 2.8], glass);
                    for line in [[0.31, 0.35], [0.65, 0.69]] {
                        wall_pane(&mut kit.signature, [a, b], line, [y + 0.5, y + 2.8], DARK);
                    }
                }
            }
            for cut in CUTS {
                let [.., b, a] = block.block(side, cut, 1.8);
                wall_pane(&mut kit.fine, [a, b], [0.1, 0.45], [y, y + 2.4], glass);
                wall_pane(&mut kit.fine, [a, b], [0.55, 0.9], [y, y + 2.4], glass);
            }
        }
        // Four ways into the garage beside the jog on San Fernando Street.
        let [_, end] = walls(&PODIUM).nth(side).unwrap();
        let start = if side == 3 { 24.0 } else { 0.0 };
        let [a, ..] = block.block(side, [start, length], 0.0);
        windows(&mut kit.fine, [a, end], [0.6, 4.6], [4.6, 6.2], SHOP);
        if side == 3 {
            let dark = mirror(0x1A1D20, 5.0, 5.0);
            for u in [1.0, 7.0, 13.0, 19.0] {
                let [a, b, ..] = block.block(side, [u, u + 4.6], 0.0);
                wall_pane(&mut kit.fine, [a, b], [0.0, 1.0], [0.0, 3.4], dark);
                wall_pane(&mut kit.fine, [a, b], [0.0, 1.0], [3.9, 5.4], LOBBY);
            }
        }
    }
    entrance(kit, [PODIUM[4], PODIUM[5]], 0.42);
}
