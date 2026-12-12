//! Washington Square Hall, built in 1932 as San José State's science
//! building, on South 4th Street north of Uchida Hall: an L of two
//! two-storey arms of white stucco on a red-brick base, under red tile roofs
//! that slope up from every eave to a flat top. Large steel-sash windows in
//! pairs run along both floors; the door on 4th Street is a round arch in a
//! band of blue tile between two lanterns, up a short flight of brick
//! steps; a lower pavilion under its own tile roof stands out toward Uchida
//! Hall.
//!
//! Sources: the outline is OpenStreetMap's way 25774768, 13.5 m tall with
//! two floors (© OpenStreetMap contributors, ODbL), simplified to half a
//! meter; the roofs' slopes and flat tops are from the USGS National
//! Agriculture Imagery Program's photograph (public domain). San José State
//! University's history timeline gives the groundbreaking of 1932. The rest
//! is by eye from the photograph "Washington Square Hall 1 2016-08-30" on
//! Wikimedia Commons, for shape and color only.

use super::kit::{arch, bearing, dir, inset, rect, Finish, Kit, Room, Shapes};
use super::{Landmark, Replace};
use bevy::math::DVec2;

pub const WASHINGTON_SQUARE_HALL: Landmark = Landmark {
    name: "Washington Square Hall",
    // On the west arm, 24 m west of the middle of the outline: the map has
    // the hall and the Science Building as one outline, under the Science
    // Building's name, in the tile of that outline's middle.
    at: (37.3341455, -121.8843672),
    replaces: &[
        Replace::Named("Science Building"),
        Replace::Named("Washington Square Hall"),
    ],
    bounds: [[-28.0, -1.5, -45.0], [66.0, 15.0, 22.0]],
    build,
};

/// White stucco, a little grey so the sun does not burn it out.
const STUCCO: Finish = Finish::Paint(0xE4E0D6, 0.9, 0.0);
const BRICK: Finish = Finish::Paint(0x7E5A4E, 0.85, 0.0);
const TILE: Finish = Finish::Tile(0xA8604E);
/// The sashes' glass, onto classrooms.
const GLASS: Finish = Finish::Glass {
    room: Room::Classroom,
    tint: 0x2A3134,
    floor: 4.0,
    ground: 5.8,
};
/// The grey-green steel of the window sashes.
const SASH: Finish = Finish::Paint(0x5E6B63, 0.5, 0.3);
/// The blue tile round the door.
const BLUE: Finish = Finish::Paint(0x2F5A8A, 0.4, 0.0);
const GOLD: Finish = Finish::Paint(0xC9A247, 0.4, 0.3);
const DARK: Finish = Finish::Paint(0x2A2522, 0.7, 0.0);
/// The cast stone of the balconet, and its carved lettering.
const STONE: Finish = Finish::Paint(0xD6D0C2, 0.85, 0.0);
const CARVING: Finish = Finish::Paint(0x8E877A, 0.9, 0.0);
/// The lanterns' frosted glass.
const LANTERN: Finish = Finish::Paint(0xE6DCB8, 0.4, 0.0);
/// The pale grey membrane of the flat roofs.
const ROOF: Finish = Finish::Paint(0xC4C5C1, 0.9, 0.0);

/// The bearing of the south arm, toward 10th Street.
const EAST: f64 = 59.2;
const SOUTH: f64 = EAST + 90.0;
const WEST: f64 = EAST + 180.0;
const NORTH: f64 = EAST - 90.0;

/// The top of the brick base, the eaves and the flat top of the roofs.
const BASE: f64 = 1.6;
const EAVE: f64 = 9.8;
const TOP: f64 = 13.47;
/// How far the roofs slope in from their eaves.
const RUN: f64 = 7.0;
/// The sills and heads of the windows on each floor.
const FLOORS: [[f64; 2]; 2] = [[2.0, 4.8], [6.0, 8.6]];

/// The L as [a, b]: a m toward 10th Street, b toward San Fernando Street,
/// from the middle; the low tail at its north end, toward the Science
/// Building; and the pavilion toward Uchida Hall.
const L: [[f64; 2]; 6] = [
    [-28.8, -17.7],
    [38.8, -17.7],
    [38.8, 5.3],
    [-5.6, 5.3],
    [-5.6, 26.4],
    [-28.8, 26.4],
];
const TAIL_A: [f64; 2] = [-19.5, -5.6];
const TAIL_B: [f64; 2] = [26.4, 37.0];
const PAVILION_A: [f64; 2] = [-0.6, 15.4];
const PAVILION_B: [f64; 2] = [-22.9, -17.7];
/// Where the door on 4th Street is along the west face, in one of its bays.
const DOOR: f64 = 2.5;
/// How far the middle of the outline is east of the landmark's point.
const MIDDLE: f64 = 24.0;

/// The point `a` m toward 10th Street and `b` m toward San Fernando Street
/// from the middle of the outline.
fn p(a: f64, b: f64) -> [f64; 2] {
    let v = dir(EAST) * (a + MIDDLE) + dir(NORTH) * b;
    [v.x, v.y]
}

fn block([a0, a1]: [f64; 2], [b0, b1]: [f64; 2]) -> Vec<[f64; 2]> {
    rect(
        p((a0 + a1) / 2.0, (b0 + b1) / 2.0),
        [a1 - a0, b1 - b0],
        EAST,
    )
}

fn build(kit: &mut Kit) {
    let l: Vec<[f64; 2]> = L.iter().map(|&[a, b]| p(a, b)).collect();
    let tail = block(TAIL_A, TAIL_B);
    let pavilion = block(PAVILION_A, PAVILION_B);
    let b = &mut kit.body;
    for (outline, top) in [(&l, EAVE), (&tail, 11.0), (&pavilion, 7.6)] {
        b.extrude(outline, 0.0, BASE, BRICK, BRICK);
        b.extrude(&inset(outline, 0.08), BASE - 0.1, top, STUCCO, ROOF);
    }
    flat_topped_hip(b, &inset(&l, -0.5), [EAVE - 0.05, TOP], RUN, TILE);
    let [pa, pb] = [PAVILION_A, PAVILION_B];
    b.roof(
        p((pa[0] + pa[1]) / 2.0, (pb[0] + pb[1]) / 2.0),
        [pa[1] - pa[0] + 0.8, pb[1] - pb[0] + 0.8],
        EAST,
        [7.55, 9.6],
        true,
        [TILE, STUCCO],
    );
    for outline in [&l, &tail, &pavilion] {
        kit.solid(outline);
        // The brick base's cap, a course standing out of it.
        kit.fine.extrude(
            &inset(outline, -0.05),
            BASE - 0.08,
            BASE + 0.06,
            BRICK,
            BRICK,
        );
    }
    windows(kit);
    door(kit);
}

/// A tile roof over `outline` sloping up `run` m in from each eave to a
/// flat top, `[eave, top]` m up: a slab over each side, mitred at the
/// corners, and a deck in the middle.
// The kit's hipped roofs always rise to a ridge; this belongs beside them.
fn flat_topped_hip(
    s: &mut Shapes,
    outline: &[[f64; 2]],
    [eave, top]: [f64; 2],
    run: f64,
    tile: Finish,
) {
    let inner = inset(outline, run);
    let n = outline.len();
    for k in 0..n {
        let j = (k + 1) % n;
        let side = [outline[k], outline[j], inner[j], inner[k]];
        // The slope rises square to its eave, toward the flat top.
        let edge = bearing(outline[k], outline[j]);
        let toward = DVec2::from(inner[k]) - DVec2::from(outline[k]);
        let up = if dir(edge + 90.0).dot(toward) > 0.0 {
            edge + 90.0
        } else {
            edge - 90.0
        };
        s.slab(&side, [eave, top], up, 0.3, tile);
    }
    s.extrude(&inner, eave, top - 0.02, STUCCO, ROOF);
}

/// Paired steel-sash windows about every 3.7 m along each face, on both
/// floors, but where the door and the pavilion are.
fn windows(kit: &mut Kit) {
    let f = &mut kit.fine;
    // Each face: its ends [a, b] and the way it faces.
    let faces = [
        ([-28.8, -17.7], [-28.8, 26.4], WEST),
        ([-28.8, -17.7], [38.8, -17.7], SOUTH),
        ([38.8, -17.7], [38.8, 5.3], EAST),
        ([-5.6, 5.3], [38.8, 5.3], NORTH),
        ([-5.6, 5.3], [-5.6, 26.4], EAST),
        ([-28.8, 26.4], [-19.5, 26.4], NORTH),
    ];
    for (start, end, facing) in faces {
        let (s, e) = (DVec2::from(start), DVec2::from(end));
        let length = s.distance(e);
        let bays = (length / 3.7).round().max(1.0) as usize;
        for k in 0..bays {
            let q = s.lerp(e, (k as f64 + 0.5) / bays as f64);
            let [a, b] = q.to_array();
            // The pavilion and the door's bay hide both floors.
            let at_door = facing == WEST && (b - DOOR).abs() < 3.0;
            let at_pavilion =
                facing == SOUTH && (PAVILION_A[0] - 1.5..PAVILION_A[1] + 1.5).contains(&a);
            if at_door || at_pavilion {
                continue;
            }
            for floor in FLOORS {
                sash(f, [a, b], facing, floor);
            }
            // A cast stone sill under each ground-floor pair.
            let [x, _, z] = on([a, b], facing, 0.08);
            let ledge = rect([x, z], [2.7, 0.26], facing + 90.0);
            f.extrude(
                &ledge,
                FLOORS[0][0] - 0.16,
                FLOORS[0][0] - 0.04,
                STONE,
                STONE,
            );
        }
    }
    // The pavilion's own windows, toward Uchida Hall.
    for a in [2.5, 7.4, 12.3] {
        sash(f, [a, PAVILION_B[0]], SOUTH, [2.0, 5.6]);
    }
}

/// The wall point at `at` [a, b], `out` m along `facing`.
fn on([a, b]: [f64; 2], facing: f64, out: f64) -> [f64; 3] {
    let q = DVec2::from(p(a, b)) + dir(facing) * out;
    [q.x, 0.0, q.y]
}

/// A pair of steel sashes 2.4 m wide from `sill` to `head`: dark glass
/// with a mullion between them and a transom two thirds of the way up.
fn sash(f: &mut Shapes, at: [f64; 2], facing: f64, [sill, head]: [f64; 2]) {
    let pane = rect([0.0, (sill + head) / 2.0], [2.4, head - sill], 90.0);
    f.upright(&pane, on(at, facing, 0.0), facing, 0.12, GLASS);
    let [x, _, z] = on(at, facing, 0.07);
    f.bar([x, sill, z], [x, head, z], 0.12, SASH);
    let side = dir(facing + 90.0) * 1.2;
    let y = sill + (head - sill) * 0.66;
    f.bar(
        [x - side.x, y, z - side.y],
        [x + side.x, y, z + side.y],
        0.1,
        SASH,
    );
}

/// The door on 4th Street, in a bay standing a little out of the wall: a
/// round-headed opening in a band of blue tile edged in gold between two
/// lanterns, under a stone balconet whose bracket is carved NATURAL
/// SCIENCE, and five brick steps up to it between low cheek walls.
fn door(kit: &mut Kit) {
    // The bay's face, 0.4 m out of the west wall.
    let a = L[0][0] - 0.4;
    let at = [a, DOOR];
    let bay = block([a, L[0][0] + 0.1], [DOOR - 3.0, DOOR + 3.0]);
    let b = &mut kit.body;
    b.extrude(&bay, 0.0, BASE, BRICK, BRICK);
    b.extrude(&inset(&bay, 0.08), BASE - 0.1, EAVE, STUCCO, ROOF);
    for k in 0..5 {
        let out = 2.2 - 0.44 * f64::from(k);
        let step = block([a - out, a + 0.1], [DOOR - 1.9, DOOR + 1.9]);
        b.extrude(&step, 0.0, 0.22 * f64::from(k + 1), BRICK, BRICK);
    }
    for side in [-2.2, 2.2] {
        let cheek = block([a - 2.2, a + 0.1], [DOOR + side - 0.3, DOOR + side + 0.3]);
        b.extrude(&cheek, 0.0, 1.4, BRICK, BRICK);
    }
    kit.solid(&bay);
    kit.solid(&block([a - 2.2, a], [DOOR - 2.5, DOOR + 2.5]));

    let f = &mut kit.fine;
    f.upright(
        &arch(3.0, [1.1, 3.4], 1.5),
        on(at, WEST, 0.02),
        WEST,
        0.1,
        GOLD,
    );
    f.upright(
        &arch(2.8, [1.1, 3.4], 1.4),
        on(at, WEST, 0.05),
        WEST,
        0.1,
        BLUE,
    );
    f.upright(
        &arch(2.2, [1.1, 3.4], 1.1),
        on(at, WEST, 0.08),
        WEST,
        0.1,
        DARK,
    );
    let [x, _, z] = on(at, WEST, 0.08);
    f.door_drawn([x, 1.1, z], WEST, 2.2);
    let [x, _, z] = on([a - 2.2, DOOR], WEST, 0.0);
    f.steps_foot([x, z], WEST, 3.8);
    for side in [-1.9, 1.9] {
        // A lantern of pale glass in a dark cage, on a bracket.
        let lamp = on([a, DOOR + side], WEST, 0.4);
        let wall = on([a, DOOR + side], WEST, 0.0);
        f.bar([wall[0], 3.1, wall[2]], [lamp[0], 3.1, lamp[2]], 0.06, DARK);
        f.extrude(
            &rect([lamp[0], lamp[2]], [0.3, 0.3], EAST),
            3.15,
            3.65,
            LANTERN,
            DARK,
        );
        f.extrude(
            &rect([lamp[0], lamp[2]], [0.38, 0.38], EAST),
            3.65,
            3.8,
            DARK,
            DARK,
        );
        // A rail down each side of the steps.
        let top = on([a - 0.1, DOOR + side * 0.95], WEST, 0.0);
        let foot = on([a - 2.1, DOOR + side * 0.95], WEST, 0.0);
        f.bar([top[0], 2.05, top[2]], [foot[0], 1.0, foot[2]], 0.05, DARK);
        f.bar([foot[0], 0.1, foot[2]], [foot[0], 1.0, foot[2]], 0.05, DARK);
    }
    // The balconet on two brackets, the carving between them, and the
    // window behind it.
    let [x, _, z] = on(at, WEST, 0.45);
    f.extrude(&rect([x, z], [0.9, 3.0], EAST), 5.6, 6.7, STONE, STONE);
    for side in [-1.3, 1.3] {
        let [x, _, z] = on([a, DOOR + side], WEST, 0.3);
        f.extrude(&rect([x, z], [0.6, 0.4], EAST), 4.9, 5.6, STONE, STONE);
    }
    let [x, _, z] = on(at, WEST, 0.02);
    f.letters([x, 5.05, z], WEST, "NATURAL SCIENCE", 0.2, CARVING);
    sash(f, at, WEST, [6.7, 8.8]);
}
