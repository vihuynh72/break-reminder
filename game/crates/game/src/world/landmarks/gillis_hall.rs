//! Hugh Gillis Hall, built in 1953 and 1954 as San José State's Speech and
//! Drama Building, on East San Fernando Street east of the King Library:
//! two floors of pale walls under a flat roof, round the stage house of the
//! University Theatre, which rises above the rest in the middle, with
//! stair blocks standing out at the corners and ribbon windows along the
//! faces to the street and the walks.
//!
//! Sources: the outline is OpenStreetMap's way 25774784, 9.1 m tall (©
//! OpenStreetMap contributors, ODbL), simplified to half a meter; the stage
//! house is from the USGS National Agriculture Imagery Program's
//! photograph (public domain), its height from its shadow. San José State
//! University's history of the building gives its years and first name.
//! No photograph of its walls was found: the windows follow the campus
//! buildings of its decade.

use super::kit::{dir, rect, Finish, Kit, Room};
use super::{Landmark, Replace};
use bevy::math::DVec2;

pub const GILLIS_HALL: Landmark = Landmark {
    name: "Hugh Gillis Hall",
    // The middle of the outline.
    at: (37.336006, -121.884504),
    replaces: &[Replace::Named("Hugh Gillis Hall")],
    bounds: [[-56.0, -1.5, -55.0], [56.0, 15.5, 50.0]],
    build,
};

const WALL: Finish = Finish::Paint(0xDAD6CC, 0.85, 0.0);
/// The ribbon windows' glass, onto offices.
const GLASS: Finish = Finish::Glass {
    room: Room::Office,
    tint: 0x2E373C,
    floor: 4.4,
    ground: 4.2,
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

/// The bearing of San Fernando Street, toward 10th Street.
const EAST: f64 = 59.2;
const NORTH: f64 = EAST - 90.0;
const SOUTH: f64 = EAST + 90.0;
const WEST: f64 = EAST + 180.0;

const TOP: f64 = 9.07;
/// The stage house: [a0, a1], [b0, b1] and its top.
const STAGE: ([f64; 2], [f64; 2], f64) = ([-8.0, 12.0], [-4.0, 14.0], 14.0);
/// The sill of each floor's windows.
const FLOORS: [f64; 2] = [1.0, 5.4];

/// Way 25774784 as [a, b]: a m toward 10th Street, b toward San Fernando
/// Street, from the middle.
const OUTLINE: [[f64; 2]; 28] = [
    [-28.3, -30.3],
    [-28.3, -21.4],
    [-42.8, -21.4],
    [-42.8, 1.1],
    [-38.3, 1.1],
    [-38.3, 4.3],
    [-24.7, 4.3],
    [-24.7, 23.2],
    [-28.2, 23.2],
    [-28.2, 32.4],
    [-24.5, 32.4],
    [-24.5, 31.6],
    [29.7, 31.7],
    [29.7, 32.5],
    [33.2, 32.5],
    [33.2, 23.2],
    [29.7, 23.2],
    [29.7, 3.8],
    [30.9, 3.8],
    [30.9, -16.6],
    [29.7, -16.6],
    [29.7, -26.8],
    [29.0, -26.8],
    [29.0, -30.2],
    [20.1, -30.2],
    [20.1, -26.8],
    [-25.3, -26.8],
    [-25.3, -30.3],
];
/// The faces with ribbon windows: ends [a, b] and the way they face.
const FACES: [([f64; 2], [f64; 2], f64); 5] = [
    ([-24.5, 31.6], [29.7, 31.7], NORTH),
    ([29.7, 23.2], [29.7, 3.8], EAST),
    ([29.7, -16.6], [29.7, -26.8], EAST),
    ([-25.3, -26.8], [20.1, -26.8], SOUTH),
    ([-24.7, 4.3], [-24.7, 23.2], WEST),
];

fn p(a: f64, b: f64) -> [f64; 2] {
    let v = dir(EAST) * a + dir(NORTH) * b;
    [v.x, v.y]
}

/// Pairs of glass doors under thin canopies where the university's campus
/// map marks the entrances, each [a, b] on its face and the way it looks.
fn entrances(kit: &mut Kit) {
    for ([a, b], facing) in [([-42.8, -10.0], WEST), ([29.7, -21.7], EAST)] {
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
    let ([a0, a1], [b0, b1], top) = STAGE;
    let stage = rect(
        p((a0 + a1) / 2.0, (b0 + b1) / 2.0),
        [a1 - a0, b1 - b0],
        EAST,
    );
    kit.body.extrude(&stage, TOP - 0.1, top, WALL, ROOF);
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
                let at = s.lerp(e, t);
                let m = DVec2::from(p(at.x, at.y)) + dir(facing) * 0.1;
                kit.fine
                    .bar([m.x, sill, m.y], [m.x, sill + 2.2, m.y], 0.1, FRAME);
            }
        }
    }
}
