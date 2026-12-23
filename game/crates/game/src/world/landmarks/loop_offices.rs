//! The six offices round Infinite Loop in Cupertino (1993), by De Anza
//! Boulevard and Interstate 280: four floors of pale stone in darker bands
//! with teal windows, the top floor set back, each building two blocks
//! joined by a glass link under a curved roof. The first has the great
//! arched canopy over its door.
//!
//! All six are measured from one point in the middle of their garden.
//!
//! Sources: OpenStreetMap ways 114054829, 114054830, 114055082, 114055080,
//! 27652129 and 24186928 (© OpenStreetMap contributors, ODbL) and the USGS
//! 3DEP lidar of 2020 (public domain), which gives the walls, the setbacks
//! and every height. Windows and finishes are by eye from photographs on
//! Wikimedia Commons, for shape and color only.

use super::kit::{arc, arch_curve, bearing, inset, rect, Finish, Kit, Room, Shapes};
use super::office_walls::{paint, Walls};
use super::trim::curtain;
use super::{Landmark, Replace};
use bevy::math::DVec2;

/// The garden's middle.
const GARDEN: (f64, f64) = (37.332_05, -122.029_65);

pub const FIRST: Landmark = Landmark {
    name: "Infinite Loop Offices",
    at: GARDEN,
    replaces: &[Replace::Containing(37.331_96, -122.030_272)],
    bounds: [[-101.0, -3.0, -14.0], [-13.0, 21.5, 94.0]],
    build: first,
};

pub const SECOND: Landmark = Landmark {
    name: "Infinite Loop Offices, north-west",
    at: GARDEN,
    // The map has this one and the third as one building.
    replaces: &[Replace::Containing(37.332_5, -122.030_272)],
    bounds: [[-85.0, -3.0, -125.0], [-24.0, 21.0, -22.0]],
    build: second,
};

pub const THIRD: Landmark = Landmark {
    name: "Infinite Loop Offices, north",
    at: GARDEN,
    replaces: &[Replace::Containing(37.333_084, -122.029_707)],
    bounds: [[-31.0, -3.0, -146.0], [66.0, 21.0, -79.0]],
    build: third,
};

pub const FOURTH: Landmark = Landmark {
    name: "Infinite Loop Offices, garden hall",
    at: GARDEN,
    // The map has this one and the fifth as one building.
    replaces: &[Replace::Containing(37.332_455, -122.028_971)],
    bounds: [[24.0, -3.0, -98.0], [82.0, 13.0, -13.0]],
    build: fourth,
};

pub const FIFTH: Landmark = Landmark {
    name: "Infinite Loop Offices, east",
    at: GARDEN,
    replaces: &[Replace::Containing(37.331_87, -122.028_971)],
    bounds: [[37.0, -3.0, -8.0], [82.0, 21.0, 89.0]],
    build: fifth,
};

pub const SIXTH: Landmark = Landmark {
    name: "Infinite Loop Offices, south",
    at: GARDEN,
    replaces: &[Replace::Containing(37.330_926, -122.029_424)],
    bounds: [[-51.0, -3.0, 86.0], [46.0, 21.0, 149.0]],
    build: sixth,
};

const STONE: Finish = Finish::Panels {
    rgb: 0xC4BFB6,
    size: [1.75, 0.9],
    joint: 0.03,
    tone: 0.25,
};
/// The stone where the joints would not show.
const SMOOTH_STONE: Finish = paint(0xC2BDB4);
const DARK_STONE: Finish = paint(0x8D877F);
const ROOF: Finish = paint(0xDDDAD3);
const PLANT: Finish = paint(0xB9B6AE);
const FRAME: Finish = paint(0xDADFDC);
const CANOPY: Finish = paint(0xE6DDBC);
const TRUSS: Finish = paint(0xF0EEE6);
const TEAL: Finish = Finish::Glass {
    room: Room::Office,
    tint: 0x2F7F86,
    floor: 4.55,
    ground: 4.4,
};
const HALL: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: 0x9FB6B4,
    floor: 9.0,
    ground: 9.0,
};

/// The wall between the rows of windows, from the ground up, and the top
/// floor's over the terrace its setback leaves.
const BANDS: [[f64; 2]; 4] = [[0.0, 0.9], [3.6, 5.4], [8.2, 9.8], [12.5, 14.2]];
const TOP_BANDS: [[f64; 2]; 2] = [[14.0, 14.9], [16.4, 18.6]];
/// The rhythm of the piers between windows.
const PIERS: Walls = Walls {
    from: 0.0,
    floors: 1,
    floor: 0.0,
    band: 0.0,
    cap: 0.0,
    bay: 3.6,
    pier: 0.95,
    recess: 0.35,
};

/// How the piers between a block's windows are drawn.
#[derive(Clone, Copy, PartialEq)]
enum Piers {
    Solid,
    /// Their faces alone, a sixth of the triangles: on the buildings
    /// farther from the boulevard and the freeway.
    Flat,
}

/// A block of offices: three floors on the plan `low` and a fourth on
/// `high`, its windows set back between the piers.
fn block(kit: &mut Kit, low: &[[f64; 2]], high: &[[f64; 2]], piers: Piers) {
    kit.solid(low);
    let b = &mut kit.body;
    for (plan, bands) in [(low, &BANDS[..]), (high, &TOP_BANDS[..])] {
        let (from, to) = (bands[0][0], bands[bands.len() - 1][0]);
        for &[y0, y1] in bands {
            b.extrude(plan, y0, y1, STONE, ROOF);
            if y0 > from {
                b.extrude(&inset(plan, -0.06), y0, y0 + 0.5, DARK_STONE, DARK_STONE);
            }
        }
        for pier in PIERS.piers(plan) {
            if piers == Piers::Solid {
                b.extrude(&pier, from, to + 0.1, STONE, STONE);
            } else {
                face(&mut kit.signature, &pier, [from, to]);
            }
        }
        glazing(b, plan, [from, to + 0.1]);
    }
    for (u, size) in [(0.3, [9.0, 7.0]), (0.7, [6.0, 11.0])] {
        let (a, c) = (DVec2::from(high[0]), DVec2::from(high[high.len() / 2]));
        b.extrude(
            &rect(a.lerp(c, u).to_array(), size, 0.0),
            18.0,
            20.0,
            PLANT,
            ROOF,
        );
    }
}

/// The outer face of a pier, whose first two corners are on it.
fn face(s: &mut Shapes, pier: &[[f64; 2]], [from, to]: [f64; 2]) {
    let [a, c, back] = [pier[0], pier[1], pier[2]].map(DVec2::from);
    let out = bearing(back.to_array(), c.to_array());
    let [x, z] = ((a + c) / 2.0).to_array();
    let line = [[[0.0, from], [0.0, to]]];
    s.strokes([x, 0.0, z], out, &line, a.distance(c), SMOOTH_STONE);
}

/// Teal glass behind the walls of `plan`, flat along each side.
fn glazing(b: &mut Shapes, plan: &[[f64; 2]], [from, to]: [f64; 2]) {
    let (front, back) = (inset(plan, PIERS.recess), inset(plan, 1.2));
    let n = plan.len();
    for k in 0..n {
        let j = (k + 1) % n;
        let side = [front[k], front[j], back[j], back[k]];
        b.extrude(&side, from, to, TEAL, ROOF);
    }
}

/// The glass link between two blocks over `x` and `z`, under a curved roof
/// whose crown runs north to south, or east to west, `rise` m over its
/// springing `spring` m up, and `over` m out past the glass at each end.
fn link(kit: &mut Kit, [x, z]: [[f64; 2]; 2], north: bool, [spring, rise, over]: [f64; 3]) {
    let b = &mut kit.body;
    let plan = [[x[0], z[0]], [x[1], z[0]], [x[1], z[1]], [x[0], z[1]]];
    b.extrude(&plan, 0.0, spring, TEAL, ROOF);
    let (across, along) = if north { (x, z) } else { (z, x) };
    vault(
        b,
        across,
        [along[0] - over, along[1] + over],
        north,
        [spring, rise],
    );
    let faces = if north {
        [([plan[0], plan[1]], 0.0), ([plan[2], plan[3]], 180.0)]
    } else {
        [([plan[1], plan[2]], 90.0), ([plan[3], plan[0]], 270.0)]
    };
    for (face, facing) in faces {
        curtain(
            &mut kit.signature,
            face,
            facing,
            [0.0, spring, spring],
            [2.6, 2.3, 0.14],
            FRAME,
        );
    }
}

/// A barrel roof across one way and along the other, in eight strips.
fn vault(b: &mut Shapes, across: [f64; 2], along: [f64; 2], north: bool, [spring, rise]: [f64; 2]) {
    let middle = (across[0] + across[1]) / 2.0;
    let curve = arch_curve(across[1] - across[0], [spring, rise], 8);
    for (k, w) in curve.windows(2).enumerate() {
        let [a, c] = [w[0][0] + middle, w[1][0] + middle];
        let strip = if north {
            [[a, along[0]], [c, along[0]], [c, along[1]], [a, along[1]]]
        } else {
            [[along[0], a], [along[0], c], [along[1], c], [along[1], a]]
        };
        // Each strip rises toward the crown.
        let up = match (north, k < 4) {
            (true, true) => 90.0,
            (true, false) => 270.0,
            (false, true) => 180.0,
            (false, false) => 0.0,
        };
        let (low, high) = (w[0][1].min(w[1][1]), w[0][1].max(w[1][1]));
        b.slab(&strip, [low + 0.3, high + 0.3], up, 0.3, CANOPY);
    }
}

/// Two blocks either side of the hall, whose arched canopy of cream
/// lattice runs out toward the boulevard over a wall of white-framed
/// glass; the numeral of its address on the forecourt and two flags.
fn first(kit: &mut Kit) {
    const AXIS: f64 = 39.8;
    for side in [-1.0, 1.0] {
        let at = |points: &[[f64; 2]]| -> Vec<[f64; 2]> {
            points.iter().map(|&[x, z]| [x, AXIS + side * z]).collect()
        };
        let low = at(&[
            [-82.3, 13.3],
            [-25.0, 13.3],
            [-25.0, 46.6],
            [-47.4, 46.6],
            [-47.4, 52.6],
            [-79.3, 52.6],
            [-79.3, 46.3],
            [-82.3, 46.3],
        ]);
        let high = at(&[
            [-79.3, 13.3],
            [-28.0, 13.3],
            [-28.0, 46.6],
            [-50.4, 46.6],
            [-50.4, 52.6],
            [-76.3, 52.6],
            [-76.3, 46.3],
            [-79.3, 46.3],
        ]);
        block(kit, &low, &high, Piers::Solid);
    }
    let hall = [[-58.0, 26.4], [-26.0, 26.4], [-26.0, 53.2], [-58.0, 53.2]];
    // The round end on the garden.
    let drum = arc([-26.0, AXIS], 11.4, [0.0, 180.0], 8);
    kit.solid(&hall);
    kit.solid(&drum);
    let b = &mut kit.body;
    b.extrude(&hall, 0.0, 17.0, HALL, ROOF);
    for w in drum.windows(2) {
        b.extrude(&[w[0], w[1], [-28.0, AXIS]], 0.0, 17.6, HALL, CANOPY);
    }
    vault(
        b,
        [AXIS - 13.0, AXIS + 13.0],
        [-66.0, -15.0],
        false,
        [16.4, 3.9],
    );

    // The glass wall under the canopy, its trusses and the doors.
    let face = [[-58.05, 53.2], [-58.05, 26.4]];
    let s = &mut kit.signature;
    curtain(s, face, 270.0, [0.0, 16.4, 16.4], [2.7, 2.05, 0.2], TRUSS);
    let ribs = arch_curve(25.6, [16.2, 3.8], 8);
    for x in [-65.6, -61.8] {
        for w in ribs.windows(2) {
            let end = |p: [f64; 2], drop: f64| [x, p[1] - drop, AXIS - p[0]];
            s.bar(end(w[0], 0.0), end(w[1], 0.0), 0.22, TRUSS);
            s.bar(end(w[0], 1.3), end(w[1], 1.3), 0.16, TRUSS);
            s.bar(end(w[0], 1.3), end(w[1], 0.0), 0.12, TRUSS);
        }
    }
    for z in [AXIS - 9.0, AXIS + 9.0] {
        let f = &mut kit.fine;
        f.columns(&[[-64.8, z]], 0.4, 0.0, 17.6, TRUSS);
    }
    kit.posts(&[[-64.8, AXIS - 9.0], [-64.8, AXIS + 9.0]], 0.3);
    for z in [AXIS - 2.2, AXIS + 2.2] {
        kit.fine
            .doors([-58.12, 0.3, z], 270.0, [2.0, 2.6], [FRAME, HALL]);
    }
    numeral(kit, [-96.0, AXIS]);
    flag(kit, [-94.0, AXIS - 9.0], true);
    flag(kit, [-94.0, AXIS - 13.0], false);
}

/// The green figure one that stands before the first office's door.
fn numeral(kit: &mut Kit, [x, z]: [f64; 2]) {
    const GREEN: Finish = Finish::Paint(0x6CC02E, 0.5, 0.0);
    let one = [
        [-0.35, 0.0],
        [0.35, 0.0],
        [0.35, 3.0],
        [-0.1, 3.0],
        [-0.1, 2.7],
        [-0.6, 2.7],
        [-0.6, 2.2],
        [-0.35, 2.2],
    ];
    kit.body.cylinder([x, z], 1.7, 0.0, 0.25, PLANT, PLANT);
    kit.fine.upright(&one, [x, 0.2, z], 270.0, 0.35, GREEN);
    kit.posts(&[[x, z]], 0.5);
}

/// A flag 3 m long on a steel pole 11 m high: the nation's stripes and
/// canton, or the state's white over a red foot.
fn flag(kit: &mut Kit, [x, z]: [f64; 2], nation: bool) {
    const RED: Finish = paint(0xB0302F);
    const WHITE: Finish = paint(0xF2F1EC);
    const BLUE: Finish = paint(0x2C3A6B);
    const POLE: Finish = Finish::Paint(0xC9CDCF, 0.4, 0.4);
    kit.posts(&[[x, z]], 0.15);
    let f = &mut kit.fine;
    f.bar([x, 0.0, z], [x, 11.0, z], 0.14, POLE);
    for facing in [90.0, 270.0] {
        // It flies south, to the left seen from the boulevard.
        let way = if facing == 90.0 { -1.0 } else { 1.0 };
        let mut cloth = |u: [f64; 2], y: [f64; 2], color, out: f64| {
            let [a, c] = u.map(|u| u * way);
            let at = [x + out * if facing == 90.0 { 1.0 } else { -1.0 }, 0.0, z];
            let sheet = [[a, y[0]], [c, y[0]], [c, y[1]], [a, y[1]]];
            f.pane(&sheet, at, facing, color);
        };
        cloth([0.1, 3.1], [8.9, 10.8], WHITE, 0.03);
        if nation {
            for k in 0..4 {
                let y = 8.9 + 0.54 * f64::from(k);
                cloth([0.1, 3.1], [y, y + 0.27], RED, 0.05);
            }
            cloth([0.1, 1.3], [9.8, 10.8], BLUE, 0.07);
        } else {
            cloth([0.1, 3.1], [8.9, 9.2], RED, 0.05);
        }
    }
}

fn second(kit: &mut Kit) {
    let south = [
        [-82.3, -63.8],
        [-25.0, -63.8],
        [-25.0, -30.3],
        [-28.0, -30.3],
        [-28.0, -23.8],
        [-59.8, -23.8],
        [-59.8, -30.3],
        [-82.3, -30.3],
    ];
    let south_top = [
        [-79.3, -63.8],
        [-28.0, -63.8],
        [-28.0, -30.3],
        [-31.0, -30.3],
        [-31.0, -23.8],
        [-56.8, -23.8],
        [-56.8, -30.3],
        [-79.3, -30.3],
    ];
    let north = [
        [-80.0, -82.0],
        [-77.0, -93.0],
        [-71.5, -104.0],
        [-64.0, -114.5],
        [-55.0, -123.0],
        [-46.0, -123.0],
        [-46.0, -117.0],
        [-40.0, -117.0],
        [-40.0, -84.0],
        [-46.0, -84.0],
        [-46.0, -82.0],
    ];
    let north_top = [
        [-77.0, -82.0],
        [-74.0, -92.0],
        [-68.8, -102.5],
        [-61.5, -112.5],
        [-56.0, -117.5],
        [-43.0, -117.5],
        [-43.0, -84.0],
        [-46.0, -84.0],
        [-46.0, -82.0],
    ];
    for (low, high) in [(&south[..], &south_top[..]), (&north, &north_top)] {
        block(kit, low, high, Piers::Solid);
    }
    let middle = [[-78.0, -46.0], [-82.4, -63.4]];
    link(kit, middle, false, [18.2, 1.2, 2.5]);
}

fn third(kit: &mut Kit) {
    let west = [
        [-29.0, -136.0],
        [-22.0, -136.0],
        [-22.0, -141.5],
        [-6.0, -144.0],
        [10.0, -143.5],
        [10.0, -81.0],
        [-23.0, -81.0],
        [-23.0, -103.5],
        [-29.0, -103.5],
    ];
    let west_top = [
        [-26.0, -133.0],
        [-20.0, -133.0],
        [-20.0, -139.0],
        [-6.0, -141.0],
        [10.0, -140.5],
        [10.0, -84.0],
        [-23.0, -84.0],
        [-23.0, -103.5],
        [-26.0, -103.5],
    ];
    let east = [
        [25.0, -136.5],
        [34.0, -136.5],
        [45.0, -130.0],
        [55.5, -121.0],
        [64.0, -110.5],
        [64.0, -103.0],
        [58.0, -103.0],
        [58.0, -97.0],
        [25.0, -97.0],
    ];
    let east_top = [
        [25.0, -133.5],
        [33.2, -133.5],
        [43.3, -127.5],
        [53.3, -119.0],
        [58.0, -113.0],
        [58.0, -103.0],
        [55.0, -100.0],
        [25.0, -100.0],
    ];
    for (low, high) in [(&west[..], &west_top[..]), (&east, &east_top)] {
        block(kit, low, high, Piers::Solid);
    }
    link(kit, [[9.6, 25.4], [-135.5, -100.5]], true, [18.2, 1.2, 2.5]);
}

/// Two floors for the garden's hall: a stone box with a round end to the
/// north and a white pergola curving out into the garden.
fn fourth(kit: &mut Kit) {
    let mut hall = vec![[42.5, -18.2], [42.5, -72.6], [60.0, -72.6]];
    hall.extend(arc([69.2, -86.5], 9.2, [270.0, 450.0], 8));
    hall.extend([[78.6, -24.4], [76.0, -18.2]]);
    kit.solid(&hall);
    let b = &mut kit.body;
    for [y0, y1] in [[0.0, 0.9], [3.8, 5.6], [8.4, 11.0]] {
        b.extrude(&hall, y0, y1, STONE, ROOF);
    }
    for pier in PIERS.piers(&hall) {
        b.extrude(&pier, 0.0, 8.5, STONE, STONE);
    }
    glazing(b, &hall, [0.0, 8.5]);
    let pergola = arc([43.0, -34.0], 18.0, [180.0, 360.0], 10);
    b.colonnade(&pergola, 6.0, 0.45, [4.6, 0.6], TRUSS);
}

fn fifth(kit: &mut Kit) {
    for [near, far] in [[0.0, -6.5], [80.7, 87.0]] {
        // Each block ends at the link, z 32 or 48.
        let end = if near == 0.0 { 32.0 } else { 48.0 };
        let plan = |set: f64| {
            vec![
                [40.0 + set, end],
                [40.0 + set, near],
                [61.0 + set, near],
                [61.0 + set, far],
                [76.0 - set, far],
                [76.0 - set, near],
                [79.3 - set, near],
                [79.3 - set, end],
            ]
        };
        block(kit, &plan(0.0), &plan(3.0), Piers::Flat);
    }
    link(kit, [[44.0, 75.0], [31.6, 48.4]], false, [18.2, 1.2, 2.5]);
}

fn sixth(kit: &mut Kit) {
    let west = [
        [-48.7, 110.2],
        [-42.3, 110.2],
        [-42.3, 104.3],
        [-8.0, 104.3],
        [-8.0, 146.0],
        [-48.7, 146.0],
    ];
    let west_top = [
        [-45.7, 113.2],
        [-39.3, 113.2],
        [-39.3, 107.3],
        [-8.0, 107.3],
        [-8.0, 143.0],
        [-45.7, 143.0],
    ];
    let east = [
        [5.0, 88.0],
        [38.7, 88.0],
        [38.7, 110.5],
        [43.8, 110.5],
        [43.8, 146.0],
        [5.0, 146.0],
    ];
    let east_top = [
        [5.0, 91.0],
        [38.7, 91.0],
        [38.7, 113.5],
        [40.8, 113.5],
        [40.8, 143.0],
        [5.0, 143.0],
    ];
    for (low, high) in [(&west, &west_top), (&east, &east_top)] {
        block(kit, low, high, Piers::Flat);
    }
    link(kit, [[-8.4, 5.4], [110.0, 142.0]], true, [18.2, 1.2, 2.5]);
}
