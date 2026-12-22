//! The corner of Jackson and North 5th Streets, the heart of Japantown: a
//! pair of blossom signs on white posts either side of Jackson Street, the
//! tall bent lantern, the pioneers' standing stone and the curved granite
//! wall by it, and the shops behind them, low and white with bright
//! awnings, then brick under a tiled roof.
//!
//! Sources: the shops' outline and height (8.4 m) are Santa Clara County's.
//! Where the signs, the lantern and the shops' fronts stand and how tall
//! they are is measured on two photographs of the corner on Wikimedia
//! Commons (category "Japantown, San Jose, California"), good to about a
//! tenth. The rest is by eye from photographs there and on
//! japantownsanjose.org/landmarks, for shape and color only.

use super::kit::{arch, band, bow, circle, dir, rect, Finish, Kit, Room, Shapes};
use super::{Landmark, Replace};

pub const CORNER: Landmark = Landmark {
    name: "Japantown at Jackson and 5th",
    // The middle of Jackson Street between the two signs.
    at: (37.349035, -121.894262),
    replaces: &[Replace::Containing(37.348987, -121.8939)],
    bounds: [[-6.0, -1.5, -30.5], [55.0, 11.5, 24.0]],
    build: corner,
};

/// A front and the way it faces: `u` runs to the right as seen from in
/// front of it, `v` out from the landmark's point toward the street.
#[derive(Clone, Copy)]
pub(super) struct Front(pub(super) f64);

impl Front {
    pub(super) fn right(self) -> f64 {
        self.0 - 90.0
    }

    pub(super) fn at(self, u: f64, v: f64) -> [f64; 2] {
        let p = dir(self.right()) * u + dir(self.0) * v;
        [p.x, p.y]
    }

    /// The same, `h` m up.
    pub(super) fn up(self, u: f64, v: f64, h: f64) -> [f64; 3] {
        let [x, z] = self.at(u, v);
        [x, h, z]
    }

    pub(super) fn block(self, [u0, u1]: [f64; 2], [v0, v1]: [f64; 2]) -> Vec<[f64; 2]> {
        let middle = self.at((u0 + u1) / 2.0, (v0 + v1) / 2.0);
        rect(middle, [u1 - u0, v1 - v0], self.right())
    }

    pub(super) fn plan(self, corners: &[[f64; 2]]) -> Vec<[f64; 2]> {
        corners.iter().map(|&[u, v]| self.at(u, v)).collect()
    }
}

const JACKSON: Front = Front(329.4);

pub(super) const DECK: Finish = Finish::Deck(3);
pub(super) const WHITE: Finish = Finish::Stucco(0xEDEAE2);
const GRANITE: Finish = Finish::Paint(0x5B5E60, 0.7, 0.0);
pub(super) const CONCRETE: Finish = Finish::Paint(0xB4B1A9, 0.9, 0.0);
const SHOP: Finish = Finish::Glass {
    room: Room::Shop,
    tint: 0x39444A,
    floor: 3.6,
    ground: 4.2,
};
pub(super) const ROOMS: Finish = Finish::Glass {
    room: Room::Office,
    tint: 0x3A3E42,
    floor: 3.8,
    ground: 5.0,
};

/// Glass lying on a wall in a painted frame, `at` its foot's middle, cut
/// into `cuts` = [across, up] panes.
pub(super) fn window(
    s: &mut Shapes,
    at: [f64; 3],
    facing: f64,
    [w, h]: [f64; 2],
    cuts: [usize; 2],
    [glass, frame]: [Finish; 2],
) {
    let out = |by: f64| {
        let d = dir(facing) * by;
        [at[0] + d.x, at[1], at[2] + d.y]
    };
    let half = w / 2.0;
    let corners = [[-half, 0.0], [half, 0.0], [half, h], [-half, h]];
    s.pane(&corners, out(0.03), facing, glass);
    let edges = [0, 1, 2, 3].map(|k| [corners[k], corners[(k + 1) % 4]]);
    s.strokes(out(0.05), facing, &edges, 0.14, frame);
    let mut bars = Vec::new();
    for k in 1..cuts[0] {
        let u = -half + w * k as f64 / cuts[0] as f64;
        bars.push([[u, 0.0], [u, h]]);
    }
    for k in 1..cuts[1] {
        let v = h * k as f64 / cuts[1] as f64;
        bars.push([[-half, v], [half, v]]);
    }
    s.strokes(out(0.05), facing, &bars, 0.07, frame);
}

// The corner of Jackson and 5th.

const POST: Finish = Finish::Paint(0xC9D2CD, 0.5, 0.2);
const RIM: Finish = Finish::Paint(0x5F7F72, 0.6, 0.1);
const SLAT: Finish = Finish::Paint(0x7ADDC0, 0.6, 0.0);
const PETAL: Finish = Finish::Paint(0xF0C6CA, 0.7, 0.0);
const LINE: Finish = Finish::Paint(0x51454B, 0.8, 0.0);
const BLADE: Finish = Finish::Paint(0xDCDFDD, 0.4, 0.2);
/// The lantern's strip of pale green glass, lit from within at night.
const STRIP: Finish = Finish::Paint(0x86AEA0, 0.3, 0.0);
const ROCK: Finish = Finish::Stucco(0xC9B28C);
const POLE: Finish = Finish::Paint(0x1E2022, 0.5, 0.2);
const CREAM: Finish = Finish::Stucco(0xE3DAC6);
const BRICK: Finish = Finish::Brick(0x91593F);
const CLAY: Finish = Finish::Tile(0xA85B3E);
const FRAME: Finish = Finish::Paint(0xC9C8C2, 0.5, 0.3);
const RED: Finish = Finish::Paint(0xB4202F, 0.8, 0.0);
const BLUE: Finish = Finish::Paint(0x1F63B0, 0.8, 0.0);
const BLACK: Finish = Finish::Paint(0x26262A, 0.8, 0.0);

/// The blossom in meters from the middle of the sign's top: its whole
/// outline, its middle petal, one of its two upper ones, and its stalk.
const BLOSSOM: [[f64; 2]; 26] = [
    [-0.55, -0.2],
    [-0.5, -0.05],
    [-0.39, 0.0],
    [-0.37, 0.04],
    [-0.21, 0.1],
    [-0.12, 0.155],
    [-0.03, 0.135],
    [0.0, 0.09],
    [0.03, 0.135],
    [0.12, 0.155],
    [0.21, 0.1],
    [0.37, 0.04],
    [0.39, 0.0],
    [0.5, -0.05],
    [0.55, -0.2],
    [0.5, -0.36],
    [0.37, -0.42],
    [0.25, -0.42],
    [0.12, -0.53],
    [0.14, -0.6],
    [0.0, -0.765],
    [-0.135, -0.665],
    [-0.01, -0.575],
    [-0.04, -0.51],
    [-0.25, -0.42],
    [-0.4, -0.42],
];
const HEART: [[f64; 2]; 9] = [
    [-0.24, -0.3],
    [-0.17, -0.2],
    [0.0, -0.14],
    [0.17, -0.2],
    [0.24, -0.3],
    [0.19, -0.4],
    [0.0, -0.32],
    [-0.19, -0.4],
    [-0.22, -0.38],
];
const WING: [[f64; 2]; 8] = [
    [0.35, 0.0],
    [0.21, 0.06],
    [0.12, 0.12],
    [0.04, 0.1],
    [0.015, -0.01],
    [0.015, -0.12],
    [0.18, -0.16],
    [0.26, -0.06],
];
const STALK: [[f64; 2]; 9] = [
    [-0.14, -0.43],
    [0.01, -0.38],
    [0.17, -0.43],
    [0.08, -0.53],
    [0.1, -0.6],
    [0.0, -0.72],
    [-0.095, -0.665],
    [0.03, -0.575],
    [0.0, -0.51],
];

fn corner(kit: &mut Kit) {
    for side in [-1.0, 1.0] {
        blossom(kit, side * 6.5);
    }
    lantern(kit);
    let s = &mut kit.fine;
    // The pioneers' stone, on its plinth.
    let stone = JACKSON.at(-1.2, -13.0);
    s.extrude(
        &rect(stone, [1.3, 1.1], 329.4),
        0.0,
        0.16,
        CONCRETE,
        CONCRETE,
    );
    let sides = [
        [-0.42, -0.26],
        [0.36, -0.3],
        [0.44, 0.18],
        [0.2, 0.3],
        [-0.4, 0.28],
    ];
    let sides = sides.map(|[u, v]| [u - 1.2, v - 13.0]);
    let sides = JACKSON.plan(&sides);
    s.sloped(&sides, 0.16, [2.1, 2.3], 200.0, ROCK, ROCK);
    kit.posts(&[stone], 0.6);
    // The curved wall of granite, along 5th Street.
    let wall = bow(JACKSON.at(0.3, -13.8), JACKSON.at(0.3, -24.2), -1.4, 8);
    let wall = band(&wall, 0.5);
    kit.fine.extrude(&wall, 0.0, 1.0, GRANITE, GRANITE);
    kit.solid(&wall);
    shops(kit);
    banners(kit);
}

/// One of the pair of signs over Jackson Street: two posts carrying a half
/// round of green slats with a pale pink blossom on both faces.
fn blossom(kit: &mut Kit, v: f64) {
    let facing = JACKSON.0 - 90.0;
    let top = 5.75;
    let place = JACKSON.up(0.0, v, top);
    let posts = [-0.3, 0.3].map(|q| JACKSON.at(0.0, v + q));
    let s = &mut kit.signature;
    s.columns(&posts, 0.3, 0.0, 4.6, POST);
    for q in [-0.3, 0.3] {
        let foot = JACKSON.up(0.0, v + q, 4.6);
        s.bar(foot, [foot[0], 4.85, foot[2]], 0.1, RIM);
    }
    let rim: Vec<[f64; 2]> = (0..=12)
        .map(|k| (f64::from(k) * 15.0).to_radians())
        .map(|a| [-0.94 * a.cos(), -0.94 * a.sin()])
        .collect();
    s.upright(&band(&rim, 0.13), place, facing, 0.2, RIM);
    for (high, low) in [(-0.03, -0.19), (-0.29, -0.46), (-0.56, -0.71)] {
        let half = (0.9_f64.powi(2) - low * low).sqrt();
        let slat = [[-half, low], [half, low], [half, high], [-half, high]];
        s.upright(&slat, place, facing, 0.08, SLAT);
    }
    // The blossom, cut out of dark metal; the two signs mirror each other.
    let flip = v.signum();
    let mut cut = |outline: &[[f64; 2]], deep: f64, finish: Finish| {
        let outline: Vec<_> = outline.iter().map(|[u, h]| [u * flip, *h]).collect();
        s.upright(&outline, place, facing, deep, finish);
    };
    cut(&BLOSSOM, 0.14, LINE);
    cut(&HEART, 0.2, PETAL);
    cut(&STALK, 0.2, PETAL);
    for side in [-1.0, 1.0] {
        cut(&WING.map(|[u, h]| [u * side, h]), 0.2, PETAL);
        let round = circle([0.0; 2], 1.0, 10);
        let round: Vec<_> = round
            .iter()
            .map(|[u, h]| [side * 0.365 + 0.15 * u, 0.18 * h - 0.21])
            .collect();
        cut(&round, 0.2, PETAL);
    }
    let s = &mut kit.fine;
    for h in [3.6, 3.8, 4.0] {
        let [a, b] = [-0.25, 0.25].map(|q| JACKSON.up(0.0, v + q, h));
        s.bar(a, b, 0.09, RIM);
    }
    for (u, q) in [(-0.3, -0.3), (0.3, -0.3), (-0.3, 0.3), (0.3, 0.3)] {
        let lamp = rect(JACKSON.at(u, v + q), [0.22, 0.2], facing);
        s.extrude(&lamp, 4.25, 4.45, POST, POST);
    }
    kit.posts(&posts, 0.2);
}

/// The lantern at the corner: a strip of pale green glass between two white
/// blades that slant north from their foot, bend, and rise straight.
fn lantern(kit: &mut Kit) {
    let facing = 98.0;
    let foot = JACKSON.up(3.2, -9.6, 0.0);
    let blade = [
        [-0.42, 0.0],
        [0.36, 0.0],
        [0.76, 3.4],
        [0.84, 4.6],
        [0.7, 10.0],
        [0.4, 10.0],
        [0.32, 4.7],
        [0.2, 3.5],
    ];
    let s = &mut kit.signature;
    let out = dir(facing) * 0.18;
    for side in [-1.0, 1.0] {
        let at = [foot[0] + out.x * side, 0.0, foot[2] + out.y * side];
        s.upright(&blade, at, facing, 0.18, BLADE);
    }
    let strip = [
        [-0.32, 0.5],
        [0.44, 0.5],
        [0.78, 3.4],
        [0.86, 4.6],
        [0.72, 10.0],
        [0.62, 10.35],
        [0.48, 10.35],
        [0.42, 4.7],
        [0.3, 3.5],
    ];
    s.upright(&strip, foot, facing, 0.18, STRIP);
    let foot = [foot[0], foot[2]];
    let round = circle(foot, 0.75, 12);
    kit.fine.extrude(&round, 0.0, 0.06, CONCRETE, CONCRETE);
    kit.posts(&[foot], 0.5);
}

/// The shops from the corner of 5th Street: one storey under white
/// parapets with red, blue and black awnings, then two of brick with
/// arched windows under a tiled roof. Their signs are left blank.
fn shops(kit: &mut Kit) {
    let (front, back) = (-12.8, -28.9);
    let brick = [-45.0, -33.8];
    kit.body.extrude(
        &JACKSON.block([brick[1], -5.0], [back, front]),
        0.0,
        4.4,
        WHITE,
        DECK,
    );
    let ground = JACKSON.block(brick, [back, front]);
    kit.body.extrude(&ground, 0.0, 3.4, CREAM, DECK);
    kit.body.extrude(&ground, 3.4, 6.6, BRICK, DECK);
    kit.body.extrude(
        &JACKSON.block(brick, [back, front - 2.4]),
        6.6,
        7.9,
        CREAM,
        DECK,
    );
    kit.body.roof(
        JACKSON.at(-39.4, front - 2.1),
        [11.2, 5.0],
        JACKSON.right(),
        [6.6, 8.3],
        false,
        [CLAY, CREAM],
    );
    // The plain wall it turns to 5th Street over the low roofs.
    let side = JACKSON.block([brick[1], brick[1] + 0.2], [back, front]);
    kit.body.extrude(&side, 0.0, 6.6, CREAM, CREAM);
    kit.solid(&JACKSON.block([brick[0], -5.0], [back, front]));

    let s = &mut kit.fine;
    let glass = [SHOP, FRAME];
    let face = |u: f64, h: f64| JACKSON.up(u, front, h);
    for (u, w, cuts) in [
        (-7.4, 4.2, 3),
        (-11.85, 3.8, 3),
        (-17.4, 3.4, 2),
        (-31.0, 3.6, 3),
        (-36.4, 4.0, 3),
        (-42.5, 4.0, 3),
    ] {
        window(s, face(u, 0.35), JACKSON.0, [w, 2.3], [cuts, 1], glass);
    }
    // The corner shop's glass turns the corner to 5th Street.
    let fifth = JACKSON.right();
    let side = JACKSON.up(-5.0, front - 2.6, 0.35);
    window(s, side, fifth, [3.6, 2.3], [3, 1], glass);
    for u in [-14.7, -22.6, -26.2, -39.4] {
        let [x, y, z] = JACKSON.up(u, front + 0.08, 0.0);
        s.doors([x, y, z], JACKSON.0, [1.7, 2.3], [FRAME, SHOP]);
    }
    for u in [-9.7, -15.8, -19.4] {
        let pier = JACKSON.block([u - 0.25, u + 0.25], [front, front + 0.12]);
        s.extrude(&pier, 0.0, 2.8, BRICK, BRICK);
    }
    for u in [-42.4, -39.4, -36.4] {
        let [x, y, z] = JACKSON.up(u, front, 0.0);
        s.upright(
            &arch(1.7, [4.0, 5.2], 0.85),
            [x, y, z],
            JACKSON.0,
            0.12,
            CREAM,
        );
        let d = dir(JACKSON.0) * 0.08;
        let hole = arch(1.35, [4.15, 5.2], 0.67);
        s.pane(&hole, [x + d.x, y, z + d.y], JACKSON.0, ROOMS);
        let bars = [[[0.0, 4.2], [0.0, 5.8]], [[-0.65, 5.2], [0.65, 5.2]]];
        let d = dir(JACKSON.0) * 0.1;
        s.strokes([x + d.x, y, z + d.y], JACKSON.0, &bars, 0.08, CREAM);
    }
    // Awnings: a slope standing out from the wall over a hanging edge.
    for ([a, b], cloth) in [
        // Parted round the street lamp that stands there.
        ([-28.0, -25.2], BLUE),
        ([-24.6, -20.2], BLUE),
        ([-33.4, -28.6], BLACK),
        ([-44.4, -34.4], BLUE),
    ] {
        let slope = JACKSON.block([a, b], [front, front + 1.2]);
        s.slab(&slope, [2.95, 3.7], JACKSON.0 + 180.0, 0.1, cloth);
        let edge = JACKSON.block([a, b], [front + 1.12, front + 1.2]);
        s.extrude(&edge, 2.5, 2.9, cloth, cloth);
    }
    // The red one turns the corner to 5th Street.
    let hip = [[-5.0, front], [-3.8, front + 1.2]];
    for (ends, away) in [
        ([[-16.4, front + 1.2], [-16.4, front]], JACKSON.0),
        ([[-3.8, front - 5.0], [-5.0, front - 5.0]], fifth),
    ] {
        let slope = JACKSON.plan(&[hip[0], hip[1], ends[0], ends[1]]);
        s.slab(&slope, [2.95, 3.7], away + 180.0, 0.1, RED);
        let edge = band(&JACKSON.plan(&[hip[1], ends[0]]), 0.08);
        s.extrude(&edge, 2.5, 2.9, RED, RED);
    }
    // The line under the parapet.
    let line = JACKSON.block([-33.5, -4.9], [front, front + 0.1]);
    s.extrude(&line, 3.75, 3.9, CREAM, CREAM);
    // Plain windows on along 5th Street.
    for v in [front - 8.0, front - 12.5] {
        window(
            s,
            JACKSON.up(-5.0, v, 0.9),
            fifth,
            [2.4, 1.6],
            [2, 1],
            glass,
        );
    }
}

/// Black posts along Jackson Street with a pair of cloth banners each, in
/// the colors they had, unlettered.
fn banners(kit: &mut Kit) {
    let cloths = [0xE9F0EA, 0x4FA7C9, 0x3E9A63, 0xE7C3CE].map(|rgb| Finish::Paint(rgb, 0.9, 0.0));
    let across = JACKSON.0;
    let mut feet = Vec::new();
    for (k, (u, v)) in [(-7.4, -8.4), (-30.0, -8.4), (-14.0, 8.6), (-41.0, 8.6)]
        .into_iter()
        .enumerate()
    {
        let s = &mut kit.fine;
        let foot = JACKSON.at(u, v);
        s.extrude(&rect(foot, [0.16, 0.16], across), 0.0, 4.7, POLE, POLE);
        s.bar(
            JACKSON.up(u, v - 0.95, 4.35),
            JACKSON.up(u, v + 0.95, 4.35),
            0.09,
            POLE,
        );
        for (side, cloth) in [(-1.0, cloths[k % 4]), (1.0, cloths[(k + 1) % 4])] {
            let hung = rect(JACKSON.at(u, v + side * 0.52), [0.72, 0.07], across);
            s.extrude(&hung, 3.0, 4.25, cloth, cloth);
        }
        feet.push(foot);
    }
    kit.posts(&feet, 0.15);
}
