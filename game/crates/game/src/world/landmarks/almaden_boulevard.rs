//! 1 Almaden Boulevard (1980), a bent tower of dark mirror glass with
//! lighter ribbons.
//!
//! Sources: the outline and the heights are OpenStreetMap's (© OpenStreetMap
//! contributors, ODbL), simplified to half a meter: way 39018266 and
//! its parts. The date is the owners'. The glass and the colors are
//! by eye from photographs in leasing listings, for shape and color only.
//! The signs are left off.

use super::kit::{band, inset, Finish, Kit, Room};
use super::office_walls::{glass, paint, ROOF};
use super::{Landmark, Replace};

pub const ALMADEN_1: Landmark = Landmark {
    name: "1 Almaden Boulevard",
    at: (37.3335, -121.8953),
    replaces: &[Replace::Containing(37.33345, -121.8952)],
    bounds: [[-28.0, -1.5, -13.0], [33.0, 53.0, 24.0]],
    build: almaden_1,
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
