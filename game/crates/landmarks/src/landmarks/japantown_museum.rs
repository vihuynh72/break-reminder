//! The Japanese American Museum of San José, 535 North 5th Street (2010):
//! white walls crossed with dark timber under low brown metal roofs, a
//! gable over oak doors between two round windows, and a base of red brick
//! with the museum's name.
//!
//! Sources: the outline is OpenStreetMap's (way 350497048; © OpenStreetMap
//! contributors, ODbL) and the height Santa Clara County's (9.4 m). The
//! rest is by eye from two photographs of the front, on Wikimedia Commons
//! and theclio.com, for shape and color only; the back is plain.

use super::japantown_corner::{window, Front, CONCRETE, DECK, ROOMS, WHITE};
use super::kit::{circle, stations, Finish, Kit, Room};
use super::{Landmark, Replace};

pub const MUSEUM: Landmark = Landmark {
    name: "Japanese American Museum of San José",
    at: (37.347503, -121.893711),
    replaces: &[Replace::Named("Japanese American Museum of San Jose")],
    bounds: [[-18.5, -1.5, -17.0], [21.0, 10.5, 16.5]],
    build: museum,
};

const MUSEUM_FRONT: Front = Front(59.4);

const HALL: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: 0x36424A,
    floor: 5.0,
    ground: 6.0,
};
const BARK: Finish = Finish::Paint(0x3E322C, 0.8, 0.0);
/// Brown standing-seam metal.
const METAL: Finish = Finish::Paint(0x4B423D, 0.75, 0.0);
const RED_BRICK: Finish = Finish::Brick(0x8E5140);
/// Leaves and dry earth.
const EARTH: Finish = Finish::Paint(0x6A6146, 0.95, 0.0);
const OAK: Finish = Finish::Paint(0xA8692F, 0.6, 0.0);
const SCREEN: Finish = Finish::Paint(0xE6DCC2, 0.8, 0.0);
const LETTERS: Finish = Finish::Ink {
    rgb: 0xE4E4E0,
    under: 0x8E5140,
    rough: 0.5,
    metal: 0.2,
};

fn museum(kit: &mut Kit) {
    let f = MUSEUM_FRONT;
    let (half, deep) = (8.97, 13.69);
    // The entrance stands back between the front's two rooms.
    let recess = deep - 1.2;
    let walls = f.plan(&[
        [-half, -deep],
        [half, -deep],
        [half, deep],
        [3.7, deep],
        [3.7, recess],
        [-3.0, recess],
        [-3.0, deep],
        [-half, deep],
    ]);
    let s = &mut kit.body;
    s.extrude(&walls, 0.0, 4.4, WHITE, DECK);
    // Low roofs run all round, under a long gable with a narrower one
    // standing out of its front.
    let low = [METAL, BARK];
    s.roof([0.0, 0.0], [29.2, 19.8], f.0, [4.35, 8.0], true, low);
    let gable = [METAL, WHITE];
    s.extrude(&f.block([-5.0, 5.0], [-10.0, 8.6]), 4.4, 6.75, WHITE, DECK);
    s.roof(
        f.at(0.0, -0.4),
        [19.8, 11.4],
        f.0,
        [6.4, 9.25],
        false,
        gable,
    );
    s.extrude(&f.block([-3.0, 3.0], [8.0, 10.7]), 4.4, 7.7, WHITE, DECK);
    s.roof(f.at(0.0, 8.85), [3.7, 7.9], f.0, [7.4, 9.38], false, gable);
    // Dark edges stand out over both walls.
    let edge = [
        [-5.75, 6.4],
        [0.0, 9.28],
        [5.75, 6.4],
        [5.75, 6.1],
        [0.0, 8.95],
        [-5.75, 6.1],
    ];
    s.upright(&edge, f.up(0.0, 9.55, 0.0), f.0, 0.2, BARK);
    let edge = [
        [-3.95, 7.42],
        [0.0, 9.42],
        [3.95, 7.42],
        [3.95, 7.12],
        [0.0, 9.1],
        [-3.95, 7.12],
    ];
    s.upright(&edge, f.up(0.0, 11.1, 0.0), f.0, 1.0, BARK);
    // The louvred box on the ridge.
    let louvre = f.block([-0.9, 0.9], [2.6, 6.2]);
    s.extrude(&louvre, 8.6, 9.75, Finish::Slats(0x6B625A, 0.6, 0.2), METAL);
    kit.solid(&walls);
    museum_front(kit, recess);

    let s = &mut kit.fine;
    // The roof's seams on the front slope.
    for k in -9..=9 {
        let u = f64::from(k);
        let run = (9.9 - u.abs()).min(4.0);
        let rise = 3.65 / 9.9;
        s.bar(
            f.up(u, deep + 0.9, 4.42),
            f.up(u, deep + 0.9 - run, 4.42 + run * rise),
            0.07,
            METAL,
        );
    }
    // Posts and a rail in dark timber along both sides.
    for (u, facing) in [(-half - 0.02, f.right() + 180.0), (half + 0.02, f.right())] {
        let mut timbers: Vec<_> = (-4..=4)
            .map(|k| f64::from(k) * 3.35)
            .map(|x| [[x, 0.3], [x, 4.3]])
            .collect();
        timbers.push([[-13.5, 4.28], [13.5, 4.28]]);
        s.strokes(f.up(u, 0.0, 0.0), facing, &timbers, 0.24, BARK);
    }
}

/// The street front: brick and windows left, oak doors between round
/// windows in the recess, glazed doors right, and the gable's timbers.
fn museum_front(kit: &mut Kit, recess: f64) {
    let f = MUSEUM_FRONT;
    let deep = 13.69;
    let floor = 0.9;
    let porch = f.block([-3.0, 3.7], [recess, deep + 1.4]);
    kit.body.extrude(&porch, 0.0, floor, CONCRETE, CONCRETE);
    kit.solid(&porch);
    let s = &mut kit.fine;
    for k in 0..5 {
        let k = f64::from(k);
        let step = f.block([-1.5, 2.1], [deep + 1.4, deep + 3.0 - 0.32 * k]);
        s.extrude(&step, 0.0, 0.18 * (k + 1.0) - 0.02, CONCRETE, CONCRETE);
    }
    let [x, z] = f.at(0.3, deep + 3.0);
    s.steps_foot([x, z], f.0, 3.6);
    for u in [-1.4, 2.0] {
        let [low, high] = [(deep + 2.9, 0.95), (deep + 1.3, 1.8)].map(|(v, h)| f.up(u, v, h));
        s.bar(low, high, 0.06, BARK);
        for ([x, y, z], drop) in [(low, 0.95), (high, 0.95)] {
            s.bar([x, y - drop, z], [x, y, z], 0.06, BARK);
        }
    }
    // The yard banks up from the sidewalk to the walls.
    for (u, high) in [([-9.2, -1.6], 0.75), ([2.2, 8.9], 0.95)] {
        let bank = f.block(u, [deep - 0.1, deep + 3.0]);
        s.sloped(&bank, 0.0, [0.1, high], f.0 + 180.0, EARTH, EARTH);
    }
    let base = f.block([-9.2, -3.0], [deep - 3.4, deep + 0.25]);
    s.extrude(&base, 0.0, 2.25, RED_BRICK, CONCRETE);
    kit.signature.weighted_letters(
        f.up(-6.05, deep + 0.28, 1.68),
        f.0,
        "JAPANESE AMERICAN MUSEUM OF SAN JOSE",
        0.2,
        0.2,
        LETTERS,
    );

    let wall = |out: f64| f.up(0.0, deep + out, 0.0);
    let timbers = [
        [[-8.8, 2.3], [-8.8, 4.3]],
        [[-6.6, 2.3], [-6.6, 4.3]],
        [[-4.5, 2.3], [-4.5, 4.3]],
        [[-3.15, 2.3], [-3.15, 4.3]],
        [[-8.8, 3.85], [-6.6, 3.85]],
        [[-4.5, 3.85], [-3.15, 3.85]],
        [[-8.8, 4.27], [8.8, 4.27]],
        [[3.85, 0.9], [3.85, 4.3]],
        [[8.8, 0.9], [8.8, 4.3]],
        [[3.85, 3.7], [8.8, 3.7]],
        [[3.85, 1.0], [8.8, 1.0]],
    ];
    s.strokes(wall(0.02), f.0, &timbers, 0.28, BARK);
    window(
        s,
        f.up(-7.7, deep, 2.4),
        f.0,
        [1.7, 1.25],
        [5, 4],
        [HALL, BARK],
    );
    window(
        s,
        f.up(-3.85, deep, 2.4),
        f.0,
        [0.85, 1.2],
        [2, 4],
        [HALL, BARK],
    );
    for u in [4.85, 6.35, 7.8] {
        window(
            s,
            f.up(u, deep, 1.15),
            f.0,
            [1.2, 2.35],
            [2, 4],
            [HALL, OAK],
        );
    }

    // The entrance.
    let back = |out: f64| f.up(0.0, recess + out, 0.0);
    let doors = [[-0.98, floor], [0.98, floor], [0.98, 3.4], [-0.98, 3.4]];
    s.upright(&doors, back(0.05), f.0, 0.12, OAK);
    s.door_drawn(f.up(0.0, recess, floor), f.0, 2.0);
    s.strokes(back(0.13), f.0, &[[[0.0, 1.0], [0.0, 3.35]]], 0.06, BARK);
    let posts = [
        [[-1.15, floor], [-1.15, 4.2]],
        [[1.15, floor], [1.15, 4.2]],
        [[-2.9, 1.0], [-1.15, 1.0]],
        [[1.15, 1.0], [3.6, 1.0]],
    ];
    s.strokes(back(0.03), f.0, &posts, 0.22, BARK);
    let beam = f.block([-1.65, 1.65], [recess, recess + 0.22]);
    s.extrude(&beam, 3.5, 3.78, BARK, BARK);
    for u in [-2.05, 2.15] {
        let round = |radius: f64| circle([0.0, 0.0], radius, 20);
        s.upright(&round(0.8), f.up(u, recess, 2.5), f.0, 0.14, BARK);
        s.upright(&round(0.67), f.up(u, recess, 2.5), f.0, 0.18, OAK);
        s.pane(&round(0.59), f.up(u, recess + 0.1, 2.5), f.0, HALL);
        let bars = [-0.3, -0.1, 0.1, 0.3].map(|x| [[x, -0.5], [x, 0.5]]);
        s.strokes(f.up(u, recess + 0.11, 2.5), f.0, &bars, 0.07, OAK);
    }

    // The gable: six pale screens under six dark windows between timbers,
    // and posts up to its peak.
    let face = 10.7;
    for u in stations(&[[-1.85, 0.0], [1.85, 0.0]], 0.74) {
        let u = u[0];
        window(
            s,
            f.up(u, face, 6.05),
            f.0,
            [0.5, 0.65],
            [1, 1],
            [SCREEN, OAK],
        );
        window(
            s,
            f.up(u, face, 6.95),
            f.0,
            [0.56, 0.65],
            [2, 2],
            [ROOMS, BARK],
        );
    }
    let timbers = [
        [[-3.0, 6.83], [3.0, 6.83]],
        [[-2.6, 7.75], [2.6, 7.75]],
        [[-2.35, 5.6], [-2.35, 7.75]],
        [[2.35, 5.6], [2.35, 7.75]],
        [[0.0, 7.75], [0.0, 9.0]],
        [[-0.95, 7.75], [-0.95, 8.55]],
        [[0.95, 7.75], [0.95, 8.55]],
    ];
    s.strokes(f.up(0.0, face + 0.02, 0.0), f.0, &timbers, 0.18, BARK);
}
