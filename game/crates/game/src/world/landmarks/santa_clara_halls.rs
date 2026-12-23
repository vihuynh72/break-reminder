//! The halls round the mission at Santa Clara University, one style from
//! 1912 to today: cream stucco, low roofs of clay tile on deep dark eaves,
//! arched ground floors and brown window frames. Here are the four a
//! visitor knows: Nobili Hall (1930) with its open bell tower, O'Connor
//! Hall and Saint Joseph's Hall (1912) with their curved mission gables,
//! and the Ricard Memorial Observatory (1928) under its silver dome; and
//! the parts every hall of the campus is made with.
//!
//! Sources: the outlines are OpenStreetMap's ways 157782145 and 220822973
//! (Nobili Hall and the low lodge by it), 211301179, 157782273 and
//! 157782257 (© OpenStreetMap contributors, ODbL), all square to one
//! bearing within a degree. The tops are Santa Clara County's building
//! heights: 25.1, 16.0, 15.8 and 14.8 m; the floors, windows and colors are
//! by eye from photographs on Wikimedia Commons (categories "Nobili Hall",
//! "O'Connor Hall", "St. Joseph's Hall" and "Ricard Observatory").

use super::kit::{arch, arch_curve, circle, dir, rect, Dome, Finish, Kit, Room};
use super::{Landmark, Replace};
use bevy::math::DVec2;

pub const NOBILI: Landmark = Landmark {
    name: "Santa Clara University, Nobili Hall",
    at: (37.348963, -121.942384),
    replaces: &[Replace::Containing(37.348963, -121.942384)],
    bounds: [[-31.0, -2.5, -40.0], [97.5, 27.0, 69.0]],
    build: nobili,
};
pub const OCONNOR: Landmark = Landmark {
    name: "Santa Clara University, O'Connor Hall",
    at: (37.349938, -121.941619),
    replaces: &[Replace::Named("O'Connor Hall")],
    bounds: [[-21.0, -2.0, -33.0], [21.0, 17.0, 33.0]],
    build: |kit| twin(kit, false),
};
pub const ST_JOSEPHS: Landmark = Landmark {
    name: "Santa Clara University, Saint Joseph's Hall",
    at: (37.348810, -121.940982),
    replaces: &[Replace::Named("Saint Joseph's Hall")],
    bounds: [[-21.0, -2.0, -33.0], [21.0, 17.5, 33.0]],
    build: |kit| twin(kit, true),
};
pub const OBSERVATORY: Landmark = Landmark {
    name: "Santa Clara University, Ricard Memorial Observatory",
    at: (37.347847, -121.941101),
    replaces: &[Replace::Named("Ricard Memorial Observatory")],
    bounds: [[-31.0, -2.0, -16.0], [30.0, 16.0, 16.0]],
    build: observatory,
};

pub(super) const WALL: Finish = Finish::Stucco(0xEEE0CA);
pub(super) const TRIM: Finish = Finish::Paint(0xFBF3E4, 0.85, 0.0);
pub(super) const TILES: Finish = Finish::Tile(0xA9603F);
/// The boards and rafters under the eaves, the balconies and the frames.
pub(super) const EAVES: Finish = Finish::Paint(0x3E2C26, 0.9, 0.0);
const DARK: Finish = Finish::Paint(0x2B2826, 0.95, 0.0);
pub(super) const BROWN: Finish = Finish::Ink {
    rgb: 0x4A302A,
    under: 0x3A3E40,
    rough: 0.8,
    metal: 0.0,
};
const WHITE: Finish = Finish::Ink {
    rgb: 0xE9E6DE,
    under: 0x4A4E50,
    rough: 0.8,
    metal: 0.0,
};
/// The dome's sheets of weathered metal.
const SILVER: Finish = Finish::Paint(0xA3A9AC, 0.5, 0.3);

pub(super) const fn glass(room: Room, floor: f32, ground: f32) -> Finish {
    Finish::Glass {
        room,
        tint: 0x39414A,
        floor,
        ground,
    }
}

/// The bearing the campus is square to: from the mission down the palms.
pub(super) const EAST: f64 = 65.7;

/// The point `u` m down the palms and `v` m to their right.
pub(super) fn at(u: f64, v: f64) -> [f64; 2] {
    (dir(EAST) * u + dir(EAST + 90.0) * v).to_array()
}

pub(super) fn block([u0, u1]: [f64; 2], [v0, v1]: [f64; 2]) -> Vec<[f64; 2]> {
    let middle = at((u0 + u1) / 2.0, (v0 + v1) / 2.0);
    rect(middle, [u1 - u0, v1 - v0], EAST)
}

/// The four faces of a block, from the one down the palms round by the
/// right: the middle of each, its bearing and its length.
pub(super) fn faces(u: [f64; 2], v: [f64; 2]) -> [(DVec2, f64, f64); 4] {
    let (cu, cv) = ((u[0] + u[1]) / 2.0, (v[0] + v[1]) / 2.0);
    let (lu, lv) = (u[1] - u[0], v[1] - v[0]);
    [
        (at(u[1], cv).into(), EAST, lv),
        (at(cu, v[1]).into(), EAST + 90.0, lu),
        (at(u[0], cv).into(), EAST + 180.0, lv),
        (at(cu, v[0]).into(), EAST + 270.0, lu),
    ]
}

/// How a hall's walls are opened: `rows` of windows from their sills to
/// their heads, m up, `width` m wide about every `bay` m, set deep in the
/// wall; the lowest row's heads round if `arched`; no windows in the faces
/// `blind` names, in the order of [`faces`].
pub(super) struct Storeys<'a> {
    pub rows: &'a [[f64; 2]],
    pub bay: f64,
    pub width: f64,
    pub arched: bool,
    pub glass: Finish,
    pub frame: Finish,
    pub blind: [bool; 4],
}

/// The walls of a block up to `top`: a slab right through it between the
/// rows of windows, and in front of the glass a pier between windows from
/// the ground up, a hair behind the slabs' faces.
pub(super) fn storeys(kit: &mut Kit, u: [f64; 2], v: [f64; 2], top: f64, walls: &Storeys) {
    /// How deep the glass stands, and the piers' faces.
    const DEEP: f64 = 0.36;
    const BACK: f64 = 0.02;
    let inner = |by: f64| block([u[0] + by, u[1] - by], [v[0] + by, v[1] - by]);
    let b = &mut kit.body;
    let last = walls.rows[walls.rows.len() - 1][1];
    b.extrude(&inner(DEEP), 0.0, last + 0.1, walls.glass, WALL);
    let mut from = 0.0;
    for &[sill, head] in walls.rows {
        b.extrude(&block(u, v), from, sill, WALL, WALL);
        from = head;
    }
    b.extrude(&block(u, v), from, top, WALL, WALL);
    for (k, (middle, facing, length)) in faces(u, v).into_iter().enumerate() {
        let right = dir(facing - 90.0);
        // The piers at the corners of two faces stop at the others' backs.
        let end = length / 2.0 - if k % 2 == 0 { BACK } else { DEEP };
        let count = if walls.blind[k] {
            0
        } else {
            ((length - 1.2) / walls.bay).floor().max(0.0) as usize
        };
        let c = |k: usize| (k as f64 - (count as f64 - 1.0) / 2.0) * walls.bay;
        let mut left = -end;
        let face = middle - dir(facing) * (DEEP + BACK) / 2.0;
        for j in 0..=count {
            let edge = if j == count {
                end
            } else {
                c(j) - walls.width / 2.0
            };
            let p = face + right * (left + edge) / 2.0;
            let pier = rect(p.to_array(), [edge - left, DEEP - BACK], facing + 90.0);
            kit.body.extrude(&pier, 0.0, last + 0.05, WALL, WALL);
            left = c(j) + walls.width / 2.0;
        }
        let f = &mut kit.fine;
        let pane = middle - dir(facing) * (DEEP - 0.02);
        let front = middle - dir(facing) * 0.05;
        let half = walls.width / 2.0;
        for j in 0..count {
            let mut bars = Vec::new();
            for &[sill, head] in walls.rows {
                let mid = (sill + head) / 2.0;
                bars.push([[c(j), sill], [c(j), head]]);
                bars.push([[c(j) - half, mid], [c(j) + half, mid]]);
            }
            f.strokes([pane.x, 0.0, pane.y], facing, &bars, 0.09, walls.frame);
            if walls.arched {
                let head = walls.rows[0][1];
                let [x, z] = (front + right * c(j)).to_array();
                let curve = arch_curve(walls.width, [head - half, half], 6);
                let mut a = vec![[-half, head]];
                a.extend(&curve[..4]);
                f.pane(&a, [x, 0.0, z], facing, WALL);
                let mut a = vec![[half, head]];
                a.extend(&curve[3..]);
                f.pane(&a, [x, 0.0, z], facing, WALL);
            }
        }
    }
}

/// A roof of tiles over a block, its eaves `over` m out, dark underneath.
pub(super) fn tiled(
    kit: &mut Kit,
    u: [f64; 2],
    v: [f64; 2],
    [eave, ridge]: [f64; 2],
    over: f64,
    hipped: bool,
) {
    let middle = at((u[0] + u[1]) / 2.0, (v[0] + v[1]) / 2.0);
    let (lu, lv) = (u[1] - u[0] + 2.0 * over, v[1] - v[0] + 2.0 * over);
    let (size, along) = if lu > lv {
        ([lu, lv], EAST)
    } else {
        ([lv, lu], EAST + 90.0)
    };
    let ends = if hipped { EAVES } else { WALL };
    kit.body
        .roof(middle, size, along, [eave, ridge], hipped, [TILES, ends]);
    // The rafters' ends and the board along them.
    let boards = rect(middle, [size[0] - 0.1, size[1] - 0.1], along);
    kit.body.extrude(&boards, eave - 0.22, eave, EAVES, EAVES);
}

/// Nobili Hall: four floors under a long tiled roof, a tiled walk along the
/// garden and a low wing with blind arches along the street, the bell tower
/// over the door, and the low lodge south of it with its walk.
fn nobili(kit: &mut Kit) {
    let (u, v) = ([-6.5, 6.5], [-37.0, 39.5]);
    let walls = Storeys {
        rows: &[[4.9, 6.5], [8.1, 9.7], [11.2, 12.8]],
        bay: 3.2,
        width: 1.1,
        arched: false,
        glass: glass(Room::Residence, 3.15, 4.6),
        frame: WHITE,
        blind: [false; 4],
    };
    storeys(kit, u, v, 14.0, &walls);
    tiled(kit, u, v, [13.95, 16.7], 0.9, true);
    kit.solid(&block([-15.5, 10.5], [-37.0, 36.3]));

    let west = block([-15.5, -6.4], [-37.0, 36.3]);
    kit.body.extrude(&west, 0.0, 6.0, WALL, WALL);
    kit.body
        .extrude(&block([-15.62, -6.4], [-37.1, 36.4]), 5.85, 6.2, TRIM, WALL);
    let f = &mut kit.fine;
    for k in 0..13 {
        let [x, z] = at(-15.52, -33.0 + 5.5 * f64::from(k));
        let blind = arch(2.7, [0.0, 3.9], 1.35);
        f.upright(&blind, [x, 0.0, z], EAST + 180.0, 0.1, TRIM);
        let slit = [[-0.4, 1.5], [0.4, 1.5], [0.4, 3.3], [-0.4, 3.3]];
        let [x, z] = at(-15.6, -33.0 + 5.5 * f64::from(k));
        f.pane(&slit, [x, 0.0, z], EAST + 180.0, DARK);
    }
    // The walk: posts, a dark back, and a roof up to the first sills.
    for [v0, v1] in [[-37.0, 7.7], [17.3, 36.3]] {
        let roof = block([6.4, 11.0], [v0, v1]);
        kit.body.slab(&roof, [2.75, 4.6], EAST + 180.0, 0.25, TILES);
        let count = ((v1 - v0) / 3.0).round();
        for k in 0..=count as usize {
            let v = v0 + 0.3 + (v1 - v0 - 0.6) * k as f64 / count;
            let post = block([9.9, 10.5], [v - 0.28, v + 0.28]);
            kit.body.extrude(&post, 0.0, 2.9, WALL, WALL);
        }
        let [x, z] = at(6.53, (v0 + v1) / 2.0);
        let half = (v1 - v0) / 2.0 - 0.3;
        let back = [[-half, 0.0], [half, 0.0], [half, 2.6], [-half, 2.6]];
        kit.fine.pane(&back, [x, 0.0, z], EAST, EAVES);
    }
    bell_tower(kit);

    // The lodge, its thick adobe walls under a broad roof, and the walk.
    for (u, v, rise) in [
        ([20.5, 35.8], [31.2, 74.0], [2.9, 6.3]),
        ([4.0, 20.6], [55.0, 74.0], [2.9, 6.3]),
        ([35.7, 72.0], [67.6, 71.6], [2.6, 3.9]),
    ] {
        kit.body.extrude(&block(u, v), 0.0, rise[0], WALL, WALL);
        tiled(kit, u, v, [rise[0] - 0.05, rise[1]], 0.8, true);
        kit.solid(&block(u, v));
    }
    for (k, (middle, facing, length)) in faces([20.5, 35.8], [31.2, 74.0]).into_iter().enumerate() {
        for j in 0..(length / 4.2) as usize {
            let r = (j as f64 + 0.5) * 4.2 - length / 2.0;
            let p = middle + dir(facing) * 0.02 + dir(facing - 90.0) * r;
            let door = if (j + k) % 3 == 0 { 0.0 } else { 0.9 };
            let hole = [[-0.6, door], [0.6, door], [0.6, 2.2], [-0.6, 2.2]];
            kit.fine.pane(&hole, [p.x, 0.0, p.y], facing, DARK);
        }
    }
}

/// The bell tower over Nobili Hall's door: a stouter foot with the arch and
/// a saint in a carved frame, pairs of windows up each side, and three open
/// arches to each face under a low tiled roof.
fn bell_tower(kit: &mut Kit) {
    let (u, v) = ([5.0, 14.3], [7.7, 17.3]);
    let grown = |by: f64| block([u[0] - by, u[1] + by], [v[0] - by, v[1] + by]);
    let b = &mut kit.body;
    b.extrude(&grown(0.0), 0.0, 23.5, WALL, WALL);
    b.extrude(&grown(0.35), 0.0, 7.4, WALL, WALL);
    b.extrude(&grown(0.16), 18.4, 18.75, TRIM, TRIM);
    b.extrude(&grown(0.12), 22.95, 23.5, TRIM, TRIM);
    tiled(kit, u, v, [23.45, 25.9], 1.0, true);
    kit.solid(&grown(0.35));
    let f = &mut kit.fine;
    for (k, (middle, facing, _)) in faces(u, v).into_iter().enumerate() {
        let on = |out: f64| {
            let p = middle + dir(facing) * out;
            [p.x, 0.0, p.y]
        };
        for r in [-2.45, 0.0, 2.45] {
            let shift = |shape: Vec<[f64; 2]>| -> Vec<[f64; 2]> {
                shape.into_iter().map(|[a, h]| [a + r, h]).collect()
            };
            let frame = shift(arch(2.2, [19.2, 21.6], 1.1));
            f.upright(&frame, on(0.03), facing, 0.12, TRIM);
            let hole = shift(arch(1.65, [19.2, 21.6], 0.825));
            f.upright(&hole, on(0.05), facing, 0.12, DARK);
            let vent = [[-0.35, 16.6], [0.35, 16.6], [0.35, 17.6], [-0.35, 17.6]];
            f.pane(&shift(vent.to_vec()), on(0.02), facing, EAVES);
        }
        // The side against the hall has none below its roof.
        let floors: &[f64] = if k == 2 { &[] } else { &[5.4, 9.2, 12.9] };
        for &sill in floors {
            for r in [-1.6, 1.6] {
                let out = if sill < 7.0 { 0.37 } else { 0.02 };
                let head = sill + 1.8;
                let pane = [
                    [r - 0.5, sill],
                    [r + 0.5, sill],
                    [r + 0.5, head],
                    [r - 0.5, head],
                ];
                let room = glass(Room::Residence, 3.7, 4.6);
                f.pane(&pane, on(out), facing, room);
                let mid = (sill + head) / 2.0;
                let bars = [[[r, sill], [r, head]], [[r - 0.5, mid], [r + 0.5, mid]]];
                f.strokes(on(out + 0.02), facing, &bars, 0.09, WHITE);
            }
        }
        if k == 0 {
            f.upright(&arch(4.0, [0.0, 3.2], 2.0), on(0.4), facing, 0.24, TRIM);
            f.upright(&arch(3.0, [0.0, 3.2], 1.5), on(0.45), facing, 0.3, DARK);
            let saint = [
                [-0.8, 5.6],
                [0.0, 5.0],
                [0.8, 5.6],
                [0.8, 8.4],
                [0.0, 9.2],
                [-0.8, 8.4],
            ];
            f.upright(&saint, on(0.3), facing, 0.6, TRIM);
        }
    }
}

/// O'Connor Hall and Saint Joseph's Hall, built as a pair: a long middle of
/// three floors under a tiled eave, the lowest arched, and at each end a
/// pavilion with a curved gable over five small arches on a dark balcony
/// or three tall ones. Saint Joseph's has two little tiled towers besides.
fn twin(kit: &mut Kit, towers: bool) {
    let (u, v) = ([-6.7, 6.7], [-20.3, 20.3]);
    let mut walls = Storeys {
        rows: &[[2.1, 4.4], [6.2, 8.0], [9.3, 10.9]],
        bay: 3.1,
        width: 1.2,
        arched: true,
        glass: glass(Room::Classroom, 3.5, 5.6),
        frame: BROWN,
        blind: [false, true, false, true],
    };
    storeys(kit, u, v, 12.0, &walls);
    tiled(kit, u, v, [11.95, 14.1], 1.1, false);
    walls.arched = false;
    walls.bay = 2.9;
    walls.width = 1.35;
    walls.rows = &[[2.1, 4.7], [6.2, 8.4]];
    for side in [-1.0, 1.0] {
        let v = [25.35 * side - 5.05, 25.35 * side + 5.05];
        let u = [-7.0, 7.0];
        walls.blind = [false, side < 0.0, false, side > 0.0];
        storeys(kit, u, v, 13.7, &walls);
        pavilion(kit, u, v, towers);
        kit.solid(&block(u, v));
        if towers {
            let (u, v) = ([-7.1, -2.6], [19.3 * side - 2.1, 19.3 * side + 2.1]);
            kit.body.extrude(&block(u, v), 11.0, 14.6, WALL, WALL);
            tiled(kit, u, v, [14.55, 16.1], 0.7, true);
            let [x, z] = at(-7.12, 19.3 * side);
            let hole = arch(0.9, [12.3, 13.3], 0.45);
            kit.fine.pane(&hole, [x, 0.0, z], EAST + 180.0, DARK);
        }
    }
    kit.solid(&block(u, v));
    // The door in the middle of each long face, in a carved frame.
    for facing in [EAST, EAST + 180.0] {
        let p = dir(facing) * 6.72;
        let f = &mut kit.fine;
        let frame = [
            [-1.7, 0.0],
            [1.7, 0.0],
            [1.7, 5.3],
            [0.9, 5.7],
            [0.7, 7.2],
            [0.0, 7.8],
            [-0.7, 7.2],
            [-0.9, 5.7],
            [-1.7, 5.3],
        ];
        f.upright(&frame, [p.x, 0.0, p.y], facing, 0.4, TRIM);
        let p = dir(facing) * 6.97;
        f.upright(
            &arch(1.9, [0.8, 3.5], 0.95),
            [p.x, 0.0, p.y],
            facing,
            0.1,
            DARK,
        );
        let steps = dir(facing) * 6.9;
        kit.body
            .flight(steps.to_array(), facing, 4.4, [0.8, 0.4], 4, TRIM);
    }
}

/// The top of an end pavilion: the curved gable to front and back with its
/// round window, and the arches under it.
fn pavilion(kit: &mut Kit, u: [f64; 2], v: [f64; 2], tall: bool) {
    let mut gable = vec![[-5.05, 13.6], [5.05, 13.6], [5.05, 14.3], [3.9, 14.45]];
    gable.extend(arch_curve(6.2, [14.7, 1.3], 8).into_iter().rev());
    gable.push([-3.9, 14.45]);
    gable.push([-5.05, 14.3]);
    for (middle, facing, length) in faces(u, v) {
        let on = |out: f64| {
            let p = middle + dir(facing) * out;
            [p.x, 0.0, p.y]
        };
        if length > 11.0 {
            // The hall's end: a plain parapet.
            let p = middle - dir(facing) * 0.25;
            let wall = rect(p.to_array(), [length - 0.02, 0.5], facing + 90.0);
            kit.body.extrude(&wall, 13.6, 14.3, WALL, WALL);
            continue;
        }
        kit.body.upright(&gable, on(-0.24), facing, 0.5, WALL);
        let f = &mut kit.fine;
        let ring = circle([0.0, 14.1], 0.55, 8);
        f.upright(&ring, on(0.03), facing, 0.1, TRIM);
        f.pane(&circle([0.0, 14.1], 0.36, 8), on(0.1), facing, DARK);
        let (count, wide, every, sill, spring) = if tall {
            (3, 1.35, 2.9, 9.5, 12.0)
        } else {
            (5, 1.05, 1.45, 9.5, 11.5)
        };
        for k in 0..count {
            let r = (f64::from(k) - f64::from(count - 1) / 2.0) * every;
            let shift = |shape: Vec<[f64; 2]>| -> Vec<[f64; 2]> {
                shape.into_iter().map(|[a, h]| [a + r, h]).collect()
            };
            let frame = shift(arch(wide + 0.36, [sill, spring], wide / 2.0 + 0.18));
            f.upright(&frame, on(0.03), facing, 0.12, TRIM);
            let hole = shift(arch(wide, [sill, spring], wide / 2.0));
            f.pane(&hole, on(0.1), facing, DARK);
        }
        if !tall {
            let floor = middle + dir(facing) * 0.5;
            let balcony =
                |deep: f64, long: f64| rect(floor.to_array(), [long, deep], facing + 90.0);
            f.extrude(&balcony(1.0, 7.9), 9.2, 9.45, EAVES, EAVES);
            let rail = [[-3.9, 10.45], [3.9, 10.45]];
            let mut bars = vec![rail];
            bars.extend((0..=26).map(|k| {
                let r = -3.9 + 0.3 * f64::from(k);
                [[r, 9.4], [r, 10.45]]
            }));
            f.strokes(on(0.98), facing, &bars, 0.07, EAVES);
        }
    }
}

/// The observatory: a drum under the great silver dome, a low wing either
/// side of it and a small dome at each end.
fn observatory(kit: &mut Kit) {
    let wing = block([-26.8, 25.7], [-2.4, 2.4]);
    kit.body.extrude(&wing, 0.0, 4.4, WALL, WALL);
    let cap = block([-26.8, 25.7], [-2.55, 2.55]);
    kit.body.extrude(&cap, 4.3, 4.6, TRIM, WALL);
    kit.solid(&wing);
    for (center, radius, base) in [
        ([0.0, 0.0], 7.6, 6.6),
        ([-26.8, -0.2], 3.0, 4.6),
        ([25.7, 0.1], 3.0, 4.6),
    ] {
        let c = at(center[0], center[1]);
        let drum = circle(c, radius, 24);
        let b = &mut kit.body;
        b.extrude(&drum, 0.0, base, WALL, WALL);
        b.extrude(
            &circle(c, radius + 0.15, 24),
            base - 0.1,
            base + 0.12,
            TRIM,
            TRIM,
        );
        let dome = Dome {
            center: c,
            radius: radius - 0.05,
            base: base + 0.1,
            rise: radius,
        };
        b.dome(&dome, SILVER);
        kit.solid(&drum);
        let f = &mut kit.fine;
        // The hatch over the slit the telescope looks through.
        let top = base + 0.1 + radius;
        let slit = rect(c, [0.55 * radius, 0.13 * radius + 0.3], EAST + 60.0);
        f.extrude(&slit, top - 0.12 * radius, top + 0.25, SILVER, SILVER);
        let count = (radius * 2.0).round();
        for k in 0..count as usize {
            let facing = EAST - 90.0 + 360.0 * (k as f64 + 0.5) / count;
            let p = DVec2::from(c) + dir(facing) * (radius + 0.02);
            let pane = [
                [-0.38, 1.2],
                [0.38, 1.2],
                [0.38, base * 0.62],
                [-0.38, base * 0.62],
            ];
            f.pane(&pane, [p.x, 0.0, p.y], facing, DARK);
        }
    }
    let f = &mut kit.fine;
    for side in [-1.0, 1.0] {
        for k in 0..5 {
            for w in [-1.0, 1.0] {
                let [x, z] = at(side * (9.8 + 3.0 * f64::from(k)), 2.42 * w);
                let pane = [[-0.4, 1.2], [0.4, 1.2], [0.4, 3.0], [-0.4, 3.0]];
                f.pane(&pane, [x, 0.0, z], EAST + 90.0 * w, DARK);
            }
        }
    }
    // The door, toward the lawn, in its carved frame.
    let [x, z] = at(0.0, -7.7);
    let frame = [[-1.7, 0.0], [1.7, 0.0], [1.7, 5.6], [-1.7, 5.6]];
    f.upright(&frame, [x, 0.0, z], EAST - 90.0, 0.5, TRIM);
    let leaf = [[-0.95, 0.7], [0.95, 0.7], [0.95, 3.8], [-0.95, 3.8]];
    f.upright(&leaf, [x, 0.0, z], EAST - 90.0, 0.6, DARK);
    kit.body
        .flight(at(0.0, -7.9), EAST - 90.0, 3.4, [0.7, 0.4], 4, TRIM);
}
