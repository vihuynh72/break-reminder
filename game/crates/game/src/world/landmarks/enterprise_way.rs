//! The three like offices on Enterprise Way in Sunnyvale (2009), between
//! the Bayshore Freeway and Highway 237: eight floors each, a long bowed
//! front of blue-green glass ruled in white, a flat back of pale yellow
//! stone in bands, and a stone tower a floor taller at two of its corners.
//!
//! Sources: the plans are the outlines the map has of them (Santa Clara
//! County); the bow of the fronts, the towers, the screens on the roofs and
//! every height are measured in the USGS 3DEP point cloud of Santa Clara
//! County (2020, public domain); the glass and the stone are by eye from
//! photographs on Wikimedia Commons. Signs are left out.

use super::kit::{Finish, Kit, Room};
use super::office_walls::{Frame, Wall, ROOF};
use super::{Landmark, Replace};

pub const ENTERPRISE_WAY: Landmark = Landmark {
    name: "Enterprise Way Offices",
    at: (37.4038, -122.0357),
    replaces: &[
        Replace::Containing(37.4040, -122.0350),
        Replace::Containing(37.40353, -122.03597),
        Replace::Containing(37.40455, -122.03598),
    ],
    bounds: [[-74.0, -1.5, -116.0], [92.0, 40.5, 64.0]],
    build,
};

/// The middle of each from the point, and the bearing its length runs on:
/// its bowed front is to the right of that.
const OFFICES: [([f64; 2], f64); 3] = [
    ([-24.0, 30.0], 104.8),
    ([-24.4, -84.1], 104.8),
    ([62.0, -22.2], 194.8),
];

const FLOOR: f64 = 4.35;
const TOP: f64 = 35.2;
/// The whole of one, from its left back corner round to the front, m along
/// and across: the front runs from corner 5 to corner 16.
const PLAN: [[f64; 2]; 18] = [
    [-43.9, -16.1],
    [32.0, -16.1],
    [38.9, -14.3],
    [48.4, 11.3],
    [44.0, 14.3],
    [36.0, 17.4],
    [28.0, 21.2],
    [20.0, 23.6],
    [12.0, 25.4],
    [4.0, 26.8],
    [-4.0, 27.7],
    [-12.0, 27.5],
    [-20.0, 26.3],
    [-28.0, 23.9],
    [-32.3, 22.0],
    [-32.3, 18.4],
    [-42.3, 18.4],
    [-43.9, 8.9],
];

const GLASS: Finish = Finish::Glass {
    room: Room::Office,
    tint: 0x5E94A0,
    floor: FLOOR as f32,
    ground: FLOOR as f32,
};
const STONE: Finish = Finish::Panels {
    rgb: 0xD3C39E,
    size: [2.4, 1.1],
    joint: 0.04,
    tone: 0.12,
};
const WHITE: Finish = Finish::Paint(0xDCE3E3, 0.5, 0.1);
const SCREEN: Finish = Finish::Paint(0xA3A9AC, 0.6, 0.2);

fn build(kit: &mut Kit) {
    for (middle, bearing) in OFFICES {
        office(kit, middle, bearing);
    }
}

fn office(kit: &mut Kit, middle: [f64; 2], bearing: f64) {
    let axes = Frame {
        origin: middle,
        bearing,
    };
    let plan = axes.plan(&PLAN);
    kit.body.extrude(&plan, 0.0, TOP, GLASS, ROOF);
    kit.solid(&plan);
    // The bay of glass on the back, a floor lower.
    let bay = axes.block([-21.4, 31.9], [-19.2, -16.0]);
    kit.body.extrude(&bay, 0.0, TOP - FLOOR, GLASS, ROOF);
    kit.solid(&bay);
    // The stone towers at two corners, windows across their two outer
    // sides on every floor.
    for (u, v, outer) in [
        ([-42.6, -32.0], [9.0, 18.7], [2, 3]),
        ([31.7, 38.0], [-19.4, -10.5], [0, 1]),
    ] {
        let tower = axes.block(u, v);
        for k in outer {
            let side = Wall::between(tower[k], tower[(k + 1) % 4]);
            let half = side.length() / 2.0;
            for floor in 0..8 {
                let y = FLOOR * f64::from(floor) + 1.0;
                let size = [2.0 * half - 2.8, 2.3];
                side.pane(&mut kit.signature, half, y, size, GLASS);
            }
        }
        kit.body.extrude(&tower, 0.0, 39.3, STONE, ROOF);
        kit.solid(&tower);
    }
    let screen = axes.block([-31.0, 31.0], [-8.5, 15.5]);
    kit.body.extrude(&screen, TOP - 0.1, 39.0, SCREEN, ROOF);

    let floors: Vec<f64> = (1..=7).map(|k| FLOOR * f64::from(k)).collect();
    let next = |k: usize| (k + 1) % plan.len();
    for k in 0..plan.len() {
        let wall = Wall::between(plan[k], plan[next(k)]);
        let half = wall.length() / 2.0;
        let s = &mut kit.signature;
        if (2..15).contains(&k) {
            wall.lines(s, &floors, 0.4, WHITE);
            wall.lines(s, &[TOP - 0.45], 0.9, WHITE);
            let bays = (2.0 * half / 1.6).round().max(1.0) as usize;
            wall.uprights(&mut kit.fine, bays, [0.1, TOP - 0.1], 0.1, WHITE);
        } else if k == 0 || k > 15 {
            // Stone between the rows of windows, and over the last.
            for y in &floors {
                wall.pane(s, half, y - 0.9, [2.0 * half, 2.1], STONE);
            }
            wall.pane(s, half, TOP - 1.6, [2.0 * half, 1.6], STONE);
        }
    }
    let back = axes.wall([-21.4, -19.2], [31.9, -19.2]);
    back.lines(&mut kit.signature, &floors[..6], 0.4, WHITE);
    let bays = (back.length() / 1.6).round() as usize;
    back.uprights(&mut kit.fine, bays, [0.1, TOP - FLOOR], 0.1, WHITE);
}
