//! The Oakridge shopping center between Blossom Hill Road and the freeway:
//! a low mall with a department store on three sides and a parking deck at
//! each end. Over the middle of its south front stands the cinemas' cream
//! box, tall and blank, its corners capped in red, with a teal glass
//! entrance under a dark canopy, a tall narrow sign, and six copper-brown
//! drums along the shops at its foot.
//!
//! Sources: the outline is OpenStreetMap's way 28435234 (© OpenStreetMap
//! contributors, ODbL), squared to the road. The parts' plans and heights
//! are measured from the USGS 3DEP lidar survey of 2020 (public domain):
//! the mall's roof at 6.4 m, the stores at 11.7 to 12.5, the decks at 13.5
//! and 14.2, the cinemas' at 16.6 behind walls to 18.6 and at 19.1, the
//! drums at 12 and the sign at 20.7. Colors and parts of the south front
//! are by eye from photographs on Wikimedia Commons (2016); the other
//! sides, of which none was found, are plain. The shops' signs are made up.

use super::kit::{arch, circle, dir, inset, rect, Finish, Kit, Room};
use super::{Landmark, Replace};
use crate::world::buildings::Kind;
use bevy::math::DVec2;

pub const OAKRIDGE: Landmark = Landmark {
    name: "Oakridge",
    // In the mall, 60 m north of the middle `u` and `v` are measured from:
    // the map keeps the outline in this tile.
    at: (37.252339, -121.863124),
    replaces: &[
        Replace::Containing(37.251800, -121.863100),
        Replace::Containing(37.251352, -121.864959),
    ],
    bounds: [[-262.0, -1.5, -192.0], [312.0, 22.0, 156.0]],
    build,
};

/// The cinemas' cream panels and the grayer ones below them.
const CREAM: Finish = Finish::Panels {
    rgb: 0xD9C8A2,
    size: [4.2, 1.5],
    joint: 0.03,
    tone: 0.2,
};
const STUCCO: Finish = Finish::Stucco(0xD5C6A6);
const GREIGE: Finish = Finish::Stucco(0xB4AD9C);
const PLAQUE: Finish = Finish::Paint(0xB3A680, 0.9, 0.0);
const RED: Finish = Finish::Paint(0x93302D, 0.6, 0.0);
const RED_WALL: Finish = Finish::Stucco(0xA23A2E);
const TERRACOTTA: Finish = Finish::Stucco(0xC47A48);
const COPPER: Finish = Finish::Paint(0x6B3E2D, 0.5, 0.3);
const COPPER_DARK: Finish = Finish::Paint(0x452A22, 0.5, 0.3);
const STEEL: Finish = Finish::Paint(0x3D4744, 0.5, 0.4);
const LOUVERS: Finish = Finish::Slats(0xAEB3AC, 0.6, 0.2);
const CHARCOAL: Finish = Finish::Paint(0x2F2D2D, 0.7, 0.0);
const OLIVE: Finish = Finish::Paint(0x5E6350, 0.7, 0.0);
const WHITE: Finish = Finish::Paint(0xE9E5DA, 0.6, 0.0);
const SIGN_RED: Finish = Finish::Paint(0xC5262B, 0.5, 0.0);
const DECK: Finish = Finish::Deck(2);
const TEAL_GLASS: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: 0x1F6F69,
    floor: 5.5,
    ground: 5.5,
};
const SHOP: Finish = Finish::Glass {
    room: Room::Shop,
    tint: 0x4A555C,
    floor: 4.5,
    ground: 4.5,
};
const BAR: Finish = Finish::Ink {
    rgb: 0x2B3230,
    under: 0x2F5F5B,
    rough: 0.6,
    metal: 0.2,
};
const PARKING: Finish = Finish::Windows {
    kind: Kind::Garage,
    look: 2,
    floor: 3.3,
    ground: 3.6,
};

/// The bearing the front faces, toward Blossom Hill Road; `u` runs along
/// it to the east and `v` toward the road.
const SOUTH: f64 = 178.0;
const EAST: f64 = SOUTH - 90.0;

fn at(u: f64, v: f64) -> [f64; 2] {
    let p = dir(EAST) * u + dir(SOUTH) * (v + 60.0);
    [p.x, p.y]
}

fn block(u: [f64; 2], v: [f64; 2]) -> Vec<[f64; 2]> {
    let middle = at((u[0] + u[1]) / 2.0, (v[0] + v[1]) / 2.0);
    rect(middle, [(v[1] - v[0]).abs(), (u[1] - u[0]).abs()], SOUTH)
}

fn plan(corners: &[[f64; 2]]) -> Vec<[f64; 2]> {
    corners.iter().map(|&[u, v]| at(u, v)).collect()
}

/// A point on a south front on the line `v`, `out` m before it.
fn on(u: f64, v: f64, out: f64) -> [f64; 3] {
    let [x, z] = at(u, v + out);
    [x, 0.0, z]
}

fn panel(half: f64, from: f64, to: f64) -> [[f64; 2]; 4] {
    [[-half, from], [half, from], [half, to], [-half, to]]
}

/// Walls that stop the car, under a coping `trim`.
fn hall(kit: &mut Kit, outline: &[[f64; 2]], top: f64, walls: Finish, trim: Finish) {
    let b = &mut kit.body;
    b.extrude(outline, 0.0, top, walls, DECK);
    b.extrude(&inset(outline, -0.2), top - 0.45, top + 0.05, trim, DECK);
    kit.solid(outline);
}

fn build(kit: &mut Kit) {
    masses(kit);
    cinemas(kit);
    entrance(kit);
    shops(kit);
    for [u, v] in [
        [-81.3, 71.6],
        [-63.9, 69.1],
        [-31.5, 68.5],
        [42.6, 73.0],
        [100.9, 75.6],
        [143.4, 64.1],
    ] {
        drum(kit, at(u, v));
    }
    west_store(kit);
}

/// The low mall, the three big stores and the two parking decks.
fn masses(kit: &mut Kit) {
    let mall = plan(&[
        [-182.0, -134.0],
        [-36.2, -126.4],
        [-36.2, -100.0],
        [48.0, -98.8],
        [186.0, -94.0],
        [186.0, 52.5],
        [103.1, 58.5],
        [103.1, 72.0],
        [2.0, 73.0],
        [-6.0, 68.0],
        [-103.0, 71.5],
        [-103.0, 30.0],
        [-182.0, 30.0],
    ]);
    hall(kit, &mall, 6.5, GREIGE, STUCCO);
    for (corners, top) in [
        // West, north and east.
        ([[-241.5, -137.0], [-161.5, -31.0]], 12.1),
        ([[-34.0, -237.0], [35.2, -99.0]], 11.9),
        ([[176.0, -93.6], [272.5, 2.0]], 12.7),
        ([[34.0, -190.4], [47.0, -99.0]], 11.0),
        ([[212.0, -92.0], [274.5, -78.0]], 15.4),
    ] {
        let [[u0, v0], [u1, v1]] = corners;
        hall(kit, &block([u0, u1], [v0, v1]), top, STUCCO, WHITE);
    }
    for (u, v, top) in [
        ([-245.8, -122.0], [-29.5, 36.2], 14.2),
        ([184.0, 250.0], [3.0, 54.0], 13.6),
        ([249.9, 297.5], [9.0, 65.0], 13.6),
        // The ramp up to the west one.
        ([-182.9, -166.0], [36.0, 53.5], 11.0),
        ([-166.0, -149.2], [36.0, 53.8], 6.2),
    ] {
        let deck = block(u, v);
        let b = &mut kit.body;
        b.extrude(&deck, 0.0, top + 0.8, PARKING, DECK);
        kit.solid(&deck);
    }
    // The decks' stair towers.
    for (u, v) in [
        ([-130.0, -123.6], [28.6, 37.0]),
        ([185.0, 191.5], [47.0, 54.8]),
    ] {
        hall(kit, &block(u, v), 17.6, TERRACOTTA, WHITE);
    }
}

/// The cinemas: a blank cream box that steps in and out along its front,
/// its forward corners capped in red, and the higher roof behind.
fn cinemas(kit: &mut Kit) {
    let b = &mut kit.body;
    b.extrude(&block([2.0, 115.5], [-7.5, 55.0]), 6.0, 17.3, CREAM, DECK);
    b.extrude(&block([24.5, 95.0], [-5.0, 33.0]), 16.0, 20.3, CREAM, DECK);
    for (u, v, top) in [
        ([2.0, 20.5], 60.3, 17.6),
        ([20.0, 34.6], 67.4, 18.2),
        ([34.5, 46.0], 64.4, 17.6),
        ([55.5, 81.5], 65.8, 17.6),
        ([81.0, 96.6], 69.8, 18.2),
        ([96.5, 115.5], 64.6, 17.6),
    ] {
        let part = block(u, [50.0, v]);
        let b = &mut kit.body;
        b.extrude(&part, 0.0, 6.9, GREIGE, GREIGE);
        b.extrude(&block(u, [50.0, v - 0.12]), 6.8, top, CREAM, DECK);
        kit.solid(&part);
        let b = &mut kit.body;
        // A thin shadow line where the two materials meet.
        b.extrude(&block(u, [v - 0.4, v + 0.1]), 6.75, 6.95, PLAQUE, PLAQUE);
    }
    // The caps: a narrow bay a little higher than the wall under a slab.
    for (u, v, wide) in [
        (5.6, 60.3, 7.6),
        (28.6, 67.4, 9.0),
        (88.0, 69.8, 9.0),
        (110.6, 64.6, 7.6),
    ] {
        let half = wide / 2.0;
        let bay = block([u - half, u + half], [v - 7.0, v + 0.35]);
        capped_bay(kit, &bay);
        for side in [-1.0, 1.0] {
            let edge = u + side * (half - 0.5);
            let strip = block([edge - 0.5, edge + 0.5], [v - 0.2, v + 0.5]);
            kit.body.extrude(&strip, 13.6, 18.7, LOUVERS, LOUVERS);
        }
    }
    let f = &mut kit.fine;
    for (u, v) in [
        (5.6, 60.65),
        (15.5, 60.2),
        (28.6, 67.75),
        (40.0, 64.3),
        (61.0, 65.7),
        (73.5, 65.7),
        (88.0, 70.15),
        (102.0, 64.5),
        (110.6, 64.95),
    ] {
        f.pane(&panel(0.95, 13.6, 15.5), on(u, v, 0.03), SOUTH, PLAQUE);
    }
    let [x, _, z] = on(15.0, 60.2, 0.04);
    f.weighted_letters([x, 10.6, z], SOUTH, "CINEMAS", 1.5, 0.17, SIGN_RED);
    let west = at(1.96, 42.0);
    let foot = [west[0], 10.6, west[1]];
    f.weighted_letters(foot, EAST + 180.0, "CINEMAS", 1.7, 0.17, SIGN_RED);
}

/// One of the cinemas' raised corner bays under its red slab.
fn capped_bay(kit: &mut Kit, bay: &[[f64; 2]]) {
    let b = &mut kit.body;
    b.extrude(bay, 6.9, 18.75, CREAM, DECK);
    b.extrude(&inset(bay, -0.7), 18.7, 19.1, RED, RED);
}

/// The way in: a frame of cream round a wall of teal glass, the center's
/// name in red under a dark steel canopy, and the tall sign beside it.
fn entrance(kit: &mut Kit) {
    let (middle, face) = (50.8, 68.4);
    let tower = block([45.8, 55.8], [50.0, face]);
    hall(kit, &tower, 18.3, CREAM, CREAM);
    let b = &mut kit.body;
    b.extrude(
        &block([44.6, 57.0], [58.0, face + 2.2]),
        18.6,
        19.0,
        STEEL,
        STEEL,
    );
    for u in [46.6, 55.0] {
        let [x, _, z] = on(u, face, 1.8);
        let [a, _, c] = on(u, face, 0.0);
        b.bar([a, 15.8, c], [x, 18.65, z], 0.25, STEEL);
    }
    let f = &mut kit.fine;
    f.pane(
        &panel(3.9, 0.2, 14.2),
        on(middle, face, 0.05),
        SOUTH,
        TEAL_GLASS,
    );
    let mut bars: Vec<[[f64; 2]; 2]> = (0..7)
        .map(|k| -3.9 + 1.3 * f64::from(k))
        .map(|x| [[x, 0.2], [x, 14.2]])
        .collect();
    bars.extend([3.4, 5.6, 7.8, 10.0, 12.2, 14.2].map(|y| [[-3.9, y], [3.9, y]]));
    f.strokes(on(middle, face, 0.07), SOUTH, &bars, 0.12, BAR);
    let [x, _, z] = on(middle, face, 0.06);
    kit.signature
        .weighted_letters([x, 15.6, z], SOUTH, "OAKRIDGE", 1.45, 0.18, SIGN_RED);
    // The doors in the low front before it, under a canopy.
    let line = 72.6;
    let f = &mut kit.fine;
    f.pane(
        &panel(5.4, 0.1, 4.2),
        on(middle, line, 0.05),
        SOUTH,
        TEAL_GLASS,
    );
    let mut bars: Vec<[[f64; 2]; 2]> = (0..9)
        .map(|k| -5.4 + 1.35 * f64::from(k))
        .map(|x| [[x, 0.1], [x, 4.2]])
        .collect();
    bars.push([[-5.4, 2.7], [5.4, 2.7]]);
    f.strokes(on(middle, line, 0.07), SOUTH, &bars, 0.11, BAR);
    let cover = block([middle - 6.0, middle + 6.0], [line - 0.1, line + 2.4]);
    f.extrude(&cover, 4.4, 4.7, STEEL, STEEL);
    f.door_drawn(on(middle, line, 0.05), SOUTH, 5.0);

    // The sign, edge on to the road: two white faces on a cream post.
    let sign = block([61.9, 63.5], [71.4, 78.6]);
    let s = &mut kit.signature;
    s.extrude(&block([62.2, 63.2], [73.4, 76.6]), 0.0, 9.2, STUCCO, STUCCO);
    s.extrude(&sign, 9.0, 20.5, WHITE, WHITE);
    s.extrude(&inset(&sign, -0.12), 14.2, 14.6, STEEL, STEEL);
    kit.solid(&block([62.0, 63.4], [73.2, 76.8]));
    for (u, facing) in [(63.53, EAST), (61.87, EAST + 180.0)] {
        let [x, z] = at(u, 75.0);
        let s = &mut kit.signature;
        s.weighted_letters([x, 17.6, z], facing, "OAKRIDGE", 1.05, 0.18, SIGN_RED);
        for (k, line) in ["CINEMAS", "DINING", "SHOPS"].into_iter().enumerate() {
            let y = 12.4 - 1.4 * k as f64;
            kit.fine
                .weighted_letters([x, y, z], facing, line, 0.8, 0.16, STEEL);
        }
    }
}

/// A copper-brown drum in rings under a dark rim with lamps.
fn drum(kit: &mut Kit, c: [f64; 2]) {
    let round = |radius: f64| circle(c, radius, 12);
    let b = &mut kit.body;
    b.extrude(&round(3.4), 0.0, 12.0, COPPER, COPPER_DARK);
    b.extrude(&round(3.65), 11.7, 12.1, COPPER_DARK, COPPER_DARK);
    kit.solid(&round(3.4));
    let f = &mut kit.fine;
    for y in [3.4, 6.2, 9.0] {
        f.extrude(&round(3.48), y, y + 0.18, COPPER_DARK, COPPER_DARK);
    }
    for turn in [-50.0, 0.0, 50.0] {
        let p = DVec2::from(c) + dir(SOUTH + turn) * 3.95;
        let lamp = rect(p.to_array(), [0.9, 0.4], SOUTH + turn);
        f.extrude(&lamp, 12.0, 12.2, STEEL, STEEL);
    }
}

/// A shopfront: its span, the line it stands on, its height, wall and sign.
type Shop = ([f64; 2], f64, f64, Finish, &'static str);

/// The row of shops along the front, each its own box and color.
const SHOPS: [Shop; 11] = [
    ([-100.0, -86.0], 73.0, 7.4, STUCCO, "KITCHEN"),
    ([-59.0, -47.5], 70.6, 7.9, RED_WALL, "GRILL"),
    ([-47.5, -36.0], 69.6, 6.9, RED_WALL, "PASTA"),
    ([-27.0, -8.0], 70.2, 7.4, RED_WALL, "DINER"),
    ([-3.2, 2.6], 72.8, 10.2, LOUVERS, ""),
    ([3.0, 17.0], 74.6, 7.0, STUCCO, "NOODLES"),
    ([17.6, 34.6], 76.4, 8.4, CHARCOAL, "RAMEN"),
    ([64.6, 72.6], 76.0, 9.9, LOUVERS, ""),
    ([72.6, 96.0], 77.0, 7.2, STUCCO, "PIZZA"),
    ([105.5, 118.0], 72.6, 7.8, TERRACOTTA, "CAFE"),
    ([118.0, 123.5], 69.2, 10.2, LOUVERS, ""),
];

fn shops(kit: &mut Kit) {
    for (u, face, top, wall, text) in SHOPS {
        let front = block(u, [55.0, face]);
        hall(
            kit,
            &front,
            top,
            wall,
            if text.is_empty() { STEEL } else { WHITE },
        );
        let (middle, half) = ((u[0] + u[1]) / 2.0, (u[1] - u[0]) / 2.0);
        let f = &mut kit.fine;
        if text.is_empty() {
            // A louvered bay beside a drum, with a glass slot up it.
            f.pane(
                &panel(half - 1.4, 0.2, top - 2.0),
                on(middle, face, 0.03),
                SOUTH,
                SHOP,
            );
            continue;
        }
        let glass = panel(half - 0.8, 0.3, 3.7);
        f.pane(&glass, on(middle, face, 0.03), SOUTH, SHOP);
        let count = (half / 2.0) as i32;
        let mut bars: Vec<[[f64; 2]; 2]> = (-count..=count)
            .map(|k| f64::from(k) * (half - 0.8) / f64::from(count))
            .map(|x| [[x, 0.3], [x, 3.7]])
            .collect();
        bars.push([[0.8 - half, 2.8], [half - 0.8, 2.8]]);
        f.strokes(on(middle, face, 0.05), SOUTH, &bars, 0.09, BAR);
        let cover = block(
            [middle - half + 0.6, middle + half - 0.6],
            [face, face + 1.7],
        );
        f.extrude(&cover, 3.85, 4.05, STEEL, STEEL);
        if wall == RED_WALL || wall == TERRACOTTA {
            // A bowed gable over the middle of the red fronts.
            let bow = arch(6.5, [top - 0.2, top + 0.1], 1.3);
            f.upright(&bow, on(middle, face, 0.05), SOUTH, 0.4, STUCCO);
        }
        let ink = if wall == STUCCO { SIGN_RED } else { WHITE };
        let [x, _, z] = on(middle, face, 0.05);
        f.weighted_letters([x, 4.95, z], SOUTH, text, 0.95, 0.17, ink);
    }
}

/// The cream store at the front's west end: a brown-barred window two
/// stories high over its way in, two more beside it, and olive copings.
fn west_store(kit: &mut Kit) {
    for (u, v) in [
        ([-130.0, -102.0], [22.5, 73.0]),
        ([-121.0, -80.0], [22.5, 37.0]),
    ] {
        hall(kit, &block(u, v), 11.7, STUCCO, OLIVE);
    }
    let face = 73.0;
    let b = &mut kit.body;
    let bay = block([-125.5, -112.5], [60.0, face + 0.9]);
    b.extrude(&bay, 0.0, 12.6, STUCCO, DECK);
    b.extrude(&inset(&bay, -0.5), 12.5, 12.9, OLIVE, OLIVE);
    let f = &mut kit.fine;
    let line = |u: f64, out: f64| on(u, face + 0.9, out);
    f.pane(&panel(5.0, 0.2, 9.0), line(-119.0, 0.03), SOUTH, SHOP);
    let mut bars: Vec<[[f64; 2]; 2]> = (0..9)
        .map(|k| -5.0 + 1.25 * f64::from(k))
        .map(|x| [[x, 0.2], [x, 9.0]])
        .collect();
    bars.extend([3.0, 4.6, 6.8, 9.0].map(|y| [[-5.0, y], [5.0, y]]));
    f.strokes(line(-119.0, 0.05), SOUTH, &bars, 0.16, BAR);
    let [x, _, z] = line(-119.0, 0.05);
    f.weighted_letters([x, 10.1, z], SOUTH, "HOME", 1.3, 0.17, OLIVE);
    for u in [-109.6, -104.8] {
        f.pane(&panel(1.8, 5.2, 8.4), on(u, face, 0.03), SOUTH, SHOP);
        let bars = [[[0.0, 5.2], [0.0, 8.4]], [[-1.8, 6.8], [1.8, 6.8]]];
        f.strokes(on(u, face, 0.05), SOUTH, &bars, 0.14, BAR);
    }
}
