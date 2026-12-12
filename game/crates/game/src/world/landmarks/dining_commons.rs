//! The Dining Commons, San José State University's dining hall on East San
//! Salvador Street west of Joe West Hall: one tall floor, glass between
//! pale piers under a deep cream fascia, with dark mullions, a base and a
//! transom, and doors toward the campus and toward San Salvador.
//!
//! Sources: the outline and height are OpenStreetMap's (way 25774754; ©
//! OpenStreetMap contributors, ODbL). No photograph of it was found: its
//! look is a plain guess, and its doors stand in the middle of the faces
//! to the campus and the street, as the university's access map marks no
//! door of its own.

use super::kit::{dir, inset, rect, Finish, Kit, Room};
use super::storefront::{Door, Storefront};
use super::{Landmark, Replace};
use bevy::math::DVec2;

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
/// The piers, and the mullions' and doors' dark bronze.
const PIER: Finish = Finish::Paint(0xDDD3BF, 0.8, 0.0);
const BRONZE: Finish = Finish::Paint(0x4A3F35, 0.5, 0.3);
/// The doors' glass, onto the tables.
const DOORS: Finish = Finish::Glass {
    room: Room::Dining,
    tint: 0x56626A,
    floor: GLASS_TOP as f32,
    ground: GLASS_TOP as f32,
};
const ROOF: Finish = Finish::Deck(4);

const GLASS_TOP: f64 = 6.5;
/// OpenStreetMap's height.
const TOP: f64 = 9.1;
/// The bearing along San Salvador eastward, and across it southward.
const ACROSS: f64 = 59.5;
const ALONG: f64 = ACROSS + 90.0;

fn build(kit: &mut Kit) {
    let hall = HALL.map(|[u, v]| at(u, v));
    kit.solid(&hall);
    let b = &mut kit.body;
    b.extrude(&hall, 0.0, GLASS_TOP, GLASS, ROOF);
    b.extrude(&inset(&hall, -0.6), GLASS_TOP, TOP, FASCIA, ROOF);
    // A door in the middle of the face to the campus and of the face to
    // San Salvador, each under a canopy.
    let doors: [Door; 2] = [
        (DVec2::from(at(-12.4, -29.0)), ACROSS - 90.0, 3.2),
        (DVec2::from(at(-12.3, 27.25)), ALONG, 3.2),
    ];
    let front = Storefront {
        piers: PIER,
        spacing: 6.0,
        frame: BRONZE,
        glass: DOORS,
        top: GLASS_TOP,
    };
    front.draw(&mut kit.fine, &hall, &doors);
    for (d, facing, width) in doors {
        let canopy = rect(
            (d + dir(facing) * 1.4).to_array(),
            [2.8, width + 2.4],
            facing,
        );
        kit.fine.extrude(&canopy, 3.3, 3.55, PIER, PIER);
    }
}

/// The point `u` m along San Salvador eastward and `v` m across it
/// southward from the landmark's point.
fn at(u: f64, v: f64) -> [f64; 2] {
    (dir(ACROSS) * u + dir(ALONG) * v).to_array()
}

/// Way 25774754, in meters along San Salvador eastward and across it
/// southward from the landmark's point.
const HALL: [[f64; 2]; 4] = [[-33.4, 27.4], [-33.7, -28.9], [8.8, -29.1], [9.1, 27.1]];
