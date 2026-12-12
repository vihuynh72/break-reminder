//! The Spartan Recreation and Aquatic Center (Gensler, 2019), San José
//! State University's gym and pools where Paseo de San Carlos crosses Paseo
//! de César Chávez: a white ground floor under a long band of glass and a
//! white soffit, the gym standing above in silver ribbed panels with a
//! sloping top and "SPARTANS" toward the pool deck, a dark panelled wing on
//! César Chávez, and white fibre-cement fins set at angles along both
//! paseos either side of the glass entrance in the corner between them. Two
//! low white blocks close the pool deck's ends.
//!
//! Sources: the outlines are OpenStreetMap's (ways 1078136775, 1078136776
//! and 1078136777; © OpenStreetMap contributors, ODbL), simplified to half a
//! meter, and the height the county's. The university's newsroom and
//! Gensler's project page give the program, the fins and the flat roof; the
//! rest is by eye from photographs on the university's newsroom, for shape
//! and color only.

use super::kit::{dir, rect, Finish, Kit};
use super::{Landmark, Replace};
use crate::world::buildings::Kind;

pub const REC_CENTER: Landmark = Landmark {
    name: "Spartan Recreation and Aquatic Center",
    // The middle of the building, in the same map tile as its outline.
    at: (37.334424, -121.879754),
    replaces: &[Replace::Named("Spartan Recreation and Aquatic Center")],
    bounds: [[-75.0, -1.5, -86.0], [103.0, 17.0, 70.0]],
    build,
};

const WHITE: Finish = Finish::Paint(0xE8E8E3, 0.6, 0.0);
/// The band of glass on the first floor, and the entrance.
const GLASS: Finish = Finish::Windows {
    kind: Kind::Tower,
    look: 5,
    floor: 4.8,
    ground: 4.8,
};
/// The gym's silver ribbed metal panels.
const SILVER: Finish = Finish::Slats(0xBCC2C8, 0.35, 0.6);
/// The dark grey panels of the wing on Paseo de César Chávez.
const DARK: Finish = Finish::Paint(0x5E5D68, 0.55, 0.3);
/// Doors and shopfront glass in the white ground floor.
const DOORS: Finish = Finish::Paint(0x2F3840, 0.1, 0.6);
const INK: Finish = Finish::Paint(0x3C4656, 0.5, 0.2);
const ROOF: Finish = Finish::Deck(5);

/// The ground floor, the glass band and the soffit over it, and the gym.
const GROUND: f64 = 4.8;
const BAND: f64 = 9.6;
const SOFFIT: f64 = 10.6;
const GYM: f64 = 15.8;
/// The bearing toward the pool deck (east-north-east), and along Paseo de
/// César Chávez southward.
const ACROSS: f64 = 59.5;
const ALONG: f64 = ACROSS + 90.0;

fn build(kit: &mut Kit) {
    let main = plan(&MAIN);
    kit.solid(&main);
    let b = &mut kit.body;
    b.extrude(&main, 0.0, GROUND, WHITE, ROOF);
    b.extrude(&main, GROUND, BAND, GLASS, ROOF);
    b.extrude(&super::kit::inset(&main, -1.2), BAND, SOFFIT, WHITE, ROOF);
    // The gym, its top sloping up toward the pool deck.
    let gym = plan(&GYM_BOX);
    b.sloped(&gym, SOFFIT, [GYM - 2.2, GYM], ACROSS, SILVER, ROOF);
    // The dark wing on Paseo de César Chávez.
    let wing = plan(&WING);
    b.extrude(&wing, GROUND, SOFFIT + 0.6, DARK, ROOF);
    for end in [&NORTH_END, &SOUTH_END] {
        let outline = plan(end);
        kit.solid(&outline);
        kit.body.extrude(&outline, 0.0, GROUND, WHITE, ROOF);
    }
    entrance(kit);
    pool_side(kit);
    fins(kit);
}

/// The point `u` m toward the pool deck and `v` m along Paseo de César
/// Chávez southward from the landmark's point.
fn at(u: f64, v: f64) -> [f64; 2] {
    (dir(ACROSS) * u + dir(ALONG) * v).to_array()
}

fn plan(points: &[[f64; 2]]) -> Vec<[f64; 2]> {
    points.iter().map(|&[u, v]| at(u, v)).collect()
}

/// The glass entrance in the corner between the paseos, full height to the
/// soffit, with its doors toward Paseo de San Carlos.
fn entrance(kit: &mut Kit) {
    let glass = plan(&[
        [-56.5, -40.6],
        [-46.9, -40.6],
        [-47.2, -28.0],
        [-56.5, -27.6],
    ]);
    kit.body.extrude(&glass, 0.0, BAND, GLASS, ROOF);
    kit.solid(&glass);
    door(kit, [-51.7, -40.6], ACROSS - 90.0, 6.0);
}

/// The pool deck's side: glass doors in the white ground floor and the
/// gym's lettering.
fn pool_side(kit: &mut Kit) {
    for v in [-30.0, -16.0, -2.0] {
        door(kit, [56.3, v], ACROSS, 7.0);
    }
    let [x, z] = at(GYM_BOX[1][0] + 0.05, -14.0);
    kit.signature
        .letters([x, 12.2, z], ACROSS, "SPARTANS", 2.4, INK);
}

/// Glass doors `width` m wide in the wall at `[u, v]` facing `facing`, a
/// little proud of it.
fn door(kit: &mut Kit, [u, v]: [f64; 2], facing: f64, width: f64) {
    let panel = rect(at(u, v), [0.2, width], facing);
    kit.fine.extrude(&panel, 0.0, 3.0, DOORS, DOORS);
}

/// White fibre-cement fins standing out of the white ground floor and the
/// glass band along both paseos, turned to four angles in a repeating run.
fn fins(kit: &mut Kit) {
    let turns = [20.0, -10.0, 35.0, 5.0];
    let mut k = 0;
    // The north face on Paseo de San Carlos, then the west face on César
    // Chávez, each as a run from one corner to the next.
    for (from, to, out) in [
        ([-46.0, -41.2], [53.0, -42.3], ACROSS - 90.0),
        ([-56.8, -26.0], [-57.0, -13.0], ACROSS + 180.0),
    ] {
        let length = f64::hypot(to[0] - from[0], to[1] - from[1]);
        let count = (length / 1.6) as usize;
        for j in 0..=count {
            let t = j as f64 / count as f64;
            let [u, v] = [
                from[0] + (to[0] - from[0]) * t,
                from[1] + (to[1] - from[1]) * t,
            ];
            let fin = rect(at(u, v), [0.9, 0.1], out + turns[k % turns.len()]);
            kit.fine.extrude(&fin, 0.6, BAND, WHITE, WHITE);
            k += 1;
        }
    }
}

// Outlines in meters toward the pool deck and along Paseo de César Chávez
// southward from the landmark's point (see [`at`]).

/// Way 1078136775: the building, its corner on the paseos cut back for the
/// entrance.
const MAIN: [[f64; 2]; 15] = [
    [-46.8, -40.7],
    [-47.4, -28.3],
    [-56.3, -27.3],
    [-56.9, 17.6],
    [-57.3, 42.5],
    [-21.6, 42.2],
    [-21.3, 25.0],
    [-18.4, 18.2],
    [-5.6, 15.6],
    [37.6, 15.5],
    [37.6, 12.1],
    [56.3, 12.2],
    [56.3, -4.8],
    [53.8, -4.9],
    [53.9, -41.8],
];
/// The gym, standing back from the soffit's edge, with three courts.
const GYM_BOX: [[f64; 2]; 4] = [[-25.0, -36.0], [48.0, -36.0], [48.0, 8.0], [-25.0, 8.0]];
/// The wing on Paseo de César Chávez, its upper floors standing out over
/// the ground floor.
const WING: [[f64; 2]; 4] = [[-58.4, -12.0], [-34.0, -12.0], [-34.0, 43.7], [-58.7, 43.7]];
/// Way 1078136776, the block at the north end of the pool deck.
const NORTH_END: [[f64; 2]; 4] = [[53.9, -41.8], [90.5, -41.8], [90.5, -28.4], [53.9, -28.4]];
/// Way 1078136777, the block at the south end of the pool deck.
const SOUTH_END: [[f64; 2]; 4] = [[52.6, 33.1], [90.5, 32.8], [90.6, 41.1], [52.6, 41.4]];
