//! The West Garage of San José State University, on 4th Street north of
//! San Salvador Street: a long concrete parking garage of open floors,
//! its stair towers rising past the roof at the corners.
//!
//! Sources: the outline and height are OpenStreetMap's (way 25774765,
//! 13.7 m; © OpenStreetMap contributors, ODbL), simplified to half a
//! meter; the stair towers are the outline's bumps.

use super::kit::{Finish, Kit};
use super::{Landmark, Replace};
use crate::world::buildings::Kind;

pub const WEST_GARAGE: Landmark = Landmark {
    name: "SJSU West Garage",
    // The middle of the garage.
    at: (37.332455, -121.883123),
    replaces: &[Replace::Named("SJSU West Garage")],
    bounds: [[-48.0, -1.5, -72.0], [68.0, 17.0, 88.0]],
    build,
};

/// Open floors between concrete spandrels.
const DECKS: Finish = Finish::Windows {
    kind: Kind::Garage,
    look: 10,
    floor: 3.05,
    ground: 3.5,
};
/// The stair towers' concrete.
const CONCRETE: Finish = Finish::Paint(0xCFCBC0, 0.85, 0.0);
const ROOF: Finish = Finish::Deck(1);

fn build(kit: &mut Kit) {
    kit.body.extrude(&OUTLINE, 0.0, 13.7, DECKS, ROOF);
    kit.solid(&OUTLINE);
    for tower in [&SOUTH_STAIR, &NORTH_STAIR] {
        kit.body.extrude(tower, 0.0, 16.6, CONCRETE, ROOF);
        kit.solid(tower);
    }
}

/// Way 25774765, the garage, from its east corner, its stair towers left
/// out.
const OUTLINE: [[f64; 2]; 4] = [[34.6, 86.4], [-46.4, -50.0], [-14.0, -68.6], [66.3, 66.7]];
/// The bumps in the outline, the stair towers.
const SOUTH_STAIR: [[f64; 2]; 4] = [[1.9, 31.5], [-0.5, 31.9], [-3.0, 27.6], [-1.5, 25.7]];
const NORTH_STAIR: [[f64; 2]; 4] = [
    [-22.2, -63.7],
    [-23.7, -66.2],
    [-17.3, -70.1],
    [-15.2, -66.7],
];
