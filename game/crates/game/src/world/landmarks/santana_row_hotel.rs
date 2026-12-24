//! The hotel on Santana Row and the building with the round towers across
//! the street from it. The hotel: cream walls on a rose-brown base, a sage
//! top storey in dark timbers under wide roofs of red tile, and between its
//! two wings a mauve front with a white stone arch, arcades, a balustrade
//! and a pergola. Across from it: tall shop fronts between pale piers,
//! ochre and cream storeys over them, and at both corners a round tower
//! over a round balcony under a wide shallow roof. Sources as in
//! `santana_row_parts.rs` (ways 142697829 and 142697826 and their parts).

use super::kit::{arch, dir, rect, Finish, Kit, Shapes};
use super::office_walls::Wall;
use super::santana_row_parts::{
    awnings, bays, blade, cornice, marks, rails, sheet, shops, walls, windows, Look, Plot, DARK,
    EAVES, FLAT, HOMES, IRON, SHOPS, TILE, WHITE,
};
use super::{Landmark, Replace};

pub const HOTEL: Landmark = Landmark {
    name: "Santana Row, the hotel",
    at: (37.320950, -121.948071),
    replaces: &[Replace::Containing(37.320783, -121.948689)],
    bounds: [[-68.0, -3.0, -38.0], [8.0, 34.0, 42.0]],
    build: hotel,
};

pub const ROUND_TOWERS: Landmark = Landmark {
    name: "Santana Row, the round towers",
    at: (37.320950, -121.947710),
    replaces: &[Replace::Containing(37.320905, -121.947353)],
    bounds: [[-10.0, -3.0, -40.0], [44.0, 28.0, 42.0]],
    build: round_towers,
};

const INN: Plot = Plot([-24.0, -50.0]);
const DRUMS: Plot = Plot([8.0, -50.0]);

const CREAM: Finish = Finish::Stucco(0xE3C78C);
const BASE: Finish = Finish::Stucco(0x845E5B);
const SAGE: Finish = Finish::Stucco(0xCFCFB2);
const TIMBER: Finish = Finish::Paint(0x3B4A4A, 0.8, 0.0);
const MAUVE: Finish = Finish::Stucco(0x8D7A86);
const BLACK: Finish = Finish::Paint(0x25252B, 0.95, 0.0);
const GREEN: Finish = Finish::Paint(0x1F4236, 0.95, 0.0);
const LETTER: Finish = Finish::Ink {
    rgb: 0xF1EEE4,
    under: 0x25252B,
    rough: 0.6,
    metal: 0.0,
};
const LOUVRE: Finish = Finish::Slats(0x6E5552, 0.8, 0.1);
const SHADE: Finish = Finish::Paint(0x2E2622, 0.95, 0.0);
const OCHRE: Finish = Finish::Stucco(0xD29C5A);
const PALE: Finish = Finish::Stucco(0xE4CDA6);
const PIER: Finish = Finish::Paint(0xCBCAC5, 0.8, 0.0);
const FRIEZE: Finish = Finish::Paint(0x8F989B, 0.8, 0.0);
const RUST: Finish = Finish::Paint(0x94482F, 0.8, 0.0);

/// The tops of the hotel's base, its cream storeys and its sage one.
const FOOT: f64 = 8.2;
const SILL: f64 = 22.2;
const EAVE: f64 = 25.4;

fn hotel(kit: &mut Kit) {
    let north = INN.span([-74.8, -20.3], [-84.0, -62.0]);
    let south = INN.span([-74.8, -20.3], [-35.2, -12.6]);
    let link = INN.span([-74.8, -52.0], [-62.0, -35.2]);
    let b = &mut kit.body;
    for outline in [&north, &south, &link] {
        b.extrude(outline, 0.0, FOOT, BASE, FLAT);
        b.extrude(outline, FOOT, SILL, CREAM, FLAT);
        b.extrude(outline, SILL, EAVE, SAGE, FLAT);
    }
    for ([x0, x1], [z0, z1], ridge) in [
        ([-76.3, -18.8], [-85.5, -60.5], 28.6),
        ([-76.3, -18.8], [-36.7, -11.1], 28.6),
        ([-76.3, -50.5], [-63.0, -34.0], 28.0),
    ] {
        b.extrude(
            &INN.span([x0, x1], [z0, z1]),
            EAVE,
            EAVE + 0.35,
            EAVES,
            EAVES,
        );
        let middle = INN.at([(x0 + x1) / 2.0, (z0 + z1) / 2.0]);
        let (long, wide, along) = if x1 - x0 > z1 - z0 {
            (x1 - x0, z1 - z0, 90.0)
        } else {
            (z1 - z0, x1 - x0, 0.0)
        };
        b.roof(
            middle,
            [long, wide],
            along,
            [EAVE + 0.35, ridge],
            true,
            [TILE, EAVES],
        );
    }
    for (x, z) in [
        ([-62.9, -56.4], [-68.7, -62.9]),
        ([-62.9, -53.6], [-30.7, -24.4]),
    ] {
        b.extrude(&INN.span(x, z), EAVE, 30.9, CREAM, FLAT);
    }
    for outline in [&north, &south, &link] {
        kit.solid(outline);
    }
    let f = &mut kit.fine;
    let (n, s, w) = (walls(&north), walls(&south), walls(&link));
    storeys(f, n[0], 11, true);
    storeys(f, n[1], 5, true);
    storeys(f, n[3], 4, false);
    storeys(f, s[1], 5, true);
    storeys(f, s[2], 11, true);
    storeys(f, s[3], 4, false);
    storeys(f, w[3], 6, false);
    // The base's shops under green awnings, on the Row and the avenue.
    for (wall, count) in [(n[1], 4), (s[1], 4), (s[2], 10)] {
        let run = [0.8, wall.length() - 0.8];
        shops(f, wall, run, 4.2, count, BASE);
        let middles = bays(run, count);
        windows(
            f,
            wall,
            &middles,
            &[5.1],
            [2.6, 2.2],
            Look {
                surround: BASE,
                glass: SHOPS,
                bars: DARK,
            },
        );
        awnings(f, wall, &middles, 5.9, [3.2, 1.7], GREEN);
    }
    // Louvres in the base's plain sides.
    for (wall, count) in [(n[0], 11), (n[3], 4), (s[3], 4)] {
        for a in bays([0.8, wall.length() - 0.8], count) {
            sheet(f, wall, a, 2.6, [1.7, 3.2], 0.03, LOUVRE);
        }
    }
    // The galleries over the way in at the back.
    let wall = w[3];
    for y in [14.2, 17.4] {
        f.extrude(
            &rect(wall.at(13.4, 1.0), [2.0, 25.0], wall.facing()),
            y,
            y + 0.25,
            EAVES,
            EAVES,
        );
        marks(
            f,
            wall,
            2.02,
            &[[[1.0, y + 1.3], [25.8, y + 1.3]]],
            0.09,
            IRON,
        );
    }
    f.slab(
        &rect(wall.at(13.4, 1.2), [2.4, 26.0], wall.facing()),
        [20.4, 21.3],
        wall.facing() + 180.0,
        0.2,
        TILE,
    );
    for a in bays([0.0, 26.8], 7) {
        let [x, z] = wall.at(a, 1.9);
        f.bar([x, 14.2, z], [x, 20.5, z], 0.16, EAVES);
        let [fx, fz] = wall.at(a, 0.0);
        f.bar([fx, 11.4, fz], [x, 14.2, z], 0.2, EAVES);
    }
    drum(kit);
    front(kit);
}

/// The hotel's windows on one wall: four cream storeys, every third bay a
/// pair of doors behind rails, and a band of broad sashes in the timbers
/// of the sage one.
fn storeys(s: &mut Shapes, wall: Wall, count: usize, railed: bool) {
    let look = Look {
        surround: CREAM,
        glass: HOMES,
        bars: DARK,
    };
    let middles = bays([0.8, wall.length() - 0.8], count);
    let ys = [8.9, 12.3, 15.5, 18.7];
    let doors: Vec<f64> = middles.iter().copied().skip(1).step_by(3).collect();
    let plain: Vec<f64> = middles
        .iter()
        .copied()
        .filter(|a| !doors.contains(a))
        .collect();
    windows(s, wall, &plain, &ys, [1.6, 1.9], look);
    windows(s, wall, &doors, &ys, [1.9, 2.2], look);
    if railed {
        rails(s, wall, &doors, &[12.25, 15.45, 18.65], 2.4);
    }
    let long = wall.length();
    for &a in &middles {
        sheet(
            s,
            wall,
            a,
            SILL + 0.7,
            [long / count as f64 - 1.3, 1.9],
            0.05,
            HOMES,
        );
    }
    let mut frame: Vec<_> = [SILL + 0.15, SILL + 0.62, SILL + 2.7]
        .map(|y| [[0.0, y], [long, y]])
        .to_vec();
    for k in 0..=count {
        let a = 0.8 + (long - 1.6) * k as f64 / count as f64;
        frame.push([[a, SILL], [a, EAVE]]);
    }
    frame.extend(middles.iter().map(|&a| [[a, SILL + 0.7], [a, SILL + 2.6]]));
    marks(s, wall, 0.08, &frame, 0.22, TIMBER);
}

/// The round glass room on the avenue side, under a cone.
fn drum(kit: &mut Kit) {
    let c = INN.at([-81.6, -22.6]);
    let b = &mut kit.body;
    b.turned(c, &[[7.2, 0.0], [7.2, 8.2]], 16, 0.0, SHOPS);
    b.turned(c, &[[7.9, 8.1], [7.9, 8.5]], 16, 0.0, EAVES);
    b.turned(c, &[[7.9, 8.4], [0.0, 10.9]], 16, 0.0, TILE);
    let ring: Vec<[f64; 2]> = (0..12)
        .map(|k| dir(30.0 * f64::from(k)) * 7.2)
        .map(|p| [c[0] + p.x, c[1] + p.y])
        .collect();
    kit.solid(&ring);
    for k in 0..16 {
        let p = dir(11.25 + 22.5 * f64::from(k)) * 7.2;
        let post = rect(
            [c[0] + p.x, c[1] + p.y],
            [0.35, 0.35],
            11.25 + 22.5 * f64::from(k),
        );
        kit.fine.extrude(&post, 0.0, 8.2, DARK, DARK);
    }
}

/// The mauve front between the wings on the Row.
fn front(kit: &mut Kit) {
    const TOP: f64 = 19.2;
    let outline = INN.span([-33.0, -19.9], [-62.0, -35.2]);
    let b = &mut kit.body;
    b.extrude(&outline, 0.0, TOP, MAUVE, FLAT);
    cornice(b, &outline, [TOP - 0.5, TOP + 0.05], 0.35, WHITE);
    kit.solid(&outline);
    let f = &mut kit.fine;
    let wall = walls(&outline)[1];
    let (facing, middle) = (wall.facing(), wall.length() / 2.0);
    let mut pane = |along: f64, shape: &[[f64; 2]], out: f64, finish: Finish| {
        let [x, z] = wall.at(along, out);
        f.pane(shape, [x, 0.0, z], facing, finish);
    };
    // The great arch in its white stone, and a pair of windows either side.
    pane(middle, &arch(7.2, [0.0, 4.6], 3.6), 0.03, WHITE);
    pane(middle, &arch(5.4, [0.0, 4.6], 2.7), 0.05, SHADE);
    for a in [-9.8, -7.0, 7.0, 9.8] {
        pane(middle + a, &arch(2.1, [4.2, 6.4], 1.05), 0.03, WHITE);
        pane(middle + a, &arch(1.6, [4.4, 6.4], 0.8), 0.05, HOMES);
        pane(middle + a, &arch(1.9, [0.4, 3.0], 0.2), 0.03, SHOPS);
    }
    // The arcade under the roof.
    for k in -3..=3 {
        let a = middle + 3.3 * f64::from(k);
        pane(a, &arch(3.2, [14.2, 16.6], 1.6), 0.03, WHITE);
        pane(a, &arch(2.6, [14.0, 16.6], 1.3), 0.05, MAUVE);
        pane(a, &arch(1.5, [13.9, 16.0], 0.2), 0.07, HOMES);
    }
    let look = Look {
        surround: WHITE,
        glass: HOMES,
        bars: DARK,
    };
    let sides = [-9.9, -6.6, 6.6, 9.9].map(|a| middle + a);
    windows(f, wall, &sides, &[10.0], [1.5, 2.1], look);
    rails(f, wall, &sides, &[9.95], 2.2);
    // A white balcony and a black awning over the arch.
    let balcony = rect(wall.at(middle, 0.7), [1.4, 7.4], facing);
    f.extrude(&balcony, 9.2, 9.6, WHITE, WHITE);
    f.extrude(
        &rect(wall.at(middle, 1.25), [0.25, 7.4], facing),
        9.6,
        10.6,
        WHITE,
        WHITE,
    );
    sheet(f, wall, middle, 9.6, [6.0, 3.0], 0.04, HOMES);
    awnings(f, wall, &[middle], 11.6, [7.0, 1.6], BLACK);
    awnings(f, wall, &[middle - 5.6], 3.3, [3.6, 1.3], BLACK);
    // The balustrade, and the pergola on the roof over it.
    for y in [TOP + 0.1, TOP + 1.2] {
        let rail = rect(wall.at(middle, -0.05), [0.35, 26.4], facing);
        f.extrude(&rail, y, y + 0.22, WHITE, WHITE);
    }
    let posts: Vec<_> = (0..53)
        .map(|k| 0.4 + 0.5 * f64::from(k))
        .map(|a| [[a, TOP + 0.3], [a, TOP + 1.2]])
        .collect();
    marks(f, wall, 0.06, &posts, 0.2, WHITE);
    for a in bays([3.0, 23.8], 14) {
        let ([x0, z0], [x1, z1]) = (wall.at(a, 1.1), wall.at(a, -5.0));
        f.bar([x0, 22.4, z0], [x1, 22.4, z1], 0.24, EAVES);
    }
    for out in [0.0, -4.4] {
        let ([x0, z0], [x1, z1]) = (wall.at(3.0, out), wall.at(23.8, out));
        f.bar([x0, 22.15, z0], [x1, 22.15, z1], 0.26, EAVES);
        for a in [3.4, 10.1, 16.8, 23.4] {
            let [x, z] = wall.at(a, out);
            f.bar([x, TOP, z], [x, 22.2, z], 0.3, WHITE);
        }
    }
    for a in [3.2, 23.6] {
        blade(f, wall, a, [8.6, 15.4], "HOTEL", 0.85, [BLACK, LETTER]);
    }
}

fn round_towers(kit: &mut Kit) {
    const SHOP: f64 = 9.9;
    const TOP: f64 = 18.2;
    let west = DRUMS.span([4.2, 23.0], [-82.6, -15.0]);
    let east = DRUMS.span([23.0, 47.2], [-80.4, -16.8]);
    let b = &mut kit.body;
    b.extrude(&west, 0.0, SHOP, PIER, FLAT);
    b.extrude(&west, SHOP, 13.4, OCHRE, FLAT);
    b.extrude(&west, 13.4, TOP, PALE, FLAT);
    cornice(b, &west, [SHOP - 0.9, SHOP], 0.45, FRIEZE);
    b.extrude(&east, 0.0, SHOP, PIER, FLAT);
    b.extrude(&east, SHOP, 17.6, PALE, FLAT);
    for outline in [&west, &east] {
        kit.solid(outline);
    }
    // The first two are one roof that stops short of the round towers.
    for (x, z, ridge) in [
        ([3.0, 24.4], [-76.2, -21.4], 19.6),
        ([12.2, 24.4], [-83.8, -13.8], 19.6),
        ([22.0, 48.4], [-81.6, -15.6], 19.2),
    ] {
        let b = &mut kit.body;
        let eave = ridge - 1.4;
        b.extrude(&DRUMS.span(x, z), eave - 0.2, eave, EAVES, EAVES);
        let middle = DRUMS.at([(x[0] + x[1]) / 2.0, (z[0] + z[1]) / 2.0]);
        b.roof(
            middle,
            [z[1] - z[0], x[1] - x[0]],
            0.0,
            [eave, ridge],
            true,
            [TILE, EAVES],
        );
    }
    let look = Look {
        surround: FRIEZE,
        glass: HOMES,
        bars: DARK,
    };
    let f = &mut kit.fine;
    let sides = walls(&west);
    // On the Row, the runs either side of the loggia in the middle.
    let wall = sides[3];
    for run in [[4.6, 25.6], [41.8, 62.8]] {
        glass(f, wall, run, 4);
        let middles = bays(run, 5);
        windows(f, wall, &middles, &[10.7, 14.4], [1.9, 2.5], look);
        rails(f, wall, &middles, &[14.3], 2.5);
    }
    for (wall, run, count) in [
        (sides[0], [5.0, 18.8], 3),
        (sides[2], [0.0, 13.8], 3),
        (walls(&east)[0], [0.6, 23.6], 5),
        (walls(&east)[2], [0.6, 23.6], 5),
        (walls(&east)[1], [0.6, 63.0], 11),
    ] {
        glass(f, wall, run, count);
        windows(f, wall, &bays(run, count), &[10.7, 14.4], [1.9, 2.5], look);
    }
    loggia(kit);
    for z in [-80.0, -17.6] {
        round_tower(kit, DRUMS.at([7.6, z]));
    }
}

/// Two storeys of shop glass between pale piers along part of a wall.
fn glass(s: &mut Shapes, wall: Wall, run: [f64; 2], count: usize) {
    shops(s, wall, run, 8.8, count, PIER);
    let lines = [2.9, 4.6].map(|y| [[run[0], y], [run[1], y]]);
    marks(s, wall, 0.07, &lines, 0.14, WHITE);
}

/// The middle of the front: a balcony on two storeys of glass, an ochre
/// storey with an arch, and rust-red posts under a roof of its own.
fn loggia(kit: &mut Kit) {
    let outline = DRUMS.span([2.8, 12.0], [-57.6, -41.4]);
    let b = &mut kit.body;
    b.extrude(&outline, 0.0, 9.8, PIER, FLAT);
    b.extrude(&outline, 9.8, 14.6, OCHRE, FLAT);
    b.extrude(
        &DRUMS.span([5.4, 12.0], [-57.4, -41.6]),
        14.6,
        18.6,
        RUST,
        FLAT,
    );
    cornice(b, &outline, [8.9, 9.8], 0.4, FRIEZE);
    cornice(b, &outline, [14.0, 14.7], 0.4, FRIEZE);
    b.extrude(
        &DRUMS.span([1.8, 13.0], [-58.6, -40.4]),
        18.6,
        18.9,
        EAVES,
        EAVES,
    );
    b.roof(
        DRUMS.at([7.4, -49.5]),
        [18.2, 11.2],
        0.0,
        [18.9, 20.3],
        true,
        [TILE, EAVES],
    );
    kit.solid(&outline);
    let f = &mut kit.fine;
    let wall = walls(&outline)[3];
    glass(f, wall, [0.5, 15.7], 3);
    for a in bays([0.0, 16.2], 8) {
        f.extrude(
            &rect(wall.at(a, -0.3), [0.4, 0.4], 0.0),
            14.6,
            18.6,
            RUST,
            RUST,
        );
    }
    let [x, z] = wall.at(8.1, 0.03);
    f.pane(
        &arch(3.4, [10.0, 11.8], 1.7),
        [x, 0.0, z],
        wall.facing(),
        SHADE,
    );
    let look = Look {
        surround: FRIEZE,
        glass: HOMES,
        bars: DARK,
    };
    windows(f, wall, &[2.4, 13.8], &[10.7], [2.4, 2.6], look);
    for y in [10.0, 14.75] {
        let mut rail = vec![[[0.0, y + 1.0], [16.2, y + 1.0]]];
        rail.extend(
            (0..=18)
                .map(|k| 0.9 * f64::from(k))
                .map(|a| [[a, y - 0.2], [a, y + 1.0]]),
        );
        marks(f, wall, 0.41, &rail, 0.08, IRON);
    }
}

/// A round tower on the corner: pale piers and glass, a round balcony with
/// an iron rail, two storeys of tall windows, and a wide shallow roof.
fn round_tower(kit: &mut Kit, c: [f64; 2]) {
    let b = &mut kit.body;
    b.turned(c, &[[4.7, 0.0], [4.7, 9.0]], 12, 0.0, SHOPS);
    b.turned(c, &[[4.9, 9.0], [6.2, 9.9], [6.2, 10.3]], 20, 0.0, FRIEZE);
    b.turned(c, &[[4.2, 10.3], [4.2, 20.9]], 12, 0.0, PALE);
    b.turned(c, &[[4.45, 16.4], [4.45, 16.8]], 12, 0.0, FRIEZE);
    b.turned(c, &[[4.4, 20.4], [5.6, 21.0], [5.6, 21.25]], 20, 0.0, EAVES);
    b.turned(c, &[[5.6, 21.2], [0.0, 22.2]], 20, 0.0, TILE);
    let ring: Vec<[f64; 2]> = (0..12)
        .map(|k| dir(15.0 + 30.0 * f64::from(k)) * 5.0)
        .map(|p| [c[0] + p.x, c[1] + p.y])
        .collect();
    kit.solid(&ring);
    let f = &mut kit.fine;
    for k in 0..12 {
        let at = 30.0 * f64::from(k);
        let post = dir(at + 15.0) * 4.75;
        let post = rect([c[0] + post.x, c[1] + post.y], [0.7, 0.9], at + 15.0);
        f.extrude(&post, 0.0, 9.0, PIER, PIER);
        // Toward the street, not into the building.
        if (45.0..=135.0).contains(&at) {
            continue;
        }
        let half = 15.0_f64.to_radians().sin() * 4.2;
        let face = 15.0_f64.to_radians().cos() * 4.2;
        for (y, tall, out, w) in [(10.5, 5.4, 0.03, 0.72), (17.4, 2.5, 0.03, 0.38)] {
            let p = dir(at) * (face + out);
            let at3 = [c[0] + p.x, y, c[1] + p.y];
            let w = half * w;
            f.pane(
                &[[-w, 0.0], [w, 0.0], [w, tall], [-w, tall]],
                at3,
                at,
                HOMES,
            );
            let p = dir(at) * (face + out + 0.02);
            let mut bars = vec![
                [[0.0, 0.0], [0.0, tall]],
                [[-w, tall * 0.5], [w, tall * 0.5]],
            ];
            if tall > 3.0 {
                bars.push([[-w, tall * 0.25], [w, tall * 0.25]]);
                bars.push([[-w, tall * 0.75], [w, tall * 0.75]]);
            }
            f.strokes([c[0] + p.x, y, c[1] + p.y], at, &bars, 0.12, DARK);
        }
    }
    for k in 0..20 {
        let (a, b) = (18.0 * f64::from(k) + 9.0, 18.0 * f64::from(k) + 27.0);
        let ([p, q], up) = ([a, b].map(|b| dir(b) * 6.1), 11.4);
        f.bar(
            [c[0] + p.x, up, c[1] + p.y],
            [c[0] + q.x, up, c[1] + q.y],
            0.1,
            DARK,
        );
        f.bar(
            [c[0] + p.x, 10.3, c[1] + p.y],
            [c[0] + p.x, up, c[1] + p.y],
            0.08,
            DARK,
        );
    }
}
