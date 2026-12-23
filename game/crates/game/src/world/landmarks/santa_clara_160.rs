//! The office tower at 160 West Santa Clara Street, San José (1988):
//! fifteen floors faced in pale pink granite tiles, with a square dark
//! window set deep in every bay. Each corner is cut back in steps, one bay
//! above the fourth floor and two near the top, so that the corners climb
//! in peaks, and the parapet rises over the middle of the north and south
//! faces. It stands on two floors of dark red granite round shop windows,
//! with a tall glass entrance in a white frame on Santa Clara Street, and
//! backs on to an open garage of three decks behind a grid of pipes.
//!
//! Sources: the outline and address are OpenStreetMap's (ways 39018522
//! and 496341439; © OpenStreetMap contributors, ODbL). The cut corners and
//! every height (roof 55.2 m, middle parapets 57.8 m, plant 59.0 m,
//! corners 14.2 m and 43.2 m, west wing 10.8 m, garage 8.7 m) are measured
//! from the 2020 USGS 3DEP lidar survey of the county. Windows, granite
//! and colors are by eye from photographs, for shape and color only. The
//! west side and the garage's east side are drawn plainly.

use super::kit::{Finish, Kit, Room};
use super::office_walls::{Frame, Wall};
use super::{Landmark, Replace};

pub const SANTA_CLARA_160: Landmark = Landmark {
    name: "160 West Santa Clara",
    at: (37.33457, -121.89295),
    replaces: &[Replace::Containing(37.33457, -121.89295)],
    bounds: [[-45.0, -1.5, -45.0], [45.0, 60.0, 45.0]],
    build,
};

const STONE: u32 = 0xCBBDB5;
const TILES: Finish = Finish::Panels {
    rgb: STONE,
    size: [1.28, 1.21],
    joint: 0.04,
    tone: 0.35,
};
/// The deep heads and jambs of the windows, and the line along the
/// parapets.
const REVEAL: Finish = Finish::Ink {
    rgb: 0x5E463C,
    under: STONE,
    rough: 0.8,
    metal: 0.0,
};
const COPING: Finish = Finish::Paint(0x9A7F74, 0.8, 0.0);
const WINDOW: Finish = Finish::Glass {
    room: Room::Office,
    tint: 0x232A33,
    floor: FLOOR as f32,
    ground: 0.0,
};
const RED: Finish = Finish::Panels {
    rgb: 0x5F352D,
    size: [0.77, 1.2],
    joint: 0.03,
    tone: 0.4,
};
const SHOP: Finish = Finish::Glass {
    room: Room::Shop,
    tint: 0x2A3034,
    floor: 5.6,
    ground: 5.6,
};
const SIGNS: Finish = Finish::Paint(0xCFD2D2, 0.6, 0.0);
const WHITE: Finish = Finish::Paint(0xE2E6E8, 0.5, 0.0);
const ICE: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: 0x7FA9B8,
    floor: 11.0,
    ground: 11.0,
};
const FRAME: Finish = Finish::Paint(0x8E9296, 0.4, 0.5);
const CONCRETE: Finish = Finish::Paint(0x968B7C, 0.9, 0.0);
const DARK: Finish = Finish::Paint(0x191B1D, 0.8, 0.0);
const ROOF: Finish = Finish::Deck(1);

/// u runs along Santa Clara Street toward San Pedro Street, v away from
/// Santa Clara Street, south-south-east.
const AXES: Frame = Frame {
    origin: [0.0, 0.0],
    bearing: 58.9,
};
/// The tower's sides, twelve bays by nine, and the width of a bay.
const WEST: f64 = -20.3;
const EAST: f64 = 25.8;
const NORTH: f64 = -30.2;
const SOUTH: f64 = 4.6;
const BAY: [f64; 2] = [(EAST - WEST) / 12.0, (SOUTH - NORTH) / 9.0];

/// The top of the red granite, the height of a floor, and the middle of
/// the lowest row of windows over it.
const BASE: f64 = 6.1;
const FLOOR: f64 = 3.625;
const ROW: f64 = 7.7;
/// Where the corners step back, once and then twice, and the roof.
const STEPS: [f64; 2] = [14.2, 43.2];
const TOP: f64 = 55.2;

/// The outline with every corner cut back `steps` bays, in single bays,
/// clockwise from the north-west.
fn outline(steps: usize) -> Vec<[f64; 2]> {
    let mut stair = vec![[0, steps]];
    for k in 0..steps {
        stair.push([k + 1, steps - k]);
        stair.push([k + 1, steps - k - 1]);
    }
    let mut plan = Vec::new();
    for (u, v) in [(WEST, NORTH), (EAST, NORTH), (EAST, SOUTH), (WEST, SOUTH)] {
        let [su, sv] = [(u == WEST), (v == NORTH)].map(|low| if low { 1.0 } else { -1.0 });
        let corner =
            |&[a, b]: &[usize; 2]| [u + su * BAY[0] * a as f64, v + sv * BAY[1] * b as f64];
        if su == sv {
            plan.extend(stair.iter().map(corner));
        } else {
            plan.extend(stair.iter().rev().map(corner));
        }
    }
    plan.dedup();
    plan
}

fn build(kit: &mut Kit) {
    tower(kit);
    street(kit);
    garage(kit);
}

/// A row of windows about `y`, one in each bay of a wall, with the dark of
/// their heads and of the jamb on one side.
fn windows(kit: &mut Kit, wall: Wall, y: f64, high: f64) {
    let count = (wall.length() / 3.85).round() as usize;
    let bay = wall.length() / count as f64;
    let half = high / 2.0;
    let mut shade = Vec::new();
    for k in 0..count {
        let along = bay * (k as f64 + 0.5);
        wall.pane(&mut kit.signature, along, y - half, [2.2, high], WINDOW);
        let u = along - wall.length() / 2.0;
        shade.push([[u - 0.95, y + half - 0.15], [u + 0.95, y + half - 0.15]]);
        shade.push([[u - 0.95, y - half + 0.15], [u - 0.95, y + half - 0.45]]);
    }
    let [x, z] = wall.at(wall.length() / 2.0, 0.07);
    kit.fine
        .strokes([x, 0.0, z], wall.facing(), &shade, 0.3, REVEAL);
}

fn tower(kit: &mut Kit) {
    let tiers = [
        (0, [BASE, STEPS[0]], 0..2),
        (1, STEPS, 2..10),
        (2, [STEPS[1], TOP], 10..13),
    ];
    for (steps, [from, to], rows) in tiers {
        let plan = outline(steps);
        kit.body.extrude(&AXES.plan(&plan), from, to, TILES, ROOF);
        for wall in AXES.walls(&plan) {
            for row in rows.clone() {
                // The garage hides the lowest row at the back and the west
                // wing the one on that side.
                let turned = (wall.facing() - AXES.bearing).rem_euclid(360.0).round();
                if row == 0 && (turned == 90.0 || turned == 180.0) {
                    continue;
                }
                let high = if row == 12 { 2.8 } else { 2.1 };
                windows(kit, wall, ROW + FLOOR * row as f64, high);
            }
            // A coping where a step ends: the walls between run on up.
            let half = wall.length() / 2.0;
            let edge = if steps == 2 { 0.0 } else { half - 3.8 };
            let y = to - 0.15;
            let [x, z] = wall.at(half, 0.06);
            let ends = [[[-half, y], [-edge, y]], [[edge, y], [half, y]]];
            kit.fine
                .strokes([x, 0.0, z], wall.facing(), &ends, 0.3, COPING);
        }
    }

    // The raised middles of the parapet, over a narrow window on every
    // floor between the two middle bays.
    let middle = (WEST + EAST) / 2.0;
    let sides = [middle - 4.6, middle + 4.6];
    for v in [[NORTH, NORTH + 3.5], [SOUTH - 3.5, SOUTH]] {
        kit.body
            .extrude(&AXES.block(sides, v), TOP - 0.2, 57.8, TILES, ROOF);
    }
    for (a, b) in [
        ([WEST, NORTH], [EAST, NORTH]),
        ([EAST, SOUTH], [WEST, SOUTH]),
    ] {
        let wall = AXES.wall(a, b);
        for row in 1..13 {
            let high = if row == 12 { 2.8 } else { 2.1 };
            let y = ROW + FLOOR * row as f64 - high / 2.0;
            wall.pane(
                &mut kit.signature,
                wall.length() / 2.0,
                y,
                [0.7, high],
                WINDOW,
            );
        }
    }
    kit.body.extrude(
        &AXES.block([-6.5, 12.7], [-19.0, -6.0]),
        TOP - 0.2,
        59.0,
        TILES,
        ROOF,
    );
}

/// The two red floors with their shop windows, the low wing on the west
/// and the entrance.
fn street(kit: &mut Kit) {
    let wing = [-24.6, WEST + 0.1];
    let foot = AXES.block([wing[0], EAST], [NORTH, SOUTH]);
    kit.body.extrude(&foot, 0.0, BASE + 0.1, RED, ROOF);
    kit.body
        .extrude(&AXES.block(wing, [NORTH, SOUTH]), BASE, 10.8, TILES, ROOF);
    kit.solid(&foot);
    let west = AXES.wall([wing[0], SOUTH], [wing[0], NORTH]);
    windows(kit, west, ROW, 2.1);

    let north = AXES.wall([WEST, NORTH], [EAST, NORTH]);
    let east = AXES.wall([EAST, NORTH], [EAST, SOUTH]);
    for (wall, count) in [(north, 12), (east, 9)] {
        let bay = wall.length() / count as f64;
        let mut signs = Vec::new();
        for k in 0..count {
            let along = bay * (k as f64 + 0.5);
            wall.pane(&mut kit.signature, along, 0.5, [3.0, 4.7], SHOP);
            let u = along - wall.length() / 2.0;
            signs.push([[u - 1.15, 3.2], [u + 1.15, 3.2]]);
        }
        let [x, z] = wall.at(wall.length() / 2.0, 0.08);
        kit.fine
            .strokes([x, 0.0, z], wall.facing(), &signs, 0.7, SIGNS);
        // The deep line under the pale tiles.
        wall.lines(&mut kit.fine, &[5.75], 0.12, DARK);
    }
    for along in [5.76, 44.1] {
        let [x, z] = north.at(along, 0.1);
        kit.fine
            .doors([x, 0.0, z], north.facing(), [2.0, 2.6], [FRAME, SHOP]);
    }

    // The entrance: ice-pale glass three floors tall in a white frame.
    let middle = (WEST + EAST) / 2.0;
    let face = NORTH - 1.1;
    for u in [[middle - 3.4, middle - 2.9], [middle + 2.9, middle + 3.4]] {
        let post = AXES.block(u, [face, NORTH + 0.2]);
        kit.body.extrude(&post, 0.0, 10.4, WHITE, WHITE);
    }
    let head = AXES.block([middle - 3.4, middle + 3.4], [face, NORTH + 0.2]);
    kit.body.extrude(&head, 10.4, 11.0, WHITE, WHITE);
    let glass = AXES.block([middle - 2.9, middle + 2.9], [face + 0.4, NORTH + 0.2]);
    kit.body.extrude(&glass, 0.0, 10.4, ICE, ICE);
    kit.solid(&head);
    let front = AXES.wall([middle - 2.9, face + 0.4], [middle + 2.9, face + 0.4]);
    front.uprights(&mut kit.fine, 4, [0.0, 10.4], 0.08, FRAME);
    let [x, z] = front.at(2.9, 0.08);
    kit.fine
        .doors([x, 0.0, z], front.facing(), [2.8, 2.6], [FRAME, ICE]);
    let [x, z] = front.at(4.6, 0.1);
    kit.fine
        .letters([x, 3.4, z], front.facing(), "160", 0.6, DARK);
}

fn garage(kit: &mut Kit) {
    let [west, east, south] = [-26.2, 25.6, 32.2];
    let plan = AXES.block([west, east], [SOUTH - 0.1, south]);
    kit.body.extrude(&plan, 0.0, 8.7, CONCRETE, ROOF);
    kit.solid(&plan);

    // Open decks at the back, behind their grid of pipes.
    let back = AXES.wall([east, south], [west, south]);
    back.lines(&mut kit.signature, &[1.3, 4.3, 7.1], 2.1, DARK);
    back.uprights(&mut kit.fine, 27, [0.0, 8.7], 0.09, FRAME);
    back.lines(&mut kit.fine, &[2.7, 5.7, 8.6], 0.12, FRAME);

    // On San Pedro Street the red granite and the tiles run on, round
    // dark openings.
    let side = AXES.wall([east, SOUTH], [east, south]);
    let [red, pale] = [0x5F352D, STONE].map(|rgb| Finish::Paint(rgb, 0.8, 0.0));
    side.lines(&mut kit.signature, &[2.9], 5.8, red);
    side.lines(&mut kit.signature, &[7.25], 2.9, pale);
    let bay = side.length() / 7.0;
    let mut gaps = Vec::new();
    for k in 0..7 {
        let u = bay * (k as f64 - 3.0);
        gaps.push([[u, 0.3], [u, 4.9]]);
    }
    let [x, z] = side.at(side.length() / 2.0, 0.1);
    kit.signature
        .strokes([x, 0.0, z], side.facing(), &gaps, 2.7, DARK);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn corners_step_back_a_bay_at_a_time() {
        assert_eq!(outline(0).len(), 4);
        for steps in [1, 2] {
            let plan = outline(steps);
            assert_eq!(plan.len(), 4 * (2 * steps + 1));
            assert_eq!(plan[0], [WEST, NORTH + BAY[1] * steps as f64]);
            // Clockwise: every wall is a whole number of bays long.
            for wall in AXES.walls(&plan) {
                let bays = [wall.length() / BAY[0], wall.length() / BAY[1]];
                assert!(bays.iter().any(|b| (b - b.round()).abs() < 1e-6));
            }
        }
    }
}
