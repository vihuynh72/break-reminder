//! San José City Hall (Richard Meier & Partners, 2005), on East Santa Clara
//! Street between 4th and 6th Streets: a glass rotunda under a louvred
//! dome on the 5th Street axis, an 18-storey white tower along 6th Street
//! with a curved aluminium screen and sunshades on its west face, and the
//! low council wing curving round the plaza toward 4th Street.
//!
//! Sources: the outlines and heights of the rotunda, tower and council wing
//! and of their parts are OpenStreetMap's (ways 356876848 to 356876850,
//! 776799505 and 991592491 to 991592508; © OpenStreetMap contributors,
//! ODbL), simplified to half a meter. Wikipedia's "San Jose City Hall"
//! gives the tower's 18 floors, 87 m and 21 by 78 m slab with a brise
//! soleil on its west side, and the rotunda's 30 m width and 34 m height.
//! The rest is by eye from photographs on Wikimedia Commons (category "San
//! Jose City Hall"), for shape only.

use super::kit::{band, circle, dir, rect, stations, Dome, Finish, Kit};
use super::{Landmark, Replace};
use crate::world::buildings::Kind;

pub const CITY_HALL: Landmark = Landmark {
    name: "San José City Hall",
    // The middle of the rotunda.
    at: (37.33768, -121.88597),
    replaces: &[Replace::Named("San José City Hall")],
    bounds: [[-95.0, -1.5, -90.0], [100.0, 92.0, 95.0]],
    build,
};

/// The white enamelled panels of the tower, wing and rotunda band.
const WHITE: Finish = Finish::Paint(0xF0F0EC, 0.5, 0.0);
/// Sandstone cladding on the tower's ends and the council wing.
const STONE: Finish = Finish::Paint(0xD3C6AA, 0.9, 0.0);
/// Aluminium louvres over glass: the dome and the screen.
const LOUVRES: Finish = Finish::Slats(0xD2D8DA, 0.35, 0.6);
/// The sunshades.
const ALUMINIUM: Finish = Finish::Paint(0xD2D8DA, 0.35, 0.6);
/// The rotunda's glass between its ribs.
const GLASS: Finish = Finish::Windows {
    kind: Kind::Tower,
    look: 9,
    floor: 3.3,
    ground: 3.3,
};
/// White walls with ribbons of blue-green glass, floors 4.1 m apart.
const OFFICES: Finish = Finish::Windows {
    kind: Kind::Office,
    look: 13,
    floor: 4.1,
    ground: 6.0,
};
const ROOF: Finish = Finish::Deck(0);
/// Engraved letters.
const INK: Finish = Finish::Paint(0x4A4238, 0.8, 0.0);

/// The bearing the tower's length runs, from Santa Clara Street south.
const TOWER: f64 = 149.5;
/// The north end of the tower's west face.
const WEST_FACE: [f64; 2] = [30.4, -54.9];

fn build(kit: &mut Kit) {
    rotunda(kit);
    tower(kit);
    council_wing(kit);
    // The stone block at the plaza's edge on Santa Clara Street.
    kit.fine.sign(
        [-20.7, 0.0, -34.2],
        -31.1,
        [9.0, 1.1, 0.9],
        "SAN JOSE CITY HALL",
        0.42,
        [STONE, INK],
    );
    kit.solid(&rect([-20.7, -34.2], [9.0, 0.9], -31.1 + 90.0));
}

/// The rotunda: a glass drum under a white band and a louvred glass dome,
/// 33 m to its crown and 30 m across, in a ring of white columns.
fn rotunda(kit: &mut Kit) {
    const MIDDLE: [f64; 2] = [0.0, 0.0];
    const DOME: Dome = Dome {
        center: MIDDLE,
        radius: 15.0,
        base: 16.8,
        rise: 16.2,
    };
    kit.body.cylinder(MIDDLE, 15.0, 0.0, 13.2, GLASS, WHITE);
    kit.body
        .cylinder(MIDDLE, 16.2, 13.2, DOME.base, WHITE, WHITE);
    kit.body.dome(&DOME, LOUVRES);
    kit.body.ring(MIDDLE, [16.6, 17.6], 11.8, 13.2, WHITE);
    kit.fine
        .columns(&circle(MIDDLE, 17.1, 12), 0.6, 0.0, 11.8, WHITE);
    kit.fine.ribs(&DOME, 16, [0.35, 0.25], WHITE);
    kit.solid(&circle(MIDDLE, 15.0, 32));
    kit.posts(&circle(MIDDLE, 17.1, 12), 0.3);
}

/// A point `along` m south down the tower's west face from its north end
/// and `out` m in front of it.
fn west_face(along: f64, out: f64) -> [f64; 2] {
    let p = dir(TOWER) * along + dir(TOWER + 90.0) * out;
    [WEST_FACE[0] + p.x, WEST_FACE[1] + p.y]
}

/// The tower: a slab roofed at 76 m with a penthouse, a white mast and a
/// stone pier rising past it at the north end, a stone stair tower at the
/// south end, and a low lobby and stone arcade curving out toward the
/// rotunda.
fn tower(kit: &mut Kit) {
    let b = &mut kit.body;
    b.extrude(&SLAB, 0.0, 76.0, OFFICES, ROOF);
    b.extrude(&PENTHOUSE, 76.0, 80.2, WHITE, ROOF);
    b.extrude(&SOUTH_STAIR, 0.0, 82.5, STONE, ROOF);
    b.extrude(&SOUTH_END, 0.0, 74.9, STONE, ROOF);
    // The north end wall is stone, as the south end is.
    let north = [[29.0, -75.9], [39.8, -82.3], [40.2, -81.6], [29.4, -75.2]];
    b.extrude(&north, 0.0, 76.0, STONE, ROOF);
    b.extrude(&MAST, 0.0, 85.0, WHITE, WHITE);
    // The stair's strip of glass up the mast's west face.
    let stair = rect(west_face(-7.7, 14.85), [3.0, 0.3], TOWER);
    b.extrude(&stair, 6.0, 83.0, GLASS, WHITE);
    b.extrude(
        &rect([19.8, -54.6], [13.0, 12.0], TOWER),
        85.0,
        85.7,
        WHITE,
        WHITE,
    );
    b.extrude(&MAST_FOOT, 0.0, 82.7, WHITE, WHITE);
    b.extrude(&PIER, 0.0, 86.9, STONE, STONE);
    b.extrude(&NORTH_GLASS, 14.0, 79.7, GLASS, ROOF);
    b.extrude(&EAST_WING, 0.0, 14.2, OFFICES, ROOF);
    b.extrude(&LOBBY, 0.0, 10.0, GLASS, ROOF);
    b.extrude(&ARCADE, 0.0, 10.0, STONE, ROOF);
    b.extrude(&WALKWAY, 9.1, 9.7, WHITE, WHITE);
    // A white spine at the north end of the sunshades, past the roof.
    b.extrude(
        &rect(west_face(11.0, 1.6), [1.2, 1.0], TOWER),
        16.0,
        84.0,
        WHITE,
        WHITE,
    );

    // The screen: aluminium louvres curving out to 4 m from the face at
    // its ends, from the fourth floor to above the roof.
    let screen: Vec<[f64; 2]> = (0..=8)
        .map(|k| {
            let t = f64::from(k) / 8.0;
            west_face(30.0 + 32.0 * t, 1.2 + 3.0 * (2.0 * t - 1.0).powi(2))
        })
        .collect();
    b.extrude(&band(&screen, 0.3), 16.0, 78.5, LOUVRES, LOUVRES);

    // Ten sunshades, one under each floor's ceiling, bowing 3 m out.
    let shade: Vec<[f64; 2]> = (0..=6)
        .map(|k| {
            let t = f64::from(k) / 6.0;
            west_face(
                12.0 + 24.0 * t,
                0.3 + 2.9 * (t * std::f64::consts::PI).sin(),
            )
        })
        .chain([west_face(36.0, -0.2), west_face(12.0, -0.2)])
        .collect();
    for floor in 6..16 {
        let y = 6.0 + 4.1 * f64::from(floor) - 1.0;
        kit.fine.extrude(&shade, y, y + 0.25, ALUMINIUM, ALUMINIUM);
    }
    let ground_floor = [
        &SLAB[..],
        &SOUTH_STAIR,
        &SOUTH_END,
        &north,
        &MAST,
        &MAST_FOOT,
        &PIER,
        &EAST_WING,
        &LOBBY,
        &ARCADE,
    ];
    for outline in ground_floor {
        kit.solid(outline);
    }
}

/// The council wing: three floors of white offices behind a curved stone
/// wall facing the plaza, with a canopy along it.
fn council_wing(kit: &mut Kit) {
    let b = &mut kit.body;
    b.extrude(&WING, 0.0, 14.4, OFFICES, ROOF);
    b.extrude(&WING_STONE, 0.0, 12.3, STONE, ROOF);
    b.extrude(&WING_BOX, 0.0, 19.3, WHITE, ROOF);
    b.extrude(&WING_BOX_WEST, 0.0, 18.8, WHITE, ROOF);
    b.extrude(&WING_STAIR, 0.0, 22.0, WHITE, ROOF);
    b.extrude(&CANOPY, 8.0, 8.8, WHITE, WHITE);
    // Its plaza edge, a little in from the outline.
    let edge = [
        [-56.8, 19.8],
        [-43.7, 25.5],
        [-28.5, 27.9],
        [-12.9, 26.7],
        [-4.0, 24.4],
        [3.4, 21.3],
    ];
    kit.fine
        .columns(&stations(&edge, 8.0), 0.4, 0.0, 8.0, WHITE);
    for outline in [
        &WING[..],
        &WING_STONE,
        &WING_BOX,
        &WING_BOX_WEST,
        &WING_STAIR,
    ] {
        kit.solid(outline);
    }
    kit.posts(&stations(&edge, 8.0), 0.2);
}

// Outlines from OpenStreetMap, in meters from the middle of the rotunda.

/// Way 991592504, the slab at 76 m.
const SLAB: [[f64; 2]; 20] = [
    [39.5, -81.5],
    [78.8, -15.0],
    [86.1, -19.2],
    [88.5, -15.1],
    [83.0, -11.9],
    [82.0, -13.6],
    [85.8, -15.9],
    [85.5, -16.5],
    [71.9, -8.5],
    [70.0, -11.6],
    [61.9, -6.8],
    [62.3, -6.1],
    [64.0, -7.1],
    [66.2, -3.4],
    [62.2, -1.0],
    [30.4, -54.9],
    [28.1, -53.5],
    [23.9, -60.6],
    [34.4, -66.7],
    [29.3, -75.4],
];
/// Way 991592500, the part of the roof at 80 m.
const PENTHOUSE: [[f64; 2]; 4] = [[70.8, -22.3], [60.1, -40.3], [48.6, -33.5], [59.2, -15.4]];
/// Way 991592502, the south stair tower at 82.5 m.
const SOUTH_STAIR: [[f64; 2]; 10] = [
    [85.8, -15.9],
    [82.0, -13.6],
    [85.1, -8.4],
    [68.9, 1.1],
    [64.0, -7.1],
    [62.3, -6.1],
    [61.9, -6.8],
    [70.0, -11.6],
    [71.9, -8.5],
    [85.5, -16.5],
];
/// Way 991592497.
const SOUTH_END: [[f64; 2]; 4] = [[85.3, -5.8], [77.5, -1.2], [76.3, -3.2], [84.1, -7.8]];
/// Way 991592506, the white mast.
const MAST: [[f64; 2]; 8] = [
    [25.0, -58.8],
    [28.1, -53.5],
    [19.4, -48.4],
    [17.8, -51.0],
    [16.2, -50.1],
    [11.4, -58.1],
    [14.7, -60.0],
    [17.9, -54.6],
];
/// Way 991592501.
const MAST_FOOT: [[f64; 2]; 6] = [
    [22.6, -62.7],
    [25.0, -58.8],
    [17.9, -54.6],
    [14.7, -60.0],
    [18.9, -62.5],
    [19.7, -61.0],
];
/// Way 991592499, the concrete pier at 87 m.
const PIER: [[f64; 2]; 4] = [[29.9, -74.4], [30.8, -72.8], [20.3, -66.5], [19.3, -68.2]];
/// Way 991592507, glass from the fourth floor.
const NORTH_GLASS: [[f64; 2]; 4] = [[30.8, -72.8], [34.4, -66.7], [26.5, -62.1], [23.0, -68.1]];
/// Way 991592503, the low wing along 6th Street.
const EAST_WING: [[f64; 2]; 6] = [
    [64.0, -75.5],
    [94.4, -24.1],
    [78.8, -15.0],
    [49.1, -65.3],
    [58.5, -70.8],
    [57.9, -71.9],
];
/// Way 991592505, the lobby.
const LOBBY: [[f64; 2]; 9] = [
    [30.4, -54.9],
    [52.2, -17.9],
    [39.7, -10.3],
    [39.7, -20.2],
    [36.6, -29.7],
    [30.9, -37.7],
    [22.9, -43.6],
    [24.3, -44.5],
    [21.4, -49.6],
];
/// Way 991592508, the curved stone arcade.
const ARCADE: [[f64; 2]; 21] = [
    [17.7, -46.3],
    [27.1, -41.0],
    [34.0, -33.9],
    [36.6, -29.7],
    [39.7, -20.2],
    [39.7, -10.3],
    [42.8, -12.2],
    [39.6, -0.5],
    [33.7, 10.1],
    [25.8, 18.9],
    [16.0, 26.1],
    [13.6, 22.1],
    [25.1, 12.9],
    [31.1, 5.6],
    [36.4, -5.1],
    [38.1, -14.6],
    [37.4, -22.4],
    [33.8, -30.5],
    [30.2, -35.5],
    [25.5, -40.0],
    [17.0, -45.0],
];
/// Way 776799505, the roof over the walkway.
const WALKWAY: [[f64; 2]; 19] = [
    [17.7, -44.7],
    [25.5, -40.0],
    [32.0, -33.2],
    [35.2, -27.9],
    [37.4, -22.4],
    [38.1, -14.6],
    [36.4, -5.1],
    [31.1, 5.6],
    [25.1, 12.9],
    [13.6, 22.1],
    [10.5, 16.9],
    [19.7, 9.7],
    [27.2, 0.6],
    [30.9, -7.5],
    [32.0, -13.3],
    [31.6, -20.2],
    [27.6, -28.1],
    [21.6, -34.7],
    [15.1, -39.0],
];
/// Way 991592493, the council wing at 14.4 m.
const WING: [[f64; 2]; 24] = [
    [-60.6, 88.6],
    [-88.9, 40.9],
    [-74.9, 32.6],
    [-70.9, 39.4],
    [-64.9, 35.8],
    [-51.2, 39.5],
    [-36.2, 40.9],
    [-20.8, 39.8],
    [-8.6, 37.1],
    [3.2, 32.8],
    [13.7, 27.4],
    [6.0, 14.8],
    [8.7, 13.8],
    [23.4, 38.7],
    [21.2, 40.0],
    [17.7, 34.0],
    [14.2, 36.0],
    [17.9, 42.2],
    [20.9, 40.4],
    [22.2, 42.6],
    [-12.9, 63.4],
    [-14.5, 60.7],
    [-55.4, 84.8],
    [-55.1, 85.4],
];
/// Way 991592495, the curved stone wall on the plaza.
const WING_STONE: [[f64; 2]; 20] = [
    [-77.2, 25.0],
    [-75.8, 23.7],
    [-67.4, 29.4],
    [-59.0, 32.7],
    [-48.4, 35.3],
    [-38.9, 36.4],
    [-27.1, 36.0],
    [-11.2, 33.1],
    [0.7, 28.9],
    [11.3, 23.5],
    [13.7, 27.4],
    [0.5, 33.9],
    [-11.4, 37.8],
    [-24.4, 40.3],
    [-39.1, 40.8],
    [-51.2, 39.5],
    [-63.0, 36.8],
    [-64.9, 35.8],
    [-63.1, 33.1],
    [-70.9, 29.5],
];
/// Ways 991592491, 991592494 and 991592496, taller blocks on the wing.
const WING_BOX: [[f64; 2]; 4] = [[-48.0, 78.9], [-19.4, 61.8], [-24.0, 54.1], [-52.5, 71.2]];
const WING_BOX_WEST: [[f64; 2]; 6] = [
    [-65.5, 48.6],
    [-57.6, 44.0],
    [-60.1, 39.8],
    [-62.1, 41.0],
    [-63.3, 38.9],
    [-69.2, 42.3],
];
const WING_STAIR: [[f64; 2]; 4] = [[17.9, 42.2], [14.2, 36.0], [17.7, 34.0], [21.2, 40.0]];
/// Way 991592492, the canopy along the plaza.
const CANOPY: [[f64; 2]; 31] = [
    [-87.2, 11.2],
    [-84.3, 9.9],
    [-81.4, 15.5],
    [-70.0, 8.7],
    [-72.1, 3.3],
    [-72.3, 0.4],
    [-72.2, -0.6],
    [-69.7, -0.5],
    [-68.9, 3.3],
    [-66.1, 2.2],
    [-62.1, 10.2],
    [-55.9, 16.3],
    [-57.5, 19.3],
    [-43.8, 24.9],
    [-28.5, 27.3],
    [-12.8, 26.1],
    [-4.2, 23.8],
    [3.8, 20.5],
    [3.1, 15.7],
    [6.0, 14.8],
    [11.3, 23.5],
    [-2.0, 30.1],
    [-14.1, 33.8],
    [-30.0, 36.3],
    [-42.6, 36.2],
    [-51.3, 34.7],
    [-61.8, 31.8],
    [-70.0, 27.9],
    [-75.8, 23.7],
    [-77.2, 25.0],
    [-82.2, 19.5],
];
