//! Little Saigon's corner building at Story Road and McLaughlin Avenue: two
//! stories of cream stucco with arches below and tall windows above, a
//! flat-topped tower under a deep flared cornice at each end, and towers
//! with tiled hipped roofs and finials either side of the way in, which
//! cuts the corner under a terrace.
//!
//! Sources: the outline is the county's (public data), squared to the
//! streets. The parts' plans and heights are measured from the USGS 3DEP
//! lidar survey of 2020 (public domain): the parapets at 9.6 m, the flared
//! cornices at 10.6, the tiled roofs from 11 to 12.7, their finials' foot
//! at 13.5, the terrace at 5.6 and the wing behind at 4.9. Colors, windows
//! and trim are by eye from photographs on Wikimedia Commons (2021). The
//! signs are made up.

use super::kit::{arch, dir, inset, rect, Finish, Kit, Room, Shapes};
use super::little_saigon::{at, block, DECK, EAST, SHOP, STREET};
use super::{Landmark, Replace};
use bevy::math::DVec2;

pub const CORNER: Landmark = Landmark {
    name: "Little Saigon, the corner building",
    at: (37.332780, -121.854280),
    replaces: &[Replace::Containing(37.332780, -121.854280)],
    bounds: [[-30.0, -1.5, -34.0], [28.0, 16.0, 30.0]],
    build,
};

const CREAM: Finish = Finish::Stucco(0xD8BC9E);
const TRIM: Finish = Finish::Paint(0xDDD2BE, 0.8, 0.0);
const TILE: Finish = Finish::Tile(0xA4523C);
const BRICK: Finish = Finish::Paint(0x8A4B3C, 0.8, 0.0);
const BROWN: Finish = Finish::Paint(0x5B463C, 0.8, 0.0);
const WHITE: Finish = Finish::Paint(0xEDE9DF, 0.8, 0.0);
const RED: Finish = Finish::Paint(0xA8292B, 0.7, 0.0);
const NAVY: Finish = Finish::Paint(0x2A3550, 0.7, 0.0);
const RAIL: Finish = Finish::Paint(0x6A4A3E, 0.6, 0.2);
const OFFICE: Finish = Finish::Glass {
    room: Room::Office,
    tint: 0x3A4450,
    floor: 4.9,
    ground: 4.9,
};
const FRAME: Finish = Finish::Ink {
    rgb: 0x1E2A44,
    under: 0x3A4450,
    rough: 0.6,
    metal: 0.0,
};

const WEST: f64 = STREET + 90.0;
/// The way the cut corner faces, between the two streets.
const CUT: f64 = EAST + 48.9;
/// The top of the walls, and of the course between the floors.
const TOP: f64 = 9.6;
const COURSE: f64 = 5.2;

/// Where a wall's part stands: a point `u`, `v` on it and the way it faces.
type Place = (f64, f64, f64);

fn on((u, v, facing): Place, along: f64, out: f64) -> [f64; 3] {
    let p = DVec2::from(at(u, v)) + dir(facing - 90.0) * along + dir(facing) * out;
    [p.x, 0.0, p.y]
}

fn panel(half: f64, from: f64, to: f64) -> [[f64; 2]; 4] {
    [[-half, from], [half, from], [half, to], [-half, to]]
}

fn build(kit: &mut Kit) {
    for (u, v, top) in [
        ([-12.3, 1.0], [1.9, 15.2], TOP),
        ([5.5, 18.8], [-18.4, 2.0], TOP),
        ([-14.2, 6.0], [-17.6, 2.1], 5.3),
    ] {
        walls(kit, &block(u, v), top);
    }
    corner(kit);
    for (u, v) in [(3.2, 11.4), (14.4, 3.4), (-10.2, 4.7), (8.0, -15.4)] {
        tiled_tower(kit, [u, v]);
    }
    for (u, v) in [(-15.45, 13.3), (17.6, -15.3)] {
        flat_tower(kit, [u, v]);
    }
    fronts(kit);
}

/// Walls that stop the car, with the course between the floors and a
/// coping.
fn walls(kit: &mut Kit, plan: &[[f64; 2]], top: f64) {
    let b = &mut kit.body;
    b.extrude(plan, 0.0, top, CREAM, DECK);
    b.extrude(&inset(plan, -0.14), top - 0.25, top + 0.05, TRIM, DECK);
    if top > COURSE + 1.0 {
        b.extrude(&inset(plan, -0.14), COURSE - 0.3, COURSE, TRIM, TRIM);
    }
    kit.solid(plan);
}

/// A tower under a flared cornice and a tiled hipped roof with a finial.
fn tiled_tower(kit: &mut Kit, [u, v]: [f64; 2]) {
    let c = at(u, v);
    let square = |size: f64| rect(c, [size, size], STREET);
    walls(kit, &square(6.1), 10.0);
    let b = &mut kit.body;
    for (size, from, to) in [(6.7, 9.9, 10.35), (7.4, 10.3, 10.7), (8.1, 10.65, 11.0)] {
        b.extrude(&square(size), from, to, TRIM, TRIM);
    }
    b.roof(c, [8.2, 8.2], STREET, [10.95, 12.75], true, [TILE, TRIM]);
    b.extrude(&square(0.85), 12.3, 13.25, TRIM, TRIM);
    b.extrude(&square(0.55), 13.2, 13.6, TRIM, TRIM);
    b.turned(c, &[[0.12, 13.5], [0.03, 15.4]], 6, STREET, TRIM);
}

/// A flat-topped tower under a deep cornice that flares out in steps.
fn flat_tower(kit: &mut Kit, [u, v]: [f64; 2]) {
    let c = at(u, v);
    let square = |size: f64| rect(c, [size, size], STREET);
    walls(kit, &square(6.4), 9.7);
    let b = &mut kit.body;
    for (size, from, to) in [(7.0, 9.5, 9.85), (7.8, 9.8, 10.2), (8.5, 10.15, 10.6)] {
        b.extrude(&square(size), from, to, TRIM, DECK);
    }
    b.extrude(&square(6.56), 0.0, 1.0, BRICK, BRICK);
}

/// The way in across the corner: a terrace over an arch, and the wall set
/// back behind it with three windows.
fn corner(kit: &mut Kit) {
    let plan = |corners: &[[f64; 2]]| -> Vec<[f64; 2]> {
        corners.iter().map(|&[u, v]| at(u, v)).collect()
    };
    let back = plan(&[[0.5, 1.8], [0.5, 9.5], [6.4, 9.5], [12.5, 4.2], [12.5, 1.8]]);
    walls(kit, &back, TOP);
    let terrace = plan(&[
        [6.0, 8.5],
        [6.0, 13.4],
        [8.9, 13.6],
        [14.2, 9.0],
        [14.2, 6.2],
        [11.0, 4.6],
    ]);
    walls(kit, &terrace, 5.1);
    // The terrace's cut front, a little proud and higher in the middle.
    let front = (11.55, 11.3, CUT);
    let f = &mut kit.fine;
    f.upright(&panel(2.5, 0.0, 5.6), on(front, 0.0, 0.05), CUT, 0.3, CREAM);
    doorway(f, front, 0.0, 2.9);
    sign(f, front, [0.0, 4.35, 3.4], "HOT POT", [RED, WHITE]);
    for y in [5.55, 6.15] {
        let [a, b] = [-3.4, 3.4].map(|x| {
            let [px, _, pz] = on(front, x, -0.15);
            [px, y, pz]
        });
        f.bar(a, b, 0.07, RAIL);
    }
    let wall = (9.45, 6.85, CUT);
    for (x, half) in [(-2.3, 0.7), (0.0, 1.15), (2.3, 0.7)] {
        window(f, wall, x, [half, 5.5, 7.6]);
    }
    sign(f, wall, [0.0, 8.1, 3.6], "SKIN CARE", [WHITE, RED]);
}

/// A tall window `half` m half as wide from `sill` to `top` m.
fn window(s: &mut Shapes, place: Place, x: f64, [half, sill, top]: [f64; 3]) {
    let facing = place.2;
    s.pane(&panel(half, sill, top), on(place, x, 0.03), facing, OFFICE);
    let rail = sill + (top - sill) * 0.68;
    let bars = [
        [[0.0, sill], [0.0, top]],
        [[-half, rail], [half, rail]],
        [[-half, sill], [-half, top]],
        [[half, sill], [half, top]],
    ];
    s.strokes(on(place, x, 0.05), facing, &bars, 0.08, FRAME);
}

/// An arched opening `wide` m wide with a broad pale surround.
fn doorway(s: &mut Shapes, place: Place, x: f64, wide: f64) {
    let (facing, half) = (place.2, wide / 2.0);
    let spring = 3.75 - half;
    let outer = arch(wide + 0.8, [0.0, spring], half + 0.4);
    s.upright(&outer, on(place, x, 0.12), facing, 0.2, TRIM);
    s.pane(
        &arch(wide, [0.0, spring], half),
        on(place, x, 0.24),
        facing,
        SHOP,
    );
    let top = spring + half;
    let bars = [
        [[-half, spring], [half, spring]],
        [[0.0, spring], [0.0, top]],
        [[-0.6, 0.0], [-0.6, spring]],
        [[0.6, 0.0], [0.6, spring]],
        [[0.0, spring], [-0.7 * half, spring + 0.7 * half]],
        [[0.0, spring], [0.7 * half, spring + 0.7 * half]],
    ];
    s.strokes(on(place, x, 0.26), facing, &bars, 0.09, FRAME);
}

/// A sign board `wide` m wide, its foot `y` m up.
fn sign(s: &mut Shapes, place: Place, [x, y, wide]: [f64; 3], text: &str, colors: [Finish; 2]) {
    let [px, _, pz] = on(place, x, 0.26);
    s.sign([px, y, pz], place.2, [wide, 0.75, 0.12], text, 0.42, colors);
}

/// An awning of brown and white stripes over a window at `x`.
fn striped(s: &mut Shapes, place: Place, x: f64) {
    let facing = place.2;
    for k in 0..5 {
        let color = if k % 2 == 0 { BROWN } else { WHITE };
        let along = x - 0.56 + 0.28 * f64::from(k);
        let [px, _, pz] = on(place, along, 0.6);
        let strip = rect([px, pz], [1.2, 0.28], facing);
        s.slab(&strip, [7.5, 8.5], facing + 180.0, 0.08, color);
    }
}

/// The windows, arches and signs along both streets.
fn fronts(kit: &mut Kit) {
    let f = &mut kit.fine;
    // The flat tower at the west end, on both its outer faces.
    for place in [(-15.45, 16.5, STREET), (-18.65, 13.3, WEST)] {
        for x in [-0.95, 0.95] {
            window(f, place, x, [0.55, 5.6, 8.0]);
            striped(f, place, x);
        }
        doorway(f, place, 0.0, 3.9);
        sign(f, place, [0.0, 4.35, 3.6], "ORCHIDS", [RED, WHITE]);
    }
    let front = (-6.0, 15.2, STREET);
    for k in 0..5 {
        window(f, front, 2.1 * (f64::from(k) - 2.0), [0.55, 5.7, 8.1]);
    }
    for x in [-3.0, 0.0, 3.0] {
        doorway(f, front, x, 2.0);
    }
    sign(f, front, [0.0, 4.35, 2.8], "TRAVEL", [WHITE, NAVY]);
    let text = on(front, 0.0, 0.03);
    f.weighted_letters(
        [text[0], 8.45, text[2]],
        STREET,
        "LITTLE SAIGON",
        0.5,
        0.16,
        NAVY,
    );
    // The tiled towers' street faces.
    for (place, word) in [
        ((3.2, 14.45, STREET), "LAW OFFICE"),
        ((14.4, 6.45, STREET), "DENTIST"),
        ((17.45, 3.4, EAST), "IMPLANTS"),
    ] {
        for x in [-0.85, 0.85] {
            window(f, place, x, [0.5, 5.7, 8.1]);
        }
        doorway(f, place, 0.0, 2.6);
        let text = on(place, 0.0, 0.03);
        f.weighted_letters([text[0], 8.75, text[2]], place.2, word, 0.45, 0.16, NAVY);
    }
    // The front to McLaughlin Avenue.
    let side = (18.8, -5.8, EAST);
    for k in 0..5 {
        window(f, side, 2.1 * (f64::from(k) - 2.0), [0.55, 5.7, 8.1]);
    }
    for x in [-3.6, 0.0, 3.6] {
        doorway(f, side, x, 2.4);
    }
    sign(f, side, [0.0, 4.35, 3.2], "TUTORING", [WHITE, RED]);
    let end = (20.8, -15.3, EAST);
    for x in [-0.95, 0.95] {
        window(f, end, x, [0.55, 5.6, 8.0]);
    }
    doorway(f, end, 0.0, 3.4);
}
