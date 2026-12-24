//! The tower at 444 Castro Street in Mountain View, the tallest thing
//! downtown: ten floors of warm white precast, every window set deep in its
//! own splayed frame and wrapped round the corners, standing clear of a low
//! dark podium in two wings with a court between them.
//!
//! Sources: the outlines are OpenStreetMap's (ways 444508224 for the tower
//! and 205718445 for the podium, © OpenStreetMap contributors, ODbL); the
//! heights are measured in the public survey from the air of 2020 (USGS
//! 3DEP, Santa Clara County). The bays, the podium's faces and the colors
//! are by eye from photographs on Wikimedia Commons (categories "Mountain
//! View Center for the Performing Arts" and "Castro Street"), for shape and
//! color only.

use super::kit::{rect, Finish, Kit, Room};
use super::mountain_view_parts::AXES;
use super::{Landmark, Replace};

pub const CASTRO_444: Landmark = Landmark {
    name: "444 Castro Street",
    // The middle of the tower.
    at: (37.390578, -122.081468),
    replaces: &[
        Replace::Containing(37.390578, -122.081468),
        // The podium's wings, where the map has them by themselves.
        Replace::Containing(37.390554, -122.081923),
        Replace::Containing(37.390893, -122.081716),
        Replace::Containing(37.390347, -122.081414),
        Replace::Containing(37.390679, -122.081212),
    ],
    bounds: [[-80.0, -2.5, -70.0], [45.0, 52.0, 65.0]],
    build,
};

const PRECAST: Finish = Finish::Paint(0xDFDACA, 0.85, 0.0);
/// The shaded inner faces of the windows' frames.
const SPLAY: Finish = Finish::Paint(0xCBC5B4, 0.85, 0.0);
const METAL: Finish = Finish::Slats(0xD8D8D2, 0.6, 0.1);
const ROOF: Finish = Finish::Deck(1);
/// The podium's dark ribs, its pale stone and gray block.
const RIBS: Finish = Finish::Panels {
    rgb: 0x3A322D,
    size: [0.35, 9.0],
    joint: 0.1,
    tone: 0.5,
};
const STONE: Finish = Finish::Panels {
    rgb: 0xD9D2C3,
    size: [1.2, 0.6],
    joint: 0.03,
    tone: 0.2,
};
const OFFICES: Finish = Finish::Glass {
    room: Room::Office,
    tint: 0x23282D,
    floor: 3.6,
    ground: 9.6,
};
const LOBBY: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: 0x20262A,
    floor: 5.0,
    ground: 5.0,
};

/// The tower's sides, its first floor's foot and its floors.
const TOWER: [[f64; 2]; 2] = [[-10.3, 10.1], [-25.0, 25.6]];
const FOOT: f64 = 9.1;
const FLOOR: f64 = 3.6;
const FLOORS: u32 = 10;
/// The podium's roof.
const PODIUM: f64 = 7.0;

fn build(kit: &mut Kit) {
    let [us, vs] = TOWER;
    let inner = |by: f64| AXES.block([us[0] + by, us[1] - by], [vs[0] + by, vs[1] - by]);
    let top = FOOT + FLOOR * f64::from(FLOORS);
    let b = &mut kit.body;
    // The glass, and round it two frames, the outer one narrower: each
    // window sits at the bottom of a step.
    b.extrude(&inner(0.62), FOOT + 0.1, top + 0.1, OFFICES, ROOF);
    let frames = [(0.0, 0.8, 0.36, PRECAST), (0.28, 1.55, 0.68, SPLAY)];
    for (back, band, pier, finish) in frames {
        for k in 0..=FLOORS {
            let y = FOOT + FLOOR * f64::from(k);
            let from = if k == 0 { y } else { y - band / 2.0 };
            let to = if k == FLOORS {
                y + 0.55
            } else {
                y + band / 2.0
            };
            b.extrude(&inner(back), from, to - back / 2.0, finish, ROOF);
        }
        // The piers stand half a bay in, so glass turns the corners.
        for (wall, bays) in AXES
            .walls(&[
                [us[0], vs[0]],
                [us[1], vs[0]],
                [us[1], vs[1]],
                [us[0], vs[1]],
            ])
            .into_iter()
            .zip([8, 20, 8, 20])
        {
            let bay = wall.length() / f64::from(bays);
            for k in 0..bays {
                // Closed right through in the middle of the long sides.
                let wide = if bays == 20 && k == 9 {
                    pier + 0.5
                } else {
                    pier
                };
                let middle = wall.at(bay * (f64::from(k) + 0.5), -back - 0.35);
                let outline = rect(middle, [0.64, wide], wall.facing());
                b.extrude(&outline, FOOT + 0.05, top, finish, finish);
            }
        }
    }
    // Plant on the roof, and the dark storey the tower stands on.
    b.extrude(
        &AXES.block([-6.0, 6.4], [-17.5, 17.0]),
        top,
        50.2,
        METAL,
        ROOF,
    );
    let neck = inner(2.4);
    b.extrude(&neck, 0.0, FOOT + 0.05, LOBBY, ROOF);
    kit.solid(&neck);
    podium(kit);
}

/// The two low wings: dark ribs over glass, and a block of pale stone at
/// each of the corners on Castro Street.
fn podium(kit: &mut Kit) {
    for (v, stone) in [([8.9, 32.8], 27.0), ([-34.2, -8.0], -28.5)] {
        let b = &mut kit.body;
        let wing = AXES.block([-59.3, 20.4], v);
        b.extrude(
            &AXES.block([-58.9, 20.0], [v[0] + 0.4, v[1] - 0.4]),
            0.0,
            4.4,
            LOBBY,
            ROOF,
        );
        b.extrude(&wing, 4.2, PODIUM, RIBS, ROOF);
        let corner = AXES.block([12.5, 20.7], [stone - 6.0, stone + 6.0]);
        b.extrude(&corner, 0.0, PODIUM - 1.2, STONE, ROOF);
        for u in [-52.0, -38.0, -24.0] {
            let panel = AXES.block([u - 3.0, u + 3.0], [v[0] - 0.05, v[1] + 0.05]);
            b.extrude(&panel, 0.0, PODIUM - 0.3, STONE, ROOF);
        }
        kit.solid(&wing);
        let b = &mut kit.fine;
        for wall in AXES.walls(&[
            [-58.9, v[0] + 0.4],
            [20.0, v[0] + 0.4],
            [20.0, v[1] - 0.4],
            [-58.9, v[1] - 0.4],
        ]) {
            wall.uprights(b, (wall.length() / 2.0) as usize, [0.0, 4.2], 0.1, RIBS);
        }
    }
}
