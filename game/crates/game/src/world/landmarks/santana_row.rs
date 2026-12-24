//! Santana Row's big block between Winchester Boulevard and the Row, a rim
//! of four-storey houses in the colors of a European street round taller
//! ones in its court: yellow stucco on the rounded corner of Olin Avenue,
//! open in two rows of arches over a stone restaurant front; a pale tower
//! with a tiled roof beside it, another across the far corner; and on the
//! Row a front of tall green-framed glass opposite the park. Sources as in
//! `santana_row_parts.rs` (ways 142697830 and 366238281 and their parts).
//! The colors of the fronts no photograph shows are their neighbours'.

use super::kit::{arc, arch, rect, Finish, Kit, Room, Shapes};
use super::office_walls::Wall;
use super::santana_row_parts::{
    bays, cornice, house, marks, rails, sheet, shops, walls, windows, House, Look, Plot, CLAY,
    CREAM, DARK, EAVES, FLAT, HOMES, MAUVE, PEACH, SAGE, SHOPS, SLATE, TAUPE, TILE, WHITE, YELLOW,
};
use super::{Landmark, Replace};
use crate::world::buildings::Kind;

pub const SANTANA_ROW: Landmark = Landmark {
    name: "Santana Row",
    at: (37.319960, -121.949836),
    replaces: &[Replace::Containing(37.319875, -121.949011)],
    bounds: [[-14.0, -3.0, -62.0], [160.0, 28.0, 80.0]],
    build,
};

/// The block's other two sides, on the Row and on Olsen Drive.
pub const ROW_SIDE: Landmark = Landmark {
    name: "Santana Row, the side on the park",
    at: (37.319960, -121.949836),
    replaces: &[Replace::Containing(37.319875, -121.949011)],
    bounds: [[-14.0, -3.0, -62.0], [160.0, 28.0, 80.0]],
    build: row_side,
};

const PLOT: Plot = Plot([-180.0, 60.0]);
/// The rim's faces: west, east, north and south.
const RIM: [f64; 4] = [-188.2, -24.8, 4.0, 135.2];
const DEEP: f64 = 13.0;

const STONE: Finish = Finish::Panels {
    rgb: 0x8C7C6B,
    size: [0.45, 0.2],
    joint: 0.03,
    tone: 0.35,
};
const SHADE: Finish = Finish::Paint(0x3A3329, 0.95, 0.0);
/// The glass front's stone in bands, its dark metal, green frames and glass.
const BANDED: Finish = Finish::Panels {
    rgb: 0xB9B2A5,
    size: [50.0, 0.6],
    joint: 0.05,
    tone: 0.3,
};
const SOOT: Finish = Finish::Paint(0x4C4A47, 0.8, 0.0);
const COPPER: Finish = Finish::Paint(0x6E9A88, 0.7, 0.1);
const PANE: Finish = Finish::Glass {
    room: Room::Residence,
    tint: 0x35505A,
    floor: 3.4,
    ground: 6.2,
};
const COURT: Finish = Finish::Windows {
    kind: Kind::Apartment,
    look: 115,
    floor: 3.2,
    ground: 5.6,
};
const DINING: Finish = Finish::Glass {
    room: Room::Dining,
    tint: 0x2A2622,
    floor: 5.0,
    ground: 5.0,
};

/// Winchester Boulevard, Olin Avenue, the Row and Olsen Drive, the runs
/// from north to south or from west to east.
const BOULEVARD: &[House] = &[
    ([24.0, 47.0], SAGE, 16.2, true),
    ([47.0, 62.0], YELLOW, 17.6, true),
    ([62.0, 77.0], CLAY, 18.6, true),
    ([77.0, 95.0], CREAM, 17.2, true),
    ([95.0, 122.2], SLATE, 16.6, false),
];
const OLIN: &[House] = &[
    ([-175.0, -166.0], YELLOW, 17.4, true),
    ([-166.0, -157.2], SLATE, 17.0, true),
    ([-149.9, -128.0], SAGE, 16.6, true),
    ([-128.0, -106.0], CREAM, 17.4, true),
    ([-106.0, -91.0], CLAY, 17.0, false),
    ([-91.0, -77.0], CREAM, 20.2, true),
    ([-77.0, -58.0], SLATE, 16.6, false),
    ([-58.0, -37.8], YELLOW, 17.2, true),
];
const ROW: &[House] = &[
    ([4.0, 24.0], CREAM, 16.6, true),
    ([24.0, 42.0], SLATE, 16.8, true),
    ([42.0, 54.0], PEACH, 17.2, false),
    ([84.0, 100.0], MAUVE, 16.7, true),
    ([100.0, 118.0], SAGE, 16.6, false),
    ([118.0, 135.2], YELLOW, 16.9, true),
];
const OLSEN: &[House] = &[
    ([-172.0, -150.0], YELLOW, 16.8, false),
    ([-150.0, -126.0], SAGE, 16.4, false),
    ([-126.0, -102.0], CREAM, 16.4, false),
    ([-102.0, -84.0], CLAY, 19.4, false),
    ([-84.0, -60.0], SLATE, 16.0, false),
    ([-60.0, -37.8], CREAM, 16.2, false),
];

fn build(kit: &mut Kit) {
    let [west, east, north, south] = RIM;
    let court = PLOT.span([-176.0, -37.0], [north + 1.0, south - 1.0]);
    let b = &mut kit.body;
    b.extrude(&court, 0.0, 5.4, FLAT, FLAT);
    for (x, z, top) in [
        ([-170.0, -90.8], [27.0, 56.6], 23.6),
        ([-168.0, -90.6], [82.8, 112.4], 23.6),
        ([-81.8, -45.6], [82.8, 113.2], 22.2),
    ] {
        b.extrude(&PLOT.span(x, z), 5.0, top, COURT, FLAT);
    }
    // Its corners on the boulevard are cut off.
    let whole = [
        [west, 12.2],
        [-185.8, 6.4],
        [-180.0, north],
        [east, north],
        [east, south],
        [-180.6, south],
        [west, 127.6],
    ];
    kit.solid(&whole.map(|p| PLOT.at(p)));
    for &row in BOULEVARD {
        let [from, to] = row.0;
        let face = PLOT.wall([west, to], [west, from]);
        house(kit, &PLOT.span([west, west + DEEP], [from, to]), face, row);
    }
    for &row in OLIN {
        let [from, to] = row.0;
        let face = PLOT.wall([from, north], [to, north]);
        house(
            kit,
            &PLOT.span([from, to], [north, north + DEEP]),
            face,
            row,
        );
    }
    corner(kit);
    towers(kit);
}

fn row_side(kit: &mut Kit) {
    let [_, east, _, south] = RIM;
    for &row in ROW {
        let [from, to] = row.0;
        let face = PLOT.wall([east, from], [east, to]);
        house(kit, &PLOT.span([east - DEEP, east], [from, to]), face, row);
    }
    for &row in OLSEN {
        let [from, to] = row.0;
        let face = PLOT.wall([to, south], [from, south]);
        house(
            kit,
            &PLOT.span([from, to], [south - DEEP, south]),
            face,
            row,
        );
    }
    glass_front(kit);
}

/// The rounded yellow corner: a stone front, and dark loggias behind two
/// rows of arches, one under the other.
fn corner(kit: &mut Kit) {
    const TOP: f64 = 17.8;
    let round = arc([-180.0, 12.2], 8.2, [270.0, 360.0], 4);
    let mut outline: Vec<[f64; 2]> = vec![[-188.2, 24.0]];
    outline.extend(&round);
    outline.extend([[-175.0, 4.0], [-175.0, 24.0]]);
    let outline: Vec<[f64; 2]> = outline.iter().map(|&p| PLOT.at(p)).collect();
    let paint = Finish::Stucco(YELLOW);
    let b = &mut kit.body;
    b.extrude(&outline, 0.0, 5.0, STONE, FLAT);
    b.extrude(&outline, 5.0, TOP, paint, FLAT);
    cornice(b, &outline, [4.8, 5.2], 0.25, WHITE);
    cornice(b, &outline, [TOP - 0.4, TOP + 0.05], 0.5, paint);
    cornice(b, &outline, [9.6, 9.8], 0.12, paint);
    let f = &mut kit.fine;
    let sides = walls(&outline);
    for &wall in &sides[1..5] {
        let facing = wall.facing();
        let middle = wall.length() / 2.0;
        let mut hole = |shape: &[[f64; 2]], out: f64, finish: Finish| {
            let [x, z] = wall.at(middle, out);
            f.pane(shape, [x, 0.0, z], facing, finish);
        };
        hole(&arch(2.75, [5.7, 7.7], 1.3), 0.03, SHADE);
        hole(&arch(2.1, [10.7, 14.4], 1.05), 0.03, SHADE);
        sheet(f, wall, middle, 0.4, [2.9, 3.9], 0.03, DINING);
        let rail = |y: f64, half: f64| {
            let mut lines = vec![[[middle - half, y + 1.0], [middle + half, y + 1.0]]];
            lines.extend((0..=5).map(|k| {
                let a = middle - half + half * 0.4 * f64::from(k);
                [[a, y], [a, y + 1.0]]
            }));
            lines
        };
        marks(f, wall, 0.06, &rail(5.7, 1.35), 0.07, DARK);
        marks(f, wall, 0.06, &rail(10.7, 1.02), 0.07, DARK);
        // The floor between the two storeys the upper arches open on.
        marks(
            f,
            wall,
            0.05,
            &[[[middle - 1.0, 13.0], [middle + 1.0, 13.0]]],
            0.4,
            paint,
        );
    }
    // The straight run of the corner's front on the boulevard.
    let wall = sides[0];
    let look = Look {
        surround: WHITE,
        glass: HOMES,
        bars: DARK,
    };
    let middles = bays([0.4, 11.6], 3);
    windows(f, wall, &middles, &[6.7, 9.9, 13.1], [2.1, 2.1], look);
    rails(f, wall, &middles, &[9.85], 2.6);
    sheet(f, wall, 6.0, 0.8, [10.0, 3.0], 0.05, DINING);
    marks(
        f,
        wall,
        0.07,
        &[[[1.0, 2.6], [11.0, 2.6]], [[6.0, 0.8], [6.0, 3.8]]],
        0.12,
        DARK,
    );
}

/// The pale tower on the avenue, with a tiled roof over small arches, and
/// the one set across the corner of the boulevard and Olsen Drive.
fn towers(kit: &mut Kit) {
    let paint = Finish::Stucco(CREAM);
    let slim = PLOT.span([-157.2, -149.9], [3.0, 17.0]);
    let b = &mut kit.body;
    b.extrude(&slim, 0.0, 19.6, paint, FLAT);
    b.extrude(
        &PLOT.span([-158.0, -149.1], [2.2, 17.8]),
        19.6,
        19.9,
        EAVES,
        EAVES,
    );
    let middle = PLOT.at([-153.55, 10.0]);
    b.roof(middle, [15.6, 8.9], 0.0, [19.9, 21.6], true, [TILE, EAVES]);
    let far = PLOT.at([-180.6, 127.6]);
    let square = rect(far, [11.0, 11.0], 45.0);
    b.extrude(&square, 0.0, 18.8, paint, FLAT);
    b.extrude(&rect(far, [12.8, 12.8], 45.0), 18.8, 19.1, EAVES, EAVES);
    b.roof(far, [12.81, 12.8], 45.0, [19.1, 21.5], true, [TILE, EAVES]);
    let f = &mut kit.fine;
    let front = walls(&slim)[0];
    for a in [1.7, 3.65, 5.6] {
        let [x, z] = front.at(a, 0.03);
        f.pane(
            &arch(1.2, [16.2, 18.0], 0.6),
            [x, 0.0, z],
            front.facing(),
            SHADE,
        );
    }
    let look = Look {
        surround: WHITE,
        glass: HOMES,
        bars: DARK,
    };
    windows(f, front, &[3.65], &[6.7, 9.9, 13.1], [2.4, 2.1], look);
    rails(f, front, &[3.65], &[6.65, 9.85, 13.05], 3.0);
    sheet(f, front, 3.65, 0.0, [4.6, 4.2], 0.05, SHOPS);
    // `rect` runs clockwise from its near left corner; the two sides that
    // look out over the corner are drawn.
    for (a, b) in [(2, 3), (3, 0)] {
        let origin = PLOT.0;
        let back = |p: [f64; 2]| [p[0] + origin[0], p[1] + origin[1]];
        let wall = PLOT.wall(back(square[a]), back(square[b]));
        let middles = bays([0.6, 10.4], 3);
        windows(f, wall, &middles, &[6.7, 9.9, 13.1], [1.8, 2.1], look);
        shops(f, wall, [0.8, 10.2], 4.6, 2, TAUPE);
        for &a in &middles {
            let [x, z] = wall.at(a, 0.03);
            f.pane(
                &arch(1.5, [16.2, 17.4], 0.75),
                [x, 0.0, z],
                wall.facing(),
                SHADE,
            );
        }
    }
}

/// The middle of the block on the Row, opposite the park: banded stone
/// piers round tall green-framed windows, and between them, higher, one
/// great arched window over an arch that leads through to the court.
fn glass_front(kit: &mut Kit) {
    const SIDE: [f64; 2] = [54.0, 84.0];
    const RISE: [f64; 2] = [62.4, 75.8];
    let [_, east, _, _] = RIM;
    let [left, right] =
        [[SIDE[0], RISE[0]], [RISE[1], SIDE[1]]].map(|z| PLOT.span([east - DEEP, east + 0.3], z));
    let high = PLOT.span([east - DEEP, east + 0.7], RISE);
    let b = &mut kit.body;
    for (outline, top) in [(&left, 17.6), (&right, 17.6), (&high, 19.9)] {
        b.extrude(outline, 0.0, top, BANDED, FLAT);
        cornice(b, outline, [top - 0.75, top - 0.35], 0.35, SOOT);
        cornice(b, outline, [top - 0.35, top + 0.05], 0.9, SOOT);
    }
    for outline in [&left, &right, &high] {
        kit.solid(outline);
    }
    let f = &mut kit.fine;
    let lights = |f: &mut Shapes, wall: Wall, a: f64, w: f64, spans: &[[f64; 2]], rise: f64| {
        let mut bars = Vec::new();
        for &[from, to] in spans {
            sheet(f, wall, a, from, [w, to - from], 0.03, PANE);
            for k in 0..=3 {
                let u = a - w / 2.0 + w * f64::from(k) / 3.0;
                bars.push([[u, from], [u, to]]);
            }
            for y in [from, (from + to) / 2.0, to] {
                bars.push([[a - w / 2.0, y], [a + w / 2.0, y]]);
            }
        }
        let top = spans[spans.len() - 1][1];
        let [x, z] = wall.at(a, 0.03);
        f.pane(&arch(w, [top, top], rise), [x, 0.0, z], wall.facing(), PANE);
        bars.push([[a, top], [a, top + rise]]);
        marks(f, wall, 0.05, &bars, 0.17, COPPER);
    };
    let storeys = [[6.4, 8.9], [9.9, 12.2], [13.2, 14.9]];
    for [from, to] in [[SIDE[0], RISE[0]], [RISE[1], SIDE[1]]] {
        let wall = PLOT.wall([east + 0.3, from], [east + 0.3, to]);
        for a in bays([0.4, wall.length() - 0.4], 2) {
            lights(f, wall, a, 2.7, &storeys, 1.0);
        }
        let mut signs = Vec::new();
        for y in [9.4, 12.7] {
            signs.push([[0.6, y], [wall.length() - 0.6, y]]);
        }
        marks(f, wall, 0.04, &signs, 0.45, SOOT);
        shops(f, wall, [0.3, wall.length() - 0.3], 5.0, 2, BANDED);
    }
    let wall = PLOT.wall([east + 0.7, RISE[0]], [east + 0.7, RISE[1]]);
    let middle = wall.length() / 2.0;
    let [x, z] = wall.at(middle, 0.03);
    f.pane(
        &arch(9.4, [0.0, 3.6], 4.4),
        [x, 0.0, z],
        wall.facing(),
        SOOT,
    );
    let [x, z] = wall.at(middle, 0.05);
    f.pane(
        &arch(8.2, [0.0, 3.6], 3.9),
        [x, 0.0, z],
        wall.facing(),
        SHADE,
    );
    let mut great = vec![[[middle - 4.5, 9.0], [middle + 4.5, 9.0]]];
    great.extend([11.4, 13.4, 15.3].map(|y| [[middle - 4.5, y], [middle + 4.5, y]]));
    great
        .extend([-4.5, -2.7, -0.9, 0.9, 2.7, 4.5].map(|u| [[middle + u, 9.0], [middle + u, 15.6]]));
    great.extend([-2.7, -0.9, 0.9, 2.7].map(|u| [[middle + u, 15.3], [middle + u * 0.9, 17.6]]));
    let [x, z] = wall.at(middle, 0.03);
    f.pane(
        &arch(9.2, [9.0, 15.3], 2.9),
        [x, 0.0, z],
        wall.facing(),
        PANE,
    );
    marks(f, wall, 0.05, &great, 0.17, COPPER);
    // Two iron balconies before it, the upper one round.
    rails(f, wall, &[middle], &[10.0], 7.0);
    let [x, z] = wall.at(middle, 0.0);
    let round = arc([x, z], 3.4, [wall.facing() - 90.0, wall.facing() + 90.0], 8);
    f.extrude(&round, 12.9, 13.3, SOOT, SOOT);
    for w in round.windows(2) {
        f.bar(
            [w[0][0], 14.3, w[0][1]],
            [w[1][0], 14.3, w[1][1]],
            0.08,
            DARK,
        );
        f.bar(
            [w[0][0], 13.2, w[0][1]],
            [w[0][0], 14.3, w[0][1]],
            0.07,
            DARK,
        );
    }
}
