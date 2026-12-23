//! The casino tower beside the Bayshore Freeway by the airport (2012): a
//! slim glass block 21 m square and 50 m tall under a deep pale crown, at
//! the corner of a broad low hall with a rounded front.
//!
//! Sources: the outline is the one the map has of it (Santa Clara County);
//! the tower's own plan, its crown and every height are measured in the
//! USGS 3DEP point cloud of Santa Clara County (2020, public domain). No
//! photograph free to use shows its walls, so they are plain: glass on the
//! tower and pale panels on the hall. Signs are left out.

use super::kit::{dir, rect, Finish, Kit, Room};
use super::{Landmark, Replace};
use bevy::math::DVec2;

pub const CASINO_TOWER: Landmark = Landmark {
    name: "Airport Casino Tower",
    at: (37.3713, -121.9195),
    replaces: &[Replace::Containing(37.3713, -121.9195)],
    bounds: [[-65.0, -1.5, -33.0], [57.0, 51.0, 66.0]],
    build,
};

/// The hall, round its rounded north side and its porches on the south.
const HALL: [[f64; 2]; 23] = [
    [-38.7, -14.8],
    [-23.2, -28.0],
    [-6.0, -30.7],
    [11.4, -27.0],
    [22.0, -19.9],
    [24.2, -23.2],
    [46.2, -17.2],
    [40.0, 4.9],
    [54.9, 9.9],
    [49.1, 25.9],
    [29.9, 20.9],
    [1.4, 63.3],
    [-4.1, 60.3],
    [-1.3, 56.1],
    [-3.9, 54.4],
    [-6.2, 58.0],
    [-10.3, 56.0],
    [-6.9, 50.9],
    [-54.3, 19.3],
    [-56.2, 22.2],
    [-62.9, 16.7],
    [-51.8, -0.1],
    [-47.2, 0.6],
];
/// The middle of the tower, and the bearing its north side faces.
const TOWER: [f64; 2] = [32.0, -9.0];
const NORTH: f64 = 17.0;
/// The top of the hall, the foot of the crown and its top.
const ROOF: f64 = 9.0;
const CROWN: [f64; 2] = [43.6, 49.6];
const FLOOR: f64 = 4.9;

const PANELS: Finish = Finish::Panels {
    rgb: 0xCFC9BD,
    size: [3.0, 3.0],
    joint: 0.05,
    tone: 0.12,
};
const PALE: Finish = Finish::Paint(0xD5D8D8, 0.5, 0.2);
const GLASS: Finish = Finish::Glass {
    room: Room::Office,
    tint: 0x4A6272,
    floor: FLOOR as f32,
    ground: ROOF as f32,
};

fn build(kit: &mut Kit) {
    kit.body.extrude(&HALL, 0.0, ROOF, PANELS, PALE);
    kit.solid(&HALL);
    // The screen round the machines on its roof.
    let screen = rect([-8.0, 10.5], [44.0, 34.0], 123.0);
    kit.body.extrude(&screen, ROOF - 0.1, 11.0, PALE, PALE);
    let block = |size: f64| rect(TOWER, [size, size], NORTH);
    let [foot, top] = CROWN;
    kit.body
        .extrude(&block(20.6), ROOF - 0.1, foot, GLASS, PALE);
    kit.body.extrude(&block(21.7), foot - 0.05, top, PALE, PALE);
    for side in 0..4 {
        let facing = NORTH + 90.0 * f64::from(side);
        let (out, right) = (dir(facing), dir(facing + 90.0));
        let wall = DVec2::from(TOWER) + out * 10.3;
        // A thin line at each floor and at each bay of the glass.
        for k in 1..=6 {
            let y = ROOF + FLOOR * f64::from(k);
            let line = rect(wall.into(), [0.3, 20.8], facing);
            kit.signature.extrude(&line, y - 0.2, y + 0.2, PALE, PALE);
        }
        for k in -3..=3 {
            let foot = wall + right * (3.4 * f64::from(k));
            let fin = rect(foot.into(), [0.4, 0.16], facing);
            kit.signature.extrude(&fin, ROOF, CROWN[0], PALE, PALE);
        }
    }
}
