//! The Spartan Recreation and Aquatic Center (2019), San José State
//! University's gym and pools where Paseo de San Carlos crosses Paseo de
//! César Chávez: a ground floor of sand-coloured stone panels, on the
//! paseo one long run of the lounge's glass set in it, under a dark ledge
//! and a long band of glass onto the fitness floor and a white
//! soffit, the gym standing above in silver panels with a sloping top, a
//! cloud of dark panels flush with its grey ends, and "SPARTANS" toward the
//! pool deck. The entrance is in the corner cut back between the paseos:
//! glass doors under the name in the stone, a white frame over the corner
//! and a white pier lettered again; beside it on César Chávez a glass room
//! stands out over the stone, and teal-framed windows and doors open in
//! the stone below it and the grey wing. Two low white blocks close the
//! pool deck's ends, the one on the paseo with service doors and louvres.
//!
//! Sources: the outlines are OpenStreetMap's (ways 1078136775, 1078136776
//! and 1078136777; © OpenStreetMap contributors, ODbL), simplified to half a
//! meter, and the height the county's. The university's newsroom and the
//! architect's project page give the program and the flat roof; the rest is
//! by eye from photographs on the university's Student Union page ("SRAC
//! Building front entrance") and newsroom, for shape and color only. No
//! photograph of the grey wing's ground floor or of the pool house's face
//! to the paseo was found: their openings are plausible, not known.

use super::kit::{dir, rect, Finish, Kit, Room};
use super::{Landmark, Replace};
use bevy::math::DVec2;

pub const REC_CENTER: Landmark = Landmark {
    name: "Spartan Recreation and Aquatic Center",
    // The middle of the building, in the same map tile as its outline.
    at: (37.334424, -121.879754),
    replaces: &[
        Replace::Named("Spartan Recreation and Aquatic Center"),
        // The block at the south end of the pool deck, which the map has
        // without a name.
        Replace::Containing(37.334464, -121.878843),
    ],
    bounds: [[-75.0, -1.5, -86.0], [103.0, 17.0, 70.0]],
    build,
};

const WHITE: Finish = Finish::Paint(0xE8E8E3, 0.6, 0.0);
/// The band of glass on the first floor, onto the fitness floor; the
/// courts are in the gym above, behind its panels.
const GLASS: Finish = Finish::Glass {
    room: Room::Fitness,
    tint: 0x4A5A66,
    floor: 4.8,
    ground: GROUND as f32,
};
/// The gym's silver ribbed metal panels.
const SILVER: Finish = Finish::Slats(0xBCC2C8, 0.35, 0.6);
/// The sand-coloured stone panels of the ground floor.
const STONE: Finish = Finish::Panels {
    rgb: 0xD9C6A4,
    size: [1.5, 1.2],
    joint: 0.025,
    tone: 0.3,
};
/// The teal frames of the windows and doors in the stone on César Chávez,
/// and their glass, onto the front desk and the offices behind it.
const TEAL: Finish = Finish::Paint(0x5C9890, 0.5, 0.3);
const OFFICES: Finish = Finish::Glass {
    room: Room::Office,
    tint: 0x3A4852,
    floor: 4.8,
    ground: GROUND as f32,
};
/// The grey panels of the wing on Paseo de César Chávez, and the dark ones
/// scattered over them and the gym's ends.
const GREY: Finish = Finish::Paint(0xA9ADB2, 0.5, 0.3);
const DARK: Finish = Finish::Paint(0x45474F, 0.55, 0.3);
const METAL: Finish = Finish::Paint(0x6D7075, 0.4, 0.6);
/// The pool deck's end blocks: their white panels, plinth, coping,
/// louvres and the lamp's glass.
const PANELS: Finish = Finish::Panels {
    rgb: 0xE8E8E3,
    size: [1.5, 1.2],
    joint: 0.02,
    tone: 0.3,
};
const PLINTH: Finish = Finish::Paint(0x8E8E8A, 0.85, 0.0);
const COPING: Finish = Finish::Paint(0xF2F2EE, 0.6, 0.0);
const LOUVRE: Finish = Finish::Slats(0x9EA3A8, 0.5, 0.4);
const LAMP: Finish = Finish::Paint(0xF4F1E2, 0.3, 0.0);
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
        kit.body.extrude(&outline, 0.0, GROUND, PANELS, ROOF);
        // A grey plinth along the foot.
        kit.fine.extrude(
            &super::kit::inset(&outline, -0.04),
            0.0,
            0.35,
            PLINTH,
            PLINTH,
        );
    }
    entrance(kit);
    pool_side(kit);
    storefronts(kit);
    pixels(kit);
    chavez(kit);
    pool_house(kit);
}

/// The windows and doors in the stone on César Chávez: how far along it,
/// how wide, and whether a door.
const CHAVEZ: [(f64, f64, bool); 5] = [
    (-19.0, 3.4, false),
    (-9.0, 3.2, true),
    (9.0, 3.0, false),
    (22.0, 3.0, false),
    (35.0, 2.0, true),
];

/// The stone face on César Chávez, `v` m along it: where it stands across.
fn chavez_face(v: f64) -> f64 {
    let [a, b, c] = [MAIN[2], MAIN[3], MAIN[4]];
    let lerp = |p: [f64; 2], q: [f64; 2]| p[0] + (q[0] - p[0]) * (v - p[1]) / (q[1] - p[1]);
    if v < b[1] {
        lerp(a, b)
    } else {
        lerp(b, c)
    }
}

/// The windows and doors in the stone on César Chávez, in teal frames.
fn chavez(kit: &mut Kit) {
    let west = ACROSS + 180.0;
    for (v, width, door) in CHAVEZ {
        let u = chavez_face(v);
        let [x, z] = at(u - 0.1, v);
        if door {
            kit.fine
                .doors([x, 0.0, z], west, [width, 2.7], [TEAL, OFFICES]);
            continue;
        }
        let f = &mut kit.fine;
        f.extrude(
            &rect(at(u - 0.04, v), [0.12, width], west),
            0.5,
            3.6,
            OFFICES,
            OFFICES,
        );
        for side in [-1.0, 1.0] {
            let jamb = rect(
                at(u - 0.12, v + side * (width / 2.0 + 0.06)),
                [0.24, 0.12],
                west,
            );
            f.extrude(&jamb, 0.4, 3.7, TEAL, TEAL);
        }
        let [x, z] = at(u - 0.12, v);
        f.strokes([x, 0.5, z], west, &frame(width, 3.1, 2), 0.07, TEAL);
        for (from, to) in [(0.4, 0.52), (3.58, 3.7)] {
            let bar = rect(at(u - 0.12, v), [0.24, width + 0.24], west);
            f.extrude(&bar, from, to, TEAL, TEAL);
        }
    }
}

/// The low white blocks at the ends of the pool deck: a coping round each,
/// and service doors and louvres in their faces to the walks: the paseo,
/// the walk to the Dining Commons and the plaza at Campus Village.
fn pool_house(kit: &mut Kit) {
    for end in [&NORTH_END, &SOUTH_END] {
        let coping = super::kit::inset(&plan(end), -0.12);
        kit.fine
            .extrude(&coping, GROUND - 0.3, GROUND, COPING, COPING);
    }
    let north = NORTH_END[0][1];
    // The south block's south face leans a little across its length.
    let ([u0, v0], [u1, v1]) = (SOUTH_END[3], SOUTH_END[2]);
    let south = |u: f64| [u, v0 + (v1 - v0) * (u - u0) / (u1 - u0)];
    service(kit, |u| [u, north], ACROSS - 90.0, 72.0, &[62.0, 82.0]);
    service(kit, south, ALONG, 66.0, &[60.0, 76.0, 84.0]);
    service(kit, |v| [90.55, v], ACROSS, 37.0, &[]);
}

/// A pair of service doors under a lamp at `door` m along a face of the
/// pool deck's blocks, `face` giving the [u, v] of a point along it, that
/// looks `facing`, and louvres at `louvres` m along it.
fn service(kit: &mut Kit, face: impl Fn(f64) -> [f64; 2], facing: f64, door: f64, louvres: &[f64]) {
    let on = |s: f64, out: f64| {
        let [u, v] = face(s);
        (DVec2::from(at(u, v)) + dir(facing) * out).to_array()
    };
    let f = &mut kit.fine;
    for &s in louvres {
        f.extrude(
            &rect(on(s, 0.04), [0.1, 3.0], facing),
            2.0,
            3.4,
            LOUVRE,
            LOUVRE,
        );
    }
    for side in [-0.6, 0.6] {
        let leaf = rect(on(door + side, 0.05), [0.06, 1.1], facing);
        f.extrude(&leaf, 0.0, 2.4, METAL, METAL);
    }
    let frame = rect(on(door, 0.03), [0.06, 2.6], facing);
    f.extrude(&frame, 0.0, 2.55, INK, INK);
    let [x, z] = on(door, 0.05);
    f.service_door([x, 0.0, z], facing, 2.2);
    // A lamp over the door.
    f.extrude(
        &rect(on(door, 0.15), [0.3, 0.45], facing),
        2.75,
        3.0,
        INK,
        INK,
    );
    let glass = rect(on(door, 0.15), [0.32, 0.36], facing);
    f.extrude(&glass, 2.68, 2.75, LAMP, LAMP);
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
    let [x, z] = at(-47.3, -34.4);
    kit.fine.door_drawn([x, 0.0, z], west, 9.0);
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

/// The lounge's glass in the stone along Paseo de San Carlos, from `u` to
/// `u`: one long run, the stone blank on either side of it.
const LOUNGE: [f64; 2] = [-18.0, 18.0];

/// The face on Paseo de San Carlos: the lounge's glass set back in the
/// stone behind stone jambs and a stone head, on a dark kerb, with dark
/// mullions about 1.5 m apart and a transom; and a dark ledge along the
/// top of the stone under the band of glass.
fn storefronts(kit: &mut Kit) {
    let north = ACROSS - 90.0;
    // The face leans a little across its length.
    let face = |u: f64| -40.75 - 0.011 * (u + 46.8);
    let out = |u: f64, by: f64| at(u, face(u) - by);
    let [u0, u1] = LOUNGE;
    let (middle, length) = ((u0 + u1) / 2.0, u1 - u0);
    let f = &mut kit.fine;
    f.extrude(
        &rect(out(middle, 0.02), [0.06, length], north),
        0.35,
        3.6,
        DOORS,
        DOORS,
    );
    f.extrude(
        &rect(out(middle, 0.08), [0.16, length], north),
        0.0,
        0.35,
        METAL,
        METAL,
    );
    f.extrude(
        &rect(out(middle, 0.1), [0.2, length + 1.2], north),
        3.6,
        4.0,
        STONE,
        STONE,
    );
    for u in [u0 - 0.3, u1 + 0.3] {
        f.extrude(
            &rect(out(u, 0.1), [0.2, 0.6], north),
            0.0,
            3.6,
            STONE,
            STONE,
        );
    }
    let count = (length / 1.5).round();
    for k in 1..count as usize {
        let u = u0 + length * k as f64 / count;
        f.extrude(
            &rect(out(u, 0.08), [0.12, 0.08], north),
            0.35,
            3.6,
            METAL,
            METAL,
        );
    }
    f.extrude(
        &rect(out(middle, 0.08), [0.12, length], north),
        2.85,
        2.95,
        METAL,
        METAL,
    );
    let [a, b] = [MAIN[14], MAIN[0]];
    let ledge = rect(out((a[0] + b[0]) / 2.0, 0.3), [0.6, a[0] - b[0]], north);
    f.extrude(&ledge, GROUND - 0.3, GROUND + 0.15, DARK, DARK);
}

/// The lines of a window frame `width` m by `height` m about the middle of
/// its foot, in `[u, v]`: its edges, `lights` lights across and a transom
/// a third of the way down.
fn frame(width: f64, height: f64, lights: u32) -> Vec<[[f64; 2]; 2]> {
    let (l, r) = (-width / 2.0, width / 2.0);
    let transom = height * 2.0 / 3.0;
    let mut lines = vec![
        [[l, 0.0], [r, 0.0]],
        [[r, 0.0], [r, height]],
        [[r, height], [l, height]],
        [[l, height], [l, 0.0]],
        [[l, transom], [r, transom]],
    ];
    for k in 1..lights {
        let u = l + width * f64::from(k) / f64::from(lights);
        lines.push([[u, 0.0], [u, height]]);
    }
    lines
}

/// The dark panels on the grey walls at the east end of the gym's face to
/// the paseo and on the grey wing: a cloud of pixels flush with the
/// panels, thick at its top corner and thinning away from it.
fn pixels(kit: &mut Kit) {
    let north = ACROSS - 90.0;
    let west = ACROSS + 180.0;
    for i in 0..14 {
        for j in 0..6 {
            let away = (f64::from(i) / 14.0).hypot(f64::from(j) / 6.0);
            let scatter = f64::from((i * 7 + j * 11 + i * j * 3) % 13) / 13.0;
            if scatter < away * 0.9 {
                continue;
            }
            let (s, y) = (1.25 * f64::from(i), 0.6 * f64::from(j));
            // From the gym's top east corner along the paseo face.
            let panel = rect(at(51.0 - s, -36.03), [0.06, 1.15], north);
            kit.fine
                .extrude(&panel, 14.6 - y - 0.5, 14.6 - y, DARK, DARK);
            // From the grey wing's top south corner along César Chávez.
            let panel = rect(at(-58.43, 42.0 - s), [0.06, 1.15], west);
            kit.fine
                .extrude(&panel, 10.6 - y - 0.5, 10.6 - y, DARK, DARK);
        }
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
