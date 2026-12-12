//! The Science Building of San José State University (1957), on South 4th
//! Street between the King Library and Washington Square Hall: three floors
//! of white walls under a flat roof, a long wing on 4th Street with a bay
//! toward the street, and a wing east from its south end round a lawn that
//! opens toward the library, with ribbon windows along every floor.
//!
//! Sources: the outline is OpenStreetMap's way 467837309, 13.5 m tall (©
//! OpenStreetMap contributors, ODbL), simplified to half a meter, and the
//! wings and the flat white roof are from the USGS National Agriculture
//! Imagery Program's photograph (public domain). San José State
//! University's pages give the year. No photograph of its walls was found:
//! the windows are by analogy with the campus buildings of its decade.

use super::kit::{dir, rect, Finish, Kit, Room};
use super::{Landmark, Replace};
use bevy::math::DVec2;

pub const OLD_SCIENCE_BUILDING: Landmark = Landmark {
    name: "Science Building",
    // The middle of the outline.
    at: (37.334686, -121.884513),
    replaces: &[Replace::Named("Science Building")],
    bounds: [[-52.0, -1.5, -63.0], [52.0, 15.5, 49.0]],
    build,
};

const WALL: Finish = Finish::Paint(0xDCD9D0, 0.85, 0.0);
/// The ribbon windows' glass, onto classrooms.
const GLASS: Finish = Finish::Glass {
    room: Room::Classroom,
    tint: 0x2E373C,
    floor: 4.4,
    ground: 4.4,
};
const FRAME: Finish = Finish::Paint(0x6C7177, 0.5, 0.4);
/// The entrances' glass onto their lobbies, and their aluminium.
const DOORS: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: 0x2E373C,
    floor: 4.4,
    ground: 4.4,
};
const METAL: Finish = Finish::Paint(0xB4B8BA, 0.4, 0.6);
const ROOF: Finish = Finish::Paint(0xC4C5C1, 0.9, 0.0);

/// The bearing of the east wing, toward 10th Street.
const EAST: f64 = 59.2;
const NORTH: f64 = EAST - 90.0;
const WEST: f64 = EAST + 180.0;
const SOUTH: f64 = EAST + 90.0;

const TOP: f64 = 13.47;
/// The sill of each floor's windows.
const FLOORS: [f64; 3] = [1.1, 5.4, 9.6];

/// Way 467837309 as [a, b]: a m toward 10th Street, b toward San Fernando
/// Street, from the middle.
const OUTLINE: [[f64; 2]; 30] = [
    [-23.7, -31.9],
    [-23.6, -21.1],
    [-25.5, -21.1],
    [-25.5, 19.3],
    [-28.1, 19.3],
    [-28.1, 35.4],
    [-25.5, 35.3],
    [-25.5, 46.9],
    [-22.7, 46.9],
    [-22.7, 50.1],
    [-14.1, 50.1],
    [-14.1, 47.0],
    [-12.5, 46.9],
    [-12.6, 45.9],
    [-5.9, 45.9],
    [-6.0, -10.2],
    [26.7, -10.5],
    [26.7, 4.1],
    [34.3, 4.1],
    [35.0, -22.3],
    [30.1, -22.4],
    [30.1, -38.2],
    [26.7, -38.3],
    [26.6, -36.4],
    [10.4, -37.8],
    [10.4, -29.5],
    [-1.4, -29.5],
    [-1.4, -21.3],
    [-15.3, -21.3],
    [-15.3, -31.9],
];
/// The faces with ribbon windows: ends [a, b] and the way they face.
const FACES: [([f64; 2], [f64; 2], f64); 8] = [
    ([-25.5, -21.1], [-25.5, 19.3], WEST),
    ([-28.1, 19.3], [-28.1, 35.4], WEST),
    ([-25.5, 35.3], [-25.5, 46.9], WEST),
    ([-5.9, 45.9], [-6.0, -10.2], EAST),
    ([-6.0, -10.2], [26.7, -10.5], NORTH),
    ([26.7, 4.1], [34.3, 4.1], NORTH),
    ([34.3, 4.1], [35.0, -22.3], EAST),
    ([10.4, -37.8], [26.6, -36.4], SOUTH),
];

fn p(a: f64, b: f64) -> [f64; 2] {
    let v = dir(EAST) * a + dir(NORTH) * b;
    [v.x, v.y]
}

/// Pairs of glass doors under thin canopies where the university's campus
/// map marks the entrances, each [a, b] on its face and the way it looks.
fn entrances(kit: &mut Kit) {
    for ([a, b], facing) in [([-28.1, 27.3], WEST), ([34.6, -9.1], EAST)] {
        let on = DVec2::from(p(a, b));
        let at = on + dir(facing) * 0.1;
        kit.fine
            .doors([at.x, 0.0, at.y], facing, [1.8, 2.4], [METAL, DOORS]);
        let canopy = rect((on + dir(facing) * 0.8).to_array(), [1.6, 3.0], facing);
        kit.fine.extrude(&canopy, 2.75, 2.95, METAL, METAL);
    }
}

fn build(kit: &mut Kit) {
    entrances(kit);
    let outline: Vec<[f64; 2]> = OUTLINE.iter().map(|&[a, b]| p(a, b)).collect();
    kit.body.extrude(&outline, 0.0, TOP, WALL, ROOF);
    kit.solid(&outline);
    for (start, end, facing) in FACES {
        let (s, e) = (DVec2::from(start), DVec2::from(end));
        let length = s.distance(e) - 1.2;
        let [a, b] = s.lerp(e, 0.5).to_array();
        let q = DVec2::from(p(a, b));
        let frames = (length / 3.2).round().max(1.0) as usize;
        for sill in FLOORS {
            let band = rect([0.0, sill + 1.1], [length, 2.2], 90.0);
            kit.fine
                .upright(&band, [q.x, 0.0, q.y], facing, 0.16, GLASS);
            for k in 0..=frames {
                let t = 0.6 / (length + 1.2) + (length / (length + 1.2)) * k as f64 / frames as f64;
                let m = DVec2::from(p(s.lerp(e, t).x, s.lerp(e, t).y)) + dir(facing) * 0.1;
                kit.fine
                    .bar([m.x, sill, m.y], [m.x, sill + 2.2, m.y], 0.1, FRAME);
            }
        }
    }
}
