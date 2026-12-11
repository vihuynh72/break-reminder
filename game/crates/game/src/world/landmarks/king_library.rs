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

use super::kit::{dir, rect, Finish, Kit, Shapes};
use super::{Landmark, Replace};
use crate::world::buildings::Kind;
use bevy::math::{DVec2, Vec2, Vec3};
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
/// Blue glass in a grid of mullions: the atrium, its blade and the lobby.
const GLASS: Finish = Finish::Windows {
    kind: Kind::Tower,
    look: 5,
    floor: FLOOR as f32,
    ground: GROUND as f32,
};
/// The glass of the ribbon windows.
const RIBBON: Finish = Finish::Paint(0x3C4E62, 0.1, 0.6);
/// Sunshades and the campus canopy.
const BRONZE: Finish = Finish::Paint(0x4E463F, 0.5, 0.3);
/// Precast without windows: the pier and the wall over the corner block.
const PANEL: Finish = Finish::Paint(0xDBD9CF, 0.85, 0.0);
/// Glass roofs over the atrium and the light well.
const SKYLIGHT: Finish = Finish::Paint(0x6C7C88, 0.15, 0.6);
/// The glazed boxes on the roof.
const LANTERN: Finish = Finish::Slats(0xDCE0E0, 0.4, 0.3);
const ROOF: Finish = Finish::Deck(2);
const INK: Finish = Finish::Paint(0x2E3236, 0.3, 0.2);
const LETTERS: Finish = Finish::Paint(0xF2F2EE, 0.5, 0.0);

const NAME: &str = "DR. MARTIN LUTHER KING JR. LIBRARY";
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
    b.extrude(&SOUTH_GLASS, 0.0, 19.5, GLASS, ROOF);

    // Faces that rise from the street, then those above the low blocks.
    for face in [
        [[-20.5, 28.2], [-26.0, 18.9]],
        [[-26.0, 18.9], [-49.8, 2.5]],
        [[-49.8, 2.5], [-41.8, -9.3]],
        [[4.7, -26.2], [11.3, -15.6]],
        [[20.8, -9.9], [51.8, 11.5]],
        [[51.8, 11.5], [31.7, 23.2]],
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
    b.extrude(&LOBBY.map(street), 0.0, LOBBY_TOP, GLASS, ROOF);
    let pier = street([-29.9, -50.0]);
    b.extrude(
        &rect(pier, [2.4, 2.4], SAN_FERNANDO),
        0.0,
        LOBBY_TOP,
        PANEL,
        PANEL,
    );
    let [x, z] = street([-18.4, -47.45]);
    kit.fine.sign(
        [x, 4.6, z],
        SAN_FERNANDO - 90.0,
        [17.0, 0.9, 0.2],
        NAME,
        0.5,
        [INK, LETTERS],
    );
}

/// The atrium, glass from the ground, whose north end rises from the roof
/// to a point as a blade with a sloping top.
fn atrium(kit: &mut Kit) {
    sloped(
        &mut kit.body,
        &ATRIUM,
        [TOP, 50.0],
        FOURTH,
        1.0,
        [GLASS, SKYLIGHT],
    );
}

/// The bronze canopy round the campus entrance, the library's name over
/// the doors, and the curtain wall above them.
fn campus_entrance(kit: &mut Kit) {
    kit.body.extrude(&CANOPY, 4.8, 6.4, BRONZE, BRONZE);
    // The curtain wall, just proud of the face.
    let face = [[39.8, 38.7], [19.9, 50.5]];
    kit.body
        .extrude(&skin(face, [-0.1, 0.15], 0.0), 6.4, 38.5, GLASS, GLASS);
    // On the canopy's edge, 1.64 m out from the middle of the face.
    kit.fine.sign(
        [30.7, 4.85, 46.0],
        FOURTH,
        [20.0, 1.5, 0.4],
        NAME,
        0.6,
        [BRONZE, LETTERS],
    );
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

/// A point `u` m along San Fernando Street (east-north-east) and `v` m
/// along 4th Street (south-south-east) from the landmark's point.
fn street([u, v]: [f64; 2]) -> [f64; 2] {
    (dir(SAN_FERNANDO) * u + dir(FOURTH) * v).to_array()
}

/// As [`Shapes::extrude`] from the ground, with the top falling from `high`
/// at the outline's end against `bearing`, by `fall` m for each meter along
/// it, to no lower than `low`. It belongs in the kit beside `extrude`.
fn sloped(
    shapes: &mut Shapes,
    outline: &[[f64; 2]],
    [low, high]: [f64; 2],
    bearing: f64,
    fall: f64,
    [walls, top]: [Finish; 2],
) {
    let first = shapes.geometry.vertex_count() as usize;
    shapes.extrude(outline, 0.0, high, walls, top);
    let g = &mut shapes.geometry;
    let way = dir(bearing).as_vec2();
    let along = |p: [f32; 3]| way.dot(Vec2::new(p[0], p[2]));
    let new = first..g.positions.len();
    let crown = new
        .clone()
        .map(|i| g.positions[i][1])
        .fold(f32::MIN, f32::max);
    let start = new
        .clone()
        .map(|i| along(g.positions[i]))
        .fold(f32::MAX, f32::min);
    let (fall, rise) = (fall as f32, (high - low) as f32);
    let tilted = Vec3::new(fall * way.x, 1.0, fall * way.y).normalize();
    for i in new {
        let p = g.positions[i];
        if (p[1] - crown).abs() > 1e-3 {
            continue;
        }
        let drop = (fall * (along(p) - start)).min(rise);
        g.positions[i][1] -= drop;
        if g.normals[i][1] < 0.5 {
            // Walls count meters up in their uv.
            g.uvs[i][1] -= drop;
        } else if drop < rise {
            g.normals[i] = tilted.to_array();
        }
    }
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
