//! The Winchester Mystery House, 525 South Winchester Boulevard (1884 to
//! 1922): tan fish-scale shingles, dark olive timbers and red shingle roofs
//! over a dark ground floor. This is its front, toward the boulevard: two
//! steep gables side by side, one with a loggia cut into it, over a long
//! porch on paired posts; a fat round tower under a tall cone to the south,
//! a slim one to the north; an open belvedere on the corner; and white
//! finials on every peak. What stands behind is in
//! `winchester_house_wings.rs`.
//!
//! Sources: the outline is OpenStreetMap's (relation 13734358; ©
//! OpenStreetMap contributors, ODbL). The ridges, eaves, cones and flat
//! roofs are measured to about 0.2 m on the United States Geological
//! Survey's 2020 lidar survey of the county (public domain). The fronts are
//! measured on the Historic American Buildings Survey's photographs (HABS
//! CA-2107, Library of Congress, public domain) and on others on Wikimedia
//! Commons (category "Winchester Mystery House"), looked at for shape and
//! color only.

use super::kit::{band, Finish, Kit};
use super::winchester_house_towers::{corner, north_tower, south_tower};
use super::winchester_parts::{
    arched, finial, gable, sash, span, timbers, AT, BOARDS, EAST, FLAT, NORTH, OLIVE, ROOMS,
    SCALES, SHADE, SHINGLES, SOUTH, TAN, WEST, WHITE,
};
use super::{Landmark, Replace};

pub const FRONT: Landmark = Landmark {
    name: "Winchester Mystery House",
    at: AT,
    replaces: &[Replace::Containing(37.318229, -121.951000)],
    bounds: [[14.0, -2.5, -15.0], [40.0, 16.0, 32.0]],
    build,
};

const STONE: Finish = Finish::Paint(0xA08C6C, 0.95, 0.0);

fn build(kit: &mut Kit) {
    masses(kit);
    gables(kit);
    porch(kit);
    corner(kit);
    south_tower(kit);
    north_tower(kit);
    fronts(kit);
}

/// The front's blocks: a dark ground floor under a shingled second floor
/// that stands out over the porch, and what rises behind the gables.
fn masses(kit: &mut Kit) {
    let b = &mut kit.body;
    let ground = span([17.0, 33.0], [-0.6, 16.5]);
    b.extrude(&ground, 0.0, 3.6, BOARDS, FLAT);
    b.extrude(&span([17.0, 35.0], [-1.9, 12.8]), 3.4, 7.3, SCALES, FLAT);
    // The two-storey block between the front and the north tower.
    let north = span([17.0, 27.0], [-11.6, -0.6]);
    b.extrude(&north, 0.0, 3.5, BOARDS, FLAT);
    b.extrude(&span([16.8, 27.2], [-11.8, -0.6]), 3.5, 6.9, SCALES, FLAT);
    b.extrude(&span([16.6, 27.5], [-12.1, -3.0]), 6.75, 6.95, WHITE, FLAT);
    // The gable over it, end on to the street.
    b.extrude(&span([17.0, 23.5], [-7.3, -3.0]), 6.9, 9.6, SCALES, FLAT);
    gable(b, [17.0, 23.9], [-7.6, -2.9], EAST, [9.45, 11.25]);
    // The north gable's dormer, looking north.
    b.extrude(&span([27.4, 32.1], [-2.7, 1.0]), 6.9, 8.9, SCALES, FLAT);
    gable(b, [27.0, 32.5], [-3.0, 1.4], NORTH, [8.75, 11.0]);
    // The flat-topped block behind the south gable, and its cross gables.
    b.extrude(&span([17.0, 20.7], [11.0, 28.6]), 0.0, 10.1, SCALES, FLAT);
    b.extrude(&span([20.7, 24.6], [12.0, 27.3]), 0.0, 7.6, SCALES, FLAT);
    gable(b, [20.5, 24.9], [17.0, 27.7], NORTH, [7.5, 9.4]);
    b.extrude(&span([20.7, 27.4], [11.5, 19.0]), 0.0, 8.3, SCALES, FLAT);
    b.extrude(&span([20.7, 23.0], [27.3, 29.4]), 0.0, 5.5, OLIVE, FLAT);
    for outline in [ground, north, span([17.0, 27.4], [16.3, 28.6])] {
        kit.solid(&outline);
    }
}

/// The two gables toward the boulevard and the roofs between them.
fn gables(kit: &mut Kit) {
    const FACE: f64 = 35.0;
    let b = &mut kit.body;
    // The south one stops short of its face, leaving the loggia open.
    let (middle, half) = (8.45, 4.3);
    let (eave, ridge) = (7.27, 11.35);
    b.roof(
        [28.6, middle],
        [11.2, 2.0 * half],
        EAST,
        [eave, ridge],
        false,
        [SHINGLES, SCALES],
    );
    for side in [-1.0, 1.0] {
        let edge = middle + side * half;
        let z = [edge.min(middle), edge.max(middle)];
        let rise = if side > 0.0 { NORTH } else { SOUTH };
        b.slab(
            &span([34.0, FACE + 0.5], z),
            [eave, ridge],
            rise,
            0.16,
            SHINGLES,
        );
        let cheek = [
            [-half + 0.1, eave - 0.1],
            [-1.55, eave - 0.1],
            [-1.55, 9.75],
        ];
        let cheek = cheek.map(|[u, v]| [-side * u, v]);
        b.upright(&cheek, [FACE - 0.42, 0.0, middle], EAST, 0.86, SCALES);
    }
    let peak = [[-1.75, 9.55], [1.75, 9.55], [0.0, 11.2]];
    b.upright(&peak, [FACE + 0.02, 0.0, middle], EAST, 0.7, SCALES);
    b.barge(
        [FACE + 0.45, eave, middle],
        EAST,
        [half, ridge - eave],
        0.22,
        WHITE,
    );
    b.extrude(
        &span([22.9, 35.5], [middle - 0.07, middle + 0.07]),
        ridge - 0.1,
        ridge + 0.17,
        WHITE,
        WHITE,
    );
    finial(&mut kit.signature, [FACE + 0.4, ridge, middle], 1.7);

    let b = &mut kit.body;
    gable(b, [19.0, FACE + 0.5], [-2.2, 5.0], EAST, [7.73, 11.15]);
    // The roof between them, its ridge along the street.
    b.roof(
        [32.15, 4.2],
        [5.4, 5.5],
        NORTH,
        [7.7, 10.2],
        false,
        [SHINGLES, SCALES],
    );
    b.extrude(&span([32.08, 32.22], [1.6, 6.9]), 10.1, 10.37, WHITE, WHITE);
    finial(&mut kit.signature, [FACE + 0.4, 11.15, 1.4], 1.7);
    finial(&mut kit.signature, [23.8, 11.25, -5.25], 1.5);
    finial(&mut kit.signature, [29.75, 11.0, -2.9], 1.5);

    // The north gable's dormer, on brackets, under a gable of its own.
    let b = &mut kit.body;
    b.extrude(&span([34.0, 35.8], [-0.05, 2.85]), 6.25, 8.75, SCALES, FLAT);
    gable(b, [33.0, 36.15], [-0.4, 3.2], EAST, [8.55, 10.3]);
    let f = &mut kit.fine;
    for z in [0.1, 1.4, 2.7] {
        f.bar([35.05, 5.6, z], [35.7, 6.25, z], 0.16, OLIVE);
    }
    arched(f, [35.8, 7.15, 1.4], EAST, [0.95, 1.55], 0.12, WHITE);
    timbers(
        f,
        [35.8, 1.4],
        EAST,
        &[-1.4, -0.72, 0.72, 1.4],
        &[7.05, 8.6],
    );
    for u in [-1.05, 1.05] {
        sash(f, [35.8, 7.25, 1.4 + u], EAST, [0.4, 1.0], [1, 2]);
    }
    // The loggia: an arched window at its back, a balustrade before it.
    arched(f, [34.2, 7.1, middle], EAST, [0.9, 1.75], 0.14, OLIVE);
    for y in [6.95, 7.4] {
        f.bar(
            [35.3, y, middle - 1.6],
            [35.3, y, middle + 1.6],
            0.09,
            OLIVE,
        );
    }
    let rails: Vec<_> = (0..13)
        .map(|k| -1.5 + 0.25 * f64::from(k))
        .map(|u| [[u, 6.95], [u, 7.4]])
        .collect();
    f.strokes([35.31, 0.0, middle], EAST, &rails, 0.1, OLIVE);
    for u in [-2.2, 2.2] {
        let oval = |r: f64| -> Vec<[f64; 2]> {
            (0..10)
                .map(|k| f64::from(k) * std::f64::consts::TAU / 10.0)
                .map(|a| [r * 0.62 * a.sin(), 8.05 + r * a.cos()])
                .collect()
        };
        let at = |by: f64| [FACE + 0.01 + by, 0.0, middle + u];
        f.pane(&oval(0.62), at(0.02), EAST, OLIVE);
        f.pane(&oval(0.47), at(0.04), EAST, WHITE);
        f.pane(&oval(0.38), at(0.06), EAST, ROOMS);
    }
}

/// The porch: a floor on a stone foot, posts in pairs, a red pent roof
/// with two bowed bays, and a gable over the steps.
fn porch(kit: &mut Kit) {
    const EDGE: f64 = 37.4;
    const BAYS: [f64; 2] = [10.65, 1.4];
    const STEPS: f64 = 6.2;
    let floor = span([32.9, 37.3], [-2.6, 16.3]);
    let b = &mut kit.body;
    b.extrude(&floor, 0.0, 0.7, STONE, SHADE);
    kit.solid(&floor);
    let bow = |z: f64| {
        [
            [0.0, 1.5],
            [0.42, 0.95],
            [0.55, 0.0],
            [0.42, -0.95],
            [0.0, -1.5],
        ]
        .map(|[x, dz]| [EDGE + x, z + dz])
    };
    let mut edge = vec![[EDGE, 12.75]];
    edge.extend(BAYS.iter().flat_map(|&z| bow(z)));
    edge.push([EDGE, -2.6]);
    let mut roof = edge.clone();
    roof.extend([[34.8, -2.6], [34.8, 12.75]]);
    let b = &mut kit.body;
    b.slab(&roof, [3.3, 4.15], WEST, 0.12, SHINGLES);
    b.extrude(&band(&edge, 0.16), 3.08, 3.32, WHITE, WHITE);
    for z in BAYS {
        b.cone([36.3, z], 1.75, 3.55, 1.0, 10, SHINGLES);
        finial(&mut kit.signature, [36.3, 4.5, z], 1.0);
    }
    let b = &mut kit.body;
    b.roof(
        [36.4, STEPS],
        [3.0, 3.4],
        EAST,
        [3.3, 4.4],
        false,
        [SHINGLES, SCALES],
    );
    b.barge([37.9, 3.3, STEPS], EAST, [1.7, 1.1], 0.18, WHITE);
    finial(&mut kit.signature, [37.9, 4.4, STEPS], 0.9);
    let f = &mut kit.fine;
    for z in [
        15.9, 13.2, 12.4, 11.9, 9.6, 9.1, 7.5, 4.9, 2.9, 2.4, 0.2, -0.3, -2.4,
    ] {
        f.extrude(
            &span([37.0, 37.24], [z - 0.12, z + 0.12]),
            0.7,
            3.15,
            OLIVE,
            OLIVE,
        );
    }
    f.bar([37.12, 2.95, -2.4], [37.12, 2.95, 12.7], 0.14, OLIVE);
    for z in [7.5, 4.9] {
        f.extrude(
            &span([36.8, 37.5], [z - 0.35, z + 0.35]),
            0.0,
            1.35,
            STONE,
            STONE,
        );
    }
    f.flight([37.3, STEPS], EAST, 2.0, [0.7, 0.32], 4, STONE);
    // The front door and the windows either side, deep in the shade.
    f.doors([33.05, 0.7, STEPS], EAST, [1.7, 2.3], [OLIVE, ROOMS]);
    for z in [15.0, 11.9, 9.3, 3.2, 0.9] {
        sash(f, [33.0, 1.3, z], EAST, [1.1, 1.7], [2, 2]);
    }
}

/// The second floor toward the boulevard: dark timbers, tall windows, the
/// panel of keys between them, the pent roof over it, and the north bay.
fn fronts(kit: &mut Kit) {
    let b = &mut kit.body;
    let wall = span([34.0, 35.08], [-1.9, 12.6]);
    b.extrude(&wall, 4.25, 6.3, OLIVE, OLIVE);
    b.slab(
        &span([34.9, 35.95], [4.7, 12.7]),
        [6.4, 6.85],
        WEST,
        0.14,
        SHINGLES,
    );
    b.extrude(&span([35.85, 35.99], [4.7, 12.7]), 6.2, 6.42, WHITE, WHITE);
    // The bay at the north end, shingled to its sills.
    b.extrude(&span([32.0, 36.3], [-2.4, 0.4]), 3.3, 4.4, SCALES, SCALES);
    b.extrude(&span([32.0, 36.2], [-2.3, 0.3]), 4.4, 6.5, OLIVE, FLAT);
    b.slab(
        &span([31.8, 36.8], [-2.8, 0.7]),
        [6.5, 7.0],
        WEST,
        0.16,
        OLIVE,
    );
    let f = &mut kit.fine;
    sash(f, [36.2, 4.5, -1.0], EAST, [2.0, 1.75], [2, 1]);
    sash(f, [34.6, 4.5, -2.3], NORTH, [1.6, 1.75], [2, 1]);
    for (z, wide, columns) in [
        (12.15, 0.6, 1),
        (10.75, 1.25, 1),
        (6.05, 1.25, 1),
        (3.85, 1.95, 3),
        (1.6, 1.65, 2),
    ] {
        sash(f, [35.08, 4.45, z], EAST, [wide, 1.65], [columns, 1]);
    }
    let panel = [[-0.85, 4.35], [0.85, 4.35], [0.85, 6.25], [-0.85, 6.25]];
    f.pane(&panel, [35.1, 0.0, 8.45], EAST, TAN);
    let mut keys = vec![[[0.0, 4.35], [0.0, 6.25]], [[-0.85, 5.45], [0.85, 5.45]]];
    for u in [-0.43, 0.43] {
        for [x0, y0, x1, y1] in [
            [-0.22, 4.65, 0.22, 4.65],
            [-0.22, 5.15, 0.22, 5.15],
            [-0.22, 4.65, -0.22, 5.15],
            [0.22, 4.65, 0.22, 5.15],
            [-0.2, 5.65, 0.2, 6.05],
            [-0.2, 6.05, 0.2, 5.65],
        ] {
            keys.push([[u + x0, y0], [u + x1, y1]]);
        }
    }
    f.strokes([35.12, 0.0, 8.45], EAST, &keys, 0.1, OLIVE);
    // The gables' other windows.
    sash(f, [29.75, 7.3, -2.7], NORTH, [1.4, 1.4], [2, 2]);
    sash(f, [23.5, 7.6, -5.15], EAST, [1.4, 1.4], [2, 2]);
    sash(f, [22.7, 5.6, 27.3], SOUTH, [1.4, 1.5], [2, 2]);
    for x in [18.8, 22.4] {
        for (y, z) in [(1.1, -11.6), (4.4, -11.8)] {
            sash(f, [x, y, z], NORTH, [1.3, 1.6], [2, 2]);
        }
    }
}
