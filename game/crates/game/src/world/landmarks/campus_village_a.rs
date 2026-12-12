//! Campus Village Building A (2005), San José State University's
//! eight-floor residence hall on East San Salvador Street between Joe West
//! Hall and Building B: an L of a leg up the east side of the village's
//! court and a bar along San Salvador, dressed as Building B's wings, under
//! dark red metal hip roofs, with lower ends of six floors to the north and five
//! to the east and two stair towers standing above the roofs.
//!
//! Sources: the outline and the heights of its parts are OpenStreetMap's
//! (way 25774741, relation 13416218 and ways 1000396044 to 1000396046 and
//! 1020998403; © OpenStreetMap contributors, ODbL), simplified to half a
//! meter. The look is by eye from photographs on Wikimedia Commons
//! (category "Campus Village Building A"), for shape and color only.

use super::campus_village_b::{balcony, corners, village, Arches, BASE, CREAM};
use super::kit::{dir, Finish, Kit};
use super::{Landmark, Replace};

pub const CAMPUS_VILLAGE_A: Landmark = Landmark {
    name: "Campus Village A",
    // Inside the bar on San Salvador, in the same map tile as the outline.
    at: (37.334535, -121.877421),
    replaces: &[Replace::Named("Campus Village A")],
    bounds: [[-38.0, -1.5, -41.0], [38.0, 33.0, 41.0]],
    build,
};

const STAIR: Finish = Finish::Paint(0xE6D9C2, 0.85, 0.0);
const ROOF: Finish = Finish::Deck(2);

/// The bearing along San Salvador eastward, and across it southward.
const ACROSS: f64 = 59.5;
const ALONG: f64 = ACROSS + 90.0;

fn build(kit: &mut Kit) {
    let roofs = [
        (at(-13.35, 3.15), [53.5, 18.3], ALONG),
        (at(-4.9, 20.8), [35.2, 18.2], ACROSS),
    ];
    // Eight floors, six and five.
    village(
        kit,
        &plan(&MAIN),
        25.5,
        &roofs,
        4.4,
        Arches::Ground,
        &[ALONG],
    );
    let north = [(at(-14.95, -26.65), [12.5, 6.5], ACROSS)];
    village(
        kit,
        &plan(&NORTH_END),
        19.5,
        &north,
        2.0,
        Arches::Ground,
        &[],
    );
    let east = [(at(17.6, 20.45), [17.5, 9.8], ALONG)];
    village(kit, &plan(&EAST_END), 16.5, &east, 2.2, Arches::Ground, &[]);
    // Cream bays at the main block's outer corners, windows and all.
    corners(
        &mut kit.body,
        &plan(&MAIN),
        [BASE + 0.4, 22.5],
        [6.0, 7.0],
        CREAM,
    );
    // Columns of balconies on the faces to the 9th Street walk and to San
    // Salvador, from the third floor to the seventh.
    for (u, v, facing) in BALCONIES {
        for floor in 0..5 {
            let y = 7.5 + 3.0 * f64::from(floor);
            balcony(&mut kit.fine, at(u, v), facing, y);
        }
    }
    for (tower, top) in [(&WEST_STAIR, 31.5), (&EAST_STAIR, 30.0)] {
        kit.body.extrude(&plan(tower), 25.5, top, STAIR, ROOF);
    }
}

/// The point `u` m along San Salvador eastward and `v` m across it
/// southward from the landmark's point.
fn at(u: f64, v: f64) -> [f64; 2] {
    (dir(ACROSS) * u + dir(ALONG) * v).to_array()
}

fn plan(points: &[[f64; 2]]) -> Vec<[f64; 2]> {
    points.iter().map(|&[u, v]| at(u, v)).collect()
}

/// The balconies' columns: [u, v] on the wall (see [`at`]) and the way
/// they face.
const BALCONIES: [(f64, f64, f64); 3] = [
    (-22.5, -9.0, ACROSS + 180.0),
    (-22.5, 11.5, ACROSS + 180.0),
    (-3.5, 29.9, ALONG),
];

// Outlines in meters along San Salvador eastward and across it southward
// from the landmark's point (see [`at`]).

/// Relation 13416218: the leg up the court's east side and the bar on
/// San Salvador.
const MAIN: [[f64; 2]; 10] = [
    [-22.5, -23.4],
    [-4.2, -23.6],
    [-4.2, 11.7],
    [12.7, 11.7],
    [12.6, 27.2],
    [8.8, 27.2],
    [8.8, 29.9],
    [-14.9, 29.9],
    [-14.9, 25.8],
    [-22.5, 25.8],
];
/// Way 1020998403, the north end of six floors.
const NORTH_END: [[f64; 2]; 4] = [[-21.2, -29.9], [-8.7, -29.9], [-8.8, -23.5], [-21.2, -23.4]];
/// Way 1000396045, the east end of five floors.
const EAST_END: [[f64; 2]; 4] = [[12.7, 11.7], [22.5, 11.7], [22.5, 29.2], [12.6, 29.2]];
/// Ways 1000396044 and 1000396046, the stair towers.
const WEST_STAIR: [[f64; 2]; 4] = [[-9.6, 13.3], [-2.7, 13.3], [-2.7, 24.2], [-9.6, 24.2]];
const EAST_STAIR: [[f64; 2]; 4] = [[7.7, 16.0], [11.1, 16.0], [11.1, 22.8], [7.7, 22.8]];
