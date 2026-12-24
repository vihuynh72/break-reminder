//! The east side of Santana Row. Opposite the park, houses in the colors
//! of the west side with a taupe portal in their middle, two dark porches
//! one over another between pale piers under the name of Lee de Forest, and
//! two small towers behind; and north of Tatum Lane one long building, its
//! corner rounded and open in three clay-red terraces. Sources as in
//! `santana_row_parts.rs` (ways 104083277 and 1056779545 and their parts).
//! The colors of the fronts no photograph shows are their neighbours'.

use super::kit::{arc, arch, circle, dir, rect, Finish, Kit};
use super::office_walls::Wall;
use super::santana_row_parts::{
    bays, cornice, house, marks, rails, sheet, shops, windows, House, Look, Plot, CLAY, CREAM,
    DARK, EAVES, FLAT, HOMES, SAGE, SHOPS, SLATE, TAUPE, TILE, WHITE, YELLOW,
};
use super::{Landmark, Replace};

pub const EAST_SIDE: Landmark = Landmark {
    name: "Santana Row, the east side",
    at: (37.319960, -121.947574),
    replaces: &[Replace::Containing(37.319761, -121.947387)],
    bounds: [[-12.0, -3.0, -60.0], [40.0, 28.0, 80.0]],
    build: east_side,
};

pub const TERRACES: Landmark = Landmark {
    name: "Santana Row, the corner terraces",
    at: (37.321939, -121.947687),
    replaces: &[Replace::Containing(37.321755, -121.947475)],
    bounds: [[-10.0, -3.0, -72.0], [30.0, 24.0, 66.0]],
    build: terraces,
};

const PARK_SIDE: Plot = Plot([20.0, 60.0]);
const NORTH: Plot = Plot([10.0, -160.0]);

const ROSE: u32 = 0xB5716C;
const PALE: u32 = 0xDAD7CC;
const PLUM: u32 = 0x7D626A;
const UMBER: u32 = 0x958A7B;
const PIER: Finish = Finish::Paint(0xCFCCC4, 0.85, 0.0);
const SHADE: Finish = Finish::Paint(0x4A4038, 0.95, 0.0);
const RED_CLAY: Finish = Finish::Stucco(0xA85A40);
const GILT: Finish = Finish::Paint(0xC79A54, 0.5, 0.4);
const GLOW: Finish = Finish::Paint(0xDDA77F, 0.8, 0.0);
const LETTER: Finish = Finish::Ink {
    rgb: 0xEDEBE4,
    under: 0xB8AD9E,
    rough: 0.7,
    metal: 0.0,
};
const LOOK: Look = Look {
    surround: WHITE,
    glass: HOMES,
    bars: DARK,
};

/// The houses opposite the park, from north to south, and the ones on the
/// long building north of them.
const PARK_ROW: &[House] = &[
    ([4.0, 20.0], CREAM, 17.4, true),
    ([20.0, 36.0], ROSE, 16.8, true),
    ([36.0, 47.0], PALE, 17.6, true),
    ([47.0, 58.4], PLUM, 17.0, true),
    ([80.0, 92.0], YELLOW, 16.8, false),
    ([92.0, 112.0], SLATE, 17.6, true),
    ([112.0, 134.6], SAGE, 17.3, true),
];
const LONG_ROW: &[House] = &[
    ([-228.0, -205.0], SAGE, 16.9, false),
    ([-205.0, -189.0], CREAM, 16.7, true),
    ([-189.0, -174.0], CLAY, 17.2, false),
    ([-174.0, -158.0], SLATE, 16.5, true),
    ([-158.0, -146.0], PALE, 17.0, true),
    ([-146.0, -128.0], YELLOW, 16.5, false),
];

fn east_side(kit: &mut Kit) {
    const WEST: f64 = 12.1;
    const EAST: f64 = 27.0;
    for &row in PARK_ROW {
        let [from, to] = row.0;
        let face = PARK_SIDE.wall([WEST, to], [WEST, from]);
        house(kit, &PARK_SIDE.span([WEST, EAST], [from, to]), face, row);
    }
    portal(kit);
    // The court behind on its podium, and the wings on the side streets,
    // each a small tower between two houses.
    let court = PARK_SIDE.span([EAST - 1.0, 54.4], [5.0, 133.6]);
    kit.body.extrude(&court, 0.0, 6.2, TAUPE, FLAT);
    for (z, north, peak) in [([4.0, 17.5], true, true), ([121.0, 134.6], false, false)] {
        for (x, rgb, top) in [
            ([31.4, 40.2], SAGE, 17.4),
            ([40.2, 46.2], CREAM, 19.8),
            ([46.2, 54.6], CLAY, 17.0),
        ] {
            let outline = PARK_SIDE.span(x, z);
            let b = &mut kit.body;
            b.extrude(&outline, 0.0, top, Finish::Stucco(rgb), FLAT);
            cornice(
                b,
                &outline,
                [top - 0.45, top + 0.05],
                0.45,
                if rgb == SAGE { DARK } else { WHITE },
            );
            if rgb == CREAM && peak {
                let middle = PARK_SIDE.at([(x[0] + x[1]) / 2.0, (z[0] + z[1]) / 2.0]);
                b.roof(
                    middle,
                    [15.0, 7.4],
                    0.0,
                    [top, top + 2.1],
                    true,
                    [TILE, EAVES],
                );
            }
        }
        let face = if north {
            PARK_SIDE.wall([WEST, z[0]], [54.6, z[0]])
        } else {
            PARK_SIDE.wall([54.6, z[1]], [WEST, z[1]])
        };
        // From whichever end the wall starts.
        let along = |x: f64| if north { x - WEST } else { 54.6 - x };
        let middles = [14.8, 19.6, 24.4, 33.8, 38.0, 43.2, 48.4, 52.4].map(along);
        let f = &mut kit.fine;
        windows(f, face, &middles, &[6.7, 9.9, 13.1], [2.0, 2.1], LOOK);
        let run = [along(12.8), along(54.0)];
        shops(
            f,
            face,
            [run[0].min(run[1]), run[0].max(run[1])],
            4.6,
            7,
            WHITE,
        );
        let end = PARK_SIDE.wall([54.6, z[0]], [54.6, z[1]]);
        windows(
            f,
            end,
            &bays([0.6, 13.0], 3),
            &[6.7, 9.9, 13.1],
            [2.0, 2.1],
            LOOK,
        );
    }
    kit.solid(&PARK_SIDE.span([WEST, 54.6], [4.0, 134.6]));
}

/// The portal in the middle, opposite the park: an open passage under two
/// porches between broad pale piers, a fan of gilt rays and a tall figure
/// before them, and a flat a side with big windows.
fn portal(kit: &mut Kit) {
    const FACE: f64 = 11.7;
    let sides = PARK_SIDE.span([FACE, 27.0], [58.4, 80.0]);
    let middle = PARK_SIDE.span([FACE - 0.7, 27.0], [62.9, 75.5]);
    let b = &mut kit.body;
    b.extrude(&sides, 0.0, 17.2, TAUPE, FLAT);
    b.extrude(&middle, 0.0, 18.7, TAUPE, FLAT);
    cornice(b, &sides, [16.6, 17.25], 0.35, PIER);
    cornice(b, &middle, [17.7, 18.2], 0.35, TAUPE);
    cornice(b, &middle, [18.2, 18.75], 0.75, PIER);
    kit.solid(&middle);
    let f = &mut kit.fine;
    let wall = PARK_SIDE.wall([FACE - 0.7, 75.5], [FACE - 0.7, 62.9]);
    let center = wall.length() / 2.0;
    let mut pane = |shape: &[[f64; 2]], out: f64, finish: Finish| {
        let [x, z] = wall.at(center, out);
        f.pane(shape, [x, 0.0, z], wall.facing(), finish);
    };
    pane(&arch(9.2, [0.0, 3.6], 0.9), 0.03, SHOPS);
    pane(&arch(9.2, [6.0, 8.9], 0.9), 0.03, SHADE);
    pane(&arch(9.2, [11.4, 14.4], 0.9), 0.03, SHADE);
    pane(
        &[[-4.6, 10.0], [4.6, 10.0], [4.6, 11.1], [-4.6, 11.1]],
        0.03,
        GLOW,
    );
    for y in [6.3, 11.7] {
        for a in [-2.3, 2.3] {
            sheet(f, wall, center + a, y, [2.7, 2.5], 0.05, HOMES);
            let bars = [
                [[center + a, y], [center + a, y + 2.5]],
                [[center + a - 1.35, y + 1.2], [center + a + 1.35, y + 1.2]],
            ];
            marks(f, wall, 0.07, &bars, 0.1, DARK);
        }
    }
    for a in [0.8, wall.length() - 0.8] {
        let pier = rect(wall.at(a, 0.2), [0.5, 1.6], wall.facing());
        f.extrude(&pier, 0.0, 17.6, PIER, PIER);
    }
    // The rays and the figure.
    let mut rays: Vec<_> = [-4.3, -3.3, -2.2, -1.1, 1.1, 2.2, 3.3, 4.3]
        .map(|u: f64| [[center + u * 0.35, 10.05], [center + u, 11.05]])
        .to_vec();
    rays.extend([10.0, 11.1].map(|y| [[center - 4.6, y], [center + 4.6, y]]));
    marks(f, wall, 0.06, &rays, 0.13, PIER);
    let figure = [
        [[center - 0.5, 9.9], [center - 0.22, 4.9]],
        [[center + 0.5, 9.9], [center + 0.22, 4.9]],
        [[center - 0.75, 10.1], [center + 0.75, 10.1]],
        [[center - 1.7, 4.9], [center + 1.7, 4.9]],
    ];
    marks(f, wall, 0.28, &figure, 0.3, PIER);
    marks(f, wall, 0.3, &[[[center, 9.8], [center, 4.2]]], 0.24, GILT);
    let [x, z] = wall.at(center, 0.3);
    f.pane(
        &circle([0.0, 10.75], 0.42, 10),
        [x, 0.0, z],
        wall.facing(),
        GILT,
    );
    let [x, z] = wall.at(center, 0.14);
    f.extrude(
        &rect([x, z], [0.26, 0.5], wall.facing()),
        4.4,
        10.6,
        PIER,
        PIER,
    );
    let [x, z] = wall.at(center, 0.02);
    f.weighted_letters([x, 15.75, z], wall.facing(), "DEFOREST", 1.15, 0.16, LETTER);
    for run in [[80.0, 75.5], [62.9, 58.4]] {
        let wall = PARK_SIDE.wall([FACE, run[0]], [FACE, run[1]]);
        let f = &mut kit.fine;
        windows(f, wall, &[2.25], &[6.1, 9.4, 13.3], [3.1, 2.4], LOOK);
        rails(f, wall, &[2.25], &[6.05, 9.35], 3.4);
        shops(f, wall, [0.3, 4.2], 4.4, 1, TAUPE);
    }
}

fn terraces(kit: &mut Kit) {
    const WEST: f64 = 3.6;
    const EAST: f64 = 35.4;
    for &row in LONG_ROW {
        let [from, to] = row.0;
        let face = NORTH.wall([WEST, to], [WEST, from]);
        house(kit, &NORTH.span([WEST, EAST], [from, to]), face, row);
        let back = NORTH.wall([EAST, from], [EAST, to]);
        let middles = bays(
            [0.4, back.length() - 0.4],
            (back.length() / 5.2).round() as usize,
        );
        windows(
            &mut kit.fine,
            back,
            &middles,
            &[3.4, 6.7, 9.9, 13.1],
            [1.7, 1.9],
            LOOK,
        );
    }
    let end = NORTH.wall([WEST, -228.0], [EAST, -228.0]);
    let f = &mut kit.fine;
    windows(
        f,
        end,
        &bays([0.6, 31.2], 6),
        &[6.7, 9.9, 13.1],
        [2.0, 2.1],
        LOOK,
    );
    shops(f, end, [0.6, 31.2], 4.6, 5, WHITE);
    kit.solid(&NORTH.span([WEST, EAST], [-228.0, -128.0]));
    corner(kit, [WEST, EAST]);
}

/// The corner on Tatum Lane: umber walls with clay-red windows over white
/// shop piers, and where the walls meet three round terraces, red within,
/// one over another behind iron rails.
fn corner(kit: &mut Kit, [west, east]: [f64; 2]) {
    const R: f64 = 6.2;
    const SOUTH: f64 = -98.2;
    const TOP: f64 = 16.9;
    let c = [west + R, SOUTH - R];
    // The outline with its corner rounded at `r` from the round's middle.
    let shape = |r: f64| -> Vec<[f64; 2]> {
        let mut p = vec![[west, -128.0], [east, -128.0], [east, SOUTH], [c[0], SOUTH]];
        p.extend(arc(c, r, [180.0, 270.0], 6));
        p.push([west, c[1]]);
        p.iter().map(|&q| NORTH.at(q)).collect()
    };
    let (full, core) = (shape(R), shape(2.6));
    let umber = Finish::Stucco(UMBER);
    let b = &mut kit.body;
    b.extrude(&core, 0.0, TOP, umber, FLAT);
    for (y, tall) in [(4.9, 1.7), (9.7, 0.35), (12.9, 0.35), (15.4, 1.0)] {
        b.extrude(&full, y, y + tall, umber, FLAT);
    }
    cornice(b, &full, [TOP - 0.5, TOP + 0.05], 0.5, PIER);
    // The terraces' red walls: the round one, and the two either side.
    let mut red = arc(c, 2.8, [180.0, 270.0], 6);
    red.extend(arc(c, 2.4, [270.0, 180.0], 6));
    let red: Vec<[f64; 2]> = red.iter().map(|&q| NORTH.at(q)).collect();
    b.extrude(&red, 6.6, 15.4, RED_CLAY, FLAT);
    for (x, z) in [
        ([c[0] - 0.15, c[0] + 0.1], [c[1] + 2.4, SOUTH - 0.05]),
        ([west + 0.05, c[0] - 2.4], [c[1] - 0.1, c[1] + 0.15]),
    ] {
        b.extrude(&NORTH.span(x, z), 6.6, 15.4, RED_CLAY, FLAT);
    }
    kit.solid(&core);
    let edge: Vec<[f64; 2]> = arc(c, R - 0.15, [180.0, 270.0], 6)
        .iter()
        .map(|&q| NORTH.at(q))
        .collect();
    let f = &mut kit.fine;
    for floor in [6.6, 10.05, 13.25] {
        for w in edge.windows(2) {
            for up in [0.12, 1.0] {
                f.bar(
                    [w[0][0], floor + up, w[0][1]],
                    [w[1][0], floor + up, w[1][1]],
                    0.07,
                    DARK,
                );
            }
            for t in [0.0, 0.33, 0.67] {
                let [x, z] = [0, 1].map(|k| w[0][k] + (w[1][k] - w[0][k]) * t);
                f.bar([x, floor, z], [x, floor + 1.0, z], 0.05, DARK);
            }
        }
        for k in [2, 4] {
            let [x, z] = edge[k];
            let head = if floor < 7.0 {
                9.7
            } else if floor < 11.0 {
                12.9
            } else {
                15.4
            };
            f.bar([x, floor, z], [x, head, z], 0.16, RED_CLAY);
        }
        // Glazed doors at the back of each terrace.
        let p = dir(225.0) * 2.83;
        let [x, z] = NORTH.at([c[0] + p.x, c[1] + p.y]);
        let door = [[-1.0, 0.0], [1.0, 0.0], [1.0, 2.3], [-1.0, 2.3]];
        f.pane(&door, [x, floor, z], 225.0, HOMES);
    }
    // The way into the corner shop, between two white piers.
    for q in [[c[0], SOUTH - 0.5], [west + 0.5, c[1]]] {
        let pier = rect(NORTH.at(q), [1.0, 1.0], 0.0);
        f.extrude(&pier, 0.0, 4.9, WHITE, WHITE);
    }
    let p = dir(225.0) * 2.63;
    let [x, z] = NORTH.at([c[0] + p.x, c[1] + p.y]);
    f.pane(
        &[[-1.0, 0.0], [1.0, 0.0], [1.0, 4.2], [-1.0, 4.2]],
        [x, 0.0, z],
        225.0,
        SHOPS,
    );

    let look = Look {
        surround: RED_CLAY,
        glass: HOMES,
        bars: WHITE,
    };
    let sides: [(Wall, usize); 3] = [
        (NORTH.wall([east, SOUTH], [c[0], SOUTH]), 5),
        (NORTH.wall([west, c[1]], [west, -128.0]), 5),
        (NORTH.wall([east, -128.0], [east, SOUTH]), 5),
    ];
    for (wall, count) in sides {
        let long = wall.length();
        let middles = bays([0.8, long - 0.8], count);
        windows(f, wall, &middles, &[7.3, 10.4, 13.2], [1.9, 2.0], look);
        shops(f, wall, [0.6, long - 0.6], 4.8, count - 1, WHITE);
    }
}
