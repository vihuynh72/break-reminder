//! The Diaz Compean Student Union of San José State University, between
//! Paseo de César Chávez and the 9th Street Plaza: Ernest Kump's
//! board-formed concrete building of 1969, low and square with piers on
//! every face, and the wings Perkins and Will added from 2010 to 2016 on
//! either side of it, four floors of silver perforated metal panels over a
//! glass ground floor. The west wing reaches the Chávez paseo, its south
//! face curving in toward a patio under a long canopy lettered "STUDENT
//! UNION WEST" at the paseo, with a tall metal-clad pylon at the patio's
//! end; the east wing's north face curves toward the plaza.
//!
//! Sources: the outlines are OpenStreetMap's (way 25774831 and its parts,
//! ways 973338191 and 1460567278; © OpenStreetMap contributors, ODbL),
//! simplified to half a meter and squared to the campus grid, and the
//! height of the Kump building (9.5 m) theirs too; the wings' 19.8 m is
//! the county's. Perkins and Will's and the university's pages give the
//! dates and the cladding. The rest is by eye from photographs on Wikimedia
//! Commons (category "Student Union (San José State University)"), for
//! shape and color only.

use super::kit::{band, bearing, bow, dir, inset, rect, Finish, Kit, Room, Shapes};
use super::trim::{bands, bold, mullions};
use super::{Landmark, Replace};
use bevy::math::DVec2;

/// The Kump building and the east wing.
pub const STUDENT_UNION: Landmark = Landmark {
    name: "Diaz Compean Student Union",
    // The middle of the map's outline, in the Kump building.
    at: (37.336621, -121.880389),
    replaces: &[Replace::Named("Diaz Compean Student Union")],
    bounds: [[-45.0, -1.5, -68.0], [80.0, 21.0, 45.0]],
    build,
};

/// The west wing, its canopy and the pylon: a second landmark measured
/// from the same point, for the triangles the two wings take.
pub const STUDENT_UNION_WEST: Landmark = Landmark {
    name: "Student Union West",
    at: STUDENT_UNION.at,
    replaces: &[Replace::Named("Diaz Compean Student Union")],
    bounds: [[-135.0, -1.5, -15.0], [-9.0, 21.0, 96.0]],
    build: build_west,
};

/// The wings' silver perforated panels, and the pylon's: their rows of
/// holes read as fine dark lines.
const PANEL: Finish = Finish::Slats(0xB6BCC2, 0.4, 0.5);
/// The dark joints between the panels and the frames of doors.
const JOINT: Finish = Finish::Paint(0x50565C, 0.5, 0.5);
/// The glass of the wings' ground floors, green-grey as it reflects the
/// paseo, onto the food court and its tables.
const GLASS: Finish = Finish::Glass {
    room: Room::Dining,
    tint: 0x5D7F99,
    floor: 4.3,
    ground: WING_GROUND as f32,
};
/// Kump's board-formed concrete.
const CONCRETE: Finish = Finish::Paint(0xA9A59C, 0.9, 0.0);
/// The Kump building's darker glass, onto its lobby, and the doors'.
const DARK_GLASS: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: 0x3A4650,
    floor: 4.0,
    ground: KUMP_GROUND as f32,
};
const DOORS: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: 0x5A6670,
    floor: 4.3,
    ground: WING_GROUND as f32,
};
/// The canopy's white soffit and fascia.
const CANOPY: Finish = Finish::Paint(0xE8EAEA, 0.5, 0.1);
const SKYLIGHT: Finish = Finish::Paint(0x8A9CA8, 0.15, 0.6);
const INK: Finish = Finish::Paint(0x3A3F44, 0.5, 0.2);
const ROOF: Finish = Finish::Deck(2);

/// The bearing of the campus grid, along San Fernando Street.
const GRID: f64 = 59.1;
/// The wings' glass ground floor, how far it stands back under the
/// panels, and their roof; the pylon's top.
const WING_GROUND: f64 = 5.0;
const RECESS: f64 = 0.6;
const WING_TOP: f64 = 18.0;
const PYLON_TOP: f64 = 17.0;
/// The Kump building: its glass ground floor, its roof and the atrium's.
const KUMP_GROUND: f64 = 3.8;
const KUMP_TOP: f64 = 9.5;
const ATRIUM_TOP: f64 = 12.5;
/// The canopy: its underside, its fascia's height and its depth.
const CANOPY_AT: f64 = 4.2;
const FASCIA: f64 = 0.8;
const CANOPY_DEEP: f64 = 3.6;
/// The panels' width, between joints.
const PANEL_WIDTH: f64 = 4.5;

/// A point `u` m along the grid (east-north-east) and `v` m across it
/// (south-south-east) from the landmark's point.
fn g([u, v]: [f64; 2]) -> [f64; 2] {
    (dir(GRID) * u + dir(GRID + 90.0) * v).to_array()
}

fn map(points: &[[f64; 2]]) -> Vec<[f64; 2]> {
    points.iter().map(|&p| g(p)).collect()
}

/// The rectangle over `u` and `v`, each [from, to].
fn block([u0, u1]: [f64; 2], [v0, v1]: [f64; 2]) -> Vec<[f64; 2]> {
    rect(
        g([(u0 + u1) / 2.0, (v0 + v1) / 2.0]),
        [u1 - u0, v1 - v0],
        GRID,
    )
}

/// The west wing's curved south face, from the paseo end to the patio.
fn curve() -> Vec<[f64; 2]> {
    bow([-110.9, 8.6], [-46.9, 20.1], -2.2, 6)
}

/// The west wing, from its face on the Kump building round to the paseo
/// and back along the curve.
fn west_wing() -> Vec<[f64; 2]> {
    let mut outline = vec![
        [-29.2, -21.5],
        [-43.4, -22.0],
        [-43.5, -31.6],
        [-55.2, -32.8],
        [-128.4, -32.9],
        [-128.5, -6.0],
        [-132.6, -6.1],
        [-132.6, 8.5],
    ];
    outline.extend(curve());
    outline.extend([[-46.3, 18.0], [-29.2, 18.9]]);
    outline
}

/// The Kump building, its stepped corners cut across.
const KUMP: [[f64; 2]; 8] = [
    [-29.2, -29.9],
    [-24.0, -34.3],
    [33.5, -34.3],
    [37.6, -29.9],
    [37.6, 27.8],
    [33.0, 32.2],
    [-24.4, 32.2],
    [-29.2, 27.8],
];
/// Its glass ground floor, 1.2 m back from the faces and cut across the
/// stepped corners.
const KUMP_GLASS: [[f64; 2]; 8] = [
    [-28.0, -27.5],
    [-21.6, -33.1],
    [31.0, -33.1],
    [36.4, -27.5],
    [36.4, 25.6],
    [31.0, 31.0],
    [-22.0, 31.0],
    [-28.0, 25.6],
];
/// Where its piers stand along the north and south faces (u) and the east
/// and west faces (v).
const PIERS_U: [f64; 5] = [-14.8, -5.0, 4.8, 14.5, 24.0];
const PIERS_V: [f64; 5] = [-20.5, -10.7, -1.0, 8.6, 18.5];
/// The east wing, its north face curving toward the plaza.
const EAST_WING: [[f64; 2]; 13] = [
    [37.6, 27.8],
    [37.6, 32.3],
    [68.1, 32.3],
    [68.1, 27.5],
    [66.6, 27.6],
    [66.6, 20.0],
    [64.2, 20.0],
    [64.2, 18.4],
    [70.5, 18.4],
    [70.5, 12.8],
    [55.6, 9.4],
    [41.0, 5.0],
    [37.6, 5.5],
];
/// The pylon at the patio's east end.
/// The pylon at the patio's east end, a slab 3.5 m wide and 1.2 m deep
/// as the photographs show it, its face to the paseo, in the middle of the
/// map's 5 m square.
const PYLON: [[f64; 2]; 2] = [[-44.2, -43.0], [23.95, 27.45]];

fn build(kit: &mut Kit) {
    wing(kit, &EAST_WING);
    kump(kit);
    let east = [62.0, 11.46];
    for ([u, v], facing) in [
        (east, GRID - 90.0 + 13.0),
        ([10.0, -33.1], GRID - 90.0),
        ([10.0, 31.0], GRID + 90.0),
    ] {
        door(kit, g([u, v]), facing);
    }
}

fn build_west(kit: &mut Kit) {
    wing(kit, &west_wing());
    canopy(kit);
    pylon(kit);
    let middle = curve()[3];
    for ([u, v], facing) in [
        ([-132.0, 3.0], GRID + 180.0),
        ([middle[0], middle[1] - RECESS], GRID + 90.0 + 10.2),
        ([-38.0, 18.4 - RECESS], GRID + 93.0),
    ] {
        door(kit, g([u, v]), facing);
    }
}

/// A pair of glass doors 3.6 m wide in a dark frame, on the glass at `at`
/// facing `facing`.
fn door(kit: &mut Kit, at: [f64; 2], facing: f64) {
    let [x, z] = (DVec2::from(at) + dir(facing) * 0.06).to_array();
    kit.fine
        .doors([x, 0.0, z], facing, [3.6, 2.6], [JOINT, DOORS]);
}

/// The pylon: perforated panels in a dark frame, and a cap.
fn pylon(kit: &mut Kit) {
    let [u, v] = PYLON;
    let pylon = block(u, v);
    kit.body.extrude(&pylon, 0.0, PYLON_TOP, PANEL, ROOF);
    kit.solid(&pylon);
    for (cu, cv) in [(u[0], v[0]), (u[0], v[1]), (u[1], v[0]), (u[1], v[1])] {
        let post = block([cu - 0.2, cu + 0.2], [cv - 0.2, cv + 0.2]);
        kit.body.extrude(&post, 0.0, PYLON_TOP, JOINT, JOINT);
    }
    let cap = block([u[0] - 0.2, u[1] + 0.2], [v[0] - 0.2, v[1] + 0.2]);
    kit.body
        .extrude(&cap, PYLON_TOP, PYLON_TOP + 0.4, JOINT, JOINT);
}

/// A wing: glass set back under four floors of panels.
fn wing(kit: &mut Kit, outline: &[[f64; 2]]) {
    let outline = map(outline);
    let glass = inset(&outline, RECESS);
    let b = &mut kit.body;
    b.extrude(&glass, 0.0, WING_GROUND, GLASS, ROOF);
    b.extrude(&outline, WING_GROUND, WING_TOP, PANEL, ROOF);
    kit.solid(&glass);
    // Mullions, a transom and a dark base in the glass.
    let n = glass.len();
    for k in 0..n {
        let side = [glass[k], glass[(k + 1) % n]];
        mullions(&mut kit.fine, side, [0.0, WING_GROUND], 2.4, JOINT);
    }
    bands(&mut kit.fine, &glass, [3.2, 3.32], 0.14, 0.0, JOINT);
    bands(&mut kit.fine, &glass, [0.0, 0.3], 0.14, 0.0, JOINT);
    // A joint at every floor and between panels, and a coping.
    for y in [WING_GROUND, 9.4, 13.7] {
        bands(&mut kit.body, &outline, [y, y + 0.12], 0.1, -0.05, JOINT);
    }
    bands(
        &mut kit.body,
        &outline,
        [WING_TOP - 0.3, WING_TOP + 0.1],
        0.3,
        -0.15,
        JOINT,
    );
    joints(&mut kit.fine, &outline);
}

/// Upright joints every [`PANEL_WIDTH`] along each side of `outline`.
fn joints(s: &mut Shapes, outline: &[[f64; 2]]) {
    let n = outline.len();
    for k in 0..n {
        let (a, b) = (DVec2::from(outline[k]), DVec2::from(outline[(k + 1) % n]));
        let length = a.distance(b);
        let along = bearing(a.to_array(), b.to_array());
        let count = (length / PANEL_WIDTH).floor() as usize;
        for j in 1..count {
            let p = a.lerp(b, j as f64 * PANEL_WIDTH / length);
            let joint = rect(p.to_array(), [0.1, 0.1], along);
            s.extrude(&joint, WING_GROUND, WING_TOP - 0.3, JOINT, JOINT);
        }
    }
}

/// The Kump building: glass behind its piers on the ground floor, concrete
/// above, and the atrium's skylit box in the middle of the roof.
fn kump(kit: &mut Kit) {
    let outline = map(&KUMP);
    let glass = map(&KUMP_GLASS);
    let b = &mut kit.body;
    b.extrude(&glass, 0.0, KUMP_GROUND, DARK_GLASS, ROOF);
    b.extrude(&outline, KUMP_GROUND, KUMP_TOP, CONCRETE, ROOF);
    // The deep fascia round the roof, standing out over the piers.
    bands(
        b,
        &outline,
        [KUMP_TOP - 1.4, KUMP_TOP + 0.2],
        0.9,
        -0.45,
        CONCRETE,
    );
    b.extrude(
        &block([-8.0, 22.0], [-14.0, 14.0]),
        KUMP_TOP,
        ATRIUM_TOP,
        CONCRETE,
        SKYLIGHT,
    );
    kit.solid(&glass);
    let mut piers = Vec::new();
    for u in PIERS_U {
        piers.push(block([u - 0.5, u + 0.5], [-35.0, -33.9]));
        piers.push(block([u - 0.5, u + 0.5], [31.8, 32.9]));
    }
    // The west face is behind the west wing, and the east face's south
    // half behind the east wing.
    for v in PIERS_V.iter().filter(|&&v| v < 5.0) {
        piers.push(block([37.2, 38.3], [v - 0.5, v + 0.5]));
    }
    for pier in &piers {
        kit.body
            .extrude(pier, 0.0, KUMP_TOP + 0.3, CONCRETE, CONCRETE);
        kit.solid(pier);
    }
}

/// The canopy round the west wing's paseo end and along its curved face,
/// lettered at the paseo, and the union's name over the patio.
fn canopy(kit: &mut Kit) {
    let half = CANOPY_DEEP / 2.0;
    let mut path = vec![[-132.6 - half, -4.0], [-132.6 - half, 8.5 + half]];
    path.extend(curve().iter().map(|&[u, v]| [u, v + half]));
    let strip = map(&band(&path, CANOPY_DEEP));
    kit.body
        .extrude(&strip, CANOPY_AT, CANOPY_AT + FASCIA, CANOPY, CANOPY);
    let f = &mut kit.fine;
    // On the fascia facing the paseo, and again on the one facing the
    // patio and Paseo de San Carlos, as tall as the fascia allows.
    for (at, facing) in [
        ([-132.6 - CANOPY_DEEP - 0.02, 2.5], GRID + 180.0),
        ([-124.0, 8.55 + CANOPY_DEEP + 0.02], GRID + 90.0),
    ] {
        let [x, z] = g(at);
        bold(
            f,
            [x, CANOPY_AT + 0.06, z],
            facing,
            "STUDENT UNION WEST",
            0.68,
            INK,
        );
    }
    // Over the glass on the straight stretch east of the curve, clear of
    // the canopy, which would hide it from the patio.
    let [x, z] = g([-35.5, 18.61]);
    let facing = GRID + 90.0 + 3.0;
    bold(
        f,
        [x, WING_GROUND + 0.35, z],
        facing,
        "DIAZ COMPEAN STUDENT UNION",
        0.55,
        INK,
    );
}
