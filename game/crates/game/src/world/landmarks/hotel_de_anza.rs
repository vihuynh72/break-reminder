//! Hotel De Anza (W. H. Weeks, 1931), on West Santa Clara Street at
//! Almaden Boulevard: a slab of pale pink stucco ten storeys tall in the
//! middle and nine at the sides, its front ribbed with piers between strips
//! of windows over blue-grey spandrels and stepped up to the middle at the
//! top, on a two-storey coral base with arched windows and a marquee. On
//! the roof the hotel's name stands in rose letters on an open steel frame
//! whose two faces turn toward each end of the street.
//!
//! Sources: the outlines and heights of the tower, its middle and sides,
//! the marquee and the low wings behind are OpenStreetMap's (ways 39018269,
//! 1061223357 to 1061223362, 759083857 and 779430472; © OpenStreetMap
//! contributors, ODbL). They are rectangles square to the street, given
//! here as spans along and across it to half a meter. Wikipedia's "Hotel
//! De Anza" gives the ten-storey middle between nine-storey sides, the
//! stepped parapet, the string course over the ground floor and the band
//! of arched windows. The sign's size and angle, the piers, the fire escape
//! and the colors are by eye from photographs on Wikimedia Commons
//! (category "Hotel De Anza"), for shape and color only.

use super::kit::{arch, dir, rect, Finish, Kit, Room};
use super::{Landmark, Replace};
use crate::world::buildings::Kind;

pub const HOTEL_DE_ANZA: Landmark = Landmark {
    name: "Hotel De Anza",
    // The middle of the tower.
    at: (37.334313, -121.895009),
    replaces: &[Replace::Named("Hotel De Anza")],
    bounds: [[-34.0, -1.5, -40.5], [24.0, 44.5, 20.0]],
    build,
};

/// The stucco of the tower.
const PINK: Finish = Finish::Paint(0xF2CFC3, 0.9, 0.0);
/// The mezzanine of the base.
const SALMON: Finish = Finish::Paint(0xE09A8C, 0.9, 0.0);
/// The ground floor and the low wings behind.
const CORAL: Finish = Finish::Paint(0xC8766A, 0.9, 0.0);
/// Cast ornament on the crown and the cornice.
const RELIEF: Finish = Finish::Paint(0xC4D0D8, 0.7, 0.0);
/// The strips of windows between the piers, over blue-grey spandrels.
const STRIPS: Finish = Finish::Windows {
    kind: Kind::Apartment,
    look: 178,
    floor: FLOOR as f32,
    ground: BASE as f32,
};
/// The guest rooms' glass on the tower's ends.
const GLASS: Finish = Finish::Glass {
    room: Room::Residence,
    tint: 0x1E242A,
    floor: FLOOR as f32,
    ground: BASE as f32,
};
/// The glass of the doors and the mezzanine, onto the lobby.
const LOBBY: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: 0x1E242A,
    floor: 4.2,
    ground: 5.0,
};
/// The shop windows' glass, onto the shops.
const SHOPS: Finish = Finish::Glass {
    room: Room::Shop,
    tint: 0x1E242A,
    floor: 4.2,
    ground: 5.0,
};
const ROOF: Finish = Finish::Deck(0);
/// The marquee's pressed metal.
const METAL: Finish = Finish::Paint(0xB9BDC0, 0.4, 0.6);
const AWNING: Finish = Finish::Paint(0xE4E2DC, 0.8, 0.0);
/// The fire escape.
const IRON: Finish = Finish::Paint(0xE6E2DA, 0.7, 0.2);
/// The sign's frame.
const STEEL: Finish = Finish::Paint(0x2E3134, 0.6, 0.6);
/// The sign's letters.
const ROSE: Finish = Finish::Paint(0xB02840, 0.5, 0.0);
/// The marquee's lettering.
const INK: Finish = Finish::Paint(0x30302E, 0.8, 0.0);

/// The bearing of the front, along Santa Clara Street toward downtown.
const ALONG: f64 = 59.0;
/// The bearing the front faces, toward the street.
const FRONT: f64 = ALONG + 90.0;
/// The top of the base, where the floors of rooms start, and their height.
const BASE: f64 = 9.2;
const FLOOR: f64 = 2.95;
/// The roofs of the sides and the middle.
const SIDES: f64 = 30.9;
const MIDDLE: f64 = 35.5;
/// The tower's front wall, behind piers standing out to the outline.
const WALL: f64 = 7.25;

/// The point `u` m along the front toward downtown and `v` m toward the
/// street from the middle of the tower.
fn at(u: f64, v: f64) -> [f64; 2] {
    let p = dir(ALONG) * u + dir(FRONT) * v;
    [p.x, p.y]
}

/// The outline of the block between spans along and across the front.
fn block([u0, u1]: [f64; 2], [v0, v1]: [f64; 2]) -> Vec<[f64; 2]> {
    rect(
        at((u0 + u1) / 2.0, (v0 + v1) / 2.0),
        [u1 - u0, v1 - v0],
        ALONG,
    )
}

/// An outline through corners given along and across the front.
fn plan(corners: &[[f64; 2]]) -> Vec<[f64; 2]> {
    corners.iter().map(|&[u, v]| at(u, v)).collect()
}

/// The middles of the ten strips of windows across the front and back.
fn strips() -> impl Iterator<Item = f64> {
    (0..10).map(|k| (f64::from(k) - 4.5) * 3.0)
}

/// The bottom of floor `k` of the tower, counting from the first above the
/// base.
fn floor(k: u32) -> f64 {
    BASE + FLOOR * f64::from(k)
}

fn build(kit: &mut Kit) {
    base(kit);
    tower(kit);
    sides(kit);
    wings(kit);
    sign(kit);
}

/// The two-storey base: a coral ground floor of shop windows and awnings,
/// a salmon mezzanine with its band of arched windows, a cornice, and the
/// marquee over the door.
fn base(kit: &mut Kit) {
    let tower = block([-15.7, 15.7], [-7.7, 7.7]);
    kit.solid(&tower);
    kit.body.extrude(&tower, 0.0, 5.0, CORAL, CORAL);
    kit.body.extrude(&tower, 5.0, BASE, SALMON, SALMON);
    kit.body
        .extrude(&block([-6.25, 5.95], [7.7, 11.0]), 4.0, 5.3, METAL, METAL);
    let f = &mut kit.fine;
    let front = |[u0, u1]: [f64; 2]| block([u0, u1], [7.7, 7.78]);
    for u in strips() {
        let door = u.abs() < 6.0;
        let (sill, head) = if door { (0.0, 3.7) } else { (0.4, 3.5) };
        let glass = if door { LOBBY } else { SHOPS };
        f.extrude(&front([u - 1.1, u + 1.1]), sill, head, glass, glass);
        if !door {
            let awning = block([u - 1.3, u + 1.3], [7.7, 9.0]);
            f.extrude(&awning, 3.55, 4.15, AWNING, AWNING);
        }
    }
    // The band of arched windows: seven in the middle between two square
    // ones with balconies, and three at each side.
    let arches = (-3..=3)
        .map(|k| 1.2 * f64::from(k))
        .chain([9.6, 11.0, 12.4].into_iter().flat_map(|u| [-u, u]));
    let opening = arch(0.84, [5.8, 7.48], 0.42);
    for u in arches {
        let [x, z] = at(u, 7.74);
        f.upright(&opening, [x, 0.0, z], FRONT, 0.08, LOBBY);
    }
    for u in [-5.0, 5.0] {
        f.extrude(&front([u - 0.55, u + 0.55]), 5.9, 7.6, LOBBY, LOBBY);
        f.extrude(
            &block([u - 0.8, u + 0.8], [7.7, 8.2]),
            5.75,
            5.9,
            STEEL,
            STEEL,
        );
    }
    f.extrude(
        &block([-15.85, 15.85], [7.7, 7.95]),
        9.0,
        9.4,
        SALMON,
        SALMON,
    );
    for u in [-15.95, 15.7] {
        f.extrude(
            &block([u, u + 0.25], [-7.7, 7.95]),
            9.0,
            9.4,
            SALMON,
            SALMON,
        );
    }
    let marquee = at(-0.15, 11.05);
    f.sign(
        [marquee[0], 4.35, marquee[1]],
        FRONT,
        [4.6, 0.6, 0.06],
        "HOTEL DE ANZA",
        0.34,
        [AWNING, INK],
    );
}

/// The tower: strips of windows between piers that rise past the parapet,
/// highest in the middle, with cast ornament over the middle's top windows
/// and on the corners.
fn tower(kit: &mut Kit) {
    let b = &mut kit.body;
    b.extrude(&block([-15.7, 15.7], [-7.7, WALL]), BASE, SIDES, PINK, ROOF);
    b.extrude(&plan(&MIDDLE_PART), SIDES, MIDDLE, PINK, ROOF);
    for u in strips() {
        let top = if u.abs() < 6.0 { floor(8) } else { floor(7) } + 0.1;
        b.extrude(
            &block([u - 0.9, u + 0.9], [WALL, WALL + 0.1]),
            BASE,
            top,
            STRIPS,
            ROOF,
        );
        b.extrude(
            &block([u - 0.9, u + 0.9], [-7.8, -7.7]),
            BASE,
            floor(7) + 0.1,
            STRIPS,
            ROOF,
        );
    }
    // Piers between the strips, and wider ones at the corners.
    for k in -4_i32..=4 {
        let u = 3.0 * f64::from(k);
        let top = match k.abs() {
            0..=2 => 36.3,
            3 => 32.2,
            _ => 31.4,
        };
        b.extrude(
            &block([u - 0.6, u + 0.6], [WALL, 7.7]),
            BASE,
            top,
            PINK,
            PINK,
        );
    }
    for u in [-15.7, 14.4] {
        b.extrude(&block([u, u + 1.3], [WALL, 7.7]), BASE, 31.9, PINK, PINK);
    }

    let f = &mut kit.fine;
    for u in strips().filter(|u| u.abs() < 6.0) {
        let panel = block([u - 0.75, u + 0.75], [WALL, WALL + 0.3]);
        f.extrude(&panel, floor(8) + 0.1, 34.6, RELIEF, RELIEF);
        let crest = block([u - 0.4, u + 0.4], [WALL, WALL + 0.35]);
        f.extrude(&crest, 34.6, 35.3, RELIEF, RELIEF);
    }
    // Ornament down the top two floors of the corners, on the front and the
    // ends.
    for u in [-15.5, 14.55] {
        f.extrude(
            &block([u, u + 0.95], [7.7, 7.8]),
            27.0,
            31.5,
            RELIEF,
            RELIEF,
        );
    }
    for u in [-15.8, 15.7] {
        f.extrude(
            &block([u, u + 0.1], [6.6, 7.55]),
            27.0,
            31.5,
            RELIEF,
            RELIEF,
        );
    }
}

/// The ends of the tower: windows in a column either side, the fire escape
/// on the west end and the flue rising past the roof at its back corner.
fn sides(kit: &mut Kit) {
    let f = &mut kit.fine;
    for (u0, u1) in [(-15.78, -15.7), (15.7, 15.78)] {
        for v in [-3.85, 3.2] {
            for k in 0..7 {
                let sill = floor(k) + 0.85;
                f.extrude(
                    &block([u0, u1], [v - 0.55, v + 0.55]),
                    sill,
                    sill + 1.55,
                    GLASS,
                    GLASS,
                );
            }
            f.extrude(
                &block([u0, u1], [v - 0.45, v + 0.45]),
                5.9,
                7.7,
                LOBBY,
                LOBBY,
            );
        }
    }

    // The fire escape: a landing at each floor with a rail on its edge, and
    // a flight of steps up to the next, turning each floor.
    const OUT: [f64; 2] = [-16.6, -15.7];
    const ACROSS: [f64; 2] = [-2.9, 0.5];
    for k in 0..7 {
        let y = floor(k) - 0.1;
        f.extrude(&block(OUT, ACROSS), y, y + 0.1, IRON, IRON);
        f.extrude(
            &block([-16.6, -16.54], ACROSS),
            y + 0.95,
            y + 1.0,
            IRON,
            IRON,
        );
        if k < 6 {
            for step in 0..4 {
                let s = f64::from(step);
                let v = if k % 2 == 0 {
                    -2.4 + 0.6 * s
                } else {
                    -0.6 - 0.6 * s
                };
                let rise = y + FLOOR * (s + 1.0) / 5.0;
                f.extrude(
                    &block([-16.4, -15.8], [v, v + 0.6]),
                    rise,
                    rise + 0.08,
                    IRON,
                    IRON,
                );
            }
        }
    }
    for v in ACROSS {
        let post = block([-16.6, -16.54], [v - 0.03, v + 0.03]);
        f.extrude(&post, floor(0) - 0.1, floor(6) + 0.9, IRON, IRON);
    }

    let flue = at(-15.7, -8.4);
    kit.body.cylinder(flue, 0.7, 0.0, 32.4, PINK, PINK);
    kit.fine.cylinder(flue, 0.9, 31.6, 32.6, RELIEF, RELIEF);
    kit.fine.cylinder(flue, 0.45, 32.6, 33.8, METAL, METAL);
}

/// The low wings behind the tower and the porch at its east end.
fn wings(kit: &mut Kit) {
    for (outline, top, walls) in [
        (plan(&BACK_WING), 8.95, CORAL),
        (plan(&BACK_HALL), 8.26, CORAL),
        (block([7.05, 15.7], [-21.0, -7.7]), 15.14, PINK),
        (block([15.7, 19.85], [-7.6, -2.75]), 4.5, CORAL),
    ] {
        kit.body.extrude(&outline, 0.0, top, walls, ROOF);
        kit.solid(&outline);
    }
}

/// The sign: HOTEL over DE ANZA on each of two faces meeting in a point
/// toward the street, each turned toward one end of Santa Clara Street and
/// reading from both sides, on a braced frame of posts and chords standing
/// on the roof. It is what the hotel is known by from afar.
fn sign(kit: &mut Kit) {
    const APEX: [f64; 2] = [0.0, 5.2];
    /// Each face's length and its angle back from the front.
    const LENGTH: f64 = 14.5;
    const SPREAD: f64 = 58.0;
    /// Each line's letters: how tall, and how high their foot is.
    const LINES: [(&str, f64, f64); 2] = [("DE ANZA", 2.5, 38.8), ("HOTEL", 2.1, 41.65)];
    /// The frame's chords, across its legs, under, between and over the
    /// letters, and its top.
    const CHORDS: [f64; 4] = [36.9, 38.5, 41.45, 43.8];
    const TOP: f64 = 43.95;

    let s = &mut kit.signature;
    let (cos, sin) = (SPREAD.to_radians().cos(), SPREAD.to_radians().sin());
    let along = |side: f64, d: f64| at(APEX[0] + side * d * cos, APEX[1] - d * sin);
    let up = |[x, z]: [f64; 2], y: f64| [x, y, z];
    let apex = along(1.0, 0.0);
    s.bar(up(apex, SIDES), up(apex, TOP), 0.2, STEEL);
    for side in [-1.0, 1.0] {
        let facing = FRONT - side * SPREAD;
        // The letters stand just in front of the frame.
        let [x, z] = along(side, LENGTH / 2.0);
        let ahead = dir(facing) * 0.12;
        for (text, letter, foot) in LINES {
            let at = [x + ahead.x, foot, z + ahead.y];
            s.letters_both(at, facing, text, letter, ROSE);
        }
        let end = along(side, LENGTH);
        for y in CHORDS {
            s.bar(up(apex, y), up(end, y), 0.15, STEEL);
        }
        // A post at each quarter, and the bays between braced across.
        for k in 1..=4 {
            let p = along(side, LENGTH * f64::from(k - 1) / 4.0);
            let q = along(side, LENGTH * f64::from(k) / 4.0);
            s.bar(up(q, SIDES), up(q, TOP), 0.2, STEEL);
            s.bar(up(p, CHORDS[0]), up(q, CHORDS[3]), 0.12, STEEL);
            s.bar(up(p, CHORDS[3]), up(q, CHORDS[0]), 0.12, STEEL);
        }
    }
    let ends = [along(-1.0, LENGTH), along(1.0, LENGTH)];
    for y in CHORDS {
        s.bar(up(ends[0], y), up(ends[1], y), 0.15, STEEL);
    }
}

// Outlines from OpenStreetMap, as corners along and across the front from
// the middle of the tower.

/// Way 1061223358, the middle's roof above the sides, with the front wall
/// set behind its piers.
const MIDDLE_PART: [[f64; 2]; 8] = [
    [-2.3, -7.7],
    [8.9, -7.7],
    [8.9, 3.0],
    [5.95, 3.0],
    [5.95, WALL],
    [-6.25, WALL],
    [-6.25, -2.75],
    [-2.3, -2.75],
];
/// Way 1061223361, the low wing behind the west end.
const BACK_WING: [[f64; 2]; 6] = [
    [-18.05, -25.75],
    [-4.8, -25.75],
    [-4.8, -18.2],
    [7.05, -18.2],
    [7.05, -7.7],
    [-18.05, -7.7],
];
/// Way 1061223360, the hall behind.
const BACK_HALL: [[f64; 2]; 6] = [
    [-4.8, -18.2],
    [7.05, -18.2],
    [7.05, -21.0],
    [16.0, -21.0],
    [16.0, -33.9],
    [-4.8, -33.9],
];
