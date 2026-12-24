//! The Ainsley House in Campbell (1925), a cannery owner's country house in
//! the manner of an English cottage: ochre plaster under a thick brown roof
//! laid like thatch, whose edge rolls in waves over the windows, with three
//! chimneys, an eyebrow window, striped awnings and a rose garden, and its
//! carriage house of three green doors under a roof of the same kind.
//!
//! Sources: the outlines are OpenStreetMap's (ways 207054563 and 207054564;
//! © OpenStreetMap contributors, ODbL), given here as spans to a tenth of a
//! meter. Heights (roof 8.8 m, front eave 6.3 m, side eaves 3.6 to 4.1 m,
//! carriage house 6.4 m) are measured from the 2020 USGS 3DEP lidar survey
//! of the county. The rest is by eye from photographs on Wikimedia Commons
//! (category "Ainsley House"), for shape and color only.

use super::campbell_fronts::{Face, FLAT_ROOF, ROOMS};
use super::campbell_school::{block, tiled};
use super::kit::{rect, Finish, Kit, Shapes};
use super::{Landmark, Replace};
use std::f64::consts::PI;

pub const AINSLEY_HOUSE: Landmark = Landmark {
    name: "Ainsley House",
    at: (37.288750, -121.943550),
    replaces: &[
        Replace::Named("Ainsley House"),
        Replace::Named("Wyland R. Morgan Gallery"),
    ],
    bounds: [[-18.0, -2.5, -30.0], [25.0, 11.5, 16.0]],
    build,
};

const OCHRE: Finish = Finish::Stucco(0xC9A76F);
/// The roof, laid in wavering courses, and its thick weathered edge.
const THATCH: Finish = Finish::Tile(0x4B3F36);
const EDGE: Finish = Finish::Paint(0x6F5F50, 0.95, 0.0);
const COTTAGE: [Finish; 3] = [OCHRE, THATCH, EDGE];
const TIMBER: Finish = Finish::Paint(0x5E3C2C, 0.8, 0.0);
const SHUTTER: Finish = Finish::Paint(0x74493A, 0.8, 0.0);
const SASH: Finish = Finish::Paint(0x1E4F47, 0.6, 0.0);
const DOOR_GREEN: Finish = Finish::Paint(0x24443A, 0.7, 0.0);
const CREAM: Finish = Finish::Paint(0xE4DCC6, 0.85, 0.0);
const STRIPE: Finish = Finish::Paint(0x3F6656, 0.85, 0.0);
const HEDGE: Finish = Finish::Paint(0x3F5A2C, 0.95, 0.0);
const ROSES: [Finish; 3] = [
    Finish::Paint(0xC2476A, 0.9, 0.0),
    Finish::Paint(0xD9B13C, 0.9, 0.0),
    Finish::Paint(0xE9E2D8, 0.9, 0.0),
];

const NORTH: f64 = 0.0;
const EAST: f64 = 90.0;
const SOUTH: f64 = 180.0;
const WEST: f64 = 270.0;

fn build(kit: &mut Kit) {
    house(kit);
    front(kit);
    east_side(kit);
    west_side(kit);
    carriage_house(kit);
    garden(kit);
}

/// Half a wave's height at `t` from -1 to 1 across it, from 0 to 1.
fn wave(t: f64) -> f64 {
    0.5 + 0.5 * (PI * t.clamp(-1.0, 1.0)).cos()
}

/// A swell in a roof's edge about `x` on `face`, `half` m to each side:
/// from `y[0]` up to `y[1]`, reaching `back` m into the roof.
fn swell(s: &mut Shapes, face: Face, x: f64, half: f64, y: [f64; 2], back: f64) {
    const PIECES: i32 = 12;
    let mut outline = vec![[half, y[0] - 0.3], [-half, y[0] - 0.3]];
    outline.extend((-PIECES..=PIECES).map(|k| {
        let t = f64::from(k) / f64::from(PIECES);
        [half * t, y[0] + (y[1] - y[0]) * wave(t)]
    }));
    s.upright(
        &outline,
        face.p(x, 0.0, -back / 2.0),
        face.facing,
        back,
        THATCH,
    );
}

/// The thick edge of a roof along `face` from `x[0]` to `x[1]`, `y` m up and
/// `deep` m thick, rising in a wave of `rise` m over each middle in `over`.
fn edge(s: &mut Shapes, face: Face, x: [f64; 2], [y, deep]: [f64; 2], over: &[[f64; 3]]) {
    let count = ((x[1] - x[0]) / 0.45).ceil();
    let lift = |u: f64| -> f64 {
        over.iter()
            .map(|&[middle, half, rise]| {
                if (u - middle).abs() < half {
                    rise * wave((u - middle) / half)
                } else {
                    0.0
                }
            })
            .sum()
    };
    let points: Vec<_> = (0..=count as i32)
        .map(|k| x[0] + (x[1] - x[0]) * f64::from(k) / count)
        .map(|u| [u, y + lift(u)])
        .collect();
    // A hair of bow keeps the straight stretches from lining up.
    let bow = |u: f64| 0.02 * ((u - x[0]) / (x[1] - x[0]) * PI).sin();
    let mut outline: Vec<_> = points.iter().map(|&[u, v]| [u, v - bow(u)]).collect();
    outline.extend(points.iter().rev().map(|&[u, v]| [u, v + deep + bow(u)]));
    s.upright(&outline, face.p(0.0, 0.0, 0.35), face.facing, 0.7, EDGE);
}

/// An awning in cream with green stripes.
fn striped(s: &mut Shapes, face: Face, x: [f64; 2], y: [f64; 2], reach: f64) {
    face.awning(s, x, y, reach, CREAM);
    let count = ((x[1] - x[0]) / 0.55).round();
    let step = (x[1] - x[0]) / count;
    for k in 0..count as u32 {
        let from = x[0] + step * (f64::from(k) + 0.25);
        let [px, _, pz] = face.p(from + step / 4.0, 0.0, reach / 2.0);
        let strip = rect([px, pz], [reach + 0.02, step / 2.0], face.facing);
        let up = face.facing + 180.0;
        s.slab(&strip, [y[0] + 0.03, y[1] + 0.03], up, 0.06, STRIPE);
    }
}

/// The house's masses: two storeys under the great roof with its flat top,
/// the roof running down low to the east and the west, the back wing and
/// the chimneys.
fn house(kit: &mut Kit) {
    tiled(
        kit,
        &block([-12.9, 4.1], [-3.6, 9.5]),
        [6.2, 8.8],
        4.4,
        COTTAGE,
    );
    let wing = block([-7.0, -1.0], [-5.7, -3.5]);
    let kitchen = block([-6.6, -1.4], [-8.3, -5.6]);
    let low_east = block([4.0, 6.4], [-3.5, 8.4]);
    let low_west = block([-15.4, -12.8], [1.3, 8.0]);
    for plan in [&wing, &kitchen, &low_east, &low_west] {
        kit.solid(plan);
    }
    let b = &mut kit.body;
    b.extrude(&wing, 0.0, 6.0, OCHRE, FLAT_ROOF);
    b.roof(
        [-4.0, -3.6],
        [5.6, 7.2],
        NORTH,
        [5.9, 7.8],
        true,
        [THATCH, OCHRE],
    );
    b.extrude(&kitchen, 0.0, 2.8, OCHRE, FLAT_ROOF);
    b.roof(
        [-4.0, -7.0],
        [6.4, 4.0],
        EAST,
        [2.7, 3.8],
        true,
        [THATCH, OCHRE],
    );
    b.sloped(&low_east, 0.0, [3.9, 5.7], WEST, OCHRE, FLAT_ROOF);
    b.sloped(&low_west, 0.0, [3.5, 5.6], EAST, OCHRE, FLAT_ROOF);
    // From under the great roof's edge, as one slope with it.
    b.slab(
        &block([4.55, 6.9], [-4.0, 8.9]),
        [3.9, 6.3],
        WEST,
        0.35,
        THATCH,
    );
    b.slab(
        &block([-15.9, -13.35], [0.8, 8.5]),
        [3.5, 6.3],
        EAST,
        0.35,
        THATCH,
    );
    for ([x, z], top) in [([-12.9, 5.0], 8.9), ([-9.2, 1.1], 9.8), ([4.5, 5.3], 10.0)] {
        b.extrude(&rect([x, z], [1.0, 0.8], NORTH), 3.0, top, OCHRE, OCHRE);
        for side in [-0.28, 0.28] {
            let pot = rect([x, z + side], [0.3, 0.5], NORTH);
            b.extrude(&pot, top - 0.1, top + 0.3, OCHRE, TIMBER);
        }
    }
}

/// The front: the waving edge, sashes between shutters, the oriel over the
/// hooded door, the canted bay at the west end and the striped awnings.
fn front(kit: &mut Kit) {
    let face = Face {
        left: [-12.9, 9.5],
        facing: SOUTH,
    };
    let over = [[2.7, 2.6, 0.55], [8.5, 2.6, 0.55], [13.6, 2.6, 0.55]];
    let b = &mut kit.body;
    edge(b, face, [-0.6, 17.6], [5.85, 0.5], &over);
    for [x, half, rise] in over {
        swell(b, face, x, half, [6.2, 6.2 + rise + 0.25], 3.0);
    }
    for x in [2.7, 13.6] {
        face.window(kit, [x, 4.5], [2.7, 1.45], [6, 3], [ROOMS, SASH]);
        for side in [-1.8, 1.8] {
            let at = [x + side - 0.38, x + side + 0.38];
            face.block(&mut kit.fine, at, [4.45, 6.0], [-0.1, 0.07], SHUTTER);
        }
    }
    // The oriel.
    let oriel = |s: &mut Shapes, half: f64, out: f64, y: [f64; 2], finish: Finish| {
        let corners = [
            (-half, 0.0),
            (half, 0.0),
            (half * 0.6, out),
            (-half * 0.6, out),
        ];
        let plan = corners
            .map(|(u, by)| face.p(8.5 + u, 0.0, by))
            .map(|[x, _, z]| [x, z]);
        s.extrude(&plan, y[0], y[1], finish, finish);
    };
    let b = &mut kit.body;
    oriel(b, 1.2, 0.8, [4.15, 6.1], TIMBER);
    oriel(b, 0.8, 0.5, [3.75, 4.2], TIMBER);
    let pane = Face {
        left: [face.left[0], face.left[1] + 0.8],
        facing: SOUTH,
    };
    pane.window(kit, [8.5, 4.45], [1.2, 1.45], [2, 3], [ROOMS, SASH]);
    for (side, facing) in [(-1.0, 211.0), (1.0, 149.0)] {
        let [x, _, z] = face.p(8.5 + side * 0.96, 0.0, 0.4);
        let cheek = Face {
            left: [x, z],
            facing,
        };
        cheek.window(kit, [0.0, 4.45], [0.65, 1.45], [1, 3], [ROOMS, SASH]);
    }
    // The door under its own small roof on two posts.
    let hood = face.p(8.5, 0.0, 0.7);
    let b = &mut kit.body;
    b.roof(
        [hood[0], hood[2]],
        [4.2, 2.2],
        EAST,
        [2.75, 3.75],
        true,
        [THATCH, EDGE],
    );
    let s = &mut kit.fine;
    for x in [7.3, 9.7] {
        face.block(s, [x - 0.13, x + 0.13], [0.0, 2.85], [1.0, 1.26], TIMBER);
    }
    face.block(s, [7.5, 9.5], [0.0, 2.7], [-0.1, 0.05], TIMBER);
    let door = face.p(8.5, 0.0, 0.14);
    s.doors(door, SOUTH, [1.1, 2.1], [TIMBER, TIMBER]);
    // The wide window east of the door.
    face.window(kit, [13.7, 0.7], [3.6, 1.6], [8, 2], [ROOMS, SASH]);
    striped(&mut kit.fine, face, [11.6, 15.8], [2.2, 3.05], 1.1);
    bay(kit, [-12.9 + 2.7, 9.5], SOUTH, [2.6, 1.7]);
}

/// A canted bay of glass between timber posts about `at` on a wall facing
/// `facing`, [half its width, its reach], under a roof of its own and
/// awnings on its three sides.
fn bay(kit: &mut Kit, at: [f64; 2], facing: f64, [half, out]: [f64; 2]) {
    let face = Face { left: at, facing };
    let corners = [
        (-half, 0.0),
        (half, 0.0),
        (half * 0.62, out),
        (-half * 0.62, out),
    ];
    let plan = corners
        .map(|(u, by)| face.p(u, 0.0, by))
        .map(|[x, _, z]| [x, z]);
    kit.solid(&plan);
    let b = &mut kit.body;
    b.extrude(&plan, 0.0, 2.8, TIMBER, TIMBER);
    let roof = face.p(0.0, 0.0, out / 2.0 - 0.1);
    let size = [2.0 * half + 0.9, out + 1.3];
    let look = [THATCH, EDGE];
    b.roof(
        [roof[0], roof[2]],
        size,
        facing + 90.0,
        [2.7, 4.0],
        true,
        look,
    );
    let pane = Face {
        left: [face.p(0.0, 0.0, out)[0], face.p(0.0, 0.0, out)[2]],
        facing,
    };
    let wide = half * 1.24;
    pane.window(kit, [0.0, 0.5], [wide - 0.3, 1.9], [4, 3], [ROOMS, SASH]);
    let s = &mut kit.fine;
    striped(s, pane, [-wide / 2.0, wide / 2.0], [1.95, 2.65], 0.8);
    let turn = (out / (half * 0.38)).atan().to_degrees();
    for side in [-1.0, 1.0] {
        let [x, _, z] = face.p(side * half * 0.81, 0.0, out / 2.0);
        let cheek = Face {
            left: [x, z],
            facing: facing - side * turn,
        };
        let long = out.hypot(half * 0.38);
        cheek.window(kit, [0.0, 0.5], [long - 0.3, 1.9], [2, 3], [ROOMS, SASH]);
        let across = [-long / 2.0, long / 2.0];
        striped(&mut kit.fine, cheek, across, [1.95, 2.65], 0.8);
    }
}

/// The east side, where the roof comes down low: an eyebrow over a row of
/// lights, a striped awning, a second bay, and half timbering on its end.
fn east_side(kit: &mut Kit) {
    let face = Face {
        left: [6.4, 8.4],
        facing: EAST,
    };
    let b = &mut kit.body;
    edge(b, face, [-0.4, 12.3], [3.45, 0.55], &[]);
    let lid = Face {
        left: [6.75, 8.4],
        facing: EAST,
    };
    swell(b, lid, 5.7, 4.4, [3.9, 5.75], 4.0);
    eyebrow(kit, lid, 5.7, [3.3, 3.95, 5.15], 3.4);
    face.window(kit, [6.6, 0.8], [3.0, 1.4], [6, 2], [ROOMS, SASH]);
    striped(&mut kit.fine, face, [4.9, 8.3], [2.0, 2.8], 1.0);
    face.window(kit, [10.0, 0.9], [1.4, 1.3], [3, 2], [ROOMS, SASH]);
    bay(kit, [6.4, 6.4], EAST, [2.1, 2.1]);
    let end = Face {
        left: [4.1, 8.4],
        facing: SOUTH,
    };
    timbering(&mut kit.fine, end, 2.3, [5.6, 3.9]);
    end.window(kit, [1.15, 0.7], [1.5, 1.6], [3, 2], [ROOMS, SASH]);
    striped(&mut kit.fine, end, [0.2, 2.1], [2.1, 2.8], 0.8);
}

/// Plaster under a swell about `x` and a row of lights in it: `shape` is
/// [half its width, its foot, its crown].
fn eyebrow(kit: &mut Kit, face: Face, x: f64, shape: [f64; 3], wide: f64) {
    let [half, foot, crown] = shape;
    let outline: Vec<_> = (-10..=10)
        .map(|k| f64::from(k) / 10.0)
        .map(|t| [half * t, foot + (crown - foot) * wave(t * 0.96)])
        .collect();
    let at = face.p(x, 0.0, 0.0);
    kit.body.upright(&outline, at, face.facing, 0.16, OCHRE);
    let pane = Face {
        left: [face.p(0.0, 0.0, 0.08)[0], face.p(0.0, 0.0, 0.08)[2]],
        facing: face.facing,
    };
    let lights = (wide / 0.45).round() as u32;
    pane.window(
        kit,
        [x, foot + 0.12],
        [wide, 0.75],
        [lights, 2],
        [ROOMS, SASH],
    );
}

/// Dark timbers on a wall `wide` m across whose top falls from `top[0]` at
/// its left to `top[1]`.
fn timbering(s: &mut Shapes, face: Face, wide: f64, top: [f64; 2]) {
    let at = |t: f64| top[0] + (top[1] - top[0]) * t;
    let mut lines = vec![[[0.0, 3.1], [wide, 3.1]], [[0.0, 4.0], [wide * 0.9, 4.0]]];
    for t in [0.03, 0.34, 0.66, 0.97] {
        lines.push([[wide * t, 0.1], [wide * t, at(t) - 0.15]]);
    }
    s.strokes(face.p(0.0, 0.0, 0.03), face.facing, &lines, 0.16, TIMBER);
}

/// The west side: a smaller eyebrow over the low roof, timbering and sashes.
fn west_side(kit: &mut Kit) {
    let face = Face {
        left: [-15.4, 1.3],
        facing: WEST,
    };
    edge(&mut kit.body, face, [-0.4, 7.1], [3.05, 0.55], &[]);
    let lid = Face {
        left: [-15.75, 1.3],
        facing: WEST,
    };
    swell(&mut kit.body, lid, 3.2, 3.0, [3.5, 5.0], 4.0);
    eyebrow(kit, lid, 3.2, [2.1, 3.55, 4.5], 1.8);
    face.window(kit, [2.0, 0.8], [2.0, 1.6], [4, 2], [ROOMS, SASH]);
    face.window(kit, [5.0, 0.8], [2.0, 1.6], [4, 2], [ROOMS, SASH]);
    let ends = [
        ([-15.4, 8.0], SOUTH, [3.5, 5.5]),
        ([-12.8, 1.3], NORTH, [5.5, 3.5]),
    ];
    for (left, facing, top) in ends {
        timbering(&mut kit.fine, Face { left, facing }, 2.5, top);
    }
    // Sashes on the main wall north of it and on the back.
    let wall = Face {
        left: [-12.9, -3.6],
        facing: WEST,
    };
    let back = Face {
        left: [4.1, -3.6],
        facing: NORTH,
    };
    for y in [0.9, 4.3] {
        wall.window(kit, [2.3, y], [2.4, 1.5], [6, 3], [ROOMS, SASH]);
        for x in [2.4, 14.0] {
            back.window(kit, [x, y], [2.0, 1.5], [4, 3], [ROOMS, SASH]);
        }
    }
}

/// The carriage house: three green doors under the low edge of its roof,
/// and an eyebrow over them.
fn carriage_house(kit: &mut Kit) {
    let plan = block([12.4, 23.0], [-25.2, -14.4]);
    let lean = block([14.6, 20.0], [-28.0, -25.0]);
    kit.solid(&plan);
    kit.solid(&lean);
    let b = &mut kit.body;
    b.extrude(&plan, 0.0, 3.1, OCHRE, FLAT_ROOF);
    let middle = [17.7, -19.8];
    b.roof(
        middle,
        [11.6, 11.8],
        EAST,
        [3.0, 6.4],
        false,
        [THATCH, OCHRE],
    );
    b.extrude(&lean, 0.0, 2.6, OCHRE, THATCH);
    let face = Face {
        left: [12.4, -14.4],
        facing: SOUTH,
    };
    edge(b, face, [-0.5, 11.1], [2.6, 0.6], &[]);
    let lid = Face {
        left: [12.4, -14.05],
        facing: SOUTH,
    };
    swell(b, lid, 5.6, 3.2, [3.1, 4.6], 4.0);
    eyebrow(kit, lid, 5.6, [2.2, 3.1, 4.15], 2.0);
    for x in [2.0, 5.3, 8.6] {
        let s = &mut kit.fine;
        face.block(s, [x - 1.4, x + 1.4], [0.0, 2.5], [-0.1, 0.06], DOOR_GREEN);
        let door = Face {
            left: [face.left[0], face.left[1] + 0.06],
            facing: SOUTH,
        };
        door.window(kit, [x, 1.65], [2.5, 0.65], [8, 2], [ROOMS, DOOR_GREEN]);
        kit.fine.service_door(door.p(x, 0.0, 0.0), SOUTH, 2.6);
    }
    for (left, facing) in [([12.4, -25.2], WEST), ([23.0, -14.4], EAST)] {
        let gable = Face { left, facing };
        gable.window(kit, [5.4, 3.5], [1.8, 1.4], [4, 3], [ROOMS, SASH]);
        gable.window(kit, [2.6, 0.9], [1.4, 1.4], [3, 3], [ROOMS, SASH]);
    }
}

/// Clipped hedges along the front walk and round the east side, and roses.
fn garden(kit: &mut Kit) {
    let b = &mut kit.body;
    for (x, z, top) in [
        ([-13.5, -6.2], [12.6, 13.3], 0.6),
        ([-2.7, 8.6], [13.0, 13.7], 0.6),
        ([-1.4, 3.6], [11.2, 12.2], 1.1),
        ([9.8, 10.7], [-5.5, 5.5], 1.3),
    ] {
        b.extrude(&block(x, z), 0.0, top, HEDGE, HEDGE);
    }
    let beds = [
        [-6.9, 11.8],
        [-5.9, 12.4],
        [-2.4, 11.6],
        [-1.9, 12.6],
        [4.4, 12.2],
        [5.6, 12.4],
        [6.9, 12.0],
        [9.2, -2.0],
        [9.2, 1.0],
        [9.3, 3.8],
    ];
    for (k, at) in beds.into_iter().enumerate() {
        let bush = [[0.0, 0.0], [0.45, 0.35], [0.4, 0.8], [0.0, 1.05]];
        let look = if k % 4 == 3 { HEDGE } else { ROSES[k % 3] };
        kit.fine.turned(at, &bush, 6, 0.0, look);
    }
}
