//! The Rosicrucian Egyptian Museum on Park Avenue (1966), after an ancient
//! Egyptian temple: long blank white walls under a flaring cornice, cut in
//! the middle by an open portico of clustered papyrus columns, white with
//! blue leaves at the foot and the head, before gold doors; and four white
//! rams on plinths either side of the ramp from the street. The halls round
//! it are in `rosicrucian_park.rs`.
//!
//! Sources: the outlines are OpenStreetMap's (relation 14180282 and ways
//! 28642329, 34569280, 34569317, 34569325 and 320469228; © OpenStreetMap
//! contributors, ODbL). Heights, and the domes, are measured on the United
//! States Geological Survey's 2020 lidar survey of the county (public
//! domain). The fronts are measured by eye on photographs on Wikimedia
//! Commons (categories "Rosicrucian Egyptian Museum", "Rosicrucian Park",
//! "Rosicrucian Park Planetarium" and "Francis Bacon Auditorium"), looked
//! at for shape and color only. Where along the street the museum's sign
//! stands is a guess.

use super::kit::{dir, inset, rect, Finish, Kit, Shapes};
use super::office_walls::Frame;
use super::trim::bands;
use super::{Landmark, Replace};

pub const MUSEUM: Landmark = Landmark {
    name: "Rosicrucian Egyptian Museum",
    at: MIDDLE,
    replaces: &[Replace::Named("Rosicrucian Egyptian Museum")],
    bounds: [[-36.0, -2.0, -36.0], [36.0, 11.0, 36.0]],
    build,
};

/// The middle of the museum, the way Park Avenue runs past it, south-east,
/// and the way the museum faces: u runs along the one, v along the other.
pub(super) const MIDDLE: (f64, f64) = (37.333483, -121.922874);
pub(super) const ALONG: f64 = 136.2;
pub(super) const FRONT: f64 = ALONG + 90.0;
pub(super) const PARK: Frame = Frame {
    origin: [0.0, 0.0],
    bearing: ALONG,
};

/// Pale plaster scored into big blocks.
const WALL: Finish = Finish::Panels {
    rgb: 0xE4DED2,
    size: [2.4, 1.2],
    joint: 0.02,
    tone: 0.14,
};
pub(super) const PLAIN: Finish = Finish::Paint(0xE8E3D8, 0.85, 0.0);
pub(super) const FLAT: Finish = Finish::Deck(0);
pub(super) const BLUE: Finish = Finish::Paint(0x24407C, 0.6, 0.0);
pub(super) const GOLD: Finish = Finish::Paint(0xB58E3E, 0.35, 0.6);
const RELIEF: Finish = Finish::Ink {
    rgb: 0xB9B2A4,
    under: 0xE4DED2,
    rough: 0.9,
    metal: 0.0,
};
const SHADE: Finish = Finish::Stucco(0xA79F93);
const CONCRETE: Finish = Finish::Paint(0xA39A8A, 0.95, 0.0);
const SEAM: Finish = Finish::Paint(0x5E4A22, 0.6, 0.3);
const RAM: Finish = Finish::Paint(0xEFEDE6, 0.8, 0.0);
const LETTER: Finish = Finish::Ink {
    rgb: 0xF2F0E8,
    under: 0x24407C,
    rough: 0.6,
    metal: 0.0,
};

/// Half the front's length, half the museum's depth, and the portico: half
/// its width and where its back wall stands.
const HALF: f64 = 20.45;
const DEEP: f64 = 13.1;
const PORCH: f64 = 7.7;
const BACK: f64 = 5.2;
const FLOOR: f64 = 0.9;
const BEAM: f64 = 6.9;
const TOP: f64 = 8.75;

/// An Egyptian cornice: a roll, and over it a hollow that flares out to a
/// flat lip whose top is `top` m up.
pub(super) fn cavetto(s: &mut Shapes, outline: &[[f64; 2]], top: f64) {
    for ([low, high], out) in [
        ([1.12, 0.95], 0.12),
        ([0.75, 0.5], 0.12),
        ([0.5, 0.27], 0.27),
        ([0.27, -0.04], 0.5),
    ] {
        let ring = inset(outline, -out);
        s.extrude(&ring, top - low, top - high, PLAIN, FLAT);
    }
}

fn build(kit: &mut Kit) {
    walls(kit);
    let [front, back] = [DEEP - 1.0, BACK + 1.4];
    for u in [-6.8, -4.85, -2.9, 2.9, 4.85, 6.8] {
        column(kit, [u, front], 0.62);
        column(kit, [u, back], 0.5);
    }
    for u in [-6.8, 6.8] {
        column(kit, [u, (front + back) / 2.0], 0.5);
    }
    approach(kit);
}

/// The walls round the portico, its beams about an opening to the sky, and
/// the cornice along every side.
fn walls(kit: &mut Kit) {
    let outer = PARK.block([-HALF, HALF], [-DEEP, DEEP]);
    let b = &mut kit.body;
    b.extrude(
        &PARK.block([-HALF, HALF], [-DEEP, BACK]),
        0.0,
        TOP,
        WALL,
        FLAT,
    );
    for u in [[-HALF, -PORCH], [PORCH, HALF]] {
        b.extrude(&PARK.block(u, [BACK, DEEP]), 0.0, TOP, WALL, FLAT);
    }
    let porch = PARK.block([-PORCH, PORCH], [BACK, DEEP + 0.9]);
    b.extrude(&porch, 0.0, FLOOR, CONCRETE, CONCRETE);
    for (u, v) in [
        ([-PORCH, PORCH], [DEEP - 2.0, DEEP]),
        ([-PORCH, PORCH], [BACK, BACK + 2.6]),
        ([-PORCH, -5.6], [BACK + 2.6, DEEP - 2.0]),
        ([5.6, PORCH], [BACK + 2.6, DEEP - 2.0]),
    ] {
        b.extrude(&PARK.block(u, v), BEAM, TOP, PLAIN, FLAT);
    }
    // Each band straddles the wall: twice as deep as it stands out.
    for (low, high, out) in [
        (1.12, 0.97, 0.1),
        (0.72, 0.5, 0.12),
        (0.5, 0.27, 0.27),
        (0.27, -0.04, 0.5),
    ] {
        bands(b, &outer, [TOP - low, TOP - high], 2.0 * out, -out, PLAIN);
    }
    kit.solid(&outer);
    // The back wall in the portico's shade, its gold doors under a lintel.
    let f = &mut kit.fine;
    let wall = PARK.wall([PORCH, BACK], [-PORCH, BACK]);
    wall.pane(f, PORCH, FLOOR, [2.0 * PORCH, BEAM - FLOOR], SHADE);
    let door = |by: f64| {
        let [x, z] = wall.at(PORCH, by);
        [x, 0.0, z]
    };
    let sheet = |w: f64, y0: f64, y1: f64| [[-w, y0], [w, y0], [w, y1], [-w, y1]];
    f.pane(&sheet(1.9, FLOOR, 5.2), door(0.07), FRONT, SEAM);
    f.pane(&sheet(1.6, FLOOR, 4.5), door(0.09), FRONT, GOLD);
    let bars = [
        [[0.0, FLOOR], [0.0, 4.5]],
        [[-0.8, FLOOR], [-0.8, 4.5]],
        [[0.8, FLOOR], [0.8, 4.5]],
        [[-1.6, 2.6], [1.6, 2.6]],
    ];
    f.strokes(door(0.11), FRONT, &bars, 0.05, SEAM);
    f.door_drawn([door(0.0)[0], FLOOR, door(0.0)[2]], FRONT, 3.2);
    // The carved frieze under the cornice: reeds in a row.
    let mut signs = vec![[[-20.2, TOP - 0.86], [20.2, TOP - 0.86]]];
    for k in 0..100 {
        let u = -20.0 + 0.404 * f64::from(k);
        let foot = if k % 3 == 0 { 1.75 } else { 1.6 };
        signs.push([[u, TOP - foot], [u, TOP - 1.3]]);
    }
    let [x, z] = PARK.at(0.0, DEEP + 0.02);
    f.strokes([x, 0.0, z], FRONT, &signs, 0.07, RELIEF);
}

/// A column like a bundle of papyrus, `r` m through the middle of its
/// shaft: a blue foot, blue leaves up from it, a shaft that swells and
/// narrows to its bands, blue tips over them, and a blue block under the
/// beam.
fn column(kit: &mut Kit, at: [f64; 2], r: f64) {
    let c = PARK.at(at[0], at[1]);
    let b = &mut kit.body;
    b.turned(
        c,
        &[[r * 1.15, FLOOR], [r * 1.15, FLOOR + 0.28]],
        8,
        FRONT,
        BLUE,
    );
    let shaft = [
        [0.72, 0.28],
        [0.98, 0.8],
        [0.98, 1.7],
        [0.8, 4.2],
        [0.92, 4.3],
        [0.92, 4.55],
        [0.84, 4.6],
        [1.04, 5.0],
        [0.78, 5.72],
    ]
    .map(|[w, y]| [w * r, FLOOR + y]);
    b.turned(c, &shaft, 8, FRONT, PLAIN);
    b.extrude(
        &rect(c, [r * 1.75, r * 1.75], FRONT),
        FLOOR + 5.7,
        BEAM,
        BLUE,
        BLUE,
    );
    kit.posts(&[c], r);
    let f = &mut kit.fine;
    for k in 0..8 {
        let way = FRONT + 45.0 * f64::from(k);
        // The middle of a side stands inside the corners' circle.
        let out = dir(way) * (r * 0.98 * 0.924 + 0.02);
        let p = [c[0] + out.x, 0.0, c[1] + out.y];
        let w = r * 0.3;
        let leaf = |low: f64, tip: f64| [[-w, FLOOR + low], [w, FLOOR + low], [0.0, FLOOR + tip]];
        f.pane(&leaf(0.5, 1.75), p, way, BLUE);
        f.pane(&leaf(4.65, 5.5), p, way, BLUE);
        let out = dir(way) * (r * 0.86 * 0.924 + 0.02);
        let tick = [[[0.0, FLOOR + 3.4], [0.0, FLOOR + 4.15]]];
        f.strokes([c[0] + out.x, 0.0, c[1] + out.y], way, &tick, r * 0.2, BLUE);
    }
}

/// The ramp between low walls, the rams on their plinths, and the sign.
fn approach(kit: &mut Kit) {
    let b = &mut kit.body;
    let ramp = PARK.block([-1.7, 1.7], [DEEP + 0.8, 22.0]);
    b.sloped(&ramp, 0.0, [0.02, FLOOR], ALONG - 90.0, CONCRETE, CONCRETE);
    for u in [[-2.2, -1.7], [1.7, 2.2]] {
        b.extrude(
            &PARK.block(u, [DEEP + 0.8, 18.0]),
            0.0,
            FLOOR + 0.35,
            PLAIN,
            PLAIN,
        );
        b.extrude(&PARK.block(u, [18.0, 22.0]), 0.0, 0.55, PLAIN, PLAIN);
    }
    // A ram lying down, seen from the street, its head toward `side`: the
    // rams on either side look at the ramp.
    let ram = |side: f64| {
        [
            [-1.35, 0.0],
            [1.3, 0.0],
            [1.3, 0.22],
            [0.95, 0.3],
            [1.0, 0.75],
            [1.35, 0.85],
            [1.3, 1.1],
            [1.0, 1.4],
            [0.7, 1.42],
            [0.45, 1.15],
            [0.3, 0.88],
            [-0.8, 0.85],
            [-1.25, 0.6],
        ]
        .map(|[u, y]| [u * side, y + 1.15])
    };
    for side in [-1.0, 1.0] {
        for k in 0..4 {
            let at = PARK.at(side * 11.4, 15.0 + 1.75 * f64::from(k));
            let b = &mut kit.body;
            b.extrude(&rect(at, [3.0, 1.0], ALONG), 0.0, 1.15, CONCRETE, CONCRETE);
            b.upright(&ram(-side), [at[0], 0.0, at[1]], FRONT, 0.62, RAM);
        }
        kit.solid(&PARK.block([side * 11.4 - 1.5, side * 11.4 + 1.5], [14.5, 20.8]));
    }
    let [x, z] = PARK.at(-19.5, 21.0);
    let f = &mut kit.fine;
    f.extrude(&rect([x, z], [5.6, 0.25], ALONG), 0.5, 2.9, BLUE, BLUE);
    let out = dir(FRONT) * 0.15;
    for (text, y, size) in [
        ("ROSICRUCIAN", 2.15, 0.5),
        ("EGYPTIAN MUSEUM", 1.5, 0.38),
        ("PLANETARIUM", 0.9, 0.38),
    ] {
        f.weighted_letters([x + out.x, y, z + out.y], FRONT, text, size, 0.15, LETTER);
    }
    for u in [-21.6, -17.4] {
        let post = rect(PARK.at(u, 21.0), [0.2, 0.2], ALONG);
        f.extrude(&post, 0.0, 0.6, BLUE, BLUE);
    }
}
