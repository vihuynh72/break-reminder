//! The ends of San José State University's football stadium. The south
//! end stand's back tier rises over the lower bowl on an open steel frame
//! to a blue fascia toward Alma Avenue, under a video board. A black steel
//! fence runs along Seventh Street and Alma Avenue, open at the stair up
//! the berm and at the service gate in the south-east corner. The north end,
//! cleared of its bleachers in 2019, is a paved terrace at street level
//! with tables under blue umbrellas, behind the big video board of 2020 on
//! two white legs.
//!
//! Sources: the tiers, the terrace and the boards' places are from USGS
//! aerial imagery (NAIP, public domain) and OpenStreetMap (way 1077882680,
//! the north board; way 1351008469, the fence; node 12498974667, the gate;
//! © OpenStreetMap contributors, ODbL); the boards' sizes
//! and colors by eye from photographs and the university's renderings of
//! the athletics center. See `stadium.rs` for the rest.

use super::kit::{band, bearing, inset, rect, stations, Finish, Kit};
use super::stadium::{
    at, block, path, rows, AXIS, BENCH, BLUE, CONCRETE, FIELD, GRANDSTAND, STEEL, WHITE,
};
use super::Landmark;

pub const SOUTH_STAND: Landmark = Landmark {
    name: "San José State's stadium, south stand and fence",
    at: FIELD,
    replaces: GRANDSTAND,
    bounds: [[-130.0, -1.5, -30.0], [105.0, 28.0, 135.0]],
    build: south_stand,
};

pub const NORTH_END: Landmark = Landmark {
    name: "San José State's stadium, north end",
    at: FIELD,
    replaces: GRANDSTAND,
    bounds: [[-75.0, -1.5, -105.0], [5.0, 29.0, -40.0]],
    build: north_end,
};

/// Black steel.
const IRON: Finish = Finish::Paint(0x24272A, 0.5, 0.5);
/// The perimeter fence's galvanized posts and rail, and the bright blue
/// windscreen hung on its chain link.
const POST: Finish = Finish::Paint(0x6E7477, 0.5, 0.6);
const WINDSCREEN: Finish = Finish::Paint(0x006BB3, 0.9, 0.0);
/// A screen's black, and the grey metal panels the boards are clad in
/// round its back.
const SCREEN: Finish = Finish::Paint(0x111418, 0.35, 0.1);
const CLADDING: Finish = Finish::Panels {
    rgb: 0x5A6068,
    size: [2.4, 1.2],
    joint: 0.03,
    tone: 0.35,
};
const GOLD: Finish = Finish::Paint(0xE2A72A, 0.5, 0.0);
/// The north board's legs, square pillars of tan concrete.
const PILLAR: Finish = Finish::Paint(0xC4B49C, 0.85, 0.0);
/// The south end's aluminium bleachers: their galvanized frame, the
/// undersides of their rows as the street sees them, and the pale panels
/// along their back.
const GALV: Finish = Finish::Paint(0x50565A, 0.5, 0.6);
const UNDERSIDE: Finish = Finish::Paint(0x6E6C67, 0.8, 0.2);
const BACK_SCREEN: Finish = Finish::Panels {
    rgb: 0xD6D7D2,
    size: [2.4, 1.1],
    joint: 0.02,
    tone: 0.25,
};

/// The south end's front, along the end of the turf.
const FRONT: f64 = 62.5;
/// The back tier, from the cross aisle to the back, and its treads.
const BACK: [f64; 2] = [19.5, 29.5];
const BACK_RISE: [f64; 2] = [10.6, 15.0];
/// Its ends across the field.
const ENDS: [f64; 2] = [-26.0, 27.0];
/// How far the streets round the stadium are above the field.
const STREET: f64 = 3.9;
/// The fence along Seventh Street, across the field, and along Alma
/// Avenue, down it; the service gate in it, across the field.
const SEVENTH: f64 = -96.5;
const ALMA: f64 = 94.6;
const GATE: [f64; 2] = [29.0, 39.0];

fn south_stand(kit: &mut Kit) {
    let [west, east] = ENDS;
    let front = path(&[[west, FRONT], [east, FRONT]]);
    let back = FRONT + BACK[1];
    kit.body.extrude(
        &block([west, east], [FRONT + 18.5, FRONT + BACK[0]]),
        0.0,
        9.6,
        CONCRETE,
        CONCRETE,
    );
    rows(
        &mut kit.body,
        &front,
        BACK,
        BACK_RISE,
        12,
        Some(0.5),
        [UNDERSIDE, BENCH],
    );
    kit.solid(&block([west, east], [FRONT + 18.5, back + 0.4]));
    // The rows' undersides in shade, under their back corners.
    let rise = (BACK_RISE[1] - BACK_RISE[0]) / 11.0;
    let low = BACK_RISE[0] - 0.5 - rise;
    kit.body.slab(
        &block([west, east], [FRONT + BACK[0], back]),
        [low, low + rise * 12.0],
        AXIS,
        0.2,
        UNDERSIDE,
    );
    // The pale screen along the back of the top rows.
    kit.body.extrude(
        &block([west, east], [back, back + 0.3]),
        14.2,
        16.4,
        BACK_SCREEN,
        BACK_SCREEN,
    );
    // The bleachers' frame: two lines of galvanized columns under the
    // tier, braced in the back.
    let tops: Vec<f64> = (0..=6)
        .map(|k| west + 1.0 + (east - west - 2.0) * f64::from(k) / 6.0)
        .collect();
    for (v, top) in [(FRONT + 24.0, 12.0), (back - 0.4, 14.4)] {
        for &u in &tops {
            let [x, z] = at(u, v);
            kit.fine
                .extrude(&rect([x, z], [0.4, 0.4], AXIS), 0.0, top, GALV, GALV);
        }
    }
    for w in tops.windows(2) {
        let ([xa, za], [xb, zb]) = (at(w[0], back - 0.4), at(w[1], back - 0.4));
        kit.fine.bar([xa, 4.5, za], [xb, 13.6, zb], 0.18, GALV);
        kit.fine.bar([xa, 13.6, za], [xb, 4.5, zb], 0.18, GALV);
    }
    // The fence, open at the stair up the berm, and the gate.
    fence(kit, &[[SEVENTH, -86.0], [SEVENTH, -9.3]]);
    fence(kit, &[[SEVENTH, -0.7], [SEVENTH, ALMA], [GATE[0], ALMA]]);
    fence(kit, &[[GATE[1], ALMA], [62.0, ALMA]]);
    for v in [-9.3, -0.7] {
        let [x, z] = at(SEVENTH, v);
        kit.fine.extrude(
            &rect([x, z], [0.8, 0.8], AXIS),
            0.0,
            STREET + 3.0,
            CONCRETE,
            BLUE,
        );
    }
    gate(kit);
    // The video board behind, 30 by 24 feet on two blue posts, toward the
    // field.
    let board = back + 1.6;
    board_on_legs(kit, [-4.6, 4.6], board, [16.0, 23.3], -1.0, (0.6, BLUE));
    let [x, z] = at(0.0, board - 0.75);
    kit.fine
        .letters([x, 19.2, z], AXIS + 180.0, "SPARTANS", 1.1, GOLD);
}

/// Chain link 2.4 m tall along `points` across and down the field, hung
/// with blue windscreen: galvanized posts about 3 m apart standing proud
/// of it under a top rail, solid to the car.
fn fence(kit: &mut Kit, points: &[[f64; 2]]) {
    let line = path(points);
    for [x, z] in stations(&line, 3.0) {
        kit.fine.extrude(
            &rect([x, z], [0.12, 0.12], AXIS),
            0.0,
            STREET + 2.45,
            POST,
            POST,
        );
    }
    for w in line.windows(2) {
        let ([xa, za], [xb, zb]) = (w[0], w[1]);
        let y = STREET + 2.4;
        kit.fine.bar([xa, y, za], [xb, y, zb], 0.07, POST);
        let length = (xb - xa).hypot(zb - za);
        let middle = [(xa + xb) / 2.0, STREET + 0.1, (za + zb) / 2.0];
        let screen = rect([0.0, 1.05], [length, 2.1], 90.0);
        let facing = bearing(w[0], w[1]) + 90.0;
        kit.fine.upright(&screen, middle, facing, 0.06, WINDSCREEN);
    }
    kit.solid(&band(&line, 0.3));
}

/// The service gate on Alma Avenue in the south-east corner: two posts and
/// two leaves of black steel swung open toward the field.
fn gate(kit: &mut Kit) {
    let (open, leaf) = (75f64.to_radians(), (GATE[1] - GATE[0]) / 2.0);
    for (hinge, way) in [(GATE[0], 1.0), (GATE[1], -1.0)] {
        let [x, z] = at(hinge, ALMA);
        kit.fine.extrude(
            &rect([x, z], [0.4, 0.4], AXIS),
            0.0,
            STREET + 2.9,
            IRON,
            IRON,
        );
        let end = at(hinge + way * leaf * open.cos(), ALMA - leaf * open.sin());
        let (a, b) = ([x, z], end);
        for y in [0.3, 1.2, 2.3].map(|y| STREET + y) {
            kit.fine.bar([a[0], y, a[1]], [b[0], y, b[1]], 0.07, IRON);
        }
        kit.fine.bar(
            [b[0], STREET + 0.1, b[1]],
            [b[0], STREET + 2.4, b[1]],
            0.07,
            IRON,
        );
        kit.fine.bar(
            [a[0], STREET + 0.3, a[1]],
            [b[0], STREET + 2.3, b[1]],
            0.05,
            IRON,
        );
    }
    kit.posts(&[at(GATE[0], ALMA), at(GATE[1], ALMA)], 0.3);
}

/// A video board from `u[0]` to `u[1]` across the field at `v` down it,
/// from `y[0]` to `y[1]` m up on two white legs, its screen on the side
/// `toward` the field: -1 up the field, 1 down it. Its back and ends are
/// grey metal panels, trimmed white at the top and the foot; its legs are
/// `leg` = (width, finish).
fn board_on_legs(
    kit: &mut Kit,
    u: [f64; 2],
    v: f64,
    y: [f64; 2],
    toward: f64,
    (width, finish): (f64, Finish),
) {
    let case = block(u, [v - 0.6, v + 0.6]);
    kit.body.extrude(&case, y[0], y[1], CLADDING, WHITE);
    for (from, to) in [(y[0], y[0] + 0.35), (y[1] - 0.35, y[1])] {
        kit.fine
            .extrude(&inset(&case, -0.06), from, to, WHITE, WHITE);
    }
    let face = v + toward * 0.6;
    kit.fine.extrude(
        &block([u[0] + 0.4, u[1] - 0.4], [face, face + toward * 0.1]),
        y[0] + 0.4,
        y[1] - 0.4,
        SCREEN,
        SCREEN,
    );
    let legs = [u[0] + (u[1] - u[0]) * 0.25, u[1] - (u[1] - u[0]) * 0.25];
    let half = width / 2.0;
    for leg in legs {
        kit.body.extrude(
            &block([leg - half, leg + half], [v - half, v + half]),
            0.0,
            y[0] + 0.1,
            finish,
            finish,
        );
    }
    kit.posts(&legs.map(|leg| at(leg, v)), half * 1.4);
}

/// The north end: the terrace at street level over the end of the field,
/// its rail and tables, and the big board at its back.
fn north_end(kit: &mut Kit) {
    let terrace = path(&[
        [-26.0, -90.0],
        [23.0, -90.0],
        [23.0, -71.0],
        [15.0, -63.5],
        [-26.0, -63.5],
    ]);
    kit.body.extrude(&terrace, 0.0, 3.6, CONCRETE, CONCRETE);
    kit.solid(&terrace);
    kit.fine.extrude(
        &block([-26.0, 15.0], [-63.45, -63.35]),
        0.0,
        1.2,
        BLUE,
        BLUE,
    );
    for (a, b) in [
        ([-26.0, -63.7], [15.0, -63.7]),
        ([15.0, -63.7], [22.8, -71.0]),
    ] {
        let ([xa, za], [xb, zb]) = (at(a[0], a[1]), at(b[0], b[1]));
        kit.fine.bar([xa, 4.65, za], [xb, 4.65, zb], 0.08, STEEL);
        kit.fine.bar([xa, 4.1, za], [xb, 4.1, zb], 0.05, STEEL);
    }
    // Tables under umbrellas along the front of the terrace.
    for k in 0..6 {
        let [x, z] = at(-20.0 + 6.5 * f64::from(k), -69.0);
        kit.fine.bar([x, 3.6, z], [x, 6.0, z], 0.08, STEEL);
        kit.fine.cone([x, z], 1.4, 5.6, 0.7, 8, BLUE);
        kit.fine.cylinder([x, z], 0.5, 4.3, 4.35, WHITE, WHITE);
    }
    board_on_legs(kit, [-14.5, 12.5], -84.5, [13.0, 24.0], 1.0, (2.4, PILLAR));
    let [x, z] = at(-1.0, -83.75);
    kit.fine
        .letters([x, 19.6, z], AXIS, "SAN JOSE STATE", 2.2, GOLD);
    kit.fine.letters([x, 16.2, z], AXIS, "SPARTANS", 1.8, WHITE);
    // The blue box on top with the stadium's name toward the field.
    kit.body
        .extrude(&block([-5.5, 3.5], [-85.0, -84.0]), 24.0, 28.4, BLUE, BLUE);
    let [x, z] = at(-1.0, -83.97);
    kit.fine.letters([x, 26.0, z], AXIS, "SPARTAN", 1.5, WHITE);
    kit.fine.letters([x, 24.7, z], AXIS, "STADIUM", 0.9, WHITE);
}
