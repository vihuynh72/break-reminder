//! San José Buddhist Church Betsuin, 640 North 5th Street (1937): a hall
//! raised on a verandah under one great hip-and-gable roof of red-brown
//! tile that steepens as it climbs to a tan ridge, white gables crossed
//! with dark timber, brown posts, wide dark steps, and two green bronze
//! lanterns on the lawn. Its office, low hall and annex, one outline with
//! it in the map, are in `japantown_temple_halls.rs`.
//!
//! Sources: the outline is OpenStreetMap's (way 350497031; © OpenStreetMap
//! contributors, ODbL) and the ridge's height is Santa Clara County's
//! (11.8 m). The roof's curve, the eaves, the posts and the steps are
//! measured on four photographs on Wikimedia Commons (category "Betsuin
//! Buddhist Temple (San Jose, California)"), looked at for shape and color
//! only.

use super::kit::{bearing, circle, dir, rect, stations, Finish, Kit, Room, Shapes};
use super::{Landmark, Replace};

pub const BETSUIN: Landmark = Landmark {
    name: "San José Buddhist Church Betsuin",
    at: OUTLINE,
    replaces: CHURCH,
    bounds: [[-28.0, -1.5, -19.0], [16.0, 13.0, 28.0]],
    build,
};

/// The middle of the church's outline, and the map building it stands on.
pub(super) const OUTLINE: (f64, f64) = (37.350045, -121.894600);
pub(super) const CHURCH: &[Replace] = &[Replace::Containing(37.350045, -121.894600)];

/// The way the street runs, south-east, and the way the church faces.
pub(super) const ALONG: f64 = 149.3;
pub(super) const FRONT: f64 = ALONG + 90.0;
/// The church's middle, along the street and back from it.
const MIDDLE: f64 = 3.07;
const RIDGE: f64 = 3.6;
/// The roof's section: meters out from the ridge and up. The foot is the
/// eave; each piece above it is steeper than the last.
const CURVE: [[f64; 2]; 5] = [
    [10.55, 4.45],
    [7.95, 5.62],
    [5.55, 6.94],
    [3.05, 8.64],
    [0.0, 11.23],
];
/// Half the eaves' length along the street, and half the gables'.
const EAVE: f64 = 12.0;
const GABLE: f64 = 7.6;
/// How far in from the corners the hips run, and the slope they part.
const HIP: f64 = EAVE - GABLE;
const LOW: f64 = 0.45;
/// How the eaves lift toward a corner: meters from it, and up.
const LIFT: [[f64; 2]; 3] = [[3.2, 0.0], [1.4, 0.12], [0.0, 0.38]];
/// Where the porch's eave ends, and how far out and up it is.
const PORCH: [f64; 3] = [6.3, 12.67, 3.85];
/// The carved end of a ridge that runs down the roof.
const TAIL: [[f64; 2]; 6] = [
    [-0.6, -0.05],
    [0.6, -0.05],
    [0.42, 0.3],
    [0.3, 0.7],
    [-0.3, 0.7],
    [-0.42, 0.3],
];
/// The verandah's floor.
const FLOOR: f64 = 1.1;

pub(super) const TILE: Finish = Finish::Tile(0x4E342D);
/// The tiles between the rows on the skirt, the rows, and their round ends.
const HOLLOW: Finish = Finish::Paint(0x3B2823, 0.9, 0.0);
pub(super) const ROW: Finish = Finish::Paint(0x634239, 0.8, 0.0);
const END: Finish = Finish::Paint(0x7C4530, 0.6, 0.0);
/// The tiles' ends along the gables' edges.
const RAKE: Finish = Finish::Paint(0x543730, 0.85, 0.0);
/// The ridges and their end tiles.
const TAN: Finish = Finish::Paint(0x9A8464, 0.85, 0.0);
const LATTICE: Finish = Finish::Paint(0xE4DAC2, 0.85, 0.0);
pub(super) const TIMBER: Finish = Finish::Paint(0x4B4039, 0.8, 0.0);
pub(super) const EAVES: Finish = Finish::Paint(0x33281F, 0.9, 0.0);
const RAIL: Finish = Finish::Paint(0x9C8060, 0.8, 0.0);
pub(super) const WHITE: Finish = Finish::Stucco(0xECE6D8);
pub(super) const GUTTER: Finish = Finish::Paint(0xE9E3D2, 0.6, 0.0);
/// The white ends of the rafters under the dark eaves.
const RAFTER: Finish = Finish::Ink {
    rgb: 0xEFEADC,
    under: 0x33281F,
    rough: 0.8,
    metal: 0.0,
};
const SASH: Finish = Finish::Ink {
    rgb: 0xD9D3C3,
    under: 0x3C4246,
    rough: 0.7,
    metal: 0.0,
};
const DOOR: Finish = Finish::Paint(0x7A3B22, 0.6, 0.0);
const JOINT: Finish = Finish::Ink {
    rgb: 0x4A2214,
    under: 0x7A3B22,
    rough: 0.7,
    metal: 0.0,
};
const GOLD: Finish = Finish::Paint(0xC79A3C, 0.4, 0.6);
const STEP: Finish = Finish::Paint(0x4A4A4C, 0.9, 0.0);
const STONE: Finish = Finish::Paint(0xA8A69E, 0.9, 0.0);
const BRONZE: Finish = Finish::Paint(0x6F7540, 0.7, 0.2);
/// The lanterns' latticed panes.
const SCREEN: Finish = Finish::Paint(0xA9AC88, 0.6, 0.0);
const BLOCK: Finish = Finish::Paint(0xA9A8A2, 0.95, 0.0);
const GLASS: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: 0x3C4246,
    floor: 4.0,
    ground: 5.0,
};

/// A point `u` m along the street and `v` m toward it.
pub(super) fn at(u: f64, v: f64) -> [f64; 2] {
    let p = dir(ALONG) * u + dir(FRONT) * v;
    [p.x, p.y]
}

/// The same, `h` m up.
pub(super) fn up(u: f64, v: f64, h: f64) -> [f64; 3] {
    let [x, z] = at(u, v);
    [x, h, z]
}

pub(super) fn block([u0, u1]: [f64; 2], [v0, v1]: [f64; 2]) -> Vec<[f64; 2]> {
    rect(
        at((u0 + u1) / 2.0, (v0 + v1) / 2.0),
        [u1 - u0, v1 - v0],
        ALONG,
    )
}

pub(super) fn plan(corners: &[[f64; 2]]) -> Vec<[f64; 2]> {
    corners.iter().map(|&[u, v]| at(u, v)).collect()
}

/// How high the church's roof is `d` m out from its ridge.
fn height(d: f64) -> f64 {
    let k = (1..CURVE.len() - 1)
        .find(|&k| d >= CURVE[k][0])
        .unwrap_or(CURVE.len() - 1);
    let ([d0, h0], [d1, h1]) = (CURVE[k - 1], CURVE[k]);
    h0 + (h1 - h0) * (d0 - d) / (d0 - d1)
}

fn build(kit: &mut Kit) {
    roof(kit);
    gables(kit);
    ridges(kit);
    hall(kit);
    verandah(kit);
    lanterns(kit);
}

/// A point `x` m along the street and `d` m toward it from the middle of
/// the church's ridge, `h` m up.
fn on(x: f64, d: f64, h: f64) -> [f64; 3] {
    up(MIDDLE + x, RIDGE + d, h)
}

/// The tiled slopes: gabled roofs one in another, each steeper and
/// narrower than the last, whose union is the curve; the porch's roof
/// running on down from the front slope; and the skirt round them.
fn roof(kit: &mut Kit) {
    let middle = at(MIDDLE, RIDGE);
    for k in 0..CURVE.len() - 1 {
        let ([d, h], [d1, h1]) = (CURVE[k], CURVE[k + 1]);
        let top = h + (h1 - h) / (d - d1) * d;
        // The lowest ends inside the wall the others share.
        let (half, ends) = if k == 0 {
            (GABLE - 0.1, EAVES)
        } else {
            (GABLE, WHITE)
        };
        let size = [2.0 * half, 2.0 * d];
        kit.body
            .roof(middle, size, ALONG, [h, top], false, [TILE, ends]);
    }
    let [half, out, low] = PORCH;
    kit.body.roof(
        at(MIDDLE, 12.4),
        [2.0 * half, 2.0 * (RIDGE + out - 12.4)],
        ALONG,
        [low, 5.24],
        false,
        [TILE, EAVES],
    );
    let deep = CURVE[0][0];
    skirt(kit, FRONT, [EAVE, deep], GABLE - 0.1);
    skirt(kit, FRONT + 180.0, [EAVE, deep], GABLE - 0.1);
    skirt(kit, ALONG, [deep, EAVE], 0.0);
    skirt(kit, ALONG + 180.0, [deep, EAVE], 0.0);
}

/// How far the eave has lifted `e` m from its corner.
fn lift(e: f64) -> f64 {
    let [[a, _], [b, up], [_, top]] = LIFT;
    if e < b {
        top + (up - top) * e / b
    } else {
        up * ((a - e) / (a - b)).max(0.0)
    }
}

/// A flat piece of roof through `corners` [u, out, h] as `place` puts them.
fn facet(s: &mut Shapes, corners: &[[f64; 3]]) {
    let flat: Vec<[f64; 2]> = corners.iter().map(|&[x, _, z]| [x, z]).collect();
    let rise = |k: usize| corners[k][1] - corners[0][1];
    let run = |k: usize| [flat[k][0] - flat[0][0], flat[k][1] - flat[0][1]];
    let (a, b) = (run(1), run(2));
    let area = a[0] * b[1] - a[1] * b[0];
    let uphill = [
        (rise(1) * b[1] - rise(2) * a[1]) / area,
        (rise(2) * a[0] - rise(1) * b[0]) / area,
    ];
    let heights = corners.iter().map(|c| c[1]);
    let low = heights.clone().fold(f64::MAX, f64::min);
    let high = heights.fold(f64::MIN, f64::max);
    s.slab(&flat, [low, high], bearing([0.0; 2], uphill), 0.26, HOLLOW);
}

/// The lowest slope on one side of the church, from `inner` m either side
/// of its middle to the hips, with its lifted corners; the rows of tiles
/// down it; and at its eave their round ends, a cream gutter and the white
/// ends of the rafters. `half` is half the eave's length, `out` how far it
/// stands from the ridge's middle.
fn skirt(kit: &mut Kit, facing: f64, [half, out]: [f64; 2], inner: f64) {
    let eave = CURVE[0][1];
    let top = eave + HIP * LOW;
    let (right, ahead) = (dir(facing - 90.0), dir(facing));
    let place = |u: f64, o: f64, h: f64| {
        let [x, z] = at(MIDDLE, RIDGE);
        [
            x + right.x * u + ahead.x * o,
            h,
            z + right.y * u + ahead.y * o,
        ]
    };
    for side in [-1.0, 1.0] {
        let hip = place(side * (half - HIP), out - HIP, top);
        let edge = LIFT.map(|[e, up]| place(side * (half - e), out, eave + up));
        facet(
            &mut kit.body,
            &[
                place(side * inner, out, eave),
                edge[0],
                hip,
                place(side * inner, out - HIP, top),
            ],
        );
        facet(&mut kit.body, &[edge[0], edge[1], hip]);
        facet(&mut kit.body, &[edge[1], edge[2], hip]);
    }

    // The eave from end to end; the porch's stands lower and further out.
    let front = facing == FRONT;
    let foot = |u: f64| match PORCH {
        [half, out, low] if front && u.abs() < half => (out, low),
        _ => (out, eave + lift(half - u.abs())),
    };
    let s = &mut kit.fine;
    let mut stops: Vec<f64> = LIFT.iter().rev().map(|[e, _]| half - e).collect();
    stops.push(if front { PORCH[0] } else { 0.0 });
    for side in [-1.0, 1.0] {
        for w in stops.windows(2) {
            let [a, b] = [w[0], w[1]].map(|u| {
                let h = eave + lift(half - u) - 0.1;
                place(side * u, out + 0.03, h)
            });
            s.bar(a, b, 0.2, GUTTER);
        }
    }
    if front {
        let [half, out, low] = PORCH;
        let [a, b] = [-half, half].map(|u| place(u, out + 0.03, low - 0.1));
        s.bar(a, b, 0.2, GUTTER);
    }
    if facing == FRONT + 180.0 {
        return;
    }
    let count = (2.0 * half / 0.48).round();
    for k in 0..count as usize {
        let u = (k as f64 + 0.5) * 2.0 * half / count - half;
        let (o, h) = foot(u);
        let e = half - u.abs();
        let mut row = vec![[o, h - 0.04], [o, h + 0.15]];
        if e < HIP {
            let corner = eave + LIFT[2][1];
            row.push([out - e, corner + (top - corner) * e / HIP]);
        } else if front {
            row.extend(CURVE[1..4].iter().map(|[d, h]| [*d, h + 0.13]));
            row.push([0.3, height(0.3) + 0.13]);
            row.push([0.3, h + 0.05]);
        } else {
            row.push([out - HIP, top]);
        }
        s.upright(&row, place(u, 0.0, 0.0), facing + 90.0, 0.22, ROW);
        s.pane(
            &circle([0.0, 0.0], 0.16, 6),
            place(u, o + 0.02, h + 0.06),
            facing,
            END,
        );
        let rafter = [[0.0, h - 0.4], [0.0, h - 0.29]];
        s.strokes(place(u, o - 0.1, 0.0), facing, &[rafter], 0.13, RAFTER);
    }
}

/// The gables: tiled edges standing out over white walls, a brown board
/// under them with a carved drop at its peak, and timbers on the wall.
fn gables(kit: &mut Kit) {
    let edge = |by: f64| {
        [-7.5, -5.55, -3.05, 0.0, 3.05, 5.55, 7.5].map(|d: f64| [d, height(d.abs()) - by])
    };
    let strip = |top: f64, foot: f64| -> Vec<[f64; 2]> {
        edge(top)
            .into_iter()
            .chain(edge(foot).into_iter().rev())
            .collect()
    };
    for side in [-1.0, 1.0] {
        let facing = if side > 0.0 { ALONG } else { ALONG + 180.0 };
        let out = |u: f64| up(MIDDLE + side * u, RIDGE, 0.0);
        kit.body
            .upright(&strip(-0.1, 0.25), out(8.0), facing, 0.9, RAKE);
        kit.body
            .upright(&strip(0.25, 0.7), out(8.25), facing, 0.14, TIMBER);
        let drop = [
            [-0.5, 10.55],
            [0.0, 10.75],
            [0.5, 10.55],
            [0.2, 10.0],
            [0.0, 9.7],
            [-0.2, 10.0],
        ];
        kit.fine.upright(&drop, out(8.3), facing, 0.12, TIMBER);
        let mut timbers = vec![
            [[-4.3, 7.7], [4.3, 7.7]],
            [[-2.2, 9.3], [2.2, 9.3]],
            [[0.0, 9.3], [0.0, 10.7]],
        ];
        timbers.extend([-3.9, -1.4, 1.4, 3.9].map(|x| [[x, 6.45], [x, 7.7]]));
        timbers.extend([-1.9, 1.9].map(|x| [[x, 7.7], [x, 9.3]]));
        kit.fine.strokes(out(7.64), facing, &timbers, 0.2, TIMBER);
        // Rolls of tile across the edge.
        for [d, h] in stations(&strip(-0.16, 0.0)[..7], 0.5) {
            let on = |x: f64| up(MIDDLE + side * x, RIDGE + d, h);
            kit.fine.bar(on(7.6), on(8.52), 0.17, ROW);
        }
        // A small louvre.
        kit.fine.strokes(
            out(7.64),
            facing,
            &[[[0.3, 6.8], [0.3, 7.1]]],
            0.45,
            LATTICE,
        );
    }
}

/// The tan ridges: the great one with its pale lattice and end tiles, one
/// down each gable's edge, and one out to each corner of the eaves.
fn ridges(kit: &mut Kit) {
    let s = &mut kit.body;
    let middle = at(MIDDLE, RIDGE);
    s.extrude(&rect(middle, [17.2, 0.6], ALONG), 10.95, 11.8, TAN, TAN);
    s.extrude(&rect(middle, [17.4, 0.8], ALONG), 11.8, 11.95, TIMBER, TAN);
    for end in [-1.0, 1.0] {
        let u = MIDDLE + end * 8.6;
        s.extrude(
            &rect(at(u, RIDGE), [0.5, 0.75], ALONG),
            10.8,
            12.2,
            TAN,
            TAN,
        );
        s.bar(
            up(u + end * 0.1, RIDGE - 0.5, 12.25),
            up(u + end * 0.1, RIDGE + 0.5, 12.25),
            0.24,
            TAN,
        );
        for front in [-1.0, 1.0] {
            let down = [[6.9, 0.35], [6.95, 3.05], [7.05, 5.55], [7.2, 7.4]]
                .map(|[x, d]| on(end * x, front * d, height(d) + 0.16));
            for w in down.windows(2) {
                s.bar(w[0], w[1], 0.36, TAN);
            }
            let facing = if front > 0.0 { FRONT } else { FRONT + 180.0 };
            let foot = on(end * 7.25, front * 7.6, height(7.6));
            s.upright(&TAIL, foot, facing, 0.3, TAN);
            // Down the hip, to a horn that turns up over the corner.
            let deep = CURVE[0][0];
            let corner = on(end * EAVE, front * deep, CURVE[0][1] + LIFT[2][1]);
            let hip = on(end * GABLE, front * (deep - HIP), CURVE[0][1] + HIP * LOW);
            let outward = bearing([hip[0], hip[2]], [corner[0], corner[2]]);
            let (long, rise) = (HIP * 2.0_f64.sqrt(), hip[1] - corner[1]);
            let line = |t: f64, h: f64| [-t, rise * t / long + h];
            let ridge = [
                line(long, -0.1),
                line(0.1, -0.1),
                line(-0.35, 0.5),
                line(-0.4, 0.75),
                line(-0.2, 0.6),
                line(0.1, 0.3),
                line(1.7, 0.27),
                line(1.75, 0.42),
                line(long, 0.42),
            ];
            s.upright(&ridge, corner, outward + 90.0, 0.32, TAN);
            let [x, y, z] = corner;
            let back = dir(outward) * -1.8;
            let place = [x + back.x, y + rise * 1.8 / long, z + back.y];
            s.upright(&TAIL, place, outward, 0.26, TAN);
        }
    }
    let lattice = [[[-8.3, 11.5], [8.3, 11.5]]];
    for (v, facing) in [(0.32, FRONT), (-0.32, FRONT + 180.0)] {
        kit.signature
            .strokes(up(MIDDLE, RIDGE + v, 0.0), facing, &lattice, 0.26, LATTICE);
    }
}

/// A window lying on a wall: glass and a sash of small panes, `at` its
/// foot's middle.
pub(super) fn sash(s: &mut Shapes, at: [f64; 3], facing: f64, [w, h]: [f64; 2]) {
    let out = |by: f64| {
        let d = dir(facing) * by;
        [at[0] + d.x, at[1], at[2] + d.y]
    };
    let half = w / 2.0;
    s.pane(
        &[[-half, 0.0], [half, 0.0], [half, h], [-half, h]],
        out(0.03),
        facing,
        GLASS,
    );
    let mut bars = Vec::new();
    for k in 0..4 {
        let t = f64::from(k) / 3.0;
        bars.push([[-half + w * t, 0.0], [-half + w * t, h]]);
        bars.push([[-half, h * t], [half, h * t]]);
    }
    s.strokes(out(0.05), facing, &bars, 0.07, SASH);
}

/// The hall's white walls between dark posts, its red-brown doors under a
/// row of gold rounds, and its windows.
fn hall(kit: &mut Kit) {
    let sides = [MIDDLE - 8.1, MIDDLE + 8.1];
    let front = 10.0;
    kit.body
        .extrude(&block(sides, [-5.0, front]), 0.0, 4.6, WHITE, EAVES);
    let s = &mut kit.fine;
    let wall = |out: f64| up(MIDDLE, front + out, 0.0);
    let doors = [[-2.95, FLOOR], [2.95, FLOOR], [2.95, 3.15], [-2.95, 3.15]];
    s.upright(&doors, wall(0.05), FRONT, 0.1, DOOR);
    let leaves: Vec<_> = (-2..=2)
        .map(|k| f64::from(k) * 0.98)
        .map(|x| [[x, FLOOR + 0.05], [x, 3.1]])
        .collect();
    s.strokes(wall(0.12), FRONT, &leaves, 0.06, JOINT);
    for k in 0..6 {
        let x = -2.45 + 0.98 * f64::from(k);
        let round = circle([x, 2.8], 0.15, 8);
        s.pane(&round, wall(0.13), FRONT, GOLD);
    }
    s.door_drawn(up(MIDDLE, front, FLOOR), FRONT, 5.9);
    let posts = [-7.95, -5.3, -3.15, 3.15, 5.3, 7.95].map(|x| [[x, FLOOR], [x, 4.4]]);
    s.strokes(wall(0.02), FRONT, &posts, 0.28, TIMBER);
    s.strokes(
        wall(0.025),
        FRONT,
        &[[[-8.0, 3.5], [8.0, 3.5]]],
        0.24,
        TIMBER,
    );
    for x in [-4.2, 4.2] {
        sash(s, up(MIDDLE + x, front, 2.0), FRONT, [1.4, 1.3]);
    }
    for (u, facing) in [(sides[0], ALONG + 180.0), (sides[1], ALONG)] {
        let posts = [-7.3, -4.9, -2.3, 0.0, 2.3, 4.9, 7.3].map(|x| [[x, FLOOR], [x, 4.4]]);
        let out = if facing == ALONG { 0.02 } else { -0.02 };
        s.strokes(up(u + out, 2.5, 0.0), facing, &posts, 0.28, TIMBER);
        for v in [6.1, 1.35, -1.1] {
            sash(s, up(u, v, 2.0), facing, [1.3, 1.3]);
        }
    }
}

/// The verandah: its floor on dark ground, brown posts and beams, tan
/// rails, and the wide dark steps under the porch.
fn verandah(kit: &mut Kit) {
    let (left, right) = (MIDDLE - 10.35, MIDDLE + 10.35);
    let (back, front) = (-3.9, 13.1);
    let stair = [MIDDLE - 4.3, MIDDLE + 4.3];
    let floor = plan(&[
        [left, back],
        [right, back],
        [right, front],
        [stair[1], front],
        [stair[1], 11.7],
        [stair[0], 11.7],
        [stair[0], front],
        [left, front],
    ]);
    kit.body.extrude(&floor, 0.82, FLOOR, RAIL, RAIL);
    kit.body.extrude(
        &block([left + 1.0, right - 1.0], [back, 11.6]),
        0.0,
        0.82,
        EAVES,
        EAVES,
    );
    kit.solid(&block([left, right], [back, front]));
    let s = &mut kit.fine;
    for k in 0..7 {
        let k = f64::from(k);
        s.extrude(
            &block(stair, [11.6, 14.0 - 0.33 * k]),
            0.0,
            FLOOR / 7.0 * (k + 1.0),
            STEP,
            STEP,
        );
    }
    let [x, z] = at(MIDDLE, 14.0);
    s.steps_foot([x, z], FRONT, 8.6);

    let posts = &mut kit.body;
    let porch = [-5.07, -1.77, 1.77, 5.07].map(|x| at(MIDDLE + x, 14.65));
    for p in porch {
        posts.extrude(&rect(p, [0.36, 0.36], ALONG), 0.0, 3.7, TIMBER, TIMBER);
        posts.extrude(&rect(p, [0.6, 0.6], ALONG), 0.0, 0.18, STONE, STONE);
    }
    posts.extrude(
        &rect(at(MIDDLE, 14.65), [11.4, 0.28], ALONG),
        3.2,
        3.55,
        TIMBER,
        TIMBER,
    );
    for side in [-1.0, 1.0] {
        let mut feet = vec![[7.6, 12.9]];
        feet.extend([12.9, 10.5, 8.2, 5.8, 3.4, 1.0, -1.4, -3.8].map(|v| [10.2, v]));
        for [x, v] in feet {
            let p = at(MIDDLE + side * x, v);
            posts.extrude(&rect(p, [0.32, 0.32], ALONG), 0.0, 4.45, TIMBER, TIMBER);
        }
        let on = |x: f64, v: f64, h: f64| up(MIDDLE + side * x, v, h);
        posts.bar(on(10.2, -3.8, 3.85), on(10.2, 12.9, 3.85), 0.28, TIMBER);
        posts.bar(on(5.07, 12.9, 3.85), on(10.2, 12.9, 3.85), 0.28, TIMBER);
        for h in [1.5, 1.95] {
            s.bar(on(10.3, -3.8, h), on(10.3, 13.0, h), 0.1, RAIL);
            s.bar(on(4.4, 13.0, h), on(10.3, 13.0, h), 0.1, RAIL);
        }
        // The stair's rail, down to a post at its foot.
        s.bar(on(4.4, 13.0, 1.95), on(4.4, 14.1, 1.05), 0.1, RAIL);
        s.extrude(
            &rect(at(MIDDLE + side * 4.4, 14.15), [0.18, 0.18], ALONG),
            0.0,
            1.2,
            RAIL,
            RAIL,
        );
    }
    kit.posts(&porch, 0.3);
}

/// The two bronze lanterns either side of the walk, six-sided on stone,
/// and the garden's low block wall.
fn lanterns(kit: &mut Kit) {
    let s = &mut kit.fine;
    let places = [-4.35, 4.35].map(|x| at(MIDDLE + x, 21.4));
    for p in places {
        s.frustum(p, [0.62, 0.62], [0.0, 0.25], 6, [STONE, STONE]);
        for (radii, heights) in [
            ([0.46, 0.44], [0.25, 0.58]),
            ([0.42, 0.24], [0.58, 0.74]),
            ([0.2, 0.17], [0.74, 1.32]),
            ([0.24, 0.38], [1.32, 1.5]),
            ([0.32, 0.32], [1.5, 2.0]),
            ([0.66, 0.16], [2.0, 2.28]),
            ([0.12, 0.04], [2.28, 2.62]),
        ] {
            let side = if heights[0] == 1.5 { SCREEN } else { BRONZE };
            s.frustum(p, radii, heights, 6, [side, BRONZE]);
        }
    }
    kit.posts(&places, 0.6);
    let wall = block([MIDDLE + 12.4, MIDDLE + 12.6], [1.6, 21.0]);
    kit.fine.extrude(&wall, 0.0, 1.15, BLOCK, BLOCK);
    kit.solid(&wall);
}
