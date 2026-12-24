//! Sunnyvale's railway station on Evelyn Avenue: a slim clock tower of pale
//! block with a crown of steel fins, a canopy arched over the ticket hall
//! beside it, and the brick-cornered garage behind.
//!
//! Sources: the USGS 3DEP lidar of 2020 (public domain), on the outlines the
//! map has, for every wall, deck and height. Finishes, clocks and stairs are
//! by eye from two photographs on Wikimedia Commons (November 2018), for
//! shape and color only; the side toward Evelyn Avenue repeats the tracks'.

use super::kit::{dir, rect, Finish, Kit, Room};
use super::office_walls::{glass, paint, Frame, SHADE};
use super::{Landmark, Replace};

pub const STATION: Landmark = Landmark {
    name: "Sunnyvale Station",
    at: (37.378_25, -122.030_5),
    replaces: &[
        Replace::Containing(37.378_25, -122.030_5),
        Replace::Containing(37.378_43, -122.030_79),
    ],
    bounds: [[-52.0, -3.0, -36.0], [60.0, 24.5, 45.0]],
    build: station,
};

/// `u` runs east along the tracks and `v` south, from them to the avenue.
const SITE: Frame = Frame {
    origin: [0.0, 0.0],
    bearing: 112.5,
};

const BLOCK: Finish = Finish::Panels {
    rgb: 0xCFC6B5,
    size: [0.8, 0.4],
    joint: 0.03,
    tone: 0.18,
};
const CREAM: Finish = paint(0xD8CDB4);
const BRICK: Finish = Finish::Brick(0x9A5540);
const CONCRETE: Finish = paint(0xB4AB9C);
const STEEL: Finish = Finish::Paint(0x9CA6AC, 0.4, 0.3);
const DARK_STEEL: Finish = paint(0x4A3F3B);
const SHEET: Finish = Finish::Paint(0xC9CCC8, 0.4, 0.2);
const HANDS: Finish = paint(0x3A3228);
const SLIT: Finish = glass(Room::Stair, 0x2A3238, 3.6, 4.0);
const TICKETS: Finish = glass(Room::Lobby, 0x3A4A50, 4.0, 4.2);

fn station(kit: &mut Kit) {
    garage(kit);
    tower(kit);
    canopy(kit);
}

/// Three decks open between concrete beams, the half toward the tracks
/// climbing westward by one more, and brick at the ends.
fn garage(kit: &mut Kit) {
    const U: [f64; 2] = [-17.0, 56.6];
    const V: [f64; 2] = [-16.2, 22.0];
    let shell = SITE.block(U, V);
    kit.solid(&shell);
    let b = &mut kit.body;
    b.extrude(
        &SITE.block([U[0] + 1.2, U[1] - 1.2], [V[0] + 1.2, V[1] - 1.2]),
        0.0,
        10.0,
        SHADE,
        CONCRETE,
    );
    for [y0, y1] in [[0.0, 1.0], [3.1, 4.4], [6.5, 7.8], [9.9, 11.4]] {
        b.extrude(&shell, y0, y1, CONCRETE, CONCRETE);
    }
    let ramp = SITE.block([U[0], 50.0], [V[0], -1.0]);
    b.sloped(
        &ramp,
        9.8,
        [11.4, 14.9],
        SITE.bearing + 180.0,
        CONCRETE,
        CONCRETE,
    );
    for k in 0..8 {
        let u = 4.0 + 6.0 * f64::from(k);
        for (v, top) in [(V[0] + 0.3, 11.0), (V[1] - 0.3, 11.0)] {
            b.extrude(
                &rect(SITE.at(u, v), [0.7, 0.7], SITE.bearing),
                0.0,
                top,
                CONCRETE,
                CONCRETE,
            );
        }
    }
    // Brick round the ends, with a pale course near its top.
    for (u, v, top) in [
        ([-17.3, -3.0], [-16.5, -8.0], 15.2),
        ([-17.3, -8.0], [-8.0, 22.3], 13.0),
        ([47.0, 56.9], [-16.5, -7.0], 13.0),
        ([47.0, 56.9], [13.0, 22.3], 13.0),
        ([-8.0, 1.0], [14.0, 22.3], 13.0),
    ] {
        b.extrude(&SITE.block(u, v), 0.0, top, BRICK, CONCRETE);
        let course = SITE.block([u[0] - 0.05, u[1] + 0.05], [v[0] - 0.05, v[1] + 0.05]);
        b.extrude(&course, top - 1.5, top - 1.25, CREAM, CREAM);
        b.extrude(&course, top - 0.1, top + 0.15, CONCRETE, CONCRETE);
    }
    // The open stairs in the corner by the tower.
    for k in 0..4 {
        let y = 3.4 * f64::from(k + 1);
        let landing = SITE.block([-20.6, -17.0], [-15.6, -11.6]);
        b.extrude(&landing, y - 0.2, y, DARK_STEEL, DARK_STEEL);
        let at = |u: f64, y: f64| {
            let [x, z] = SITE.at(u, -15.4);
            [x, y, z]
        };
        let [low, high] = if k % 2 == 0 {
            [-20.4, -17.2]
        } else {
            [-17.2, -20.4]
        };
        b.bar(at(low, y - 3.4), at(high, y - 0.1), 0.35, DARK_STEEL);
        kit.fine
            .bar(at(-20.5, y + 1.0), at(-17.1, y + 1.0), 0.08, DARK_STEEL);
    }
}

/// The clock tower: a square shaft with a lower one against it, slits up
/// its stairs, a clock on each side and a crown of upright steel fins.
fn tower(kit: &mut Kit) {
    const U: [f64; 2] = [-24.1, -20.2];
    const V: [f64; 2] = [-9.6, -5.1];
    let shaft = SITE.block(U, V);
    let side = SITE.block([-24.1, -18.0], [-11.5, -9.4]);
    let back = SITE.block([-20.4, -17.4], [-10.0, -5.5]);
    let hall = SITE.block([-26.8, -17.0], [-14.4, -2.7]);
    kit.solid(&hall);
    let b = &mut kit.body;
    b.extrude(&hall, 0.0, 4.2, BLOCK, CONCRETE);
    b.extrude(&shaft, 0.0, 22.0, BLOCK, CONCRETE);
    b.extrude(&side, 0.0, 18.3, BLOCK, SHEET);
    b.extrude(&back, 0.0, 16.7, BLOCK, SHEET);
    let middle = [(U[0] + U[1]) / 2.0, (V[0] + V[1]) / 2.0];
    let half = [(U[1] - U[0]) / 2.0, (V[1] - V[0]) / 2.0];
    // Its sides: how far out each is, along which axis, and its bearing.
    let along = SITE.bearing;
    let faces = [
        (SITE.at(U[0], middle[1]), along + 180.0, half[1]),
        (SITE.at(middle[0], V[1]), along + 90.0, half[0]),
        (SITE.at(U[1], middle[1]), along, half[1]),
        (SITE.at(middle[0], V[0]), along - 90.0, half[0]),
    ];
    for ([x, z], facing, half) in faces {
        let wide = 2.0 * half;
        kit.signature.upright(
            &[[-1.35, 0.0], [1.35, 0.0], [1.35, 2.7], [-1.35, 2.7]],
            [x, 18.8, z],
            facing,
            0.14,
            CREAM,
        );
        let out = dir(facing) * 0.09;
        let dial = [x + out.x, 20.15, z + out.y];
        let mut marks: Vec<[[f64; 2]; 2]> = (0..12)
            .map(|k| {
                let (sin, cos) = (f64::from(k) * 30.0).to_radians().sin_cos();
                [[0.95 * sin, 0.95 * cos], [1.12 * sin, 1.12 * cos]]
            })
            .collect();
        marks.extend([[[0.0, 0.0], [0.35, 0.45]], [[0.0, 0.0], [-0.1, 0.9]]]);
        kit.signature.strokes(dial, facing, &marks, 0.1, HANDS);
        // Fins round the crown, taller toward the middle of a side.
        for k in 0..=7 {
            let t = f64::from(k) / 7.0 - 0.5;
            let p = dir(facing - 90.0) * (wide * t);
            let foot = [x + p.x, z + p.y];
            let rise = 23.3 + 0.5 * (1.0 - 2.0 * t.abs());
            kit.signature
                .extrude(&rect(foot, [0.32, 0.08], facing), 21.6, rise, STEEL, STEEL);
        }
        for (k, y) in [5.4, 9.0, 12.6, 16.2].into_iter().enumerate() {
            let at = [x + out.x * 0.4, y, z + out.y * 0.4];
            let slit = [[0.4, 0.0], [1.05, 0.0], [1.05, 1.5], [0.4, 1.5]];
            kit.signature.pane(&slit, at, facing, SLIT);
            if k > 0 {
                let ledge = rect([x, z], [0.7, 1.7], facing);
                kit.fine.extrude(&ledge, y - 1.3, y - 1.1, CREAM, CREAM);
            }
        }
    }
    let ring = SITE.block([U[0] - 0.1, U[1] + 0.1], [V[0] - 0.1, V[1] + 0.1]);
    kit.body.extrude(&ring, 21.7, 22.05, STEEL, CONCRETE);
}

/// The sheet-steel canopy over the forecourt, arched on five ribs that run
/// on past it down to the ground, and the ticket windows under it.
fn canopy(kit: &mut Kit) {
    const ARC: [[f64; 2]; 8] = [
        [-24.0, 5.4],
        [-27.0, 6.1],
        [-30.0, 6.35],
        [-33.2, 5.9],
        [-36.4, 4.7],
        [-40.0, 3.0],
        [-43.4, 1.3],
        [-45.8, -0.2],
    ];
    const V: [f64; 2] = [-15.7, -0.4];
    for w in ARC[..5].windows(2) {
        let [[u0, y0], [u1, y1]] = [w[0], w[1]];
        let strip = SITE.block([u1, u0], V);
        // It rises toward the higher of its two edges.
        let up = if y0 > y1 {
            SITE.bearing
        } else {
            SITE.bearing + 180.0
        };
        kit.body.slab(
            &strip,
            [y0.min(y1) + 0.25, y0.max(y1) + 0.25],
            up,
            0.16,
            SHEET,
        );
    }
    let mut feet = Vec::new();
    for k in 0..5 {
        let v = V[0] + 0.5 + (V[1] - V[0] - 1.0) * f64::from(k) / 4.0;
        for w in ARC.windows(2) {
            let [a, c] = [w[0], w[1]].map(|[u, y]| {
                let [x, z] = SITE.at(u, v);
                [x, y - 0.12, z]
            });
            kit.signature.bar(a, c, 0.32, CREAM);
        }
        feet.push(SITE.at(-44.8, v));
    }
    kit.posts(&feet, 0.4);
    let posts = [SITE.at(-36.0, -13.0), SITE.at(-36.0, -3.0)];
    kit.fine.columns(&posts, 0.7, 0.0, 4.7, CREAM);
    kit.posts(&posts, 0.4);
    // The hall's front, toward the forecourt.
    let west = SITE.bearing + 180.0;
    for v in [-11.6, -5.6] {
        let [x, z] = SITE.at(-26.86, v);
        kit.fine
            .doors([x, 0.0, z], west, [2.6, 2.5], [STEEL, TICKETS]);
    }
    let [x, z] = SITE.at(-26.86, -8.55);
    kit.fine.letters([x, 3.1, z], west, "Tickets", 0.5, HANDS);
}
