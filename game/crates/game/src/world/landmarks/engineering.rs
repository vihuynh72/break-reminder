//! The Engineering Building of San José State University, home of the
//! Charles W. Davidson College of Engineering, between East San Fernando
//! Street and the Student Union and from Paseo de César Chávez east to the
//! Industrial Studies Building: three floors round a courtyard behind San
//! Fernando Street, and on the plaza to the south a four-floor range clad
//! in pinkish-beige tile, its long face a glass curtain wall over a row of
//! white columns, with a tall tiled drum at the entrance ringed by square
//! windows, a slot of green glass and a tiled tower lettered with the
//! college's name.
//!
//! Sources: the outlines and heights of the building and its parts (12.8
//! m round the courtyard, 16.8 m for the bar inside it, 20.1 and 20.5 m
//! for the east wing and the south range, 22.6 m for the drum, 25.1 m for
//! the tower) are OpenStreetMap's (relations 22601 and 13093000, ways
//! 973338142 to 973338151 and 762193697; © OpenStreetMap contributors,
//! ODbL), simplified to half a meter and squared to the campus grid. The
//! college's page gives the four floors. The rest is by eye from
//! photographs on Wikimedia Commons ("SJSU Engineering.JPG", "Charles W.
//! Davidson College of Engineering.jpg") and the university's, for shape
//! and colour only.

use super::kit::{circle, dir, rect, stations, Finish, Kit, Room};
use super::trim::{bold, curtain, mullions};
use super::{Landmark, Replace};
use bevy::math::DVec2;

/// The south range, the drum, the tower, the east wing and the balcony.
pub const ENGINEERING: Landmark = Landmark {
    name: "Engineering Building",
    // The middle of the map's outline, in the courtyard.
    at: (37.336810, -121.881384),
    replaces: &[Replace::Named("Charles W. Davidson College of Engineering")],
    bounds: [[-112.0, -1.5, -109.0], [49.0, 26.0, 56.0]],
    build,
};

/// The ranges round the courtyard along San Fernando Street and the
/// paseo: a second landmark measured from the same point, for the
/// triangles their windows take.
pub const ENGINEERING_NORTH: Landmark = Landmark {
    name: "Engineering Building, north ranges",
    at: ENGINEERING.at,
    replaces: &[Replace::Named("Charles W. Davidson College of Engineering")],
    bounds: [[-110.0, -1.5, -109.0], [30.0, 18.0, 24.0]],
    build: ranges,
};

/// Pale beige-grey square tile on a grid of joints, painted cooler than it
/// is because the sun warms it.
const TILE: Finish = Finish::Panels {
    rgb: 0xD6D4D0,
    size: [1.5, 1.5],
    joint: 0.025,
    tone: 0.25,
};
/// The courtyard ranges' plaster.
const PLASTER: Finish = Finish::Stucco(0xD3C8B6);
/// The curtain wall over the columns, green-blue glass onto labs, and its
/// grid of frames.
const CURTAIN: Finish = Finish::Glass {
    room: Room::Lab,
    tint: 0x5E8C8A,
    floor: 4.2,
    ground: BAND as f32,
};
const CURTAIN_FRAME: Finish = Finish::Ink {
    rgb: 0xC8CACA,
    under: 0x4E6A68,
    rough: 0.4,
    metal: 0.5,
};
/// The stair towers' painted steel doors.
const STEEL: Finish = Finish::Paint(0x8C8F90, 0.5, 0.4);
/// The stair slot's green glass onto its landings, the dark glass of the
/// labs along San Fernando Street and of the drum's windows, and that of
/// the lobbies under the south range and the drum.
const GREEN: Finish = Finish::Glass {
    room: Room::Stair,
    tint: 0x5E8C84,
    floor: 4.2,
    ground: 4.2,
};
const DARK_GLASS: Finish = Finish::Glass {
    room: Room::Lab,
    tint: 0x2B3438,
    floor: 3.9,
    ground: 4.1,
};
const LOBBY: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: 0x2B3438,
    floor: 4.2,
    ground: COLONNADE as f32,
};
const WHITE: Finish = Finish::Paint(0xECECE8, 0.6, 0.0);
const INK: Finish = Finish::Paint(0x55504C, 0.4, 0.3);
/// The window frames.
const FRAME: Finish = Finish::Paint(0xC8CACA, 0.4, 0.5);
/// The balcony's glass rail.
const RAIL: Finish = Finish::Paint(0x8FA4A8, 0.1, 0.5);
const ROOF: Finish = Finish::Deck(3);

/// The bearing of the campus grid, along San Fernando Street.
const GRID: f64 = 59.1;

/// The courtyard ranges' roof and floors.
const RANGE_TOP: f64 = 12.8;
const RANGE_FLOORS: [f64; 3] = [1.1, 5.2, 9.0];
/// The south range: its columns' height, the white band over them, the
/// curtain wall and the parapet.
const COLONNADE: f64 = 5.4;
const BAND: f64 = 6.8;
const PARAPET: f64 = 19.3;
const SOUTH_TOP: f64 = 20.5;
/// The drum: its middle [u, v], radius and top.
const DRUM: [f64; 2] = [16.65, 13.4];
const DRUM_RADIUS: f64 = 9.5;
const DRUM_TOP: f64 = 22.6;

/// A square window on the drum, 1.5 m a side.
const WINDOW: [[f64; 2]; 4] = [[-0.75, 0.0], [0.75, 0.0], [0.75, 1.5], [-0.75, 1.5]];

/// A point `u` m along the grid (east-north-east) and `v` m across it
/// (south-south-east) from the landmark's point.
fn g([u, v]: [f64; 2]) -> [f64; 2] {
    (dir(GRID) * u + dir(GRID + 90.0) * v).to_array()
}

/// The rectangle over `u` and `v`, each [from, to].
fn block([u0, u1]: [f64; 2], [v0, v1]: [f64; 2]) -> Vec<[f64; 2]> {
    rect(
        g([(u0 + u1) / 2.0, (v0 + v1) / 2.0]),
        [u1 - u0, v1 - v0],
        GRID,
    )
}

fn build(kit: &mut Kit) {
    let wing = block([10.3, 42.0], [-75.4, -11.1]);
    kit.body.extrude(&wing, 0.0, 20.1, TILE, ROOF);
    kit.solid(&wing);
    south(kit);
    drum(kit);
    balcony(kit);
}

/// The three floors round the courtyard, the taller bar inside the north
/// range, the east wing, the stair towers on the north face, and window
/// bands along San Fernando Street and the paseo.
fn ranges(kit: &mut Kit) {
    for (u, v, top, walls) in [
        // North, along San Fernando Street.
        ([-65.7, 41.6], [-97.7, -68.0], RANGE_TOP, PLASTER),
        ([-56.4, -19.2], [-84.7, -73.8], 16.8, PLASTER),
        // West, along the paseo.
        ([-66.8, -43.2], [-68.0, -13.9], RANGE_TOP, PLASTER),
        // The low range on the courtyard's east side and the block north
        // of it.
        ([-5.3, 10.4], [-50.8, -19.9], 4.9, PLASTER),
        ([-5.7, 10.3], [-68.0, -50.8], RANGE_TOP, PLASTER),
        // The stair towers on the north face.
        ([16.9, 23.2], [-100.6, -96.8], 16.6, TILE),
        ([35.3, 41.5], [-89.2, -81.8], 15.5, TILE),
    ] {
        let outline = block(u, v);
        kit.body.extrude(&outline, 0.0, top, walls, ROOF);
        kit.solid(&outline);
    }
    // The stair towers' faces to the street: a slot of glass up the stair
    // over a pair of steel doors.
    for ([u0, u1], v, top) in [([16.9, 23.2], -100.6, 16.6), ([35.3, 41.5], -89.2, 15.5)] {
        let u = (u0 + u1) / 2.0;
        let slot = block([u - 0.8, u + 0.8], [v - 0.08, v + 0.05]);
        kit.fine.extrude(&slot, 2.9, top - 1.4, GREEN, GREEN);
        let [x, z] = g([u, v - 0.08]);
        kit.fine
            .doors([x, 0.0, z], GRID - 90.0, [1.8, 2.4], [FRAME, STEEL]);
    }
    // Bands of windows on each floor of the north face and the west face,
    // with mullions.
    for sill in RANGE_FLOORS {
        let head = sill + 2.2;
        for side in [
            [[-64.5, -97.7], [40.4, -97.7]],
            [[-66.8, -66.5], [-66.8, -15.0]],
        ] {
            mullions(&mut kit.fine, side.map(g), [sill, head], 3.0, FRAME);
        }
        let b = &mut kit.body;
        b.extrude(
            &block([-64.5, 40.4], [-97.8, -97.62]),
            sill,
            head,
            DARK_GLASS,
            DARK_GLASS,
        );
        b.extrude(
            &block([-66.88, -66.7], [-66.5, -15.0]),
            sill,
            head,
            DARK_GLASS,
            DARK_GLASS,
        );
    }
}

/// The south range on the plaza: glass behind a row of white columns, a
/// white band, the curtain wall and a white parapet; and east of the drum
/// a tiled block with the stair slot and the lettered tower.
fn south(kit: &mut Kit) {
    let west = [-68.2, 7.1];
    let across = [-11.6, 13.4];
    let b = &mut kit.body;
    let lobby = block([west[0] + 2.0, west[1]], [across[0], across[1] - 2.2]);
    b.extrude(&lobby, 0.0, COLONNADE, LOBBY, ROOF);
    b.extrude(&block(west, across), COLONNADE, BAND, WHITE, ROOF);
    b.extrude(&block(west, across), BAND, PARAPET, CURTAIN, ROOF);
    b.extrude(&block(west, across), PARAPET, SOUTH_TOP, WHITE, ROOF);
    kit.solid(&lobby);
    for (a, b, facing) in [
        ([west[0], across[1]], [west[1], across[1]], GRID + 90.0),
        ([west[0], across[0]], [west[0], across[1]], GRID + 180.0),
    ] {
        let span = [BAND, PARAPET, PARAPET];
        curtain(
            &mut kit.fine,
            [g(a), g(b)],
            facing,
            span,
            [1.5, 2.1, 0.08],
            CURTAIN_FRAME,
        );
    }
    // The columns under the band along the plaza and the paseo.
    let south_row = stations(&[g([-66.8, 12.6]), g([5.6, 12.6])], 6.0);
    let west_row = stations(&[g([-67.4, -10.4]), g([-67.4, 11.4])], 6.0);
    for row in [&south_row, &west_row] {
        kit.body.columns(row, 0.8, 0.0, COLONNADE, WHITE);
        kit.posts(row, 0.4);
    }

    // East of the drum: the tiled block, the green slot and the tower.
    let b = &mut kit.body;
    let east = block([26.2, 41.7], [-11.1, 7.8]);
    b.extrude(&east, 0.0, SOUTH_TOP, TILE, ROOF);
    let slot = block([26.2, 29.5], [7.8, 12.4]);
    b.extrude(&slot, 0.0, DRUM_TOP - 0.6, GREEN, ROOF);
    let tower = block([29.5, 39.4], [7.8, 13.4]);
    b.extrude(&tower, 0.0, 25.1, TILE, ROOF);
    for outline in [&east, &slot, &tower] {
        kit.solid(outline);
    }
    // The college's name on the tower, beside the entrance.
    let f = &mut kit.fine;
    for (line, y) in [
        ("CHARLES W. DAVIDSON", 3.45),
        ("COLLEGE OF ENGINEERING", 2.85),
    ] {
        let [x, z] = g([34.4, 13.42]);
        bold(f, [x, y, z], GRID + 90.0, line, 0.4, INK);
    }
}

/// The drum at the entrance: tiled, a ring of square windows on its second
/// floor, glass behind columns on the ground floor and a flat lip.
fn drum(kit: &mut Kit) {
    let middle = g(DRUM);
    let b = &mut kit.body;
    // The block behind the drum, tying it to the range.
    let back = block([7.1, 26.2], [-9.4, DRUM[1]]);
    b.extrude(&back, 0.0, DRUM_TOP, TILE, ROOF);
    b.cylinder(middle, DRUM_RADIUS - 1.2, 0.0, 4.8, LOBBY, ROOF);
    b.cylinder(middle, DRUM_RADIUS, 4.8, DRUM_TOP, TILE, ROOF);
    b.ring(
        middle,
        [DRUM_RADIUS - 0.2, DRUM_RADIUS + 0.35],
        DRUM_TOP - 0.5,
        DRUM_TOP,
        WHITE,
    );
    kit.solid(&back);
    kit.solid(&circle(middle, DRUM_RADIUS - 1.2, 16));
    // Columns round the glass foot, and square windows round the drum
    // facing the plaza.
    let centre = DVec2::from(middle);
    let mut posts = Vec::new();
    for k in 0..7 {
        let bearing = GRID + 90.0 - 75.0 + 25.0 * k as f64;
        let p = centre + dir(bearing) * (DRUM_RADIUS - 0.5);
        posts.push(p.to_array());
        let w = centre + dir(bearing) * (DRUM_RADIUS + 0.02);
        for y in [7.4, 11.6] {
            kit.fine
                .upright(&WINDOW, [w.x, y, w.y], bearing, 0.1, DARK_GLASS);
        }
    }
    kit.body.columns(&posts, 0.9, 0.0, 4.8, TILE);
    kit.posts(&posts, 0.45);
    // A white band over the glass foot, and the doors facing the plaza
    // between the middle columns.
    kit.fine.ring(
        middle,
        [DRUM_RADIUS - 0.05, DRUM_RADIUS + 0.2],
        4.8,
        5.7,
        WHITE,
    );
    for bearing in [GRID + 90.0 - 12.5, GRID + 90.0 + 12.5] {
        let at = centre + dir(bearing) * (DRUM_RADIUS - 1.2);
        let [x, z] = (at + dir(bearing) * 0.06).to_array();
        kit.fine
            .doors([x, 0.0, z], bearing, [3.0, 2.6], [INK, LOBBY]);
    }
}

/// The Engineering Balcony on the plaza: a concrete deck on columns with a
/// glass rail, and a stair down to the plaza at its east end.
fn balcony(kit: &mut Kit) {
    const DECK: f64 = 4.2;
    let deck = block([-52.3, -27.2], [13.4, 23.0]);
    kit.body.extrude(&deck, DECK - 0.5, DECK, WHITE, WHITE);
    let posts: Vec<[f64; 2]> = [-51.6, -45.3, -39.6, -33.9, -27.9]
        .iter()
        .flat_map(|&u| [g([u, 17.0]), g([u, 22.3])])
        .collect();
    kit.body.columns(&posts, 0.5, 0.0, DECK - 0.5, WHITE);
    kit.posts(&posts, 0.25);
    // The rail round its open sides.
    let f = &mut kit.fine;
    let rail = |u: [f64; 2], v: [f64; 2]| block(u, v);
    for edge in [
        rail([-52.3, -27.2], [22.9, 23.0]),
        rail([-52.3, -52.2], [13.4, 23.0]),
        rail([-27.3, -27.2], [13.4, 23.0]),
    ] {
        f.extrude(&edge, DECK, DECK + 1.05, RAIL, RAIL);
    }
    // The stair along the east side, rising from the plaza to the deck.
    let steps = 14;
    let run = (23.0 - 13.6) / steps as f64;
    for k in 0..steps {
        let stair = block([-27.2, -25.4], [13.6, 23.0 - run * k as f64]);
        let top = DECK * (k + 1) as f64 / steps as f64;
        kit.body.extrude(&stair, 0.0, top, WHITE, WHITE);
    }
}
