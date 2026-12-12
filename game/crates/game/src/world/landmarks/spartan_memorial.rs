//! The Spartan Memorial, San José State's memorial chapel from the years
//! after the Second World War, south of Tower Hall among the monuments to
//! the armed services: a small chapel of stucco walls under a hipped roof
//! of red clay tile, set askew to the campus grid.
//!
//! Sources: the outline is OpenStreetMap's way 25780815, its walls 4.7 m
//! tall (© OpenStreetMap contributors, ODbL), simplified to half a meter;
//! the tile roof is from the USGS National Agriculture Imagery Program's
//! photograph (public domain). San José State's archives date the chapel's
//! file to 1944 to 1952. No photograph of its walls was found.

use super::kit::{arch, dir, Finish, Kit, Room};
use super::{Landmark, Replace};
use bevy::math::DVec2;

pub const SPARTAN_MEMORIAL: Landmark = Landmark {
    name: "Spartan Memorial",
    // The middle of the outline.
    at: (37.334217, -121.883328),
    replaces: &[Replace::Named("Spartan Memorial")],
    bounds: [[-16.0, -1.5, -16.0], [16.0, 9.0, 16.0]],
    build,
};

const STUCCO: Finish = Finish::Paint(0xCFC6AE, 0.9, 0.0);
const TILE: Finish = Finish::Tile(0xA8604E);
const DOOR: Finish = Finish::Paint(0x4E3424, 0.7, 0.0);
/// The tall windows' glass, onto the nave.
const GLASS: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: 0x2A3134,
    floor: 3.0,
    ground: 4.7,
};

/// The bearing of the chapel's width; its length runs square to it.
const ACROSS: f64 = 51.1;
const ALONG: f64 = ACROSS - 90.0;

const EAVE: f64 = 4.71;
const RIDGE: f64 = 7.8;

/// Way 25780815 as [a, b]: a m along `ACROSS`, b along `ALONG`, from the
/// middle.
const OUTLINE: [[f64; 2]; 8] = [
    [-7.3, -12.2],
    [-7.4, -2.4],
    [-6.2, -2.4],
    [-6.2, 10.6],
    [7.6, 10.6],
    [7.6, 3.9],
    [6.0, 3.9],
    [6.0, -12.1],
];

fn p(a: f64, b: f64) -> [f64; 2] {
    let v = dir(ACROSS) * a + dir(ALONG) * b;
    [v.x, v.y]
}

fn build(kit: &mut Kit) {
    let outline: Vec<[f64; 2]> = OUTLINE.iter().map(|&[a, b]| p(a, b)).collect();
    kit.body.extrude(&outline, 0.0, EAVE, STUCCO, STUCCO);
    kit.body.roof(
        p(0.15, -0.8),
        [24.4, 15.8],
        ALONG,
        [EAVE - 0.05, RIDGE],
        true,
        [TILE, STUCCO],
    );
    kit.solid(&outline);
    // A door in each end and three tall windows down each side.
    let f = &mut kit.fine;
    for (b, facing) in [(10.6, ALONG), (-12.15, ALONG + 180.0)] {
        let q = DVec2::from(p(0.0, b)) + dir(facing) * 0.02;
        f.upright(
            &arch(1.8, [0.0, 2.4], 0.9),
            [q.x, 0.0, q.y],
            facing,
            0.1,
            DOOR,
        );
        f.door_drawn([q.x, 0.0, q.y], facing, 1.8);
    }
    for (a, facing, bs) in [
        (-6.2, ACROSS + 180.0, [0.5, 4.5, 8.5]),
        (6.0, ACROSS, [-9.5, -4.5, 0.5]),
    ] {
        for b in bs {
            let q = DVec2::from(p(a, b)) + dir(facing) * 0.02;
            f.upright(
                &arch(0.9, [1.2, 3.4], 0.45),
                [q.x, 0.0, q.y],
                facing,
                0.1,
                GLASS,
            );
        }
    }
}
