//! The apartment building at 1375 Lick Avenue beside Highway 87, San José:
//! ten floors of cream stucco on a beige foot of two. Two tan bays stand
//! out of each long side between stacks of corner balconies and end in an
//! arcade of four tall arches behind a balustrade; each narrow end has a
//! tan panel with a pair of arched windows at its top.
//!
//! Sources: the outline is OpenStreetMap's (way 373356611; © OpenStreetMap
//! contributors, ODbL), simplified. The heights (cornice 33.9 m, bays
//! 31.5 m, roof 35.4 m) and the bays' places are measured from the 2020
//! USGS 3DEP lidar survey of the county. Windows, arches and colors are by
//! eye from photographs on Wikimedia Commons, for shape and color only, of
//! the west end and one long side, which the others repeat.

use super::kit::{arch, arch_curve, inset, Finish, Kit, Room};
use super::office_walls::{glass, paint, Frame, Wall, ROOF, SHADE};
use super::{Landmark, Replace};

pub const LICK_1375: Landmark = Landmark {
    name: "1375 Lick Avenue",
    at: (37.31096, -121.88249),
    replaces: &[Replace::Containing(37.31096, -121.88249)],
    bounds: [[-36.0, -1.5, -30.0], [32.0, 37.0, 34.0]],
    build,
};

const CREAM: Finish = Finish::Stucco(0xCBC5B6);
const TAN: Finish = Finish::Stucco(0xA08975);
const BEIGE: Finish = Finish::Stucco(0xA09787);
const TRIM: Finish = paint(0xB5AA94);
const TINT: u32 = 0x33424C;
const WINDOW: Finish = glass(Room::Residence, TINT, FLOOR as f32, FOOT as f32);
const FRAME: Finish = Finish::Ink {
    rgb: 0xDADCDA,
    under: TINT,
    rough: 0.6,
    metal: 0.0,
};
const RAIL: Finish = Finish::Paint(0x4A4642, 0.6, 0.2);

/// u runs along the building, away from the freeway, v across it.
const AXES: Frame = Frame {
    origin: [0.0, 0.0],
    bearing: 57.0,
};
const WEST: f64 = -31.2;
const EAST: f64 = 25.0;
const NORTH: f64 = -7.9;
const SOUTH: f64 = 14.2;
const FOOT: f64 = 6.4;
const FLOOR: f64 = 3.1;
/// Where the bays' arcades start, two floors under the last, and end.
const ARCADE: f64 = FOOT + 6.0 * FLOOR;
const CROWN: f64 = 31.5;
const TOP: f64 = 33.9;
/// The bays: their middles from either end, half their length, how far they
/// stand out and how wide the balconies at their corners are.
const MIDDLE: f64 = 15.2;
const HALF: f64 = 8.3;
const OUT: f64 = 1.5;
const BALCONY: f64 = 2.5;

const WIDE: [f64; 2] = [2.0, 1.75];
const NARROW: [f64; 2] = [0.95, 1.75];

fn build(kit: &mut Kit) {
    let plan = AXES.block([WEST, EAST], [NORTH, SOUTH]);
    kit.solid(&plan);
    let b = &mut kit.body;
    b.extrude(&plan, 0.0, FOOT, BEIGE, ROOF);
    b.extrude(&plan, FOOT, TOP - 0.7, CREAM, ROOF);
    b.extrude(&inset(&plan, -0.2), FOOT - 0.2, FOOT + 0.25, TRIM, ROOF);
    b.extrude(&inset(&plan, -0.25), TOP - 1.2, TOP - 0.6, TRIM, ROOF);
    b.extrude(&inset(&plan, -0.55), TOP - 0.6, TOP, TRIM, ROOF);
    let roof = AXES.block([WEST + 7.0, EAST - 5.0], [NORTH + 2.0, SOUTH - 2.0]);
    b.extrude(&roof, TOP - 0.1, 35.4, CREAM, ROOF);

    let ([w, e], [n, s]) = ([WEST, EAST], [NORTH, SOUTH]);
    for wall in [AXES.wall([w, n], [e, n]), AXES.wall([e, s], [w, s])] {
        let length = wall.length();
        for row in 0..8 {
            let y = FOOT + FLOOR * f64::from(row) + 0.8;
            for (from, size) in [(2.6, WIDE), (5.4, NARROW), (length / 2.0 - 2.1, WIDE)] {
                window(kit, wall, from, y, size);
                window(kit, wall, length - from, y, size);
            }
        }
        for along in [2.6, 7.5, 11.2, 15.0, 18.9, 22.8, length / 2.0 - 1.6] {
            for along in [along, length - along] {
                window(kit, wall, along, 3.7, WIDE);
                window(kit, wall, along, 0.5, [2.0, 2.2]);
            }
        }
        for middle in [MIDDLE, length - MIDDLE] {
            bay(kit, wall, middle);
        }
    }
    for wall in [AXES.wall([e, n], [e, s]), AXES.wall([w, s], [w, n])] {
        end(kit, wall);
    }
}

/// A window with its foot `y` m up: a tall pair of panes over a low one.
fn window(kit: &mut Kit, wall: Wall, along: f64, y: f64, size: [f64; 2]) {
    wall.pane(&mut kit.signature, along, y, size, WINDOW);
    let [half, high] = [size[0] / 2.0, size[1]];
    let mut bars = vec![[[-half, 0.45], [half, 0.45]], [[-half, high], [half, high]]];
    if half > 0.6 {
        bars.push([[0.0, 0.45], [0.0, high]]);
    }
    let [x, z] = wall.at(along, 0.07);
    kit.fine
        .strokes([x, y, z], wall.facing(), &bars, 0.1, FRAME);
}

/// The plan from `a` to `b` along a wall, between `near` and `far` m out.
fn strip(wall: Wall, [a, b]: [f64; 2], [near, far]: [f64; 2]) -> [[f64; 2]; 4] {
    [
        wall.at(a, far),
        wall.at(b, far),
        wall.at(b, near),
        wall.at(a, near),
    ]
}

/// A tan bay about `middle`, between its balconies, under its arcade.
fn bay(kit: &mut Kit, wall: Wall, middle: f64) {
    let [a, b] = [middle - HALF, middle + HALF];
    let [c, d] = [a + BALCONY, b - BALCONY];
    let block = strip(wall, [c, d], [-0.1, OUT]);
    kit.body.extrude(&block, 0.0, FOOT, BEIGE, ROOF);
    kit.body.extrude(&block, FOOT, ARCADE, TAN, ROOF);
    let whole = strip(wall, [a, b], [-0.1, OUT]);
    kit.solid(&whole);
    for (from, to, more) in [
        (FOOT - 0.2, FOOT + 0.25, 0.2),
        (ARCADE - 0.2, ARCADE + 0.3, 0.3),
        (CROWN - 0.6, CROWN, 0.5),
    ] {
        let slab = strip(wall, [a - more, b + more], [-0.1, OUT + more]);
        kit.body.extrude(&slab, from, to, TRIM, ROOF);
    }

    // Its face, seen as a wall of its own.
    let face = Wall::between(wall.at(c, OUT), wall.at(d, OUT));
    let step = (d - c) / 4.0;
    for k in 0..4 {
        let along = step * (f64::from(k) + 0.5);
        for row in 0..6 {
            window(kit, face, along, FOOT + FLOOR * f64::from(row) + 0.8, WIDE);
        }
        window(kit, face, along, 3.7, WIDE);
        window(kit, face, along, 0.5, [2.0, 2.2]);
        // The rooms behind the arcade.
        for row in 6..8 {
            window(
                kit,
                wall,
                c + along,
                FOOT + FLOOR * f64::from(row) + 0.5,
                WIDE,
            );
        }
    }

    // The arcade.
    let far = (d - c) / 2.0 + 0.6;
    let [low, high] = [ARCADE + 0.2, CROWN - 0.5];
    let mut outline = vec![[-far, high], [-far, low]];
    for k in 0..4 {
        let u = step * (f64::from(k) - 1.5);
        let half = step / 2.0 - 0.4;
        outline.push([u - half, low]);
        for [x, y] in arch_curve(2.0 * half, [ARCADE + 3.9, half], 8) {
            outline.push([u + x, y]);
        }
        outline.push([u + half, low]);
    }
    outline.extend([[far, low], [far, high]]);
    let [x, z] = wall.at(middle, OUT - 0.25);
    kit.body
        .upright(&outline, [x, 0.0, z], wall.facing(), 0.5, TRIM);
    let [x, z] = wall.at(middle, OUT - 0.3);
    let rail = [[[-far, ARCADE + 0.75], [far, ARCADE + 0.75]]];
    kit.fine
        .strokes([x, 0.0, z], wall.facing(), &rail, 0.9, TRIM);

    // A stack of balconies at each corner, on a post.
    for (from, to, post) in [(a, c, a + 0.3), (d, b, b - 0.3)] {
        let post = strip(wall, [post - 0.3, post + 0.3], [OUT - 0.6, OUT]);
        kit.body.extrude(&post, 0.0, ARCADE, TAN, TAN);
        let along = (from + to) / 2.0;
        wall.pane(
            &mut kit.signature,
            along,
            FOOT,
            [to - from, ARCADE - FOOT],
            SHADE,
        );
        let mut rails = Vec::new();
        for row in 0..6 {
            let y = FOOT + FLOOR * f64::from(row);
            if row > 0 {
                let floor = strip(wall, [from, to], [0.0, OUT - 0.05]);
                kit.fine.extrude(&floor, y - 0.2, y + 0.05, TAN, TAN);
            }
            for up in [0.35, 0.7, 1.05] {
                rails.push([[-BALCONY / 2.0, y + up], [BALCONY / 2.0, y + up]]);
            }
        }
        let [x, z] = wall.at(along, OUT - 0.1);
        kit.fine
            .strokes([x, 0.0, z], wall.facing(), &rails, 0.08, RAIL);
    }
}

/// A narrow end: a tan panel up its middle with two arched windows on top.
fn end(kit: &mut Kit, wall: Wall) {
    let length = wall.length();
    let middle = length / 2.0;
    let panel = strip(wall, [middle - 4.3, middle + 4.3], [-0.1, 0.3]);
    kit.body.extrude(&panel, FOOT, TOP - 1.3, TAN, ROOF);
    let ledge = strip(wall, [middle - 4.6, middle + 4.6], [-0.1, 0.6]);
    kit.body
        .extrude(&ledge, ARCADE - 0.2, ARCADE + 0.3, TRIM, ROOF);
    let face = Wall::between(wall.at(middle - 4.3, 0.3), wall.at(middle + 4.3, 0.3));
    for row in 0..8 {
        let y = FOOT + FLOOR * f64::from(row) + 0.8;
        for from in [2.2, 5.0] {
            let size = if from < 3.0 { WIDE } else { NARROW };
            window(kit, wall, from, y, size);
            window(kit, wall, length - from, y, size);
        }
        for along in [2.2, 6.4] {
            if row < 7 {
                window(kit, face, along, y, WIDE);
                continue;
            }
            let [x, z] = face.at(along, 0.05);
            let head = arch(2.3, [0.0, 0.9], 1.15);
            kit.signature.pane(&head, [x, y, z], face.facing(), WINDOW);
            let [x, z] = face.at(along, 0.07);
            let bars = [[[0.0, 0.0], [0.0, 2.0]], [[-1.1, 0.9], [1.1, 0.9]]];
            kit.fine
                .strokes([x, y, z], face.facing(), &bars, 0.1, FRAME);
        }
    }
    for along in [
        2.2,
        5.0,
        middle - 2.1,
        middle + 2.1,
        length - 5.0,
        length - 2.2,
    ] {
        window(kit, wall, along, 3.7, WIDE);
    }
    let [x, z] = wall.at(middle, 0.08);
    kit.fine
        .doors([x, 0.0, z], wall.facing(), [2.8, 2.6], [TRIM, WINDOW]);
}
