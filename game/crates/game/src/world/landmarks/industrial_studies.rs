//! The Industrial Studies Building of San José State University, on East
//! San Fernando Street between the Engineering Building and the 9th Street
//! Plaza: two floors of cream plaster over a red-brown brick base, in the
//! shape of an E whose spine runs along the plaza and whose three wings
//! reach west, with bands of windows on both floors and plant on the roof.
//!
//! Sources: the outline and its 8.3 m height are OpenStreetMap's (way
//! 25774737; © OpenStreetMap contributors, ODbL), simplified to half a
//! meter and squared to the campus grid. The rest is by eye from an aerial
//! photograph on the university's events pages, for shape and colour only.

use super::kit::{dir, rect, Finish, Kit, Room};
use super::trim::{bands, mullions};
use super::{Landmark, Replace};

pub const INDUSTRIAL_STUDIES: Landmark = Landmark {
    name: "Industrial Studies Building",
    // The middle of the map's outline.
    at: (37.337486, -121.880685),
    replaces: &[Replace::Named("Industrial Studies Building")],
    bounds: [[-65.0, -1.5, -72.0], [51.0, 12.0, 59.0]],
    build,
};

/// Cream plaster, painted cooler than it is because the sun warms it.
const PLASTER: Finish = Finish::Stucco(0xDDD4BE);
const BRICK: Finish = Finish::Paint(0x8E4A3A, 0.9, 0.0);
/// The window bands' glass, onto workshops and labs.
const GLASS: Finish = Finish::Glass {
    room: Room::Lab,
    tint: 0x2E363A,
    floor: 4.4,
    ground: 4.4,
};
/// The plaza door's glass, onto the lobby.
const DOORS: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: 0x2E363A,
    floor: 4.4,
    ground: 4.4,
};
const FRAME: Finish = Finish::Paint(0xD8D6CE, 0.6, 0.2);
const PLANT: Finish = Finish::Paint(0xB8BAB6, 0.6, 0.3);
const ROOF: Finish = Finish::Deck(5);

/// The bearing of the campus grid, along San Fernando Street.
const GRID: f64 = 59.1;
const TOP: f64 = 8.8;
const BASE: f64 = 1.1;
/// Each floor's window band, from sill to head.
const BANDS: [[f64; 2]; 2] = [[1.4, 3.6], [5.2, 7.4]];

/// The outline, an E opening west, in [u, v] (see [`g`]).
const OUTLINE: [[f64; 2]; 17] = [
    [-35.4, 44.1],
    [-35.4, 24.6],
    [1.2, 24.6],
    [1.2, 4.7],
    [-35.4, 4.7],
    [-35.4, -18.0],
    [1.2, -18.0],
    [1.2, -36.1],
    [-35.3, -36.1],
    [-35.3, -64.1],
    [26.2, -64.1],
    [26.2, -52.6],
    [30.1, -52.6],
    [30.1, -48.7],
    [29.0, -48.7],
    [29.0, 45.7],
    [19.4, 45.7],
];

/// A point `u` m along the grid (east-north-east) and `v` m across it
/// (south-south-east) from the landmark's point.
fn g([u, v]: [f64; 2]) -> [f64; 2] {
    (dir(GRID) * u + dir(GRID + 90.0) * v).to_array()
}

fn build(kit: &mut Kit) {
    let outline: Vec<[f64; 2]> = OUTLINE.iter().map(|&p| g(p)).collect();
    kit.body.extrude(&outline, 0.0, TOP, PLASTER, ROOF);
    kit.solid(&outline);
    bands(&mut kit.body, &outline, [0.0, BASE], 0.12, -0.06, BRICK);
    for band in BANDS {
        bands(&mut kit.body, &outline, band, 0.16, 1.0, GLASS);
    }
    // Mullions in the bands along San Fernando Street and the plaza, and
    // the door on the plaza under a flat canopy.
    for side in [
        [[-35.3, -64.1], [26.2, -64.1]],
        [[29.0, -48.7], [29.0, 45.7]],
    ] {
        for band in BANDS {
            mullions(&mut kit.fine, side.map(g), band, 1.6, FRAME);
        }
    }
    let at = g([29.0, -40.0]);
    let out = dir(GRID) * 0.06;
    kit.fine.doors(
        [at[0] + out.x, 0.0, at[1] + out.y],
        GRID,
        [3.0, 2.6],
        [FRAME, DOORS],
    );
    let canopy = rect(g([30.6, -40.0]), [3.2, 6.0], GRID);
    kit.body.extrude(&canopy, 3.5, 3.8, PLASTER, PLASTER);
    // Plant on the roof.
    for (u, v) in [(-15.0, -50.0), (12.0, -10.0), (12.0, 25.0), (-18.0, 34.0)] {
        let unit = rect(g([u, v]), [6.0, 3.5], GRID);
        kit.body.extrude(&unit, TOP, TOP + 1.8, PLANT, PLANT);
    }
}
