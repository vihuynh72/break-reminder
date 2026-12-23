//! 303 Almaden Boulevard, San José, on the corner of West San Carlos
//! Street: seven floors of pale stone with a square dark window in every
//! bay and a buff panel between each two, cut off slantwise along the
//! boulevard. A stack of dark glass is let into its north-west corner and
//! another turns the north-east one. It stands on a broader buff foot of
//! shop windows under two decks of parking behind long slots, and its
//! north-east part goes up one floor more.
//!
//! Sources: the outline is OpenStreetMap's (way 39020000; © OpenStreetMap
//! contributors, ODbL), simplified. The heights (roof 41.3 m, the higher
//! part 45.3 m, foot 10.3 m) and the outline of the floors over the foot
//! are measured from the 2020 USGS 3DEP lidar survey of the county. Windows
//! and colors are by eye from street photographs on Wikimedia Commons, for
//! shape and color only, of the north and west sides; the other two repeat
//! them.

use super::kit::{Finish, Kit, Room};
use super::office_walls::{glass, Frame, Wall, ROOF};
use super::{Landmark, Replace};

pub const ALMADEN_303: Landmark = Landmark {
    name: "303 Almaden Boulevard",
    at: (37.32876, -121.89157),
    replaces: &[Replace::Containing(37.32876, -121.89157)],
    bounds: [[-56.0, -1.5, -50.0], [24.0, 47.5, 42.0]],
    build,
};

const PALE: Finish = stone(0xD0CFC9);
const BUFF: Finish = stone(0xAFA593);
const PANEL: Finish = Finish::Ink {
    rgb: 0xB9B0A0,
    under: 0xD0CFC9,
    rough: 0.8,
    metal: 0.0,
};
const WINDOW: Finish = glass(Room::Office, 0x262E36, FLOOR as f32, FOOT as f32);
/// The glass stacks at the corners.
const DARK: Finish = glass(Room::Service, 0x2A3640, FLOOR as f32, FOOT as f32);
const SHOP: Finish = glass(Room::Shop, 0x35464A, 5.4, 5.4);
const SLOT: Finish = Finish::Paint(0x1F2021, 0.9, 0.0);
const METAL: Finish = Finish::Paint(0xA9AEB1, 0.4, 0.4);

const fn stone(rgb: u32) -> Finish {
    Finish::Panels {
        rgb,
        size: [1.75, 1.05],
        joint: 0.03,
        tone: 0.3,
    }
}

/// u runs along San Carlos Street toward the boulevard, v away from the
/// street, south-south-east.
const AXES: Frame = Frame {
    origin: [0.0, 0.0],
    bearing: 59.2,
};
/// The foot, the floors over it and the higher part, clockwise from the
/// north-west.
const BASE: [[f64; 2]; 8] = [
    [-36.3, -36.5],
    [30.7, -36.5],
    [32.3, -33.3],
    [32.3, -26.7],
    [-1.2, 30.8],
    [-23.0, 30.8],
    [-30.4, 26.1],
    [-36.3, 15.2],
];
const FLOORS: [[f64; 2]; 8] = [
    [-17.6, -32.2],
    [-12.3, -32.2],
    [-12.3, -36.5],
    [30.7, -36.5],
    [32.3, -33.3],
    [32.3, -26.7],
    [8.3, 14.5],
    [-17.6, 14.5],
];
const HIGHER: [[f64; 2]; 8] = [
    [-2.3, -32.2],
    [3.2, -32.2],
    [3.2, -36.5],
    [30.7, -36.5],
    [32.3, -33.3],
    [32.3, -26.7],
    [19.7, -5.0],
    [-2.3, -5.0],
];
const FOOT: f64 = 10.3;
const FLOOR: f64 = 4.2;
const TOP: f64 = 41.3;

fn build(kit: &mut Kit) {
    let base = AXES.plan(&BASE);
    kit.solid(&base);
    let b = &mut kit.body;
    b.extrude(&base, 0.0, FOOT, BUFF, ROOF);
    b.extrude(&AXES.plan(&FLOORS), FOOT - 0.5, TOP, PALE, ROOF);
    b.extrude(&AXES.plan(&HIGHER), TOP - 0.5, 45.3, PALE, ROOF);

    for wall in AXES.walls(&FLOORS) {
        if wall.length() > 8.0 {
            windows(kit, wall, 7, FOOT + 1.6);
        }
    }
    for wall in AXES.walls(&HIGHER) {
        if wall.length() > 8.0 {
            windows(kit, wall, 1, TOP + 0.7);
        }
    }
    // Glass from the foot to the roof in the notch and round the corner.
    for wall in &AXES.walls(&FLOORS)[..5] {
        if wall.length() < 8.0 {
            let (middle, wide) = (wall.length() / 2.0, wall.length() - 0.5);
            wall.pane(&mut kit.signature, middle, FOOT, [wide, 30.0], DARK);
            let sills: Vec<f64> = (0..7).map(|k| FOOT + 0.9 + FLOOR * f64::from(k)).collect();
            wall.lines(&mut kit.fine, &sills, 0.9, PANEL);
        }
    }
    for wall in AXES.walls(&BASE) {
        foot(kit, wall);
    }
}

/// `rows` floors of square windows from `from` m up, a buff panel between
/// each two.
fn windows(kit: &mut Kit, wall: Wall, rows: usize, from: f64) {
    let count = (wall.length() / 3.5).round();
    let bay = wall.length() / count;
    let (mut panels, mut heads) = (Vec::new(), Vec::new());
    for row in 0..rows {
        let y = from + FLOOR * row as f64;
        for k in 0..count as usize {
            let along = bay * (k as f64 + 0.5);
            wall.pane(&mut kit.signature, along, y, [2.3, 2.1], WINDOW);
            let u = along - wall.length() / 2.0;
            heads.push([[u - 1.1, y + 2.05], [u + 1.1, y + 2.05]]);
            if k > 0 {
                panels.push([[u - bay / 2.0, y + 0.45], [u - bay / 2.0, y + 1.65]]);
            }
        }
    }
    let [x, z] = wall.at(wall.length() / 2.0, 0.07);
    let s = &mut kit.fine;
    s.strokes([x, 0.0, z], wall.facing(), &panels, 0.9, PANEL);
    s.strokes([x, 0.0, z], wall.facing(), &heads, 0.14, SLOT);
}

/// The foot: shop windows between piers under a steel canopy, and the
/// parking decks' slots over them.
fn foot(kit: &mut Kit, wall: Wall) {
    let length = wall.length();
    let count = (length / 6.9).round().max(1.0);
    let bay = length / count;
    let (mut slots, mut bars) = (Vec::new(), Vec::new());
    for k in 0..count as usize {
        let along = bay * (k as f64 + 0.5);
        let wide = (bay - 1.7).max(1.0);
        wall.pane(&mut kit.signature, along, 0.6, [wide, 4.2], SHOP);
        let u = along - length / 2.0;
        let half = (bay / 2.0 - 1.0).max(0.6);
        for bar in [-0.25, 0.0, 0.25] {
            bars.push([[u + wide * bar, 0.6], [u + wide * bar, 4.8]]);
        }
        for y in [6.7, 8.9] {
            slots.push([[u - half, y], [u + half, y]]);
        }
    }
    let [x, z] = wall.at(length / 2.0, 0.07);
    kit.signature
        .strokes([x, 0.0, z], wall.facing(), &slots, 0.9, SLOT);
    kit.fine
        .strokes([x, 0.0, z], wall.facing(), &bars, 0.07, METAL);
    if length < 30.0 {
        return;
    }
    let edge = [
        wall.at(3.0, 0.0),
        wall.at(length - 3.0, 0.0),
        wall.at(length - 3.0, 1.6),
        wall.at(3.0, 1.6),
    ];
    kit.fine.extrude(&edge, 4.95, 5.12, METAL, METAL);
    let [x, z] = wall.at(length / 2.0 + bay / 2.0 * (count % 2.0 - 1.0), 0.12);
    kit.fine
        .doors([x, 0.0, z], wall.facing(), [3.2, 2.8], [METAL, SHOP]);
}
