//! The Dr. Martin Luther King Jr. Library (Carrier Johnson with Gunnar
//! Birkerts, 2003), the joint city and university library at East San
//! Fernando and South 4th Streets: eight floors of pale precast concrete
//! banded with ribbon windows under bronze sunshades; a four-storey block on
//! a pier over the glazed entrance at the corner; a glass atrium on the
//! diagonal from that corner to the campus, rising past the roof as a glass
//! blade with a sloping top; and the campus entrance under a bronze canopy.
//!
//! Sources: the outlines and heights of the building and its parts are
//! OpenStreetMap's (way 25774796, relation 13093004 and ways 973338176 to
//! 973338189; © OpenStreetMap contributors, ODbL), simplified to half a
//! meter. Wikipedia's "Dr. Martin Luther King Jr. Library" gives the eight
//! floors and the two entrances, and San José State University's "King
//! Library's Design Secrets" the atrium on the diagonal between them. The
//! rest is by eye from photographs on Wikimedia Commons (category "Dr.
//! Martin Luther King, Jr. Library, San Jose, California"), for shape and
//! color only.

use super::kit::{bearing, dir, rect, Finish, Kit, Room, Shapes};
use super::trim::curtain;
use super::{Landmark, Replace};
use crate::world::buildings::Kind;
use bevy::math::DVec2;
use std::ops::RangeInclusive;

pub const KING_LIBRARY: Landmark = Landmark {
    name: "Doctor Martin Luther King Junior Library",
    // Inside the outline, a little north-west of its middle.
    at: (37.3355, -121.8850),
    replaces: &[Replace::Named("Doctor Martin Luther King Junior Library")],
    bounds: [[-56.0, -1.5, -56.0], [55.0, 52.0, 57.0]],
    build,
};

/// Pale precast panels with small square windows, floors 4.5 m apart over
/// a 6 m ground floor of glass.
const PRECAST: Finish = Finish::Windows {
    kind: Kind::Office,
    look: 3,
    floor: FLOOR as f32,
    ground: GROUND as f32,
};
/// The corner block: two floors of windows over the double-height lobby.
const CORNER: Finish = Finish::Windows {
    kind: Kind::Office,
    look: 3,
    floor: FLOOR as f32,
    ground: LOBBY_TOP as f32,
};
/// The blue glass of the atrium, the glass bay and the curtain walls, onto
/// the stacks and reading rooms round the atrium's well; at the ground
/// onto the lobbies, the corner's two floors tall.
const GLASS: Finish = Finish::Glass {
    room: Room::Stacks,
    tint: BLUE,
    floor: FLOOR as f32,
    ground: GROUND as f32,
};
const LOBBY_GLASS: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: BLUE,
    floor: FLOOR as f32,
    ground: GROUND as f32,
};
const CORNER_GLASS: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: BLUE,
    floor: FLOOR as f32,
    ground: LOBBY_TOP as f32,
};
/// The blade over the roof, glass round the top of the atrium's void.
const BLADE_GLASS: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: BLUE,
    floor: FLOOR as f32,
    ground: 52.0,
};
const BLUE: u32 = 0x6A8EB0;
/// The deeper blue of the notch's curtain walls.
const NOTCH_GLASS: Finish = Finish::Glass {
    room: Room::Stacks,
    tint: 0x2F5A8E,
    floor: FLOOR as f32,
    ground: GROUND as f32,
};
/// The glass of the ribbon windows, onto the stacks.
const RIBBON: Finish = Finish::Glass {
    room: Room::Stacks,
    tint: 0x3C4E62,
    floor: FLOOR as f32,
    ground: GROUND as f32,
};
/// The curtain walls' silver mullions.
const MULLION: Finish = Finish::Ink {
    rgb: 0xAEB4B8,
    under: 0x3E5878,
    rough: 0.35,
    metal: 0.6,
};
/// The pyramid's ribs, solid bars.
const RIB: Finish = Finish::Paint(0xAEB4B8, 0.35, 0.6);
/// Sunshades, the canopy's bronze panels and its shadowed fascia.
const BRONZE: Finish = Finish::Paint(0x7A6450, 0.5, 0.3);
const SHADE: Finish = Finish::Paint(0x3E3A36, 0.7, 0.2);
/// The white frames of the doors and the storefront under the canopy.
const WHITE: Finish = Finish::Paint(0xE6E7E4, 0.4, 0.3);
const WHITE_INK: Finish = Finish::Ink {
    rgb: 0xE6E7E4,
    under: 0x7C92A6,
    rough: 0.4,
    metal: 0.3,
};
/// The joints between the canopy's bronze panels.
const JOINT: Finish = Finish::Ink {
    rgb: 0x3E3A36,
    under: 0x7A6450,
    rough: 0.7,
    metal: 0.2,
};
/// Precast without windows: the pier and the wall over the corner block.
const PANEL: Finish = Finish::Paint(0xDBD9CF, 0.85, 0.0);
/// Glass roofs over the atrium and the light well.
const SKYLIGHT: Finish = Finish::Paint(0x6C7C88, 0.15, 0.6);
/// The glazed boxes on the roof.
const LANTERN: Finish = Finish::Slats(0xDCE0E0, 0.4, 0.3);
const ROOF: Finish = Finish::Deck(2);
const INK: Finish = Finish::Paint(0x2E3236, 0.3, 0.2);
/// White letters on the corner's dark sign and on the canopy's fascia.
const LETTERS: Finish = Finish::Ink {
    rgb: 0xF2F2EE,
    under: 0x2E3236,
    rough: 0.5,
    metal: 0.0,
};
const FASCIA_LETTERS: Finish = Finish::Ink {
    rgb: 0xF2F2EE,
    under: 0x3E3A36,
    rough: 0.5,
    metal: 0.0,
};

const NAME: &str = "DR. MARTIN LUTHER KING, JR. LIBRARY";
/// The name's strokes, a seventh of its height, as heavy as the lettering
/// reads in the photographs.
const NAME_WEIGHT: f64 = 1.0 / 7.0;
/// The ground floor, the floors above it and the roof, in meters.
const GROUND: f64 = 6.0;
const FLOOR: f64 = 4.5;
const TOP: f64 = 39.4;
/// The top of the corner lobby, two floors up.
const LOBBY_TOP: f64 = GROUND + FLOOR;
/// The bearings San Fernando and 4th Streets run, east and south.
const SAN_FERNANDO: f64 = 59.5;
const FOURTH: f64 = SAN_FERNANDO + 90.0;

fn build(kit: &mut Kit) {
    main_block(kit);
    corner_block(kit);
    atrium(kit);
    campus_entrance(kit);
}

/// The eight floors with the glass bay at their point on San Fernando
/// Street, the tower in the east notch, the low blocks, the rooftop
/// lanterns and the light well, and the ribbon windows on every face that
/// shows.
fn main_block(kit: &mut Kit) {
    let b = &mut kit.body;
    b.extrude(&MAIN, 0.0, TOP, PRECAST, ROOF);
    b.extrude(&GLASS_BAY, 0.0, 20.0, PRECAST, ROOF);
    b.extrude(&GLASS_BAY, 20.0, 42.5, GLASS, ROOF);
    for face in [[GLASS_BAY[0], GLASS_BAY[1]], [GLASS_BAY[1], GLASS_BAY[2]]] {
        frame(&mut kit.fine, face, [20.0, 42.5, 42.5]);
    }
    // The wall over the corner block, between the glass bay and the blade,
    // has no windows.
    let blank = skin([[-33.1, -23.1], [-31.9, -40.8]], [-0.1, 0.05], 0.0);
    b.extrude(&blank, 19.65, TOP - 0.3, PANEL, PANEL);
    b.extrude(&EAST_TOWER, 0.0, 41.7, PRECAST, ROOF);
    for (outline, top) in LANTERNS {
        b.extrude(&outline, TOP, top, LANTERN, ROOF);
    }
    b.extrude(&WELL, TOP, TOP + 0.2, SKYLIGHT, SKYLIGHT);
    b.extrude(&NORTH_EAST, 0.0, 20.0, PRECAST, ROOF);
    b.extrude(&SOUTH_WEST, 0.0, 19.9, PRECAST, ROOF);
    b.extrude(&SOUTH_GLASS, 0.0, GROUND, LOBBY_GLASS, ROOF);
    b.extrude(&SOUTH_GLASS, GROUND, 19.5, GLASS, ROOF);
    for outline in [
        &MAIN[..],
        &GLASS_BAY,
        &EAST_TOWER,
        &NORTH_EAST,
        &SOUTH_WEST,
        &SOUTH_GLASS,
    ] {
        kit.solid(outline);
    }

    // Faces that rise from the street, then those above the low blocks.
    for face in [
        [[-20.5, 28.2], [-26.0, 18.9]],
        [[-26.0, 18.9], [-49.8, 2.5]],
        [[-49.8, 2.5], [-41.8, -9.3]],
        [[4.7, -26.2], [11.3, -15.6]],
        [[20.8, -9.9], [51.8, 11.5]],
        [[51.8, 11.5], [31.7, 23.2]],
        [[39.8, 38.7], [19.9, 50.5]],
        [[19.9, 50.5], [2.9, 38.5]],
    ] {
        ribbons(kit, face, 1..=7);
    }
    for face in [[[-27.9, -43.1], [2.1, -22.6]], [[2.9, 38.5], [-18.4, 24.9]]] {
        ribbons(kit, face, 4..=7);
    }
}

/// The four-storey block at the corner of 4th and San Fernando, standing on
/// a pier over its double-height glass lobby, with the library's name
/// across the lobby's front.
fn corner_block(kit: &mut Kit) {
    let b = &mut kit.body;
    b.extrude(&CORNER_BLOCK, LOBBY_TOP, 19.6, CORNER, ROOF);
    let lobby = LOBBY.map(street);
    b.extrude(&lobby, 0.0, LOBBY_TOP, CORNER_GLASS, ROOF);
    let pier = rect(street([-29.9, -50.0]), [2.4, 2.4], SAN_FERNANDO);
    b.extrude(&pier, 0.0, LOBBY_TOP, PANEL, PANEL);
    // Its glass framed on the two streets, and doors near the corner.
    for [a, b] in [[-27.3, -31.05], [-27.3, -47.35], [-9.5, -47.35]]
        .map(street)
        .windows(2)
        .map(|w| [w[0], w[1]])
    {
        frame(&mut kit.fine, [a, b], [0.0, LOBBY_TOP, LOBBY_TOP]);
    }
    for (at, facing) in [
        ([-27.3, -43.0], FOURTH + 90.0),
        ([-23.0, -47.35], SAN_FERNANDO - 90.0),
    ] {
        let p = DVec2::from(street(at)) + dir(facing) * 0.13;
        kit.fine
            .doors([p.x, 0.0, p.y], facing, [2.4, 2.6], [WHITE, CORNER_GLASS]);
    }
    // The car drives in under the block to the lobby's glass.
    kit.solid(&lobby);
    kit.solid(&pier);
    let [x, z] = street([-18.4, -47.45]);
    let facing = SAN_FERNANDO - 90.0;
    let panel = rect([x, z], [17.0, 0.2], SAN_FERNANDO);
    kit.fine.extrude(&panel, 4.6, 5.5, INK, INK);
    let out = dir(facing) * 0.11;
    kit.fine.weighted_letters(
        [x + out.x, 4.8, z + out.y],
        facing,
        NAME,
        0.5,
        NAME_WEIGHT,
        LETTERS,
    );
}

/// The atrium, glass from the ground, whose north end rises from the roof
/// to a point as a blade, its top sloping at 45 degrees.
fn atrium(kit: &mut Kit) {
    let b = &mut kit.body;
    b.extrude(&ATRIUM, 0.0, GROUND, LOBBY_GLASS, ROOF);
    b.extrude(&ATRIUM, GROUND, TOP, GLASS, SKYLIGHT);
    b.sloped(
        &BLADE,
        TOP,
        [BLADE_LOW, BLADE_HIGH],
        FOURTH + 180.0,
        BLADE_GLASS,
        SKYLIGHT,
    );
    kit.solid(&ATRIUM);
    // The atrium's glass over the corner block, and the blade's.
    for face in [[ATRIUM[3], ATRIUM[4]], [ATRIUM[4], ATRIUM[0]]] {
        frame(&mut kit.fine, face, [19.6, TOP, TOP]);
    }
    let up = dir(FOURTH + 180.0);
    let along = |p: [f64; 2]| DVec2::from(p).dot(up);
    let (lo, hi) = BLADE
        .iter()
        .map(|&p| along(p))
        .fold((f64::MAX, f64::MIN), |(lo, hi), s| (lo.min(s), hi.max(s)));
    let top = |p: [f64; 2]| BLADE_LOW + (BLADE_HIGH - BLADE_LOW) * (along(p) - lo) / (hi - lo);
    for k in 0..4 {
        let (a, b) = (BLADE[k], BLADE[(k + 1) % 4]);
        frame(&mut kit.fine, [a, b], [TOP, top(a), top(b)]);
    }
}

/// The campus entrance in the notch between the east wing and the south
/// block: curtain walls up the notch to the roof over the four floors of
/// glass at its back, a glass pyramid on the bronze canopy across its
/// mouth, the library's name in white on the canopy's shaded fascia, and
/// the sliding doors in white frames under it.
fn campus_entrance(kit: &mut Kit) {
    kit.body.extrude(&CANOPY, 5.0, 6.4, BRONZE, BRONZE);
    // The notch's walls, glass just proud of them from over the glass at
    // its back, or from the canopy in front of it, to under the coping.
    let back = 19.5;
    for (face, from) in [
        ([[31.7, 23.2], [26.2, 19.4]], back),
        ([[26.2, 19.4], [21.5, 26.3]], back),
        ([[21.5, 26.3], SOUTH_GLASS[1]], back),
        ([SOUTH_GLASS[1], [39.8, 38.7]], 6.4),
        ([SOUTH_GLASS[0], SOUTH_GLASS[1]], 6.4),
    ] {
        let to = if from == back { TOP - 0.3 } else { back };
        kit.body.extrude(
            &skin(face, [-0.1, 0.12], 0.0),
            from,
            to,
            NOTCH_GLASS,
            NOTCH_GLASS,
        );
        let [a, b, _, _] = skin(face, [0.12, 0.12], 0.0);
        frame(&mut kit.fine, [a, b], [from, to, to]);
    }
    // The canopy runs on along the east wing as it does along the south
    // block, a fascia under its edge along both.
    let east = [[51.8, 11.5], [31.7, 23.2]];
    kit.body
        .extrude(&skin(east, [0.0, 2.4], 0.0), 5.0, 6.4, BRONZE, BRONZE);
    for wing in [east, [[39.8, 38.7], [19.9, 50.5]]] {
        let fascia = skin(wing, [2.2, 2.4], 0.0);
        kit.fine.extrude(&fascia, 4.1, 5.0, SHADE, SHADE);
    }
    // The glass under the canopy, the wings' and the notch's, in white
    // frames.
    for face in [
        [[51.8, 11.5], [31.7, 23.2]],
        [SOUTH_GLASS[1], [39.8, 38.7]],
        [[39.8, 38.7], [19.9, 50.5]],
    ] {
        kit.body.extrude(
            &skin(face, [-0.1, 0.12], 0.0),
            0.0,
            5.0,
            LOBBY_GLASS,
            LOBBY_GLASS,
        );
        let [a, b, _, _] = skin(face, [0.12, 0.12], 0.0);
        let facing = bearing(a, b) - 90.0;
        curtain(
            &mut kit.fine,
            [a, b],
            facing,
            [0.0, 5.0, 5.0],
            [1.5, 2.4, 0.08],
            WHITE_INK,
        );
    }
    // The pyramid of glass on the canopy, square to the glass behind it,
    // ribbed down its hips and across its faces.
    let along = bearing(SOUTH_GLASS[0], SOUTH_GLASS[1]);
    let apex = [35.0, 10.6, 25.7];
    kit.body.roof(
        [apex[0], apex[2]],
        [7.0, 7.0],
        along,
        [6.4, apex[1]],
        true,
        [LOBBY_GLASS, RIB],
    );
    let corners = rect([apex[0], apex[2]], [7.05, 7.05], along);
    for k in 0..4 {
        let [x, z] = corners[k];
        let [nx, nz] = corners[(k + 1) % 4];
        kit.fine.bar([x, 6.4, z], apex, 0.08, RIB);
        kit.fine.bar([x, 6.4, z], [nx, 6.4, nz], 0.08, RIB);
        let mid = [(x + nx) / 2.0, 6.4, (z + nz) / 2.0];
        kit.fine.bar(mid, apex, 0.05, RIB);
    }
    // The fascia across the canopy's mouth, its name, and the doors under
    // it in the glass at the notch's back.
    let [a, b] = [[43.3, 16.5], [38.9, 33.8]];
    let fascia = skin([a, b], [-0.1, 0.1], 0.3);
    kit.fine.extrude(&fascia, 4.1, 5.0, SHADE, SHADE);
    let out = bearing(a, b) - 90.0;
    let middle = DVec2::from(a).lerp(DVec2::from(b), 0.5);
    let [x, z] = (middle + dir(out) * 0.11).to_array();
    kit.fine
        .weighted_letters([x, 4.32, z], out, NAME, 0.42, NAME_WEIGHT, FASCIA_LETTERS);
    // The canopy's bronze in panels, a joint every 2.4 m.
    let [x, z] = (middle + dir(out) * 0.02).to_array();
    let half = DVec2::from(a).distance(DVec2::from(b)) / 2.0;
    let joints: Vec<[[f64; 2]; 2]> = (-3..=3)
        .map(|k| {
            let u = 2.4 * f64::from(k);
            [[u, 5.0], [u, 6.2]]
        })
        .filter(|l| l[0][0].abs() < half)
        .collect();
    kit.fine.strokes([x, 0.0, z], out, &joints, 0.03, JOINT);
    let facing = bearing(SOUTH_GLASS[0], SOUTH_GLASS[1]) - 90.0;
    for t in [0.3, 0.7] {
        let p =
            DVec2::from(SOUTH_GLASS[0]).lerp(DVec2::from(SOUTH_GLASS[1]), t) + dir(facing) * 0.13;
        kit.fine
            .doors([p.x, 0.0, p.y], facing, [2.4, 2.4], [WHITE, LOBBY_GLASS]);
    }
}

/// Ribbon windows under bronze sunshades on `floors` (1 is the first above
/// the ground floor) of the wall `face`, from its first point to its
/// second clockwise round the building seen from above, so that the street
/// is on its left.
fn ribbons(kit: &mut Kit, face: [[f64; 2]; 2], floors: RangeInclusive<u32>) {
    for floor in floors {
        let sill = GROUND + FLOOR * f64::from(floor - 1) + 0.8;
        let head = sill + 2.0;
        kit.body
            .extrude(&skin(face, [-0.1, 0.08], 1.2), sill, head, RIBBON, RIBBON);
        kit.fine.extrude(
            &skin(face, [0.0, 1.0], 1.2),
            head,
            head + 0.15,
            BRONZE,
            BRONZE,
        );
    }
}

/// The outline of a slab on the wall from `a` to `b`, clockwise as for
/// [`ribbons`], from `inner` to `outer` m out from it and `inset` m short
/// of its ends.
fn skin([a, b]: [[f64; 2]; 2], [inner, outer]: [f64; 2], inset: f64) -> [[f64; 2]; 4] {
    let (a, b) = (DVec2::from(a), DVec2::from(b));
    let along = (b - a).normalize();
    let out = DVec2::new(along.y, -along.x);
    let (a, b) = (a + along * inset, b - along * inset);
    [
        a + out * inner,
        b + out * inner,
        b + out * outer,
        a + out * outer,
    ]
    .map(|p| p.to_array())
}

/// The frame of the glass on the wall from `a` to `b`, clockwise as for
/// [`ribbons`], from `from` m up to `tops` [at a, at b]: a mullion every
/// 1.5 m and a transom every half floor.
fn frame(f: &mut Shapes, [a, b]: [[f64; 2]; 2], [from, top_a, top_b]: [f64; 3]) {
    let facing = bearing(a, b) - 90.0;
    curtain(
        f,
        [a, b],
        facing,
        [from, top_a, top_b],
        [1.5, FLOOR / 2.0, 0.08],
        MULLION,
    );
}

/// A point `u` m along San Fernando Street (east-north-east) and `v` m
/// along 4th Street (south-south-east) from the landmark's point.
fn street([u, v]: [f64; 2]) -> [f64; 2] {
    (dir(SAN_FERNANDO) * u + dir(FOURTH) * v).to_array()
}

// Outlines from OpenStreetMap, in meters from the landmark's point.

/// Relation 13093004 (outer way 973338178), the eight floors at 39.4 m,
/// less its point on San Fernando Street.
const MAIN: [[f64; 2]; 25] = [
    [-31.9, -40.8],
    [-27.9, -43.1],
    [2.1, -22.6],
    [4.7, -26.2],
    [11.3, -15.6],
    [3.3, -5.1],
    [16.1, 3.7],
    [19.7, -1.5],
    [16.4, -3.3],
    [20.8, -9.9],
    [51.8, 11.5],
    [31.7, 23.2],
    [26.2, 19.4],
    [21.5, 26.3],
    [39.8, 38.7],
    [19.9, 50.5],
    [2.9, 38.5],
    [-18.4, 24.9],
    [-20.5, 28.2],
    [-26.0, 18.9],
    [-49.8, 2.5],
    [-38.7, -13.7],
    [-13.7, 3.6],
    [-7.5, -5.4],
    [-33.1, -23.1],
];
/// The point of relation 13093004 on San Fernando Street, glass from the
/// low blocks' roofs to past the main roof, and a little of the floors
/// behind it.
const GLASS_BAY: [[f64; 2]; 4] = [
    [-31.9, -40.8],
    [-31.5, -45.6],
    [-27.9, -43.1],
    [-28.9, -38.9],
];
/// Way 973338182, a tower of nine floors in the east face's notch.
const EAST_TOWER: [[f64; 2]; 5] = [
    [7.3, -9.6],
    [19.7, -1.5],
    [16.1, 3.7],
    [3.3, -5.1],
    [6.7, -10.0],
];
/// Ways 973338187, 973338188, 973338177, 973338183 and 973338184: boxes on
/// the roof, with their tops.
const LANTERNS: [([[f64; 2]; 4], f64); 5] = [
    (
        [[-5.7, -16.8], [-1.9, -22.4], [-14.5, -30.9], [-18.3, -25.3]],
        42.6,
    ),
    (
        [[-29.0, 14.1], [-25.8, 9.4], [-36.8, 1.9], [-40.0, 6.6]],
        42.5,
    ),
    (
        [[0.6, 33.5], [4.9, 27.5], [-8.3, 18.6], [-12.4, 24.5]],
        42.2,
    ),
    ([[8.6, 39.9], [14.8, 30.3], [7.8, 25.7], [1.6, 35.3]], 41.4),
    ([[32.2, 10.6], [35.0, 6.5], [24.0, -0.9], [21.3, 3.2]], 42.1),
];
/// Way 973338180, the light well down to the fifth floor.
const WELL: [[f64; 2]; 4] = [[18.0, 24.0], [22.7, 17.1], [-0.1, 1.4], [-4.8, 8.3]];
/// Way 973338186, the four floors on San Fernando Street east of the atrium.
const NORTH_EAST: [[f64; 2]; 4] = [[4.7, -26.2], [2.1, -22.6], [-27.9, -43.1], [-11.5, -53.1]];
/// Way 973338185, the four floors on 4th Street at the south end.
const SOUTH_WEST: [[f64; 2]; 4] = [[2.5, 38.8], [-10.2, 46.2], [-20.5, 28.2], [-18.4, 24.9]];
/// Way 973338179, four floors of glass by the campus entrance.
const SOUTH_GLASS: [[f64; 2]; 4] = [[31.3, 22.9], [26.6, 29.7], [21.5, 26.3], [26.2, 19.4]];
/// Way 973338189, the corner block.
const CORNER_BLOCK: [[f64; 2]; 6] = [
    [-31.9, -40.8],
    [-33.1, -23.1],
    [-37.8, -26.3],
    [-38.7, -13.7],
    [-41.8, -9.3],
    [-53.0, -28.4],
];
/// Way 973338181, the atrium.
const ATRIUM: [[f64; 2]; 5] = [
    [-33.1, -23.1],
    [-7.5, -5.4],
    [-13.7, 3.6],
    [-38.7, -13.7],
    [-37.8, -26.3],
];
/// The blade's top, low at its south end and high at its point.
const BLADE_LOW: f64 = 39.6;
const BLADE_HIGH: f64 = 50.0;
/// The atrium's north end, cut square to 4th Street where its top, falling
/// a meter for every meter from its tip, comes down to the roof.
const BLADE: [[f64; 2]; 4] = [
    [-37.8, -26.3],
    [-33.1, -23.1],
    [-28.3, -19.8],
    [-38.7, -13.7],
];
/// Way 973338176, the canopy round the campus entrance.
const CANOPY: [[f64; 2]; 10] = [
    [42.0, 39.3],
    [19.4, 52.8],
    [0.9, 39.8],
    [2.9, 38.5],
    [19.9, 50.5],
    [39.8, 38.7],
    [26.6, 29.7],
    [31.3, 22.9],
    [43.3, 16.5],
    [38.9, 33.8],
];

/// The lobby under the corner block, whose faces stand at 51.35 m along
/// 4th Street and 31.3 m along San Fernando from the point, set 4 m back
/// from both, in meters along the streets (see [`street`]).
const LOBBY: [[f64; 2]; 6] = [
    [-9.5, -47.35],
    [-16.8, -36.7],
    [-19.2, -41.85],
    [-26.4, -31.45],
    [-27.3, -31.05],
    [-27.3, -47.35],
];
