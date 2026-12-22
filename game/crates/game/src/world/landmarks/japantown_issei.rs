//! The Issei Memorial Building, 565 North 5th Street (1910), once the
//! Kuwabara Hospital: a pale clapboard house trimmed in slate blue, a
//! small gable at each front corner with a dormer between, and four white
//! columns under a balcony.
//!
//! Sources: the outline is OpenStreetMap's (way 355360103; © OpenStreetMap
//! contributors, ODbL) and the height Santa Clara County's (11.2 m). The
//! rest is by eye from photographs on Wikimedia Commons (category "Issei
//! Memorial Building") and theclio.com, for shape and color only; the back
//! is plain, and the sides' windows repeat the front's.

use super::japantown_corner::{window, Front, CONCRETE, DECK, ROOMS};
use super::kit::{band, rect, Finish, Kit};
use super::{Landmark, Replace};

pub const ISSEI: Landmark = Landmark {
    name: "Issei Memorial Building",
    at: (37.347947, -121.894012),
    replaces: &[Replace::Named("Issei Memorial Building")],
    bounds: [[-13.5, -1.5, -18.5], [18.5, 12.0, 13.5]],
    build: issei,
};

const ISSEI_FRONT: Front = Front(57.8);

/// Pale boards, each lapped over the next.
const CLAPBOARD: Finish = Finish::Panels {
    rgb: 0xEFE9DA,
    size: [40.0, 0.17],
    joint: 0.025,
    tone: 0.22,
};
const TRIM: Finish = Finish::Paint(0x6F8BA6, 0.7, 0.0);
const FRIEZE: Finish = Finish::Paint(0x7C8592, 0.8, 0.0);
const COLUMN: Finish = Finish::Paint(0xEFEADB, 0.7, 0.0);
const SHINGLE: Finish = Finish::Paint(0x6F5850, 0.95, 0.0);
const NAVY: Finish = Finish::Paint(0x2C3B5E, 0.7, 0.0);
const HEDGE: Finish = Finish::Paint(0x4C6340, 0.95, 0.0);

fn issei(kit: &mut Kit) {
    let f = ISSEI_FRONT;
    let wide = [-8.17, 8.17];
    let (back, front) = (-4.47, 5.6);
    let house = f.block(wide, [back, front]);
    let s = &mut kit.body;
    s.extrude(&house, 0.0, 8.0, CLAPBOARD, DECK);
    s.extrude(&house, 8.0, 8.75, FRIEZE, FRIEZE);
    let middle = f.at(0.0, (back + front) / 2.0);
    let slopes = [SHINGLE, TRIM];
    s.roof(middle, [17.7, 11.5], f.right(), [8.7, 11.1], true, slopes);
    // A small gable at each end of the front.
    for u in [-6.2, 6.2] {
        let ends = [SHINGLE, CLAPBOARD];
        s.roof(f.at(u, 4.6), [3.7, 4.5], f.0, [8.72, 10.1], false, ends);
    }
    let edge = [
        [-2.4, 8.68],
        [0.0, 10.18],
        [2.4, 8.68],
        [1.95, 8.68],
        [0.0, 9.88],
        [-1.95, 8.68],
    ];
    for u in [-6.2, 6.2] {
        s.upright(&edge, f.up(u, 6.48, 0.0), f.0, 0.14, TRIM);
    }
    // The dormer over the door.
    s.extrude(
        &f.block([-1.75, 1.75], [0.6, 5.3]),
        8.8,
        10.45,
        CLAPBOARD,
        DECK,
    );
    s.roof(f.at(0.0, 3.1), [5.6, 4.7], f.0, [10.4, 11.15], true, slopes);
    // One storey more behind.
    let behind = f.block(wide, [-6.6, back]);
    s.extrude(&behind, 0.0, 3.6, CLAPBOARD, DECK);
    s.slab(
        &f.block([-8.6, 8.6], [-7.1, back]),
        [3.6, 4.5],
        f.0,
        0.15,
        SHINGLE,
    );
    kit.solid(&f.block(wide, [-6.6, front]));

    porch(kit);
    let s = &mut kit.fine;
    let glass = [ROOMS, TRIM];
    for u in [-6.4, -3.9, 3.9, 6.4] {
        window(s, f.up(u, front, 2.0), f.0, [1.3, 2.3], [2, 2], glass);
        window(s, f.up(u, front, 5.6), f.0, [1.2, 2.0], [2, 2], glass);
    }
    window(s, f.up(1.9, front, 5.6), f.0, [1.0, 2.0], [1, 2], glass);
    window(s, f.up(-0.4, front, 5.25), f.0, [1.2, 2.6], [1, 3], glass);
    for u in [-0.85, 0.85] {
        window(s, f.up(u, 5.3, 9.35), f.0, [1.0, 0.9], [2, 2], glass);
    }
    for (u, facing) in [(wide[0], f.right() + 180.0), (wide[1], f.right())] {
        for v in [-3.2, -1.2, 1.4, 3.8] {
            window(s, f.up(u, v, 2.0), facing, [0.95, 2.2], [1, 2], glass);
            window(s, f.up(u, v, 5.6), facing, [0.95, 1.9], [1, 2], glass);
        }
    }
    // Clipped hedges under the windows.
    for (u, v) in [([-9.2, -6.5], [6.9, 8.2]), ([-6.2, -4.1], [7.1, 8.3])] {
        s.extrude(&f.block(u, v), 0.0, 1.25, HEDGE, HEDGE);
    }
    // The name on its beam over the lawn; the boards under it are blank.
    for u in [-4.4, -2.0] {
        let post = f.block([u - 0.17, u + 0.17], [13.3, 13.64]);
        s.extrude(&post, 0.0, 1.55, COLUMN, COLUMN);
    }
    s.extrude(
        &f.block([-4.2, -2.2], [13.42, 13.52]),
        0.45,
        1.4,
        COLUMN,
        COLUMN,
    );
    let boards = [0.65, 0.92, 1.2].map(|h| [[-0.8, h], [0.8, h]]);
    s.strokes(f.up(-3.2, 13.53, 0.0), f.0, &boards, 0.17, FRIEZE);
    let beam = f.block([-4.95, -1.45], [13.32, 13.62]);
    s.extrude(&beam, 1.55, 1.89, SLATE, SLATE);
    kit.signature.weighted_letters(
        f.up(-3.2, 13.63, 1.63),
        f.0,
        "ISSEI MEMORIAL BUILDING",
        0.17,
        0.2,
        GILT,
    );
    kit.posts(&[f.at(-4.4, 13.47), f.at(-2.0, 13.47)], 0.25);
}

/// The sign's beam and the letters on it.
const SLATE: Finish = Finish::Paint(0x4F6675, 0.8, 0.0);
const GILT: Finish = Finish::Ink {
    rgb: 0xD8C79A,
    under: 0x4F6675,
    rough: 0.6,
    metal: 0.0,
};

/// The porch: four columns on a raised floor carrying a balcony with a
/// white balustrade, steps in its middle and a ramp to its north side.
fn porch(kit: &mut Kit) {
    let f = ISSEI_FRONT;
    let (front, edge) = (5.6, 7.75);
    let floor = f.block([-3.6, 3.6], [front, edge]);
    kit.body.extrude(&floor, 0.0, 1.1, CONCRETE, CONCRETE);
    kit.solid(&floor);
    kit.body.extrude(
        &f.block([-3.8, 3.8], [front, edge + 0.2]),
        4.9,
        5.25,
        TRIM,
        CONCRETE,
    );
    let s = &mut kit.fine;
    for u in [-3.25, -1.15, 1.15, 3.25] {
        let p = f.at(u, edge - 0.3);
        s.extrude(&rect(p, [0.32, 0.32], f.0), 1.1, 4.6, COLUMN, COLUMN);
        s.extrude(&rect(p, [0.46, 0.46], f.0), 4.6, 4.9, TRIM, TRIM);
        let post = rect(f.at(u, edge + 0.05), [0.16, 0.16], f.0);
        s.extrude(&post, 5.25, 6.35, COLUMN, COLUMN);
    }
    s.doors(f.up(0.0, front + 0.05, 1.1), f.0, [1.7, 2.3], [TRIM, ROOMS]);
    // The balustrade round three sides.
    let rail = f.plan(&[
        [-3.7, front],
        [-3.7, edge + 0.05],
        [3.7, edge + 0.05],
        [3.7, front],
    ]);
    for (from, to) in [(5.35, 5.45), (6.15, 6.27)] {
        s.extrude(&band(&rail, 0.12), from, to, COLUMN, COLUMN);
    }
    let across: Vec<_> = (0..28)
        .map(|k| -3.5 + f64::from(k) * 7.0 / 27.0)
        .map(|u| [[u, 5.45], [u, 6.15]])
        .collect();
    s.strokes(f.up(0.0, edge + 0.06, 0.0), f.0, &across, 0.1, COLUMN);
    let along: Vec<_> = (-3..=3)
        .map(|k| f64::from(k) * 0.28)
        .map(|u| [[u, 5.45], [u, 6.15]])
        .collect();
    for (u, facing) in [(-3.71, f.right() + 180.0), (3.71, f.right())] {
        s.strokes(f.up(u, 6.7, 0.0), facing, &along, 0.1, COLUMN);
    }
    for k in 0..5 {
        let k = f64::from(k);
        let step = f.block([-1.1, 1.1], [edge, edge + 0.32 * (5.0 - k)]);
        s.extrude(&step, 0.0, 0.2 * (k + 1.0), CONCRETE, CONCRETE);
    }
    let [x, z] = f.at(0.0, edge + 1.6);
    s.steps_foot([x, z], f.0, 2.2);
    let ramp = f.block([3.6, 11.6], [front + 0.6, edge]);
    s.sloped(
        &ramp,
        0.0,
        [0.1, 1.1],
        f.right() + 180.0,
        CONCRETE,
        CONCRETE,
    );
    for h in [0.5, 1.0] {
        let (low, high) = (f.up(11.6, edge, 0.1 + h), f.up(3.6, edge, 1.1 + h));
        s.bar(low, high, 0.1, NAVY);
    }
    // Close blue bars down the ramp and along the porch beside it.
    let mut bars: Vec<_> = (1..27)
        .map(|k| 3.6 + 0.3 * f64::from(k))
        .map(|u| (u, 1.1 - (u - 3.6) / 8.0))
        .map(|(u, foot)| [[u, foot + 0.1], [u, foot + 1.0]])
        .collect();
    bars.extend(
        (0..6)
            .map(|k| 1.4 + 0.32 * f64::from(k))
            .map(|u| [[u, 1.15], [u, 2.1]]),
    );
    bars.push([[1.15, 2.1], [3.25, 2.1]]);
    s.strokes(f.up(0.0, edge - 0.02, 0.0), f.0, &bars, 0.09, NAVY);
    for k in 0..=4 {
        let u = 3.6 + 2.0 * f64::from(k);
        let foot = 1.1 - f64::from(k) / 4.0;
        s.bar(
            f.up(u, edge, foot),
            f.up(u, edge, foot + 1.05),
            0.12,
            COLUMN,
        );
    }
}
