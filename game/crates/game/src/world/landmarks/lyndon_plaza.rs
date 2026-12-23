//! Lyndon Plaza in Los Gatos, on the corner of Main Street and South Santa
//! Cruz Avenue across from the round bay: two floors of grey-brown shingles
//! with a white-railed balcony in every bay, white posts and brackets under
//! broad eaves, and grey hipped roofs, behind brick planters and red
//! umbrellas. The plain house south of it is drawn too.
//!
//! Sources: the outlines are Santa Clara County's as the map has them,
//! checked against OpenStreetMap's (ways 206165667 and 206165669; ©
//! OpenStreetMap contributors, ODbL). The heights are from the USGS lidar
//! survey of 2020 (public domain). The bays, the trim and the colors are by
//! eye from photographs on Wikimedia Commons ("Main Street Santa Cruz Ave
//! Intersection") and Flickr ("Los Gatos", CC BY-SA), for shape and color
//! only.

use super::first_street::{glass, plan, spot, Front, ROOF};
use super::kit::{Finish, Kit, Room, Shapes};
use super::la_canada::block;
use super::park_vista::tiled_eaves;
use super::{Landmark, Replace};

pub const LYNDON_PLAZA: Landmark = Landmark {
    name: "Lyndon Plaza",
    at: (37.222463, -121.984208),
    replaces: &[
        Replace::Named("Lyndon Plaza"),
        Replace::Containing(37.222031, -121.984507),
    ],
    bounds: [[-68.0, -2.5, -26.0], [21.0, 12.0, 73.0]],
    build,
};

const SHINGLE: Finish = Finish::Stucco(0x7A736E);
const DARK: Finish = Finish::Paint(0x5F574E, 0.9, 0.0);
const WHITE: Finish = Finish::Paint(0xEFECE6, 0.6, 0.0);
/// The balusters against the shade behind them.
const RAILS: Finish = Finish::Ink {
    rgb: 0xEFECE6,
    under: 0x5F574E,
    rough: 0.6,
    metal: 0.0,
};
const SLATE: Finish = Finish::Paint(0x55555A, 0.95, 0.0);
const BRICK: Finish = Finish::Brick(0x8A4A3A);
const RED: Finish = Finish::Paint(0xB3262E, 0.85, 0.0);
const STRIPES: Finish = Finish::Paint(0x9A8F7E, 0.9, 0.0);
const BOARD: Finish = Finish::Paint(0x4A3A34, 0.8, 0.0);
const SHADE: Finish = Finish::Paint(0x3C3631, 0.9, 0.0);
const CLAPBOARD: Finish = Finish::Stucco(0xD9D4C6);
const STORE: Finish = glass(Room::Shop, 3.6, 3.9);
const OFFICE: Finish = glass(Room::Office, 3.6, 3.9);

/// The bearing of South Santa Cruz Avenue away from Main Street. Plans run
/// along it and out to its right, so the avenue is at negative distances.
const DOWN: f64 = 208.5;
const EAST: f64 = DOWN - 90.0;
const NORTH: f64 = DOWN - 180.0;
/// How far the walls stand back behind the piers.
const DEPTH: f64 = 1.3;
/// The floor of the balconies and the underside of the eaves.
const FLOOR: f64 = 3.9;
const EAVE: f64 = 7.3;

fn build(kit: &mut Kit) {
    // The walls of each part, and what stops the car, out to the piers.
    for (u, v, ground) in [
        (
            [-10.9 + DEPTH, 10.9],
            [-9.0 + DEPTH, 29.0],
            [[-10.9, 10.9], [-9.0, 29.0]],
        ),
        (
            [10.9, 20.7],
            [-7.3 + DEPTH, 1.0],
            [[10.9, 20.7], [-7.3, 1.0]],
        ),
        (
            [20.7, 42.4],
            [-9.3 + DEPTH, 21.8],
            [[20.7, 42.4], [-9.3, 21.8]],
        ),
        ([20.7, 68.1], [21.8, 35.8], [[20.7, 68.1], [21.8, 35.8]]),
    ] {
        kit.solid(&plan(DOWN, &block(ground[0], ground[1])));
        let walls = plan(DOWN, &block(u, v));
        kit.body.extrude(&walls, 0.0, EAVE + 0.2, SHINGLE, ROOF);
    }
    let b = &mut kit.body;
    // Hipped roofs, cut off flat at the top behind a white rim.
    for ([u0, u1], [v0, v1], rim) in [
        ([-11.6, 11.6], [-9.7, 29.7], 7.8),
        ([20.0, 43.1], [-10.0, 22.5], 7.8),
        ([20.0, 68.8], [21.1, 36.5], 5.4),
    ] {
        let top = EAVE + 0.39 * (rim + 0.5);
        tiled_eaves(b, DOWN, [[u0, u1], [v0, v1]], [EAVE, top], rim, SLATE);
        let flat = block([u0 + rim, u1 - rim], [v0 + rim, v1 - rim]);
        b.extrude(&plan(DOWN, &flat), top - 0.4, top + 0.12, WHITE, ROOF);
    }
    let link = spot(DOWN, [15.8, -2.9]);
    b.roof(
        link,
        [14.0, 10.8],
        DOWN,
        [EAVE, 9.5],
        false,
        [SLATE, SHINGLE],
    );

    for (at, facing, half, bays) in [
        ([0.0, -9.0], EAST, 10.9, 4),
        ([15.8, -7.3], EAST, 4.9, 2),
        ([31.55, -9.3], EAST, 10.85, 4),
        ([-10.9, 10.0], NORTH, 19.0, 7),
    ] {
        let front = Front {
            foot: spot(DOWN, at),
            facing,
        };
        gallery(kit, &front, half, bays);
    }
    entrance(&mut kit.fine);
    terrace(kit);
    west_wing(&mut kit.fine);
    house(kit);
}

/// A front of two floors, `half` m either side of its middle: shingled
/// piers, and in each bay between them a shop under a balcony, framed by
/// white posts, with a sign on the band between.
fn gallery(kit: &mut Kit, front: &Front, half: f64, bays: u32) {
    const PIER: f64 = 1.6;
    const SIGNS: [&str; 5] = ["BURGERS", "MUSIC", "TAILOR", "ICE CREAM", "STUDIO"];
    let facing = front.facing;
    let pitch = 2.0 * half / f64::from(bays);
    let back = front.ahead(-DEPTH);
    let slab = |s: &mut Shapes, u: [f64; 2], y: [f64; 2], out: f64, finish: Finish| {
        back.block(s, u, y, DEPTH + out, finish);
    };
    let b = &mut kit.body;
    for k in 0..=bays {
        let u = -half + pitch * f64::from(k);
        let ends = [(u - PIER / 2.0).max(-half), (u + PIER / 2.0).min(half)];
        slab(b, ends, [0.0, EAVE], 0.0, SHINGLE);
    }
    slab(b, [-half, half], [3.1, FLOOR + 0.1], -0.08, DARK);
    slab(b, [-half, half], [6.95, EAVE], -0.05, WHITE);

    let f = &mut kit.fine;
    // The fascia at the edge of the eaves, and the brackets under it.
    front.block(
        f,
        [-half - 0.9, half + 0.9],
        [EAVE - 0.24, EAVE + 0.02],
        1.15,
        WHITE,
    );
    for k in 0..=bays {
        let u = (-half + pitch * f64::from(k)).clamp(-half + 0.4, half - 0.4);
        front.block(f, [u - 0.12, u + 0.12], [6.4, 7.08], 0.8, WHITE);
    }
    for k in 0..bays {
        let middle = -half + pitch * (f64::from(k) + 0.5);
        let open = (pitch - PIER) / 2.0;
        let ends = [middle - open, middle + open];
        let sheet = |from: f64, to: f64| {
            [
                [ends[0], from],
                [ends[1], from],
                [ends[1], to],
                [ends[0], to],
            ]
        };
        f.pane(&sheet(0.4, 3.0), back.on(0.0, 0.0, 0.03), facing, STORE);
        f.pane(&sheet(4.4, 6.6), back.on(0.0, 0.0, 0.03), facing, OFFICE);
        let mut bars: Vec<_> = [-1.0, -0.33, 0.33, 1.0]
            .map(|s| middle + s * open * 0.98)
            .into_iter()
            .flat_map(|u| [[[u, 0.0], [u, 3.0]], [[u, 4.0], [u, 6.9]]])
            .collect();
        bars.extend([0.4, 2.3, 6.6].map(|y| [[ends[0], y], [ends[1], y]]));
        f.strokes(back.on(0.0, 0.0, 0.06), facing, &bars, 0.12, SHADE);
        let mut frame: Vec<_> = [ends[0] - 0.1, ends[1] + 0.1]
            .into_iter()
            .flat_map(|u| [[[u, 0.0], [u, 3.0]], [[u, FLOOR + 0.1], [u, 6.9]]])
            .collect();
        frame.extend([3.08, FLOOR + 0.1].map(|y| [[ends[0], y], [ends[1], y]]));
        f.strokes(front.on(0.0, 0.0, 0.03), facing, &frame, 0.24, WHITE);
        front.block(f, ends, [4.95, 5.07], 0.08, WHITE);
        front.beat(f, ends, [4.1, 5.0], -0.02, [0.26, 0.1], RAILS);
        if k % 2 == 0 {
            let name = SIGNS[(k / 2 + bays) as usize % SIGNS.len()];
            front.block(f, [middle - 1.5, middle + 1.5], [3.22, 3.82], 0.06, BOARD);
            let at = front.on(middle, 3.36, 0.08);
            f.weighted_letters(at, facing, name, 0.34, 0.16, WHITE);
        }
    }
}

/// The way in on the corner toward Main Street, under a striped awning.
fn entrance(f: &mut Shapes) {
    let front = Front {
        foot: spot(DOWN, [-10.9, -6.3]),
        facing: NORTH,
    };
    front.awning(f, [-2.0, 2.0], 4.0, 1.8, STRIPES);
    let lines: Vec<_> = (0..9)
        .map(|k| -1.8 + 0.45 * f64::from(k))
        .map(|u| [[u, 2.72], [u, 3.0]])
        .collect();
    f.strokes(front.on(0.0, 0.0, 1.83), NORTH, &lines, 0.1, DARK);
    let sill = front.on(0.0, 0.0, 0.1);
    f.doors(sill, NORTH, [1.7, 2.4], [RED, STORE]);
}

/// Along the avenue: brick planters broken by two ways through, and red
/// umbrellas behind them.
fn terrace(kit: &mut Kit) {
    const OUT: [f64; 2] = [-13.2, -12.5];
    for span in [[-9.0, 2.5], [5.0, 13.5], [18.5, 27.0], [29.5, 42.0]] {
        let wall = plan(DOWN, &block(span, OUT));
        kit.solid(&wall);
        kit.body.extrude(&wall, 0.0, 0.6, BRICK, BRICK);
        for u in span {
            let post = plan(
                DOWN,
                &block([u - 0.3, u + 0.3], [OUT[0] - 0.05, OUT[1] + 0.05]),
            );
            kit.fine.extrude(&post, 0.0, 1.15, BRICK, WHITE);
        }
    }
    for u in [-6.5, -2.5, 1.5, 7.5, 24.0, 32.0, 36.5] {
        let [x, z] = spot(DOWN, [u, -11.0]);
        let f = &mut kit.fine;
        f.bar([x, 0.0, z], [x, 2.6, z], 0.07, WHITE);
        f.cone([x, z], 1.35, 2.15, 0.55, 8, RED);
    }
}

/// Windows down the plain side of the wing behind, toward the hill.
fn west_wing(f: &mut Shapes) {
    let court = Front {
        foot: spot(DOWN, [55.3, 21.8]),
        facing: EAST,
    };
    let hill = Front {
        foot: spot(DOWN, [44.4, 35.8]),
        facing: DOWN + 90.0,
    };
    for (wall, count) in [(&court, 5), (&hill, 10)] {
        for k in 0..count {
            let u = 4.6 * (f64::from(k) - f64::from(count - 1) / 2.0);
            for sill in [1.0, 4.7] {
                wall.window(f, u, sill, [2.2, 1.5], 0.0, [WHITE, OFFICE]);
            }
        }
    }
}

/// The house south of it: two floors of pale boards under a hipped roof.
fn house(kit: &mut Kit) {
    let walls = plan(
        DOWN,
        &[
            [45.4, -10.3],
            [67.3, -10.3],
            [67.3, 3.6],
            [52.0, 3.6],
            [52.0, 7.9],
            [45.4, 7.9],
        ],
    );
    kit.solid(&walls);
    kit.body.extrude(&walls, 0.0, 7.0, CLAPBOARD, ROOF);
    let middle = spot(DOWN, [56.35, -3.35]);
    kit.body.roof(
        middle,
        [23.3, 15.3],
        DOWN,
        [6.95, 9.4],
        true,
        [SLATE, WHITE],
    );
    let front = Front {
        foot: spot(DOWN, [56.35, -10.3]),
        facing: EAST,
    };
    let f = &mut kit.fine;
    front.shops(f, [-10.4, 10.4], 3.0, 3.4, [WHITE, STORE]);
    front.block(f, [-10.95, 10.95], [3.3, 3.55], 0.15, WHITE);
    for k in 0..6 {
        let u = 3.5 * (f64::from(k) - 2.5);
        front.window(f, u, 4.4, [1.4, 1.7], 0.0, [WHITE, OFFICE]);
    }
}
