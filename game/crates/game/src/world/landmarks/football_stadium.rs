//! The football stadium in Santa Clara, opened in 2014: a bowl of red seats
//! open to the sky, held up by white steel. On its west side stands a tower
//! of suites 44 m tall and 166 m long behind a white front, louvred on
//! either side of a tall wall of glass, whose frame goes on up over the
//! roof. On the east the upper deck rises to 51 m on a row of white columns
//! that lean in over it; a black video board stands on each end.
//!
//! Sources: the outlines and heights of the tower, the decks, the boards,
//! the columns and the stairs are OpenStreetMap's (the building parts inside
//! way 296503400, © OpenStreetMap contributors, ODbL). The slopes of the
//! seats, the lean of the columns and the floors are measured in the USGS
//! 3DEP point cloud of Santa Clara County (2020, public domain). The front
//! of the tower and the colors are by eye from photographs on Wikimedia
//! Commons, for shape and color only. Signs are left out.

use super::kit::{band, dir, rect, Finish, Kit, Shapes};
use super::trim::curtain;
use super::{Landmark, Replace};
use crate::world::facade::Room;
use bevy::math::DVec2;

pub const FOOTBALL_STADIUM: Landmark = Landmark {
    name: "the football stadium",
    at: AT,
    replaces: OUTLINE,
    bounds: [[-157.0, -1.5, -153.0], [137.0, 62.0, 183.0]],
    build: bowl,
};

pub const WEST_TOWER: Landmark = Landmark {
    name: "the football stadium, west tower",
    at: AT,
    replaces: OUTLINE,
    bounds: [[-155.0, -1.5, -30.0], [-24.0, 54.0, 154.0]],
    build: west_tower,
};

/// By the middle of the field, at its level: every height is from it.
const AT: (f64, f64) = (37.4033, -121.9697);
/// The map's outline carries a sponsor's name, so it is picked by place.
const OUTLINE: &[Replace] = &[Replace::Containing(37.4033, -121.9697)];
/// The middle of the stadium from its point, and the bearing down the field
/// from north to south.
const MIDDLE: DVec2 = DVec2::new(0.0, 14.0);
const AXIS: f64 = 152.0;

const STEEL: Finish = Finish::Paint(0xE6E9E8, 0.55, 0.0);
const FLOOR: Finish = Finish::Paint(0xC9CCCA, 0.8, 0.0);
const SEATS: Finish = Finish::Paint(0xA81C26, 0.6, 0.0);
/// The shade between the floors.
const SHADE: Finish = Finish::Paint(0x4C5255, 0.9, 0.0);
const BOARD: Finish = Finish::Paint(0x14171A, 0.5, 0.0);
const GRASS: Finish = Finish::Paint(0x4C7A35, 0.95, 0.0);
/// The white louvres of the tower's front, a blade every 0.6 m.
const LOUVRE: Finish = Finish::Panels {
    rgb: 0xDCDFDD,
    size: [9.4, 0.6],
    joint: 0.2,
    tone: 0.3,
};
const SUITES: Finish = Finish::Glass {
    room: Room::Office,
    tint: 0x3C4A52,
    floor: 4.4,
    ground: 19.6,
};
const LOBBY: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: 0x9DB3B2,
    floor: 4.4,
    ground: 6.0,
};

/// Corners of the seats' fronts and backs, from the end of the north side
/// round the east to the end of the south.
const FRONT: [[f64; 2]; 8] = [
    [-31.0, -70.0],
    [14.0, -70.0],
    [24.0, -64.0],
    [32.0, -40.0],
    [32.0, 31.0],
    [24.0, 55.0],
    [15.0, 61.0],
    [-30.0, 61.0],
];
const LOWER: [[f64; 2]; 8] = [
    [-42.0, -101.0],
    [26.0, -101.0],
    [51.0, -81.0],
    [62.0, -45.0],
    [62.0, 36.0],
    [51.0, 72.0],
    [26.0, 92.0],
    [-42.0, 92.0],
];
const MIDDLE_DECK: [[f64; 2]; 8] = [
    [-48.0, -116.0],
    [31.0, -116.0],
    [65.0, -90.0],
    [78.0, -48.0],
    [78.0, 39.0],
    [65.0, 81.0],
    [32.0, 107.0],
    [-47.0, 107.0],
];
const CONCOURSE: [[f64; 2]; 8] = [
    [-50.0, -121.0],
    [33.0, -121.0],
    [69.0, -93.0],
    [83.0, -49.0],
    [83.0, 40.0],
    [69.0, 84.0],
    [33.0, 112.0],
    [-49.0, 112.0],
];
/// The back of the stands, where the columns are.
const BACK: [[f64; 2]; 8] = [
    [-56.0, -146.0],
    [42.0, -146.0],
    [91.0, -107.0],
    [108.0, -53.0],
    [108.0, 44.0],
    [91.0, 98.0],
    [42.0, 137.0],
    [-55.0, 137.0],
];
/// The seats round the west side, below the tower.
const WEST_FRONT: [[f64; 2]; 6] = [
    [-30.0, 61.0],
    [-40.0, 55.0],
    [-48.0, 31.0],
    [-48.0, -40.0],
    [-41.0, -64.0],
    [-31.0, -70.0],
];
const WEST_LOWER: [[f64; 2]; 6] = [
    [-42.0, 92.0],
    [-68.0, 72.0],
    [-78.0, 36.0],
    [-78.0, -45.0],
    [-68.0, -81.0],
    [-42.0, -101.0],
];

/// The top of the frame round the tower, and of the columns.
const FRAME: f64 = 52.0;
const COLUMNS: f64 = 59.0;

/// A point `u` m across the field toward the east side and `v` m down it
/// toward the south end.
fn at([u, v]: [f64; 2]) -> [f64; 2] {
    let p = MIDDLE + dir(AXIS - 90.0) * u + dir(AXIS) * v;
    [p.x, p.y]
}

fn path(points: &[[f64; 2]]) -> Vec<[f64; 2]> {
    points.iter().map(|&p| at(p)).collect()
}

/// A box from `u[0]` to `u[1]` across the field and `v[0]` to `v[1]` down it.
fn block(u: [f64; 2], v: [f64; 2]) -> Vec<[f64; 2]> {
    let middle = at([(u[0] + u[1]) / 2.0, (v[0] + v[1]) / 2.0]);
    rect(middle, [v[1] - v[0], u[1] - u[0]], AXIS)
}

/// A bar between two points, each across, up and down the field.
fn bar(s: &mut Shapes, [a, b]: [[f64; 3]; 2], size: f64, finish: Finish) {
    let place = |[u, y, v]: [f64; 3]| {
        let [x, z] = at([u, v]);
        [x, y, z]
    };
    s.bar(place(a), place(b), size, finish);
}

/// The outlines between two lines of corners, a piece for each side.
fn pieces<'a>(
    near: &'a [[f64; 2]],
    far: &'a [[f64; 2]],
) -> impl Iterator<Item = Vec<[f64; 2]>> + 'a {
    let corners = near.windows(2).zip(far.windows(2));
    corners.map(|(n, f)| path(&[n[0], n[1], f[1], f[0]]))
}

/// Seats rising from `rise[0]` m at the line `near` to `rise[1]` at `far`,
/// on white steel.
fn seats(s: &mut Shapes, near: &[[f64; 2]], far: &[[f64; 2]], rise: [f64; 2]) {
    for piece in pieces(near, far) {
        let (a, b) = (DVec2::from(piece[0]), DVec2::from(piece[1]));
        let to = DVec2::from(piece[3]) - a;
        let across = (b - a).normalize().perp();
        let up = across * across.dot(to).signum();
        let bearing = super::kit::bearing([0.0, 0.0], up.to_array());
        s.slab(&piece, rise, bearing, 0.5, SEATS);
        s.slab(&piece, rise.map(|y| y - 0.55), bearing, 0.7, FLOOR);
        // The stairs between the seats.
        let (c, d) = (DVec2::from(piece[3]), DVec2::from(piece[2]));
        let count = (c.distance(d) / 14.0).round().max(1.0) as usize;
        for k in 0..=count {
            let t = (k as f64 / count as f64).clamp(0.02, 0.98);
            let (p, q) = (a.lerp(b, t), c.lerp(d, t));
            let (low, high) = (rise[0] + 0.1, rise[1] + 0.1);
            s.bar([p.x, low, p.y], [q.x, high, q.y], 0.9, FLOOR);
        }
    }
}

fn bowl(kit: &mut Kit) {
    let s = &mut kit.body;
    s.extrude(&block([-46.0, 31.0], [-70.0, 61.0]), 0.0, 0.3, GRASS, GRASS);
    seats(s, &FRONT, &LOWER, [1.5, 10.0]);
    seats(s, &WEST_FRONT, &WEST_LOWER, [1.5, 10.0]);
    seats(s, &LOWER, &MIDDLE_DECK, [15.0, 22.5]);
    seats(s, &MIDDLE_DECK, &CONCOURSE, [29.0, 33.0]);
    seats(s, &CONCOURSE[1..7], &BACK[1..7], [35.0, 51.0]);
    // The floors behind the seats, in the shade but for their edges.
    for core in pieces(&LOWER, &CONCOURSE) {
        s.extrude(&core, 0.0, 14.0, SHADE, SHADE);
    }
    for core in pieces(&MIDDLE_DECK, &CONCOURSE) {
        s.extrude(&core, 14.0, 28.5, SHADE, SHADE);
    }
    for y in [11.0, 18.0, 25.5, 33.0] {
        for floor in pieces(&CONCOURSE, &BACK) {
            s.extrude(&floor, y - 1.0, y, STEEL, FLOOR);
        }
    }
    // The wall along the top of the seats and the lamps over it.
    let rim = path(&BACK[1..7]);
    s.extrude(&band(&rim, 0.8), 49.5, 52.5, STEEL, STEEL);
    let lamps = path(&[[90.0, -107.0], [107.0, -53.0], [107.0, 44.0], [90.0, 98.0]]);
    for y in [56.0, 58.2] {
        s.extrude(&band(&lamps, 1.0), y, y + 0.7, STEEL, STEEL);
    }
    columns(s);
    ends(s);
    // Wide white stairs up to the first floor at the open corners.
    for (foot, top, bearing) in [
        (
            [[-107.0, -125.0], [-90.0, -143.0]],
            [[-85.0, -103.0], [-67.0, -121.0]],
            105.0,
        ),
        (
            [[-111.0, 113.0], [-92.0, 132.0]],
            [[-88.0, 92.0], [-69.0, 111.0]],
            19.0,
        ),
    ] {
        let outline = path(&[foot[0], foot[1], top[1], top[0]]);
        kit.body
            .sloped(&outline, 0.0, [3.6, 11.0], bearing, STEEL, FLOOR);
        kit.solid(&outline);
    }
    kit.solid(&path(&[
        [-56.0, -152.0],
        [48.0, -152.0],
        [99.0, -123.0],
        [114.0, -53.0],
        [114.0, 46.0],
        [97.0, 100.0],
        [42.0, 158.0],
        [-55.0, 158.0],
        [-60.0, 92.0],
        [-60.0, -100.0],
    ]));
}

/// The columns along the back of the upper deck, leaning in over it, each
/// with the beam that carries the seats.
fn columns(s: &mut Shapes) {
    // Where a column stands, and which way it leans out.
    let east = [-52.0, -34.0, -16.5, 7.5, 26.0, 43.0].map(|v| ([108.0, v], [1.0, 0.0]));
    let north = [
        [107.0, -56.0],
        [102.0, -72.0],
        [97.0, -88.0],
        [91.5, -106.0],
    ];
    let south = [[107.5, 45.5], [102.0, 63.5], [97.0, 81.0], [91.5, 97.5]];
    let corners = [[75.0, -121.0], [60.0, -133.0], [45.0, -145.0]];
    let slant = [[76.0, 111.0], [61.0, 124.0], [45.0, 136.0]];
    let all = (east.into_iter())
        .chain(north.map(|p| (p, [0.95, -0.3])))
        .chain(south.map(|p| (p, [0.95, 0.3])))
        .chain(corners.map(|p| (p, [0.62, -0.78])))
        .chain(slant.map(|p| (p, [0.64, 0.77])));
    for ([u, v], [du, dv]) in all {
        let out = |by: f64, y: f64| [u + du * by, y, v + dv * by];
        let top = if du < 0.9 { 53.0 } else { COLUMNS };
        bar(s, [out(7.0, -0.5), out(-1.0, top)], 1.3, STEEL);
        bar(s, [out(-24.0, 32.6), out(1.0, 48.5)], 1.0, STEEL);
        bar(s, [out(4.4, 18.0), out(-14.0, 38.5)], 0.7, STEEL);
    }
}

/// The two ends: a video board on a frame over each, and the stairs.
fn ends(s: &mut Shapes) {
    for (end, foot) in [(-1.0, [152.0, 139.0]), (1.0, [142.0, 129.0])] {
        let [back, face] = foot;
        let v = |d: f64| end * d;
        let screen = {
            let (a, b) = (v(face + 0.5), v(face + 2.0));
            block([-55.0, 4.0], [a.min(b), a.max(b)])
        };
        s.extrude(&screen, 38.5, 54.0, BOARD, BOARD);
        for u in [-54.0, -35.0, -16.0, 3.0] {
            bar(
                s,
                [[u, 0.0, v(back)], [u, COLUMNS, v(back - 8.5)]],
                1.3,
                STEEL,
            );
            bar(
                s,
                [[u, 33.0, v(face + 2.6)], [u, 53.5, v(face + 2.6)]],
                0.8,
                STEEL,
            );
            bar(
                s,
                [[u, 39.0, v(face + 2.6)], [u, 46.5, v(back - 6.5)]],
                0.6,
                STEEL,
            );
            for y in [46.5, 53.5] {
                bar(
                    s,
                    [[u, y, v(face + 2.0)], [u, y, v(back - 6.5)]],
                    0.7,
                    STEEL,
                );
            }
        }
        for u in [13.0, 22.0, 32.0, 40.0] {
            bar(
                s,
                [[u, 0.0, v(back - 1.0)], [u, 36.0, v(back - 5.0)]],
                1.1,
                STEEL,
            );
        }
        for y in [46.5, 53.5] {
            bar(
                s,
                [[-55.0, y, v(back - 6.5)], [4.0, y, v(back - 6.5)]],
                0.8,
                STEEL,
            );
        }
    }
    // The floors behind the south board.
    for y in [10.0, 17.5, 25.0, 31.5] {
        let floor = block([-55.0, 42.0], [137.0, 156.0]);
        s.extrude(&floor, y - 0.9, y, STEEL, FLOOR);
    }
    s.extrude(
        &block([-50.0, 38.0], [139.0, 152.0]),
        0.0,
        24.0,
        SHADE,
        SHADE,
    );
    for k in 0..8 {
        let u = -54.0 + 13.6 * f64::from(k);
        bar(s, [[u, 0.0, 158.0], [u, 36.0, 155.0]], 1.0, STEEL);
    }
    let towers = [
        (
            [
                [48.0, -149.0],
                [54.0, -157.0],
                [69.0, -146.0],
                [63.0, -137.0],
            ],
            36.0,
        ),
        (
            [
                [84.0, -134.0],
                [99.0, -123.0],
                [92.0, -114.0],
                [77.0, -126.0],
            ],
            36.0,
        ),
        (
            [[80.0, 115.0], [85.0, 123.0], [69.0, 136.0], [63.0, 128.0]],
            30.0,
        ),
    ];
    for (outline, top) in towers {
        s.extrude(&path(&outline), 0.0, top, LOUVRE, FLOOR);
    }
}

/// The tower of suites: a dark glass box over the seats behind a white
/// frame, a terrace along its foot.
fn west_tower(kit: &mut Kit) {
    let s = &mut kit.body;
    let suites = [
        [-99.0, -86.0],
        [-96.0, -92.0],
        [-75.0, -86.0],
        [-87.0, -47.0],
        [-88.0, 35.0],
        [-74.0, 78.0],
        [-94.0, 84.0],
        [-99.0, 80.0],
    ];
    let seats_front = [[-68.0, 72.0], [-78.0, 36.0], [-78.0, -45.0], [-68.0, -81.0]];
    let seats_back = [[-74.0, 78.0], [-88.0, 35.0], [-87.0, -47.0], [-75.0, -86.0]];
    seats(s, &seats_front, &seats_back, [15.0, 20.0]);
    for core in pieces(&seats_front, &seats_back) {
        s.extrude(&core, 0.0, 14.0, SHADE, SHADE);
    }
    s.extrude(&path(&suites), 0.0, 44.0, SUITES, FLOOR);
    // Floors toward the field.
    for y in [20.0, 24.4, 28.8, 33.2, 37.6, 42.0, 45.0] {
        let edge = band(&path(&seats_back), 1.4);
        s.extrude(&edge, y - 0.6, y + 0.4, STEEL, FLOOR);
    }
    front(s);
    // The panes of the glass wall.
    let glass = path(&[[-109.0, GLASS_WALL[0]], [-109.0, GLASS_WALL[1]]]);
    let lines = &mut kit.signature;
    let (span, step) = ([12.0, 39.0, 39.0], [3.2, 2.2, 0.16]);
    curtain(lines, [glass[0], glass[1]], AXIS + 90.0, span, step, STEEL);
    kit.solid(&block([-112.0, -74.0], [-92.0, 84.0]));
}

/// The glass wall in the middle of the tower's front, down the field.
const GLASS_WALL: [f64; 2] = [-28.0, 20.0];

/// The tower's front toward the creek: louvres and open floors on either
/// side of the glass, behind columns that carry a frame over the roof.
fn front(s: &mut Shapes) {
    let bay = |v: [f64; 2]| block([-109.0, -98.5], v);
    s.extrude(&bay([-86.0, 80.0]), 0.0, 9.8, SHADE, SHADE);
    s.extrude(&bay(GLASS_WALL), 9.8, 39.0, LOBBY, FLOOR);
    s.extrude(&bay(GLASS_WALL), 39.0, 44.5, LOUVRE, FLOOR);
    for wing in [[-76.4, -40.0], [32.0, 70.2]] {
        s.extrude(&bay(wing), 9.8, 47.0, LOUVRE, FLOOR);
    }
    for open in [[-86.0, -76.4], [-40.0, -28.0], [20.0, 32.0], [70.2, 80.0]] {
        s.extrude(&block([-105.5, -98.5], open), 9.8, 44.0, SHADE, FLOOR);
        for k in 0..8 {
            let y = 14.8 + 4.4 * f64::from(k);
            s.extrude(&bay(open), y - 1.5, y, STEEL, FLOOR);
        }
    }
    // A terrace along the foot of the front.
    let terrace = block([-121.0, -98.0], [-96.0, 90.0]);
    s.extrude(&terrace, 9.6, 11.0, STEEL, FLOOR);
    for v in [-86.0, 80.0] {
        let end = block([-111.5, -98.0], [v - 0.5, v + 0.5]);
        s.extrude(&end, 0.0, FRAME, STEEL, STEEL);
    }
    let step = 166.0 / 17.0;
    for k in 0..=17 {
        let v = -86.0 + step * f64::from(k);
        s.extrude(
            &block([-111.4, -110.2], [v - 0.6, v + 0.6]),
            0.0,
            FRAME,
            STEEL,
            STEEL,
        );
        s.extrude(
            &block([-99.6, -98.6], [v - 0.4, v + 0.4]),
            43.0,
            FRAME,
            STEEL,
            STEEL,
        );
        s.extrude(
            &block([-111.0, -98.6], [v - 0.5, v + 0.5]),
            50.4,
            FRAME,
            STEEL,
            STEEL,
        );
        bar(s, [[-119.5, 11.0, v], [-111.2, 24.0, v]], 0.5, STEEL);
    }
    for u in [[-111.4, -109.8], [-105.6, -104.4], [-99.8, -98.4]] {
        s.extrude(&block(u, [-86.0, 80.0]), 50.6, FRAME, STEEL, STEEL);
    }
}
