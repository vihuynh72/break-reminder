//! 1, 55 and 99 Almaden Boulevard (1980 to 1981), three buildings of dark
//! mirror glass, two with lighter ribbons; the middle one curves round the
//! garden between them.
//!
//! Sources: the outlines and heights are OpenStreetMap's (© OpenStreetMap
//! contributors, ODbL), simplified to half a meter: ways 39018266, 39018264
//! and 39018255 with relations 14103297 to 14103299. The dates are the
//! owners' and leasing agents'. The glass and the colors are by eye from
//! photographs on Wikimedia Commons and in leasing listings, for shape and
//! color only. The signs are left off.

use super::kit::{band, bow, inset, Finish, Kit, Room};
use super::office_walls::{glass, paint, ROOF};
use super::{Landmark, Replace};

pub const ALMADEN_1: Landmark = Landmark {
    name: "1 Almaden Boulevard",
    at: (37.3335, -121.8953),
    replaces: &[Replace::Containing(37.33345, -121.8952)],
    bounds: [[-28.0, -1.5, -13.0], [33.0, 53.0, 24.0]],
    build: almaden_1,
};

pub const ALMADEN_55: Landmark = Landmark {
    name: "55 Almaden Boulevard",
    at: (37.3328, -121.895),
    replaces: &[Replace::Containing(37.33284, -121.89498)],
    bounds: [[-18.0, -1.5, -41.0], [35.0, 38.5, 29.0]],
    build: almaden_55,
};

pub const ALMADEN_99: Landmark = Landmark {
    name: "99 Almaden Boulevard",
    at: (37.3324, -121.8944),
    replaces: &[Replace::Containing(37.33239, -121.89437)],
    bounds: [[-12.0, -1.5, -27.0], [20.0, 45.5, 34.0]],
    build: almaden_99,
};

/// Mirror glass, dark, and the lighter ribbons of window across it.
const MIRROR: Finish = glass(Room::Service, 0x343741, 3.8, 7.6);
const LOBBY: Finish = glass(Room::Lobby, 0x3A3230, 7.6, 7.6);
const RIBBON: Finish = Finish::Panels {
    rgb: 0x96888A,
    size: [1.5, 3.8],
    joint: 0.06,
    tone: 0.35,
};
const PLANT: Finish = paint(0x3C3D44);
/// The side walls of the middle building.
const TAUPE: Finish = paint(0x9C8D87);

/// A tower of mirror glass over `plan`, `top` m tall: `floors` floors with a
/// ribbon round each but the lowest two.
fn mirrored(kit: &mut Kit, plan: &[[f64; 2]], floors: u32, top: f64) {
    kit.solid(plan);
    let b = &mut kit.body;
    let core = inset(plan, 0.05);
    b.extrude(&core, 0.0, 7.6, LOBBY, ROOF);
    b.extrude(&core, 7.6, top, MIRROR, ROOF);
    for k in 2..floors {
        let y = 3.8 * f64::from(k) + 1.75;
        b.extrude(plan, y, y + 1.65, RIBBON, RIBBON);
    }
}

/// Twelve floors on a plan bent in the middle, so that the side toward the
/// crossing folds in.
fn almaden_1(kit: &mut Kit) {
    mirrored(kit, &PLAN_1, 12, 47.9);
    kit.body.extrude(&PLANT_1, 47.9, 52.3, PLANT, ROOF);
    // The way in, beside the fold.
    let way_in = band(&[[7.6, -7.6], [14.3, -5.4]], 2.4);
    kit.body.extrude(&way_in, 2.9, 3.9, paint(0xCFC3AE), ROOF);
}

/// Eight floors whose front is a hollow curve of mirror glass, the other
/// sides taupe with ribbon windows.
fn almaden_55(kit: &mut Kit) {
    const TOP: f64 = 32.8;
    let ends = [[10.1, -33.8], [33.8, 6.3]];
    let sides = [
        ends[1],
        [28.5, 27.4],
        [5.8, 21.6],
        [-16.8, -16.6],
        [-11.1, -39.3],
        ends[0],
    ];
    let mut plan = bow(ends[0], ends[1], 9.8, 14);
    plan.extend(&sides[1..5]);
    kit.solid(&plan);
    let b = &mut kit.body;
    let core = glass(Room::Office, 0x3E3B3E, 3.9, 3.9);
    b.extrude(&plan, 0.0, TOP, core, ROOF);
    // The curve's panes are too short to show rooms behind them.
    let curve = band(&plan[..=14], 0.2);
    let mirror = glass(Room::Service, 0x3B3D47, 3.9, 3.9);
    b.extrude(&curve, 0.0, TOP, mirror, ROOF);
    let walls = band(&sides, 0.5);
    for k in 0..8 {
        let y = 3.9 * f64::from(k);
        b.extrude(&walls, y, y + 2.2, TAUPE, TAUPE);
    }
    b.extrude(&walls, 31.2, TOP + 0.3, TAUPE, TAUPE);
    b.extrude(&PLANT_55, TOP, 37.6, TAUPE, ROOF);
}

fn almaden_99(kit: &mut Kit) {
    mirrored(kit, &PLAN_99, 10, 40.6);
    kit.body.extrude(&PLANT_99, 40.6, 44.4, PLANT, ROOF);
}

const PLAN_1: [[f64; 2]; 8] = [
    [6.4, -7.2],
    [31.9, 1.0],
    [24.7, 22.9],
    [6.8, 17.2],
    [2.1, 19.5],
    [-26.3, 10.4],
    [-19.2, -11.7],
    [-1.2, -5.9],
];
const PLANT_1: [[f64; 2]; 8] = [
    [21.5, 19.6],
    [26.4, 10.0],
    [19.3, 5.9],
    [20.7, 0.6],
    [9.1, -3.6],
    [7.2, 1.2],
    [0.5, -1.1],
    [-2.2, 7.5],
];
const PLANT_55: [[f64; 2]; 4] = [[1.7, 12.0], [16.9, 3.1], [5.0, -17.4], [-10.2, -8.5]];
const PLAN_99: [[f64; 2]; 6] = [
    [-1.4, -25.5],
    [8.7, -23.6],
    [8.3, -20.0],
    [18.5, -18.0],
    [8.9, 32.5],
    [-11.9, 28.7],
];
const PLANT_99: [[f64; 2]; 6] = [
    [-1.6, -22.0],
    [7.9, -20.0],
    [6.5, -8.6],
    [13.4, -7.3],
    [11.8, 1.5],
    [-5.4, -1.8],
];
