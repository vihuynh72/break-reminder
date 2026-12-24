//! The control tower of San José's airport, on the Coleman Avenue side: a
//! pale concrete shaft of eight sides, a gallery, and a dark glass cab that
//! leans out over it, with a low annex at its foot.
//!
//! Outline and height are OpenStreetMap's way 614129592 (© OpenStreetMap
//! contributors, ODbL) and the airport layout plan's of 2020. The gallery's
//! height, the cab and the strips up the shaft are by eye from a photograph,
//! and the annex's height is a guess.

use super::airport::{CONCRETE, DARK};
use super::kit::{arc, circle, dir, Finish, Kit, Room};
use super::{Landmark, Replace};

pub const TOWER: Landmark = Landmark {
    name: "San José Airport, control tower",
    at: (37.359688, -121.931652),
    // The tower and the annex at its foot, which the map has as tall as
    // the tower.
    replaces: &[
        Replace::Containing(37.359688, -121.931652),
        Replace::Containing(37.359569, -121.931838),
    ],
    bounds: [[-33.0, -3.0, -8.0], [8.0, 33.5, 30.0]],
    build: tower,
};

/// The tower's concrete, with a joint every 4 m or so.
const SHAFT: Finish = Finish::Panels {
    rgb: 0xE6E5E0,
    size: [12.0, 3.9],
    joint: 0.08,
    tone: 0.35,
};
const GALLERY: Finish = Finish::Paint(0x6F8391, 0.6, 0.2);

fn tower(kit: &mut Kit) {
    // Eight sides, the four wide ones square to the compass but for 3°.
    let sides = |radius: f64| arc([0.0, 0.0], radius, [19.5, 334.5], 7);
    let shaft = sides(5.6);
    kit.solid(&shaft);
    let body = &mut kit.body;
    body.extrude(&shaft, 0.0, 22.6, SHAFT, CONCRETE);
    // The dark strip up one face and the tan one up the next.
    for (facing, rgb) in [(267.0, 0x34383C), (177.0, 0xB79A80)] {
        let strip = [[-0.6, 0.5], [0.6, 0.5], [0.6, 22.4], [-0.6, 22.4]];
        let p = dir(facing) * 5.2;
        let finish = Finish::Paint(rgb, 0.7, 0.0);
        body.upright(&strip, [p.x, 0.0, p.y], facing, 0.12, finish);
    }
    // The gallery, and the cab leaning out over it: glass under a dark
    // fascia.
    let o = [0.0, 0.0];
    body.extrude(&sides(6.7), 22.6, 23.9, GALLERY, DARK);
    let glass = Finish::Glass {
        room: Room::Service,
        tint: 0x20262A,
        floor: 3.0,
        ground: 23.9,
    };
    let fascia = Finish::Paint(0x2B2E31, 0.5, 0.1);
    body.frustum(o, [4.1, 4.95], [23.9, 26.7], 8, [glass, fascia]);
    body.frustum(o, [4.95, 5.75], [26.7, 29.5], 8, [fascia, fascia]);
    let edge = Finish::Paint(0x9BA0A2, 0.6, 0.1);
    body.extrude(&circle(o, 5.9, 8), 29.5, 29.8, edge, CONCRETE);
    for [x, z] in circle(o, 4.8, 7) {
        kit.fine.bar(
            [x, 29.7, z],
            [x, 32.8, z],
            0.08,
            Finish::Paint(0xC9CCCD, 0.5, 0.2),
        );
    }
    // The low annex toward Martin Avenue.
    let annex = [
        [-9.0, 5.9],
        [-1.4, 14.7],
        [-16.6, 28.0],
        [-32.0, 12.7],
        [-15.6, -1.7],
        [-11.6, 2.9],
        [-6.4, -1.7],
    ];
    kit.solid(&annex);
    let clad = Finish::Panels {
        rgb: 0x8F9294,
        size: [0.6, 5.0],
        joint: 0.04,
        tone: 0.25,
    };
    kit.body.extrude(&annex, 0.0, 5.0, clad, DARK);
}
