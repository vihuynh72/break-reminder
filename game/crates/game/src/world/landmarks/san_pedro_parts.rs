//! What the buildings round San Pedro Square share: the grid their streets
//! make, their windows, pavement tables and strings of bulbs, and letters
//! that follow a curve.

use super::kit::{bearing, dir, rect, Finish, Kit, Room, Shapes};
use crate::street_names::signs;
use bevy::math::Vec2;

/// The bearings of the grid here: Santa Clara and Saint John Streets run
/// east along `EAST`, San Pedro Street along `NORTH`.
pub(super) const EAST: f64 = 59.6;
pub(super) const SOUTH: f64 = EAST + 90.0;
pub(super) const WEST: f64 = EAST + 180.0;
pub(super) const NORTH: f64 = EAST + 270.0;

pub(super) const BRICK: Finish = Finish::Brick(0x8C4B3C);
pub(super) const TERRACOTTA: Finish = Finish::Paint(0xA6573F, 0.8, 0.0);
/// Windows by the room behind, and their frames.
pub(super) const DINING: Finish = Finish::Glass {
    room: Room::Dining,
    tint: 0x20262A,
    floor: 4.0,
    ground: 4.4,
};
pub(super) const ROOMS: Finish = Finish::Glass {
    room: Room::Residence,
    tint: 0x20262A,
    floor: 3.1,
    ground: 5.4,
};
pub(super) const WHITE_FRAME: Finish = Finish::Paint(0xE4E6E4, 0.6, 0.1);
pub(super) const DARK: Finish = Finish::Paint(0x2C2826, 0.7, 0.1);
pub(super) const FLAT_ROOF: Finish = Finish::Deck(0);
/// Pavement furniture and the strings of bulbs.
const CABLE: Finish = Finish::Paint(0x1E1E1E, 0.8, 0.0);
pub(super) const BULB: Finish = Finish::Paint(0xFFF1C8, 0.3, 0.0);
const TABLE: Finish = Finish::Paint(0x4B3A2E, 0.8, 0.0);
const STOOL: Finish = Finish::Paint(0xE2B92E, 0.6, 0.1);
const UMBRELLA: Finish = Finish::Paint(0xA5262B, 0.9, 0.0);

/// The point `u` m east along Santa Clara Street and `v` m south along San
/// Pedro Street from the landmark's.
pub(super) fn at(u: f64, v: f64) -> [f64; 2] {
    let p = dir(EAST) * u + dir(SOUTH) * v;
    [p.x, p.y]
}

/// The point `y` m up over [`at`].
pub(super) fn up(u: f64, y: f64, v: f64) -> [f64; 3] {
    let [x, z] = at(u, v);
    [x, y, z]
}

/// The outline of the block between spans east and south.
pub(super) fn block([u0, u1]: [f64; 2], [v0, v1]: [f64; 2]) -> Vec<[f64; 2]> {
    rect(
        at((u0 + u1) / 2.0, (v0 + v1) / 2.0),
        [u1 - u0, v1 - v0],
        EAST,
    )
}

/// An outline through corners given east and south.
pub(super) fn plan(corners: &[[f64; 2]]) -> Vec<[f64; 2]> {
    corners.iter().map(|&[u, v]| at(u, v)).collect()
}

/// A window or a glazed door `[width, height]` m, the middle of its sill at
/// `p` in a wall facing `facing`: glass just proud of the wall behind a
/// frame that parts it into `[columns, rows]`.
pub(super) fn glazed(
    kit: &mut Kit,
    p: [f64; 3],
    facing: f64,
    [width, height]: [f64; 2],
    [columns, rows]: [u32; 2],
    [glass, frame]: [Finish; 2],
) {
    let half = width / 2.0;
    let proud = |by: f64| {
        let out = dir(facing) * by;
        [p[0] + out.x, p[1], p[2] + out.y]
    };
    let sheet = [[-half, 0.0], [half, 0.0], [half, height], [-half, height]];
    kit.fine.pane(&sheet, proud(0.02), facing, glass);
    let part = |k: u32, n: u32| f64::from(k) / f64::from(n);
    let mut lines: Vec<[[f64; 2]; 2]> = Vec::new();
    for k in 0..=columns {
        let u = width * part(k, columns) - half;
        lines.push([[u, 0.0], [u, height]]);
    }
    for k in 0..=rows {
        let v = height * part(k, rows);
        lines.push([[-half, v], [half, v]]);
    }
    kit.fine.strokes(proud(0.04), facing, &lines, 0.09, frame);
}

/// [`Shapes::strokes`] in the upright plane through `a` and `b`, u measured
/// from `a` toward `b`, seen from both sides.
pub(super) fn both_ways(
    s: &mut Shapes,
    a: [f64; 3],
    b: [f64; 3],
    lines: &[[[f64; 2]; 2]],
    width: f64,
    ink: Finish,
) {
    let along = bearing([a[0], a[2]], [b[0], b[2]]);
    let back: Vec<_> = lines.iter().map(|l| l.map(|[u, v]| [-u, v])).collect();
    s.strokes(a, along + 90.0, lines, width, ink);
    s.strokes(a, along - 90.0, &back, width, ink);
}

/// A string of bulbs from `a` to `b`, each [x, y, z], hanging `sag` m at
/// its middle.
pub(super) fn bulbs(s: &mut Shapes, a: [f64; 3], b: [f64; 3], sag: f64) {
    let run = (b[0] - a[0]).hypot(b[2] - a[2]);
    let on = |t: f64| [run * t, (b[1] - a[1]) * t - 4.0 * sag * t * (1.0 - t)];
    const PIECES: u32 = 6;
    let part = |k: u32| f64::from(k) / f64::from(PIECES);
    let cable: Vec<_> = (0..PIECES)
        .map(|k| [on(part(k)), on(part(k + 1))])
        .collect();
    let count = (run / 1.3).round() as u32;
    let dots: Vec<_> = (1..count)
        .map(|k| on(f64::from(k) / f64::from(count)))
        .map(|[u, y]| [[u, y - 0.04]; 2])
        .collect();
    both_ways(s, a, b, &cable, 0.03, CABLE);
    both_ways(s, a, b, &dots, 0.11, BULB);
}

/// A table between two stools at (`u`, `v`), under an umbrella or not.
pub(super) fn table(kit: &mut Kit, u: f64, v: f64, umbrella: bool) {
    let f = &mut kit.fine;
    let square = |du: f64, side: f64| rect(at(u + du, v), [side, side], EAST);
    f.extrude(&square(0.0, 0.8), 0.9, 0.98, TABLE, TABLE);
    f.extrude(&square(0.0, 0.1), 0.0, 0.9, DARK, DARK);
    for du in [-0.75, 0.75] {
        f.extrude(&square(du, 0.34), 0.6, 0.67, STOOL, STOOL);
        // Two legs across each diagonal, their feet splayed.
        for side in [-0.2, 0.2] {
            let legs = [[[0.0, 0.0], [0.07, 0.6]], [[0.57, 0.0], [0.5, 0.6]]];
            let foot = |k: f64| up(u + du + 0.2 * k, 0.0, v + side * k);
            both_ways(f, foot(-1.0), foot(1.0), &legs, 0.06, STOOL);
        }
    }
    if umbrella {
        f.bar(up(u, 0.98, v), up(u, 2.5, v), 0.06, DARK);
        f.cone(at(u, v), 1.35, 2.1, 0.5, 8, UMBRELLA);
    }
    kit.posts(&[at(u, v)], 0.4);
}

/// A letter of a sign whose letters do not all stand on one level line: the
/// middle of its foot `[u, v]` in the sign's plane, the degrees it leans
/// clockwise, its height, m, and how much wider it is than on a street sign.
pub(super) struct Letter {
    pub c: char,
    pub foot: [f64; 2],
    pub lean: f64,
    pub height: f64,
    pub stretch: f64,
}

/// Draws `letters` in strokes `width` m wide, in the plane through `p`
/// facing `facing`, as [`Shapes::strokes`] measures it.
pub(super) fn lettering(
    s: &mut Shapes,
    p: [f64; 3],
    facing: f64,
    letters: &[Letter],
    width: f64,
    ink: Finish,
) {
    let mut lines = Vec::new();
    for l in letters {
        let (wide, strokes) = signs::strokes(l.c.to_ascii_uppercase());
        let (sin, cos) = l.lean.to_radians().sin_cos();
        let place = |q: Vec2| {
            let x = f64::from(q.x - wide / 2.0) * l.height * l.stretch;
            let y = width / 2.0 + f64::from(q.y) * (l.height - width);
            [l.foot[0] + x * cos + y * sin, l.foot[1] - x * sin + y * cos]
        };
        for line in &strokes {
            lines.extend(line.windows(2).map(|w| [place(w[0]), place(w[1])]));
        }
    }
    s.strokes(p, facing, &lines, width, ink);
}

/// `text` on a level line `foot` m up, spaced out to fill `from` to `to`:
/// its lower case as small capitals `height` m tall, its capitals a quarter
/// taller.
pub(super) fn spread(text: &str, [from, to]: [f64; 2], foot: f64, height: f64) -> Vec<Letter> {
    let tall = |c: char| height * if c.is_lowercase() { 1.0 } else { 1.25 };
    let wide = |c: char| f64::from(signs::advance(c)) * tall(c);
    let total: f64 = text.chars().map(wide).sum();
    let mut u = from;
    let mut letters = Vec::new();
    for c in text.chars() {
        let step = wide(c) * (to - from) / total;
        letters.push(Letter {
            c,
            foot: [u + step / 2.0, foot],
            lean: 0.0,
            height: tall(c),
            stretch: 1.0,
        });
        u += step;
    }
    letters
}
