//! The north side of West Main Street in Los Gatos from University Avenue
//! to the bridge: the Fretwell Building (1907), a jeweler's corner of cast
//! stone blocks with white-framed windows under rows of small dark panes, a
//! post on the corner and arches up the avenue; the narrow red boarded
//! house beside it; a cream store with carved piers and black awnings; and
//! the Montezuma Block (1903), two floors of pale plaster with a round bay
//! at each corner, by the bridge over the freeway.
//!
//! Sources: the outlines are Santa Clara County's as the map has them,
//! checked against OpenStreetMap's (ways 206146963, 206146965, 206146967
//! and 206146975; © OpenStreetMap contributors, ODbL). The heights are from
//! the USGS lidar survey of 2020 (public domain), half the map's for the
//! block by the bridge. The buildings are as the National Register of
//! Historic Places form for the Los Gatos Historic Commercial District
//! describes them; the shapes and colors are by eye from photographs on
//! Wikimedia Commons ("Business - 2498112015", "USA-Los Gatos-50-68 West
//! Main Street"), for shape and color only. None shows the Montezuma Block
//! near by, so its windows are plain.

use super::first_street::{glass, plan, spot, Front, ROOF};
use super::kit::{arch, arch_curve, band, bearing, circle, dir, Finish, Kit, Room, Shapes};
use super::la_canada::block;
use super::park_vista::tiled_eaves;
use super::{Landmark, Replace};

pub const FRETWELL: Landmark = Landmark {
    name: "Fretwell Building",
    at: (37.222169, -121.982643),
    replaces: &[
        Replace::Containing(37.222165, -121.982653),
        Replace::Containing(37.222147, -121.98257),
    ],
    bounds: [[-15.5, -2.5, -17.0], [16.5, 10.0, 15.5]],
    build: fretwell,
};
pub const CREAM_STORE: Landmark = Landmark {
    name: "Fretwell Building, the cream store down the street",
    at: (37.22203, -121.982531),
    replaces: &[Replace::Containing(37.222059, -121.982466)],
    bounds: [[-12.0, -2.5, -22.0], [20.0, 8.0, 9.0]],
    build: cream_store,
};
pub const MONTEZUMA: Landmark = Landmark {
    name: "Montezuma Block",
    at: (37.221868, -121.982252),
    replaces: &[Replace::Containing(37.221922, -121.982241)],
    bounds: [[-18.0, -9.0, -32.0], [28.0, 12.0, 12.0]],
    build: montezuma,
};

/// The cast stone, laid in courses as it is, and its smooth trim.
const STONE: Finish = Finish::Panels {
    rgb: 0xB4AA92,
    size: [0.62, 0.3],
    joint: 0.035,
    tone: 0.3,
};
const TRIM: Finish = Finish::Paint(0xBFB59C, 0.85, 0.0);
const JOINT: Finish = Finish::Ink {
    rgb: 0x857C68,
    under: 0xBFB59C,
    rough: 0.9,
    metal: 0.0,
};
const WHITE: Finish = Finish::Paint(0xF0EEE8, 0.6, 0.0);
const SHAKES: Finish = Finish::Roof(40);
const BROWN: Finish = Finish::Paint(0x4A342A, 0.85, 0.0);
/// The boarded house next door.
const RED: Finish = Finish::Paint(0x93402F, 0.85, 0.0);
const LAPS: Finish = Finish::Ink {
    rgb: 0x642A20,
    under: 0x93402F,
    rough: 0.9,
    metal: 0.0,
};
/// The cream store's stone, its oak and its awnings.
const CREAM: Finish = Finish::Stucco(0xCFC2A4);
const SMOOTH: Finish = Finish::Paint(0xD6C9AC, 0.85, 0.0);
const LEAVES: Finish = Finish::Ink {
    rgb: 0xA49578,
    under: 0xD6C9AC,
    rough: 0.9,
    metal: 0.0,
};
const OAK: Finish = Finish::Paint(0x8A5A2C, 0.6, 0.0);
const BLACK: Finish = Finish::Paint(0x1E1F24, 0.9, 0.0);
/// The Montezuma Block.
const PALE: Finish = Finish::Stucco(0xD9CDB2);
const CORNICE: Finish = Finish::Paint(0x9C8868, 0.85, 0.0);
const SHOP: Finish = glass(Room::Shop, 3.4, 4.8);
const DARK: Finish = glass(Room::Service, 3.4, 4.8);
const HOME: Finish = glass(Room::Residence, 3.3, 4.6);

/// The bearing of the street here, down toward the bridge, and the one its
/// north side faces.
const DOWN: f64 = 127.5;
const SOUTH: f64 = DOWN + 90.0;
const WEST: f64 = DOWN + 180.0;

fn fretwell(kit: &mut Kit) {
    const WIDE: [f64; 2] = [-7.5, 4.5];
    const DEEP: [f64; 2] = [-12.5, 10.6];
    /// How much of the corner is cut away for the door, and where the
    /// white-framed windows give way to stone on each street: on the
    /// avenue, back from the corner.
    const CUT: f64 = 1.9;
    const MAIN: f64 = 0.0;
    const AVENUE: f64 = -6.9;
    let ground = [
        [WIDE[0] + CUT, DEEP[1]],
        [WIDE[1], DEEP[1]],
        [WIDE[1], DEEP[0]],
        [WIDE[0], DEEP[0]],
        [WIDE[0], DEEP[1] - CUT],
        [WIDE[0] + CUT, DEEP[1] - CUT],
    ];
    let ground = plan(DOWN, &ground);
    kit.solid(&ground);
    let b = &mut kit.body;
    b.extrude(&ground, 0.0, 3.3, STONE, WHITE);
    b.extrude(&plan(DOWN, &block(WIDE, DEEP)), 3.3, 5.3, STONE, ROOF);
    tiled_eaves(b, DOWN, [WIDE, DEEP], [5.15, 6.2], 5.0, SHAKES);
    let post = spot(DOWN, [WIDE[0] + 0.15, DEEP[1] - 0.15]);
    b.columns(&[post], 0.2, 0.0, 3.3, WHITE);
    kit.posts(&[post], 0.12);

    let main = Front {
        foot: spot(DOWN, [0.0, DEEP[1]]),
        facing: SOUTH,
    };
    let avenue = Front {
        foot: spot(DOWN, [WIDE[0], DEEP[1]]),
        facing: WEST,
    };
    let f = &mut kit.fine;
    glazed_corner(f, &main, [WIDE[0], MAIN], [WIDE[0] + CUT, MAIN]);
    glazed_corner(f, &avenue, [AVENUE, 0.0], [AVENUE, -CUT]);
    // The door in the cut corner.
    let door = spot(DOWN, [WIDE[0] + CUT - 0.1, DEEP[1] - CUT + 0.1]);
    f.doors(
        [door[0], 0.0, door[1]],
        SOUTH + 45.0,
        [1.3, 2.3],
        [WHITE, SHOP],
    );
    // A smaller shop beside it, between stone piers.
    glazed_corner(f, &main, [0.7, 4.1], [0.7, 4.1]);
    for u in [0.35, 4.3] {
        main.block(f, [u - 0.3, u + 0.3], [0.0, 5.3], 0.2, STONE);
    }
    arches(f, &avenue);

    // The boarded house next door.
    let house = plan(DOWN, &block([4.5, 9.0], [DEEP[0], 8.4]));
    kit.solid(&house);
    kit.body.extrude(&house, 0.0, 8.1, RED, ROOF);
    boards(kit);
}

/// Windows in white frames from a stone sill up to a lattice, then two rows
/// of small dark panes under a deep cornice: across `upper`, the big sheets
/// below only over `lower`.
fn glazed_corner(f: &mut Shapes, front: &Front, upper: [f64; 2], lower: [f64; 2]) {
    let facing = front.facing;
    let across =
        |[u0, u1]: [f64; 2], from: f64, to: f64| [[u0, from], [u1, from], [u1, to], [u0, to]];
    front.block(f, lower, [0.0, 0.6], 0.06, TRIM);
    f.pane(
        &across(lower, 0.6, 2.6),
        front.on(0.0, 0.0, 0.04),
        facing,
        SHOP,
    );
    front.block(f, upper, [2.6, 5.1], 0.08, WHITE);
    f.pane(
        &across(upper, 3.4, 4.7),
        front.on(0.0, 0.0, 0.1),
        facing,
        DARK,
    );
    let mut bars: Vec<_> = [lower[0] + 0.08, lower[1] - 0.08]
        .map(|u| [[u, 0.6], [u, 2.6]])
        .to_vec();
    let count = ((upper[1] - upper[0]) / 0.62).round();
    let step = (upper[1] - upper[0]) / count;
    bars.extend((0..=count as u32).map(|k| {
        let u = upper[0] + step * f64::from(k);
        [[u, 3.4], [u, 4.7]]
    }));
    bars.extend([3.4, 4.05, 4.7].map(|y| [[upper[0], y], [upper[1], y]]));
    f.strokes(front.on(0.0, 0.0, 0.12), facing, &bars, 0.1, WHITE);
    // The lattice between the two.
    f.pane(
        &across(upper, 2.75, 3.2),
        front.on(0.0, 0.0, 0.1),
        facing,
        DARK,
    );
    let mut lattice: Vec<_> = (0..(2.0 * count) as u32)
        .map(|k| upper[0] + step * (f64::from(k) + 0.5) / 2.0)
        .map(|u| [[u, 2.75], [u, 3.2]])
        .collect();
    lattice.push([[upper[0], 2.97], [upper[1], 2.97]]);
    f.strokes(front.on(0.0, 0.0, 0.12), facing, &lattice, 0.06, WHITE);
    front.block(
        f,
        [upper[0] - 0.5, upper[1] + 0.3],
        [5.1, 5.45],
        0.75,
        WHITE,
    );
}

/// Up the avenue, back from the corner: a door and a window under round arches side by side, a
/// wide low arch under a dark canopy, and two plain windows.
fn arches(f: &mut Shapes, avenue: &Front) {
    for (u, sill) in [(-9.0, 0.9), (-11.2, 0.35)] {
        let opening = [1.15, 3.2 - sill];
        avenue.window(f, u, sill + 0.3, opening, 0.57, [WHITE, SHOP]);
        let ring = arch_curve(1.9, [2.93, 0.95], 10);
        f.upright(&band(&ring, 0.5), avenue.on(u, 0.0, 0.0), WEST, 0.16, TRIM);
        let cuts: Vec<_> = (1..8)
            .map(|k| (std::f64::consts::PI * f64::from(k) / 8.0).sin_cos())
            .map(|(sin, cos)| {
                [
                    [0.72 * cos, 2.93 + 0.72 * sin],
                    [1.18 * cos, 2.93 + 1.18 * sin],
                ]
            })
            .collect();
        f.strokes(avenue.on(u, 0.0, 0.1), WEST, &cuts, 0.05, JOINT);
    }
    avenue.window(f, -15.2, 0.9, [2.6, 2.5], 0.6, [BROWN, SHOP]);
    let hood = arch(3.1, [0.0, 3.0], 0.8);
    avenue.block(f, [-16.9, -13.5], [4.2, 5.0], 0.7, BROWN);
    let edge: Vec<_> = hood[2..].windows(2).map(|w| [w[0], w[1]]).collect();
    f.strokes(avenue.on(-15.2, 0.0, 0.03), WEST, &edge, 0.3, TRIM);
    for u in [-19.1, -21.4] {
        avenue.window(f, u, 1.3, [0.9, 1.8], 0.0, [BROWN, SHOP]);
    }
    for u in [-7.2, -12.8, -17.5, -22.8] {
        avenue.block(f, [u - 0.3, u + 0.3], [0.0, 5.3], 0.14, STONE);
    }
    avenue.block(f, [-23.1, -6.9], [5.1, 5.35], 0.15, WHITE);
}

/// The narrow house: red boards, a bay window under a bracketed cornice,
/// and a shop under a brown awning.
fn boards(kit: &mut Kit) {
    let front = Front {
        foot: spot(DOWN, [6.75, 8.4]),
        facing: SOUTH,
    };
    let bay = [[-1.5, 0.0], [-0.95, 0.75], [0.95, 0.75], [1.5, 0.0]];
    let bay = bay.map(|[u, out]| {
        let [x, _, z] = front.on(u, 0.0, out - 0.05);
        [x, z]
    });
    kit.body.extrude(&bay, 4.4, 7.2, WHITE, BROWN);
    front.block(&mut kit.body, [-2.25, 2.25], [7.7, 8.4], 0.35, RED);
    let f = &mut kit.fine;
    front
        .ahead(0.7)
        .window(f, 0.0, 5.0, [1.5, 1.7], 0.0, [WHITE, HOME]);
    front.block(f, [-2.35, 2.35], [8.3, 8.45], 0.6, BROWN);
    front.beat(f, [-2.2, 2.2], [7.75, 8.25], 0.36, [0.55, 0.16], BROWN);
    front.shops(f, [-2.0, 2.0], 3.1, 4.0, [BROWN, SHOP]);
    front.awning(f, [-2.2, 2.2], 4.0, 1.3, BROWN);
    // The boards of its sides, over its neighbours' roofs.
    let laps: Vec<_> = (0..12)
        .map(|k| 4.9 + 0.27 * f64::from(k))
        .map(|y| [[-10.4, y], [10.4, y]])
        .collect();
    for (u, facing) in [(4.5, WEST), (9.0, DOWN)] {
        let [x, z] = spot(DOWN, [u, -2.0]);
        let side = Front {
            foot: [x, z],
            facing,
        };
        f.strokes(side.on(0.0, 0.0, 0.02), facing, &laps, 0.05, LAPS);
        side.block(f, [-10.5, 10.5], [7.9, 8.15], 0.3, BROWN);
        for d in [-5.0, 1.0] {
            side.window(f, d, 6.0, [0.8, 1.2], 0.0, [WHITE, HOME]);
        }
    }
}

/// The cream store: four piers with carved heads under a heavy cornice and
/// a plain parapet, two doors in the middle and a shop window under a black
/// awning at each side.
fn cream_store(kit: &mut Kit) {
    const LINE: f64 = 2.2;
    const HALF: f64 = 7.85;
    let outline = [
        [-8.5, LINE],
        [7.2, LINE],
        [7.2, -1.8],
        [8.9, -1.8],
        [8.9, -18.7],
        [-8.5, -18.7],
    ];
    let outline = plan(DOWN, &outline);
    kit.solid(&outline);
    kit.body.extrude(&outline, 0.0, 4.9, CREAM, ROOF);
    let front = Front {
        foot: spot(DOWN, [-0.65, LINE]),
        facing: SOUTH,
    };
    let b = &mut kit.body;
    front.block(b, [-HALF, HALF], [3.95, 5.75], 0.15, CREAM);
    front.block(b, [-HALF, HALF], [4.75, 5.05], 0.45, SMOOTH);
    let f = &mut kit.fine;
    front.beat(f, [-HALF, HALF], [4.5, 4.72], 0.16, [0.24, 0.12], LEAVES);
    front.block(f, [-HALF, HALF], [4.2, 4.3], 0.22, SMOOTH);
    front.block(f, [-HALF, HALF], [5.6, 5.78], 0.24, SMOOTH);
    for u in [-7.35, -2.75, 2.75, 7.35] {
        front.block(f, [u - 0.5, u + 0.5], [0.0, 3.4], 0.3, SMOOTH);
        front.block(f, [u - 0.56, u + 0.56], [0.0, 0.45], 0.36, SMOOTH);
        front.block(f, [u - 0.6, u + 0.6], [3.4, 3.95], 0.4, SMOOTH);
        let leaves = [
            [[u - 0.45, 3.45], [u - 0.2, 3.85]],
            [[u - 0.15, 3.45], [u - 0.05, 3.85]],
            [[u + 0.15, 3.45], [u + 0.05, 3.85]],
            [[u + 0.45, 3.45], [u + 0.2, 3.85]],
        ];
        f.strokes(front.on(0.0, 0.0, 0.42), SOUTH, &leaves, 0.12, LEAVES);
    }
    for side in [-1.0, 1.0] {
        let middle = side * 5.05;
        front.shops(f, [middle - 1.75, middle + 1.75], 2.9, 9.0, [OAK, SHOP]);
        front.awning(f, [middle - 1.8, middle + 1.8], 3.35, 1.1, BLACK);
        let door = front.on(side * 1.2, 0.0, 0.14);
        f.doors(door, SOUTH, [1.6, 2.3], [OAK, SHOP]);
        let [u0, u1] = [side * 1.2 - 0.85, side * 1.2 + 0.85];
        let over = [[u0, 2.45], [u1, 2.45], [u1, 3.1], [u0, 3.1]];
        f.pane(&over, front.on(0.0, 0.0, 0.05), SOUTH, SHOP);
    }
}

/// The Montezuma Block: two floors round a small court, a round bay at each
/// end of its front, and a deep bracketed cornice.
fn montezuma(kit: &mut Kit) {
    const ALONG: f64 = 122.5;
    const FRONT: f64 = ALONG + 90.0;
    const LINE: f64 = 2.4;
    const TOP: f64 = 9.3;
    /// The middles of the round bays, and how wide they are.
    const BAYS: [[f64; 2]; 2] = [[-14.0, 0.0], [9.2, 0.7]];
    const ROUND: f64 = 3.3;
    let site = [
        [-17.0, -1.2],
        [-14.0, LINE],
        [9.2, LINE],
        [12.4, -1.2],
        [16.5, -21.1],
        [-10.4, -28.0],
    ];
    let walls = plan(ALONG, &site);
    kit.solid(&walls);
    kit.body.extrude(&walls, 0.0, TOP, PALE, ROOF);
    let front = Front {
        foot: spot(ALONG, [-2.35, LINE + 0.05]),
        facing: FRONT,
    };
    front.block(
        &mut kit.body,
        [-11.7, 11.7],
        [TOP - 0.7, TOP + 0.35],
        0.6,
        CORNICE,
    );
    for at in BAYS {
        let middle = spot(ALONG, at);
        let (bay, eave) = (circle(middle, ROUND, 14), circle(middle, ROUND + 0.6, 14));
        kit.solid(&bay);
        let b = &mut kit.body;
        b.extrude(&bay, 0.0, TOP, PALE, ROOF);
        b.extrude(&eave, TOP - 0.7, TOP + 0.35, CORNICE, ROOF);
    }
    let f = &mut kit.fine;
    front.block(f, [-8.5, 8.5], [4.5, 4.75], 0.15, CORNICE);
    front.beat(
        f,
        [-8.5, 8.5],
        [TOP - 1.15, TOP - 0.75],
        0.05,
        [0.7, 0.22],
        CORNICE,
    );
    for k in 0..5 {
        let u = 3.2 * (f64::from(k) - 2.0);
        front.window(f, u, 5.6, [1.2, 2.0], 0.0, [WHITE, HOME]);
        if k != 2 {
            front.window(f, u, 1.3, [1.9, 1.9], 0.0, [WHITE, HOME]);
        }
    }
    f.doors(front.on(0.0, 0.0, 0.1), FRONT, [1.7, 2.4], [WHITE, HOME]);
    for (at, turns) in [
        (BAYS[0], [-20.0, 30.0, 80.0]),
        (BAYS[1], [20.0, -30.0, -80.0]),
    ] {
        for turn in turns {
            let facing = FRONT + turn;
            let [x, z] = spot(ALONG, at);
            let out = dir(facing) * (ROUND * 0.985);
            let face = Front {
                foot: [x + out.x, z + out.y],
                facing,
            };
            face.window(f, 0.0, 5.6, [1.2, 2.0], 0.0, [WHITE, HOME]);
            face.window(f, 0.0, 1.3, [1.2, 1.9], 0.0, [WHITE, HOME]);
        }
    }
    // Rooms down both sides.
    for (a, b) in [
        ([-10.4, -28.0], [-17.0, -1.2]),
        ([12.4, -1.2], [16.5, -21.1]),
    ] {
        let (from, to) = (spot(ALONG, a), spot(ALONG, b));
        let wall = Front {
            foot: [(from[0] + to[0]) / 2.0, (from[1] + to[1]) / 2.0],
            facing: bearing(from, to) + 90.0,
        };
        for k in 0..4 {
            let u = 4.4 * (f64::from(k) - 1.5);
            for sill in [1.4, 5.7] {
                wall.window(f, u, sill, [1.1, 1.7], 0.0, [WHITE, HOME]);
            }
        }
    }
}
