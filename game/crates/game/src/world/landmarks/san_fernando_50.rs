//! 50 West San Fernando Street, San José: a tower of rose granite tiles
//! with a wide pair of windows in every bay, thin silver ribs up the middle
//! of them and glass that turns the corners in white frames. A lower bay
//! steps out of its north and south sides. Under the roof of its west and
//! east sides runs a gallery of deep square openings with a round silver
//! ornament over each, and in front of the roof stands a curved white
//! panel on a steel frame. The foot is a tall floor of shop windows.
//!
//! Sources: the outline is OpenStreetMap's (way 45727377; © OpenStreetMap
//! contributors, ODbL), simplified. The heights (parapet 78.2 m, bays
//! 67.2 m, foot 8 m, panels to 80.8 m) are measured from the 2020 USGS 3DEP
//! lidar survey of the county. Windows, gallery and colors are by eye from
//! photographs on Wikimedia Commons, for shape and color only, of the west
//! side and the north-east corner; the other sides repeat them.

use super::kit::{circle, rect, Finish, Kit, Room};
use super::office_walls::{glass, paint, Frame, Wall, ROOF, SHADE};
use super::{Landmark, Replace};

pub const SAN_FERNANDO_50: Landmark = Landmark {
    name: "50 West San Fernando",
    at: (37.33390, -121.88930),
    replaces: &[Replace::Named("50 West")],
    bounds: [[-38.0, -1.5, -38.0], [40.0, 83.0, 40.0]],
    build,
};

const ROSE: u32 = 0x9E8175;
const GRANITE: Finish = Finish::Panels {
    rgb: ROSE,
    size: [1.48, 1.31],
    joint: 0.03,
    tone: 0.4,
};
const WINDOW: Finish = glass(Room::Office, 0x27303A, FLOOR as f32, FOOT as f32);
const SHOP: Finish = glass(Room::Shop, 0x42504F, FOOT as f32, FOOT as f32);
const WHITE: Finish = paint(0xD3D3CE);
const SILVER: Finish = Finish::Paint(0xB6BABD, 0.4, 0.4);
const FRAME: Finish = Finish::Paint(0x8E9296, 0.4, 0.5);
const DARK: Finish = Finish::Paint(0x33302F, 0.8, 0.0);

/// u runs along San Fernando Street toward 1st Street, v away from the
/// street, south-south-east.
const AXES: Frame = Frame {
    origin: [0.0, 0.0],
    bearing: 59.3,
};
/// The tower, and how far its bays reach along and out.
const WEST: f64 = -20.3;
const EAST: f64 = 20.0;
const NORTH: f64 = -17.0;
const SOUTH: f64 = 22.9;
const BAY: [f64; 2] = [-15.5, 15.1];
const OUT: [f64; 2] = [-21.5, 28.0];

/// The top of the tall foot, fifteen floors over it, and the parapet.
const FOOT: f64 = 8.0;
const FLOOR: f64 = 3.95;
const FLOORS: usize = 15;
const GALLERY: f64 = FOOT + FLOOR * FLOORS as f64;
const TOP: f64 = 78.2;
/// About how far apart the windows are, and their size.
const STEP: f64 = 4.43;
const PANE: [f64; 2] = [2.9, 2.65];

fn build(kit: &mut Kit) {
    let foot = AXES.block([WEST - 0.3, EAST + 0.3], [OUT[0] - 0.3, OUT[1] + 0.3]);
    let b = &mut kit.body;
    b.extrude(&foot, 0.0, FOOT - 0.2, GRANITE, ROOF);
    let tower = AXES.block([WEST, EAST], [NORTH, SOUTH]);
    b.extrude(&tower, FOOT - 0.5, GALLERY, GRANITE, ROOF);
    b.extrude(&AXES.block(BAY, OUT), FOOT - 0.5, GALLERY, GRANITE, ROOF);
    b.extrude(
        &AXES.block([-8.0, 7.0], [-5.0, 11.0]),
        76.0,
        79.2,
        GRANITE,
        ROOF,
    );
    kit.solid(&foot);

    // Every wall, clockwise, and whether its first and last corners stand
    // out, where the glass turns them.
    let ([w, e], [n, s], [a, z], [u0, u1]) = ([WEST, EAST], [NORTH, SOUTH], OUT, BAY);
    for (p, q, turns) in [
        ([w, s], [w, n], [true, true]),
        ([w, n], [u0, n], [true, false]),
        ([u0, n], [u0, a], [false, true]),
        ([u0, a], [u1, a], [true, true]),
        ([u1, a], [u1, n], [true, false]),
        ([u1, n], [e, n], [false, true]),
        ([e, n], [e, s], [true, true]),
        ([e, s], [u1, s], [true, false]),
        ([u1, s], [u1, z], [false, true]),
        ([u1, z], [u0, z], [true, true]),
        ([u0, z], [u0, s], [true, false]),
        ([u0, s], [w, s], [false, true]),
    ] {
        windows(kit, AXES.wall(p, q), turns);
    }
    for [u, v] in [
        [w, n],
        [e, n],
        [e, s],
        [w, s],
        [u0, a],
        [u1, a],
        [u1, z],
        [u0, z],
    ] {
        let post = rect(AXES.at(u, v), [0.3, 0.3], AXES.bearing);
        kit.body.extrude(&post, FOOT, GALLERY, WHITE, WHITE);
    }

    for wall in [AXES.wall([w, s], [w, n]), AXES.wall([e, n], [e, s])] {
        gallery(kit, wall);
        panel(kit, wall);
    }
    // The tower's roof stands back behind the bays' terraces.
    let crown = AXES.block([w + 2.6, e - 2.6], [n, s]);
    kit.body.extrude(&crown, GALLERY - 0.1, TOP, GRANITE, ROOF);
    for wall in [AXES.wall([w, n], [e, n]), AXES.wall([e, s], [w, s])] {
        for k in 1..=7 {
            let along = wall.length() / 9.0 * (k as f64 + 0.5);
            wall.pane(&mut kit.signature, along, GALLERY + 1.5, PANE, WINDOW);
        }
    }
    shops(kit);
}

/// The windows of one wall, floor by floor, in white frames, with a rib up
/// every row that does not turn a corner.
fn windows(kit: &mut Kit, wall: Wall, turns: [bool; 2]) {
    let (length, facing) = (wall.length(), wall.facing());
    let count = (length / STEP).round() as usize;
    let mut frames = Vec::new();
    let mut bars = Vec::new();
    for k in 0..count {
        let along = match (k, k + 1 == count) {
            (0, _) if turns[0] => PANE[0] / 2.0 + 0.1,
            (_, true) if turns[1] => length - PANE[0] / 2.0 - 0.1,
            _ => length / count as f64 * (k as f64 + 0.5),
        };
        // Seen from in front the wall runs from right to left.
        let u = length / 2.0 - along;
        for floor in 0..FLOORS {
            let y = FOOT + FLOOR * floor as f64 + 0.75;
            wall.pane(&mut kit.signature, along, y, PANE, WINDOW);
            let middle = y + PANE[1] / 2.0;
            frames.push([[u - 0.12, middle], [u + 0.12, middle]]);
            if count == 1 {
                bars.push([[u, y], [u, y + PANE[1]]]);
            }
        }
        if count > 1 && k > 0 && k + 1 < count {
            let rib = rect(wall.at(along, 0.12), [0.14, 0.3], facing + 90.0);
            kit.fine
                .extrude(&rib, FOOT - 0.6, GALLERY + 1.0, SILVER, SILVER);
        }
    }
    let [x, z] = wall.at(length / 2.0, 0.03);
    // One stroke behind each window, a little larger than it.
    kit.fine
        .strokes([x, 0.0, z], facing, &frames, PANE[1] + 0.16, WHITE);
    let [x, z] = wall.at(length / 2.0, 0.07);
    kit.fine.strokes([x, 0.0, z], facing, &bars, 0.08, SILVER);
    wall.lines(&mut kit.fine, &[FOOT + 0.05, GALLERY - 0.2], 0.4, WHITE);
}

/// The top of the west and east sides: a corner block with one more window
/// at each end, between them seven deep openings and their ornaments.
fn gallery(kit: &mut Kit, wall: Wall) {
    let length = wall.length();
    let step = length / 9.0;
    let block = |from: f64, to: f64, deep: f64| {
        [
            wall.at(from, 0.0),
            wall.at(to, 0.0),
            wall.at(to, -deep),
            wall.at(from, -deep),
        ]
    };
    for (from, to) in [(0.0, step), (length - step, length)] {
        kit.body
            .extrude(&block(from, to, 3.0), GALLERY - 0.1, TOP, GRANITE, ROOF);
    }
    let edge = PANE[0] / 2.0 + 0.1;
    for along in [edge, length - edge] {
        wall.pane(&mut kit.signature, along, GALLERY + 0.75, PANE, WINDOW);
    }
    let head = GALLERY + 5.0;
    kit.body
        .extrude(&block(step, length - step, 2.7), head, TOP, GRANITE, ROOF);
    for k in 1..=8 {
        let at = step * k as f64;
        kit.body.extrude(
            &block(at - 0.75, at + 0.75, 1.2),
            GALLERY - 0.1,
            head + 0.1,
            GRANITE,
            ROOF,
        );
    }
    let [x, z] = wall.at(length / 2.0, -2.55);
    let half = length / 2.0 - step;
    let shade = [[-half, 0.0], [half, 0.0], [half, 5.0], [-half, 5.0]];
    kit.fine.pane(&shade, [x, GALLERY, z], wall.facing(), SHADE);
    wall.lines(&mut kit.fine, &[TOP - 0.15], 0.3, WHITE);
    for k in 1..=7 {
        let along = step * (k as f64 + 0.5);
        wall.pane(&mut kit.signature, along, head + 0.7, [2.9, 2.9], DARK);
        for (radius, out, finish) in [(1.3, 0.08, SILVER), (0.9, 0.1, DARK), (0.45, 0.12, SILVER)] {
            let [x, z] = wall.at(along, out);
            let s = if radius < 0.5 {
                &mut kit.fine
            } else {
                &mut kit.signature
            };
            s.pane(
                &circle([0.0, 0.0], radius, 10),
                [x, head + 2.15, z],
                wall.facing(),
                finish,
            );
        }
        let bar = rect(wall.at(along, 0.14), [0.2, 0.2], wall.facing() + 90.0);
        kit.fine
            .extrude(&bar, head - 0.6, head + 1.7, SILVER, SILVER);
        // Glass rails.
        let [x, z] = wall.at(along, -0.3);
        kit.fine.strokes(
            [x, 0.0, z],
            wall.facing(),
            &[[[-1.4, GALLERY + 0.6], [1.4, GALLERY + 0.6]]],
            0.9,
            SHOP,
        );
    }
}

/// The curved white panel before the roof, on its steel.
fn panel(kit: &mut Kit, wall: Wall) {
    let middle = wall.length() / 2.0;
    // Out 0.8 m from the wall at its ends and 4.6 m in the middle.
    let bow = |along: f64| 4.6 - 3.8 * (along / 13.5).powi(2);
    let steps: Vec<f64> = (0..=8).map(|k| -13.5 + 13.5 * k as f64 / 4.0).collect();
    let mut plan: Vec<_> = steps.iter().map(|&t| wall.at(middle + t, bow(t))).collect();
    plan.extend(
        steps
            .iter()
            .rev()
            .map(|&t| wall.at(middle + t, bow(t) - 0.4)),
    );
    kit.body.extrude(&plan, 77.9, 80.8, WHITE, WHITE);
    for t in [-7.0, 0.0, 7.0] {
        let [x, z] = wall.at(middle + t, 0.0);
        let [a, b] = [
            wall.at(middle + t, bow(t) - 0.2),
            wall.at(middle + t * 0.6, -0.5),
        ];
        kit.body
            .bar([a[0], 78.6, a[1]], [b[0], 76.6, b[1]], 0.3, FRAME);
        kit.body
            .bar([a[0], 80.0, a[1]], [x, TOP - 0.2, z], 0.3, FRAME);
    }
}

/// The tall foot: shop windows under white heads, and on every side a way in
/// under a flat canopy.
fn shops(kit: &mut Kit) {
    let ([w, e], [n, s]) = ([WEST - 0.3, EAST + 0.3], [OUT[0] - 0.3, OUT[1] + 0.3]);
    let corners = [[w, n], [e, n], [e, s], [w, s]];
    for wall in AXES.walls(&corners) {
        let count = (wall.length() / STEP).round() as usize;
        let step = wall.length() / count as f64;
        for k in 0..count {
            let along = step * (k as f64 + 0.5);
            wall.pane(&mut kit.fine, along, 0.7, [2.9, 4.7], SHOP);
            let [x, z] = wall.at(along, 0.09);
            let bars = [[[0.0, 0.8], [0.0, 5.3]], [[-1.4, 3.3], [1.4, 3.3]]];
            kit.fine
                .strokes([x, 0.0, z], wall.facing(), &bars, 0.1, FRAME);
            // A white head over it with a silver stem up to the band.
            let bars = [[[-1.2, 5.75], [1.2, 5.75]]];
            kit.fine
                .strokes([x, 0.0, z], wall.facing(), &bars, 0.7, WHITE);
        }
        wall.lines(&mut kit.fine, &[0.35], 0.6, WHITE);
        let middle = wall.length() / 2.0;
        let [x, z] = wall.at(middle, 0.12);
        kit.fine
            .doors([x, 0.0, z], wall.facing(), [3.2, 3.0], [WHITE, SHOP]);
        let canopy = rect(wall.at(middle, 1.0), [4.4, 2.2], wall.facing() + 90.0);
        kit.fine.extrude(&canopy, 3.4, 3.65, WHITE, WHITE);
    }
}
