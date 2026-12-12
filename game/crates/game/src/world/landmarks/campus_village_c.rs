//! Campus Village Building C (2005), San José State University's
//! seven-floor residence hall on Paseo de San Carlos west of Building B: an
//! L of a bar along the paseo and a leg down the west side of the village's
//! court, dressed as Building B's wings, under dark red metal hip roofs, a stair
//! tower standing above them in the inner corner and a five-floor end at
//! the foot of the leg.
//!
//! Sources: the outline and the heights of its parts are OpenStreetMap's
//! (way 25774740, relation 13671324 and ways 1020998401 and 1020998402; ©
//! OpenStreetMap contributors, ODbL), simplified to half a meter. The look
//! is by eye from photographs on Wikimedia Commons (categories "Campus
//! Village Building C" and "Sjsu View FROM EC.JPG"), for shape and color
//! only.

use super::campus_village_b::{stair_slot, village, Arches};
use super::kit::{dir, Finish, Kit};
use super::{Landmark, Replace};

pub const CAMPUS_VILLAGE_C: Landmark = Landmark {
    name: "Campus Village C",
    // Inside the bar on the paseo, in the same map tile as the outline.
    at: (37.335539, -121.878086),
    // The map's outline has no name: it is picked by this point.
    replaces: &[Replace::Containing(37.335539, -121.878086)],
    bounds: [[-34.0, -1.5, -28.0], [58.0, 30.0, 64.0]],
    build,
};

const STAIR: Finish = Finish::Paint(0xE6D9C2, 0.85, 0.0);
const ROOF: Finish = Finish::Deck(2);

/// The tops of the walls of seven and five floors.
const SEVEN: f64 = 22.5;
const FIVE: f64 = 16.5;
/// The bearing along Paseo de San Carlos eastward, and across it
/// southward.
const ACROSS: f64 = 59.5;
const ALONG: f64 = ACROSS + 90.0;
/// The corner of the court the outlines are measured from, in meters
/// along and across the paseo from the point.
const CORNER: [f64; 2] = [0.0, 22.0];

fn build(kit: &mut Kit) {
    let roofs = [
        (at(1.3, -22.1), [62.2, 20.3], ACROSS),
        (at(-19.65, 5.45), [34.9, 20.1], ALONG),
    ];
    village(kit, &plan(&MAIN), SEVEN, &roofs, 3.6, Arches::Second, &[]);
    let end = [(at(-19.3, 27.4), [9.0, 18.6], ALONG)];
    village(kit, &plan(&SOUTH_END), FIVE, &end, 2.0, Arches::Second, &[]);
    // The glazed stairs: one in the middle of the face to the 9th Street
    // walk, a wide one and a narrow one in the face to the court.
    for (u, v, facing, width) in SLOTS {
        stair_slot(kit, at(u, v), facing, width, SEVEN);
    }
    kit.body
        .extrude(&plan(&STAIR_TOWER), SEVEN, 29.1, STAIR, ROOF);
}

/// The point `u` m along Paseo de San Carlos eastward and `v` m across it
/// southward from the court's corner.
fn at(u: f64, v: f64) -> [f64; 2] {
    (dir(ACROSS) * (u + CORNER[0]) + dir(ALONG) * (v + CORNER[1])).to_array()
}

fn plan(points: &[[f64; 2]]) -> Vec<[f64; 2]> {
    points.iter().map(|&[u, v]| at(u, v)).collect()
}

/// The glazed stairs: [u, v] on the wall (see [`at`]), the way they face
/// and their width.
const SLOTS: [(f64, f64, f64, f64); 3] = [
    (-29.7, -5.9, ACROSS + 180.0, 4.2),
    (-3.7, -11.9, ALONG, 5.0),
    (19.4, -12.05, ALONG, 2.6),
];

// Outlines in meters along Paseo de San Carlos eastward and across it
// southward from the court's corner (see [`at`]).

/// Relation 13671324: the bar on the paseo and the leg down the court's
/// west side.
const MAIN: [[f64; 2]; 12] = [
    [-29.8, -30.2],
    [-21.5, -30.2],
    [-21.5, -32.0],
    [30.1, -32.2],
    [30.1, -28.9],
    [32.3, -28.9],
    [32.4, -20.8],
    [30.1, -20.8],
    [30.1, -12.1],
    [-9.8, -11.9],
    [-9.6, 22.9],
    [-29.6, 22.9],
];
/// Way 1020998402, the end of five floors.
const SOUTH_END: [[f64; 2]; 6] = [
    [-28.6, 22.9],
    [-10.6, 22.9],
    [-10.6, 31.9],
    [-28.0, 31.9],
    [-28.0, 27.0],
    [-28.6, 27.0],
];
/// Way 1020998401, the stair tower in the inner corner.
const STAIR_TOWER: [[f64; 2]; 4] = [[-20.0, -22.8], [-9.4, -22.8], [-9.3, -12.7], [-20.0, -12.7]];
