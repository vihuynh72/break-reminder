//! The Art Building of San José State University, on the 9th Street
//! Plaza across from the Student Union: three floors of red brick round a
//! courtyard open to the north, with bands of multi-pane windows under
//! grey metal louvres and plant on the roof.
//!
//! Sources: the outline and its 11.6 m height are OpenStreetMap's (way
//! 25774609; © OpenStreetMap contributors, ODbL), simplified to half a
//! meter and squared to the campus grid. The rest is by eye from a
//! photograph of the courtyard on the university's events pages, for shape
//! and colour only.

use super::kit::{dir, rect, Finish, Kit, Room};
use super::trim::{bands, mullions};
use super::{Landmark, Replace};

pub const ART_BUILDING: Landmark = Landmark {
    name: "Art Building",
    // The middle of the map's outline.
    at: (37.336104, -121.879755),
    // The map has it without a name: a point in its south range.
    replaces: &[Replace::Containing(37.336011, -121.879685)],
    bounds: [[-57.0, -1.5, -48.0], [47.0, 15.0, 51.0]],
    build,
};

/// Red brick, and the grey louvres over the windows.
const BRICK: Finish = Finish::Paint(0xA4503C, 0.9, 0.0);
const LOUVRE: Finish = Finish::Slats(0x9A9EA2, 0.5, 0.4);
/// The window bands' glass, onto studios and classrooms.
const GLASS: Finish = Finish::Glass {
    room: Room::Classroom,
    tint: 0x2E363A,
    floor: 4.0,
    ground: 4.0,
};
/// The courtyard doors' glass, onto the lobby.
const DOORS: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: 0x2E363A,
    floor: 4.0,
    ground: 4.0,
};
const FRAME: Finish = Finish::Paint(0xE8E6E0, 0.6, 0.1);
const STONE: Finish = Finish::Paint(0xCFC8BA, 0.8, 0.0);
const PLANT: Finish = Finish::Paint(0xB8BAB6, 0.6, 0.3);
const ROOF: Finish = Finish::Deck(6);

/// The bearing of the campus grid, along San Fernando Street.
const GRID: f64 = 59.1;
const TOP: f64 = 12.4;
/// Each floor's window band, from sill to head; the louvres over it.
const BANDS: [[f64; 2]; 3] = [[1.0, 3.0], [5.0, 7.0], [9.0, 11.0]];
const LOUVRE_DEEP: f64 = 1.0;

/// The outline, a U opening north, in [u, v] (see [`g`]).
const OUTLINE: [[f64; 2]; 10] = [
    [-44.3, 20.0],
    [-44.2, -33.7],
    [-25.6, -33.7],
    [-25.6, 3.9],
    [16.4, 3.9],
    [16.4, -33.4],
    [34.7, -33.4],
    [34.6, 31.2],
    [23.7, 31.2],
    [23.7, 20.2],
];

/// A point `u` m along the grid (east-north-east) and `v` m across it
/// (south-south-east) from the landmark's point.
fn g([u, v]: [f64; 2]) -> [f64; 2] {
    (dir(GRID) * u + dir(GRID + 90.0) * v).to_array()
}

fn build(kit: &mut Kit) {
    let outline: Vec<[f64; 2]> = OUTLINE.iter().map(|&p| g(p)).collect();
    kit.body.extrude(&outline, 0.0, TOP, BRICK, ROOF);
    kit.solid(&outline);
    // A stone coping round the roof, the window bands, and the louvres
    // over them.
    bands(
        &mut kit.body,
        &outline,
        [TOP - 0.5, TOP + 0.1],
        0.3,
        -0.15,
        STONE,
    );
    for [sill, head] in BANDS {
        bands(&mut kit.body, &outline, [sill, head], 0.16, 1.0, GLASS);
        bands(
            &mut kit.fine,
            &outline,
            [head, head + 0.9],
            LOUVRE_DEEP,
            0.8,
            LOUVRE,
        );
    }
    // White mullions in the bands on the plaza and round the courtyard,
    // and the courtyard door under a flat canopy.
    for side in [
        [[34.7, -33.4], [34.6, 31.2]],
        [[-25.6, -33.7], [-25.6, 3.9]],
        [[16.4, 3.9], [16.4, -33.4]],
        [[-25.6, 3.9], [16.4, 3.9]],
    ] {
        for band in BANDS {
            mullions(&mut kit.fine, side.map(g), band, 1.5, FRAME);
        }
    }
    let facing = GRID - 90.0;
    let at = g([-4.6, 3.9]);
    let out = dir(facing) * 0.06;
    kit.fine.doors(
        [at[0] + out.x, 0.0, at[1] + out.y],
        facing,
        [3.0, 2.6],
        [FRAME, DOORS],
    );
    let canopy = rect(g([-4.6, 2.4]), [6.0, 3.0], GRID);
    kit.body.extrude(&canopy, 3.4, 3.7, STONE, STONE);
    for (u, v) in [(-35.0, -10.0), (25.0, 5.0), (-5.0, 12.0)] {
        let unit = rect(g([u, v]), [6.0, 4.0], GRID);
        kit.body.extrude(&unit, TOP, TOP + 2.0, PLANT, PLANT);
    }
}
