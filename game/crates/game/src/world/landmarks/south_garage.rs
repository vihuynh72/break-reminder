//! The South Garage of San José State University, at San Salvador and 7th
//! Streets: a broad concrete parking garage of open floors with a stair
//! tower at each corner, and along 7th Street the offices of the campus
//! police and parking services, silver panels and glass over a tan base
//! under a maroon roof edge.
//!
//! Sources: the outlines and height are OpenStreetMap's (ways 25774762,
//! the garage at 13.3 m, and 359599136, the offices; © OpenStreetMap
//! contributors, ODbL), simplified to half a meter; the stair towers are
//! the outline's bumps, and the entrances are where its driveways (ways
//! 836189644 and 764633059) meet the faces. The offices are by eye from
//! street photographs on Wikimedia Commons (Mapillary, South 7th Street,
//! January 2020), for shape and color only.

use super::kit::{inset, Finish, Kit};
use super::west_garage::entrance;
use super::{Landmark, Replace};
use crate::world::buildings::Kind;
use bevy::math::DVec2;

pub const SOUTH_GARAGE: Landmark = Landmark {
    name: "South Parking Garage",
    // The middle of the garage.
    at: (37.333138, -121.880736),
    // With a small outline in front of the offices that the map has from
    // before they were built.
    replaces: &[
        Replace::Named("South Parking Garage"),
        Replace::Containing(37.333046, -121.879915),
    ],
    bounds: [[-89.0, -1.5, -72.0], [81.0, 17.0, 77.0]],
    build,
};

/// Open floors between concrete spandrels.
const DECKS: Finish = Finish::Windows {
    kind: Kind::Garage,
    look: 10,
    floor: 3.05,
    ground: 3.4,
};
const CONCRETE: Finish = Finish::Paint(0xCFCBC0, 0.85, 0.0);
/// The offices: silver panels, their glass, the tan base and the maroon
/// roof edge.
const SILVER: Finish = Finish::Paint(0xB4BAC0, 0.4, 0.6);
const GLASS: Finish = Finish::Paint(0x3D4C58, 0.1, 0.6);
const TAN: Finish = Finish::Paint(0xC7B29A, 0.85, 0.0);
const MAROON: Finish = Finish::Paint(0x7A2E2E, 0.6, 0.2);
const ROOF: Finish = Finish::Deck(1);

fn build(kit: &mut Kit) {
    let b = &mut kit.body;
    b.extrude(&OUTLINE, 0.0, 13.3, DECKS, ROOF);
    for tower in &STAIRS {
        b.extrude(tower, 0.0, 16.2, CONCRETE, ROOF);
    }
    // The offices: a tan base, two floors of silver panels with bands of
    // glass, and a maroon roof edge overhanging them.
    b.extrude(&OFFICES, 0.0, 4.2, TAN, ROOF);
    b.extrude(&OFFICES, 4.2, 12.6, SILVER, ROOF);
    let skin = inset(&OFFICES, -0.1);
    for sill in [5.4, 9.2] {
        b.extrude(&skin, sill, sill + 2.4, GLASS, GLASS);
    }
    b.extrude(&inset(&OFFICES, -0.8), 12.6, 13.2, MAROON, MAROON);
    // The drive from 7th Street through the offices, and the entrance
    // from San Salvador Street, where their driveways meet the faces.
    entrance(kit, DVec2::new(58.0, -35.0), DVec2::new(0.867, -0.498), 7.0);
    entrance(kit, DVec2::new(42.1, 24.8), DVec2::new(0.519, 0.855), 7.0);
    kit.solid(&OUTLINE);
    kit.solid(&OFFICES);
    for tower in &STAIRS {
        kit.solid(tower);
    }
}

/// Way 25774762, the garage, from its east corner, its stair towers left
/// out.
const OUTLINE: [[f64; 2]; 4] = [[70.0, 6.8], [-42.5, 75.1], [-87.0, 0.3], [26.1, -67.0]];
/// The bumps in the outline: a stair tower at each corner.
const STAIRS: [[[f64; 2]; 4]; 4] = [
    [[57.3, 15.7], [59.5, 19.4], [54.0, 22.7], [51.8, 19.0]],
    [[-24.2, 64.2], [-22.0, 68.0], [-27.2, 71.1], [-29.4, 67.4]],
    [
        [-73.9, -7.5],
        [-75.9, -10.8],
        [-70.7, -13.9],
        [-68.7, -10.6],
    ],
    [[7.2, -55.8], [5.3, -59.1], [10.8, -62.4], [12.8, -59.1]],
];
/// Way 359599136, the offices along 7th Street, simplified.
const OFFICES: [[f64; 2]; 4] = [[28.2, -63.5], [38.1, -69.7], [79.0, 1.5], [70.0, 6.8]];
