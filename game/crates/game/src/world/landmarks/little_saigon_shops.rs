//! Little Saigon's shops on Story Road: two long rows of small stucco
//! fronts in yellow, plum, sand and gray, end on to the street, each
//! ending there in a gabled front with a balcony between two yellow corner
//! pavilions under stepped cornices and little domes.
//!
//! Sources: the outlines are OpenStreetMap's ways 118247414 and 118247417
//! (© OpenStreetMap contributors, ODbL), squared to the street. Heights are
//! measured from the USGS 3DEP lidar survey of 2020 (public domain): the
//! roofs at 6.5 m, the taller fronts up to 9, the gables' ridges at 10.3,
//! the pavilions' cornices at 9.8 and their domes to 11.4. Colors and parts
//! are by eye from photographs on Wikimedia Commons (2021); which color
//! stands where along the lanes is not surveyed.

use super::kit::{arch, dir, inset, rect, Dome, Finish, Kit};
use super::little_saigon::{at, block, AT, DECK, EAST, SHOP, STREET};
use super::{Landmark, Replace};
use bevy::math::DVec2;

pub const SHOPS: Landmark = Landmark {
    name: "Little Saigon, the yellow shops",
    at: AT,
    replaces: &[
        Replace::Containing(37.331779, -121.856751),
        Replace::Containing(37.331303, -121.857286),
    ],
    bounds: [[-134.0, -1.5, 5.0], [36.0, 13.0, 180.0]],
    build,
};

const YELLOW: Finish = Finish::Stucco(0xCBA24A);
const PLUM: Finish = Finish::Stucco(0x8C5A55);
const SAND: Finish = Finish::Stucco(0xC8B795);
const STONE: Finish = Finish::Stucco(0xB3A68E);
const GRAY: Finish = Finish::Stucco(0x8E877C);
/// The cornices and the domes.
const CAP: Finish = Finish::Paint(0xC2B69E, 0.85, 0.0);
/// The panels set in the gables and the blind arches.
const PANEL: Finish = Finish::Paint(0x958B79, 0.9, 0.0);
const AWNING: Finish = Finish::Paint(0xA98148, 0.9, 0.0);
const RED_AWNING: Finish = Finish::Paint(0x8E3A2C, 0.9, 0.0);
const SHADE: Finish = Finish::Paint(0x2B2620, 0.9, 0.0);
const SIGN: Finish = Finish::Paint(0xEDE8DC, 0.7, 0.0);
const INK: Finish = Finish::Paint(0x7A5A2A, 0.6, 0.0);

/// The middles of the two rows along the street, half their width, and
/// the line of their fronts.
const ROWS: [f64; 2] = [-63.6, -134.7];
const HALF: f64 = 19.4;
const FRONT: f64 = 86.2;

fn build(kit: &mut Kit) {
    for middle in ROWS {
        row(kit, middle);
        for side in [-1.0, 1.0] {
            pavilion(kit, middle + 18.85 * side, side);
            lane(kit, middle, side);
        }
        gable(kit, middle);
    }
    // The low sign by the drive between the rows.
    let [x, z] = at(-92.5, 92.5);
    let wall = [5.4, 1.7, 0.5];
    kit.fine.sign(
        [x, 0.0, z],
        STREET,
        wall,
        "LITTLE SAIGON",
        0.55,
        [SIGN, INK],
    );
}

/// The body of a row, and the low links either side of its gabled front
/// with their small blind arches and dark shopfronts.
fn row(kit: &mut Kit, middle: f64) {
    let walls = block([middle - HALF, middle + HALF], [-12.0, FRONT]);
    let b = &mut kit.body;
    b.extrude(&walls, 0.0, 6.6, STONE, DECK);
    b.extrude(&inset(&walls, -0.35), 6.4, 6.85, CAP, DECK);
    kit.solid(&walls);
    let f = &mut kit.fine;
    for side in [-1.0, 1.0] {
        let on = |u: f64, out: f64| {
            let [x, z] = at(middle + u * side, FRONT + out);
            [x, 0.0, z]
        };
        let front = [[-3.4, 0.2], [3.4, 0.2], [3.4, 3.5], [-3.4, 3.5]];
        f.pane(&front, on(11.6, 0.02), STREET, SHOP);
        for u in [9.6, 11.6, 13.6] {
            f.pane(&arch(1.3, [4.3, 5.2], 0.6), on(u, 0.02), STREET, YELLOW);
            f.pane(&arch(0.95, [4.45, 5.2], 0.45), on(u, 0.04), STREET, PANEL);
        }
    }
}

/// A yellow corner pavilion with its middle at `u`: an open porch with
/// awnings below, an arched panel on each outer face, a cornice in two
/// steps and a dome.
fn pavilion(kit: &mut Kit, u: f64, side: f64) {
    let c = at(u, 86.6);
    let square = |size: f64| rect(c, [size, size], STREET);
    kit.solid(&square(6.8));
    let b = &mut kit.body;
    b.extrude(&square(6.8), 0.0, 9.2, YELLOW, DECK);
    for (size, from, to) in [(7.5, 8.95, 9.4), (8.1, 9.38, 9.8), (3.4, 9.75, 10.1)] {
        b.extrude(&square(size), from, to, CAP, DECK);
    }
    let dome = Dome {
        center: c,
        radius: 1.45,
        base: 10.05,
        rise: 1.4,
    };
    b.dome(&dome, CAP);
    for facing in [STREET, EAST + 90.0 - 90.0 * side] {
        let on = |out: f64| {
            let p = DVec2::from(c) + dir(facing) * (3.4 + out);
            [p.x, 0.0, p.y]
        };
        let f = &mut kit.fine;
        let porch = [[-2.2, 0.0], [2.2, 0.0], [2.2, 3.3], [-2.2, 3.3]];
        f.pane(&porch, on(0.02), facing, SHADE);
        f.pane(&arch(3.0, [5.0, 7.0], 0.8), on(0.02), facing, CAP);
        f.pane(&arch(2.4, [5.3, 6.95], 0.55), on(0.04), facing, YELLOW);
        let p = DVec2::from(c) + dir(facing) * 4.05;
        let shade = rect(p.to_array(), [1.4, 4.8], facing);
        f.slab(&shade, [3.4, 4.5], facing + 180.0, 0.12, AWNING);
    }
}

/// The gabled front in the middle of a row's end: three blind arches over a
/// balcony, under a pediment with a sunk panel.
fn gable(kit: &mut Kit, middle: f64) {
    let (half, face) = (7.7, 88.4);
    let c = at(middle, face - 2.0);
    kit.body
        .gabled(c, [4.0, 2.0 * half], STREET, [8.6, 10.2], SAND, DECK);
    kit.solid(&rect(c, [4.0, 2.0 * half], STREET));
    let on = |out: f64| {
        let [x, z] = at(middle, face + out);
        [x, 0.0, z]
    };
    let [x, _, z] = on(0.1);
    let b = &mut kit.body;
    b.barge([x, 8.75, z], STREET, [half + 0.5, 1.65], 0.45, CAP);
    let line = |from: f64, to: f64| block([middle - half - 0.4, middle + half + 0.4], [from, to]);
    b.extrude(&line(face - 0.2, face + 0.4), 8.35, 8.75, CAP, CAP);
    let deck = block(
        [middle - half + 1.2, middle + half - 1.2],
        [face - 0.1, face + 1.2],
    );
    b.extrude(&deck, 3.95, 4.4, CAP, CAP);
    let f = &mut kit.fine;
    let tympanum = [[-4.6, 8.95], [4.6, 8.95], [0.0, 9.85]];
    f.pane(&tympanum, on(0.02), STREET, PANEL);
    for u in [-3.7, 0.0, 3.7] {
        let shift = |outline: Vec<[f64; 2]>| -> Vec<[f64; 2]> {
            outline.iter().map(|&[x, y]| [x + u, y]).collect()
        };
        f.pane(&shift(arch(3.0, [4.5, 6.4], 1.5)), on(0.02), STREET, CAP);
        f.pane(&shift(arch(2.4, [4.5, 6.4], 1.2)), on(0.04), STREET, PANEL);
    }
    let shop = [[-5.8, 0.2], [5.8, 0.2], [5.8, 3.7], [-5.8, 3.7]];
    f.pane(&shop, on(0.02), STREET, SHOP);
    let along = [middle - half + 1.2, middle + half - 1.2];
    let rail = block(along, [face + 0.95, face + 1.15]);
    f.extrude(&rail, 5.15, 5.3, CAP, CAP);
    for k in 0..14 {
        let u = middle - half + 1.4 + 0.97 * f64::from(k);
        let post = block([u - 0.09, u + 0.09], [face + 0.97, face + 1.13]);
        f.extrude(&post, 4.35, 5.2, CAP, CAP);
    }
    for u in [-6.2, -2.1, 2.1, 6.2] {
        let post = block(
            [middle + u - 0.35, middle + u + 0.35],
            [face + 0.3, face + 1.0],
        );
        kit.body.extrude(&post, 0.0, 4.0, SAND, SAND);
    }
}

/// The fronts along one side of a row, each its own color and height, over
/// shop windows and awnings.
fn lane(kit: &mut Kit, middle: f64, side: f64) {
    // Each front's wall, its height, and whether its top is a low gable.
    const FRONTS: [(Finish, f64, bool); 6] = [
        (SAND, 7.7, false),
        (PLUM, 8.7, true),
        (STONE, 7.5, false),
        (YELLOW, 8.9, false),
        (GRAY, 7.6, false),
        (SAND, 8.6, true),
    ];
    let facing = EAST + 90.0 - 90.0 * side;
    let wide = 8.7;
    for k in 0..11 {
        // The two sides of a row differ.
        let step = if side > 0.0 { k } else { k + 2 };
        let (wall, top, peaked) = FRONTS[step % FRONTS.len()];
        let v = 82.9 - wide * (k as f64 + 0.5);
        let out = if peaked { 0.9 } else { 0.5 };
        let edge = middle + side * HALF;
        let span = |by: f64, more: f64| {
            let (a, b) = (edge - side * 1.2, edge + side * by);
            block(
                [a.min(b), a.max(b)],
                [v - wide / 2.0 - more, v + wide / 2.0 + more],
            )
        };
        let b = &mut kit.body;
        b.extrude(&span(out, -0.02), 0.0, top, wall, DECK);
        b.extrude(&span(out + 0.4, 0.15), top - 0.3, top + 0.2, CAP, DECK);
        let on = |by: f64| {
            let [x, z] = at(edge + side * (out + by), v);
            [x, 0.0, z]
        };
        if peaked {
            let peak = [
                [-2.8, top + 0.15],
                [2.8, top + 0.15],
                [2.0, top + 0.85],
                [-2.0, top + 0.85],
            ];
            b.upright(&peak, on(-0.2), facing, 0.5, CAP);
        }
        let f = &mut kit.fine;
        let shop = [[-3.6, 0.2], [3.6, 0.2], [3.6, 3.3], [-3.6, 3.3]];
        f.pane(&shop, on(0.02), facing, SHOP);
        if step % 2 == 0 {
            let bow = arch(6.4, [4.5, 5.0], 1.1);
            f.pane(&bow, on(0.02), facing, CAP);
            f.pane(&arch(5.8, [4.5, 4.9], 0.85), on(0.04), facing, wall);
        } else {
            let color = if step % 4 == 1 { AWNING } else { RED_AWNING };
            let [x, z] = at(edge + side * (out + 0.6), v);
            let shade = rect([x, z], [1.3, 6.4], facing);
            f.slab(&shade, [3.3, 4.3], facing + 180.0, 0.12, color);
        }
        for end in [-1.0, 1.0] {
            let v = v + end * (wide / 2.0 - 0.4);
            let (a, b) = (edge + side * out, edge + side * (out + 0.3));
            let post = block([a.min(b), a.max(b)], [v - 0.4, v + 0.4]);
            f.extrude(&post, 0.0, 4.2, CAP, CAP);
        }
    }
}
