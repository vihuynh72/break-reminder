//! What Mountain View's City Hall and the theater across its plaza share,
//! built together in 1991: salmon stucco on granite blocks, gray shake roofs
//! with bronze edges, and an octagonal tower on an open foot, stepping up
//! through a ring of small windows to a weathervane.

use super::kit::{arch, dir, rect, Finish, Kit, Room, Shapes};
use super::office_walls::{Frame, Wall};
use std::f64::consts::PI;

/// Both stand square to Castro Street: u runs toward it, v south along it.
pub(super) const AXES: Frame = Frame {
    origin: [0.0, 0.0],
    bearing: 115.9,
};
pub(super) const EAST: f64 = 115.9;
pub(super) const SOUTH: f64 = EAST + 90.0;
pub(super) const WEST: f64 = EAST + 180.0;
pub(super) const NORTH: f64 = EAST - 90.0;
pub(super) const PINK: Finish = Finish::Stucco(0xDFAA98);
pub(super) const SHAKES: Finish = Finish::Paint(0x7B7E7B, 0.95, 0.0);

/// The bronze edges of the roofs, the brackets, letters and louvres.
pub(super) const BRONZE: Finish = Finish::Paint(0x3C3431, 0.7, 0.2);
pub(super) const LOUVRE: Finish = Finish::Slats(0x6A4A41, 0.8, 0.0);
pub(super) const GRANITE: Finish = Finish::Paint(0xA69B8F, 0.85, 0.0);
pub(super) const TEAL: Finish = Finish::Paint(0x2F5A55, 0.6, 0.1);

pub(super) const GLASS: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: 0x26343A,
    floor: 4.1,
    ground: 4.1,
};

pub(super) const OFFICES: Finish = Finish::Glass {
    room: Room::Office,
    tint: 0x26343A,
    floor: 4.1,
    ground: 4.1,
};

/// A tower's middle, in the axes.
pub(super) const MIDDLE: [f64; 2] = [0.0, 0.0];

pub(super) fn up([u, v]: [f64; 2], y: f64) -> [f64; 3] {
    let [x, z] = AXES.at(u, v);
    [x, y, z]
}

/// The corners of an octagon whose sides stand `out` m from its middle, in
/// the axes, clockwise from the south end of its Castro Street side.
pub(super) fn octagon([u, v]: [f64; 2], out: f64) -> Vec<[f64; 2]> {
    let corner = out / (PI / 8.0).cos();
    (0..8)
        .map(|k| PI / 8.0 + PI / 4.0 * f64::from(k))
        .map(|a| [u + corner * a.cos(), v + corner * a.sin()])
        .collect()
}

/// An octagon's sides by the way they look from its middle.
pub(super) const NORTH_EAST: usize = 6;
pub(super) const EAST_SIDE: usize = 7;

/// An eight-sided roof turned from [its sides' distance, height].
pub(super) fn tier(s: &mut Shapes, middle: [f64; 2], profile: &[[f64; 2]], finish: Finish) {
    let corner = 1.0 / (PI / 8.0).cos();
    let rings: Vec<[f64; 2]> = profile.iter().map(|&[r, y]| [r * corner, y]).collect();
    s.turned(AXES.at(middle[0], middle[1]), &rings, 8, EAST, finish);
}

/// A skirt of roof round a tower, from an eave `out` m from its middle at
/// `foot` m up to `inner` m at `head` m.
pub(super) fn skirt(
    s: &mut Shapes,
    middle: [f64; 2],
    [out, inner]: [f64; 2],
    [foot, head]: [f64; 2],
) {
    tier(s, middle, &[[out, foot], [out, foot + 0.3]], BRONZE);
    let slope = [
        [out - 0.05, foot + 0.2],
        [out - 0.05, foot + 0.35],
        [inner, head],
    ];
    tier(s, middle, &slope, SHAKES);
}

/// An octagon tower's foot, `out` m to its sides: glass set back behind
/// corner piers on granite blocks, a tall opening up to `rows[0]` m on
/// every side, a pair over it from `rows[1]` to `rows[2]`, and plain wall
/// from there to `top` with brackets under its eave.
pub(super) fn open_foot(kit: &mut Kit, out: f64, rows: [f64; 3], top: f64) {
    let b = &mut kit.body;
    let plan = AXES.plan(&octagon(MIDDLE, out));
    let core = octagon(MIDDLE, out - 1.1);
    b.extrude(&AXES.plan(&core), 0.0, rows[2] + 0.1, GLASS, PINK);
    b.extrude(&plan, rows[0], rows[1], PINK, PINK);
    b.extrude(&plan, rows[2], top, PINK, SHAKES);
    let block = |wall: Wall, along: f64, out: f64, size: [f64; 2]| {
        rect(wall.at(along, out), size, wall.facing())
    };
    for wall in AXES.walls(&octagon(MIDDLE, out)) {
        let length = wall.length();
        for along in [0.72, length - 0.72] {
            let pier = block(wall, along, -0.62, [1.2, 1.44]);
            b.extrude(&pier, 0.0, rows[2] + 0.05, PINK, PINK);
            let foot = block(wall, along, -0.55, [1.4, 1.6]);
            b.extrude(&foot, 0.0, 1.1, GRANITE, GRANITE);
        }
        let post = block(wall, length / 2.0, -0.35, [0.6, 0.55]);
        b.extrude(&post, rows[1] - 0.05, rows[2] + 0.05, PINK, PINK);
        let bracket = block(wall, 0.0, 0.1, [0.6, 0.5]);
        kit.fine
            .extrude(&bracket, top - 1.5, top - 0.5, BRONZE, BRONZE);
    }
    for wall in AXES.walls(&core) {
        let lines = [2.6, 4.4, rows[0] - 0.6, rows[1] + 1.2];
        wall.lines(&mut kit.fine, &lines, 0.12, TEAL);
        wall.uprights(&mut kit.fine, 4, [0.0, rows[2]], 0.14, TEAL);
    }
    kit.solid(&plan);
}

/// `count` windows `size` = [width, height] m evenly across a wall, their
/// sills `y` m up, each in a bronze frame.
pub(super) fn row(kit: &mut Kit, wall: Wall, count: usize, y: f64, size: [f64; 2]) {
    let bay = (wall.length() - 0.5) / count as f64;
    for k in 0..count {
        let along = 0.25 + bay * (k as f64 + 0.5);
        window(kit, wall, along, y, size);
    }
}

/// A window `along` m from the start of a wall: glass on a bronze border.
pub(super) fn window(kit: &mut Kit, wall: Wall, along: f64, y: f64, [width, height]: [f64; 2]) {
    let border = [width + 0.24, height + 0.24];
    wall.pane(&mut kit.fine, along, y - 0.12, border, BRONZE);
    let half = width / 2.0;
    let glass = [[-half, 0.0], [half, 0.0], [half, height], [-half, height]];
    let [x, z] = wall.at(along, 0.08);
    kit.fine.pane(&glass, [x, y, z], wall.facing(), OFFICES);
}

/// An arched window from `y` m up, `width` m wide, its arch springing
/// `spring` m over its sill, in a `border` with a `bar` across it.
pub(super) fn arched(
    kit: &mut Kit,
    wall: Wall,
    along: f64,
    y: f64,
    [width, spring]: [f64; 2],
    [border, bar]: [Finish; 2],
) {
    let facing = wall.facing();
    for (by, out, finish) in [(0.14, 0.06, border), (0.0, 0.09, OFFICES)] {
        let head = width / 2.0 + by;
        let outline = arch(2.0 * head, [-by, spring], head);
        let [x, z] = wall.at(along, out);
        kit.fine.pane(&outline, [x, y, z], facing, finish);
    }
    let [x, z] = wall.at(along, 0.11);
    let transom = [[[-width / 2.0, spring - 0.2], [width / 2.0, spring - 0.2]]];
    kit.fine.strokes([x, y, z], facing, &transom, 0.25, bar);
}

/// A weathervane on a pole from `y` m up: a swallow-tailed banner over a
/// wheel.
pub(super) fn weathervane(s: &mut Shapes, y: f64) {
    let at = |u: f64, y: f64| up([u, 0.0], y);
    s.bar(at(0.0, y), at(0.0, y + 3.5), 0.14, BRONZE);
    let rim = |k: f64| {
        let d = dir(45.0 * k) * 0.75;
        [d.x, y + 1.0, d.y]
    };
    for k in 0..8 {
        s.bar(rim(f64::from(k)), rim(f64::from(k + 1)), 0.09, BRONZE);
    }
    s.bar(rim(0.0), rim(4.0), 0.07, BRONZE);
    s.bar(rim(2.0), rim(6.0), 0.07, BRONZE);
    let banner = [
        [0.5, 0.0],
        [-1.7, 0.0],
        [-1.25, 0.32],
        [-1.7, 0.64],
        [0.5, 0.64],
    ];
    s.upright(&banner, at(0.0, y + 2.3), 60.0, 0.08, BRONZE);
}
