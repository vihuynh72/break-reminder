//! The Mexican Heritage Plaza (1999) at Alum Rock Avenue and King Road: a
//! brick-red tower with an open top under a tile roof on the corner, and
//! behind it golden stucco halls round a court, two under gabled tile roofs
//! along the streets, a pavilion under a square hipped one, and the theater
//! with its tall blank stage house.
//!
//! Sources: the outline is OpenStreetMap's way 363543569 (© OpenStreetMap
//! contributors, ODbL). The parts' plans and heights are measured from the
//! USGS 3DEP lidar survey of 2020 (public domain): the tower's roof from
//! 16.4 to 17.9 m, the King Road wing's from 7.6 to 10, the Alum Rock
//! wing's from 4.4 to 8.2, the pavilion's from 4 to 9.6, the hall at 12.4
//! and the stage house at 19.7. Colors, windows and the tower's sign are by
//! eye from photographs on Wikimedia Commons (2017 and 2021).

use super::kit::{dir, rect, Finish, Kit, Room, Shapes};
use super::{Landmark, Replace};
use bevy::math::DVec2;

pub const HERITAGE_PLAZA: Landmark = Landmark {
    name: "Mexican Heritage Plaza",
    // In the court, near the pavilion.
    at: (37.352650, -121.854550),
    replaces: &[
        Replace::Named("Mexican Heritage Plaza"),
        Replace::Containing(37.352769, -121.855135),
        Replace::Containing(37.352493, -121.854880),
        Replace::Containing(37.352325, -121.854462),
        Replace::Containing(37.352184, -121.854647),
    ],
    bounds: [[-58.0, -1.5, -52.0], [66.0, 22.0, 72.0]],
    build,
};

/// The golden stucco of the halls, and the theater's duller one.
const GOLD: Finish = Finish::Stucco(0xD29F4C);
const OCHRE: Finish = Finish::Stucco(0xC49A55);
/// The tower's red, and the garden walls'.
const RED: Finish = Finish::Stucco(0x9A432E);
const TILE: Finish = Finish::Tile(0xB05A3C);
/// The tiles laid along a gable's edge.
const EDGE: Finish = Finish::Paint(0xA95638, 0.8, 0.0);
/// The travertine round the walls' foot.
const STONE: Finish = Finish::Panels {
    rgb: 0xAE8A6E,
    size: [0.9, 0.6],
    joint: 0.012,
    tone: 0.35,
};
const CREAM: Finish = Finish::Paint(0xE8DFC8, 0.8, 0.0);
const DECK: Finish = Finish::Deck(2);
/// The dark inside the tower's top and the passages.
const SHADE: Finish = Finish::Paint(0x33261E, 0.9, 0.0);
const RAIL: Finish = Finish::Paint(0x8E3A22, 0.6, 0.2);
const PLATE: Finish = Finish::Paint(0x4B5257, 0.5, 0.3);
const SILVER: Finish = Finish::Paint(0xD8DCDC, 0.5, 0.2);
const GREEN: Finish = Finish::Paint(0x2F6B47, 0.7, 0.0);
const SCARLET: Finish = Finish::Paint(0xD8402C, 0.7, 0.0);
/// The gates' blue-gray steel and the windows' dark blue frames.
const GATE: Finish = Finish::Paint(0x5B6B80, 0.5, 0.3);
const FRAME: Finish = Finish::Paint(0x26364A, 0.5, 0.2);
const GLASS: Finish = Finish::Glass {
    room: Room::Office,
    tint: 0x3C4A55,
    floor: 3.9,
    ground: 3.9,
};
/// The grooves between the stucco's panels.
const GROOVE: Finish = Finish::Ink {
    rgb: 0x9A7230,
    under: 0xD29F4C,
    rough: 0.9,
    metal: 0.0,
};
const JOINT: Finish = Finish::Ink {
    rgb: 0x94703A,
    under: 0xC49A55,
    rough: 0.9,
    metal: 0.0,
};

/// The bearing away from Alum Rock Avenue; King Road is to its right.
const AXIS: f64 = 149.0;
const ALUM_ROCK: f64 = AXIS + 180.0;
const KING: f64 = AXIS + 90.0;
/// The tower's middle and the width of its shaft.
const TOWER: [f64; 2] = [-36.8, -37.05];
const SHAFT: f64 = 3.75;

/// The point `u` m from King Road's side toward the theater and `v` m away
/// from Alum Rock Avenue.
fn at(u: f64, v: f64) -> [f64; 2] {
    let p = dir(AXIS - 90.0) * u + dir(AXIS) * v;
    [p.x, p.y]
}

fn block(u: [f64; 2], v: [f64; 2]) -> Vec<[f64; 2]> {
    let middle = at((u[0] + u[1]) / 2.0, (v[0] + v[1]) / 2.0);
    rect(middle, [(v[1] - v[0]).abs(), (u[1] - u[0]).abs()], AXIS)
}

/// A point on the wall at `u`, `v` facing `facing`, `out` m proud of it.
fn on(u: f64, v: f64, facing: f64, out: f64) -> [f64; 3] {
    let p = DVec2::from(at(u, v)) + dir(facing) * out;
    [p.x, 0.0, p.y]
}

fn build(kit: &mut Kit) {
    tower(kit);
    king_wing(kit);
    alum_rock_wing(kit);
    theater(kit);
    pavilion(kit);
    garden_walls(kit);
}

/// Walls on the ground over a block of the plan that stop the car.
fn walls(kit: &mut Kit, u: [f64; 2], v: [f64; 2], top: f64, finish: Finish) {
    let plan = block(u, v);
    kit.body.extrude(&plan, 0.0, top, finish, DECK);
    kit.solid(&plan);
}

/// The travertine round the foot of a block.
fn wainscot(kit: &mut Kit, u: [f64; 2], v: [f64; 2]) {
    let out = 0.07;
    let plan = block([u[0] - out, u[1] + out], [v[0] - out, v[1] + out]);
    kit.body.extrude(&plan, 0.0, 1.55, STONE, STONE);
}

/// The corner tower: a red shaft with a dark slit up each face, its name on
/// a plate over a framed poster on the two faces to the streets, and four
/// piers carrying the roof over railings.
fn tower(kit: &mut Kit) {
    let c = at(TOWER[0], TOWER[1]);
    let square = |size: f64| rect(c, [size, size], AXIS);
    kit.solid(&square(SHAFT));
    let b = &mut kit.body;
    b.extrude(&square(SHAFT + 0.16), 0.0, 0.95, STONE, STONE);
    b.extrude(&square(SHAFT), 0.0, 13.3, RED, RED);
    b.extrude(&square(SHAFT + 0.06), 12.55, 12.7, RAIL, RAIL);
    // The top: piers, a lintel and a dark ceiling.
    let pier = SHAFT / 2.0 - 0.48;
    for (a, d) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, 1.0), (1.0, -1.0)] {
        let p = at(TOWER[0] + a * pier, TOWER[1] + d * pier);
        b.extrude(&rect(p, [0.96, 0.96], AXIS), 13.25, 16.0, RED, RED);
    }
    b.extrude(&square(SHAFT), 15.75, 16.4, RED, SHADE);
    b.extrude(&square(SHAFT - 0.3), 15.6, 15.8, SHADE, SHADE);
    b.extrude(&square(SHAFT + 0.9), 16.3, 16.5, EDGE, EDGE);
    b.roof(
        c,
        [SHAFT + 1.0, SHAFT + 1.0],
        AXIS,
        [16.45, 17.95],
        true,
        [TILE, EDGE],
    );
    for turn in [0.0, 90.0, 180.0, 270.0] {
        let facing = AXIS + turn;
        let side = |out: f64| {
            let p = DVec2::from(c) + dir(facing) * (SHAFT / 2.0 + out);
            [p.x, 0.0, p.y]
        };
        for y in [13.75, 14.1, 14.45] {
            let [x, _, z] = side(-0.2);
            let bar = rect([x, z], [0.07, SHAFT - 1.8], facing);
            kit.fine.extrude(&bar, y, y + 0.07, RAIL, RAIL);
        }
        let slit = [[-0.13, 5.5], [0.13, 5.5], [0.13, 12.2], [-0.13, 12.2]];
        kit.fine.pane(&slit, side(0.02), facing, SHADE);
        if turn == 180.0 || turn == 90.0 {
            sign(kit, side, facing);
        }
    }
}

/// The plate with the plaza's name and the framed poster under it.
fn sign(kit: &mut Kit, side: impl Fn(f64) -> [f64; 3], facing: f64) {
    let [x, _, z] = side(0.12);
    let plate = [3.3, 0.72, 0.24];
    kit.signature.sign(
        [x, 4.15, z],
        facing,
        plate,
        "MEXICAN HERITAGE PLAZA",
        0.18,
        [PLATE, SILVER],
    );
    let panel =
        |half: f64, from: f64, to: f64| [[-half, from], [half, from], [half, to], [-half, to]];
    let b = &mut kit.fine;
    b.upright(&panel(1.45, 1.25, 3.95), side(0.05), facing, 0.12, SILVER);
    b.pane(&panel(1.32, 1.38, 3.82), side(0.125), facing, CREAM);
    for (from, to, finish) in [(1.38, 1.62, GREEN), (1.72, 2.0, SCARLET)] {
        b.pane(&panel(1.32, from, to), side(0.135), facing, finish);
    }
    // A bright bird-like shape across the middle of the poster.
    for (shape, finish) in [
        (
            [[-0.95, 2.45], [0.15, 2.5], [0.25, 2.95], [-0.7, 2.8]],
            GREEN,
        ),
        ([[0.0, 2.55], [1.0, 2.75], [1.1, 3.6], [0.1, 3.0]], SCARLET),
    ] {
        b.pane(&shape, side(0.135), facing, finish);
    }
}

/// A gabled roof over a block, its ridge along `bearing`, with rows of tile
/// up its gables' edges and its eaves a little out.
fn tiled(kit: &mut Kit, u: [f64; 2], v: [f64; 2], bearing: f64, [eave, ridge]: [f64; 2]) {
    let (du, dv) = (u[1] - u[0], v[1] - v[0]);
    let c = at((u[0] + u[1]) / 2.0, (v[0] + v[1]) / 2.0);
    let (length, width) = if bearing == AXIS { (dv, du) } else { (du, dv) };
    let size = [length, width + 0.7];
    let b = &mut kit.body;
    b.roof(c, size, bearing, [eave, ridge], false, [TILE, GOLD]);
    for end in [0.0, 180.0] {
        let p = DVec2::from(c) + dir(bearing + end) * (length / 2.0);
        let foot = [p.x, eave + 0.02, p.y];
        let half = [width / 2.0 + 0.35, ridge - eave];
        b.barge(foot, bearing + end, half, 0.3, EDGE);
    }
}

/// The two-story wing along King Road, with two rows of windows in cream
/// surrounds, and in its gable toward the corner a balcony over a passage.
fn king_wing(kit: &mut Kit) {
    let (u, v) = ([-39.0, -27.2], [-25.0, 22.2]);
    walls(kit, u, v, 7.62, GOLD);
    wainscot(kit, u, v);
    tiled(kit, u, v, AXIS, [7.6, 10.0]);
    for k in 0..10 {
        let along = v[0] + 2.6 + 4.67 * f64::from(k);
        for (sill, top) in [(0.75, 2.75), (4.85, 6.75)] {
            window(
                &mut kit.fine,
                on(u[0], along, KING, 0.0),
                KING,
                [0.95, sill, top],
            );
        }
    }
    let f = &mut kit.fine;
    let seam = [[[-23.6, 3.85], [23.6, 3.85]]];
    f.strokes(on(u[0], -1.4, KING, 0.02), KING, &seam, 0.05, GROOVE);
    let hole = |from: f64, to: f64| [[-1.6, from], [1.6, from], [1.6, to], [-1.6, to]];
    for (from, to) in [(0.0, 2.95), (4.35, 6.2)] {
        let foot = on(u[1] - 1.7, v[0], ALUM_ROCK, 0.09);
        f.pane(&hole(from, to), foot, ALUM_ROCK, SHADE);
    }
}

/// A window `width` m wide from `sill` to `top` m up, in a cream surround.
fn window(s: &mut Shapes, at: [f64; 3], facing: f64, [width, sill, top]: [f64; 3]) {
    let panel =
        |half: f64, from: f64, to: f64| [[-half, from], [half, from], [half, to], [-half, to]];
    let out = |by: f64| {
        let d = dir(facing) * by;
        [at[0] + d.x, 0.0, at[2] + d.y]
    };
    let half = width / 2.0;
    s.upright(
        &panel(half + 0.2, sill - 0.2, top + 0.2),
        out(0.05),
        facing,
        0.12,
        CREAM,
    );
    s.pane(&panel(half, sill, top), out(0.115), facing, GLASS);
    let bars = [[[0.0, sill], [0.0, top]]];
    s.strokes(out(0.125), facing, &bars, 0.06, FRAME);
}

/// The low wing along Alum Rock Avenue, and the pergola at its far end.
fn alum_rock_wing(kit: &mut Kit) {
    let (u, v) = ([-27.2, 2.8], [-39.2, -20.2]);
    walls(kit, u, v, 4.42, GOLD);
    wainscot(kit, u, v);
    tiled(kit, u, v, AXIS + 90.0, [4.4, 8.2]);
    let seams: Vec<[[f64; 2]; 2]> = (1..6)
        .map(|k| 15.0 - 5.0 * f64::from(k))
        .map(|x| [[x, 1.55], [x, 4.3]])
        .collect();
    let face = on(-12.2, v[0], ALUM_ROCK, 0.02);
    kit.fine.strokes(face, ALUM_ROCK, &seams, 0.05, GROOVE);
    // The walk behind the pergola, roofed.
    kit.body
        .extrude(&block([2.8, 11.4], [-25.7, -20.2]), 3.9, 4.4, GOLD, DECK);
    let (across, along) = ([3.1, 7.1, 11.15], [-38.95, -34.4, -29.9, -25.4]);
    for v in along {
        kit.body.extrude(
            &block([2.8, 11.4], [v - 0.25, v + 0.25]),
            3.9,
            4.35,
            GOLD,
            GOLD,
        );
    }
    for u in across {
        let beam = block([u - 0.22, u + 0.22], [-39.15, -25.2]);
        kit.body.extrude(&beam, 3.92, 4.38, GOLD, GOLD);
        for v in along {
            let post = block([u - 0.3, u + 0.3], [v - 0.3, v + 0.3]);
            kit.body.extrude(&post, 0.0, 4.0, GOLD, GOLD);
        }
    }
    let posts: Vec<[f64; 2]> = across
        .iter()
        .flat_map(|&u| along.map(|v| at(u, v)))
        .collect();
    kit.posts(&posts, 0.35);
}

/// The theater: a broad hall, the stage house over it, and lower blocks
/// round them, each with a coping, behind a yard wall to Alum Rock Avenue.
fn theater(kit: &mut Kit) {
    for (u, v, top) in [
        ([6.0, 33.1], [-13.0, 14.2], 12.6),
        ([33.0, 47.0], [-13.0, 14.2], 20.1),
        ([5.8, 10.1], [-21.0, -12.9], 5.8),
        ([10.0, 15.8], [-21.1, -12.9], 8.8),
        ([27.0, 31.3], [-20.2, -12.9], 11.0),
        ([27.1, 49.0], [-25.5, -12.9], 6.8),
        ([46.9, 56.0], [-13.0, 22.0], 9.4),
        ([10.0, 47.0], [14.1, 22.0], 9.4),
        ([5.9, 10.1], [14.1, 22.1], 5.8),
    ] {
        walls(kit, u, v, top, OCHRE);
        let cap = block([u[0] - 0.06, u[1] + 0.06], [v[0] - 0.06, v[1] + 0.06]);
        let b = &mut kit.body;
        b.extrude(&cap, top - 0.18, top + 0.02, OCHRE, DECK);
    }
    // The joints between the stucco's lifts, on the walls to the avenue.
    for (u, v, top) in [
        ([33.0, 47.0], -13.0, 20.1),
        ([6.0, 33.0], -13.0, 12.6),
        ([27.1, 49.0], -25.72, 6.0),
    ] {
        let half = (u[1] - u[0]) / 2.0;
        let mut lines = vec![];
        for y in [3.4, 6.9, 10.4, 13.9, 17.4] {
            if y < top - 0.5 {
                lines.push([[-half, y], [half, y]]);
            }
        }
        lines.extend([-half / 3.0, half / 3.0].map(|x| [[x, 1.5], [x, top - 0.2]]));
        let middle = on((u[0] + u[1]) / 2.0, v, ALUM_ROCK, 0.02);
        kit.fine.strokes(middle, ALUM_ROCK, &lines, 0.05, JOINT);
    }
    let vent = at(24.0, 1.0);
    kit.body.cylinder(vent, 0.7, 12.5, 14.0, GOLD, SHADE);
    for u in [[27.1, 49.0], [15.8, 27.1]] {
        let front = block(u, [-25.72, -25.4]);
        let top = if u[0] > 20.0 { 6.0 } else { 2.9 };
        kit.body.extrude(&front, 0.0, top, OCHRE, OCHRE);
        kit.body
            .extrude(&block(u, [-25.8, -25.4]), 0.0, 1.5, STONE, STONE);
        kit.solid(&front);
    }
    let f = &mut kit.fine;
    let gate = [[-0.95, 0.0], [0.95, 0.0], [0.95, 2.6], [-0.95, 2.6]];
    f.upright(
        &gate,
        on(25.4, -25.82, ALUM_ROCK, 0.0),
        ALUM_ROCK,
        0.1,
        FRAME,
    );
    for u in [16.8, 19.0, 21.2, 23.4, 28.4] {
        let [x, _, z] = on(u, -25.72, ALUM_ROCK, 0.08);
        let lamp = rect([x, z], [0.16, 0.26], ALUM_ROCK);
        f.extrude(&lamp, 2.0, 2.55, CREAM, CREAM);
    }
    for (sill, top) in [(3.0, 4.7), (5.4, 7.6)] {
        let at = |out: f64| on(12.6, -21.1, ALUM_ROCK, out);
        let panel = [[-1.0, sill], [1.0, sill], [1.0, top], [-1.0, top]];
        f.pane(&panel, at(0.03), ALUM_ROCK, GLASS);
        let middle = (sill + top) / 2.0;
        let bars = [
            [[-1.0, sill], [1.0, sill]],
            [[-1.0, middle], [1.0, middle]],
            [[-1.0, top], [1.0, top]],
            [[-1.0, sill], [-1.0, top]],
            [[0.0, sill], [0.0, top]],
            [[1.0, sill], [1.0, top]],
        ];
        f.strokes(at(0.05), ALUM_ROCK, &bars, 0.12, FRAME);
    }
}

/// The pavilion, set cornerwise in the garden: glass between golden piers
/// under a broad hipped roof.
fn pavilion(kit: &mut Kit) {
    let c = at(-10.8, 37.2);
    let turned = AXIS + 45.0;
    let square = |size: f64| rect(c, [size, size], turned);
    let b = &mut kit.body;
    b.extrude(&square(18.4), 0.0, 4.1, GOLD, SHADE);
    b.extrude(&square(22.0), 3.95, 4.2, CREAM, CREAM);
    b.roof(c, [22.2, 22.2], turned, [4.15, 9.6], true, [TILE, EDGE]);
    for turn in [0.0, 90.0, 180.0, 270.0] {
        let facing = turned + turn;
        let p = DVec2::from(c) + dir(facing) * 9.23;
        for u in [-5.6, 0.0, 5.6] {
            let glass = [
                [u - 2.2, 0.3],
                [u + 2.2, 0.3],
                [u + 2.2, 3.3],
                [u - 2.2, 3.3],
            ];
            kit.fine.pane(&glass, [p.x, 0.0, p.y], facing, GLASS);
            let bars = [-0.75, 0.75].map(|x| [[u + x, 0.3], [u + x, 3.3]]);
            let q = p + dir(facing) * 0.02;
            kit.fine
                .strokes([q.x, 0.0, q.y], facing, &bars, 0.09, FRAME);
        }
    }
    kit.solid(&square(18.4));
}

/// The low red building beside King Road and the red walls round the
/// garden, with a pair of steel gates cut in steps along their top.
fn garden_walls(kit: &mut Kit) {
    walls(kit, [-36.7, -31.3], [25.7, 50.3], 5.2, RED);
    for (u, v) in [
        ([-36.7, -36.4], [50.2, 59.0]),
        ([-36.7, 0.0], [58.7, 59.0]),
        ([5.4, 35.0], [58.7, 59.0]),
        ([34.7, 35.0], [49.0, 59.0]),
    ] {
        walls(kit, u, v, 2.6, RED);
    }
    let steps = [
        [-1.3, 0.1],
        [1.3, 0.1],
        [1.3, 2.7],
        [0.9, 2.7],
        [0.9, 2.9],
        [0.5, 2.9],
        [0.5, 3.1],
        [-0.5, 3.1],
        [-0.5, 2.9],
        [-0.9, 2.9],
        [-0.9, 2.7],
        [-1.3, 2.7],
    ];
    for u in [1.35, 4.05] {
        let foot = on(u, 58.85, AXIS, 0.0);
        kit.fine.upright(&steps, foot, AXIS, 0.1, GATE);
    }
    kit.solid(&block([0.0, 5.4], [58.7, 59.0]));
}
