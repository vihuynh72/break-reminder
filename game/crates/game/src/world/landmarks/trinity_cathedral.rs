//! Trinity Episcopal Cathedral (John W. Hammond, 1863; spire 1884), at 2nd
//! and St. John Streets by St. James Park: a small Carpenter Gothic church
//! of white boards and battens under steep dark shingle roofs, with a
//! square belfry and an eight-sided red spire under a gilt cross. The map
//! has one tall block over it, its brick parish hall, its office and the
//! apartments behind, so those are drawn here too.
//!
//! Sources: the outlines are OpenStreetMap's ways 158248772 (the church),
//! 39018591 (the hall), 360037720 (the office) and 435328007 (the
//! apartments, of six floors) (© OpenStreetMap contributors, ODbL),
//! simplified to half a meter. Santa Clara County's building outlines give
//! 28.9 m to the top of the cross; the heights under it are measured on
//! photographs on Wikimedia Commons ("Trinity Episcopal Cathedral (San
//! Jose, California)"), scaled by the outline, for shape and color only.

use super::kit::{arch, circle, inset, lancet, rect, Finish, Kit, Shapes};
use super::st_james_square::{across, at, block, lay, oblong, plan, relief, up};
use super::st_james_square::{EAST, NORTH, SOUTH, WEST};
use super::{Landmark, Replace};
use crate::world::buildings::Kind;

pub const TRINITY: Landmark = Landmark {
    name: "Trinity Episcopal Cathedral",
    // In the crossing.
    at: (37.337801, -121.890740),
    replaces: &[Replace::Containing(37.337801, -121.890740)],
    bounds: [[-69.0, -1.5, -19.0], [50.5, 29.5, 99.0]],
    build,
};

/// Dark openings, and the shade inside the belfry.
const DARK: Finish = Finish::Paint(0x24272B, 0.9, 0.0);
/// The gilt cross.
const GOLD: Finish = Finish::Paint(0xC9A247, 0.35, 0.7);
/// The red brick of the parish hall and the steps.
const BRICK: Finish = Finish::Brick(0x9C4A3A);

/// White boards with a batten every 0.4 m.
const BOARDS: Finish = Finish::Panels {
    rgb: 0xE8E7E1,
    size: [0.42, 30.0],
    joint: 0.05,
    tone: 0.16,
};
/// The grey-green trim round the gables and windows.
const SAGE: Finish = Finish::Paint(0x7F8F86, 0.75, 0.0);
/// The weathered shingles of the steep roofs.
const SHAKES: Finish = Finish::Paint(0x73685C, 0.95, 0.0);
/// The spire's red shingles.
const SPIRE: Finish = Finish::Paint(0xAF4E3A, 0.85, 0.0);
/// The louvres in the gables and the tower.
const LOUVRES: Finish = Finish::Slats(0x5E6963, 0.8, 0.0);
/// The front doors' brown wood.
const OAK: Finish = Finish::Paint(0x5E3B28, 0.7, 0.0);

/// The church on the ground, the parish hall and the apartments.
const CHURCH: [[f64; 2]; 22] = [
    [-12.1, -12.7],
    [1.1, -12.7],
    [1.0, -3.2],
    [8.3, -3.2],
    [8.3, -15.8],
    [12.0, -15.8],
    [12.0, 3.4],
    [13.9, 3.4],
    [13.9, 7.2],
    [12.1, 8.3],
    [9.5, 8.3],
    [9.5, 11.3],
    [5.2, 11.3],
    [5.2, 14.4],
    [1.2, 14.4],
    [1.2, 19.2],
    [-10.0, 19.2],
    [-10.0, 14.3],
    [-12.1, 14.3],
    [-14.9, 8.8],
    [-14.9, 2.4],
    [-12.0, 0.3],
];
const HALL: [[f64; 2]; 8] = [
    [-38.1, -2.2],
    [-38.0, 12.8],
    [-24.5, 12.6],
    [-24.4, 20.4],
    [-15.7, 20.3],
    [-16.0, -7.3],
    [-25.8, -7.2],
    [-25.8, -2.4],
];
const FLATS: [[f64; 2]; 16] = [
    [-67.5, 19.2],
    [-68.0, -73.0],
    [8.9, -73.4],
    [8.9, -70.3],
    [15.0, -70.3],
    [15.2, -31.5],
    [-11.6, -31.2],
    [-7.0, -62.0],
    [-43.0, -61.0],
    [-43.0, -45.0],
    [-28.7, -45.9],
    [-28.4, -20.6],
    [-43.0, -20.6],
    [-42.8, 6.6],
    [-38.7, 6.6],
    [-38.7, 19.1],
];

fn build(kit: &mut Kit) {
    let b = &mut kit.body;
    // The nave to St. John Street, the arm to 2nd Street and the one behind.
    b.gabled(
        at(-4.4, 3.25),
        [31.9, 11.2],
        NORTH,
        [5.2, 13.2],
        BOARDS,
        SHAKES,
    );
    b.gabled(
        at(3.5, 5.65),
        [12.0, 11.3],
        EAST,
        [5.2, 12.9],
        BOARDS,
        SHAKES,
    );
    b.gabled(
        at(-9.0, 6.3),
        [11.8, 8.9],
        EAST,
        [5.0, 11.4],
        BOARDS,
        SHAKES,
    );
    // The lobby and the porch before it, and the covered walk to the office.
    b.gabled(at(10.7, 5.85), [2.8, 5.0], EAST, [3.2, 7.6], BOARDS, SHAKES);
    b.gabled(at(12.7, 5.3), [2.4, 3.7], EAST, [3.4, 6.2], BOARDS, SHAKES);
    b.gabled(
        at(10.15, -6.2),
        [19.2, 3.7],
        NORTH,
        [2.8, 4.6],
        BOARDS,
        SHAKES,
    );
    b.extrude(
        &block([-12.1, -9.9], [10.6, 14.3]),
        0.0,
        4.7,
        BOARDS,
        SHAKES,
    );
    b.extrude(&block([1.0, 5.6], [-3.2, 0.2]), 0.0, 4.4, BOARDS, SHAKES);
    b.extrude(
        &block([-7.3, -1.5], [-15.0, -12.5]),
        0.0,
        4.8,
        BOARDS,
        SHAKES,
    );
    // Its red brick steps between two planters.
    b.flight(at(13.9, 5.3), EAST, 2.8, [1.0, 0.35], 5, BRICK);
    for v in [[2.5, 3.8], [6.8, 8.1]] {
        b.extrude(&block([13.8, 15.6], v), 0.0, 0.9, BRICK, SAGE);
    }
    tower(kit);
    windows(kit);

    // The brick parish hall under a white coping, the shingled office and
    // the apartments round their courts.
    let b = &mut kit.body;
    let coping = Finish::Paint(0xE8E7E1, 0.8, 0.0);
    b.extrude(&plan(&HALL), 0.0, 5.4, BRICK, Finish::Deck(0));
    b.extrude(&inset(&plan(&HALL), -0.12), 5.3, 5.78, coping, coping);
    let office = Finish::Windows {
        kind: Kind::House,
        look: 2,
        floor: 2.8,
        ground: 3.0,
    };
    b.hipped(
        at(7.25, -20.9),
        [15.5, 10.2],
        EAST,
        [5.8, 7.7],
        office,
        SHAKES,
    );
    let flats = Finish::Windows {
        kind: Kind::Apartment,
        look: 40,
        floor: 3.1,
        ground: 3.6,
    };
    b.extrude(&plan(&FLATS), 0.0, 19.4, flats, Finish::Deck(0));

    kit.solid(&plan(&CHURCH));
    kit.solid(&block([13.8, 15.65], [2.5, 8.1]));
    kit.solid(&plan(&HALL));
    kit.solid(&block([-0.5, 15.0], [-26.0, -15.8]));
    kit.solid(&plan(&FLATS));
}

/// The belfry, open through a pair of pointed arches on each side, and the
/// spire between four pinnacles.
fn tower(kit: &mut Kit) {
    const HALF: f64 = 2.0;
    let c = at(3.2, 12.4);
    let square = |size: f64| rect(c, [size, size], EAST);
    let b = &mut kit.body;
    b.extrude(&square(2.0 * HALF), 0.0, 17.5, BOARDS, SAGE);
    b.extrude(&square(4.3), 5.6, 5.9, SAGE, SAGE);
    b.extrude(&square(4.3), 12.6, 12.85, SAGE, SAGE);
    b.extrude(&square(4.5), 17.4, 17.9, SAGE, SAGE);
    b.turned(c, &[[1.95, 17.85], [0.0, 27.0]], 8, EAST, SPIRE);
    let s = &mut kit.signature;
    s.extrude(&rect(c, [0.18, 0.18], EAST), 26.5, 28.8, GOLD, GOLD);
    s.extrude(&rect(c, [0.16, 1.2], EAST), 27.95, 28.13, GOLD, GOLD);

    // Boards up the corners, each under a pinnacle.
    for (du, dv) in [(-1.9, -1.9), (-1.9, 1.9), (1.9, -1.9), (1.9, 1.9)] {
        let c = at(3.2 + du, 12.4 + dv);
        b.extrude(&rect(c, [0.45, 0.45], EAST), 5.7, 17.5, SAGE, SAGE);
        kit.fine
            .turned(c, &[[0.32, 17.85], [0.0, 19.65]], 4, EAST, SAGE);
    }
    let f = &mut kit.fine;
    for (facing, c) in [
        (EAST, at(3.2 + HALF, 12.4)),
        (NORTH, at(3.2, 12.4 + HALF)),
        (WEST, at(3.2 - HALF, 12.4)),
        (SOUTH, at(3.2, 12.4 - HALF)),
    ] {
        for along in [-0.8, 0.8] {
            let c = across(c, facing, along);
            gothic(f, c, facing, [1.0, 13.0, 15.2, 1.25], DARK);
        }
        gothic(f, c, facing, [1.1, 8.6, 10.6, 1.2], LOUVRES);
        if facing == EAST || facing == NORTH {
            relief(f, &oblong(1.0, [6.55, 7.65]), c, facing, 0.08, SAGE);
            lay(f, &oblong(0.7, [6.7, 7.5]), c, facing, 0.1, DARK);
        }
    }
    gothic(f, at(5.2, 12.4), EAST, [0.9, 1.8, 3.6, 1.0], DARK);
    // The side door at its foot, up a few steps.
    let c = at(3.2, 14.4);
    gothic(f, c, NORTH, [1.3, 0.9, 2.7, 1.1], OAK);
    f.door_drawn(up(c, 0.9), NORTH, 1.3);
    kit.body.flight(c, NORTH, 1.8, [0.9, 0.35], 4, BRICK);
}

/// A pointed window `[width, sill, spring, rise]` in its trim.
fn gothic(
    s: &mut Shapes,
    c: [f64; 2],
    facing: f64,
    [width, sill, spring, rise]: [f64; 4],
    finish: Finish,
) {
    let trim = lancet(width + 0.3, [sill - 0.15, spring], rise + 0.25);
    relief(s, &trim, c, facing, 0.08, SAGE);
    lay(
        s,
        &lancet(width, [sill, spring], rise),
        c,
        facing,
        0.1,
        finish,
    );
}

/// The gable to St. John Street with its round window over three lancets,
/// and the gable, the porch and the door to 2nd Street.
fn windows(kit: &mut Kit) {
    let f = &mut kit.fine;
    let c = at(-4.4, 19.2);
    let louvre = [[-2.1, 9.8], [2.1, 9.8], [0.0, 12.6]];
    relief(f, &louvre, c, NORTH, 0.06, LOUVRES);
    relief(f, &circle([0.0, 7.7], 1.45, 16), c, NORTH, 0.08, SAGE);
    lay(f, &circle([0.0, 7.7], 1.2, 16), c, NORTH, 0.1, DARK);
    for (along, window) in [
        (-3.8, [0.9, 1.8, 3.6, 1.0]),
        (-1.25, [0.85, 1.7, 3.8, 1.0]),
        (0.0, [1.2, 1.7, 4.5, 1.2]),
        (1.25, [0.85, 1.7, 3.8, 1.0]),
        (3.8, [0.9, 1.8, 3.6, 1.0]),
    ] {
        gothic(f, across(c, NORTH, along), NORTH, window, DARK);
    }
    for along in [-2.45, 2.45] {
        let foot = rect(across(c, NORTH, along), [0.9, 0.4], NORTH);
        f.extrude(&foot, 0.0, 4.6, BOARDS, SAGE);
    }
    f.barge(up(at(-4.4, 19.25), 4.8), NORTH, [5.9, 8.40], 0.3, SAGE);

    let c = at(9.5, 5.65);
    relief(f, &louvre, c, EAST, 0.06, LOUVRES);
    gothic(f, across(c, EAST, 4.1), EAST, [0.9, 1.8, 3.6, 1.0], DARK);
    gothic(f, across(c, EAST, 1.3), EAST, [0.9, 6.4, 7.8, 0.9], DARK);
    f.barge(up(at(9.55, 5.65), 4.8), EAST, [5.9, 8.10], 0.3, SAGE);
    f.barge(up(at(12.15, 5.85), 2.9), EAST, [2.7, 4.70], 0.3, SAGE);
    let c = at(13.9, 5.3);
    f.barge(up(at(13.95, 5.3), 3.1), EAST, [2.05, 3.10], 0.3, SAGE);
    gothic(f, c, EAST, [2.1, 1.0, 2.9, 1.6], OAK);
    f.door_drawn([c[0], 1.0, c[1]], EAST, 1.9);

    // The covered walk, open between its posts over a low wall.
    for k in 0..6 {
        let c = at(12.0, -14.2 + 2.9 * f64::from(k));
        lay(f, &oblong(2.4, [1.1, 2.6]), c, EAST, 0.05, DARK);
    }
    // The parish hall's windows to St. John Street.
    for along in [-2.7, 0.0, 2.7] {
        let c = across(at(-20.05, 20.35), NORTH, along);
        lay(f, &arch(1.6, [0.9, 3.4], 0.8), c, NORTH, 0.05, DARK);
    }
}
