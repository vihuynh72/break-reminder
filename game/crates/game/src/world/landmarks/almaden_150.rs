//! 150 Almaden Boulevard (1985): dusty red, with square windows in thin
//! white frames and a seam of fat white tubes up one corner that spreads
//! into an arcade at its foot.
//!
//! Sources: the outline and heights are OpenStreetMap's (© OpenStreetMap
//! contributors, ODbL), simplified to half a meter: way 39018106 and its
//! parts 986088693 to 986088698. The date is the owners'. The windows and
//! the colors are by eye from photographs on the owners' page, for shape
//! and color only; the west and north sides repeat the others. Its sign is
//! left off.

use super::kit::{band, inset, Finish, Kit, Room, Shapes};
use super::office_walls::{glass, paint, Frame, Walls, ROOF};
use super::{Landmark, Replace};

pub const ALMADEN_150: Landmark = Landmark {
    name: "150 Almaden Boulevard",
    at: (37.3319, -121.8926),
    replaces: &[Replace::Containing(37.33192, -121.89258)],
    bounds: [[-23.0, -1.5, -26.0], [27.0, 66.0, 23.0]],
    build: almaden_150,
};

/// The building's walls, the frames round its windows and the white tubes,
/// and its penthouse.
const RED: Finish = paint(0x8C5D58);
const FRAMES: Finish = paint(0xE6E3DE);
const PENTHOUSE: Finish = paint(0xA08B73);

/// Along the south side, turned off the street grid.
const A150: Frame = Frame {
    origin: [0.0, 0.0],
    bearing: 103.9,
};

/// Fourteen floors of framed windows over a ground floor, a taller wall
/// down the west and north sides, and the tubes in the seam where the west
/// wall ends.
fn almaden_150(kit: &mut Kit) {
    const TOP: f64 = 60.1;
    let walls = Walls {
        from: 4.2,
        floors: 14,
        floor: 3.9,
        band: 1.3,
        cap: TOP - 58.8,
        bay: 5.4,
        pier: 1.6,
        recess: 0.35,
    };
    let windows = glass(Room::Office, 0x2A2B2C, 3.9, 4.2);
    let plan = A150.plan(&[
        [-16.5, -19.5],
        [-15.1, -20.7],
        [20.0, -20.7],
        [20.0, 14.8],
        [18.8, 16.2],
        [-11.7, 16.2],
        [-11.7, 12.2],
        [-16.5, 12.2],
    ]);
    let ground = A150.block([-15.5, 19.0], [-19.5, 12.2]);
    kit.solid(&plan);
    let b = &mut kit.body;
    let lobby = glass(Room::Lobby, 0x2A2B2C, 4.2, 4.2);
    b.extrude(&ground, 0.0, 4.3, lobby, ROOF);
    framed(b, &walls, &plan, windows);
    // The west wall runs on past the seam to a thin edge, and stands above
    // the roof with the north one.
    let edge = A150.plan(&[[-16.5, 12.2], [-14.9, 12.2], [-16.4, 16.2]]);
    b.extrude(&edge, 0.0, 63.6, RED, RED);
    b.extrude(
        &A150.block([-16.5, -13.0], [-19.5, 12.2]),
        TOP,
        63.6,
        RED,
        ROOF,
    );
    b.extrude(
        &A150.block([-13.0, 11.0], [-20.6, -16.8]),
        TOP,
        65.7,
        RED,
        ROOF,
    );
    let penthouse = A150.plan(&[
        [-10.0, -6.0],
        [-4.0, -12.0],
        [10.0, -12.0],
        [15.0, -6.0],
        [15.0, 5.0],
        [9.0, 11.0],
        [-4.0, 11.0],
        [-10.0, 5.0],
    ]);
    b.extrude(&penthouse, TOP, 63.6, PENTHOUSE, ROOF);

    // The seam: two upright tubes with one across at every floor and a strip
    // of window between them.
    let seam = [A150.at(-15.0, 13.9), A150.at(-12.4, 15.6)];
    b.extrude(&band(&seam, 0.4), 0.0, 56.5, windows, FRAMES);
    let s = &mut kit.signature;
    let tube = |[x, z]: [f64; 2], y: f64| [x, y, z];
    for foot in seam {
        s.bar(tube(foot, 0.0), tube(foot, 56.8), 1.1, FRAMES);
    }
    for k in 0..=14 {
        let y = 1.6 + 3.9 * f64::from(k);
        s.bar(tube(seam[0], y), tube(seam[1], y), 1.1, FRAMES);
    }
    // At its foot they step out along the south side's first two bays.
    let post = |u: f64| A150.at(u, 16.3);
    for (u, top) in [(-6.1, 12.0), (-1.3, 8.1)] {
        s.bar(tube(post(u), 0.0), tube(post(u), top + 0.7), 1.4, FRAMES);
    }
    for (u, y) in [(-6.1, 12.0), (-1.3, 8.1), (-1.3, 4.2)] {
        s.bar(tube(post(-12.4), y), tube(post(u + 0.7), y), 1.4, FRAMES);
    }
    kit.posts(&[post(-6.1), post(-1.3)], 0.7);
}

/// The red walls round `plan`, with a thin white frame round each window.
fn framed(b: &mut Shapes, walls: &Walls, plan: &[[f64; 2]], glass: Finish) {
    const FRAME: f64 = 0.14;
    walls.build(b, plan, [RED, glass]);
    let frames = Walls {
        from: walls.from - FRAME,
        band: walls.band + 2.0 * FRAME,
        pier: walls.pier + 2.0 * FRAME,
        ..*walls
    };
    frames.lattice(b, &inset(plan, 0.1), FRAMES);
}
