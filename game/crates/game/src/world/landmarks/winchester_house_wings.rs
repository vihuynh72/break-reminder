//! What stands behind the Winchester Mystery House's front: the tall
//! flat-topped blocks and the hipped tower in its middle, the bell tower,
//! the wing that bridges the drive on a bank of white windows, the glass
//! roofs of the conservatory, the carriage house, and the long low wings
//! north and west. Sources as in `winchester_house.rs`; the sides no
//! photograph shows repeat their neighbours plainly.

use super::kit::{dir, rect, Finish, Kit, Room, Shapes};
use super::winchester_parts::{
    finial, gable, hip, sash, span, timbers, AT, BOARDS, EAST, FLAT, NORTH, OLIVE, ROOMS, SCALES,
    SHINGLES, SOUTH, WEST, WHITE,
};
use super::{Landmark, Replace};

pub const WINGS: Landmark = Landmark {
    name: "Winchester Mystery House, the wings",
    at: AT,
    replaces: &[
        Replace::Containing(37.318229, -121.951000),
        Replace::Containing(37.318639, -121.951307),
        // The huts on the lawn.
        Replace::Containing(37.317935, -121.950680),
        Replace::Containing(37.318628, -121.950873),
    ],
    bounds: [[-58.0, -2.5, -40.0], [46.0, 17.0, 62.0]],
    build,
};

/// The conservatory's panes, and the white bars between them.
const PANES: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: 0x9DB0B2,
    floor: 4.0,
    ground: 4.0,
};
const BELL: Finish = Finish::Paint(0x6B5A35, 0.4, 0.6);

fn build(kit: &mut Kit) {
    middle(kit);
    bell_tower(kit);
    south_wing(kit);
    conservatory(kit);
    west(kit);
    north_wing(kit);
    huts(kit);
}

/// A flat-topped block of shingles over dark boards, its parapet edged in
/// white, that stops the car.
fn block(kit: &mut Kit, x: [f64; 2], z: [f64; 2], top: f64) {
    let outline = span(x, z);
    let edge = span([x[0] - 0.15, x[1] + 0.15], [z[0] - 0.15, z[1] + 0.15]);
    let b = &mut kit.body;
    b.extrude(&outline, 0.0, 3.4, BOARDS, FLAT);
    b.extrude(&outline, 3.4, top, SCALES, FLAT);
    b.extrude(&edge, top - 0.55, top - 0.35, WHITE, SHINGLES);
    kit.solid(&outline);
}

/// Windows `[width, height]` m at each of `along` on the wall at `at`,
/// which faces `facing`: x where it looks north or south, z where it looks
/// east or west.
fn windows(s: &mut Shapes, at: f64, facing: f64, y: f64, along: &[f64], size: [f64; 2]) {
    for &p in along {
        let q = if facing == EAST || facing == WEST {
            [at, y, p]
        } else {
            [p, y, at]
        };
        sash(s, q, facing, size, [2, 2]);
    }
}

/// The highest part of the house, four storeys under a hipped roof, and
/// the gables and flat-topped towers round it.
fn middle(kit: &mut Kit) {
    block(kit, [-0.2, 10.2], [-0.3, 11.9], 11.1);
    block(kit, [-0.2, 5.8], [11.9, 15.3], 11.4);
    block(kit, [8.1, 14.2], [15.7, 22.0], 11.0);
    block(kit, [10.2, 17.0], [4.0, 15.7], 9.4);
    block(kit, [11.8, 17.0], [22.0, 27.6], 9.9);
    block(kit, [12.9, 19.2], [-7.9, 4.0], 8.9);
    block(kit, [5.8, 12.9], [-5.1, -0.3], 9.9);
    block(kit, [-9.7, -0.2], [-4.2, 4.6], 8.9);
    block(kit, [-13.0, 5.8], [-14.6, -4.2], 6.3);
    let b = &mut kit.body;
    // The tower's south wall is dark boards to its top.
    b.extrude(&span([8.0, 14.3], [21.9, 22.12]), 0.0, 10.9, BOARDS, BOARDS);
    b.extrude(&span([-0.1, 5.4], [4.2, 9.8]), 11.0, 11.8, OLIVE, FLAT);
    hip(b, [-0.6, 5.9], [3.9, 10.2], [11.8, 14.4]);
    hip(b, [10.4, 15.4], [6.0, 12.0], [9.4, 11.1]);
    gable(b, [12.3, 19.7], [-8.2, 4.2], NORTH, [8.8, 11.9]);
    gable(b, [5.6, 15.9], [-5.3, 0.2], EAST, [9.8, 11.6]);
    gable(b, [-10.0, -5.2], [-4.5, 0.4], NORTH, [8.9, 11.6]);
    gable(b, [-7.6, 0.0], [-3.8, 1.8], EAST, [8.9, 11.0]);
    b.extrude(&span([-5.4, -2.0], [1.0, 4.4]), 8.9, 10.3, SCALES, FLAT);
    hip(b, [-5.8, -1.6], [0.7, 4.7], [10.4, 12.6]);
    for (x, y, z) in [
        (2.65, 14.4, 7.05),
        (12.9, 11.1, 9.0),
        (16.0, 11.9, 4.1),
        (16.0, 11.9, -8.1),
        (-3.7, 12.6, 2.7),
    ] {
        finial(&mut kit.signature, [x, y, z], 1.6);
    }
    let f = &mut kit.fine;
    for y in [4.6, 8.4] {
        windows(f, 22.12, SOUTH, y, &[9.6, 12.6], [1.3, 1.3]);
        windows(f, 14.2, EAST, y, &[17.4, 20.4], [1.5, 1.3]);
        windows(f, 15.3, SOUTH, y, &[1.2, 4.4], [1.4, 1.6]);
        windows(f, -0.2, WEST, y, &[6.6, 9.8, 13.4], [1.3, 1.5]);
    }
    windows(f, 27.6, SOUTH, 4.6, &[13.4, 15.8], [1.4, 1.6]);
    windows(f, 27.6, SOUTH, 7.4, &[13.4, 15.8], [1.4, 1.3]);
    windows(f, -7.9, NORTH, 7.2, &[14.4, 17.6], [1.3, 1.2]);
    windows(
        f,
        -14.6,
        NORTH,
        4.2,
        &[-10.5, -7.0, -3.5, 0.0, 3.5],
        [1.4, 1.5],
    );
    windows(f, -9.7, WEST, 6.8, &[-2.4, 1.0], [1.3, 1.4]);
    timbers(
        f,
        [14.2, 18.9],
        EAST,
        &[-2.8, 0.0, 2.8],
        &[3.6, 6.3, 7.9, 10.1],
    );
}

/// The bell on its open frame of olive timbers under a hipped red cap.
fn bell_tower(kit: &mut Kit) {
    const C: [f64; 2] = [-3.6, 15.7];
    const FOOT: f64 = 6.8;
    let b = &mut kit.body;
    for (dx, dz) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let [x, z] = [C[0] + dx, C[1] + dz];
        b.bar([x, FOOT, z], [x, 11.3, z], 0.24, OLIVE);
    }
    b.extrude(&rect(C, [2.5, 2.5], 0.0), 11.2, 11.45, OLIVE, OLIVE);
    hip(
        b,
        [C[0] - 1.65, C[0] + 1.65],
        [C[1] - 1.6, C[1] + 1.6],
        [11.6, 13.0],
    );
    finial(&mut kit.signature, [C[0], 13.0, C[1]], 1.4);
    let f = &mut kit.fine;
    f.turned(C, &[[0.5, 9.9], [0.36, 10.3], [0.2, 10.7]], 8, 0.0, BELL);
    f.bar([C[0], 10.6, C[1]], [C[0], 11.3, C[1]], 0.1, OLIVE);
    for facing in [NORTH, EAST, SOUTH, WEST] {
        let out = dir(facing) * 1.02;
        let braces = [
            [[-1.0, 7.0], [1.0, 9.6]],
            [[1.0, 7.0], [-1.0, 9.6]],
            [[-1.0, 9.65], [1.0, 9.65]],
        ];
        f.strokes(
            [C[0] + out.x, 0.0, C[1] + out.y],
            facing,
            &braces,
            0.18,
            OLIVE,
        );
    }
}

/// The two-storey wing that runs south to the drive and crosses it, with a
/// bank of tall white windows over the arch toward the boulevard.
fn south_wing(kit: &mut Kit) {
    block(kit, [4.2, 10.0], [15.3, 30.6], 6.6);
    block(kit, [5.3, 15.0], [30.6, 37.5], 6.4);
    let b = &mut kit.body;
    let bridge = span([5.3, 20.0], [37.5, 44.3]);
    b.extrude(&bridge, 3.1, 6.5, SCALES, FLAT);
    b.extrude(
        &span([5.1, 20.6], [37.0, 44.8]),
        5.75,
        5.95,
        WHITE,
        SHINGLES,
    );
    b.extrude(&span([20.0, 20.12], [37.6, 44.2]), 3.9, 5.7, WHITE, WHITE);
    for z in [37.6, 44.0] {
        b.extrude(
            &span([5.3, 19.9], [z - 0.15, z + 0.15]),
            0.0,
            3.1,
            BOARDS,
            BOARDS,
        );
    }
    kit.solid(&bridge);
    let f = &mut kit.fine;
    for k in 0..7 {
        let z = 38.2 + 0.9 * f64::from(k);
        let sheet = [[-0.32, 0.0], [0.32, 0.0], [0.32, 1.45], [-0.32, 1.45]];
        f.pane(&sheet, [20.14, 4.05, z], EAST, ROOMS);
        let rail = [[[-0.32, 1.05], [0.32, 1.05]]];
        f.strokes([20.16, 4.05, z], EAST, &rail, 0.08, WHITE);
    }
    windows(f, 15.0, EAST, 4.1, &[32.2, 34.0, 35.8], [1.1, 1.4]);
    windows(f, 10.0, EAST, 4.1, &[23.5, 25.9, 28.3], [1.3, 1.4]);
    windows(f, 10.0, EAST, 1.0, &[24.5, 28.0], [1.3, 1.6]);
    windows(
        f,
        44.3,
        SOUTH,
        4.1,
        &[7.0, 10.0, 13.0, 16.0, 18.6],
        [1.2, 1.4],
    );
    windows(f, 4.2, WEST, 4.1, &[18.0, 21.5, 25.0, 28.5], [1.3, 1.4]);
}

/// The conservatory by the drive: a red roof with a white dormer under
/// three glazed peaks, and the gabled carriage house behind it.
fn conservatory(kit: &mut Kit) {
    let hall = span([5.5, 19.8], [48.2, 56.0]);
    let barn = span([-9.6, 0.0], [46.3, 59.2]);
    let b = &mut kit.body;
    b.extrude(&hall, 0.0, 3.3, OLIVE, FLAT);
    hip(b, [5.1, 20.2], [47.8, 56.4], [3.4, 5.9]);
    b.extrude(&barn, 0.0, 4.1, BOARDS, FLAT);
    gable(b, [-10.0, 0.6], [45.9, 59.6], NORTH, [3.9, 7.8]);
    b.extrude(&rect([-4.7, 52.6], [1.7, 1.7], 0.0), 7.0, 9.3, OLIVE, FLAT);
    hip(b, [-5.9, -3.5], [51.45, 53.75], [9.2, 10.5]);
    b.extrude(&span([18.0, 20.6], [50.9, 53.3]), 3.3, 5.0, WHITE, WHITE);
    kit.solid(&hall);
    kit.solid(&barn);
    let s = &mut kit.body;
    let root = std::f64::consts::SQRT_2;
    for (x, half) in [(7.6, 1.4), (12.2, 1.9), (17.0, 1.5)] {
        let c = [x, 52.1];
        s.extrude(
            &rect(c, [2.0 * half, 2.0 * half], 0.0),
            4.0,
            5.8,
            WHITE,
            WHITE,
        );
        s.turned(
            c,
            &[[root * (half + 0.2), 5.8], [0.12, 5.8 + half * 1.1]],
            4,
            0.0,
            PANES,
        );
        for (dx, dz) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            let foot = [x + dx * (half + 0.2), 5.83, 52.1 + dz * (half + 0.2)];
            kit.fine
                .bar(foot, [x, 5.85 + half * 1.1, 52.1], 0.12, WHITE);
        }
        finial(&mut kit.signature, [x, 5.8 + half * 1.1, 52.1], 1.0);
    }
    finial(&mut kit.signature, [-4.7, 10.5, 52.6], 1.1);
    let f = &mut kit.fine;
    windows(f, 20.6, EAST, 3.7, &[52.1], [1.9, 1.1]);
    windows(f, 19.8, EAST, 1.0, &[49.5, 54.7], [1.6, 1.7]);
    windows(f, 48.2, NORTH, 1.0, &[7.5, 10.5, 13.5, 16.5], [1.8, 1.7]);
    windows(f, 56.0, SOUTH, 1.0, &[7.5, 10.5, 13.5, 16.5], [1.8, 1.7]);
    windows(f, 0.0, EAST, 1.1, &[49.0, 53.0, 57.0], [1.2, 1.5]);
    windows(f, 59.2, SOUTH, 1.1, &[-7.3, -2.3], [1.2, 1.5]);
}

/// The west side: low flat blocks, a glazed roof among them, and a big
/// gable with a cupola.
fn west(kit: &mut Kit) {
    block(kit, [-31.0, -9.7], [0.8, 14.6], 5.7);
    block(kit, [-14.8, -4.6], [4.6, 14.2], 6.1);
    block(kit, [-34.8, -4.8], [14.6, 19.6], 7.1);
    let barn = span([-32.6, -22.0], [19.6, 38.4]);
    let b = &mut kit.body;
    b.extrude(&barn, 0.0, 6.2, SCALES, FLAT);
    gable(b, [-33.1, -21.3], [19.4, 38.8], NORTH, [6.0, 9.1]);
    b.extrude(
        &rect([-26.7, 29.5], [2.6, 2.6], 0.0),
        8.0,
        10.5,
        OLIVE,
        FLAT,
    );
    hip(b, [-28.4, -25.0], [27.85, 31.15], [10.5, 12.0]);
    hip(b, [-20.6, -14.2], [1.4, 8.0], [5.7, 8.9]);
    hip(b, [-9.8, -3.0], [12.6, 17.0], [7.0, 7.9]);
    kit.solid(&barn);
    finial(&mut kit.signature, [-26.7, 12.0, 29.5], 1.3);
    finial(&mut kit.signature, [-17.4, 8.9, 4.7], 1.3);
    let f = &mut kit.fine;
    windows(
        f,
        19.6,
        SOUTH,
        4.2,
        &[-19.0, -15.0, -11.0, -7.0],
        [1.4, 1.5],
    );
    windows(f, -32.6, WEST, 3.8, &[22.5, 26.5, 30.5, 34.5], [1.3, 1.5]);
    windows(f, -34.8, WEST, 4.2, &[17.1], [1.6, 1.5]);
    windows(f, 38.4, SOUTH, 3.8, &[-30.0, -27.3, -24.6], [1.3, 1.6]);
}

/// The long low wing along the north side, where visitors go in.
fn north_wing(kit: &mut Kit) {
    let hall = span([-26.8, 5.6], [-36.0, -16.0]);
    let west = span([-54.8, -26.8], [-26.0, -16.6]);
    let east = span([5.6, 14.4], [-29.0, -21.0]);
    let b = &mut kit.body;
    b.extrude(&hall, 0.0, 4.6, SCALES, FLAT);
    b.extrude(
        &span([-27.0, 5.8], [-36.2, -15.8]),
        4.1,
        4.3,
        WHITE,
        SHINGLES,
    );
    b.extrude(&west, 0.0, 4.5, BOARDS, FLAT);
    gable(b, [-55.2, -26.6], [-26.6, -16.0], EAST, [4.4, 6.9]);
    gable(b, [-26.9, -18.6], [-36.4, -22.0], NORTH, [4.5, 6.3]);
    b.extrude(&east, 0.0, 4.3, SCALES, FLAT);
    hip(b, [5.2, 14.9], [-29.5, -20.5], [4.4, 5.6]);
    for outline in [hall, west, east] {
        kit.solid(&outline);
    }
    let f = &mut kit.fine;
    windows(
        f,
        -36.0,
        NORTH,
        1.1,
        &[-24.6, -21.0, -14.0, -9.0, -4.0, 1.0],
        [1.6, 1.8],
    );
    windows(
        f,
        -26.0,
        NORTH,
        1.1,
        &[-52.0, -46.0, -40.0, -34.0],
        [1.4, 1.6],
    );
    windows(f, 14.4, EAST, 1.1, &[-27.0, -23.0], [1.6, 1.8]);
    windows(f, -29.0, NORTH, 1.1, &[8.0, 12.0], [1.6, 1.8]);
    windows(f, 5.6, EAST, 1.1, &[-33.5], [1.6, 1.8]);
}

/// The small huts on the lawn by the boulevard. No photograph shows them:
/// they are drawn plainly, as the house's own small roofs are.
fn huts(kit: &mut Kit) {
    for (x, z, top) in [
        ([31.4, 36.4], [49.7, 54.6], 5.1),
        ([38.8, 43.3], [50.0, 54.5], 4.7),
        ([17.9, 21.9], [-26.7, -23.5], 3.7),
    ] {
        let outline = span(x, z);
        let eave = top - 1.8;
        kit.body.extrude(&outline, 0.0, eave, SCALES, FLAT);
        let out = |[a, b]: [f64; 2]| [a - 0.5, b + 0.5];
        hip(&mut kit.body, out(x), out(z), [eave, top]);
        kit.solid(&outline);
        let middle = [(x[0] + x[1]) / 2.0, (z[0] + z[1]) / 2.0];
        windows(&mut kit.fine, x[1], EAST, 0.9, &[middle[1]], [1.5, 1.4]);
        windows(&mut kit.fine, z[1], SOUTH, 0.9, &[middle[0]], [1.5, 1.4]);
    }
}
