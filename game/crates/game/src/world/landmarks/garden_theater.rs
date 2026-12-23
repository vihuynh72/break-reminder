//! The Garden Theater (1949) on Lincoln Avenue in Willow Glen, and the
//! shops either side of it: a tall plain front with a blue panel sown with
//! small lights, a maroon blade sign taller than the roof with GARDEN down
//! both its sides under a flower, and a three-sided marquee over a maroon
//! canopy. South of it stands a front of pink panels in a maroon frame,
//! north of it a gray two-story one with black awnings.
//!
//! Sources: OpenStreetMap's ways 225046582, 560212578 and 225046584
//! (© OpenStreetMap contributors, ODbL); the fronts' lines and heights are
//! measured from the USGS 3DEP lidar survey of 2020 (public domain): the
//! theater's parapet at 14.9 m, its sign from 6 to 17.6, its canopy at
//! 3.8, the pink front at 8.6, the gray one at 7.7 and the low shops at
//! 5.2 to 7. Colors and parts are by eye from photographs on Wikimedia
//! Commons (2021). No shop has its real name.

use super::kit::{arch_curve, bearing, circle, dir, rect, Finish, Kit, Room, Shapes};
use super::{Landmark, Replace};
use bevy::math::DVec2;

pub const GARDEN_THEATER: Landmark = Landmark {
    name: "Garden Theater",
    // On the walk before the theater.
    at: (37.307350, -121.900450),
    replaces: &[
        Replace::Containing(37.307202, -121.900690),
        Replace::Containing(37.307539, -121.900880),
    ],
    bounds: [[-72.0, -1.5, -57.0], [40.0, 19.0, 86.0]],
    build,
};

/// The theater's pale front, its teal frame and the panel in it.
const PALE: Finish = Finish::Stucco(0xCCCBC4);
pub(super) const TEAL: Finish = Finish::Paint(0x33647F, 0.6, 0.0);
const PANEL: Finish = Finish::Paint(0x6F8199, 0.7, 0.0);
const LIGHTS: Finish = Finish::Paint(0xCFDCE6, 0.4, 0.0);
pub(super) const MAROON: Finish = Finish::Paint(0x64222E, 0.5, 0.0);
const GOLD: Finish = Finish::Paint(0xF1DDB0, 0.4, 0.0);
pub(super) const BOARD: Finish = Finish::Paint(0xEFEAD6, 0.6, 0.0);
pub(super) const INK: Finish = Finish::Paint(0x26262A, 0.7, 0.0);
const PETAL: Finish = Finish::Paint(0xA9BCC4, 0.5, 0.0);
const PINK: Finish = Finish::Panels {
    rgb: 0xC79C97,
    size: [1.25, 1.0],
    joint: 0.02,
    tone: 0.35,
};
const WOOD: Finish = Finish::Slats(0xA9753F, 0.7, 0.0);
pub(super) const RUST: Finish = Finish::Paint(0xA85A32, 0.7, 0.0);
const STEEL: Finish = Finish::Paint(0xA8AAA6, 0.5, 0.3);
pub(super) const PINE: Finish = Finish::Paint(0x23423A, 0.7, 0.0);
pub(super) const BLACK: Finish = Finish::Paint(0x23252A, 0.9, 0.0);
pub(super) const GRAY: Finish = Finish::Stucco(0xB7B1A3);
pub(super) const SLATE: Finish = Finish::Stucco(0x6E757C);
const OLIVE: Finish = Finish::Stucco(0x8D8468);
pub(super) const SAND: Finish = Finish::Stucco(0xC9BC9F);
const RED_LINE: Finish = Finish::Paint(0x8E4236, 0.7, 0.0);
pub(super) const DECK: Finish = Finish::Deck(2);
/// The shop windows, their frames and the dark tiles under them.
pub(super) const SHOP: Finish = Finish::Glass {
    room: Room::Shop,
    tint: 0x4A555C,
    floor: 3.6,
    ground: 3.6,
};
pub(super) const OFFICE: Finish = Finish::Glass {
    room: Room::Office,
    tint: 0x4A555C,
    floor: 3.4,
    ground: 3.4,
};
pub(super) const FRAME: Finish = Finish::Ink {
    rgb: 0x24282C,
    under: 0x4A555C,
    rough: 0.6,
    metal: 0.2,
};
pub(super) const TILES: Finish = Finish::Paint(0x2C2F33, 0.8, 0.0);

/// The gateways' stone, green steel and white sign.
const STONE: Finish = Finish::Paint(0xB9AC97, 0.9, 0.0);
const GREEN: Finish = Finish::Paint(0x1F4A40, 0.5, 0.3);

/// The bearing of the avenue southward, and the ways its two sides' fronts
/// face: `u` runs across it from the west side to the east.
pub(super) const SOUTH: f64 = 147.6;
pub(super) const EAST: f64 = SOUTH - 90.0;
/// The line of the theater's front, and its middle along the avenue.
const FACE: f64 = -0.9;
const MIDDLE: f64 = 4.15;

/// The point `u` m across the avenue eastward and `v` m along it south.
pub(super) fn at(u: f64, v: f64) -> [f64; 2] {
    let p = dir(EAST) * u + dir(SOUTH) * v;
    [p.x, p.y]
}

pub(super) fn block(u: [f64; 2], v: [f64; 2]) -> Vec<[f64; 2]> {
    let middle = at((u[0] + u[1]) / 2.0, (v[0] + v[1]) / 2.0);
    rect(middle, [(v[1] - v[0]).abs(), (u[1] - u[0]).abs()], SOUTH)
}

pub(super) fn panel(half: f64, from: f64, to: f64) -> [[f64; 2]; 4] {
    [[-half, from], [half, from], [half, to], [-half, to]]
}

/// A stretch `v` of a front on the line `u`, which faces the avenue
/// `side` of itself: 1 east, -1 west.
#[derive(Clone, Copy)]
pub(super) struct Front {
    pub u: f64,
    pub side: f64,
    pub v: [f64; 2],
}

impl Front {
    pub(super) fn facing(&self) -> f64 {
        EAST + 90.0 - 90.0 * self.side
    }

    /// The foot of the front at `v`, `out` m before it.
    pub(super) fn on(&self, v: f64, out: f64) -> [f64; 3] {
        let [x, z] = at(self.u + self.side * out, v);
        [x, 0.0, z]
    }

    /// The outline over the stretch from `from` to `to` m before the front.
    pub(super) fn strip(&self, from: f64, to: f64) -> Vec<[f64; 2]> {
        let (a, b) = (self.u + self.side * from, self.u + self.side * to);
        block([a.min(b), a.max(b)], self.v)
    }

    pub(super) fn part(&self, from: f64, to: f64) -> Front {
        Front {
            v: [from, to],
            ..*self
        }
    }

    /// `bays` shop windows up to `head` m over a low tiled wall, between
    /// piers of `piers`.
    pub(super) fn shops(&self, s: &mut Shapes, bays: usize, head: f64, piers: Finish) {
        let wide = (self.v[1] - self.v[0]) / bays as f64;
        s.extrude(&self.strip(-0.1, 0.1), 0.0, 0.5, TILES, TILES);
        for k in 0..bays {
            let middle = self.v[0] + wide * (k as f64 + 0.5);
            let half = wide / 2.0 - 0.22;
            s.pane(
                &panel(half, 0.4, head),
                self.on(middle, 0.03),
                self.facing(),
                SHOP,
            );
            // A door in every bay, and a transom over all.
            let bars = [
                [[-half, head - 0.6], [half, head - 0.6]],
                [[-0.5, 0.5], [-0.5, head]],
                [[0.5, 0.5], [0.5, head]],
            ];
            s.strokes(self.on(middle, 0.05), self.facing(), &bars, 0.07, FRAME);
        }
        for k in 0..=bays {
            let v = (self.v[0] + wide * k as f64).clamp(self.v[0] + 0.22, self.v[1] - 0.22);
            let post = self.part(v - 0.22, v + 0.22).strip(-0.1, 0.16);
            s.extrude(&post, 0.0, head + 0.05, piers, piers);
        }
    }

    /// An awning sloping from `high` m on the front to `low` m, `out` m
    /// before it.
    pub(super) fn awning(&self, s: &mut Shapes, [low, high]: [f64; 2], out: f64, finish: Finish) {
        let cover = self.strip(-0.02, out);
        s.slab(&cover, [low, high], self.facing() + 180.0, 0.1, finish);
        let valance = self.strip(out - 0.06, out);
        s.extrude(&valance, low - 0.35, low - 0.02, finish, finish);
    }
}

/// A gateway to a crosswalk at `u`, `v` of the avenue: a frame of green
/// steel on two stone columns, with an arched sign facing the road `side`
/// of it, 1 east and -1 west.
pub(super) fn gateway(kit: &mut Kit, u: f64, v: f64, side: f64) {
    let front = Front {
        u,
        side,
        v: [v - 1.9, v + 1.9],
    };
    let f = &mut kit.fine;
    let posts = [at(u, v - 1.15), at(u, v + 1.15)];
    for p in posts {
        f.extrude(&circle(p, 0.24, 8), 0.0, 2.65, STONE, STONE);
        f.extrude(&circle(p, 0.31, 8), 2.3, 2.45, STONE, STONE);
    }
    kit.posts(&posts, 0.3);
    let f = &mut kit.fine;
    let on = |along: f64, out: f64, y: f64| {
        let [x, _, z] = front.on(v + along, out);
        [x, y, z]
    };
    for out in [-0.4, 0.4] {
        for y in [2.7, 3.35] {
            f.bar(on(-1.9, out, y), on(1.9, out, y), 0.09, GREEN);
        }
        for along in [-1.9, -0.95, 0.95, 1.9] {
            f.bar(on(along, out, 2.7), on(along, out, 3.35), 0.09, GREEN);
        }
        let mut hoop = arch_curve(1.98, [3.35, 0.95], 8);
        hoop.extend(arch_curve(1.8, [3.35, 0.86], 8).into_iter().rev());
        f.upright(&hoop, on(0.0, out, 0.0), front.facing(), 0.09, GREEN);
    }
    for along in [-1.9, 1.9] {
        for y in [2.7, 3.35] {
            f.bar(on(along, -0.4, y), on(along, 0.4, y), 0.09, GREEN);
        }
    }
    let foot = on(0.0, 0.5, 2.95);
    let sign = [1.75, 0.62, 0.1];
    f.sign(
        foot,
        front.facing(),
        sign,
        "WILLOW GLEN",
        0.17,
        [BOARD, INK],
    );
    // The little row of houses on it: two blue ones and a red one between.
    for (along, half, top, finish) in [
        (-0.5, 0.26, 3.95, TEAL),
        (0.5, 0.26, 3.95, TEAL),
        (0.0, 0.22, 4.12, RED_LINE),
    ] {
        f.upright(
            &panel(half, 3.55, top),
            on(along, 0.5, 0.0),
            front.facing(),
            0.06,
            finish,
        );
    }
}

fn build(kit: &mut Kit) {
    theater(kit);
    marquee(kit);
    blade(kit);
    pink_front(kit);
    gray_front(kit);
    low_shops(kit);
    gateway(kit, 4.6, -33.5, 1.0);
}

/// A building on the west side: its walls `top` m up from the front's line
/// back to `back`, which stop the car.
fn walls(kit: &mut Kit, front: Front, back: f64, top: f64, finish: Finish) {
    let plan = block([back, front.u], front.v);
    kit.body.extrude(&plan, 0.0, top, finish, DECK);
    kit.solid(&plan);
}

/// The hall, the taller front with its blue panel, and the low strips
/// either side of it.
fn theater(kit: &mut Kit) {
    let front = Front {
        u: FACE,
        side: 1.0,
        v: [-5.5, 13.85],
    };
    walls(kit, front, -18.5, 14.9, PALE);
    walls(kit, Front { u: -18.4, ..front }, -54.5, 13.2, PALE);
    for v in [[-8.1, -5.4], [13.8, 16.1]] {
        walls(kit, Front { v, ..front }, -50.0, 5.4, PALE);
    }
    // Two small windows with awnings on the side to the south.
    for u in [-3.4, -8.0] {
        for y in [6.4, 9.4] {
            let [x, z] = at(u, 13.88);
            let foot = [x, 0.0, z];
            kit.fine.pane(&panel(0.7, y, y + 1.3), foot, SOUTH, OFFICE);
            let shade = block([u - 0.9, u + 0.9], [13.8, 14.7]);
            kit.fine
                .slab(&shade, [y + 0.9, y + 1.7], SOUTH + 180.0, 0.08, BLACK);
        }
    }
    let on = |out: f64| front.on(MIDDLE, out);
    let (half, foot, head) = (6.4, 4.3, 12.5);
    let f = &mut kit.fine;
    f.pane(&panel(half, foot, head), on(0.03), EAST, PANEL);
    let seams: Vec<[[f64; 2]; 2]> = (1..7)
        .map(|k| -half + f64::from(k) * 2.0 * half / 7.0)
        .map(|x| [[x, foot], [x, head]])
        .collect();
    let seam = Finish::Ink {
        rgb: 0x55677E,
        under: 0x6F8199,
        rough: 0.7,
        metal: 0.0,
    };
    f.strokes(on(0.04), EAST, &seams, 0.06, seam);
    for k in 0..7 {
        let x = -half + (f64::from(k) + 0.5) * 2.0 * half / 7.0;
        for y in [7.0, 8.3, 9.6, 10.9] {
            let light = [
                [x - 0.2, y],
                [x + 0.2, y],
                [x + 0.2, y + 0.4],
                [x - 0.2, y + 0.4],
            ];
            f.pane(&light, on(0.05), EAST, LIGHTS);
        }
    }
    // The frame, standing out round three sides.
    let b = &mut kit.body;
    for v in [MIDDLE - half - 0.25, MIDDLE + half + 0.25] {
        let post = front.part(v - 0.3, v + 0.3).strip(-0.1, 0.45);
        b.extrude(&post, foot, head + 0.55, TEAL, TEAL);
    }
    let beam = front.part(MIDDLE - half - 0.55, MIDDLE + half + 0.55);
    b.extrude(&beam.strip(-0.1, 0.45), head, head + 0.55, TEAL, TEAL);

    // The canopy over the walk, and the shopfronts and the way in under it.
    let whole = front.part(-8.1, 14.1);
    b.extrude(&whole.strip(-0.1, 3.1), 3.35, 3.85, MAROON, MAROON);
    b.extrude(&whole.strip(-0.1, 2.9), 3.25, 3.4, PALE, PALE);
    for v in [-6.6, 12.6] {
        let post = circle(at(FACE + 1.1, v), 0.24, 8);
        b.extrude(&post, 0.0, 3.3, PALE, PALE);
    }
    kit.posts(&[at(FACE + 1.1, -6.6), at(FACE + 1.1, 12.6)], 0.3);
    whole.shops(&mut kit.fine, 5, 3.1, PALE);
}

/// The marquee: two white boards meeting at a point over the walk, lettered,
/// with GARDEN standing on each.
fn marquee(kit: &mut Kit) {
    let (wide, out, foot, head) = (4.9, 2.5, 3.8, 5.9);
    let nose = at(FACE + out, MIDDLE);
    let ends = [at(FACE - 0.1, MIDDLE - wide), at(FACE - 0.1, MIDDLE + wide)];
    let plan = [ends[0], nose, ends[1]];
    kit.body.extrude(&plan, foot, head, BOARD, MAROON);
    for (from, to) in [(foot, foot + 0.2), (head - 0.1, head + 0.1)] {
        let trim = super::kit::inset(&plan, -0.08);
        kit.body.extrude(&trim, from, to, MAROON, MAROON);
    }
    for (a, b) in [(nose, ends[0]), (ends[1], nose)] {
        // The outside of the board is to the right as one goes from a to b.
        let facing = bearing(a, b) + 90.0;
        let middle = (DVec2::from(a) + DVec2::from(b)) / 2.0 + dir(facing) * 0.03;
        for (text, y) in [("WELCOME TO", 5.15), ("WILLOW GLEN", 4.5)] {
            kit.fine
                .weighted_letters([middle.x, y, middle.y], facing, text, 0.44, 0.16, INK);
        }
        let top = middle - dir(facing) * 0.25;
        let foot = [top.x, head + 0.12, top.y];
        kit.signature
            .weighted_letters(foot, facing, "GARDEN", 0.62, 0.17, BOARD);
    }
}

/// The blade sign, its letters down both sides, and the flower on top.
fn blade(kit: &mut Kit) {
    let s = &mut kit.signature;
    let fin = block([FACE - 0.5, FACE + 1.75], [MIDDLE - 0.3, MIDDLE + 0.3]);
    s.extrude(&fin, 5.8, 16.6, MAROON, MAROON);
    let back = block([FACE - 0.7, FACE + 0.2], [MIDDLE - 0.5, MIDDLE + 0.5]);
    s.extrude(&back, 5.8, 15.9, MAROON, MAROON);
    for facing in [SOUTH, SOUTH + 180.0] {
        let c = DVec2::from(at(FACE + 0.95, MIDDLE)) + dir(facing) * 0.31;
        for (k, letter) in "GARDEN".chars().enumerate() {
            let y = 14.95 - 1.55 * k as f64;
            s.weighted_letters([c.x, y, c.y], facing, &letter.to_string(), 1.2, 0.2, GOLD);
        }
    }
    let petals: Vec<[f64; 2]> = (0..16)
        .map(|k| {
            let turn = f64::from(k) * std::f64::consts::TAU / 16.0;
            let r = if k % 2 == 0 { 0.95 } else { 0.68 };
            [r * turn.sin(), r * turn.cos()]
        })
        .collect();
    let [x, z] = at(FACE + 0.95, MIDDLE);
    s.upright(&petals, [x, 16.9, z], SOUTH, 0.5, PETAL);
    s.disc([x, 16.9, z], SOUTH, 0.42, 0.66, GOLD);
}

/// The front of pink panels in its maroon frame, over four small shops.
fn pink_front(kit: &mut Kit) {
    let front = Front {
        u: -1.4,
        side: 1.0,
        v: [16.2, 38.6],
    };
    walls(kit, front, -33.5, 8.3, SAND);
    let b = &mut kit.body;
    b.extrude(&front.strip(-0.2, 0.25), 4.5, 8.25, PINK, MAROON);
    b.extrude(&front.strip(-0.25, 0.4), 8.2, 8.65, MAROON, MAROON);
    for v in [16.45, 38.35] {
        let post = front.part(v - 0.25, v + 0.25).strip(-0.2, 0.4);
        b.extrude(&post, 0.0, 8.3, MAROON, MAROON);
    }
    // Panels standing out of the rest here and there.
    for (v, y) in [
        (19.4, 6.4),
        (21.9, 5.4),
        (24.4, 6.4),
        (26.9, 5.4),
        (30.6, 6.4),
        (34.4, 5.4),
    ] {
        let square = front.part(v - 0.62, v + 0.62).strip(0.2, 0.33);
        kit.fine.extrude(&square, y, y + 1.0, PINK, PINK);
    }
    let f = &mut kit.fine;
    for (v, over, shade) in [
        ([16.7, 22.0], WOOD, Some(BLACK)),
        ([22.0, 27.5], STEEL, None),
        ([27.5, 33.0], RUST, Some(PINE)),
        ([33.0, 38.1], PINE, Some(BLACK)),
    ] {
        let shop = Front { v, ..front };
        shop.shops(f, 2, 2.9, MAROON);
        f.extrude(&shop.strip(-0.1, 0.12), 2.95, 4.5, over, over);
        if let Some(finish) = shade {
            shop.part(v[0] + 0.2, v[1] - 0.2)
                .awning(f, [2.9, 3.9], 1.2, finish);
        }
    }
}

/// The gray two-story front: a strip of windows under black awnings, a dark
/// cornice, and shop windows under a red line.
fn gray_front(kit: &mut Kit) {
    let front = Front {
        u: 0.0,
        side: 1.0,
        v: [-31.0, -14.7],
    };
    walls(kit, front, -33.5, 7.4, GRAY);
    let b = &mut kit.body;
    b.extrude(&front.strip(-33.0, 0.55), 7.35, 7.75, BLACK, DECK);
    b.extrude(&front.strip(-0.1, 0.1), 3.35, 4.6, SLATE, SLATE);
    b.extrude(&front.strip(-0.1, 0.16), 3.1, 3.35, RED_LINE, RED_LINE);
    let f = &mut kit.fine;
    front.shops(f, 4, 3.0, GRAY);
    for v in [[-30.3, -25.4], [-24.9, -20.6], [-20.1, -15.3]] {
        let window = Front { v, ..front };
        let middle = (v[0] + v[1]) / 2.0;
        let half = (v[1] - v[0]) / 2.0;
        f.pane(
            &panel(half, 4.9, 6.5),
            window.on(middle, 0.03),
            EAST,
            OFFICE,
        );
        let bars = [-0.5, 0.0, 0.5].map(|t| [[t * half, 4.9], [t * half, 6.5]]);
        f.strokes(window.on(middle, 0.05), EAST, &bars, 0.08, FRAME);
        window.awning(f, [6.2, 7.2], 0.9, BLACK);
    }
}

/// The plainer shops at both ends of the stretch.
fn low_shops(kit: &mut Kit) {
    for (u, back, v, top, wall, shade, bays) in [
        (0.6, -27.5, [-43.7, -31.0], 5.5, OLIVE, PINE, 3),
        (0.9, -40.5, [-62.6, -43.7], 5.7, SLATE, RUST, 4),
        (-3.2, -31.0, [38.6, 53.7], 7.0, SAND, TEAL, 3),
        (-4.8, -36.0, [53.7, 70.8], 5.3, GRAY, MAROON, 4),
    ] {
        let front = Front { u, side: 1.0, v };
        walls(kit, front, back, top - 0.2, wall);
        kit.body
            .extrude(&front.strip(-0.4, 0.2), top - 0.35, top, wall, DECK);
        let f = &mut kit.fine;
        front.shops(f, bays, 3.0, wall);
        let wide = (v[1] - v[0]) / bays as f64;
        for k in (0..bays).step_by(2) {
            let from = v[0] + wide * k as f64 + 0.3;
            front
                .part(from, from + wide - 0.6)
                .awning(f, [3.0, 3.9], 1.1, shade);
        }
    }
}
