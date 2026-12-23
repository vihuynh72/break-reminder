//! Riverpark Towers (1987), the twin office towers between Park Avenue and
//! West San Carlos Street where Highway 87 crosses the Guadalupe River: 16
//! floors of rose granite each, square with a notch cut from every corner,
//! and every side folded into five shallow bays whose windows bend round
//! the folds. Between them stand their parking garage and a clock tower
//! under a blue cross-gabled roof with a mast.
//!
//! Sources: the outlines and heights are OpenStreetMap's (© OpenStreetMap
//! contributors, ODbL): ways 39244225 and 205870156 (the towers), relation
//! 12938321 and way 963262112 (the south tower's roof at 63.4 m and its
//! plant at 67.9 m; the north tower, which has no height there, takes the
//! same), 963262113 to 963262117 (the garage, 19.9 m, and its stairs),
//! 762136626 (the clock tower, 36.2 m) and 762136628 (the link, 8.8 m).
//! The towers' plan is way 39244225 made regular, to a quarter of a meter.
//! The windows, the clock and the colors are by eye from photographs in the
//! owners' leasing brochures, for shape and color only.

use super::kit::{band, dir, inset, rect, Finish, Kit, Room, Shapes};
use super::{Landmark, Replace};
use crate::world::buildings::Kind;
use bevy::math::DVec2;

/// The map draws both towers and the garage as one unnamed building, so
/// both landmarks stand in for it.
const MAP_BUILDING: Replace = Replace::Containing(37.32874, -121.89423);

pub const RIVERPARK_TOWERS: Landmark = Landmark {
    name: "Riverpark Towers",
    // The garage, between the towers.
    at: (37.3288, -121.8942),
    replaces: &[MAP_BUILDING],
    bounds: [[-50.0, -1.5, -48.0], [82.0, 68.5, 58.0]],
    build: south,
};

pub const NORTH_TOWER: Landmark = Landmark {
    name: "Riverpark Towers, north tower",
    at: (37.3292, -121.8946),
    replaces: &[MAP_BUILDING],
    bounds: [[-34.0, -1.5, -28.0], [22.0, 68.5, 28.0]],
    build: north,
};

/// Rose granite, in panels.
const STONE: Finish = Finish::Panels {
    rgb: 0xC2AFA8,
    size: [1.5, 1.25],
    joint: 0.05,
    tone: 0.3,
};
/// The same in courses with dark joints, on the clock tower.
const COURSES: Finish = Finish::Panels {
    rgb: 0xC2AFA8,
    size: [40.0, 3.7],
    joint: 0.3,
    tone: 0.6,
};
/// The towers' blue-green glass, onto offices.
const GLASS: Finish = Finish::Glass {
    room: Room::Office,
    tint: 0x1F3A42,
    floor: FLOOR as f32,
    ground: GROUND as f32,
};
const LOBBY: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: 0x24353A,
    floor: FLOOR as f32,
    ground: GROUND as f32,
};
/// The glass up the garage's stairs and the clock tower.
const STAIR: Finish = Finish::Glass {
    room: Room::Stair,
    tint: 0x1E4A44,
    floor: 2.7,
    ground: 4.0,
};
/// The garage's open floors.
const GARAGE: Finish = Finish::Windows {
    kind: Kind::Garage,
    look: 3,
    floor: 2.65,
    ground: 4.0,
};
const PALE: Finish = Finish::Paint(0xD6CEC6, 0.8, 0.0);
/// The clocks' faces, the granite's color.
const DIAL_FACE: Finish = Finish::Paint(0xCDB9B3, 0.7, 0.0);
/// The clock tower's roof.
const BLUE: Finish = Finish::Paint(0x6F8FA6, 0.45, 0.4);
/// The awnings over the shops under the garage.
const AWNING: Finish = Finish::Paint(0x1F4A3E, 0.8, 0.0);
const SHOPS: Finish = Finish::Glass {
    room: Room::Shop,
    tint: 0x2C4A48,
    floor: 4.0,
    ground: 4.0,
};
const DARK: Finish = Finish::Paint(0x33363B, 0.5, 0.2);
const ROOF: Finish = Finish::Deck(1);

/// The bearing of the street grid, along Park Avenue.
const GRID: f64 = 59.3;

/// The lobby's height, the office floors above it, how deep the granite is
/// under each floor's windows, and the blank parapet's top.
const GROUND: f64 = 6.1;
const FLOORS: u32 = 14;
const FLOOR: f64 = 3.73;
const BAND: f64 = 1.45;
const TOP: f64 = 63.35;
/// How far the glass stands back from the granite.
const RECESS: f64 = 0.25;

/// A tower's side from its middle, `[u, v]` along the grid and across it:
/// five folds between two corners, then the notch before the next side.
const SIDE: [[f64; 2]; 12] = [
    [-16.7, -20.5],
    [-12.15, -23.25],
    [-9.1, -21.4],
    [-6.05, -23.25],
    [-3.05, -21.4],
    [0.0, -23.25],
    [3.05, -21.4],
    [6.05, -23.25],
    [9.1, -21.4],
    [12.15, -23.25],
    [16.7, -20.5],
    [15.7, -15.7],
];

/// The plant on a tower's roof.
const PLANT: [[f64; 2]; 8] = [
    [-7.8, -12.7],
    [7.8, -12.7],
    [7.8, -4.9],
    [14.8, -4.9],
    [14.8, 11.2],
    [-4.7, 12.2],
    [-4.7, -0.6],
    [-7.8, -0.6],
];

/// The garage, `[u, v]` from its middle, less the stairs at its corners.
const DECKS: [[f64; 2]; 12] = [
    [-25.2, -35.4],
    [18.1, -35.4],
    [18.1, -29.7],
    [23.8, -29.7],
    [23.8, 32.8],
    [18.1, 32.8],
    [18.1, 38.5],
    [-25.2, 38.5],
    [-25.2, 32.8],
    [-30.9, 32.8],
    [-30.9, -29.7],
    [-25.2, -29.7],
];
/// Its stairs: the outer corner of each, and its top.
const STAIRS: [([f64; 2], f64); 4] = [
    ([-30.9, -35.4], 24.7),
    ([23.8, -35.4], 24.7),
    ([23.8, 38.5], 25.4),
    ([-30.9, 38.5], 25.2),
];
/// The two-storey link from the garage to the south tower's lobby.
const LINK: [[f64; 2]; 8] = [
    [23.8, -20.8],
    [34.3, -20.8],
    [34.3, -22.6],
    [41.1, -22.6],
    [41.1, -6.2],
    [35.6, 1.5],
    [33.0, 23.0],
    [23.8, 23.0],
];
/// The clock tower's middle and its side.
const CLOCK: [f64; 2] = [29.15, -25.9];
const CLOCK_SIDE: f64 = 10.2;

/// The middle of the garage, and of each tower, from its landmark's point.
const GARAGE_MIDDLE: [f64; 2] = [-2.8, 6.8];
const SOUTH_MIDDLE: [f64; 2] = [53.6, -6.8];
const NORTH_MIDDLE: [f64; 2] = [-5.8, 0.1];

/// The point `[u, v]` along and across the grid from `middle`.
fn at(middle: [f64; 2], [u, v]: [f64; 2]) -> [f64; 2] {
    (DVec2::from(middle) + dir(GRID) * u + dir(GRID + 90.0) * v).to_array()
}

fn plan(middle: [f64; 2], points: &[[f64; 2]]) -> Vec<[f64; 2]> {
    points.iter().map(|&p| at(middle, p)).collect()
}

fn south(kit: &mut Kit) {
    tower(kit, SOUTH_MIDDLE);
    garage(kit);
    clock_tower(kit);
}

fn north(kit: &mut Kit) {
    tower(kit, NORTH_MIDDLE);
}

/// A tower about `middle`: the lobby set back between piers, fourteen
/// ribbons of folded windows, and the plant behind the blank parapet.
fn tower(kit: &mut Kit, middle: [f64; 2]) {
    let mut outline = Vec::new();
    for turn in 0..4 {
        for [u, v] in SIDE {
            let p = (0..turn).fold([u, v], |[u, v], _| [-v, u]);
            outline.push(at(middle, p));
        }
    }
    kit.solid(&outline);
    let b = &mut kit.body;
    b.extrude(&inset(&outline, 1.5), 0.0, GROUND + 0.1, LOBBY, ROOF);
    let last = GROUND + f64::from(FLOORS) * FLOOR;
    // From inside the first band, not level with its underside.
    b.extrude(
        &inset(&outline, RECESS),
        GROUND + 0.2,
        last + 0.1,
        GLASS,
        ROOF,
    );
    for k in 0..FLOORS {
        let y = GROUND + f64::from(k) * FLOOR;
        b.extrude(&outline, y, y + BAND, STONE, ROOF);
    }
    b.extrude(&outline, last, TOP, STONE, ROOF);
    b.extrude(&plan(middle, &PLANT), TOP, 67.9, STONE, ROOF);
    piers(b, &outline, last);
}

/// The granite between a tower's windows, from the ground to `top`: a pier
/// in each valley between the folds, and one round each corner.
fn piers(b: &mut Shapes, outline: &[[f64; 2]], top: f64) {
    // A little behind the bands, which cross them.
    let face = inset(outline, 0.03);
    let back = inset(outline, 0.6);
    let n = face.len();
    for k in 0..n {
        // How far the pier reaches either way from its corner.
        let [before, after] = match k % SIDE.len() {
            0 => [0.5, 2.0],
            10 => [2.0, 0.5],
            2 | 4 | 6 | 8 => [0.45, 0.45],
            _ => continue,
        };
        let p = DVec2::from(face[k]);
        let toward = |j: usize| (DVec2::from(face[j]) - p).normalize();
        let a = toward((k + n - 1) % n) * before;
        let c = toward((k + 1) % n) * after;
        let q = DVec2::from(back[k]);
        let pier = [p + a, p, p + c, q + c, q, q + a].map(|p| p.to_array());
        b.extrude(&pier, 0.0, top, STONE, STONE);
    }
}

/// The garage: seven open floors, a stair with a strip of glass across
/// each corner, and the link to the south tower.
fn garage(kit: &mut Kit) {
    let place = |points: &[[f64; 2]]| plan(GARAGE_MIDDLE, points);
    let decks = place(&DECKS);
    kit.solid(&decks);
    kit.body.extrude(&decks, 0.0, 19.9, GARAGE, ROOF);
    for ([cu, cv], top) in STAIRS {
        // From the outer corner inward.
        let p = |a: f64, c: f64| [cu - cu.signum() * a, cv - cv.signum() * c];
        let stair = place(&[
            p(0.0, 3.2),
            p(3.2, 0.0),
            p(5.7, 0.0),
            p(5.7, 5.7),
            p(0.0, 5.7),
        ]);
        kit.solid(&stair);
        kit.body.extrude(&stair, 0.0, top, PALE, ROOF);
        let strip = band(&place(&[p(0.6, 2.6), p(2.6, 0.6)]), 0.4);
        kit.body.extrude(&strip, 3.0, top - 2.0, STAIR, PALE);
    }
    // Shops along West San Carlos Street.
    let shops = place(&[[-24.8, 38.4], [17.7, 38.4], [17.7, 38.7], [-24.8, 38.7]]);
    kit.body.extrude(&shops, 0.0, 3.4, SHOPS, PALE);
    for k in 0..6 {
        let u = -23.0 + 6.7 * f64::from(k);
        let awning = place(&[[u, 38.6], [u + 5.4, 38.6], [u + 5.4, 40.0], [u, 40.0]]);
        kit.fine.slab(&awning, [2.7, 3.6], GRID - 90.0, 0.1, AWNING);
    }
    let link = place(&LINK);
    kit.solid(&link);
    kit.body.extrude(&inset(&link, 0.4), 0.0, 7.4, LOBBY, ROOF);
    kit.body.extrude(&link, 7.4, 8.8, STONE, ROOF);
}

/// The clock tower on the river side: courses of granite, a strip of glass
/// up each side under a clock, crossed gables and a mast.
fn clock_tower(kit: &mut Kit) {
    const EAVE: f64 = 32.9;
    const RIDGE: f64 = 36.2;
    const DIAL: f64 = 29.4;
    let middle = at(GARAGE_MIDDLE, CLOCK);
    let walls = rect(middle, [CLOCK_SIDE; 2], GRID);
    kit.solid(&walls);
    let b = &mut kit.body;
    b.extrude(&walls, 0.0, EAVE + 0.05, COURSES, ROOF);
    for turn in [0.0, 90.0] {
        let size = [CLOCK_SIDE + 0.6; 2];
        b.roof(
            middle,
            size,
            GRID + turn,
            [EAVE, RIDGE],
            false,
            [BLUE, DARK],
        );
    }
    let [x, z] = middle;
    b.bar([x, RIDGE - 0.5, z], [x, RIDGE + 6.7, z], 0.25, DARK);
    for turn in 0..4 {
        let facing = GRID + 90.0 * f64::from(turn);
        // A point on this side's wall, `out` m in front of it.
        let on = |y: f64, out: f64| {
            let p = DVec2::from(middle) + dir(facing) * (CLOCK_SIDE / 2.0 + out);
            [p.x, y, p.y]
        };
        let [px, _, pz] = on(0.0, 0.0);
        let strip = rect([px, pz], [0.3, 2.8], facing);
        kit.body.extrude(&strip, 9.0, 25.5, STAIR, DARK);
        let s = &mut kit.signature;
        s.disc(on(DIAL, 0.1), facing, 2.4, 0.2, DARK);
        s.disc(on(DIAL, 0.2), facing, 2.2, 0.2, DIAL_FACE);
        // Ten past ten, the way clocks are shown.
        for (angle, length) in [(-55.0_f64, 1.2), (60.0, 1.8)] {
            let along = DVec2::from_angle((90.0 - angle).to_radians());
            let side = along.perp() * 0.12;
            let hand = [-side, along * length - side, along * length + side, side];
            let hand = hand.map(|p| p.to_array());
            s.upright(&hand, on(DIAL, 0.35), facing, 0.1, DARK);
        }
    }
}
