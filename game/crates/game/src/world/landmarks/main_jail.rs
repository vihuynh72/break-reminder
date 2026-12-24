//! The Main Jail North of Santa Clara County, West Hedding Street, San José:
//! three square towers of beige concrete round a taller blank core, two
//! facing south and one turned corner first to the north. Grooves run round
//! them at every floor; each side has ten rows of small wide windows, two
//! either side of a shallow niche, and higher corners.
//!
//! Sources: the outline is OpenStreetMap's (way 39018759; © OpenStreetMap
//! contributors, ODbL). The towers' places and heights (roofs 43.2 m, core
//! 49.0 m, low part 10.6 m) are measured from the 2020 USGS 3DEP lidar
//! survey of the county. Windows and colors are by eye from a photograph of
//! the south-east corner on Wikimedia Commons, for shape and color only;
//! the other sides repeat it.

use super::kit::{Finish, Kit, Room};
use super::office_walls::{glass, Frame, ROOF};
use super::{Landmark, Replace};

pub const MAIN_JAIL: Landmark = Landmark {
    name: "County Main Jail",
    at: (37.35159, -121.90615),
    replaces: &[Replace::Named("Santa Clara County Main Jail North")],
    bounds: [[-50.0, -1.5, -28.0], [37.0, 50.5, 55.0]],
    build,
};

const CONCRETE: Finish = Finish::Panels {
    rgb: 0xB9AE9C,
    size: [6.45, FLOOR as f32],
    joint: 0.13,
    tone: 0.45,
};
const NICHE: Finish = Finish::Paint(0x8C8374, 0.9, 0.0);
const SHADE: Finish = Finish::Paint(0x3B3732, 0.9, 0.0);
const WINDOW: Finish = glass(Room::Service, 0x33505A, FLOOR as f32, 0.0);
const FRAME: Finish = Finish::Paint(0x6E6A61, 0.7, 0.1);

/// u runs along Hedding Street, east-north-east, v away from it.
const AXES: Frame = Frame {
    origin: [0.0, 0.0],
    bearing: 67.3,
};
const FLOOR: f64 = 3.05;
const TOP: f64 = 43.2;
/// Half a tower's side, and the middle of the lowest of its windows' rows.
const HALF: f64 = 12.95;
const ROW: f64 = 13.7;

fn build(kit: &mut Kit) {
    for ([u, v], turn) in [
        ([7.65, 23.8], 0.0),
        ([-30.3, 23.8], 0.0),
        ([-11.3, -5.5], 45.0),
    ] {
        let frame = Frame {
            origin: AXES.at(u, v),
            bearing: AXES.bearing + turn,
        };
        tower(kit, &frame);
    }
    let low = AXES.block([-43.3, 20.6], [-16.5, 11.5]);
    kit.body.extrude(&low, 0.0, 10.6, CONCRETE, ROOF);
    kit.solid(&low);
    for (a, b) in [
        ([-43.3, -16.5], [20.6, -16.5]),
        ([20.6, -16.5], [20.6, 11.5]),
        ([-43.3, 11.5], [-43.3, -16.5]),
    ] {
        let wall = AXES.wall(a, b);
        let count = (wall.length() / 6.45).round() as usize;
        for k in 0..count {
            let along = wall.length() / count as f64 * (k as f64 + 0.5);
            wall.pane(&mut kit.signature, along, 3.1, [4.2, 1.3], WINDOW);
        }
    }
    let [x, z] = AXES.at(8.0, -16.6);
    kit.fine.doors(
        [x, 0.0, z],
        AXES.bearing - 90.0,
        [3.0, 2.6],
        [FRAME, WINDOW],
    );
    // The core, which stands between all three and over them.
    let core = [
        [-27.4, 10.0],
        [-11.4, -6.3],
        [4.7, 10.0],
        [4.7, 24.5],
        [-27.4, 24.5],
    ];
    let core = AXES.plan(&core);
    kit.body.extrude(&core, 0.0, 49.0, CONCRETE, ROOF);
    kit.solid(&core);
}

/// One of the towers, about the origin of its own axes.
fn tower(kit: &mut Kit, axes: &Frame) {
    let plan = axes.block([-HALF, HALF], [-HALF, HALF]);
    kit.body.extrude(&plan, 0.0, TOP, CONCRETE, ROOF);
    kit.solid(&plan);
    for u in [-HALF, HALF - 7.5] {
        for v in [-HALF, HALF - 7.5] {
            let corner = axes.block([u, u + 7.5], [v, v + 7.5]);
            kit.body.extrude(&corner, TOP - 0.5, 44.4, CONCRETE, ROOF);
        }
    }

    let corners = [[-HALF, -HALF], [HALF, -HALF], [HALF, HALF], [-HALF, HALF]];
    for wall in axes.walls(&corners) {
        let (mut heads, mut bars) = (Vec::new(), Vec::new());
        for row in 0..10 {
            let y = ROW + FLOOR * f64::from(row);
            for u in [-6.9, -2.9, 2.9, 6.9] {
                wall.pane(&mut kit.signature, HALF + u, y - 0.6, [2.7, 1.2], WINDOW);
                heads.push([[u - 1.4, y + 0.62], [u + 1.4, y + 0.62]]);
                bars.push([[u + 0.5, y - 0.6], [u + 0.5, y + 0.6]]);
            }
        }
        // The niche, two floors at a time, its left side in shade; louvers
        // under it, and a row of wide windows at the foot.
        for pair in 0..5 {
            let y = ROW - 1.2 + 2.0 * FLOOR * f64::from(pair);
            wall.pane(&mut kit.signature, HALF, y, [1.3, 5.2], NICHE);
            heads.push([[-0.55, y + 0.1], [-0.55, y + 5.1]]);
        }
        wall.pane(&mut kit.signature, HALF, 6.6, [1.3, 4.6], SHADE);
        for u in [-9.8, -5.0, 5.0, 9.8] {
            wall.pane(&mut kit.signature, HALF + u, 3.1, [3.8, 1.3], WINDOW);
        }
        let [x, z] = wall.at(HALF, 0.07);
        let s = &mut kit.fine;
        s.strokes([x, 0.0, z], wall.facing(), &heads, 0.18, SHADE);
        s.strokes([x, 0.0, z], wall.facing(), &bars, 0.09, FRAME);
    }
}
