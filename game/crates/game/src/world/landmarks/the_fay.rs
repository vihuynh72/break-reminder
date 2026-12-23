//! The Fay (2024), 1st and Reed Streets beside Interstate 280: 23 floors of
//! deep blue glass in three parts, the west one the tallest. Pale balconies
//! stand on every floor of the east part and on every other of the middle
//! one, each row of them a floor off its neighbour, and the middle's top is
//! set back behind columns under a flat pale roof.
//!
//! Sources: Wikipedia's list of the city's tallest buildings for its height
//! and floors. OpenStreetMap does not have it, so its outline is its corner
//! site between the pavements and the neighbour's wall (© OpenStreetMap
//! contributors, ODbL), good to 2 or 3 m. The rest is by eye from a
//! photograph on Wikimedia Commons of the Reed Street side, still being
//! built, for shape and color only; the freeway side repeats it.

use super::kit::{dir, Finish, Kit};
use super::tower::{
    balconies, entrance, mirror, wall_pane, walls, windows, Bay, Tower, GLASS_RAIL, LOBBY, ROOF,
};
use super::{Landmark, Replace};
use bevy::math::DVec2;

pub const THE_FAY: Landmark = Landmark {
    name: "The Fay",
    at: (37.32711, -121.88324),
    // The two shops that stood on its site.
    replaces: &[
        Replace::Containing(37.327113, -121.883237),
        Replace::Containing(37.327249, -121.883022),
    ],
    bounds: [[-33.0, -1.5, -25.0], [35.0, 78.0, 30.0]],
    build,
};

const FROM: f64 = 6.0;
const FLOOR: f64 = 3.15;
const DEPTH: f64 = 22.4;
const BLUE: u32 = 0x4482BE;
const PALE: Finish = Finish::Paint(0xD6CCBC, 0.8, 0.0);

/// The block over `u` m along Reed Street from 1st Street and `v` m back
/// from it toward the freeway. Its sides look to 1st Street, the freeway,
/// 2nd Street and Reed Street.
fn block([u0, u1]: [f64; 2], [v0, v1]: [f64; 2]) -> [[f64; 2]; 4] {
    const REED: f64 = 60.6;
    [[u0, v0], [u0, v1], [u1, v1], [u1, v0]].map(|[u, v]| {
        let p = DVec2::new(-29.9, 6.9) + dir(REED) * u + dir(REED + 90.0) * v;
        p.to_array()
    })
}

fn build(kit: &mut Kit) {
    let site = block([0.0, 58.0], [0.0, DEPTH]);
    let lobby = block([0.8, 57.2], [0.8, DEPTH - 0.8]);
    kit.solid(&lobby);
    kit.body.extrude(&lobby, 0.0, FROM - 0.6, PALE, ROOF);
    kit.body.extrude(&site, FROM - 0.6, FROM, PALE, ROOF);
    for wall in walls(&lobby) {
        windows(&mut kit.fine, wall, [0.3, 5.0], [5.2, 6.0], LOBBY);
    }
    entrance(kit, [lobby[3], lobby[0]], 0.5);

    let glass = mirror(BLUE, FLOOR, FROM);
    let part = |plan, floors, bays| Tower {
        plan,
        from: FROM,
        floors,
        floor: FLOOR,
        top: FROM + floors as f64 * FLOOR + 0.8,
        walls: glass,
        slab: PALE,
        rail: GLASS_RAIL,
        lining: PALE,
        frame: Some((
            Finish::Ink {
                rgb: 0x1E3358,
                under: BLUE,
                rough: 0.4,
                metal: 0.2,
            },
            [0.22, 0.14, 3.0],
        )),
        bays,
    };
    let staggered = |side| {
        [
            balconies(side, [0.8, 7.0], 1.7, 2, 0),
            balconies(side, [9.8, 15.6], 1.7, 2, 1),
            balconies(side, [18.8, 25.0], 1.7, 2, 0),
        ]
    };
    let west = block([0.0, 16.0], [0.0, DEPTH]);
    let middle = block([16.0, 43.0], [1.8, DEPTH - 1.8]);
    let east = block([43.0, 58.0], [0.0, DEPTH]);
    let middle_bays = [staggered(1), staggered(3)].concat();
    let east_bays = [
        balconies(1, [4.5, 13.0], 1.7, 1, 0),
        balconies(3, [2.0, 10.5], 1.7, 1, 0),
    ];
    for tower in [
        part(&west, 22, &[]),
        part(&middle, 19, &middle_bays),
        part(&east, 20, &east_bays),
    ] {
        tower.build(kit);
        for bay in tower.bays {
            doors(kit, &tower, bay);
        }
    }

    // The middle's crown: two terraces, columns and the roof.
    let foot = FROM + 19.0 * FLOOR;
    let set_back = block([16.0, 47.0], [4.8, DEPTH - 4.8]);
    kit.body.extrude(&set_back, foot, 75.0, glass, ROOF);
    for k in 1..3 {
        let y = foot + f64::from(k) * FLOOR;
        let terrace = block([16.0, 43.0], [2.6, DEPTH - 2.6]);
        kit.body.extrude(&terrace, y - 0.35, y, PALE, PALE);
    }
    for u in [18.0, 25.0, 32.0, 39.0] {
        for v in [2.0, DEPTH - 2.6] {
            let column = block([u, u + 0.6], [v, v + 0.6]);
            kit.body.extrude(&column, foot, 75.0, PALE, PALE);
        }
    }
    let roof = block([16.0, 47.5], [0.8, DEPTH - 0.8]);
    kit.body.extrude(&roof, 75.0, 75.9, PALE, ROOF);
}

/// The paler glass of the doors behind a stack of balconies.
fn doors(kit: &mut Kit, tower: &Tower, bay: &Bay) {
    let [a, b, ..] = tower.block(bay.side, bay.along, 0.0);
    let pale = mirror(0x8FB4DC, FLOOR, FROM);
    for k in 0..tower.floors {
        let y = FROM + k as f64 * FLOOR;
        // Beside the balcony's middle, to one side and then the other.
        let across = [[0.12, 0.52], [0.48, 0.88]][k % 2];
        wall_pane(&mut kit.fine, [a, b], across, [y + 0.15, y + 2.6], pale);
    }
}
