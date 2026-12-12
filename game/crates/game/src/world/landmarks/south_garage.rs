//! The South Garage of San José State University, at San Salvador and 7th
//! Streets: a broad concrete parking garage of open floors with a stair
//! tower in precast panels at each corner, its decks and towers dressed
//! as the West Garage's, and along 7th Street the offices of the campus
//! police and parking services, silver panels and glass over a tan base
//! under a maroon roof edge.
//!
//! Sources: the outlines and height are OpenStreetMap's (ways 25774762,
//! the garage at 13.3 m, and 359599136, the offices; © OpenStreetMap
//! contributors, ODbL), simplified to half a meter; the stair towers are
//! the outline's bumps, and the entrances are where its driveways (ways
//! 836189644 and 764633059) meet the faces. The offices are by eye from
//! street photographs on Wikimedia Commons (Mapillary, South 7th Street,
//! January 2020), for shape and color only. No photograph of the garage's
//! name sign or its stair towers was found: it carries no sign.

use super::kit::{bearing, inset, rect, Finish, Kit, Room};
use super::west_garage::{decks, entrance, stair_tower};
use super::{Landmark, Replace};
use crate::world::buildings::Kind;
use bevy::math::DVec2;

pub const SOUTH_GARAGE: Landmark = Landmark {
    name: "South Parking Garage",
    // The middle of the garage.
    at: (37.333138, -121.880736),
    // With a small outline in front of the offices that the map has from
    // before they were built.
    replaces: &[
        Replace::Named("South Parking Garage"),
        Replace::Containing(37.333046, -121.879915),
    ],
    bounds: [[-89.0, -1.5, -72.0], [81.0, 17.0, 77.0]],
    build,
};

/// Open floors between concrete spandrels.
const DECKS: Finish = Finish::Windows {
    kind: Kind::Garage,
    look: 10,
    floor: 3.05,
    ground: 3.4,
};
/// The offices: silver panels, their glass, onto the offices, the tan base
/// and the maroon roof edge.
const SILVER: Finish = Finish::Paint(0xB4BAC0, 0.4, 0.6);
const GLASS: Finish = Finish::Glass {
    room: Room::Office,
    tint: 0x3D4C58,
    floor: 3.8,
    ground: 4.2,
};
const TAN: Finish = Finish::Paint(0xC7B29A, 0.85, 0.0);
const MAROON: Finish = Finish::Paint(0x7A2E2E, 0.6, 0.2);
const ROOF: Finish = Finish::Deck(1);
/// Along 7th Street, the grey tile under the windows, the glass block, and
/// the doors' dark metal.
const TILE: Finish = Finish::Paint(0x8A8784, 0.7, 0.0);
const BLOCKS: Finish = Finish::Paint(0xBCC8CC, 0.3, 0.1);
const METAL: Finish = Finish::Paint(0x3A3D40, 0.4, 0.6);
/// The glass block's light mortar joints, over the blocks.
const JOINTS: Finish = Finish::Ink {
    rgb: 0xE4E4DE,
    under: 0xBCC8CC,
    rough: 0.8,
    metal: 0.0,
};
/// The door's glass, onto the offices' lobby.
const DOORS: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: 0x5A6670,
    floor: 3.8,
    ground: 4.2,
};

fn build(kit: &mut Kit) {
    let b = &mut kit.body;
    b.extrude(&OUTLINE, 0.0, 13.3, DECKS, ROOF);
    decks(kit, &OUTLINE, [3.4, 3.05], 13.3);
    let b = &mut kit.body;
    // The offices: a tan base, two floors of silver panels with bands of
    // glass, and a maroon roof edge overhanging them.
    b.extrude(&OFFICES, 0.0, 4.2, TAN, ROOF);
    b.extrude(&OFFICES, 4.2, 12.6, SILVER, ROOF);
    let skin = inset(&OFFICES, -0.1);
    for sill in [5.4, 9.2] {
        b.extrude(&skin, sill, sill + 2.4, GLASS, GLASS);
    }
    b.extrude(&inset(&OFFICES, -0.8), 12.6, 13.2, MAROON, MAROON);
    // The drive from 7th Street through the offices, and the entrance
    // from San Salvador Street, where their driveways meet the faces.
    entrance(kit, DVec2::new(58.0, -35.0), DVec2::new(0.867, -0.498), 7.0);
    entrance(kit, DVec2::new(42.1, 24.8), DVec2::new(0.519, 0.855), 7.0);
    // A door out of each stair: onto San Salvador Street from the two on
    // its face, and toward Sweeney Hall and the paths from the other two.
    for (tower, facing) in STAIRS.iter().zip([149.0, 149.0, 329.0, 329.0]) {
        stair_tower(kit, tower, 16.2, facing);
    }
    seventh_street(kit);
    kit.solid(&OUTLINE);
    kit.solid(&OFFICES);
}

/// The offices' ground floor along 7th Street: a wainscot of grey tile,
/// framed windows of glass block over it, and the offices' doors by the
/// north corner, where the university's access map marks one, under a
/// canopy between lanterns; the drive through to the garage breaks them.
fn seventh_street(kit: &mut Kit) {
    let [a, b] = [OFFICES[1], OFFICES[2]].map(DVec2::from);
    let along = (b - a).normalize();
    // The outline runs clockwise on the map: out is the perpendicular turned back.
    let out = -along.perp();
    let facing = bearing([0.0, 0.0], out.to_array());
    let strip = |u0: f64, u1: f64| -> Vec<[f64; 2]> {
        [
            a + along * u0,
            a + along * u1,
            a + along * u1 + out * 0.06,
            a + along * u0 + out * 0.06,
        ]
        .map(|p| p.to_array())
        .to_vec()
    };
    // The glass block's joints, a block every 0.2 m, and its dark frame,
    // drawn flat on its face about its middle.
    let mut grid: Vec<[[f64; 2]; 2]> = (0..=22)
        .map(|k| {
            let u = -2.2 + 0.2 * f64::from(k);
            [[u, 1.6], [u, 2.5]]
        })
        .collect();
    grid.extend([1.8, 2.0, 2.2, 2.4].map(|v| [[-2.25, v], [2.25, v]]));
    let frame = [
        [[-2.25, 1.6], [2.25, 1.6]],
        [[2.25, 1.6], [2.25, 2.5]],
        [[2.25, 2.5], [-2.25, 2.5]],
        [[-2.25, 2.5], [-2.25, 1.6]],
    ];
    for [u0, u1] in [[7.5, 35.0], [45.0, 81.0]] {
        kit.fine.extrude(&strip(u0, u1), 0.0, 1.6, TILE, TILE);
        let mut u = u0 + 1.0;
        while u + 4.5 <= u1 - 0.5 {
            kit.fine
                .extrude(&strip(u, u + 4.5), 1.6, 2.5, BLOCKS, BLOCKS);
            let [x, z] = (a + along * (u + 2.25) + out * 0.065).to_array();
            kit.fine.strokes([x, 0.0, z], facing, &grid, 0.025, JOINTS);
            kit.fine.strokes([x, 0.0, z], facing, &frame, 0.08, METAL);
            u += 6.0;
        }
    }
    // The offices' door under a flat metal canopy on tie rods, a lantern
    // either side.
    let on = |s: f64, ahead: f64| (a + along * s + out * ahead).to_array();
    let [x, z] = on(4.5, 0.12);
    kit.fine
        .doors([x, 0.0, z], facing, [1.9, 2.45], [METAL, DOORS]);
    let canopy = rect(on(4.5, 0.7), [1.3, 3.0], facing);
    kit.fine.extrude(&canopy, 2.95, 3.1, METAL, METAL);
    for side in [-1.2, 1.2] {
        let [x, z] = on(4.5 + side, 0.05);
        let [ex, ez] = on(4.5 + side, 1.3);
        kit.fine.bar([x, 3.9, z], [ex, 3.08, ez], 0.04, METAL);
        let lantern = rect(on(4.5 + side * 1.3, 0.12), [0.2, 0.2], facing);
        kit.fine.extrude(&lantern, 2.15, 2.6, METAL, METAL);
    }
}

/// Way 25774762, the garage, from its east corner, its stair towers left
/// out.
const OUTLINE: [[f64; 2]; 4] = [[70.0, 6.8], [-42.5, 75.1], [-87.0, 0.3], [26.1, -67.0]];
/// The bumps in the outline: a stair tower at each corner.
const STAIRS: [[[f64; 2]; 4]; 4] = [
    [[57.3, 15.7], [59.5, 19.4], [54.0, 22.7], [51.8, 19.0]],
    [[-24.2, 64.2], [-22.0, 68.0], [-27.2, 71.1], [-29.4, 67.4]],
    [
        [-73.9, -7.5],
        [-75.9, -10.8],
        [-70.7, -13.9],
        [-68.7, -10.6],
    ],
    [[7.2, -55.8], [5.3, -59.1], [10.8, -62.4], [12.8, -59.1]],
];
/// Way 359599136, the offices along 7th Street, simplified.
const OFFICES: [[f64; 2]; 4] = [[28.2, -63.5], [38.1, -69.7], [79.0, 1.5], [70.0, 6.8]];
