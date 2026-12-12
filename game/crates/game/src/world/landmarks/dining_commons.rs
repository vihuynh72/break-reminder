//! The Dining Commons, San José State University's dining hall on East San
//! Salvador Street west of Joe West Hall: one tall floor, glass between
//! piers under a deep cream fascia.
//!
//! Sources: the outline and height are OpenStreetMap's (way 25774754; ©
//! OpenStreetMap contributors, ODbL). No photograph of it was found: its
//! look is a plain guess.

use super::kit::{dir, inset, Finish, Kit, Room};
use super::{Landmark, Replace};

pub const DINING_COMMONS: Landmark = Landmark {
    name: "Dining Commons",
    // Inside the hall's east end, in the same map tile as the outline.
    at: (37.334123, -121.878389),
    // The map joins the hall to Joe West Hall under this name; the Joe West
    // Hall landmark replaces it too.
    replaces: &[Replace::Named("Dining Commons")],
    bounds: [[-47.0, -1.5, -32.0], [24.0, 10.0, 46.0]],
    build,
};

/// The glass between the piers, onto the tables and the counter.
const GLASS: Finish = Finish::Glass {
    room: Room::Dining,
    tint: 0x3A4650,
    floor: GLASS_TOP as f32,
    ground: GLASS_TOP as f32,
};
const FASCIA: Finish = Finish::Stucco(0xE6DCC8);
const ROOF: Finish = Finish::Deck(4);

const GLASS_TOP: f64 = 6.5;
/// OpenStreetMap's height.
const TOP: f64 = 9.1;
/// The bearing along San Salvador eastward, and across it southward.
const ACROSS: f64 = 59.5;
const ALONG: f64 = ACROSS + 90.0;

fn build(kit: &mut Kit) {
    let hall = HALL.map(|[u, v]| (dir(ACROSS) * u + dir(ALONG) * v).to_array());
    kit.solid(&hall);
    let b = &mut kit.body;
    b.extrude(&hall, 0.0, GLASS_TOP, GLASS, ROOF);
    b.extrude(&inset(&hall, -0.6), GLASS_TOP, TOP, FASCIA, ROOF);
}

/// Way 25774754, in meters along San Salvador eastward and across it
/// southward from the landmark's point.
const HALL: [[f64; 2]; 4] = [[-33.4, 27.4], [-33.7, -28.9], [8.8, -29.1], [9.1, 27.1]];
