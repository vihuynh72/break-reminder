//! The Spartan Recreation and Aquatic Center (Gensler, 2019), San José
//! State University's gym and pools where Paseo de San Carlos crosses Paseo
//! de César Chávez: a ground floor of sand-coloured stone with shopfronts
//! under a long band of glass and a white soffit, the gym standing above
//! in silver panels with a sloping top, dark panels scattered over its
//! grey ends, and "SPARTANS" toward the pool deck. The entrance is in the
//! corner cut back between the paseos: glass doors under the name in the
//! stone, a white frame over the corner and a white pier lettered again;
//! beside it on César Chávez a glass room stands out over the stone. Two
//! low white blocks close the pool deck's ends.
//!
//! Sources: the outlines are OpenStreetMap's (ways 1078136775, 1078136776
//! and 1078136777; © OpenStreetMap contributors, ODbL), simplified to half a
//! meter, and the height the county's. The university's newsroom and
//! Gensler's project page give the program and the flat roof; the rest is
//! by eye from photographs on the university's Student Union page ("SRAC
//! Building front entrance") and newsroom, for shape and color only.

use super::kit::{dir, rect, Finish, Kit, Room};
use super::{Landmark, Replace};

pub const REC_CENTER: Landmark = Landmark {
    name: "Spartan Recreation and Aquatic Center",
    // The middle of the building, in the same map tile as its outline.
    at: (37.334424, -121.879754),
    replaces: &[Replace::Named("Spartan Recreation and Aquatic Center")],
    bounds: [[-75.0, -1.5, -86.0], [103.0, 17.0, 70.0]],
    build,
};

const WHITE: Finish = Finish::Paint(0xE8E8E3, 0.6, 0.0);
/// The band of glass on the first floor, onto the courts, and the
/// entrance's.
const GLASS: Finish = Finish::Glass {
    room: Room::Gym,
    tint: 0x4A5A66,
    floor: 4.8,
    ground: GROUND as f32,
};
/// The gym's silver ribbed metal panels.
const SILVER: Finish = Finish::Slats(0xBCC2C8, 0.35, 0.6);
/// The sand-coloured stone of the ground floor.
const STONE: Finish = Finish::Stucco(0xD9C6A4);
/// The grey panels of the wing on Paseo de César Chávez, and the dark ones
/// scattered over them and the gym's ends.
const GREY: Finish = Finish::Paint(0xA9ADB2, 0.5, 0.3);
const DARK: Finish = Finish::Paint(0x45474F, 0.55, 0.3);
const METAL: Finish = Finish::Paint(0x6D7075, 0.4, 0.6);
/// The name's cast letters.
const BRONZE: Finish = Finish::Paint(0x3B342C, 0.5, 0.4);
/// Doors and shopfront glass in the white ground floor, onto the lobby.
const DOORS: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: 0x2F3840,
    floor: 4.8,
    ground: GROUND as f32,
};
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
    b.extrude(&main, 0.0, GROUND, STONE, ROOF);
    b.extrude(&main, GROUND, BAND, GLASS, ROOF);
    b.extrude(&super::kit::inset(&main, -1.2), BAND, SOFFIT, WHITE, ROOF);
    // The gym, its top sloping up toward the pool deck.
    let gym = plan(&GYM_BOX);
    b.sloped(&gym, SOFFIT, [GYM - 2.2, GYM], ACROSS, SILVER, ROOF);
    // On Paseo de César Chávez, a glass room over the stone with a white
    // frame, then grey panels.
    let room = plan(&GLASS_ROOM);
    b.extrude(&room, GROUND, BAND + 0.4, GLASS, ROOF);
    b.extrude(
        &super::kit::inset(&room, -0.4),
        BAND + 0.4,
        SOFFIT + 0.6,
        WHITE,
        ROOF,
    );
    b.extrude(&plan(&GREY_WING), GROUND, SOFFIT + 0.6, GREY, ROOF);
    for end in [&NORTH_END, &SOUTH_END] {
        let outline = plan(end);
        kit.solid(&outline);
        kit.body.extrude(&outline, 0.0, GROUND, WHITE, ROOF);
    }
    entrance(kit);
    pool_side(kit);
    storefronts(kit);
    pixels(kit);
}

/// The point `u` m toward the pool deck and `v` m along Paseo de César
/// Chávez southward from the landmark's point.
fn at(u: f64, v: f64) -> [f64; 2] {
    (dir(ACROSS) * u + dir(ALONG) * v).to_array()
}

fn plan(points: &[[f64; 2]]) -> Vec<[f64; 2]> {
    points.iter().map(|&[u, v]| at(u, v)).collect()
}

/// The entrance in the corner cut back between the paseos: glass doors in
/// a dark frame under the name in the stone, a white frame over the corner
/// at the height of the soffit, and a white pier at its outer corner with
/// the name again.
fn entrance(kit: &mut Kit) {
    let west = ACROSS + 180.0;
    let frame = rect(at(-47.15, -34.4), [0.3, 9.0], west);
    kit.body.extrude(&frame, 0.0, 3.4, DOORS, DOORS);
    for k in 0..4 {
        let mullion = rect(at(-47.35, -38.0 + 2.4 * f64::from(k)), [0.1, 0.12], west);
        kit.fine.extrude(&mullion, 0.0, 3.4, METAL, METAL);
    }
    let canopy = plan(&[
        [-58.5, -42.5],
        [-46.8, -42.5],
        [-46.8, -27.0],
        [-58.5, -27.0],
    ]);
    kit.body.extrude(&canopy, BAND, SOFFIT + 0.5, WHITE, ROOF);
    let pier = plan(&[
        [-58.5, -31.5],
        [-53.0, -31.5],
        [-53.0, -27.0],
        [-58.5, -27.0],
    ]);
    kit.body.extrude(&pier, 0.0, BAND, WHITE, WHITE);
    kit.solid(&pier);
    let [x, z] = at(-47.31, -34.4);
    let [px, pz] = at(-55.75, -31.56);
    for (line, y) in [("SPARTAN RECREATION", 4.2), ("AND AQUATIC CENTER", 3.62)] {
        kit.fine.letters([x, y, z], west, line, 0.45, BRONZE);
        kit.fine
            .letters([px, y + 0.4, pz], ACROSS - 90.0, line, 0.3, BRONZE);
    }
}

/// Shopfront glass in the stone along Paseo de San Carlos.
fn storefronts(kit: &mut Kit) {
    let north = ACROSS - 90.0;
    for k in 0..9 {
        let u = -38.0 + 10.5 * f64::from(k);
        let v = -40.75 - 0.011 * (u + 46.8);
        let pane = rect(at(u, v), [0.2, 5.5], north);
        kit.fine.extrude(&pane, 0.5, 3.6, DOORS, DOORS);
    }
}

/// The scatter of dark panels on the grey walls at the ends of the gym and
/// on the grey wing.
fn pixels(kit: &mut Kit) {
    let north = ACROSS - 90.0;
    let west = ACROSS + 180.0;
    for k in 0..28 {
        let a = f64::from(k * 7 % 17);
        let b = f64::from(k * 5 % 6);
        let along = |from: f64| from + a * 1.1 + f64::from(k % 2) * 0.5;
        // On the gym's face to Paseo de San Carlos, toward its east end.
        let panel = rect(at(along(30.0), -36.1), [0.24, 1.2], north);
        kit.fine
            .extrude(&panel, 11.0 + b * 0.55, 11.7 + b * 0.55, DARK, DARK);
        // On the grey wing's face to Paseo de César Chávez.
        let panel = rect(at(-58.5, along(22.0)), [0.24, 1.2], west);
        kit.fine
            .extrude(&panel, 6.0 + b * 0.75, 6.7 + b * 0.75, DARK, DARK);
    }
}

/// The pool deck's side: glass doors in the white ground floor and the
/// gym's lettering.
fn pool_side(kit: &mut Kit) {
    for v in [-30.0, -16.0, -2.0] {
        door(kit, [56.3, v], ACROSS, 7.0);
    }
    let [x, z] = at(GYM_BOX[1][0] + 0.05, -14.0);
    kit.signature
        .letters([x, 12.9, z], ACROSS, "SPARTANS", 2.4, INK);
}

/// Two pairs of glass doors `width` m wide in all in the wall at `[u, v]`
/// facing `facing`, a little proud of it.
fn door(kit: &mut Kit, [u, v]: [f64; 2], facing: f64, width: f64) {
    for side in [-1.0, 1.0] {
        let [x, z] = at(u + 0.1, v + side * width / 4.0);
        kit.fine.doors(
            [x, 0.0, z],
            facing,
            [width / 2.0 - 0.2, 2.8],
            [METAL, DOORS],
        );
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
const GYM_BOX: [[f64; 2]; 4] = [[-25.0, -36.0], [52.0, -36.0], [52.0, 8.0], [-25.0, 8.0]];
/// On Paseo de César Chávez, the glass room standing out over the ground
/// floor beside the entrance, and the grey wing south of it.
const GLASS_ROOM: [[f64; 2]; 4] = [[-58.4, -26.5], [-40.0, -26.5], [-40.0, 2.0], [-58.4, 2.0]];
const GREY_WING: [[f64; 2]; 4] = [[-58.4, 2.0], [-34.0, 2.0], [-34.0, 43.7], [-58.4, 43.7]];
/// Way 1078136776, the block at the north end of the pool deck.
const NORTH_END: [[f64; 2]; 4] = [[53.9, -41.8], [90.5, -41.8], [90.5, -28.4], [53.9, -28.4]];
/// Way 1078136777, the block at the south end of the pool deck.
const SOUTH_END: [[f64; 2]; 4] = [[52.6, 33.1], [90.5, 32.8], [90.6, 41.1], [52.6, 41.4]];
