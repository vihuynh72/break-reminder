//! The old cannery's water tower off California Avenue in Sunnyvale: a
//! white steel column, flared at its foot, carrying a tank painted as a can
//! in midnight blue between gold rims.
//!
//! Sources: where it stands, its height and the flare of its foot are from
//! the USGS 3DEP lidar of 2020 (public domain); the tank's proportions and
//! its painting are by eye from a photograph on Wikimedia Commons, for shape
//! and color only. The maker's name on the label is left off.

use super::kit::{circle, dir, Finish, Kit, Shapes};
use super::office_walls::paint;
use super::Landmark;

pub const TOWER: Landmark = Landmark {
    name: "Cannery Water Tower",
    at: (37.381_104, -122.035_01),
    // The map has nothing here.
    replaces: &[],
    bounds: [[-5.0, -2.0, -5.0], [5.0, 31.0, 5.0]],
    build: tower,
};

const WHITE: Finish = Finish::Paint(0xE9EBEA, 0.5, 0.0);
const BLACK: Finish = Finish::Paint(0x17181C, 0.5, 0.0);
const MIDNIGHT: Finish = Finish::Paint(0x1E2E5C, 0.5, 0.0);
const GOLD: Finish = paint(0xD9A24A);
const LEAF: Finish = paint(0x7C9A6E);
const DARK_LEAF: Finish = paint(0x52704C);
const DISH: Finish = paint(0xD5E0E4);
const HEAP: Finish = paint(0xE0913F);
const HEAP_LIGHT: Finish = paint(0xF0C277);

/// The tank's radius, its flat sides and the heights of its rims.
const RADIUS: f64 = 4.35;
const SIDES: usize = 36;
const LABEL: [f64; 2] = [19.6, 30.0];

fn tower(kit: &mut Kit) {
    kit.solid(&circle([0.0, 0.0], 4.2, 12));
    let b = &mut kit.body;
    let column = [
        [4.2, 0.0],
        [3.5, 2.0],
        [2.5, 4.8],
        [1.95, 6.6],
        [1.5, 8.6],
        [1.38, 10.0],
        [1.38, 14.2],
        [1.75, 14.9],
        [3.2, 16.5],
    ];
    b.turned([0.0, 0.0], &column, 20, 0.0, WHITE);
    let foot = [[3.15, 16.4], [RADIUS, 17.8], [RADIUS, LABEL[0]]];
    b.turned([0.0, 0.0], &foot, SIDES, 0.0, BLACK);
    let drum = circle([0.0, 0.0], RADIUS, SIDES);
    b.extrude(&drum, LABEL[0] - 0.1, LABEL[1] - 0.05, MIDNIGHT, WHITE);
    let rim = circle([0.0, 0.0], RADIUS + 0.06, SIDES);
    b.extrude(&rim, LABEL[0], LABEL[0] + 0.35, GOLD, GOLD);
    b.extrude(&rim, LABEL[1] - 0.45, LABEL[1], GOLD, GOLD);
    for y in [12.4, 13.4] {
        kit.fine.ring([0.0, 0.0], [1.6, 1.68], y, y + 0.08, WHITE);
    }
    // The same picture faces California Avenue and the railway.
    for side in [3, 3 + SIDES / 2] {
        label(&mut kit.signature, side);
    }
}

/// The can's picture about the tank's flat side `side`: a glass dish on a
/// stem with a golden heap in it, among leaves. Each shape is the heights
/// of its lower and upper edge at the corners of the sides it crosses, from
/// so many sides right of the picture's middle.
fn label(s: &mut Shapes, side: usize) {
    let shapes: [(i32, Finish, &[[f64; 2]]); 9] = [
        // The foot, the stem and the bowl of the dish.
        (
            -3,
            DISH,
            &[
                [21.9, 21.9],
                [21.5, 22.2],
                [21.4, 22.5],
                [21.4, 22.6],
                [21.5, 22.5],
                [21.6, 22.2],
                [21.9, 21.9],
            ],
        ),
        (0, DISH, &[[22.4, 23.9], [22.4, 23.9]]),
        (
            -4,
            DISH,
            &[
                [25.2, 25.4],
                [24.2, 25.5],
                [23.8, 25.6],
                [23.6, 25.6],
                [23.5, 25.6],
                [23.5, 25.6],
                [23.6, 25.6],
                [23.8, 25.6],
                [24.2, 25.5],
                [25.2, 25.4],
            ],
        ),
        (
            -3,
            HEAP,
            &[
                [25.3, 25.4],
                [24.9, 26.4],
                [24.7, 27.0],
                [24.6, 27.2],
                [24.6, 27.2],
                [24.7, 27.0],
                [24.9, 26.4],
                [25.3, 25.4],
            ],
        ),
        (
            -1,
            HEAP_LIGHT,
            &[[25.0, 25.9], [24.9, 26.8], [24.9, 26.8], [25.0, 25.9]],
        ),
        (
            2,
            LEAF,
            &[
                [27.4, 27.6],
                [26.9, 28.3],
                [26.8, 28.7],
                [27.2, 28.8],
                [28.0, 28.8],
            ],
        ),
        (
            5,
            DARK_LEAF,
            &[
                [22.2, 22.3],
                [21.6, 24.3],
                [21.4, 24.9],
                [22.0, 24.6],
                [23.4, 23.5],
            ],
        ),
        (
            -8,
            LEAF,
            &[
                [24.6, 24.7],
                [23.6, 27.2],
                [23.8, 28.4],
                [25.4, 28.6],
                [27.9, 28.1],
            ],
        ),
        (
            -6,
            DARK_LEAF,
            &[[21.6, 21.7], [21.1, 23.0], [21.3, 23.4], [22.6, 22.7]],
        ),
    ];
    let step = 360.0 / SIDES as f64;
    // Half a side's width, and how far its face stands from the axis.
    let (half, face) = {
        let a = (step / 2.0).to_radians();
        (RADIUS * a.sin(), RADIUS * a.cos())
    };
    for (layer, (first, finish, edges)) in shapes.into_iter().enumerate() {
        let out = face + 0.02 + 0.012 * layer as f64;
        for (k, w) in edges.windows(2).enumerate() {
            // Rightward seen from in front is back round the compass.
            let bearing = step * (side as f64 - f64::from(first) - k as f64 - 0.5);
            let p = dir(bearing) * out;
            let [[a0, a1], [c0, c1]] = [w[0], w[1]];
            let patch = [[-half, a0], [half, c0], [half, c1], [-half, a1]];
            s.pane(&patch, [p.x, 0.0, p.y], bearing, finish);
        }
    }
}
