//! Sweeney Hall at San José State University, on Paseo de San Carlos west
//! of Paseo de César Chávez: red brick with punched windows round a
//! courtyard, four floors under a thin flat roof that overhangs the walls
//! on a pale fascia.
//!
//! Sources: the outline and height are OpenStreetMap's (relation 22496,
//! outer way 25774824, 15.6 m; © OpenStreetMap contributors, ODbL). The
//! courtyard (inner way 25774825) is closed over, as it cannot be seen
//! from the paths. The brick and the roof are by eye from a photograph on
//! Wikimedia Commons ("Modern Brick Building (2530369838)"), for shape and
//! color only.

use super::kit::{inset, Finish, Kit};
use super::{Landmark, Replace};
use crate::world::buildings::Kind;

pub const SWEENEY_HALL: Landmark = Landmark {
    name: "Sweeney Hall",
    // The middle of the courtyard.
    at: (37.333885, -121.880985),
    replaces: &[Replace::Named("Sweeney Hall")],
    bounds: [[-40.0, -1.5, -42.0], [43.0, 16.5, 40.0]],
    build,
};

/// Red brick with punched windows, floors 3.7 m apart over a 4.4 m ground
/// floor.
const BRICK: Finish = Finish::Windows {
    kind: Kind::Office,
    look: 0,
    floor: 3.7,
    ground: 4.4,
};
/// The pale fascia of the roof's overhang.
const FASCIA: Finish = Finish::Paint(0xD9D8D0, 0.6, 0.1);
const ROOF: Finish = Finish::Deck(0);

/// The top of the walls, and of the overhanging roof slab on them.
const EAVES: f64 = 15.3;
const TOP: f64 = 15.65;

fn build(kit: &mut Kit) {
    kit.body.extrude(&OUTLINE, 0.0, EAVES, BRICK, ROOF);
    kit.body
        .extrude(&inset(&OUTLINE, -0.6), EAVES, TOP, FASCIA, ROOF);
    kit.solid(&OUTLINE);
}

/// Outer way 25774825 of relation 22496, from its south corner.
const OUTLINE: [[f64; 2]; 22] = [
    [-13.5, 38.6],
    [-15.8, 34.8],
    [-17.6, 35.8],
    [-24.8, 23.7],
    [-19.7, 20.7],
    [-37.2, -8.7],
    [-34.8, -10.1],
    [-38.2, -15.9],
    [0.1, -38.8],
    [0.8, -37.6],
    [5.5, -40.4],
    [8.1, -35.9],
    [10.5, -37.3],
    [13.9, -31.5],
    [19.3, -34.8],
    [36.4, -6.0],
    [35.3, -5.4],
    [41.7, 5.4],
    [34.9, 9.5],
    [35.5, 10.6],
    [-9.5, 37.5],
    [-10.1, 36.5],
];
