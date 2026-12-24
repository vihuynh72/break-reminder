//! The east side of the 200 block of Castro Street in Mountain View, from
//! Villa Street to West Dana Street: the old bank of rough gray stone at the
//! corner, with paired round windows, a heavy cornice and a steep roof, the
//! concrete offices beside it and a row of small shops.
//!
//! Sources: OpenStreetMap's ways 148028017, 148028028, 148028018,
//! 148028029, 148028025, 148028031, 676427875, 148028036, 148028023 and
//! 148028027 (© OpenStreetMap contributors, ODbL), given here as spans along
//! and across the street. `castro_street` says where the rest is from.

use super::castro_street::{
    flank, paint, shop, sign, Front, Side, CREAM, DARK, ROOF, SOUTH, UNDER, UPSTAIRS,
};
use super::kit::{rect, Finish, Kit};
use super::mountain_view_parts::arched;
use super::office_walls::Wall;
use super::{Landmark, Replace};

pub const EAST_SIDE: Landmark = Landmark {
    name: "Castro Street",
    // On the pavement's edge of the shops, a third of the way down.
    at: (37.393221, -122.079178),
    replaces: &[Replace::Containing(37.392980, -122.079180)],
    bounds: [[-60.0, -4.0, -65.0], [70.0, 17.0, 95.0]],
    build: east_side,
};

const EAST: Side = Side {
    at: [-20.0, -14.0],
    rise: 0.0075,
};
/// The bank's rough stone in courses, its smooth trim and its roof.
const STONE: Finish = Finish::Panels {
    rgb: 0xCFC5BC,
    size: [0.95, 0.42],
    joint: 0.05,
    tone: 0.22,
};
const TRIM: Finish = paint(0xD9D0C6);
const SLATE: Finish = paint(0x77787A);
const CONCRETE: Finish = Finish::Panels {
    rgb: 0xB9B19F,
    size: [4.4, 4.4],
    joint: 0.05,
    tone: 0.25,
};
const EAST_FRONTS: [Front; 8] = [
    Front {
        top: &[[-43.4, 5.9], [-30.1, 5.9]],
        back: [13.2, 40.7],
        roof: 5.4,
        wall: Finish::Stucco(0xC79A72),
        trim: paint(0x6E4A34),
        awning: Some(0x2F5B45),
        windows: &[],
        name: "TRATTORIA",
    },
    Front {
        top: &[[-30.1, 4.5], [-18.9, 4.5]],
        back: [12.4, 53.1],
        roof: 3.9,
        wall: Finish::Stucco(0x5D4534),
        trim: paint(0x3F5A48),
        awning: None,
        windows: &[],
        name: "TAP ROOM",
    },
    Front {
        top: &[[-18.9, 5.6], [-14.3, 5.6], [-9.6, 5.1]],
        back: [12.4, 53.1],
        roof: 4.8,
        wall: Finish::Stucco(0xE2DBC8),
        trim: paint(0x4C4B4A),
        awning: Some(0x2A2A2C),
        windows: &[],
        name: "TEA HOUSE",
    },
    Front {
        top: &[[-9.6, 8.8], [8.6, 8.8]],
        back: [12.3, 53.1],
        roof: 8.3,
        wall: Finish::Stucco(0xD9CCAE),
        trim: paint(0x7B4A3A),
        awning: Some(0x7C2A32),
        windows: &[(5.2, 5, [1.6, 1.8])],
        name: "DUMPLING HOUSE",
    },
    Front {
        top: &[[8.6, 5.0], [16.5, 5.0]],
        back: [12.3, 36.0],
        roof: 4.5,
        wall: Finish::Stucco(0xB5684A),
        trim: paint(0xE6DCC6),
        awning: Some(0xB98A3A),
        windows: &[],
        name: "CURRY",
    },
    Front {
        top: &[[16.5, 8.3], [23.8, 8.3]],
        back: [12.2, 49.9],
        roof: 7.8,
        wall: Finish::Stucco(0x93A19F),
        trim: CREAM,
        awning: None,
        windows: &[(5.1, 3, [1.3, 1.9])],
        name: "TAILOR",
    },
    Front {
        top: &[[23.8, 5.3], [32.6, 6.4], [41.5, 5.2]],
        back: [12.6, 45.6],
        roof: 5.0,
        wall: Finish::Stucco(0xE7DFCB),
        trim: paint(0x7B4640),
        awning: Some(0x8C3A38),
        windows: &[],
        name: "NOODLES",
    },
    Front {
        top: &[[41.5, 5.0], [49.8, 6.5], [59.0, 4.9]],
        back: [12.6, 37.3],
        roof: 4.8,
        wall: Finish::Stucco(0xD2B98D),
        trim: paint(0x3C5566),
        awning: Some(0x34536B),
        windows: &[],
        name: "CORNER CAFE",
    },
];

fn east_side(kit: &mut Kit) {
    bank(kit);
    offices(kit);
    for front in &EAST_FRONTS {
        front.draw(kit, EAST);
    }
    flank(kit, EAST, &EAST_FRONTS[7], false, 9.0);
    let plain = Finish::Stucco(0xD4CBB8);
    EAST.behind(kit, [41.4, 58.8], [37.3, 53.8], 4.9, plain);
    EAST.behind(kit, [-78.2, -62.0], [42.3, 57.0], 6.1, plain);
    EAST.behind(kit, [-43.3, -29.9], [40.7, 53.1], 3.6, plain);
    EAST.behind(kit, [-58.2, -43.3], [42.2, 50.0], 11.8, CONCRETE);
}

/// The old bank: two tall floors of rough stone, round windows in pairs
/// upstairs, a bracketed cornice and a steep hipped roof.
fn bank(kit: &mut Kit) {
    const SPAN: [f64; 2] = [-78.9, -70.4];
    const BACK: [f64; 2] = [13.4, 42.3];
    const CORNICE: f64 = 10.1;
    let middle = [(SPAN[0] + SPAN[1]) / 2.0, (BACK[0] + BACK[1]) / 2.0];
    let y = EAST.ground(middle[0]);
    // The outline `by` m out, but not into the offices beside it.
    let round = |by: f64| EAST.block([SPAN[0] - by, SPAN[1]], [BACK[0] - by, BACK[1] + by]);
    let b = &mut kit.body;
    b.extrude(&round(0.0), UNDER, y + CORNICE, STONE, ROOF);
    b.extrude(&round(0.12), UNDER, y + 0.8, TRIM, TRIM);
    b.extrude(&round(0.22), y + 4.9, y + 5.5, TRIM, TRIM);
    b.extrude(&round(0.3), y + CORNICE - 0.5, y + CORNICE, TRIM, TRIM);
    b.extrude(&round(0.95), y + CORNICE, y + CORNICE + 0.75, TRIM, SLATE);
    b.roof(
        EAST.at(middle[0], middle[1]),
        [BACK[1] - BACK[0] + 0.6, SPAN[1] - SPAN[0] + 0.3],
        SOUTH - 90.0,
        [y + CORNICE + 0.7, y + 15.3],
        true,
        [SLATE, SLATE],
    );
    kit.solid(&round(0.0));

    let front = EAST.front(SPAN, BACK[0]);
    let long = EAST.end(SPAN[0], BACK, true);
    for (wall, pairs) in [(front, 2), (long, 7)] {
        let bay = wall.length() / f64::from(pairs);
        for k in 0..pairs {
            let along = bay * (f64::from(k) + 0.5);
            for by in [-0.72, 0.72] {
                arched(kit, wall, along + by, y + 6.1, [1.1, 2.0], [TRIM, TRIM]);
            }
            window(kit, wall, along, y + 0.9, [bay * 0.62, 3.3]);
        }
        let brackets = (wall.length() / 1.45).round();
        for k in 0..brackets as usize {
            let along = wall.length() * (k as f64 + 0.5) / brackets;
            let bracket = rect(wall.at(along, 0.55), [0.75, 0.32], wall.facing());
            kit.fine
                .extrude(&bracket, y + CORNICE - 0.35, y + CORNICE + 0.05, TRIM, TRIM);
        }
    }
    // The door between the two windows on Castro Street, under its awning.
    let [x, z] = front.at(front.length() / 2.0, 0.2);
    kit.fine
        .doors([x, y, z], front.facing(), [1.5, 2.6], [DARK, UPSTAIRS]);
    let over = rect(
        front.at(front.length() / 2.0, 0.7),
        [1.3, 2.4],
        front.facing(),
    );
    let heights = [y + 2.8, y + 3.6];
    kit.fine
        .slab(&over, heights, front.facing() + 180.0, 0.1, DARK);
}

/// A plain window in a dark frame.
fn window(kit: &mut Kit, wall: Wall, along: f64, y: f64, [width, height]: [f64; 2]) {
    let f = &mut kit.fine;
    wall.pane(f, along, y - 0.1, [width + 0.2, height + 0.2], DARK);
    let half = width / 2.0;
    let glass = [[-half, 0.0], [half, 0.0], [half, height], [-half, height]];
    let [x, z] = wall.at(along, 0.08);
    f.pane(&glass, [x, y, z], wall.facing(), UPSTAIRS);
}

/// The offices: three floors of bare concrete between taller piers, dark
/// shops, a row of deep openings with rails, and small windows in pairs
/// under the roof.
fn offices(kit: &mut Kit) {
    const SPAN: [f64; 2] = [-70.4, -43.4];
    const FRONT: f64 = 13.3;
    const TOP: f64 = 13.2;
    let y = EAST.ground((SPAN[0] + SPAN[1]) / 2.0);
    let outline = EAST.block(SPAN, [FRONT, 42.3]);
    let b = &mut kit.body;
    b.extrude(&outline, UNDER, y + TOP, CONCRETE, ROOF);
    for pier in [[-70.4, -68.6], [-61.4, -58.0], [-46.4, -43.4]] {
        let pier = EAST.block(pier, [FRONT - 0.3, 20.0]);
        b.extrude(&pier, UNDER, y + 14.3, CONCRETE, ROOF);
    }
    kit.solid(&outline);
    for [from, to] in [[-68.6, -61.4], [-58.0, -46.4]] {
        let wall = EAST.front([from, to], FRONT);
        let count = ((to - from) / 3.7).round();
        let bay = (to - from) / count;
        shop(kit, wall, y, DARK, Some(0x2C2B2C));
        for k in 0..count as usize {
            let along = bay * (k as f64 + 0.5);
            window(kit, wall, along, y + 5.2, [2.7, 2.7]);
            let [x, z] = wall.at(along, 0.16);
            let rail = [0.45, 0.75, 1.05].map(|v| [[-1.35, v], [1.35, v]]);
            kit.fine
                .strokes([x, y + 5.2, z], wall.facing(), &rail, 0.06, CREAM);
            for by in [-0.85, 0.85] {
                window(kit, wall, along + by, y + 9.9, [1.3, 1.6]);
            }
        }
    }
    // The tall window in the middle pier.
    let pier = EAST.front([-61.4, -58.0], FRONT - 0.3);
    window(kit, pier, pier.length() / 2.0, y + 5.2, [2.3, 6.6]);
    sign(
        kit,
        EAST.front([-58.0, -46.4], FRONT),
        y,
        "PATISSERIE",
        DARK,
    );
}
