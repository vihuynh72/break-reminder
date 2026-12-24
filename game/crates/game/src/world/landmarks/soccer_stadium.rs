//! The soccer stadium on Coleman Avenue across from the airport (2015): one
//! steep tier of blue seats round three sides of the pitch, under thin
//! roofs that fall outward from their front edge, on an open frame of dark
//! steel whose struts lean out past the back of the stands. The north-east
//! end, toward the airport, is open: a long bar under a video board that
//! shows both ways, three flagpoles and two light towers. The gate is a low
//! white canopy at the north corner.
//!
//! Sources: the outlines of the stands, the pitch, the gate and the bar are
//! OpenStreetMap's (ways 347759538, 347759652, 942764397 and 358444836;
//! © OpenStreetMap contributors, ODbL). Every height and the lines of the
//! frame are measured from the USGS 3DEP lidar survey of 2020 (public
//! domain): the roof's front edge stands 24.05 m over the pitch and its back
//! 22.85 m. The plan was checked on USGS aerial imagery (NAIP, public
//! domain); the pitch's markings are the laws of the game's. Colors and the
//! press box are by eye from photographs on Wikimedia Commons.

use super::kit::{arc, band, dir, rect, Finish, Kit, Room, Shapes};
use super::stadium::{light_tower, rows};
use super::{Landmark, Replace};
use crate::street_names::signs;

/// The stands, their roofs and the frame, which carry the stadium's name.
pub const SOCCER_STADIUM: Landmark = Landmark {
    name: "San José Soccer Stadium",
    at: PITCH,
    replaces: REPLACED,
    bounds: [[-122.0, -1.5, -90.0], [97.0, 26.0, 131.0]],
    build: stands,
};

pub const SOCCER_FIELD: Landmark = Landmark {
    name: "San José Soccer Stadium, field and open end",
    at: PITCH,
    replaces: REPLACED,
    bounds: [[-68.0, -1.5, -120.0], [80.0, 27.0, 77.0]],
    build: field,
};

/// The middle of the grass, at its level; every height is measured from it.
const PITCH: (f64, f64) = (37.351162, -121.924603);
/// The stands, the gate's canopy and the roof of the bar.
const REPLACED: &[Replace] = &[
    Replace::Containing(37.351448, -121.925177),
    Replace::Containing(37.352029, -121.924810),
    Replace::Containing(37.351717, -121.924176),
];
/// The bearing down the pitch from the open end to the closed one.
const AXIS: f64 = 212.1;

/// The frame's dark blue-grey steel.
const STEEL: Finish = Finish::Paint(0x4E555C, 0.55, 0.4);
/// The roof: pale metal from above, dark decking from below.
const ROOF: Finish = Finish::Paint(0xA9B4B8, 0.6, 0.3);
const DECKING: Finish = Finish::Paint(0x33383D, 0.8, 0.2);
/// The precast steps from below, and the stairs up through the seats.
const PRECAST: Finish = Finish::Paint(0x7F8284, 0.9, 0.0);
const CONCRETE: Finish = Finish::Paint(0xB4B2AB, 0.9, 0.0);
/// The seats' three blues.
const SEATS: [Finish; 3] = [
    Finish::Paint(0x3F8CC6, 0.6, 0.0),
    Finish::Paint(0x2A6CA8, 0.6, 0.0),
    Finish::Paint(0x1C4A7C, 0.6, 0.0),
];
/// The lit band round the front of the tier.
const RIBBON: Finish = Finish::Paint(0x1F55D6, 0.4, 0.0);
const PANELS: Finish = Finish::Panels {
    rgb: 0xC9CBC8,
    size: [2.4, 1.2],
    joint: 0.03,
    tone: 0.3,
};
const SHUTTER: Finish = Finish::Paint(0x5B6268, 0.6, 0.4);
const WHITE: Finish = Finish::Paint(0xE6E7E3, 0.6, 0.0);
const WOOD: Finish = Finish::Paint(0x7A4F33, 0.7, 0.0);
const PRESS_GLASS: Finish = Finish::Glass {
    room: Room::Office,
    tint: 0x56646E,
    floor: 3.0,
    ground: PRESS[1] as f32,
};
const BLACK: Finish = Finish::Paint(0x17191C, 0.6, 0.1);
const LAMP: Finish = Finish::Paint(0xDCDFDD, 0.3, 0.3);
const TURF: Finish = Finish::Paint(0x3F7C35, 0.9, 0.0);
const MOWN: Finish = Finish::Paint(0x4C8C3E, 0.9, 0.0);
const LINE: Finish = Finish::Paint(0xF2F3EE, 0.8, 0.0);
/// The board's case and its two screens.
const CASE: Finish = Finish::Paint(0x2B2F35, 0.6, 0.2);
const SCREEN: Finish = Finish::Paint(0x24479E, 0.35, 0.0);
const BLANK: Finish = Finish::Paint(0x8E949A, 0.5, 0.0);

/// How far across from the middle the tier's front rail is, the ends of
/// the stands at the open end, and the closed end's front rail.
const RAIL: f64 = 43.5;
const OPEN: f64 = -52.0;
const CLOSED: f64 = 68.5;
/// The tier: its rows, how far back they run from the rail, and their
/// treads' heights, first and last.
const ROWS: usize = 28;
const DEEP: f64 = 25.0;
const RISE: [f64; 2] = [4.2, 18.5];
/// The frame, as distances across from the middle: the beam of lamps at
/// the front, the columns, and the beam past the back of the roof. The
/// closed end repeats them [`END`] m further down the pitch.
const FRONT: f64 = 43.3;
const COLUMN: f64 = 69.0;
const BACK: f64 = 76.5;
const END: f64 = 26.0;
/// The top of each column, where its strut starts to lean out.
const KNEE: f64 = 9.0;
/// The girt along the struts: how far out, and how high.
const GIRT: [f64; 2] = [72.55, 15.25];
const BAY: f64 = 9.15;
/// The press box's foot, sill, head and top.
const PRESS: [f64; 4] = [14.0, 18.8, 21.0, 22.2];

/// A point `u` m across the pitch toward the south-east and `v` m down it
/// toward the closed end, from its middle.
fn at(u: f64, v: f64) -> [f64; 2] {
    let p = dir(AXIS - 90.0) * u + dir(AXIS) * v;
    [p.x, p.y]
}

fn path(points: &[[f64; 2]]) -> Vec<[f64; 2]> {
    points.iter().map(|&[u, v]| at(u, v)).collect()
}

fn block(u: [f64; 2], v: [f64; 2]) -> Vec<[f64; 2]> {
    let middle = at((u[0] + u[1]) / 2.0, (v[0] + v[1]) / 2.0);
    rect(middle, [(v[1] - v[0]).abs(), (u[1] - u[0]).abs()], AXIS)
}

/// The line round the front of the stands `by` m out from the rail, its
/// two corners at the closed end cut.
fn front(by: f64) -> Vec<[f64; 2]> {
    let line = path(&[
        [-RAIL, OPEN],
        [-RAIL, CLOSED - 7.5],
        [-RAIL + 6.5, CLOSED],
        [RAIL - 6.5, CLOSED],
        [RAIL, CLOSED - 7.5],
        [RAIL, OPEN],
    ]);
    band(&line, 2.0 * by)[..line.len()].to_vec()
}

/// The top of the roof's steel `out` m across from the middle.
fn steel(out: f64) -> f64 {
    24.05 - (out - 50.0) * 1.2 / 20.3
}

fn stands(kit: &mut Kit) {
    tier(kit);
    concourse(kit);
    roof(kit);
    frame(kit);
    press_box(kit);
    for side in [-1.0, 1.0] {
        end_board(kit, side);
    }
}

/// The one tier of seats, its rows in three blues, the lit band along its
/// front, the stairs up through it and the few rows at the level of the
/// grass before it.
fn tier(kit: &mut Kit) {
    let depth = DEEP / ROWS as f64;
    let rise = (RISE[1] - RISE[0]) / (ROWS - 1) as f64;
    let rail = front(0.0);
    for k in 0..ROWS {
        let (near, tread) = (depth * k as f64, RISE[0] + rise * k as f64);
        let blue = SEATS[[0, 1, 0, 2, 1][k % 5]];
        rows(
            &mut kit.body,
            &rail,
            [near, near + depth],
            [tread, tread],
            1,
            Some(1.3),
            [PRECAST, blue],
        );
    }
    let ribbon = band(&front(-0.2), 0.3);
    kit.body.extrude(&ribbon, 3.1, 4.5, RIBBON, STEEL);
    let mut stair = |foot: [f64; 2], outward: f64| {
        let out = dir(outward) * (DEEP / 2.0);
        let middle = [foot[0] + out.x, foot[1] + out.y];
        let low = RISE[0] + 0.12;
        kit.fine.slab(
            &rect(middle, [DEEP, 1.2], outward),
            [low, low + rise * ROWS as f64],
            outward,
            0.75,
            CONCRETE,
        );
    };
    for k in 0..10 {
        let v = -46.0 + 11.4 * f64::from(k);
        stair(at(-RAIL, v), AXIS + 90.0);
        stair(at(RAIL, v), AXIS - 90.0);
    }
    for k in -3..=3 {
        stair(at(10.5 * f64::from(k), CLOSED), AXIS);
    }
    let low = path(&[
        [-37.7, OPEN + 2.0],
        [-37.7, 57.5],
        [-33.7, 62.8],
        [33.7, 62.8],
        [37.7, 57.5],
        [37.7, OPEN + 2.0],
    ]);
    let [seats, _, _] = SEATS;
    rows(
        &mut kit.fine,
        &low,
        [0.0, 5.0],
        [0.4, 1.9],
        4,
        None,
        [CONCRETE, seats],
    );
    let middle = band(&low, 5.0)[..low.len()].to_vec();
    kit.solid(&band(&middle, 5.0));
}

/// The low buildings along the concourse under the back of the stands,
/// with shutters toward the street.
fn concourse(kit: &mut Kit) {
    let out = COLUMN - 0.4;
    // Each building, the way its back faces and the middle of its back.
    for (outline, facing, back) in [
        (
            block([-54.0, -out], [-50.0, 66.0]),
            AXIS + 90.0,
            at(-out, 8.0),
        ),
        (block([54.0, out], [-50.0, 66.0]), AXIS - 90.0, at(out, 8.0)),
        (
            block([-50.0, 50.0], [80.0, out + END]),
            AXIS,
            at(0.0, out + END),
        ),
    ] {
        kit.body.extrude(&outline, 0.0, 5.0, PANELS, CONCRETE);
        kit.solid(&outline);
        for along in [-36.0, -12.0, 12.0, 36.0] {
            let step = dir(facing + 90.0) * along;
            let [x, z] = [back[0] + step.x, back[1] + step.y];
            let shutter = rect([x, z], [0.16, 3.0], facing);
            kit.fine.extrude(&shutter, 1.1, 3.9, SHUTTER, SHUTTER);
            kit.fine.service_door([x, 1.1, z], facing, 3.0);
        }
    }
}

/// The three roofs, mitred at the corners: a thin pale deck over a dark
/// one, falling outward.
fn roof(kit: &mut Kit) {
    let ([near, far], [top, low]) = ([50.0, 70.3], [24.05, 22.85]);
    let side = |s: f64| {
        path(&[
            [s * near, OPEN],
            [s * near, near + END],
            [s * far, far + END],
            [s * far, OPEN],
        ])
    };
    let end = path(&[
        [-near, near + END],
        [near, near + END],
        [far, far + END],
        [-far, far + END],
    ]);
    for (outline, inward) in [
        (side(-1.0), AXIS - 90.0),
        (side(1.0), AXIS + 90.0),
        (end, AXIS + 180.0),
    ] {
        kit.body.slab(&outline, [low, top], inward, 0.12, ROOF);
        let under = [low - 0.12, top - 0.12];
        kit.body.slab(&outline, under, inward, 0.4, DECKING);
    }
}

/// The open steel frame: every 9 m a bent of a column, a strut leaning out
/// from its head past the back of the roof, a raker under the roof and a
/// prop from the last row to the raker; beams along the front, the back and the
/// struts, and crossed braces in every fourth bay.
fn frame(kit: &mut Kit) {
    // A point `out` m across from the middle of the bent at `s` along a
    // stand: the north-west side, the south-east one and the closed end.
    let on = |stand: usize, s: f64, out: f64, y: f64| {
        let [x, z] = match stand {
            0 => at(-out, s),
            1 => at(out, s),
            _ => at(s, out + END),
        };
        [x, y, z]
    };
    for stand in 0..3 {
        let (first, count) = if stand < 2 {
            (OPEN + 1.0, 16)
        } else {
            (-6.5 * BAY, 14)
        };
        for k in 0..count {
            let s = first + BAY * f64::from(k);
            // Past the roof's hip a raker starts at the hip.
            let hip = if stand < 2 { s - END } else { s.abs() };
            bent(kit, |out, y| on(stand, s, out, y), hip.max(FRONT));
            if hip < FRONT {
                let seat = on(stand, s, COLUMN - 0.3, RISE[1] - 1.0);
                let head = on(stand, s, 64.0, steel(64.0) - 0.3);
                kit.fine.bar(seat, head, 0.35, STEEL);
            }
            if k % 4 == 1 {
                let t = s + BAY;
                for (a, b) in [(s, t), (t, s)] {
                    let (foot, head) = (
                        on(stand, a, COLUMN, KNEE),
                        on(stand, b, BACK, steel(BACK) - 0.3),
                    );
                    kit.fine.bar(foot, head, 0.25, STEEL);
                }
            }
        }
        for (out, y, size) in [
            (FRONT, steel(FRONT) - 0.3, 0.5),
            (GIRT[0], GIRT[1], 0.45),
            (BACK, steel(BACK) - 0.3, 0.5),
        ] {
            let [from, to] = if stand < 2 {
                [OPEN, out + END]
            } else {
                [-out, out]
            };
            let (a, b) = (on(stand, from, out, y), on(stand, to, out, y));
            kit.signature.bar(a, b, size, STEEL);
        }
        // The lamps hang from the front beam in clusters.
        let lamps = if stand < 2 { 9 } else { 6 };
        for k in 0..lamps {
            let s = if stand < 2 { -45.0 } else { -32.5 } + 13.0 * f64::from(k);
            let ([x, y, z], facing) = (
                on(stand, s, FRONT - 0.45, steel(FRONT) - 1.1),
                [AXIS - 90.0, AXIS + 90.0, AXIS + 180.0][stand],
            );
            let cluster = rect([x, z], [0.3, 4.0], facing);
            kit.fine.extrude(&cluster, y, y + 0.6, LAMP, STEEL);
        }
    }
    for side in [-1.0, 1.0] {
        bent(
            kit,
            |out, y| {
                let [x, z] = at(side * out, out + END);
                [x, y, z]
            },
            FRONT,
        );
    }
}

/// One bent of the frame, its raker starting `inner` m out: `on` places a
/// point so many meters out and up.
fn bent(kit: &mut Kit, on: impl Fn(f64, f64) -> [f64; 3], inner: f64) {
    let under = |out: f64| on(out, steel(out) - 0.3);
    let knee = on(COLUMN, KNEE);
    let foot = on(COLUMN, 0.0);
    kit.signature.bar(foot, knee, 0.5, STEEL);
    kit.signature.bar(knee, under(BACK), 0.45, STEEL);
    kit.fine.bar(under(inner), under(BACK), 0.55, STEEL);
    kit.posts(&[[foot[0], foot[2]]], 0.4);
}

/// The press box over the last rows of the north-west stand: white walls,
/// a band of glass and one of wood under the roof.
fn press_box(kit: &mut Kit) {
    let [foot, sill, head, top] = PRESS;
    let (u, v) = ([-61.0, -68.4], [-10.0, 28.0]);
    let outline = block(u, v);
    kit.body.extrude(&outline, foot, sill, WHITE, WHITE);
    kit.body.extrude(&outline, sill, head, PRESS_GLASS, WHITE);
    let fascia = block([u[0] + 0.3, u[1]], [v[0] - 0.3, v[1] + 0.3]);
    kit.body.extrude(&fascia, head, top, WOOD, WOOD);
}

/// The black board along the raking end of a stand (`side` -1 north-west,
/// 1 south-east) with the city's name running up it, toward the airport.
fn end_board(kit: &mut Kit, side: f64) {
    let facing = AXIS + 180.0;
    let ([u, low], [far, high]) = ([RAIL, 2.7], [COLUMN, 17.8]);
    let tall = 2.6;
    // Seen from in front, right is toward the north-west.
    let corners = [[u, low], [far, high], [far, high + tall], [u, low + tall]];
    let outline = corners.map(|[u, y]| [-side * u, y]);
    let [x, z] = at(0.0, OPEN - 0.2);
    kit.body.upright(&outline, [x, 0.0, z], facing, 0.25, BLACK);
    let slope = (high - low).atan2(far - u) * -side;
    let middle = [-side * (u + far) / 2.0, (low + high + tall) / 2.0];
    let [x, z] = at(0.0, OPEN - 0.34);
    raked(
        &mut kit.fine,
        "SAN JOSE",
        [x, 0.0, z],
        facing,
        middle,
        slope,
    );
}

/// `text` in capitals 1.7 m tall about `middle` [u, v] of the plane through
/// `at` facing `facing`, turned `slope` radians up from level.
fn raked(shapes: &mut Shapes, text: &str, at: [f64; 3], facing: f64, middle: [f64; 2], slope: f64) {
    const TALL: f64 = 1.7;
    const WEIGHT: f64 = 0.17;
    let (sin, cos) = slope.sin_cos();
    let width: f64 = text.chars().map(|c| f64::from(signs::advance(c))).sum();
    let gap = f64::from(signs::advance('I')) / 2.0;
    let mut left = gap - width / 2.0;
    let mut lines = Vec::new();
    for c in text.chars() {
        for stroke in signs::strokes(c).1 {
            let points: Vec<[f64; 2]> = stroke
                .iter()
                .map(|p| {
                    let a = (left + f64::from(p.x)) * TALL;
                    let b = (f64::from(p.y) - 0.5) * (1.0 - WEIGHT) * TALL;
                    [middle[0] + a * cos - b * sin, middle[1] + a * sin + b * cos]
                })
                .collect();
            lines.extend(points.windows(2).map(|w| [w[0], w[1]]));
        }
        left += f64::from(signs::advance(c));
    }
    shapes.strokes(at, facing, &lines, WEIGHT * TALL, WHITE);
}

/// The grass, its lines and goals, and what stands at the open end.
fn field(kit: &mut Kit) {
    pitch(kit);
    board(kit);
    gate(kit);
    for u in [-26.7, -24.0, -21.3] {
        let [x, z] = at(u, -72.3);
        let top = if u == -24.0 { 16.0 } else { 13.5 };
        kit.signature.bar([x, 0.0, z], [x, top, z], 0.2, WHITE);
        kit.posts(&[[x, z]], 0.2);
    }
    for u in [-37.7, 38.4] {
        light_tower(kit, at(u, -79.8), 25.5, AXIS);
    }
}

/// The pitch, 115 by 74 yards, mown in bands across. Its goal lines are
/// not as far from the middle of the grass, which reaches further behind
/// the closed end's goal.
fn pitch(kit: &mut Kit) {
    const GRASS: f64 = 0.1;
    const PAINT: f64 = 0.13;
    const LINES: f64 = 0.16;
    const HALF: f64 = 37.0 * 0.9144;
    const GOALS: [f64; 2] = [-48.8, 56.4];
    let [open, closed] = GOALS;
    let grass = block([-37.0, 37.0], [-53.0, 62.5]);
    kit.body.extrude(&grass, 0.0, GRASS, TURF, TURF);
    let mown = (closed - open) / 20.0;
    for k in 0..10 {
        let v = open + mown * 2.0 * f64::from(k);
        let strip = block([-HALF, HALF], [v, v + mown]);
        kit.body.extrude(&strip, GRASS, PAINT, MOWN, MOWN);
    }
    let f = &mut kit.fine;
    let mut line = |a: [f64; 2], b: [f64; 2]| {
        // Square ends, so lines meet at their corners.
        let h = 0.06;
        let (u, v) = (
            [a[0].min(b[0]) - h, a[0].max(b[0]) + h],
            [a[1].min(b[1]) - h, a[1].max(b[1]) + h],
        );
        f.extrude(&block(u, v), GRASS, LINES, LINE, LINE);
    };
    let half_way = (open + closed) / 2.0;
    for v in [open, half_way, closed] {
        line([-HALF, v], [HALF, v]);
    }
    for u in [-HALF, HALF] {
        line([u, open], [u, closed]);
    }
    for (goal, into) in [(open, 1.0), (closed, -1.0)] {
        for (wide, deep) in [(40.32, 16.5), (18.32, 5.5)] {
            let (u, v) = (wide / 2.0, goal + into * deep);
            line([-u, v], [u, v]);
            line([-u, goal], [-u, v]);
            line([u, goal], [u, v]);
        }
    }
    const CIRCLE: f64 = 9.15;
    let ring = [CIRCLE - 0.06, CIRCLE + 0.06];
    f.ring(at(0.0, half_way), ring, GRASS, LINES, LINE);
    for (goal, toward) in [(open, AXIS), (closed, AXIS + 180.0)] {
        // The arc of 10 yards round the penalty spot outside the box.
        let spot = at(0.0, goal + if goal < 0.0 { 11.0 } else { -11.0 });
        let turn = (5.5 / CIRCLE).acos().to_degrees();
        let curve = arc(spot, CIRCLE, [toward - turn, toward + turn], 6);
        f.extrude(&band(&curve, 0.12), GRASS, LINES, LINE, LINE);
    }
    for goal in GOALS {
        goal_frame(kit, goal);
    }
}

/// A goal on the line `goal` m down the pitch, 8 yards by 8 feet.
fn goal_frame(kit: &mut Kit, goal: f64) {
    let (half, bar, deep) = (3.72, 2.5, 2.0 * goal.signum());
    let point = |u: f64, v: f64, y: f64| {
        let [x, z] = at(u, goal + v);
        [x, y, z]
    };
    let f = &mut kit.fine;
    f.bar(point(-half, 0.0, bar), point(half, 0.0, bar), 0.12, LINE);
    for u in [-half, half] {
        f.bar(point(u, 0.0, 0.0), point(u, 0.0, bar), 0.12, LINE);
        f.bar(point(u, 0.0, bar), point(u, deep, 0.1), 0.08, LINE);
        f.bar(point(u, 0.0, 0.2), point(u, deep, 0.2), 0.08, LINE);
    }
    f.bar(point(-half, deep, 0.2), point(half, deep, 0.2), 0.08, LINE);
    kit.posts(&[at(-half, goal), at(half, goal)], 0.15);
}

/// The bar across the open end, 37 m long under one flat roof, and over it
/// the video board with a screen each way between small panels, and the
/// stadium's name box on top.
fn board(kit: &mut Kit) {
    let middle = -73.5;
    let counter = block([-14.0, 14.0], [-75.5, -71.5]);
    kit.body.extrude(&counter, 0.0, 2.3, WOOD, STEEL);
    kit.solid(&counter);
    let canopy = block([-18.3, 18.7], [-77.0, -68.5]);
    kit.body.extrude(&canopy, 5.35, 5.65, STEEL, ROOF);
    let mut posts = Vec::new();
    for u in [-17.0, -8.5, 0.0, 8.5, 17.0] {
        let leg = at(u, middle);
        kit.body
            .extrude(&rect(leg, [0.5, 0.5], AXIS), 0.0, 8.1, STEEL, STEEL);
        posts.push(leg);
        for v in [-76.4, -69.1] {
            let post = at(u, v);
            kit.fine
                .extrude(&rect(post, [0.2, 0.2], AXIS), 0.0, 5.4, STEEL, STEEL);
            posts.push(post);
        }
    }
    kit.posts(&posts, 0.25);
    let case = block([-18.3, 18.5], [middle - 0.9, middle + 0.9]);
    kit.body.extrude(&case, 8.0, 15.05, CASE, CASE);
    let name = block([-5.2, 5.4], [middle - 0.4, middle + 0.4]);
    kit.body.extrude(&name, 15.6, 18.3, BLANK, BLANK);
    for u in [-4.0, 4.2] {
        let stub = rect(at(u, middle), [0.3, 0.3], AXIS);
        kit.body.extrude(&stub, 15.0, 15.7, STEEL, STEEL);
    }
    for (toward, facing) in [(1.0, AXIS), (-1.0, AXIS + 180.0)] {
        let v = middle + toward * 0.95;
        let screen = block([-7.1, 7.3], [v - 0.1, v + 0.1]);
        kit.body.extrude(&screen, 8.4, 14.7, SCREEN, SCREEN);
        for y in [8.4, 11.75] {
            for u in [-15.1, -10.0, 10.2, 15.3] {
                let panel = block([u - 2.3, u + 2.3], [v - 0.1, v + 0.1]);
                kit.fine.extrude(&panel, y, y + 2.95, BLANK, BLANK);
            }
        }
        let [x, z] = at(0.1, middle + toward * 0.42);
        kit.fine
            .weighted_letters([x, 16.2, z], facing, "SAN JOSE", 1.5, 0.15, WHITE);
    }
}

/// The gate at the north corner: a white canopy on posts, 41 m long, with
/// ticket offices under its two ends.
fn gate(kit: &mut Kit) {
    let (u, v) = ([-70.0, -60.0], [-93.0, -52.5]);
    kit.body.extrude(&block(u, v), 5.0, 5.5, WHITE, ROOF);
    for ends in [[-92.0, -80.0], [-66.0, -53.5]] {
        let office = block([-69.0, -63.0], ends);
        kit.body.extrude(&office, 0.0, 5.05, PANELS, PANELS);
        kit.solid(&office);
    }
    let posts: Vec<[f64; 2]> = [-90.0, -80.0, -73.0, -66.0, -56.0]
        .iter()
        .map(|&v| at(-60.6, v))
        .collect();
    for &p in &posts {
        let post = rect(p, [0.3, 0.3], AXIS);
        kit.body.extrude(&post, 0.0, 5.05, STEEL, STEEL);
    }
    kit.posts(&posts, 0.25);
}
