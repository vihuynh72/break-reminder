//! The old Campbell Union High School (1936 to 1938), now the community
//! center: a long white building of two storeys across a lawn, its red tile
//! roofs on oxblood eaves, with a curved gable over the door, a pavilion at
//! each end banded in blue and rust tile, one with a balcony; an arcade to
//! the low building beside it, and plain classroom wings behind.
//!
//! Sources: the outlines are OpenStreetMap's (ways 397565236 to 397565250;
//! © OpenStreetMap contributors, ODbL), given here as spans to a tenth of a
//! meter. Heights (eaves 9.0 m and 4.8 m, pavilions 9.5 m, wings 3.0 to
//! 7.5 m) are measured from the 2020 USGS 3DEP lidar survey of the county.
//! The front, its tiles and the colors are by eye from photographs on
//! Wikimedia Commons (category "Campbell High School"), for shape and color
//! only. The west pavilion, behind trees in every picture, repeats the east.

use super::campbell_fronts::{Face, FLAT_ROOF};
use super::kit::{inset, rect, Finish, Kit, Room, Shapes};
use super::trim::bands;
use super::{Landmark, Replace};

pub const COMMUNITY_CENTER: Landmark = Landmark {
    name: "Campbell Community Center",
    at: (37.287600, -121.951042),
    // The map runs the whole school together as one.
    replaces: &[Replace::Containing(37.287582, -121.951042)],
    bounds: [[-67.0, -2.0, -207.0], [84.0, 12.5, 24.0]],
    build,
};

pub(super) const WHITE: Finish = Finish::Stucco(0xEDEBE4);
pub(super) const TILE: Finish = Finish::Tile(0x7C4235);
pub(super) const EAVES: Finish = Finish::Paint(0x853F31, 0.7, 0.0);
pub(super) const TRIM: Finish = Finish::Paint(0xF0EEE8, 0.7, 0.0);
pub(super) const BLUE_TILE: Finish = Finish::Paint(0x5A7F7D, 0.5, 0.0);
pub(super) const RUST_TILE: Finish = Finish::Paint(0xA8684E, 0.6, 0.0);
pub(super) const STEP: Finish = Finish::Paint(0x8F4A3E, 0.85, 0.0);
const SASH: Finish = Finish::Paint(0xDDE1E2, 0.6, 0.0);
const DOOR: Finish = Finish::Paint(0x6A2420, 0.7, 0.0);
const COPPER: Finish = Finish::Paint(0x5D5A55, 0.6, 0.3);
const IRON: Finish = Finish::Paint(0x8A4A3A, 0.7, 0.1);
pub(super) const CLASS: Finish = Finish::Glass {
    room: Room::Classroom,
    tint: 0x232A30,
    floor: 4.4,
    ground: 4.6,
};
const SHADOW: Finish = Finish::Glass {
    room: Room::Service,
    tint: 0x2B2A28,
    floor: 4.0,
    ground: 4.0,
};

pub(super) const SOUTH: f64 = 180.0;
const WEST: f64 = 270.0;

/// The plan over `x` and `z`, each [from, to], clockwise.
pub(super) fn block([x0, x1]: [f64; 2], [z0, z1]: [f64; 2]) -> [[f64; 2]; 4] {
    [[x0, z0], [x1, z0], [x1, z1], [x0, z1]]
}

/// This school's walls, roofs and eaves.
pub(super) const SPANISH: [Finish; 3] = [WHITE, TILE, EAVES];

/// Walls over `plan` up to `eave` under a roof that slopes up `deep` m in
/// from its overhanging eaves to a flat top at `top`, in [walls, roof,
/// eaves].
pub(super) fn tiled(
    kit: &mut Kit,
    plan: &[[f64; 2]],
    [eave, top]: [f64; 2],
    deep: f64,
    [walls, roof, eaves]: [Finish; 3],
) {
    kit.solid(plan);
    let b = &mut kit.body;
    b.extrude(plan, 0.0, eave, walls, FLAT_ROOF);
    let (edge, crest) = (inset(plan, -0.55), inset(plan, deep));
    let n = edge.len();
    for k in 0..n {
        let j = (k + 1) % n;
        let [a, c] = [edge[k], edge[j]];
        let up = super::kit::bearing(a, c) + 90.0;
        b.slab(&[a, c, crest[j], crest[k]], [eave, top], up, 0.12, roof);
    }
    b.extrude(&crest, eave - 0.1, top, roof, FLAT_ROOF);
    bands(
        b,
        &inset(plan, -0.35),
        [eave - 0.3, eave - 0.02],
        0.35,
        -0.15,
        eaves,
    );
}

/// A pavilion over `x` and `z` under its own hipped roof.
pub(super) fn pavilion(kit: &mut Kit, x: [f64; 2], z: [f64; 2], [eave, ridge]: [f64; 2]) {
    let plan = block(x, z);
    kit.solid(&plan);
    let b = &mut kit.body;
    b.extrude(&plan, 0.0, eave, WHITE, FLAT_ROOF);
    let middle = [(x[0] + x[1]) / 2.0, (z[0] + z[1]) / 2.0];
    let size = [z[1] - z[0] + 1.2, x[1] - x[0] + 1.2];
    b.roof(middle, size, 0.0, [eave, ridge], true, [TILE, TILE]);
    bands(
        b,
        &inset(&plan, -0.35),
        [eave - 0.3, eave - 0.02],
        0.4,
        -0.15,
        EAVES,
    );
}

/// A band of glazed tile on a wall: blue between rust lines, crossed by a
/// rust zigzag.
pub(super) fn frieze(s: &mut Shapes, face: Face, x: [f64; 2], y: [f64; 2]) {
    face.block(s, x, y, [-0.1, 0.05], BLUE_TILE);
    let tall = y[1] - y[0];
    let count = ((x[1] - x[0]) / tall).round().max(1.0) as u32;
    let step = (x[1] - x[0]) / f64::from(2 * count);
    let mut lines = vec![
        [[x[0], y[0] + 0.05], [x[1], y[0] + 0.05]],
        [[x[0], y[1] - 0.05], [x[1], y[1] - 0.05]],
    ];
    for k in 0..2 * count {
        let u = x[0] + step * f64::from(k);
        let ends = [y[0] + 0.12, y[1] - 0.12];
        let [a, b] = if k % 2 == 0 { ends } else { [ends[1], ends[0]] };
        lines.push([[u, a], [u + step, b]]);
    }
    s.strokes(face.p(0.0, 0.0, 0.07), face.facing, &lines, 0.08, RUST_TILE);
}

/// A covered way over `x` and `z` with `count` arches to the south under a
/// tiled roof.
pub(super) fn arcade(kit: &mut Kit, x: [f64; 2], z: [f64; 2], count: u32) {
    let plan = block(x, z);
    kit.solid(&plan);
    let (long, wide) = (x[1] - x[0], z[1] - z[0]);
    let b = &mut kit.body;
    b.extrude(&plan, 0.0, 3.5, WHITE, FLAT_ROOF);
    let middle = [(x[0] + x[1]) / 2.0, (z[0] + z[1]) / 2.0];
    b.roof(
        middle,
        [long, wide + 1.0],
        90.0,
        [3.45, 4.6],
        false,
        [TILE, WHITE],
    );
    let face = Face {
        left: [x[0], z[1]],
        facing: SOUTH,
    };
    let bay = long / f64::from(count);
    for k in 0..count {
        let at = [bay * (f64::from(k) + 0.5), 0.0, 1.9];
        let arch = [(bay - 0.7).min(2.4), (bay - 0.7).min(2.4) / 2.0, 0.0];
        face.arched(kit, at, arch, 1, [SHADOW, TRIM, TRIM]);
    }
}

fn build(kit: &mut Kit) {
    main_building(kit);
    let front = Face {
        left: [-14.5, 13.2],
        facing: SOUTH,
    };
    entrance(kit, front, 19.9);
    windows(kit, front);
    for (x, balcony) in [([-23.2, -14.5], 18.8), ([14.4, 21.3], 16.6)] {
        end(kit, x, balcony);
    }
    arcade(kit, [26.0, 42.4], [1.0, 5.8], 5);
    low_building(kit);
    wings(kit);
}

fn main_building(kit: &mut Kit) {
    let plan = [
        [-23.2, -6.3],
        [26.2, -6.3],
        [26.2, 9.5],
        [14.4, 9.5],
        [14.4, 13.2],
        [-14.5, 13.2],
        [-14.5, 9.5],
        [-23.2, 9.5],
    ];
    tiled(kit, &plan, [9.0, 10.5], 3.5, SPANISH);
    pavilion(kit, [-23.2, -14.5], [3.0, 18.8], [9.5, 11.1]);
    pavilion(kit, [14.4, 21.3], [3.0, 16.6], [9.5, 11.0]);
    // The blank end past the east pavilion, and the west side's windows.
    let east = Face {
        left: [21.3, 9.5],
        facing: SOUTH,
    };
    east.window(kit, [2.6, 1.7], [0.7, 0.9], [2, 2], [CLASS, IRON]);
    let west = Face {
        left: [-23.2, -6.3],
        facing: WEST,
    };
    for x in [3.5, 8.0, 14.0, 20.0] {
        for y in [1.2, 5.6] {
            west.window(kit, [x, y], [2.8, 2.5], [3, 3], [CLASS, SASH]);
        }
    }
}

/// The front's sashes between the pavilions, upstairs and down, and the bay
/// window with its dark metal hood by the east one.
fn windows(kit: &mut Kit, front: Face) {
    for (x, lights) in [
        (2.6, 3),
        (7.0, 3),
        (11.4, 3),
        (15.6, 3),
        (23.6, 2),
        (27.1, 3),
    ] {
        let wide = 1.12 * f64::from(lights);
        front.window(kit, [x, 5.6], [wide, 2.5], [lights, 3], [CLASS, SASH]);
        if x < 27.0 {
            front.window(kit, [x, 1.2], [wide, 2.7], [lights, 3], [CLASS, SASH]);
        }
    }
    let x = 26.8;
    front.block(
        &mut kit.body,
        [x - 1.6, x + 1.6],
        [0.0, 3.9],
        [-0.1, 0.75],
        IRON,
    );
    let bay = Face {
        left: [front.left[0], front.left[1] + 0.75],
        facing: SOUTH,
    };
    bay.window(kit, [x, 1.1], [2.9, 2.7], [3, 3], [CLASS, IRON]);
    let s = &mut kit.fine;
    front.awning(s, [x - 1.75, x + 1.75], [4.0, 4.9], 1.0, COPPER);
}

/// The way in: a bay standing out a little under a curved gable, three tall
/// sashes over a portal with a row of tiles and a round one, up brick steps.
fn entrance(kit: &mut Kit, front: Face, x: f64) {
    let gable = [
        [-2.15, -0.8],
        [2.15, -0.8],
        [2.15, 9.5],
        [1.7, 9.55],
        [1.6, 9.8],
        [1.1, 10.1],
        [0.5, 10.3],
        [-0.5, 10.3],
        [-1.1, 10.1],
        [-1.6, 9.8],
        [-1.7, 9.55],
        [-2.15, 9.5],
    ];
    let b = &mut kit.body;
    b.upright(&gable, front.p(x, 0.0, 0.15), SOUTH, 0.5, WHITE);
    front.block(b, [x - 1.9, x + 1.9], [0.0, 5.3], [0.2, 0.9], WHITE);
    let bay = Face {
        left: [front.left[0], front.left[1] + 0.4],
        facing: SOUTH,
    };
    let portal = Face {
        left: [front.left[0], front.left[1] + 0.9],
        facing: SOUTH,
    };
    for u in [-1.2, 0.0, 1.2] {
        bay.window(kit, [x + u, 5.7], [0.85, 2.4], [1, 3], [CLASS, SASH]);
    }
    let s = &mut kit.fine;
    s.disc(bay.p(x, 9.1, 0.02), SOUTH, 0.42, 0.1, RUST_TILE);
    s.disc(portal.p(x, 4.75, 0.02), SOUTH, 0.36, 0.1, BLUE_TILE);
    for u in [[-1.9, -0.8], [0.8, 1.9]] {
        frieze(s, portal, [x + u[0], x + u[1]], [4.45, 5.05]);
    }
    let dots: Vec<_> = (0..7)
        .map(|k| x - 0.96 + 0.32 * f64::from(k))
        .map(|u| [[u, 3.75], [u, 3.75]])
        .collect();
    s.strokes(portal.p(0.0, 0.0, 0.03), SOUTH, &dots, 0.18, BLUE_TILE);
    portal.block(s, [x - 0.85, x + 0.85], [0.7, 3.4], [-0.1, 0.04], DOOR);
    portal.window(kit, [x, 1.6], [0.9, 1.5], [2, 3], [SHADOW, DOOR]);
    let [px, _, pz] = portal.p(x, 0.0, 0.0);
    kit.fine.flight([px, pz], SOUTH, 3.4, [0.75, 0.34], 5, STEP);
}

/// The front of a pavilion over `x` at `line`: a band of tile broken by a
/// tall window under a ruffled plaster hood, a balcony before it, and two
/// slits below.
fn end(kit: &mut Kit, x: [f64; 2], line: f64) {
    let face = Face {
        left: [x[0], line],
        facing: SOUTH,
    };
    let wide = x[1] - x[0];
    let middle = wide / 2.0;
    let s = &mut kit.fine;
    frieze(s, face, [0.35, middle - 0.85], [7.4, 8.35]);
    frieze(s, face, [middle + 0.85, wide - 0.35], [7.4, 8.35]);
    face.block(
        s,
        [middle - 0.85, middle + 0.85],
        [8.35, 8.6],
        [-0.1, 0.3],
        TRIM,
    );
    for u in [0.65, wide - 0.65] {
        frieze(s, face, [u - 0.3, u + 0.3], [8.45, 9.05]);
    }
    face.window(kit, [middle, 5.1], [1.45, 3.2], [1, 4], [CLASS, SASH]);
    for u in [-0.65, 0.65] {
        face.window(kit, [middle + u, 1.3], [0.8, 1.9], [1, 1], [CLASS, SASH]);
    }
    let s = &mut kit.fine;
    let [a, b] = [middle - 1.35, middle + 1.35];
    face.block(s, [a, b], [4.75, 4.95], [0.0, 0.95], IRON);
    for y in [5.05, 5.95] {
        s.bar(face.p(a, y, 0.9), face.p(b, y, 0.9), 0.07, IRON);
        for u in [a, b] {
            s.bar(face.p(u, y, 0.0), face.p(u, y, 0.9), 0.07, IRON);
        }
    }
    let bars: Vec<_> = (0..=13)
        .map(|k| a + 2.7 * f64::from(k) / 13.0)
        .map(|u| [[u, 4.95], [u, 5.95]])
        .collect();
    s.strokes(face.p(0.0, 0.0, 0.92), SOUTH, &bars, 0.05, IRON);
}

/// The one-storey building to the east: a hipped tile roof, a porch with a
/// round tile over the way in, sashes in threes and an arcade.
fn low_building(kit: &mut Kit) {
    let plan = [
        [42.2, -32.3],
        [69.2, -32.3],
        [69.2, -21.9],
        [61.9, -21.9],
        [61.9, 7.4],
        [69.2, 7.4],
        [69.2, 18.9],
        [42.2, 18.9],
    ];
    tiled(kit, &plan, [4.8, 6.4], 3.6, SPANISH);
    let face = Face {
        left: [42.2, 18.9],
        facing: SOUTH,
    };
    let west = Face {
        left: [42.2, -32.3],
        facing: WEST,
    };
    face.window(kit, [3.4, 1.3], [3.6, 2.4], [3, 2], [CLASS, IRON]);
    for x in [4.0, 10.0, 16.0, 22.0, 28.0, 44.0, 48.5] {
        west.window(kit, [x, 1.3], [3.4, 2.4], [3, 2], [CLASS, IRON]);
    }
    face.block(&mut kit.body, [7.6, 12.0], [0.0, 5.9], [-1.0, 0.9], WHITE);
    let porch = Face {
        left: [42.2, 19.8],
        facing: SOUTH,
    };
    let s = &mut kit.fine;
    porch.block(s, [8.7, 10.9], [0.5, 3.2], [-0.1, 0.04], DOOR);
    s.disc(porch.p(9.8, 4.9, 0.02), SOUTH, 0.42, 0.1, RUST_TILE);
    for x in [[7.7, 8.7], [10.9, 11.9]] {
        frieze(s, porch, x, [5.0, 5.6]);
    }
    let [x, _, z] = porch.p(9.8, 0.0, 0.0);
    s.flight([x, z], SOUTH, 3.0, [0.5, 0.34], 4, STEP);
    for x in [14.6, 17.6, 20.6, 23.6] {
        face.arched(
            kit,
            [x, 0.5, 2.2],
            [1.9, 0.95, 0.0],
            1,
            [SHADOW, TRIM, TRIM],
        );
    }
}

/// The classroom wings behind, plain boxes with a strip of windows down
/// each long side, and the hall with a pitched roof.
fn wings(kit: &mut Kit) {
    for (x, z, top) in [
        ([-5.4, 34.5], [-37.3, -26.7], 5.4),
        ([-5.4, 50.3], [-58.4, -44.5], 3.8),
        ([-5.5, 49.3], [-82.5, -66.0], 4.7),
        ([-60.4, -11.0], [-129.4, -116.7], 4.6),
        ([-24.2, -11.3], [-116.8, -103.9], 4.6),
        ([-60.5, -4.6], [-161.6, -147.1], 3.1),
        ([-60.6, -4.6], [-183.2, -168.8], 3.0),
        ([-65.6, -10.4], [-204.3, -190.3], 3.0),
    ] {
        let plan = block(x, z);
        kit.solid(&plan);
        kit.body.extrude(&plan, 0.0, top, WHITE, FLAT_ROOF);
        let long = x[1] - x[0];
        for (left, facing) in [([x[0], z[1]], SOUTH), ([x[1], z[0]], 0.0)] {
            let face = Face { left, facing };
            let size = [long - 3.0, top - 2.2];
            face.window(kit, [long / 2.0, 1.4], size, [16, 1], [CLASS, SASH]);
        }
    }
    let hall = rect([70.9, -59.3], [41.4, 22.2], 0.0);
    kit.solid(&hall);
    kit.body.gabled(
        [70.9, -59.3],
        [41.4, 22.2],
        0.0,
        [4.7, 7.5],
        WHITE,
        FLAT_ROOF,
    );
}
