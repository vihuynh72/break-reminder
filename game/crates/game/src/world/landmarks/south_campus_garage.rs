//! San José State University's South Campus Garage (2021) at South Tenth
//! Street and East Alma Avenue: four open levels of concrete decks behind
//! a skin of dark grey metal louvers, crossed along Tenth Street by a wave
//! of blue panels with gold ones here and there; a tall blue portal over
//! the Tenth Street entrance framing gold and blue zigzags over the
//! letters "SJSU"; blue stair towers with a strip of glass at its corners;
//! banners on Alma Avenue; light poles on the roof; and the ramp down its
//! east side.
//!
//! Sources: the outline is OpenStreetMap's (way 956530357; © OpenStreetMap
//! contributors, ODbL), four levels and the external ramp also from the
//! university's parking pages and the designer's; the roof's light poles
//! from USGS aerial imagery (NAIP, public domain). The skin, panels,
//! portal, towers and banners are by eye from the designer's photograph and
//! photographs on Wikimedia Commons ("SJSU garage in Spartan Keyes, San
//! Jose", "SJSU Sports Complex Parking Garage"), for shape and color only.

use super::kit::{dir, inset, rect, Finish, Kit, Room, Shapes};
use super::{Landmark, Replace};

pub const SOUTH_CAMPUS_GARAGE: Landmark = Landmark {
    name: "South Campus Garage",
    // The corner at Tenth Street and Alma Avenue.
    at: (37.3201136, -121.8655292),
    replaces: &[Replace::Named("South Campus Garage - SJSU")],
    bounds: [[-62.0, -1.5, -152.0], [92.0, 20.0, 5.0]],
    build,
};

/// The bearing of the Tenth Street face, southward.
const AXIS: f64 = 149.57;
/// The decks' tops, from the ground to the roof.
const DECKS: [f64; 4] = [0.0, 3.35, 6.7, 10.05];
/// The decks' length along Tenth Street, northward, and their depth back
/// from it; the ramp's width beyond them and where it reaches the ground.
const LENGTH: f64 = 111.4;
const DEPTH: f64 = 94.5;
const RAMP: f64 = 9.0;
const RAMP_FOOT: f64 = -24.4;

/// Concrete painted dark grey, as the decks' edges are.
const PARAPET: Finish = Finish::Paint(0x5E6367, 0.8, 0.1);
const CONCRETE: Finish = Finish::Paint(0x9A968F, 0.9, 0.0);
const INSIDE: Finish = Finish::Paint(0x33373A, 0.9, 0.0);
const ROOF: Finish = Finish::Paint(0xA9A69F, 0.9, 0.0);
/// The skin of louvers.
const LOUVERS: Finish = Finish::Slats(0x50565B, 0.5, 0.4);
const BLUE: Finish = Finish::Paint(0x1F5BA8, 0.5, 0.3);
const WAVE: Finish = Finish::Paint(0x2A66BE, 0.65, 0.15);
const GOLD: Finish = Finish::Paint(0xE3A82B, 0.6, 0.1);
/// The stair towers' glass, onto their flights, a deck's height apart.
const GLASS: Finish = Finish::Glass {
    room: Room::Stair,
    tint: 0x2C3943,
    floor: 3.35,
    ground: 3.35,
};
const STEEL: Finish = Finish::Paint(0x8A9095, 0.5, 0.5);
const WHITE: Finish = Finish::Paint(0xECECE8, 0.6, 0.0);

/// A point `a` m back from the Tenth Street face and `b` m along it from
/// the Alma Avenue corner, southward (so negative toward the north end).
fn at(a: f64, b: f64) -> [f64; 2] {
    let p = dir(AXIS - 90.0) * a + dir(AXIS) * b;
    [p.x, p.y]
}

/// The outline from `a[0]` to `a[1]` back and `b[0]` to `b[1]` along.
fn block(a: [f64; 2], b: [f64; 2]) -> Vec<[f64; 2]> {
    let middle = at((a[0] + a[1]) / 2.0, (b[0] + b[1]) / 2.0);
    rect(middle, [(b[1] - b[0]).abs(), (a[1] - a[0]).abs()], AXIS)
}

fn build(kit: &mut Kit) {
    let decks = block([0.0, DEPTH], [-LENGTH, 0.0]);
    kit.solid(&decks);
    let b = &mut kit.body;
    // The dark inside behind the openings, the roof deck over it.
    b.extrude(&inset(&decks, 0.8), 0.0, DECKS[3], INSIDE, ROOF);
    // A parapet round every deck, the roof's included.
    for &y in &DECKS[1..] {
        b.extrude(&decks, y - 0.4, y + 1.1, PARAPET, ROOF);
    }
    b.extrude(&decks, 0.0, 0.5, PARAPET, PARAPET);
    columns(&mut kit.fine, &decks);
    ramp(kit);
    skin(kit);
    portal(kit);
    for corner in [[-1.0, -LENGTH + 1.0], [-1.0, -5.0], [DEPTH - 7.0, -5.0]] {
        tower(kit, corner);
    }
    banners(&mut kit.body);
    // Light poles on the roof in rows.
    for a in [12.0, 30.0, 48.0, 66.0, 84.0] {
        for k in 0..5 {
            let [x, z] = at(a, -100.0 + 22.0 * f64::from(k));
            let top = DECKS[3] + 7.5;
            kit.fine.bar([x, DECKS[3], z], [x, top, z], 0.2, STEEL);
            kit.fine
                .bar([x - 0.6, top, z], [x + 0.6, top, z], 0.25, STEEL);
        }
    }
}

/// Columns about 9 m apart round the outside, up to the roof's parapet.
fn columns(f: &mut Shapes, outline: &[[f64; 2]]) {
    let n = outline.len();
    for k in 0..n {
        let line = [outline[k], outline[(k + 1) % n]];
        for [x, z] in super::kit::stations(&line, 9.0) {
            f.extrude(
                &rect([x, z], [0.6, 0.6], AXIS),
                0.0,
                DECKS[3] + 1.1,
                CONCRETE,
                CONCRETE,
            );
        }
    }
}

/// The ramp down the east side from the roof at the north end to the
/// ground, with a parapet on its outer edge, on columns.
fn ramp(kit: &mut Kit) {
    let (inner, outer) = (DEPTH, DEPTH + RAMP);
    let deck = block([inner, outer], [-LENGTH, RAMP_FOOT]);
    // Rising toward the north end.
    let north = AXIS + 180.0;
    kit.body.slab(&deck, [0.2, DECKS[3]], north, 0.8, PARAPET);
    let edge = block([outer - 0.3, outer], [-LENGTH, RAMP_FOOT]);
    kit.body
        .slab(&edge, [1.1, DECKS[3] + 1.1], north, 1.5, PARAPET);
    kit.solid(&block([inner, outer], [-LENGTH, RAMP_FOOT]));
    let height = |b: f64| 0.2 + (DECKS[3] - 0.2) * (b - RAMP_FOOT) / (-LENGTH - RAMP_FOOT);
    let mut b = RAMP_FOOT - 9.0;
    while b > -LENGTH {
        for a in [inner + 0.6, outer - 0.6] {
            let [x, z] = at(a, b);
            kit.fine.extrude(
                &rect([x, z], [0.6, 0.6], AXIS),
                0.0,
                height(b) - 0.8,
                PARAPET,
                PARAPET,
            );
        }
        b -= 9.0;
    }
}

/// The skin of louvers over the upper levels, open at the portal, at two
/// bays along Tenth Street and where the banners hang on Alma Avenue, and
/// the wave of blue panels with gold ones along Tenth Street.
fn skin(kit: &mut Kit) {
    let (low, high) = (DECKS[1] - 0.35, DECKS[3] + 1.15);
    let tenth = [[-104.4, -82.7], [-57.3, -42.0], [-34.0, -5.0]];
    for b in tenth {
        let skin = block([-0.35, -0.2], b);
        kit.body.extrude(&skin, low, high, LOUVERS, LOUVERS);
    }
    let alma = block([5.0, 57.0], [0.2, 0.35]);
    kit.body.extrude(&alma, low, high, LOUVERS, LOUVERS);
    let north = block([5.0, DEPTH - 1.0], [-LENGTH - 0.35, -LENGTH - 0.2]);
    kit.body.extrude(&north, low, high, LOUVERS, LOUVERS);
    let width = 3.6;
    for [from, to] in tenth {
        let mut b = from + 0.2;
        while b + width <= to {
            // The wave rises and falls along the street.
            let middle = b + width / 2.0;
            let crest = 4.6 + 2.4 * (1.0 + (middle / 9.0).sin());
            let k = ((middle - from) / width) as usize;
            let panel = block([-0.5, -0.38], [b, b + width - 0.2]);
            kit.body
                .extrude(&panel, crest - 0.8, crest + 0.8, WAVE, WAVE);
            if k % 3 == 0 && crest + 2.6 < high {
                kit.body
                    .extrude(&panel, crest + 1.0, crest + 2.4, WAVE, WAVE);
            }
            if k % 4 == 1 {
                let y = if crest > 7.0 {
                    crest - 2.0
                } else {
                    crest + 1.7
                };
                let gold = block([-0.52, -0.4], [b + 0.6, b + width - 0.8]);
                kit.body.extrude(&gold, y, y + 0.7, GOLD, GOLD);
            }
            b += width;
        }
    }
}

/// The portal over the Tenth Street entrance: a blue frame to above the
/// roof, filled with a blue panel crossed by gold and blue zigzags, and
/// "SJSU" over the entrance.
fn portal(kit: &mut Kit) {
    let [from, to] = [-82.0, -58.0];
    let top = DECKS[3] + 2.6;
    for b in [from, to] {
        let post = block([-1.2, 0.2], [b - 0.7, b + 0.7]);
        kit.body.extrude(&post, 0.0, top, BLUE, BLUE);
    }
    kit.body
        .extrude(&block([-1.2, 0.2], [from, to]), top - 1.4, top, BLUE, BLUE);
    kit.body.extrude(
        &block([-0.7, -0.5], [from + 0.7, to - 0.7]),
        2.9,
        top - 1.4,
        BLUE,
        BLUE,
    );
    // Zigzags across the panel, gold over blue.
    let zig = |points: &[[f64; 2]], finish: Finish, f: &mut Shapes| {
        for w in points.windows(2) {
            let ([ba, ya], [bb, yb]) = (w[0], w[1]);
            let (pa, pb) = (at(-0.8, ba), at(-0.8, bb));
            f.bar([pa[0], ya, pa[1]], [pb[0], yb, pb[1]], 0.9, finish);
        }
    };
    zig(
        &[
            [-80.0, 8.0],
            [-74.5, 11.4],
            [-69.0, 7.4],
            [-63.5, 11.4],
            [-60.0, 9.0],
        ],
        GOLD,
        &mut kit.fine,
    );
    zig(
        &[[-80.0, 11.0], [-75.0, 7.6], [-70.0, 10.8], [-64.0, 7.0]],
        Finish::Paint(0x5E8FD0, 0.5, 0.3),
        &mut kit.fine,
    );
    let [x, z] = at(-0.75, (from + to) / 2.0);
    kit.fine
        .letters([x, 3.4, z], AXIS + 90.0, "SJSU", 2.8, GOLD);
}

/// A stair tower 6 m square clad in blue from `[a, b]` back and along,
/// rising above the roof, with a strip of glass up its west and south
/// faces crossed by white mullions.
fn tower(kit: &mut Kit, [a, b]: [f64; 2]) {
    let walls = block([a, a + 6.0], [b, b + 6.0]);
    let top = DECKS[3] + 3.6;
    kit.body.extrude(&walls, 0.0, top, BLUE, BLUE);
    kit.body
        .extrude(&inset(&walls, -0.3), top - 0.2, top + 0.4, BLUE, BLUE);
    let (am, bm) = (a + 3.0, b + 3.0);
    for strip in [
        block([a - 0.1, a], [bm - 0.9, bm + 0.9]),
        block([am - 0.9, am + 0.9], [b + 6.0, b + 6.1]),
    ] {
        kit.body.extrude(&strip, 0.8, top - 0.8, GLASS, GLASS);
        for k in 1..5 {
            let y = 0.8 + (top - 1.6) * f64::from(k) / 5.0;
            kit.fine
                .extrude(&inset(&strip, -0.04), y, y + 0.12, WHITE, WHITE);
        }
    }
    kit.solid(&walls);
}

/// Banners for the university's events over the openings toward the east
/// end of the Alma Avenue face.
fn banners(b: &mut Shapes) {
    for (a, finish) in [(58.0, BLUE), (68.0, GOLD), (78.0, BLUE)] {
        let banner = block([a, a + 8.0], [0.3, 0.45]);
        b.extrude(&banner, 3.6, DECKS[3] - 0.6, finish, finish);
    }
}
