//! Little Saigon on Story Road: the peach shopping mall behind its parking
//! lot, with a tall arched portico on white columns between two lower ones,
//! a white statue of the general Trần Hưng Đạo pointing over a round
//! fountain and two stone lions before it; and the two-story arcaded
//! building beside the lot, with arched windows under white cornices.
//!
//! Sources: the outlines are OpenStreetMap's ways 28678080 and 35013356
//! (© OpenStreetMap contributors, ODbL), squared to a tenth of a meter.
//! Heights are measured from the USGS 3DEP lidar survey of 2020 (public
//! domain): the portico's lintel at 7.3 m, its arch's crown at 10.5 and its
//! cornice at 14.1, the lower ones' at 11.6, the mall's at 9, its arcades'
//! at 6.8, the arcaded building's at 5.7 and 9.6. Colors, columns, windows
//! and the statue are by eye from photographs on Wikimedia Commons (2021).

use super::kit::{
    arch, arch_curve, bearing, circle, dir, inset, rect, Dome, Finish, Kit, Room, Shapes,
};
use super::{Landmark, Replace};
use bevy::math::DVec2;

/// Where both are measured from: at the lot's edge.
pub(super) const AT: (f64, f64) = (37.332400, -121.856450);

pub const LITTLE_SAIGON: Landmark = Landmark {
    name: "Little Saigon",
    at: AT,
    replaces: &[Replace::Containing(37.333318, -121.856609)],
    bounds: [[-116.0, -1.5, -204.0], [56.0, 16.0, 12.0]],
    build: mall,
};

pub const ARCADED_BUILDING: Landmark = Landmark {
    name: "Little Saigon, the arcaded building",
    at: AT,
    replaces: &[Replace::Containing(37.332494, -121.856248)],
    bounds: [[-16.0, -1.5, -46.0], [50.0, 13.0, 32.0]],
    build: arcaded_building,
};

const PEACH: Finish = Finish::Stucco(0xDDB083);
const CREAM: Finish = Finish::Stucco(0xE2D2BE);
const WHITE: Finish = Finish::Paint(0xE8E3DA, 0.8, 0.0);
/// The brown line under the arcaded building's cornice.
const BROWN: Finish = Finish::Paint(0xA48470, 0.8, 0.0);
/// The columns' dark red footings.
const FOOTING: Finish = Finish::Paint(0x74291E, 0.6, 0.0);
pub(super) const DECK: Finish = Finish::Deck(2);
const MARBLE: Finish = Finish::Paint(0xF0EFEA, 0.6, 0.0);
const GRANITE: Finish = Finish::Paint(0xB9B2A2, 0.7, 0.0);
/// The fountain's ochre wall and its water.
const OCHRE: Finish = Finish::Paint(0xD0A24A, 0.8, 0.0);
const WATER: Finish = Finish::Paint(0x5E9A98, 0.1, 0.0);
const SIGN: Finish = Finish::Paint(0x9E2029, 0.5, 0.0);
pub(super) const SHOP: Finish = Finish::Glass {
    room: Room::Shop,
    tint: 0x4A5A60,
    floor: 4.5,
    ground: 4.5,
};
/// The mall's green-tinted entrance walls.
const LOBBY: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: 0x2E5E52,
    floor: 7.0,
    ground: 7.0,
};
const OFFICE: Finish = Finish::Glass {
    room: Room::Office,
    tint: 0x55636C,
    floor: 5.4,
    ground: 5.4,
};
const BAR: Finish = Finish::Ink {
    rgb: 0xDCD8CF,
    under: 0x55636C,
    rough: 0.7,
    metal: 0.0,
};

/// The bearing the fronts face, toward Story Road.
pub(super) const STREET: f64 = 140.2;
pub(super) const EAST: f64 = STREET - 90.0;

/// The point `u` m along Story Road eastward and `v` m toward it.
pub(super) fn at(u: f64, v: f64) -> [f64; 2] {
    let p = dir(EAST) * u + dir(STREET) * v;
    [p.x, p.y]
}

pub(super) fn block(u: [f64; 2], v: [f64; 2]) -> Vec<[f64; 2]> {
    let middle = at((u[0] + u[1]) / 2.0, (v[0] + v[1]) / 2.0);
    rect(middle, [(v[1] - v[0]).abs(), (u[1] - u[0]).abs()], STREET)
}

fn plan(corners: &[[f64; 2]]) -> Vec<[f64; 2]> {
    corners.iter().map(|&[u, v]| at(u, v)).collect()
}

/// A white cornice in two steps round `outline`, up to `top` m.
fn cornice(s: &mut Shapes, outline: &[[f64; 2]], top: f64, out: f64) {
    for (by, from, to) in [(out / 2.0, top - 0.75, top - 0.35), (out, top - 0.38, top)] {
        s.extrude(&inset(outline, -by), from, to, WHITE, DECK);
    }
}

fn mall(kit: &mut Kit) {
    // The hall, set back behind the porticoes.
    let hall = plan(&[
        [-3.4, -38.9],
        [30.3, -38.9],
        [30.3, -41.9],
        [56.3, -41.9],
        [56.3, -38.9],
        [88.4, -38.9],
        [88.4, -168.5],
        [-3.4, -168.5],
    ]);
    kit.body.extrude(&hall, 0.0, 8.4, PEACH, DECK);
    cornice(&mut kit.body, &hall, 9.0, 0.6);
    kit.solid(&hall);
    for u in [[3.6, 24.5], [61.5, 81.8]] {
        arcade(kit, u);
    }
    let east = block([88.3, 92.6], [-83.3, -72.9]);
    kit.body.extrude(&east, 0.0, 10.8, PEACH, DECK);
    cornice(&mut kit.body, &east, 11.5, 0.6);
    kit.solid(&east);

    let middle = Portico {
        front: at(MIDDLE, -29.4),
        facing: STREET,
        half: 6.0,
        depth: 12.4,
        arch: 3.2,
        lintel: 7.3,
        top: 14.1,
    };
    middle.draw(
        kit,
        &[
            [-5.35, 0.6],
            [-3.8, 0.6],
            [3.8, 0.6],
            [5.35, 0.6],
            [-5.35, 4.4],
            [5.35, 4.4],
        ],
    );
    for side in [-1.0, 1.0] {
        let wing = Portico {
            front: at(MIDDLE + 9.5 * side, -34.3),
            half: 3.5,
            depth: 7.5,
            arch: 1.95,
            top: 11.6,
            ..middle
        };
        wing.draw(
            kit,
            &[[2.85 * side, 0.6], [-2.75 * side, 0.6], [2.85 * side, 5.0]],
        );
        let lion = at(MIDDLE + 5.0 * side, -27.6);
        lion_at(&mut kit.fine, lion);
        kit.solid(&rect(lion, [1.5, 0.9], STREET));
    }
    // The entrances' glass at the back of the porticoes.
    let back = |u: f64| {
        let [x, z] = at(u, -41.86);
        [x, 0.0, z]
    };
    let f = &mut kit.fine;
    for (u, half) in [(MIDDLE, 4.6), (MIDDLE - 9.5, 2.3), (MIDDLE + 9.5, 2.3)] {
        let glass = [[-half, 0.1], [half, 0.1], [half, 6.9], [-half, 6.9]];
        f.pane(&glass, back(u), STREET, LOBBY);
        let mut bars: Vec<[[f64; 2]; 2]> =
            [2.6, 4.0, 5.4].map(|y| [[-half, y], [half, y]]).to_vec();
        let count = (half / 0.8) as i32;
        bars.extend(
            (-count..=count).map(|k| [[f64::from(k) * 1.15, 0.1], [f64::from(k) * 1.15, 6.9]]),
        );
        bars.retain(|b| b[0][0].abs() <= half);
        let [x, y, z] = back(u);
        let p = DVec2::new(x, z) + dir(STREET) * 0.02;
        f.strokes([p.x, y, p.y], STREET, &bars, 0.09, BAR);
    }
    f.door_drawn(back(MIDDLE), STREET, 4.0);
    name(kit);
    statue(kit);
}

/// The middle of the portico along the front.
const MIDDLE: f64 = 43.3;

/// The mall's name, letter by letter over the portico's arch.
fn name(kit: &mut Kit) {
    let text = "LITTLE SAIGON";
    let (middle, radius) = ([MIDDLE, 6.75], 4.75);
    let last = text.len() as f64 - 1.0;
    for (k, letter) in text.chars().enumerate() {
        if letter == ' ' {
            continue;
        }
        let turn = (f64::from(k as u32) / last - 0.5) * 122f64.to_radians();
        let [x, z] = at(middle[0] + radius * turn.sin(), -29.4 + 0.03);
        let foot = [x, middle[1] + radius * turn.cos(), z];
        kit.signature
            .weighted_letters(foot, STREET, &letter.to_string(), 0.85, 0.2, SIGN);
    }
}

/// A square porch open below on round columns: walls over a white lintel
/// `lintel` m up, a round arch of radius `arch` m cut into its front, and
/// a cornice up to `top` m.
#[derive(Clone, Copy)]
struct Portico {
    /// The middle of its front, and the bearing it faces.
    front: [f64; 2],
    facing: f64,
    half: f64,
    depth: f64,
    arch: f64,
    lintel: f64,
    top: f64,
}

impl Portico {
    /// The point `u` m to the right of the front's middle, as one faces it,
    /// and `back` m in from the front.
    fn at(&self, u: f64, back: f64) -> [f64; 2] {
        let p = DVec2::from(self.front) + dir(self.facing - 90.0) * u - dir(self.facing) * back;
        p.to_array()
    }

    fn block(&self, u: [f64; 2], back: [f64; 2]) -> Vec<[f64; 2]> {
        let middle = self.at((u[0] + u[1]) / 2.0, (back[0] + back[1]) / 2.0);
        rect(middle, [back[1] - back[0], u[1] - u[0]], self.facing)
    }

    /// Draws it on columns that stand at `columns`, [to the right, back].
    fn draw(&self, kit: &mut Kit, columns: &[[f64; 2]]) {
        const THICK: f64 = 0.9;
        let Portico {
            half,
            depth,
            arch,
            lintel,
            top,
            ..
        } = *self;
        let b = &mut kit.body;
        let walls = top - 0.7;
        let crown = lintel + arch + 0.15;
        b.extrude(
            &self.block([-half, half], [0.0, depth]),
            crown,
            walls,
            PEACH,
            CREAM,
        );
        cornice(b, &self.block([-half, half], [0.0, depth]), top, 0.95);
        // The wall over the entrance, seen through the arch.
        let back = self.block([-half, half], [depth - 0.4, depth]);
        b.extrude(&back, lintel - 0.02, crown + 0.05, PEACH, PEACH);
        let mut face = vec![[-half, lintel - 0.02]];
        face.extend(arch_curve(2.0 * arch, [lintel, arch], 10));
        face.extend([
            [half, lintel - 0.02],
            [half, crown + 0.05],
            [-half, crown + 0.05],
        ]);
        let [x, z] = self.at(0.0, THICK / 2.0);
        b.upright(&face, [x, 0.0, z], self.facing, THICK, PEACH);
        for side in [-1.0, 1.0] {
            let edge = |a: f64, b: f64| if side > 0.0 { [a, b] } else { [-b, -a] };
            let wall = self.block(edge(half - THICK, half), [THICK - 0.05, depth]);
            b.extrude(&wall, lintel - 0.02, crown + 0.05, PEACH, PEACH);
            // The lintel, in two pieces either side of the arch.
            let out = 0.08;
            let front = self.block(edge(arch, half + out), [-out, THICK + 0.3]);
            b.extrude(&front, lintel - 0.65, lintel, WHITE, WHITE);
            let along = self.block(edge(half - THICK - 0.1, half + out), [THICK, depth]);
            b.extrude(&along, lintel - 0.65, lintel, WHITE, WHITE);
        }
        // The white band round the arch.
        let mut hood = arch_curve(2.0 * arch + 1.5, [lintel, arch + 0.75], 10);
        hood.extend(arch_curve(2.0 * arch, [lintel, arch], 10).into_iter().rev());
        let [x, z] = self.at(0.0, 0.0);
        kit.fine
            .upright(&hood, [x, 0.0, z], self.facing, 0.12, WHITE);
        for &[u, back] in columns {
            let c = self.at(u, back);
            b.extrude(
                &rect(c, [1.4, 1.4], self.facing),
                0.0,
                0.9,
                FOOTING,
                FOOTING,
            );
            b.extrude(&circle(c, 0.52, 8), 0.85, lintel - 0.6, WHITE, WHITE);
            kit.fine.extrude(
                &circle(c, 0.66, 8),
                lintel - 1.35,
                lintel - 1.0,
                WHITE,
                WHITE,
            );
        }
        let feet: Vec<[f64; 2]> = columns.iter().map(|&[u, back]| self.at(u, back)).collect();
        kit.posts(&feet, 0.75);
    }
}

/// A row of arched shopfronts standing out of the mall's front, under a
/// cornice of its own.
fn arcade(kit: &mut Kit, u: [f64; 2]) {
    let walls = block(u, [-39.0, -34.4]);
    kit.body.extrude(&walls, 0.0, 6.2, PEACH, DECK);
    cornice(&mut kit.body, &walls, 6.8, 0.6);
    kit.solid(&walls);
    let count = 4;
    let bay = (u[1] - u[0]) / f64::from(count);
    for k in 0..count {
        let middle = u[0] + bay * (f64::from(k) + 0.5);
        let on = |out: f64| {
            let [x, z] = at(middle, -34.4 + out);
            [x, 0.0, z]
        };
        let f = &mut kit.fine;
        f.upright(&arch(4.4, [2.6, 2.7], 2.2), on(0.0), STREET, 0.16, WHITE);
        f.pane(&arch(3.2, [0.1, 2.7], 1.6), on(0.1), STREET, SHOP);
        let bars = [
            [[0.0, 0.1], [0.0, 4.3]],
            [[0.0, 2.7], [-1.13, 3.83]],
            [[0.0, 2.7], [1.13, 3.83]],
            [[-1.6, 2.7], [1.6, 2.7]],
        ];
        f.strokes(on(0.12), STREET, &bars, 0.08, BAR);
    }
    for k in 0..=count {
        let middle = u[0] + 0.35 + (u[1] - u[0] - 0.7) * f64::from(k) / f64::from(count);
        let post = block([middle - 0.35, middle + 0.35], [-34.5, -34.05]);
        kit.fine.extrude(&post, 0.0, 2.75, WHITE, WHITE);
    }
}

/// The general in white stone on three steps of granite, one arm out toward
/// the street, in a round pool.
fn statue(kit: &mut Kit) {
    let c = at(MIDDLE, -22.5);
    let b = &mut kit.body;
    b.ring(c, [2.9, 3.3], 0.0, 0.55, OCHRE);
    b.cylinder(c, 2.95, 0.0, 0.4, WATER, WATER);
    for (size, from, to) in [(2.4, 0.3, 1.35), (1.8, 1.3, 1.75), (1.35, 1.7, 2.1)] {
        let step = rect(c, [size, size], STREET);
        b.extrude(&step, from, to, GRANITE, GRANITE);
    }
    kit.solid(&circle(c, 3.3, 12));
    let f = &mut kit.fine;
    // Boots, the coat's skirt, the chest, shoulders, head and helmet.
    let on = |right: f64, out: f64, y: f64| {
        let p = DVec2::from(c) + dir(EAST) * right + dir(STREET) * out;
        [p.x, y, p.y]
    };
    for (right, out) in [(-0.22, 0.12), (0.22, -0.1)] {
        f.bar(
            on(right, out, 2.05),
            on(right * 0.8, out * 0.3, 2.95),
            0.26,
            MARBLE,
        );
    }
    f.turned(
        c,
        &[[0.5, 2.7], [0.34, 3.25], [0.42, 3.75], [0.2, 3.95]],
        8,
        STREET,
        MARBLE,
    );
    f.turned(
        c,
        &[[0.13, 3.9], [0.19, 4.05], [0.2, 4.2], [0.0, 4.42]],
        8,
        STREET,
        MARBLE,
    );
    f.bar(on(-0.36, 0.0, 3.72), on(-0.62, 0.95, 3.85), 0.17, MARBLE);
    f.bar(on(0.38, 0.0, 3.7), on(0.55, 0.1, 3.1), 0.17, MARBLE);
    f.bar(on(0.45, 0.35, 3.15), on(0.62, -0.5, 2.55), 0.07, MARBLE);
}

/// A white stone lion sitting on a block, looking to the street.
fn lion_at(s: &mut Shapes, c: [f64; 2]) {
    let p = |out: f64| (DVec2::from(c) + dir(STREET) * out).to_array();
    s.extrude(&rect(c, [1.3, 0.8], STREET), 0.0, 0.55, MARBLE, MARBLE);
    s.turned(
        p(-0.15),
        &[[0.42, 0.5], [0.4, 0.9], [0.26, 1.45]],
        8,
        STREET,
        MARBLE,
    );
    let mane = Dome {
        center: p(0.12),
        radius: 0.3,
        base: 1.3,
        rise: 0.75,
    };
    s.dome(&mane, MARBLE);
    for side in [-0.2, 0.2] {
        let leg = DVec2::from(p(0.3)) + dir(EAST) * side;
        s.extrude(
            &rect(leg.to_array(), [0.2, 0.2], STREET),
            0.5,
            1.3,
            MARBLE,
            MARBLE,
        );
    }
}

/// The two-story building beside the lot: a white-columned ground floor
/// under a band of peach arches, arched windows over it, and a porch like
/// the mall's toward the lot.
fn arcaded_building(kit: &mut Kit) {
    let walls = plan(&[
        [-1.4, -14.6],
        [21.7, -14.2],
        [21.7, -10.5],
        [24.8, -10.5],
        [24.8, -7.0],
        [31.0, -7.0],
        [31.0, 30.1],
        [24.8, 30.1],
        [24.8, 33.7],
        [-1.4, 33.7],
    ]);
    let b = &mut kit.body;
    b.extrude(&walls, 0.0, 8.95, CREAM, DECK);
    for (out, from, to, finish) in [
        (0.12, 3.05, 3.35, WHITE),
        (0.05, 3.3, 5.2, PEACH),
        (0.16, 5.15, 5.45, WHITE),
        (0.3, 5.42, 5.7, WHITE),
        (0.05, 8.2, 8.65, BROWN),
    ] {
        b.extrude(&inset(&walls, -out), from, to, finish, finish);
    }
    cornice(b, &walls, 9.6, 0.75);
    kit.solid(&walls);
    let n = walls.len();
    for k in 0..n {
        let (a, b) = (walls[k], walls[(k + 1) % n]);
        // The corners run clockwise seen from above: out is to the left.
        bays(kit, [a, b], bearing(a, b) - 90.0);
    }
    let porch = Portico {
        front: at(34.6, 11.6),
        facing: EAST,
        half: 4.7,
        depth: 3.7,
        arch: 2.7,
        lintel: 6.4,
        top: 11.6,
    };
    porch.draw(kit, &[[-4.0, 0.6], [4.0, 0.6]]);
}

/// The bays along a wall from `a` to `b` that faces `facing`: a pair of
/// columns' width of white between shop windows, an arch over each, and an
/// arched window over that.
fn bays(kit: &mut Kit, [a, b]: [[f64; 2]; 2], facing: f64) {
    let (a, b) = (DVec2::from(a), DVec2::from(b));
    let length = a.distance(b);
    if length < 3.0 {
        return;
    }
    let count = (length / 3.95).round().max(1.0) as u32;
    let bay = length / f64::from(count);
    let half = (bay / 2.0 - 0.5).min(1.35);
    let along = (b - a) / length;
    let f = &mut kit.fine;
    for k in 0..count {
        let middle = a + along * bay * (f64::from(k) + 0.5);
        let on = |out: f64| {
            let p = middle + dir(facing) * out;
            [p.x, 0.0, p.y]
        };
        f.pane(
            &arch(2.0 * half, [3.38, 3.42], half),
            on(0.07),
            facing,
            WHITE,
        );
        f.pane(
            &arch(2.0 * half - 0.9, [3.38, 3.42], half - 0.45),
            on(0.09),
            facing,
            SHOP,
        );
        let shop = [[-half, 0.2], [half, 0.2], [half, 3.0], [-half, 3.0]];
        f.pane(&shop, on(0.02), facing, SHOP);
        let top = 0.8 * half;
        f.pane(&arch(2.0 * top, [6.0, 6.9], top), on(0.02), facing, OFFICE);
        let bars = [
            [[0.0, 0.2], [0.0, 3.0]],
            [[-top, 6.9], [top, 6.9]],
            [[0.0, 6.0], [0.0, 6.9 + top]],
        ];
        f.strokes(on(0.04), facing, &bars, 0.07, BAR);
    }
    for k in 0..=count {
        let t = (bay * f64::from(k)).clamp(0.3, length - 0.3);
        let p = a + along * t + dir(facing) * 0.12;
        let post = rect(p.to_array(), [0.3, 0.6], facing);
        f.extrude(&post, 0.0, 3.1, WHITE, WHITE);
    }
}
