//! The way into Santa Clara University from El Camino Real: the low cream
//! walls lettered with its name either side of Palm Drive and the booth
//! between its lanes, and the newer halls along the drive, which take up
//! the mission's cream stucco, clay tile and dark eaves: Charney, Lucas and
//! Vari Halls on the right as one comes in, and on the left the admissions
//! building with its arched tower and the glass and stone wings of the
//! science campus.
//!
//! Sources: the outlines are OpenStreetMap's ways 277753518, 277753554,
//! 129370581, 484724537 and 919632676 (© OpenStreetMap contributors, ODbL),
//! as blocks square to the campus. Eaves and ridges are measured in the
//! USGS 3DEP lidar of 2020 (public domain). Windows, arches and colors are
//! by eye from photographs on Wikimedia Commons (category "Campus of Santa
//! Clara University"). No photograph fixes the walls' place at the gate:
//! they stand where the ground beside the junction is free.

use super::kit::{arch, dir, rect, Finish, Kit, Room};
use super::santa_clara_halls::{block, faces, glass, storeys, tiled, Storeys};
use super::santa_clara_halls::{BROWN, EAST, EAVES, TILES, TRIM, WALL};
use super::trim::bold;
use super::{Landmark, Replace};
use bevy::math::DVec2;

pub const GATE: Landmark = Landmark {
    name: "Santa Clara University",
    at: (37.351747, -121.937209),
    replaces: &[],
    bounds: [[-48.0, -2.5, -43.0], [10.0, 6.0, 9.0]],
    build: gate,
};
pub const VARI: Landmark = Landmark {
    name: "Santa Clara University, Vari Hall",
    at: (37.350432, -121.939309),
    replaces: &[Replace::Named("Vari Hall")],
    bounds: [[-54.0, -2.5, -51.0], [48.0, 13.0, 37.0]],
    build: vari,
};
pub const CHARNEY: Landmark = Landmark {
    name: "Santa Clara University, Charney Hall",
    at: (37.351273, -121.938533),
    replaces: &[Replace::Named("Charney Hall")],
    bounds: [[-53.0, -2.5, -57.0], [40.0, 20.0, 60.0]],
    build: |kit| {
        halls(
            kit,
            [316.0, -94.0],
            &[
                ([301.0, 332.0], [-142.0, -46.0], [13.9, 17.8]),
                ([286.0, 301.3], [-142.0, -106.0], [10.7, 10.7]),
                ([287.0, 301.3], [-79.5, -46.0], [13.7, 16.2]),
            ],
        );
    },
};
pub const LUCAS: Landmark = Landmark {
    name: "Santa Clara University, Lucas Hall",
    at: (37.351188, -121.939403),
    replaces: &[Replace::Named("Lucas Hall")],
    bounds: [[-85.0, -2.5, -45.0], [35.0, 21.0, 65.0]],
    build: |kit| {
        halls(
            kit,
            [242.0, -117.0],
            &[
                ([168.0, 216.3], [-132.4, -110.0], [14.9, 18.8]),
                ([228.0, 255.7], [-145.4, -89.0], [14.2, 17.7]),
                ([168.0, 181.0], [-110.3, -95.0], [16.6, 18.9]),
                ([215.8, 228.3], [-130.0, -95.0], [13.8, 13.8]),
            ],
        );
    },
};
pub const ADMISSION: Landmark = Landmark {
    name: "Santa Clara University, the admissions building",
    at: (37.349908, -121.938651),
    replaces: &[Replace::Named("Admission & Enrollment Services Building")],
    bounds: [[-60.0, -2.5, -32.0], [35.0, 17.0, 42.0]],
    build: admission,
};
pub const SCIENCE: Landmark = Landmark {
    name: "Santa Clara University, the science campus",
    at: (37.349223, -121.938225),
    replaces: &[Replace::Containing(37.349223, -121.938225)],
    bounds: [[-97.0, -2.5, -68.0], [50.0, 27.0, 96.0]],
    build: science,
};

const LETTERS: Finish = Finish::Paint(0x5A4632, 0.5, 0.4);
const SLATE: Finish = Finish::Paint(0x74756F, 0.85, 0.0);
const DARK: Finish = Finish::Paint(0x2B2D30, 0.95, 0.0);

/// A block of a hall: its spans down the palms and to their right, m from
/// the mission's point, and its eaves and ridge, level where it is flat.
type Wing = ([f64; 2], [f64; 2], [f64; 2]);

/// The wings of a hall, whose own point lies at `from` of the mission's:
/// floors of paired windows, under tiles or a parapet.
fn halls(kit: &mut Kit, from: [f64; 2], wings: &[Wing]) {
    for &(u, v, [eave, ridge]) in wings {
        let (u, v) = (u.map(|a| a - from[0]), v.map(|a| a - from[1]));
        let floors = (eave / 4.3).round().max(1.0);
        let floor = eave / floors;
        let rows: Vec<[f64; 2]> = (0..floors as usize)
            .map(|k| [0.28, 0.76].map(|part| floor * (k as f64 + part)))
            .collect();
        let walls = Storeys {
            rows: &rows,
            bay: 4.4,
            width: 2.3,
            arched: false,
            glass: glass(Room::Classroom, floor as f32, floor as f32),
            frame: BROWN,
            blind: [false; 4],
        };
        storeys(kit, u, v, eave, &walls);
        if ridge > eave {
            tiled(kit, u, v, [eave - 0.05, ridge], 1.2, true);
        } else {
            let cap = block([u[0] - 0.1, u[1] + 0.1], [v[0] - 0.1, v[1] + 0.1]);
            kit.body.extrude(&cap, eave - 0.1, eave + 0.6, TRIM, WALL);
        }
        kit.solid(&block(u, v));
    }
}

/// An arcade on the face toward `facing` whose middle is `face`: `count`
/// dark arches `every` m apart, `wide` m across and `tall` m to the crown.
fn arcade(kit: &mut Kit, face: DVec2, facing: f64, count: usize, [every, wide, tall]: [f64; 3]) {
    for k in 0..count {
        let r = (k as f64 - (count as f64 - 1.0) / 2.0) * every;
        let p = face + dir(facing - 90.0) * r;
        for (by, out, finish) in [(0.35, 0.06, TRIM), (0.0, 0.1, DARK)] {
            let half = wide / 2.0 + by;
            let hole = arch(2.0 * half, [0.0, tall + by - half], half);
            let q = p + dir(facing) * out;
            kit.fine
                .upright(&hole, [q.x, 0.0, q.y], facing, 0.12, finish);
        }
    }
}

/// Vari Hall: two floors along the drive behind an arcade, and lower wings
/// round a court.
fn vari(kit: &mut Kit) {
    const FROM: [f64; 2] = [215.0, -37.0];
    halls(
        kit,
        FROM,
        &[
            ([175.8, 254.0], [-45.0, -28.0], [8.6, 11.8]),
            ([175.6, 205.0], [-58.9, -44.7], [4.9, 4.9]),
            ([206.0, 251.0], [-62.0, -44.7], [6.8, 10.3]),
            ([223.0, 250.0], [-75.0, -61.7], [4.9, 4.9]),
        ],
    );
    let (u, v) = ([-39.2, 39.0], [6.0, 12.6]);
    let porch = block(u, [v[0], v[1] - 1.6]);
    kit.body.extrude(&porch, 0.0, 4.6, WALL, WALL);
    let over = block([u[0] - 0.5, u[1] + 0.5], [8.8, v[1]]);
    kit.body.slab(&over, [4.0, 5.6], EAST - 90.0, 0.25, TILES);
    let [_, (face, facing, _), ..] = faces(u, [v[0], v[1] - 1.6]);
    arcade(kit, face, facing, 13, [5.9, 3.4, 3.5]);
}

/// The admissions building: two long tiled wings either side of a square
/// tower with a great arched door and tall windows over it.
fn admission(kit: &mut Kit) {
    halls(
        kit,
        [244.0, 40.0],
        &[
            ([222.3, 270.0], [27.0, 52.0], [8.9, 11.7]),
            ([189.5, 208.2], [27.3, 41.5], [9.0, 11.6]),
        ],
    );
    let (u, v) = ([-36.0, -21.5], [-20.0, 14.6]);
    kit.body.extrude(&block(u, v), 0.0, 13.0, WALL, WALL);
    tiled(kit, u, v, [12.95, 14.9], 1.1, true);
    kit.solid(&block(u, v));
    for (face, facing, length) in faces(u, v) {
        if length > 20.0 {
            continue;
        }
        arcade(kit, face, facing, 1, [0.0, 5.6, 5.4]);
        let p = face + dir(facing) * 0.04;
        for r in [-2.6, 0.0, 2.6] {
            let pane = [
                [r - 1.0, 6.9],
                [r + 1.0, 6.9],
                [r + 1.0, 11.4],
                [r - 1.0, 11.4],
            ];
            let tall = glass(Room::Lobby, 4.3, 6.5);
            kit.fine.pane(&pane, [p.x, 0.0, p.y], facing, tall);
        }
    }
}

/// The science campus: a long hall and two wings toward the mission, tall
/// strips of blue glass between piers of stone, under wide tiled eaves.
fn science(kit: &mut Kit) {
    let blue = Finish::Glass {
        room: Room::Lab,
        tint: 0x3A6A86,
        floor: 5.0,
        ground: 5.0,
    };
    for (u, v, [eave, ridge]) in [
        ([-17.0, 17.0], [-60.3, 60.0], [21.4, 25.4]),
        ([-75.0, -16.6], [-58.0, -10.0], [16.9, 20.6]),
        ([-75.0, -16.6], [16.5, 57.0], [16.9, 20.6]),
    ] {
        let walls = Storeys {
            rows: &[[0.6, 4.4], [5.6, eave - 1.2]],
            bay: 7.2,
            width: 4.4,
            arched: false,
            glass: blue,
            frame: BROWN,
            blind: [false; 4],
        };
        storeys(kit, u, v, eave, &walls);
        tiled(kit, u, v, [eave - 0.05, ridge], 2.2, true);
        kit.solid(&block(u, v));
    }
}

/// The gate: a lettered wall between tiled piers on each side of the drive,
/// facing El Camino Real, and the booth between the lanes.
fn gate(kit: &mut Kit) {
    const STREET: f64 = 43.0;
    // `a` m along the street to the south-east and `b` m back from it.
    let at = |a: f64, b: f64| (dir(STREET + 90.0) * a - dir(STREET) * b).to_array();
    for middle in [2.0, -53.0] {
        let wall = rect(at(middle, 0.0), [14.0, 0.5], STREET + 90.0);
        kit.body.extrude(&wall, 0.0, 2.1, WALL, WALL);
        let cap = rect(at(middle, 0.0), [14.0, 0.7], STREET + 90.0);
        kit.body.extrude(&cap, 2.1, 2.25, TRIM, TRIM);
        kit.solid(&wall);
        let [x, z] = at(middle, -0.27);
        let s = &mut kit.signature;
        bold(
            s,
            [x, 0.95, z],
            STREET,
            "SANTA CLARA UNIVERSITY",
            0.72,
            LETTERS,
        );
        for side in [-7.6, 7.6] {
            let c = at(middle + side, 0.0);
            let pier = rect(c, [1.3, 1.3], STREET);
            kit.body.extrude(&pier, 0.0, 3.4, WALL, WALL);
            kit.body
                .roof(c, [1.9, 1.9], STREET, [3.4, 4.0], true, [TILES, EAVES]);
            kit.solid(&pier);
        }
    }
    let c = [-22.5, -5.4];
    let booth = rect(c, [3.2, 2.4], EAST);
    kit.body.extrude(&booth, 0.0, 2.7, WALL, WALL);
    kit.body
        .roof(c, [4.8, 4.0], EAST, [2.7, 3.7], true, [SLATE, EAVES]);
    kit.solid(&booth);
    for (turn, half, wide) in [
        (0.0, 1.6, 1.7),
        (90.0, 1.2, 2.4),
        (180.0, 1.6, 1.7),
        (270.0, 1.2, 2.4),
    ] {
        let p = DVec2::from(c) + dir(EAST + turn) * (half + 0.02);
        let w = wide / 2.0;
        let pane = [[-w, 1.0], [w, 1.0], [w, 2.2], [-w, 2.2]];
        kit.fine.pane(&pane, [p.x, 0.0, p.y], EAST + turn, DARK);
    }
}
