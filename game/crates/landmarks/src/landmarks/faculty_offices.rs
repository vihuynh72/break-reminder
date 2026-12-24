//! The Faculty Offices of San José State University, the long low range
//! between Dwight Bentel Hall and the Spartan Complex: two flat-roofed
//! floors of pale stucco, 64 m long and 12 m deep, with a row of office
//! windows on each floor of both long faces and a stair at its east end.
//!
//! Sources: the outline and its height, 8.29 m, are OpenStreetMap's way
//! 25774806 (© OpenStreetMap contributors, ODbL), simplified to half a
//! meter. It was finished in 1959. No photograph of it that could be seen
//! was found, so it is kept plain: the stucco and the windows follow its
//! neighbours of the same years, and are to be checked.

use super::kit::{dir, rect, Finish, Kit, Room};
use super::{Landmark, Replace};

pub const FACULTY_OFFICES: Landmark = Landmark {
    name: "Faculty Offices",
    // The middle of OpenStreetMap's outline.
    at: (37.334622, -121.882525),
    replaces: &[Replace::Named("Faculty Offices")],
    bounds: [[-42.0, -1.5, -40.0], [40.0, 10.0, 40.0]],
    build,
};

const STUCCO: Finish = Finish::Stucco(0xD9D2C2);
/// The office windows' glass, onto offices.
const GLASS: Finish = Finish::Glass {
    room: Room::Office,
    tint: 0x2A3136,
    floor: 4.0,
    ground: 4.0,
};
const FRAME: Finish = Finish::Paint(0xE4E2DA, 0.5, 0.2);
/// The stair's doors' glass and their aluminium.
const DOORS: Finish = Finish::Glass {
    room: Room::Stair,
    tint: 0x2A3136,
    floor: 4.0,
    ground: 4.0,
};
const METAL: Finish = Finish::Paint(0xB4B8BA, 0.4, 0.6);
const ROOF: Finish = Finish::Deck(0);

/// The campus grid toward 10th Street and toward San Salvador Street.
const ALONG: f64 = 58.6;
const SOUTH: f64 = ALONG + 90.0;
const TOP: f64 = 8.29;

/// The point `u` m toward 10th Street and `v` m toward San Salvador Street
/// from OpenStreetMap's middle.
fn at(u: f64, v: f64) -> [f64; 2] {
    let p = dir(ALONG) * u + dir(SOUTH) * v;
    [p.x, p.y]
}

fn block([u0, u1]: [f64; 2], [v0, v1]: [f64; 2]) -> Vec<[f64; 2]> {
    rect(
        at((u0 + u1) / 2.0, (v0 + v1) / 2.0),
        [u1 - u0, v1 - v0],
        ALONG,
    )
}

fn build(kit: &mut Kit) {
    let outline: Vec<[f64; 2]> = PLAN.iter().map(|&[u, v]| at(u, v)).collect();
    kit.body.extrude(&outline, 0.0, TOP, STUCCO, ROOF);
    kit.solid(&outline);
    let f = &mut kit.fine;
    // The stair's glass doors at the east end, where the university's
    // access map marks the entrance.
    let [x, z] = at(28.3, -1.85);
    f.doors([x, 0.0, z], ALONG, [1.8, 2.3], [METAL, DOORS]);
    // A window every 3.2 m on both floors of the long faces, in a light
    // frame. The faces are not square to the grid, so each window stands
    // on its face where it is.
    for ([a, b], out) in [([PLAN[1], PLAN[2]], -1.0), ([PLAN[9], PLAN[10]], 1.0)] {
        let face = |u: f64| a[1] + (b[1] - a[1]) * (u - a[0]) / (b[0] - a[0]);
        for k in 0..18 {
            let u = -35.0 + 3.2 * k as f64;
            let skin = |d: f64| {
                let (p, q) = (face(u) - out * 0.03, face(u) + out * d);
                [p.min(q), p.max(q)]
            };
            for sill in [1.0, 5.0] {
                f.extrude(
                    &block([u - 0.85, u + 0.85], skin(0.06)),
                    sill - 0.1,
                    sill + 1.7,
                    FRAME,
                    FRAME,
                );
                f.extrude(
                    &block([u - 0.75, u + 0.75], skin(0.08)),
                    sill,
                    sill + 1.6,
                    GLASS,
                    GLASS,
                );
            }
        }
    }
}

/// Way 25774806, as corners toward 10th Street and toward San Salvador
/// Street from its middle.
const PLAN: [[f64; 2]; 12] = [
    [-39.8, 3.9],
    [-39.7, -9.3],
    [23.8, -8.8],
    [23.8, -3.3],
    [28.2, -3.3],
    [28.2, -0.4],
    [23.8, -0.5],
    [23.7, 4.5],
    [20.0, 4.5],
    [20.0, 3.0],
    [-36.1, 2.5],
    [-36.1, 4.0],
];
