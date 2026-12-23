//! The Robert F. Peckham federal building and courthouse (1984), 280 South
//! 1st Street, a whole block of pale concrete along San Carlos Street. A
//! low wing stands there on stout round columns, with two long ribbons of
//! windows under white sunshades; blank white blocks, scored by level
//! joints, step up behind it and back from 1st and 2nd Streets toward an
//! open court. Over the court lies a white steel lattice, its seven folds
//! of glass and sheet sloping from the tall north block down to the wing.
//!
//! Sources: the outline, the heights, the flagpoles and the memorial are
//! OpenStreetMap's (way 39020086 and the parts in it, way 1432665954,
//! nodes 12512709634, 12512709635, 13185019572 and 13185019573; ©
//! OpenStreetMap contributors, ODbL). The year is the Federal Judicial
//! Center's. The rest is by eye from its photograph and from others on
//! Wikimedia Commons, for shape and color only; the front on 2nd Street is
//! drawn as the one on 1st.

use super::kit::{bearing, circle, dir, rect, Finish, Kit, Room, Shapes};
use super::{Landmark, Replace};
use bevy::math::DVec2;

pub const FEDERAL_BUILDING: Landmark = Landmark {
    name: "Robert F. Peckham Federal Building",
    // In the court, a little in from 1st Street.
    at: (37.332062, -121.887088),
    replaces: &[Replace::Named(
        "Robert F. Peckham United States Courthouse and Federal Building",
    )],
    bounds: [[-42.0, -1.8, -73.0], [75.0, 27.0, 44.0]],
    build,
};

/// Pale concrete with a joint every half floor.
const WALL: Finish = Finish::Panels {
    rgb: 0xE4DFD1,
    size: [9.0, 1.75],
    joint: 0.06,
    tone: 0.12,
};
const CONCRETE: Finish = Finish::Paint(0xE2DCCB, 0.85, 0.0);
const LIP: Finish = Finish::Paint(0xCDC5B2, 0.85, 0.0);
const WHITE: Finish = Finish::Paint(0xF1F1EC, 0.55, 0.0);
const GRAVEL: Finish = Finish::Paint(0x8B7B67, 0.95, 0.0);
const BRICK: Finish = Finish::Paint(0x84503F, 0.9, 0.0);
const BRONZE: Finish = Finish::Paint(0x5B4634, 0.5, 0.5);
/// The folds' steep sides, glass over a bright court.
const PANES: Finish = Finish::Paint(0x71828E, 0.25, 0.1);
const OFFICE: Finish = glass(Room::Office);
const LOBBY: Finish = glass(Room::Lobby);
const TRIM: Finish = Finish::Ink {
    rgb: 0xE2DCCB,
    under: 0x2C363B,
    rough: 0.7,
    metal: 0.0,
};

const fn glass(room: Room) -> Finish {
    Finish::Glass {
        room,
        tint: 0x2C363B,
        floor: 3.5,
        ground: GROUND as f32,
    }
}

const ALONG: f64 = 149.2;
const FRONT: f64 = ALONG - 90.0;
/// Below the sidewalk at the lowest corner.
const FOOT: f64 = -0.7;
/// Under the floors that stand over the open ground floor.
const GROUND: f64 = 3.5;
/// The low wing's roof.
const WING: f64 = 12.1;
/// The windows of the second floor; each floor is 3.5 m over the last.
const SILL: f64 = 5.0;
const HEAD: f64 = 7.0;
/// Halfway from 1st to 2nd Street, twice.
const ACROSS: f64 = 133.4;

/// The point `u` m down 1st Street and `v` m across it, as the block of the
/// California Theatre over the way is measured.
fn at(u: f64, v: f64) -> [f64; 2] {
    let p = dir(ALONG) * (u + 146.0) + dir(FRONT) * (v - 45.0);
    [p.x, p.y]
}

fn block([u0, u1]: [f64; 2], [v0, v1]: [f64; 2]) -> Vec<[f64; 2]> {
    let corners = [[u0, v0], [u1, v0], [u1, v1], [u0, v1]];
    corners.map(|[u, v]| at(u, v)).to_vec()
}

/// A block with its upright edges eased, as all of them are here.
fn eased([u0, u1]: [f64; 2], [v0, v1]: [f64; 2]) -> Vec<[f64; 2]> {
    const E: f64 = 0.4;
    let corners = [
        [u0 + E, v0],
        [u1 - E, v0],
        [u1, v0 + E],
        [u1, v1 - E],
        [u1 - E, v1],
        [u0 + E, v1],
        [u0, v1 - E],
        [u0, v0 + E],
    ];
    corners.map(|[u, v]| at(u, v)).to_vec()
}

/// One upright face of the building.
struct Face {
    middle: DVec2,
    facing: f64,
    length: f64,
}

impl Face {
    /// The face between two corners, left and right as seen from in front.
    fn new([ul, vl]: [f64; 2], [ur, vr]: [f64; 2]) -> Self {
        let (left, right) = (at(ul, vl), at(ur, vr));
        let [a, b] = [left, right].map(DVec2::from);
        Face {
            middle: (a + b) / 2.0,
            facing: bearing(left, right) + 90.0,
            length: a.distance(b),
        }
    }

    /// The point `s` m right of the middle, `y` m up and `out` m in front.
    fn on(&self, s: f64, y: f64, out: f64) -> [f64; 3] {
        let p = self.middle + dir(self.facing - 90.0) * s + dir(self.facing) * out;
        [p.x, y, p.y]
    }

    /// The block between spans across the face and out from it.
    fn block(&self, [s0, s1]: [f64; 2], [o0, o1]: [f64; 2]) -> Vec<[f64; 2]> {
        let [x, _, z] = self.on((s0 + s1) / 2.0, 0.0, (o0 + o1) / 2.0);
        rect([x, z], [s1 - s0, o1 - o0], self.facing - 90.0)
    }
}

/// An upright rectangle `width` m wide about its middle.
fn oblong(width: f64, [y0, y1]: [f64; 2]) -> [[f64; 2]; 4] {
    let h = width / 2.0;
    [[-h, y0], [h, y0], [h, y1], [-h, y1]]
}

fn build(kit: &mut Kit) {
    blocks(kit);
    slots(&mut kit.fine);
    wing(kit);
    court(kit);
    canopy(kit);
    streets(kit);
}

/// The white blocks and their gravel roofs, over a dark ground floor set
/// back under them.
fn blocks(kit: &mut Kit) {
    let b = &mut kit.body;
    for (u, v) in [
        ([-190.2, -182.2], [27.3, 106.4]),
        ([-182.2, -156.6], [33.5, 100.1]),
        ([-134.7, -118.4], [33.2, 100.2]),
    ] {
        b.extrude(&block(u, v), 0.0, GROUND + 0.1, LOBBY, GRAVEL);
    }
    for (u, v, y) in [
        ([-192.2, -182.2], [25.3, 108.4], [GROUND, 20.85]),
        ([-182.2, -173.0], [28.3, 105.4], [GROUND, 25.85]),
        // The top of the north block hangs over the wall below it.
        ([-173.0, -154.6], [31.3, 102.3], [12.2, 22.65]),
        ([-166.5, -154.2], [32.4, 101.2], [GROUND, 12.3]),
        ([-136.7, -127.6], [31.2, 102.2], [GROUND, WING]),
        ([-127.6, -118.4], [28.1, 105.2], [GROUND, WING]),
        ([-127.6, -117.5], [79.9, 105.0], [WING - 0.5, 16.6]),
        ([-127.6, -117.5], [28.4, 53.5], [WING - 0.5, 16.3]),
        ([-124.4, -120.5], [61.7, 71.8], [WING - 0.5, 16.0]),
        ([-173.5, -164.0], [62.0, 72.0], [22.0, 25.8]),
    ] {
        let outline = eased(u, v);
        if y[0] == GROUND {
            kit.solid(&outline);
        }
        let b = &mut kit.body;
        b.extrude(&outline, y[0], y[1], WALL, CONCRETE);
        let gravel = block([u[0] + 0.4, u[1] - 0.4], [v[0] + 0.4, v[1] - 0.4]);
        b.extrude(&gravel, y[1] - 0.5, y[1] + 0.06, GRAVEL, GRAVEL);
    }
    let back = block([-173.0, -166.0], [34.6, 99.0]);
    kit.solid(&back);
    kit.body.extrude(&back, GROUND, 12.3, WALL, CONCRETE);
}

/// Windows in the returns where the blocks step back, one to a floor.
fn slots(f: &mut Shapes) {
    let mut slot = |a: [f64; 2], b: [f64; 2], floors: u32| {
        let face = Face::new(a, b);
        for k in 0..floors {
            let up = 3.5 * f64::from(k);
            let pane = oblong(face.length - 0.7, [SILL + up, HEAD + up]);
            f.pane(&pane, face.on(0.0, 0.0, 0.03), face.facing, OFFICE);
            let h = face.length / 2.0 - 0.35;
            let shade = [[-h, HEAD + up - 0.6], [h, HEAD + up - 0.6]];
            f.strokes(face.on(0.0, 0.0, 0.06), face.facing, &[shade], 0.12, TRIM);
        }
    };
    slot([-182.2, 25.3], [-182.2, 28.3], 4);
    slot([-182.2, 105.4], [-182.2, 108.4], 4);
    slot([-173.0, 28.3], [-173.0, 31.3], 5);
    slot([-173.0, 102.3], [-173.0, 105.4], 5);
    slot([-170.8, 34.6], [-166.5, 34.6], 2);
    slot([-166.5, 99.0], [-170.8, 99.0], 2);
    slot([-118.4, 28.1], [-118.4, 25.1], 2);
    slot([-118.4, 108.2], [-118.4, 105.2], 2);
    slot([-127.6, 31.2], [-127.6, 28.1], 2);
    slot([-127.6, 105.2], [-127.6, 102.2], 2);
}

/// The wing along San Carlos Street: concrete bands on round columns, with
/// the windows set back between them behind a white sunshade.
fn wing(kit: &mut Kit) {
    const BAYS: u32 = 11;
    let face = Face::new([-108.4, 25.1], [-108.4, 108.2]);
    let half = face.length / 2.0;
    kit.solid(&face.block([-half, half], [-10.0, 0.0]));
    let b = &mut kit.body;
    // The last bay by 2nd Street is open underneath.
    let lobby = face.block([-half + 0.8, half - 8.0], [-10.0, -3.0]);
    b.extrude(&lobby, 0.0, GROUND + 0.1, LOBBY, GRAVEL);
    let glazed = face.block([-half + 0.4, half - 0.4], [-10.0, -0.95]);
    b.extrude(&glazed, GROUND, WING - 0.5, OFFICE, GRAVEL);
    for y in [[GROUND, SILL], [HEAD, SILL + 3.5], [HEAD + 3.5, WING]] {
        b.extrude(
            &eased([-118.4, -108.4], [25.1, 108.2]),
            y[0],
            y[1],
            CONCRETE,
            CONCRETE,
        );
    }
    let gravel = face.block([-half + 0.4, half - 0.4], [-10.0, -0.4]);
    b.extrude(&gravel, WING - 0.5, WING + 0.06, GRAVEL, GRAVEL);
    for v in [[25.1, 25.7], [107.6, 108.2]] {
        let end = block([-118.4, -109.6], v);
        b.extrude(&end, GROUND, WING - 0.3, CONCRETE, CONCRETE);
    }
    let pitch = (face.length - 1.4) / f64::from(BAYS);
    let column = |k: u32| pitch * f64::from(k) - half + 0.7;
    for k in 0..=BAYS {
        let [x, _, z] = face.on(column(k), 0.0, -0.75);
        b.extrude(&circle([x, z], 0.62, 12), FOOT, 10.6, CONCRETE, CONCRETE);
    }

    let f = &mut kit.fine;
    for y in [SILL, HEAD, SILL + 3.5, HEAD + 3.5] {
        let lip = face.block([0.4 - half, half - 0.4], [-0.3, 0.12]);
        f.extrude(&lip, y - 0.09, y + 0.09, LIP, LIP);
    }
    for up in [0.0, 3.5] {
        let rail = face.block([0.3 - half, half - 0.3], [0.1, 0.3]);
        f.extrude(&rail, 6.25 + up, 6.42 + up, WHITE, WHITE);
        let (mut fins, mut bars) = (Vec::new(), Vec::new());
        for k in 0..BAYS * 6 {
            let s = column(0) + pitch / 6.0 * (f64::from(k) + 0.5);
            fins.push([[s, 6.36 + up], [s, HEAD + up]]);
            bars.push([[s, SILL + up], [s, 6.28 + up]]);
            if k % 3 == 1 {
                let arm = [-0.9, 0.15].map(|out| face.on(s, 6.33 + up, out));
                f.bar(arm[0], arm[1], 0.09, WHITE);
            }
        }
        let on = face.on(0.0, 0.0, -0.9);
        f.strokes(on, face.facing, &fins, 0.2, TRIM);
        f.strokes(on, face.facing, &bars, 0.07, TRIM);
        let sill = [[[0.9 - half, 6.33 + up], [half - 0.9, 6.33 + up]]];
        f.strokes(on, face.facing, &sill, 0.14, TRIM);
    }
    // A low planter wall runs from column to column.
    for k in 0..BAYS - 1 {
        let span = [column(k) + 0.6, column(k + 1) - 0.6];
        let wall = face.block(span, [-1.9, -1.6]);
        f.extrude(&wall, FOOT, 1.15, CONCRETE, CONCRETE);
    }
    let posts: Vec<_> = (0..44)
        .map(|k| -half + 1.7 * f64::from(k) + 1.0)
        .map(|s| [[s, 0.0], [s, GROUND]])
        .collect();
    f.strokes(face.on(0.0, 0.0, -2.96), face.facing, &posts, 0.1, TRIM);
}

/// The court: brick paving, windows on both long sides and a glazed screen
/// between white posts at each end.
fn court(kit: &mut Kit) {
    kit.body.extrude(
        &block([-154.6, -136.0], [36.0, 97.4]),
        0.0,
        0.12,
        BRICK,
        BRICK,
    );
    let f = &mut kit.fine;
    for (face, floors) in [
        (Face::new([-154.2, 36.0], [-154.2, 97.4]), 2),
        (Face::new([-154.6, 36.0], [-154.6, 97.4]), 5),
        (Face::new([-136.7, 97.4], [-136.7, 36.0]), 2),
    ] {
        // Above its foot the north side stands back, so the two that belong
        // to the lower wall are left out of it.
        let from = if floors == 5 { 2 } else { 0 };
        for k in from..floors {
            let up = 3.5 * f64::from(k) + 0.3;
            let pane = oblong(face.length - 2.0, [SILL + up, HEAD + up]);
            f.pane(&pane, face.on(0.0, 0.0, 0.03), face.facing, OFFICE);
            let bars: Vec<_> = (0..16)
                .map(|k| face.length * (f64::from(k) / 16.0 - 0.469))
                .map(|s| [[s, SILL + up], [s, HEAD + up]])
                .collect();
            f.strokes(face.on(0.0, 0.0, 0.06), face.facing, &bars, 0.14, TRIM);
        }
    }
    for screen in [
        Face::new([-154.2, 40.0], [-136.7, 40.0]),
        Face::new([-136.7, ACROSS - 40.0], [-154.2, ACROSS - 40.0]),
    ] {
        let half = screen.length / 2.0;
        kit.solid(&screen.block([-half, half], [-0.4, 0.0]));
        let pane = screen.block([-half, half], [-0.3, 0.0]);
        kit.body.extrude(&pane, 0.0, 6.0, LOBBY, WHITE);
        let f = &mut kit.fine;
        let beam = screen.block([-half, half], [-0.45, 0.15]);
        f.extrude(&beam, 5.9, 6.2, WHITE, WHITE);
        let mut lines: Vec<_> = (0..=8)
            .map(|k| half * (f64::from(k) / 4.0 - 1.0) * 0.98)
            .map(|s| [[s, 0.0], [s, 6.0]])
            .collect();
        lines.extend([2.7, 4.3].map(|y| [[-half, y], [half, y]]));
        f.strokes(screen.on(0.0, 0.0, 0.03), screen.facing, &lines, 0.14, TRIM);
        for (s, top) in [(-4.6, 19.7), (4.6, 15.2)] {
            let [x, _, z] = screen.on(s, 0.0, 2.6);
            let post = circle([x, z], 0.24, 8);
            kit.fine.extrude(&post, FOOT, top, WHITE, WHITE);
            kit.posts(&[[x, z]], 0.24);
        }
    }
}

/// The folds over the court and the white lattice on them.
fn canopy(kit: &mut Kit) {
    const FOLDS: usize = 7;
    const BAYS: usize = 14;
    const ENDS: [f64; 2] = [34.6, ACROSS - 34.6];
    // The line of the folds' tops, from the north block down to the wing.
    const HIGH: [f64; 2] = [-156.2, 24.5];
    const LOW: [f64; 2] = [-133.2, 13.2];
    let along = |k: f64| {
        let t = k / FOLDS as f64;
        [0, 1].map(|i| HIGH[i] + (LOW[i] - HIGH[i]) * t)
    };
    let middle = (ENDS[0] + ENDS[1]) / 2.0;
    let length = ENDS[1] - ENDS[0];
    // A sheet from one end of the court to the other, its two edges at
    // `a` and `b` (across the court and up).
    let mut sheet = |a: [f64; 2], b: [f64; 2], finish| {
        let (from, to) = (DVec2::from(a), DVec2::from(b));
        let thick = (to - from).perp().normalize() * 0.08;
        let outline = [from - thick, to - thick, to + thick, from + thick];
        let [x, z] = at(-145.0, middle);
        let outline = outline.map(|p| [p.x + 145.0, p.y]);
        kit.signature
            .upright(&outline, [x, 0.0, z], FRONT + 180.0, length, finish);
    };
    sheet([-158.6, 22.6], HIGH, WHITE);
    for k in 0..FOLDS {
        let top = along(k as f64);
        let [u, y] = along(k as f64 + 0.5);
        // Square to the slope, 1.7 m under it.
        let valley = [u - 0.75, y - 1.52];
        sheet(top, valley, PANES);
        sheet(valley, along(k as f64 + 1.0), WHITE);
    }

    let point = |k: usize, bay: usize| {
        let [u, y] = along(k as f64);
        let [x, z] = at(u, ENDS[0] + length * bay as f64 / BAYS as f64);
        [x, y + 0.1, z]
    };
    let s = &mut kit.signature;
    for k in 0..=FOLDS {
        s.bar(point(k, 0), point(k, BAYS), 0.2, WHITE);
    }
    for bay in 0..=BAYS {
        let size = if bay % BAYS == 0 { 0.34 } else { 0.18 };
        s.bar(point(0, bay), point(FOLDS, bay), size, WHITE);
    }
    // The diagonals run on straight from fold to fold.
    let f = &mut kit.fine;
    for start in -(FOLDS as i32) + 1..BAYS as i32 {
        let from = (-start).max(0) as usize;
        let to = FOLDS.min((BAYS as i32 - start) as usize);
        let bay = |k: usize| (start + k as i32) as usize;
        f.bar(point(from, bay(from)), point(to, bay(to)), 0.14, WHITE);
        let back = |k: usize| BAYS - bay(k);
        f.bar(point(from, back(from)), point(to, back(to)), 0.14, WHITE);
    }
    // Short posts carry the lattice on both roofs.
    for bay in (0..=BAYS).step_by(2) {
        let [x, y, z] = point(FOLDS, bay);
        f.bar([x, WING - 0.2, z], [x, y, z], 0.2, WHITE);
        let [x, y, z] = point(0, bay);
        f.bar([x, 22.4, z], [x, y, z], 0.2, WHITE);
    }
}

/// What stands before the court on 1st and 2nd Streets: piers under the
/// blocks, two flagpoles on each, and the bronze memorial.
fn streets(kit: &mut Kit) {
    let f = &mut kit.fine;
    for (u, v) in [
        (-191.4, 26.1),
        (-183.0, 26.1),
        (-181.4, 29.1),
        (-173.8, 29.1),
        (-166.0, 33.0),
        (-155.0, 33.0),
        (-135.9, 32.0),
        (-128.4, 32.0),
        (-126.8, 28.9),
        (-119.2, 28.9),
    ] {
        for v in [v, ACROSS - v] {
            let pier = block([u - 0.5, u + 0.5], [v - 0.5, v + 0.5]);
            f.extrude(&pier, FOOT, GROUND + 0.1, CONCRETE, CONCRETE);
        }
    }
    for (u, v) in [
        (-157.8, 27.7),
        (-143.5, 27.6),
        (-157.9, 104.5),
        (-143.5, 104.5),
    ] {
        let [x, z] = at(u, v);
        kit.fine.bar([x, FOOT, z], [x, 11.0, z], 0.13, WHITE);
        kit.posts(&[[x, z]], 0.1);
    }
    let f = &mut kit.fine;
    let memorial = block([-151.2, -150.8], [103.0, 107.0]);
    f.extrude(&memorial, FOOT, 1.6, BRONZE, BRONZE);
    kit.solid(&memorial);
}
