//! Two white buildings on Winchester Boulevard just north of the 280
//! freeway. The one with the hipped towers: six storeys of stucco over a
//! rose base of arches, a square tower under a wide low roof on each
//! northern corner and a third in the middle, a gable with a dark arched
//! vent before it, black iron balconies, and a pergola on the roof toward
//! the boulevard. South of it, first beside the freeway, an office of white
//! panels with four bands of blue glass round it.
//!
//! Sources: the outlines and their parts are OpenStreetMap's (ways
//! 200994581 and 200994578; © OpenStreetMap contributors, ODbL), the eaves
//! and roofs measured on the United States Geological Survey's 2020 lidar
//! survey of the county (public domain). The fronts toward the boulevard,
//! and the towers' north front, are by eye from a photograph on Wikimedia
//! Commons (category "Santana Row"); the others repeat their windows
//! plainly. Their signs are left off.

use super::kit::{arch, inset, Finish, Kit, Room};
use super::office_walls::Wall;
use super::santana_row_parts::{
    bays, marks, rails, sheet, walls, windows, Look, Plot, DARK, EAVES, FLAT, HOMES,
};
use super::{Landmark, Replace};

pub const WHITE_TOWERS: Landmark = Landmark {
    name: "White Towers on Winchester",
    at: (37.318234, -121.949610),
    replaces: &[Replace::Containing(37.318189, -121.949554)],
    bounds: [[-32.0, -3.0, -18.0], [40.0, 30.0, 18.0]],
    build,
};

pub const BLUE_BANDS: Landmark = Landmark {
    name: "Blue-banded Office by 280",
    at: (37.317892, -121.949474),
    replaces: &[Replace::Containing(37.317894, -121.949475)],
    bounds: [[-34.0, -3.0, -18.0], [34.0, 34.0, 18.0]],
    build: blue_bands,
};

/// The frame of Santana Row beside them.
const PLOT: Plot = Plot([-160.0, 252.0]);

const WHITE: Finish = Finish::Stucco(0xE9E7E1);
const ROSE: Finish = Finish::Stucco(0xC2ACA5);
const BUFF: Finish = Finish::Paint(0xCDBFA9, 0.85, 0.0);
const TILE: Finish = Finish::Tile(0x9A6A55);
const TEAL: Finish = Finish::Paint(0x2C5F5C, 0.7, 0.0);
const SHADE: Finish = Finish::Paint(0x39332F, 0.95, 0.0);
const LOOK: Look = Look {
    surround: BUFF,
    glass: HOMES,
    bars: Finish::Paint(0xEDEBE6, 0.7, 0.0),
};

/// The top of the rose base, and the eaves of the long roof and of the
/// corner towers.
const BASE: f64 = 7.2;
const EAVE: f64 = 20.3;
const TOWER: f64 = 23.0;
/// The sills of the four storeys all round.
const SILLS: [f64; 4] = [8.1, 11.15, 14.2, 17.25];

fn build(kit: &mut Kit) {
    let body = PLOT.span([-186.9, -124.2], [241.1, 262.6]);
    let b = &mut kit.body;
    b.extrude(&body, 0.0, EAVE, WHITE, FLAT);
    // The long roof stops short of the terrace on the boulevard.
    roof(kit, [-182.6, -123.2], [240.2, 263.4], [EAVE, 24.2]);
    kit.solid(&body);
    // Shallow blocks at the southern corners, and one in the middle that
    // rises past the roof.
    for x in [[-186.6, -176.7], [-136.3, -124.4]] {
        let block = PLOT.span(x, [260.0, 265.9]);
        kit.body.extrude(&block, 0.0, 20.2, WHITE, FLAT);
        roof(kit, [x[0] - 0.8, x[1] + 0.8], [259.0, 266.7], [20.2, 21.8]);
        kit.solid(&block);
    }
    let rear = PLOT.span([-171.0, -157.6], [250.0, 262.9]);
    kit.body.extrude(&rear, EAVE, 24.7, WHITE, FLAT);
    fronts(kit);
    towers(kit);
    gable(kit);
    base(kit);
    terrace(kit);
}

/// A low hipped roof on dark eaves over `x` and `z`.
fn roof(kit: &mut Kit, x: [f64; 2], z: [f64; 2], [eave, ridge]: [f64; 2]) {
    let b = &mut kit.body;
    b.extrude(&PLOT.span(x, z), eave, eave + 0.3, BUFF, EAVES);
    let middle = PLOT.at([(x[0] + x[1]) / 2.0, (z[0] + z[1]) / 2.0]);
    let (long, wide) = (x[1] - x[0], z[1] - z[0]);
    let (size, along) = if long >= wide {
        ([long, wide], 90.0)
    } else {
        ([wide, long], 0.0)
    };
    b.roof(
        middle,
        size,
        along,
        [eave + 0.3, ridge],
        true,
        [TILE, EAVES],
    );
}

/// Buff string courses along a wall under the first and the top storeys.
fn courses(kit: &mut Kit, wall: Wall, ys: &[f64]) {
    let long = wall.length();
    let lines: Vec<_> = ys.iter().map(|&y| [[0.15, y], [long - 0.15, y]]).collect();
    marks(&mut kit.fine, wall, 0.04, &lines, 0.3, BUFF);
}

/// The windows of the four sides, storey over storey.
fn fronts(kit: &mut Kit) {
    let north = PLOT.wall([-186.9, 241.1], [-124.2, 241.1]);
    let south = PLOT.wall([-124.2, 262.6], [-186.9, 262.6]);
    let east = PLOT.wall([-124.2, 241.1], [-124.2, 262.6]);
    let west = PLOT.wall([-186.9, 262.6], [-186.9, 241.1]);
    let low = [1.6, 4.9];
    for (wall, along) in [
        (north, bays([9.6, 15.6], 2)),
        (north, bays([28.4, 51.0], 6)),
        (south, bays([12.6, 28.0], 4)),
        (south, bays([28.0, 52.4], 6)),
        (east, bays([6.4, 18.6], 3)),
        (
            PLOT.wall([-124.4, 265.9], [-136.3, 265.9]),
            bays([0.6, 11.3], 3),
        ),
        (
            PLOT.wall([-176.7, 265.9], [-186.6, 265.9]),
            bays([0.4, 9.5], 2),
        ),
    ] {
        let f = &mut kit.fine;
        windows(f, wall, &along, &SILLS, [1.3, 1.7], LOOK);
        windows(f, wall, &along, &low, [1.3, 1.7], LOOK);
        courses(kit, wall, &[BASE, SILLS[3] - 0.45]);
    }
    // Toward the boulevard, five bays of balconies under teal tiles.
    let along = bays([0.6, 14.9], 5);
    let f = &mut kit.fine;
    windows(f, west, &along, &SILLS, [1.3, 1.8], LOOK);
    rails(
        f,
        west,
        &along,
        &SILLS[1..].iter().map(|y| y - 0.05).collect::<Vec<_>>(),
        1.9,
    );
    for &a in &along {
        sheet(f, west, a, 19.4, [0.5, 0.65], 0.04, TEAL);
    }
    courses(kit, west, &[SILLS[3] - 0.45, EAVE - 0.1]);
}

/// The two towers on the northern corners and the one in the middle: a
/// row of teal tiles under the eaves, arched hoods over the top windows.
fn towers(kit: &mut Kit) {
    for (x, z, eave, ridge) in [
        ([-188.4, -177.7], [238.1, 247.5], TOWER, 25.0),
        ([-135.2, -123.9], [237.8, 247.1], TOWER, 25.0),
        ([-171.0, -158.6], [242.6, 250.4], 25.4, 27.4),
    ] {
        let outline = PLOT.span(x, z);
        kit.body.extrude(&outline, 0.0, eave, WHITE, FLAT);
        roof(
            kit,
            [x[0] - 1.4, x[1] + 1.4],
            [z[0] - 1.4, z[1] + 1.4],
            [eave, ridge],
        );
        kit.solid(&outline);
        let sides = [
            PLOT.wall([x[0], z[0]], [x[1], z[0]]),
            PLOT.wall([x[1], z[0]], [x[1], z[1]]),
            PLOT.wall([x[0], z[1]], [x[0], z[0]]),
        ];
        for wall in sides {
            let middle = wall.length() / 2.0;
            for a in [-2.3, 0.0, 2.3] {
                sheet(
                    &mut kit.fine,
                    wall,
                    middle + a,
                    eave - 1.15,
                    [0.55, 0.75],
                    0.04,
                    TEAL,
                );
            }
            courses(kit, wall, &[eave - 1.6]);
        }
        if eave > TOWER {
            continue;
        }
        // The corner's outer side is the boulevard's, or the east side.
        let outer = if x[0] < -180.0 { sides[2] } else { sides[1] };
        for wall in [sides[0], outer] {
            let middle = wall.length() / 2.0;
            let pair = [middle - 2.3, middle + 2.3];
            let f = &mut kit.fine;
            windows(f, wall, &pair, &SILLS, [1.4, 1.8], LOOK);
            for a in pair {
                let [px, pz] = wall.at(a, 0.03);
                let hood = arch(2.3, [19.7, 21.3], 1.05);
                f.pane(&hood, [px, 0.0, pz], wall.facing(), TEAL);
                let [px, pz] = wall.at(a, 0.045);
                let plaster = arch(1.9, [19.7, 21.3], 0.9);
                f.pane(&plaster, [px, 0.0, pz], wall.facing(), WHITE);
            }
            windows(f, wall, &pair, &[19.5], [1.4, 1.8], LOOK);
            courses(kit, wall, &[SILLS[3] - 0.45]);
        }
        // Two long balconies on iron struts across the outer pair.
        for y in [SILLS[1] - 0.1, SILLS[2] - 0.1, SILLS[3] - 0.1] {
            for wall in [sides[0], outer] {
                let middle = wall.length() / 2.0;
                let f = &mut kit.fine;
                rails(f, wall, &[middle], &[y], 7.0);
                for a in [middle - 3.2, middle + 3.2] {
                    let ([ax, az], [bx, bz]) = (wall.at(a, 0.0), wall.at(a, 0.55));
                    f.bar([ax, y - 1.2, az], [bx, y - 0.1, bz], 0.1, DARK);
                }
            }
        }
    }
}

/// The gable in the middle of the north front, a dark arched vent in it,
/// over two balconies.
fn gable(kit: &mut Kit) {
    let (x, z) = ([-173.0, -156.8], [240.2, 246.0]);
    let outline = PLOT.span([x[0] + 0.8, x[1] - 0.8], [z[0] + 0.3, z[1]]);
    let b = &mut kit.body;
    b.extrude(&outline, 0.0, EAVE + 0.2, WHITE, FLAT);
    let middle = PLOT.at([(x[0] + x[1]) / 2.0, (z[0] + z[1]) / 2.0 - 0.3]);
    b.roof(
        middle,
        [z[1] - z[0] + 0.6, x[1] - x[0]],
        0.0,
        [EAVE - 0.1, 23.4],
        false,
        [TILE, WHITE],
    );
    kit.solid(&outline);
    let wall = PLOT.wall([x[0] + 0.8, z[0] + 0.3], [x[1] - 0.8, z[0] + 0.3]);
    let middle = wall.length() / 2.0;
    let f = &mut kit.fine;
    let [px, pz] = wall.at(middle, 0.93);
    f.pane(
        &arch(5.6, [20.3, 20.7], 1.4),
        [px, 0.0, pz],
        wall.facing(),
        SHADE,
    );
    let [px, pz] = wall.at(middle, 1.0);
    f.barge([px, EAVE - 0.1, pz], wall.facing(), [8.1, 3.5], 0.35, EAVES);
    let along = [middle - 5.4, middle - 1.8, middle + 1.8, middle + 5.4];
    windows(f, wall, &along, &SILLS, [1.3, 1.7], LOOK);
    windows(f, wall, &along, &[1.6, 4.9], [1.3, 1.7], LOOK);
    rails(
        f,
        wall,
        &[along[0], along[3]],
        &[SILLS[1] - 0.05, SILLS[3] - 0.05],
        3.4,
    );
}

/// The rose base at the boulevard's end: arched openings over square ones
/// and a tall arched way in at the south.
fn base(kit: &mut Kit) {
    let block = PLOT.span([-188.6, -172.8], [237.9, 247.7]);
    let front = PLOT.span([-188.3, -180.0], [247.0, 266.2]);
    let b = &mut kit.body;
    for outline in [&block, &front] {
        b.extrude(outline, 0.0, BASE - 0.4, ROSE, FLAT);
        b.extrude(&inset(outline, -0.12), BASE - 0.4, BASE, BUFF, FLAT);
    }
    kit.solid(&block);
    kit.solid(&front);
    let north = PLOT.wall([-188.6, 237.9], [-172.8, 237.9]);
    let tower = PLOT.wall([-188.6, 247.7], [-188.6, 237.9]);
    let west = PLOT.wall([-188.3, 266.2], [-188.3, 247.7]);
    let f = &mut kit.fine;
    let mut hole = |wall: Wall, a: f64, shape: &[[f64; 2]], finish: Finish| {
        let [x, z] = wall.at(a, 0.03);
        f.pane(shape, [x, 0.0, z], wall.facing(), finish);
    };
    for a in [2.4, 7.4] {
        hole(tower, a, &arch(1.5, [4.1, 5.5], 0.75), SHADE);
        hole(tower, a, &arch(2.4, [0.0, 2.9], 0.1), SHADE);
    }
    for a in [6.6, 10.4, 14.2, 17.2] {
        hole(west, a, &arch(1.5, [4.1, 5.5], 0.75), SHADE);
        hole(west, a, &arch(2.2, [0.0, 2.9], 0.1), SHADE);
    }
    hole(west, 2.6, &arch(4.2, [0.0, 5.0], 1.0), SHADE);
    hole(north, 3.0, &arch(4.4, [3.9, 5.7], 0.7), SHADE);
    hole(north, 3.0, &arch(4.4, [0.0, 3.0], 0.1), SHADE);
    hole(north, 8.2, &arch(1.4, [4.3, 5.6], 0.7), SHADE);
    for wall in [tower, west, north] {
        marks(
            f,
            wall,
            0.05,
            &[[[0.2, 3.5], [wall.length() - 0.2, 3.5]]],
            0.22,
            BUFF,
        );
    }
}

/// The terrace on the roof toward the boulevard, and its pergola.
fn terrace(kit: &mut Kit) {
    let b = &mut kit.body;
    b.extrude(
        &PLOT.span([-187.2, -182.0], [247.4, 262.8]),
        EAVE - 0.4,
        EAVE + 0.1,
        BUFF,
        FLAT,
    );
    for z in [249.4, 255.4, 261.4] {
        for x in [-186.4, -183.4] {
            let [px, pz] = PLOT.at([x, z]);
            b.bar([px, EAVE, pz], [px, 22.5, pz], 0.35, DARK);
        }
    }
    let f = &mut kit.fine;
    for x in [-186.4, -183.4] {
        let ([ax, az], [bx, bz]) = (PLOT.at([x, 248.2]), PLOT.at([x, 262.6]));
        f.bar([ax, 22.55, az], [bx, 22.55, bz], 0.25, DARK);
    }
    for z in bays([248.0, 262.8], 16) {
        let ([ax, az], [bx, bz]) = (PLOT.at([-187.6, z]), PLOT.at([-182.4, z]));
        f.bar([ax, 22.8, az], [bx, 22.8, bz], 0.18, DARK);
    }
}

const PANELS: Finish = Finish::Panels {
    rgb: 0xECEAE3,
    size: [6.4, 1.4],
    joint: 0.05,
    tone: 0.25,
};
const BLUE: Finish = Finish::Glass {
    room: Room::Office,
    tint: 0x2B6BA3,
    floor: 4.1,
    ground: 5.6,
};
const JOINT: Finish = Finish::Paint(0x1F3A55, 0.6, 0.1);

/// The office with the blue bands: a ground floor and a second one of deep
/// openings between white piers, four storeys of white panels cut by bands
/// of glass from corner to corner, and a machine room on the roof.
fn blue_bands(kit: &mut Kit) {
    const OFFICE: Plot = Plot([-148.0, 290.0]);
    const TOP: f64 = 25.9;
    // Its corners step in.
    let plan = [
        [-173.7, 275.2],
        [-122.2, 275.2],
        [-122.2, 279.0],
        [-117.7, 279.0],
        [-117.7, 301.1],
        [-122.0, 301.1],
        [-122.0, 305.2],
        [-164.9, 305.2],
        [-164.9, 301.5],
        [-172.7, 301.5],
        [-172.7, 296.7],
        [-178.0, 296.7],
        [-178.0, 279.2],
        [-173.7, 279.2],
    ]
    .map(|p| OFFICE.at(p));
    let b = &mut kit.body;
    b.extrude(&plan, 0.0, TOP, PANELS, FLAT);
    b.extrude(
        &OFFICE.span([-161.0, -131.0], [286.0, 300.0]),
        TOP,
        29.7,
        PANELS,
        FLAT,
    );
    b.extrude(
        &OFFICE.span([-152.0, -146.0], [299.0, 304.0]),
        TOP,
        31.8,
        PANELS,
        FLAT,
    );
    kit.solid(&plan);
    for wall in walls(&plan) {
        let long = wall.length();
        for low in [9.8, 13.8, 17.9, 22.0] {
            sheet(
                &mut kit.signature,
                wall,
                long / 2.0,
                low,
                [long, 1.6],
                0.04,
                BLUE,
            );
        }
        let count = (long / 1.6).round() as usize;
        let mut joints = Vec::new();
        for k in 1..count {
            let a = long * k as f64 / count as f64;
            joints.extend([9.8, 13.8, 17.9, 22.0].map(|y| [[a, y], [a, y + 1.6]]));
        }
        let f = &mut kit.fine;
        marks(f, wall, 0.06, &joints, 0.07, JOINT);
        let bays_here = (long / 4.4).round() as usize;
        for a in bays([0.0, long], bays_here) {
            let wide = long / bays_here as f64 - 1.1;
            sheet(f, wall, a, 0.0, [wide, 3.4], 0.04, SHADE);
            sheet(f, wall, a, 5.7, [wide, 1.7], 0.04, SHADE);
            sheet(f, wall, a - wide * 0.2, 5.7, [wide * 0.5, 1.7], 0.06, HOMES);
        }
    }
}
