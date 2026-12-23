//! The raised light rail over Great Mall Parkway and Capitol Avenue in
//! Milpitas (2004): two kilometers of concrete deck with steel railings
//! on round piers down the middle of the road, in pairs where its tracks part, its two stations with their islands
//! between the tracks, grey gabled roofs on white frames and lift towers
//! with gridded windows, the white bowed footbridge over Great Mall Parkway,
//! and the poles that carry the wires.
//!
//! Sources: the tracks and platforms are OpenStreetMap's (ways 28397555,
//! 334272158, 593355334, 667746540 and 667746544; © OpenStreetMap contributors,
//! ODbL). The deck's height and width, the towers, the roofs and the bridge are
//! measured in the USGS 3DEP lidar survey of Santa Clara County (2020,
//! public domain). The rest is by eye from photographs on Wikimedia
//! Commons (category "Great Mall/Main Transit Center"), for shape and
//! color only. Where the piers stand is a guess: about 37 m apart, clear
//! of the roads underneath.

use super::kit::{bearing, dir, rect, Finish, Kit, Room, Shapes};
use super::office_walls::{glass, Frame};
use super::trim::curtain;
use super::Landmark;
use bevy::math::{DVec2, DVec3};
use pitstop_core::geo::to_local;

pub const EAST: Landmark = Landmark {
    name: "Milpitas Station, Capitol Avenue viaduct",
    at: (37.407098, -121.888071),
    // The map leaves out rails on bridges.
    replaces: &[],
    bounds: [[-190.0, -7.5, -150.0], [242.0, 19.0, 210.0]],
    build: east_run,
};

pub const MILPITAS: Landmark = Landmark {
    name: "Milpitas Station, light rail",
    at: (37.409178, -121.891876),
    // The map leaves out rails on bridges.
    replaces: &[],
    bounds: [[-172.0, -3.0, -112.0], [175.0, 20.0, 112.0]],
    build: milpitas_run,
};

pub const MIDDLE: Landmark = Landmark {
    name: "Milpitas Station, Montague viaduct",
    at: (37.410909, -121.89545),
    // The map leaves out rails on bridges.
    replaces: &[],
    bounds: [[-174.0, -3.0, -110.0], [174.0, 20.0, 110.0]],
    build: middle_run,
};

pub const MALL: Landmark = Landmark {
    name: "Great Mall Station, mall viaduct",
    at: (37.412463, -121.898657),
    // The map leaves out rails on bridges.
    replaces: &[],
    bounds: [[-170.0, -3.0, -116.0], [140.0, 20.0, 92.0]],
    build: mall_run,
};

pub const MAIN: Landmark = Landmark {
    name: "Great Mall Station",
    at: (37.414091, -121.90168),
    // The map leaves out rails on bridges.
    replaces: &[],
    bounds: [[-173.0, -3.0, -130.0], [127.0, 20.0, 95.0]],
    build: main_run,
};

pub const WEST: Landmark = Landmark {
    name: "Great Mall Station, Tasman Drive viaduct",
    at: (37.415678, -121.905414),
    // The map leaves out rails on bridges.
    replaces: &[],
    bounds: [[-215.0, -3.0, -22.0], [188.0, 20.0, 76.0]],
    build: west_run,
};

/// The point [`LINE`] is measured from: Milpitas Station's.
const HERE: (f64, f64) = (37.4101, -121.8911);
/// The piers from Capitol Avenue's east end to Tasman Drive: where each
/// stands east and south of [`HERE`], the deck's height there over the
/// sea, and half the distance between the two tracks.
#[rustfmt::skip]
const LINE: [[f64; 4]; 60] = [
    [436.0, 470.9, 21.82, 2.5],
    [407.4, 447.4, 22.95, 2.6],
    [378.9, 423.8, 23.91, 2.7],
    [350.3, 400.4, 24.45, 2.5],
    [321.6, 377.0, 24.83, 2.4],
    [292.7, 353.8, 25.23, 2.4],
    [267.8, 333.8, 25.59, 2.4],
    [238.9, 310.7, 25.93, 2.4],
    [210.0, 287.5, 26.07, 2.5],
    [181.3, 264.3, 26.03, 2.4],
    [152.2, 241.4, 25.95, 3.1],
    [122.2, 219.7, 25.73, 4.0],
    [91.5, 199.2, 25.50, 4.9],
    [60.0, 179.7, 25.37, 5.1],
    [28.3, 160.6, 25.23, 5.1],
    [-5.1, 140.5, 25.11, 5.2],
    [-36.8, 121.4, 24.96, 5.3],
    [-68.6, 102.5, 24.79, 5.4],
    [-100.1, 83.1, 24.69, 5.0],
    [-131.6, 63.6, 24.55, 4.3],
    [-163.0, 44.1, 24.38, 3.6],
    [-194.5, 24.7, 24.23, 2.8],
    [-226.0, 5.3, 24.12, 2.5],
    [-257.7, -13.8, 23.95, 2.5],
    [-289.4, -32.9, 23.81, 2.5],
    [-321.2, -51.8, 23.70, 2.4],
    [-352.9, -70.9, 23.54, 2.4],
    [-384.6, -90.0, 23.41, 2.4],
    [-416.3, -109.0, 23.27, 2.4],
    [-448.0, -128.1, 23.12, 2.5],
    [-479.7, -147.2, 22.98, 2.4],
    [-511.5, -166.2, 22.82, 2.5],
    [-543.2, -185.3, 22.67, 2.6],
    [-574.8, -204.5, 22.43, 2.5],
    [-606.3, -223.8, 22.30, 2.5],
    [-637.7, -243.4, 22.09, 2.4],
    [-668.1, -262.7, 21.85, 2.4],
    [-699.4, -282.5, 21.70, 2.4],
    [-730.6, -302.4, 21.56, 2.6],
    [-761.6, -322.5, 21.40, 2.8],
    [-792.5, -342.8, 21.25, 3.5],
    [-823.2, -363.5, 21.11, 4.4],
    [-853.6, -384.7, 20.91, 5.0],
    [-883.4, -406.5, 20.78, 4.6],
    [-912.0, -426.8, 20.79, 4.8],
    [-935.4, -443.8, 20.69, 5.0],
    [-973.2, -471.8, 20.37, 5.0],
    [-1002.8, -494.0, 20.17, 5.0],
    [-1032.3, -516.3, 20.09, 4.9],
    [-1062.2, -538.1, 19.98, 4.8],
    [-1092.9, -558.8, 19.76, 4.6],
    [-1124.9, -577.4, 19.38, 4.1],
    [-1158.3, -593.2, 18.81, 3.5],
    [-1193.1, -605.7, 17.99, 3.1],
    [-1229.0, -614.6, 17.06, 2.8],
    [-1265.5, -620.3, 16.24, 2.5],
    [-1302.4, -623.3, 15.12, 2.5],
    [-1339.4, -624.5, 13.74, 2.4],
    [-1376.4, -625.4, 12.85, 2.5],
    [-1393.2, -625.8, 12.85, 2.5],
];
/// How far the deck's edges are out from the tracks.
const EDGE: f64 = 2.5;
/// Where the two tracks part far enough for a girder and a pier each, and
/// the piers there that stand alone, for a road runs too near for a pair.
const TWO: f64 = 3.3;
const ALONE: [usize; 6] = [11, 12, 15, 44, 45, 46];

const CONCRETE: Finish = Finish::Paint(0xC3BEB3, 0.9, 0.0);
const SHADED: Finish = Finish::Paint(0xB0ABA1, 0.9, 0.0);
const BED: Finish = Finish::Paint(0x8F8A82, 0.95, 0.0);
const WHITE: Finish = Finish::Paint(0xE4E5E2, 0.6, 0.1);
const TIN: Finish = Finish::Paint(0x8E979B, 0.5, 0.3);
const STEEL: Finish = Finish::Paint(0xA9B0B3, 0.5, 0.3);
const PRECAST: Finish = Finish::Paint(0xC2C1BB, 0.85, 0.0);
const LIFT: Finish = glass(Room::Stair, 0x55646C, 3.7, 3.7);

fn east_run(kit: &mut Kit) {
    deck(kit, EAST.at, 16.56, [0, 12]);
    ramp(kit, EAST.at, 16.56, 0, 88.0);
}

fn milpitas_run(kit: &mut Kit) {
    deck(kit, MILPITAS.at, 14.61, [12, 22]);
    // Its west end stands across from the roofed bridge to the station.
    let f = Frame {
        origin: [76.8, 46.2],
        bearing: 301.1,
    };
    island(kit, &f, 10.5, [-41.0, 73.0], &[-12.9, 14.2, 46.0]);
    tower(kit, &f, [70.8, 0.0], [5.4, 3.6], 17.9);
}

fn middle_run(kit: &mut Kit) {
    deck(kit, MIDDLE.at, 13.11, [22, 32]);
}

fn mall_run(kit: &mut Kit) {
    deck(kit, MALL.at, 11.46, [32, 41]);
}

fn main_run(kit: &mut Kit) {
    deck(kit, MAIN.at, 10.36, [41, 50]);
    let f = Frame {
        origin: [-10.4, -7.6],
        bearing: 306.4,
    };
    island(kit, &f, 10.2, [-72.0, 41.0], &[-26.0, 0.0, 26.0]);
    tower(kit, &f, [-69.8, 0.2], [4.0, 3.6], 18.2);
    footbridge(kit, &f, -63.2);
    tower(kit, &f, [-62.7, 36.6], [7.0, 7.0], 11.6);
}

fn west_run(kit: &mut Kit) {
    deck(kit, WEST.at, 8.81, [50, 59]);
    ramp(kit, WEST.at, 8.81, 59, 72.0);
}

/// The way the line runs at pier `k`.
fn way(k: usize) -> DVec2 {
    let at = |k: usize| DVec2::new(LINE[k][0], LINE[k][1]);
    (at((k + 1).min(LINE.len() - 1)) - at(k.saturating_sub(1))).normalize()
}

/// A stretch of the line seen from a landmark's point `at`, whose ground
/// is `ground` m over the sea.
struct Stretch {
    shift: DVec2,
    ground: f64,
}

impl Stretch {
    fn new(at: (f64, f64), ground: f64) -> Self {
        let shift = to_local(at.0, at.1) - to_local(HERE.0, HERE.1);
        Self { shift, ground }
    }

    /// The point `off` m to the right of the middle of the line at pier `k`.
    fn at(&self, k: usize, off: f64) -> [f64; 2] {
        let middle = DVec2::new(LINE[k][0], LINE[k][1]) - self.shift;
        (middle + way(k).perp() * off).to_array()
    }

    fn deck(&self, k: usize) -> f64 {
        LINE[k][2] - self.ground
    }

    /// A slab from pier `k` to the next, between `offs` m from the middle
    /// at each, its top `rise` m over the deck and `thick` m thick.
    fn slab(
        &self,
        s: &mut Shapes,
        k: usize,
        offs: [[f64; 2]; 2],
        [rise, thick]: [f64; 2],
        of: Finish,
    ) {
        let plan = [
            self.at(k, offs[0][0]),
            self.at(k, offs[0][1]),
            self.at(k + 1, offs[1][1]),
            self.at(k + 1, offs[1][0]),
        ];
        let [a, b] = [self.deck(k) + rise, self.deck(k + 1) + rise];
        let up = bearing(self.at(k, 0.0), self.at(k + 1, 0.0));
        if b >= a {
            s.slab(&plan, [a, b], up, thick, of);
        } else {
            s.slab(&plan, [b, a], up + 180.0, thick, of);
        }
    }
}

/// The deck from pier `from` to pier `to`, and every pier but the last,
/// which the next stretch has.
fn deck(kit: &mut Kit, at: (f64, f64), ground: f64, [from, to]: [usize; 2]) {
    let line = Stretch::new(at, ground);
    for k in from..to {
        let half = [LINE[k][3], LINE[k + 1][3]];
        let edge = half.map(|h| h + EDGE);
        let b = &mut kit.body;
        line.slab(b, k, edge.map(|e| [-e, e]), [0.0, 0.45], CONCRETE);
        for side in [-1.0, 1.0] {
            let curb = edge.map(|e| [e * side - 0.2, e * side + 0.2]);
            line.slab(b, k, curb, [0.2, 0.95], CONCRETE);
            railing(&mut kit.fine, &line, k, edge.map(|e| e * side));
        }
        if half[0].max(half[1]) < TWO {
            line.slab(b, k, [[-2.7, 2.7]; 2], [-0.4, 1.9], SHADED);
        } else {
            for side in [-1.0, 1.0] {
                let girder = half.map(|h| [h * side - 1.5, h * side + 1.5]);
                line.slab(b, k, girder, [-0.4, 1.9], SHADED);
            }
        }
        pier(kit, &line, k);
    }
}

/// The railing along the deck's edge from pier `k` to the next, `offs` m
/// from the middle at each: three rails on posts about 6 m apart.
fn railing(s: &mut Shapes, line: &Stretch, k: usize, offs: [f64; 2]) {
    let ends = [0, 1].map(|i| {
        let [x, z] = line.at(k + i, offs[i]);
        DVec3::new(x, line.deck(k + i), z)
    });
    let at = |t: f64, rise: f64| (ends[0].lerp(ends[1], t) + DVec3::Y * rise).to_array();
    for (rise, size) in [(0.5, 0.06), (0.8, 0.06), (1.15, 0.1)] {
        s.bar(at(0.0, rise), at(1.0, rise), size, STEEL);
    }
    for p in 0..6 {
        let t = f64::from(p) / 6.0;
        s.bar(at(t, 0.1), at(t, 1.15), 0.09, STEEL);
    }
}

/// A round pier under each track, or one for both with a crosshead where
/// the tracks have parted, and the pole and arms that carry the wires.
fn pier(kit: &mut Kit, line: &Stretch, k: usize) {
    let (y, half) = (line.deck(k), LINE[k][3]);
    let feet = if half < TWO || ALONE.contains(&k) {
        vec![line.at(k, 0.0)]
    } else {
        vec![line.at(k, -half), line.at(k, half)]
    };
    let mut top = y - 2.2;
    if half >= TWO && feet.len() == 1 {
        let across = bearing([0.0, 0.0], way(k).perp().to_array());
        let head = rect(feet[0], [2.0 * half + 2.6, 2.0], across);
        kit.body.extrude(&head, y - 3.3, top, CONCRETE, CONCRETE);
        top = y - 3.2;
    }
    for &foot in &feet {
        kit.body.cylinder(foot, 1.1, 0.0, top, CONCRETE, CONCRETE);
        kit.fine.cylinder(foot, 1.2, 0.0, 1.0, CONCRETE, CONCRETE);
    }
    kit.posts(&feet, 1.15);
    let f = &mut kit.fine;
    let up = |off: f64, rise: f64| {
        let [x, z] = line.at(k, off);
        [x, y + rise, z]
    };
    f.bar(up(0.0, -0.1), up(0.0, 6.6), 0.22, STEEL);
    f.bar(up(-half - 0.3, 5.7), up(half + 0.3, 5.7), 0.12, STEEL);
}

/// The ramp from the ground up to the deck's end at pier `k`, `back` m
/// long away from it along the line, between concrete walls.
fn ramp(kit: &mut Kit, at: (f64, f64), ground: f64, k: usize, back: f64) {
    let line = Stretch::new(at, ground);
    let y = line.deck(k);
    let toward = if k == 0 { way(k) } else { -way(k) };
    let up = bearing([0.0, 0.0], toward.to_array());
    let foot = Frame {
        origin: line.at(k, 0.0),
        bearing: up + 180.0,
    };
    let edge = LINE[k][3] + EDGE;
    let bed = foot.block([0.0, back], [-edge, edge]);
    kit.body.sloped(&bed, 0.0, [0.3, y], up, CONCRETE, BED);
    for v in [-edge, edge - 0.28] {
        let wall = foot.block([0.0, back], [v, v + 0.28]);
        let tops = [1.2, y + 0.9];
        kit.body.sloped(&wall, 0.0, tops, up, CONCRETE, CONCRETE);
    }
    kit.solid(&bed);
}

/// An island between the tracks, from `ends[0]` to `ends[1]` m along `f`,
/// the tracks `y` m up, with grey gabled roofs on white posts at `roofs`.
fn island(kit: &mut Kit, f: &Frame, y: f64, ends: [f64; 2], roofs: &[f64]) {
    let b = &mut kit.body;
    b.extrude(&f.block(ends, [-3.6, 3.6]), y, y + 0.35, WHITE, BED);
    for &u in roofs {
        let gable = [y + 3.4, y + 4.7];
        let size = [17.6, 5.0];
        b.roof(f.at(u, 0.0), size, f.bearing, gable, false, [TIN, WHITE]);
        for v in [-1.7, 1.7] {
            let [p, q] = [f.at(u - 8.4, v), f.at(u + 8.4, v)];
            let h = y + 3.4;
            kit.fine.bar([p[0], h, p[1]], [q[0], h, q[1]], 0.28, WHITE);
            for d in [-7.6, -2.5, 2.5, 7.6] {
                let [x, z] = f.at(u + d, v);
                kit.fine.bar([x, y + 0.3, z], [x, h, z], 0.26, WHITE);
            }
        }
    }
}

/// A precast tower of stairs or a lift about `[u, v]`, `size` = [along,
/// across] m, with a window in white squares on every side of each storey.
fn tower(kit: &mut Kit, f: &Frame, [u, v]: [f64; 2], size: [f64; 2], top: f64) {
    let [a, c] = size.map(|s| s / 2.0);
    let shaft = f.block([u - a, u + a], [v - c, v + c]);
    kit.body.extrude(&shaft, 0.0, top, PRECAST, TIN);
    let cap = f.block([u - a - 0.2, u + a + 0.2], [v - c - 0.2, v + c + 0.2]);
    kit.body.extrude(&cap, top - 0.5, top, PRECAST, TIN);
    kit.solid(&shaft);
    let storeys = (top / 3.7).floor();
    let storey = (top - 0.6) / storeys;
    let [wa, wc] = [a - 0.6, c - 0.6];
    for k in 0..storeys as usize {
        let from = storey * k as f64 + 0.9;
        let to = from + storey - 1.2;
        for (along, across) in [(wa, c + 0.04), (a + 0.04, wc)] {
            let glass = f.block([u - along, u + along], [v - across, v + across]);
            kit.body.extrude(&glass, from, to, LIFT, LIFT);
        }
        for (turn, wide, out) in [(90.0, wa, c), (270.0, wa, c), (0.0, wc, a), (180.0, wc, a)] {
            let facing = f.bearing + turn;
            let middle = DVec2::from(f.at(u, v)) + dir(facing) * (out + 0.04);
            let half = dir(facing - 90.0) * wide;
            let ends = [middle - half, middle + half].map(|p| p.to_array());
            let grid = [1.0, 0.9, 0.1];
            curtain(&mut kit.fine, ends, facing, [from, to, to], grid, WHITE);
        }
    }
}

/// The white footbridge from the median over the parkway's eastbound side
/// at `u`: a deck between two bowed frames of square bars.
fn footbridge(kit: &mut Kit, f: &Frame, u: f64) {
    const FROM: f64 = 2.0;
    const TO: f64 = 33.2;
    const PIECES: usize = 16;
    let bow = |k: usize| {
        let t = k as f64 / PIECES as f64;
        (FROM + (TO - FROM) * t, 4.0 * t * (1.0 - t))
    };
    let deck = f.block([u - 2.3, u + 2.3], [FROM, TO]);
    kit.body.extrude(&deck, 5.0, 5.5, WHITE, BED);
    for side in [u - 2.3, u + 2.3] {
        let up = |k: usize, y: f64, rise: f64| {
            let (v, bow) = bow(k);
            let [x, z] = f.at(side, v);
            [x, y + rise * bow, z]
        };
        for k in 0..PIECES {
            kit.body
                .bar(up(k, 7.4, 1.1), up(k + 1, 7.4, 1.1), 0.24, WHITE);
        }
        for y in [5.7, 6.5] {
            kit.fine.bar(up(0, y, 0.0), up(PIECES, y, 0.0), 0.16, WHITE);
        }
        for k in 0..=PIECES {
            kit.fine.bar(up(k, 5.2, 0.0), up(k, 7.4, 1.1), 0.18, WHITE);
        }
    }
}
