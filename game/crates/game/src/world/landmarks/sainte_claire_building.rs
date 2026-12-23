//! The Sainte Claire Building (1925), on the corner of South 1st and San
//! Carlos Streets, and the Dohrman Building (about 1926) next to it. The
//! first is five storeys of cream terracotta blocks: pairs of windows with
//! carved shields between the floors, the top two floors joined under a row
//! of tall round arches, and a deep bracketed cornice; at the corner a
//! mint-green front over dark red brick. The second is four storeys of
//! salmon terracotta: three broad bays of dark steel windows, nine narrow
//! ones above, a tile eave and a street front framed in dark green marble.
//!
//! Sources: the outlines and heights are OpenStreetMap's (ways 995947739,
//! 995947742, 995947746, 995947748, 995947750 and 1072486368; ©
//! OpenStreetMap contributors, ODbL), simplified. The rest is by eye from
//! photographs on Wikimedia Commons, for shape and color only.

use super::kit::{arch, arch_curve, bearing, circle, dir, rect, Finish, Kit, Room};
use super::{Landmark, Replace};
use bevy::math::DVec2;

/// Shares its map building with the theatre and the hotel beside it.
pub const SAINTE_CLAIRE_BUILDING: Landmark = Landmark {
    name: "Sainte Claire and Dohrman Buildings",
    // Just inside the arched door on 1st Street.
    at: (37.331204, -121.887063),
    replaces: &[Replace::Named("California Theatre")],
    bounds: [[-37.5, -1.6, -19.0], [21.5, 34.0, 50.5]],
    build,
};

const CREAM: Finish = Finish::Panels {
    rgb: 0xDCD2C0,
    size: [1.3, 0.65],
    joint: 0.03,
    tone: 0.2,
};
const STONE: Finish = Finish::Paint(0xE0D7C6, 0.85, 0.0);
const CARVED: Finish = Finish::Paint(0xBDB19C, 0.9, 0.0);
/// The ground behind the shields, a dusty blue.
const GLAZED: Finish = Finish::Paint(0x93A3A6, 0.7, 0.0);
const DARK: Finish = Finish::Paint(0x2B2826, 0.6, 0.2);
const MINT: Finish = Finish::Paint(0x9CC7A8, 0.55, 0.0);
const PALE_MINT: Finish = Finish::Paint(0xD8E2CE, 0.55, 0.0);
const BRICK: Finish = Finish::Brick(0x6E3428);
const YELLOW: Finish = Finish::Paint(0xD3A33A, 0.5, 0.0);
const RED: Finish = Finish::Paint(0xB8322F, 0.7, 0.0);
const SALMON: Finish = Finish::Panels {
    rgb: 0xC29A80,
    size: [1.2, 0.5],
    joint: 0.02,
    tone: 0.25,
};
const CLAY: Finish = Finish::Paint(0xC8A38A, 0.85, 0.0);
const MARBLE: Finish = Finish::Paint(0x24352F, 0.3, 0.0);
const ORANGE: Finish = Finish::Paint(0xB4603A, 0.75, 0.0);
const OCHRE: Finish = Finish::Stucco(0xC7A873);
const WHITEWASH: Finish = Finish::Stucco(0xDCD8CD);
const SHOP: Finish = glass(Room::Shop);
const OFFICE: Finish = glass(Room::Office);
const ROOF: Finish = Finish::Deck(0);

const fn glass(room: Room) -> Finish {
    Finish::Glass {
        room,
        tint: 0x4A565E,
        floor: 3.8,
        ground: 5.3,
    }
}

const ALONG: f64 = 149.2;
const FRONT: f64 = ALONG - 90.0;
/// Below the sidewalk at the lowest corner.
const FOOT: f64 = -0.5;
/// How far the walls stand out from the windows.
const DEEP: f64 = 0.3;

/// A shield about its middle.
const SHIELD: [[f64; 2]; 7] = [
    [-0.42, 0.44],
    [0.42, 0.44],
    [0.46, 0.0],
    [0.27, -0.36],
    [0.0, -0.5],
    [-0.27, -0.36],
    [-0.46, 0.0],
];

/// The point `u` m down 1st Street and `v` m toward it from the middle of
/// the California Theatre's front, as the whole block is measured.
fn at(u: f64, v: f64) -> [f64; 2] {
    let p = dir(ALONG) * (u + 62.9) + dir(FRONT) * (v + 2.0);
    [p.x, p.y]
}

fn plan(corners: &[[f64; 2]]) -> Vec<[f64; 2]> {
    corners.iter().map(|&[u, v]| at(u, v)).collect()
}

/// One upright face of a building.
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

    /// The middles of `n` bays across it.
    fn bays(&self, n: usize) -> impl Iterator<Item = f64> {
        let pitch = self.length / n as f64;
        let start = (pitch - self.length) / 2.0;
        (0..n).map(move |k| start + pitch * k as f64)
    }
}

/// An upright rectangle about `s` m across, `width` m wide.
fn oblong(s: f64, width: f64, [y0, y1]: [f64; 2]) -> [[f64; 2]; 4] {
    let h = width / 2.0;
    [[s - h, y0], [s + h, y0], [s + h, y1], [s - h, y1]]
}

/// A round-headed panel `width` m wide about its middle.
fn round(width: f64, [sill, spring]: [f64; 2], steps: usize) -> Vec<[f64; 2]> {
    let mut panel = arch_curve(width, [spring, width / 2.0], steps);
    panel.extend([[width / 2.0, sill], [-width / 2.0, sill]]);
    panel
}

/// A wall `half` m either side of its middle from `from` to `to` m up, cut
/// from below by a round arch about each of `middles`.
fn cut(
    half: f64,
    [from, to]: [f64; 2],
    middles: impl Iterator<Item = f64>,
    [width, spring]: [f64; 2],
) -> Vec<[f64; 2]> {
    let mut wall = vec![[half, from], [half, to], [-half, to], [-half, from]];
    for m in middles {
        let mut opening = arch(width, [from, spring], width / 2.0);
        opening.iter_mut().for_each(|p| p[0] += m);
        // `arch` runs from its foot on one side over to the other.
        opening.sort_by(|a, b| a[0].total_cmp(&b[0]));
        wall.push([m - width / 2.0, from]);
        wall.extend(opening.iter().filter(|p| p[1] > from));
        wall.push([m + width / 2.0, from]);
    }
    wall
}

fn build(kit: &mut Kit) {
    corner(kit);
    dohrman(kit);
}

/// The Sainte Claire Building.
fn corner(kit: &mut Kit) {
    let core = plan(&CORE);
    kit.solid(&core);
    let b = &mut kit.body;
    b.extrude(&core, 0.0, 5.0, SHOP, ROOF);
    b.extrude(&core, 5.0, TOP - 0.4, CREAM, ROOF);
    b.extrude(&plan(&COURT), 0.0, 6.6, WHITEWASH, ROOF);
    b.extrude(&plan(&PENTHOUSE), TOP - 1.0, 25.0, WHITEWASH, ROOF);
    // The plain party wall over the roof next door.
    let party = Face::new([-46.0, -12.9], [-45.5, 0.45]);
    let half = party.length / 2.0;
    let skin = party.block([-half, half], [-0.2, 0.06]);
    b.extrude(&skin, 0.0, TOP - 0.4, WHITEWASH, WHITEWASH);
    // The belts and the cornice run round both streets, `out` from the wall.
    for (out, y) in [
        (0.12, [4.95, 5.35]),
        (0.32, [5.35, 5.6]),
        (0.22, [13.0, 13.35]),
        (0.15, [20.75, 21.45]),
        (0.7, [21.45, 21.75]),
        (0.95, [21.75, TOP]),
    ] {
        let ledge = plan(&[
            [-45.5, -2.0],
            [-45.5, 0.75 + out],
            [-80.25 - out, 0.75 + out],
            [-80.25 - out, -33.4],
            [-78.0, -33.4],
            [-78.0, -2.0],
        ]);
        b.extrude(&ledge, y[0], y[1], STONE, STONE);
    }
    kit.solid(&plan(&COURT));
    let first = Face::new([-45.5, 0.75], [-80.25, 0.75]);
    let san_carlos = Face::new([-80.25, 0.75], [-80.25, -33.4]);
    upper(kit, &first);
    upper(kit, &san_carlos);
    shops(kit, &first);
    diner(kit, &first, &san_carlos);
    fire_escape(kit, &san_carlos);
    let pole = Face::new([-60.0, -10.0], [-68.2, -10.0]);
    let (foot, tip) = (pole.on(0.0, 24.5, 0.0), pole.on(0.0, 33.0, 0.0));
    kit.fine.bar(foot, tip, 0.14, STONE);
}

/// The four floors of windows over the shops, nine bays to each street.
fn upper(kit: &mut Kit, face: &Face) {
    const N: usize = 9;
    let half = face.length / 2.0;
    let pitch = face.length / N as f64;
    let open = 0.7 * pitch;
    let b = &mut kit.body;
    for k in 0..=N {
        let s = pitch * k as f64 - half;
        let pier = (pitch - open) / 2.0;
        let span = [(s - pier).max(-half), (s + pier).min(half)];
        b.extrude(
            &face.block(span, [-DEEP - 0.05, 0.0]),
            5.3,
            13.1,
            CREAM,
            CREAM,
        );
    }
    let arches = cut(half, [13.2, 21.0], face.bays(N), [open, 18.5]);
    let middle = face.on(0.0, 0.0, -DEEP / 2.0);
    b.upright(&arches, middle, face.facing, DEEP, CREAM);

    let (w, x) = (0.44 * open, 0.25 * open);
    let (mut rails, mut hoods, mut dentils) = (Vec::new(), Vec::new(), Vec::new());
    for s in face.bays(N) {
        let f = &mut kit.fine;
        for y in [[5.5, 13.1], [13.2, 18.5]] {
            let shaft = face.block([s - 0.1, s + 0.1], [-DEEP - 0.05, -0.12]);
            f.extrude(&shaft, y[0], y[1], STONE, STONE);
        }
        let back = |out: f64| face.on(s, 0.0, out - DEEP);
        for m in [-x, x] {
            for (sill, head) in [(6.0, 8.3), (9.8, 12.3), (13.6, 15.7)] {
                let pane = oblong(m, w, [sill, head]);
                kit.signature.pane(&pane, back(0.03), face.facing, OFFICE);
                let rail = (sill + head) / 2.0;
                rails.push([[s + m - w / 2.0, rail], [s + m + w / 2.0, rail]]);
            }
            let head = round(w, [17.0, 18.4], 4);
            let foot = face.on(s + m, 0.0, 0.03 - DEEP);
            kit.signature.pane(&head, foot, face.facing, OFFICE);
            for y in [[8.45, 9.65], [15.85, 16.85]] {
                f.pane(&oblong(m, w, y), back(0.03), face.facing, GLAZED);
                for (size, out, finish) in [(1.0, 0.06, STONE), (0.55, 0.09, CARVED)] {
                    let shield = SHIELD.map(|p| p.map(|c| c * size));
                    let at = face.on(s + m, (y[0] + y[1]) / 2.0, out - DEEP);
                    f.pane(&shield, at, face.facing, finish);
                }
            }
        }
        let roundel = face.on(s, 19.25, 0.03 - DEEP);
        f.pane(&circle([0.0, 0.0], 0.3, 8), roundel, face.facing, CARVED);
        let curve = arch_curve(open + 0.5, [18.5, open / 2.0 + 0.25], 8);
        hoods.extend(
            curve
                .windows(2)
                .map(|p| [0, 1].map(|k| [s + p[k][0], p[k][1]])),
        );
    }
    let ink = |rgb, under| Finish::Ink {
        rgb,
        under,
        rough: 0.8,
        metal: 0.0,
    };
    let f = &mut kit.fine;
    let on = |out: f64| face.on(0.0, 0.0, out);
    let frames = ink(0x2B2826, 0x4A565E);
    f.strokes(on(0.05 - DEEP), face.facing, &rails, 0.1, frames);
    let carved = ink(0x9C907B, 0xDCD2C0);
    f.strokes(on(0.03), face.facing, &hoods, 0.12, carved);
    // The gaps between the cornice's brackets.
    for s in face.bays((face.length / 0.62) as usize) {
        dentils.push([[s, 20.85], [s, 21.4]]);
    }
    f.strokes(
        on(0.18),
        face.facing,
        &dentils,
        0.3,
        ink(0x6E6453, 0xDCD2C0),
    );
}

/// The ground floor on 1st Street south of the corner: two shops and the
/// arched door between carved piers under a cartouche.
fn shops(kit: &mut Kit, face: &Face) {
    let f = &mut kit.fine;
    let half = face.length / 2.0;
    for span in [[-half, 0.6 - half], [-10.1, -9.5], [-2.3, -1.5], [1.5, 2.3]] {
        let pier = face.block(span, [-DEEP - 0.05, 0.1]);
        f.extrude(&pier, FOOT, 5.0, STONE, STONE);
    }
    let over = cut(1.6, [2.7, 5.0], [0.0].into_iter(), [2.7, 2.9]);
    let middle = face.on(0.0, 0.0, -DEEP / 2.0);
    f.upright(&over, middle, face.facing, DEEP, STONE);
    for s in [-1.9, 1.9] {
        let panel = oblong(s, 0.45, [0.6, 4.5]);
        f.pane(&panel, face.on(0.0, 0.0, 0.13), face.facing, CARVED);
    }
    let door = face.on(0.0, 0.0, 0.05 - DEEP);
    f.doors(door, face.facing, [1.8, 2.6], [DARK, SHOP]);
    for (radius, out, finish) in [(0.75, 0.5, STONE), (0.45, 0.54, CARVED)] {
        let boss = face.on(0.0, 5.55, out);
        f.disc(boss, face.facing, radius, 0.4, finish);
    }
    // Dark shop fronts under a charcoal and a red awning.
    let awning = |f: &mut super::kit::Shapes, [s0, s1]: [f64; 2], finish| {
        let profile = [[0.0, 3.1], [1.3, 2.75], [1.3, 3.0], [0.0, 3.5]];
        let middle = face.on((s0 + s1) / 2.0, 0.0, -0.1);
        f.upright(&profile, middle, face.facing + 90.0, s1 - s0, finish);
    };
    awning(f, [-16.6, -10.3], DARK);
    awning(f, [-9.3, -2.5], RED);
    f.strokes(
        face.on(0.0, 0.0, 0.04 - DEEP),
        face.facing,
        &[-15.0, -13.4, -11.8, -7.8, -6.2, -4.4].map(|s| [[s, 0.0], [s, 5.0]]),
        0.12,
        DARK,
    );
}

/// The corner's ground floor: a mint-green fascia over glass and dark red
/// brick, with a door in a yellow frame; past it plain piers and windows.
fn diner(kit: &mut Kit, first: &Face, san_carlos: &Face) {
    let f = &mut kit.fine;
    let (a, b) = (first.length / 2.0, san_carlos.length / 2.0);
    for (face, fascia, bricks) in [
        (first, [2.3, a + 0.2], [[2.3, 10.0], [11.6, a]]),
        (san_carlos, [-b, -1.5], [[-b, -8.0], [-6.4, -1.5]]),
    ] {
        let sign = face.block(fascia, [-DEEP - 0.05, 0.2]);
        f.extrude(&sign, 3.45, 4.95, MINT, MINT);
        for [s0, s1] in bricks {
            let low = face.block([s0, s1], [-DEEP - 0.05, 0.02]);
            f.extrude(&low, FOOT, 0.85, BRICK, BRICK);
            for s in [s0 + 0.4, s1 - 0.4] {
                let pier = face.block([s - 0.4, s + 0.4], [-DEEP - 0.05, 0.0]);
                f.extrude(&pier, 0.8, 3.5, BRICK, BRICK);
            }
        }
        let door = face.on((bricks[0][1] + bricks[1][0]) / 2.0, 0.0, -0.15);
        f.doors(door, face.facing, [1.5, 2.6], [YELLOW, SHOP]);
    }
    for k in 0..6 {
        let panel = oblong(3.2 + 1.15 * f64::from(k), 0.85, [3.7, 4.7]);
        f.pane(&panel, first.on(0.0, 0.0, 0.23), first.facing, PALE_MINT);
    }
    let pitch = san_carlos.length / 9.0;
    for k in 5..=9 {
        let s = pitch * f64::from(k) - b;
        let pier = san_carlos.block([s - 0.5, (s + 0.5).min(b)], [-DEEP - 0.05, 0.0]);
        f.extrude(&pier, FOOT, 5.0, STONE, STONE);
    }
}

/// Iron landings and ladders down the west end of the San Carlos front.
fn fire_escape(kit: &mut Kit, face: &Face) {
    const SPAN: [f64; 2] = [10.4, 13.8];
    let f = &mut kit.fine;
    let mut rails = Vec::new();
    for (k, y) in [5.9, 9.7, 13.5, 16.9].into_iter().enumerate() {
        f.extrude(&face.block(SPAN, [0.0, 1.1]), y, y + 0.1, DARK, DARK);
        for up in [0.5, 1.0] {
            rails.push([[SPAN[0], y + up], [SPAN[1], y + up]]);
        }
        for s in [SPAN[0], 12.1, SPAN[1]] {
            rails.push([[s, y], [s, y + 1.0]]);
        }
        if k > 0 {
            let foot = face.on(11.0, y - 3.7, 0.7);
            f.bar(foot, face.on(13.4, y, 0.7), 0.16, DARK);
        }
    }
    f.strokes(face.on(0.0, 0.0, 1.1), face.facing, &rails, 0.07, DARK);
}

/// The Dohrman Building.
fn dohrman(kit: &mut Kit) {
    const EAVE: f64 = 14.1;
    let core = plan(&DOHRMAN);
    kit.solid(&core);
    let b = &mut kit.body;
    b.extrude(&core, 0.0, 4.0, SHOP, ROOF);
    b.extrude(&core, 4.0, EAVE, CLAY, ROOF);
    b.extrude(&plan(&LIFT), EAVE - 1.0, 18.4, OCHRE, ROOF);
    let south = Face::new([-29.35, 0.0], [-29.35, -41.7]);
    let half = south.length / 2.0;
    let skin = south.block([-half, half], [-0.2, 0.06]);
    b.extrude(&skin, 0.0, EAVE + 0.4, OCHRE, OCHRE);
    for (s, y) in [(-17.0, 5.6), (-17.0, 8.9), (-12.5, 8.9)] {
        let pane = oblong(s, 0.7, [y, y + 0.9]);
        let on = south.on(0.0, 0.0, 0.09);
        kit.fine.pane(&pane, on, south.facing, OFFICE);
    }

    let face = Face::new([-29.35, 0.3], [-45.5, 0.3]);
    let half = face.length / 2.0;
    let inner = [-DEEP - 0.05, 0.0];
    for (s0, s1) in [(-half, -6.75), (-2.55, -2.0), (2.0, 2.55), (6.75, half)] {
        b.extrude(&face.block([s0, s1], inner), 4.0, 11.8, SALMON, SALMON);
    }
    for (y, out) in [
        ([4.0, 4.45], 0.0),
        ([7.1, 8.3], -0.12),
        ([10.7, 11.75], 0.02),
        ([11.6, 11.8], 0.2),
        ([13.5, EAVE + 0.1], 0.02),
    ] {
        let band = face.block([-half, half], [-DEEP - 0.05, out]);
        b.extrude(&band, y[0], y[1], SALMON, SALMON);
    }
    let eave = [[-0.6, EAVE], [0.55, EAVE], [0.55, 14.25], [-0.6, 14.85]];
    let middle = face.on(0.0, 0.0, 0.0);
    let tile = Finish::Tile(0x8A4A34);
    b.upright(&eave, middle, face.facing + 90.0, face.length + 0.3, tile);

    let f = &mut kit.fine;
    let mut frames = Vec::new();
    let mut joints = Vec::new();
    let back = face.on(0.0, 0.0, 0.03 - DEEP);
    for s in [-4.65, 0.0, 4.65] {
        for [sill, head] in [[4.45, 7.1], [8.3, 10.7]] {
            let pane = oblong(s, 4.2, [sill, head]);
            kit.signature.pane(&pane, back, face.facing, OFFICE);
            for x in [-2.0, -0.68, 0.68, 2.0] {
                frames.push([[s + x, sill], [s + x, head]]);
            }
            for y in [sill + 0.08, head - 0.65, head - 0.08] {
                frames.push([[s - 2.0, y], [s + 2.0, y]]);
            }
        }
        for x in [-1.35, 0.0, 1.35] {
            let ([l, r], [y0, y1]) = ([s + x - 0.58, s + x + 0.58], [7.35, 8.05]);
            let ring = [[l, y0], [r, y0], [r, y1], [l, y1]];
            joints.extend((0..4).map(|k| [ring[k], ring[(k + 1) % 4]]));
        }
        for x in [-1.4, 0.0, 1.4] {
            let pane = oblong(s + x, 1.2, [11.8, 13.5]);
            kit.signature.pane(&pane, back, face.facing, OFFICE);
            frames.push([[s + x, 11.8], [s + x, 13.0]]);
            frames.push([[s + x - 0.6, 13.0], [s + x + 0.6, 13.0]]);
        }
    }
    for k in 0..=9 {
        let wide = if k % 3 == 0 { 0.38 } else { 0.13 };
        let s = 4.65 * f64::from(k / 3) - 6.97
            + 1.4 * f64::from(k % 3)
            + if k % 3 == 0 { 0.0 } else { 0.22 };
        let [s0, s1] = match k {
            0 => [-half, -6.65],
            9 => [6.65, half],
            _ => [s - wide, s + wide],
        };
        f.extrude(&face.block([s0, s1], inner), 11.75, 13.55, CLAY, CLAY);
    }
    let ink = |rgb, under| Finish::Ink {
        rgb,
        under,
        rough: 0.7,
        metal: 0.0,
    };
    let steel = ink(0x3B3532, 0x4A565E);
    f.strokes(
        face.on(0.0, 0.0, 0.06 - DEEP),
        face.facing,
        &frames,
        0.16,
        steel,
    );
    let groove = ink(0x92705A, 0xC29A80);
    f.strokes(face.on(0.0, 0.0, -0.09), face.facing, &joints, 0.06, groove);
    for s in [-7.75, -7.1, -2.27, 2.27, 7.1, 7.75] {
        let cap = face.block([s - 0.3, s + 0.3], [-0.1, 0.1]);
        f.extrude(&cap, 10.1, 10.7, CLAY, CLAY);
    }

    // The shop front, framed in marble under one long awning.
    for (span, y) in [
        ([-half, half], [3.3, 4.0]),
        ([-half, 0.6 - half], [FOOT, 3.4]),
        ([half - 0.6, half], [FOOT, 3.4]),
        ([-half, -1.4], [FOOT, 0.5]),
        ([1.4, half], [FOOT, 0.5]),
    ] {
        let slab = face.block(span, [-DEEP - 0.05, 0.05]);
        f.extrude(&slab, y[0], y[1], MARBLE, MARBLE);
    }
    let awning = [[0.0, 2.95], [1.4, 2.7], [1.4, 2.95], [0.0, 3.35]];
    f.upright(&awning, middle, face.facing + 90.0, 15.2, ORANGE);
    f.doors(back, face.facing, [2.0, 2.5], [YELLOW, SHOP]);
    let posts = [-5.6, -3.5, -1.5, 1.5, 3.5, 5.6].map(|s| [[s, 0.4], [s, 3.3]]);
    f.strokes(
        face.on(0.0, 0.0, 0.05 - DEEP),
        face.facing,
        &posts,
        0.12,
        DARK,
    );
}

/// The top of the corner building's cornice.
const TOP: f64 = 22.2;

// Outlines from OpenStreetMap, in the block's own measure, with the two
// street fronts drawn in to the windows' glass.

/// Way 995947748.
const CORE: [[f64; 2]; 8] = [
    [-66.6, -12.9],
    [-66.6, -33.4],
    [-79.95, -33.4],
    [-79.95, 0.45],
    [-45.5, 0.45],
    [-45.5, -1.4],
    [-46.0, -1.4],
    [-46.0, -12.9],
];
/// Ways 995947739 and 995947746.
const COURT: [[f64; 2]; 4] = [
    [-66.6, -33.4],
    [-66.6, -12.9],
    [-46.0, -12.9],
    [-46.0, -33.4],
];
/// Way 995947750, less the flagpole on it that its height counts.
const PENTHOUSE: [[f64; 2]; 4] = [[-68.0, -13.0], [-68.0, -7.4], [-60.2, -7.4], [-60.2, -13.0]];
/// Way 1072486368.
const DOHRMAN: [[f64; 2]; 4] = [[-45.5, 0.0], [-29.35, 0.0], [-29.35, -41.7], [-45.9, -41.7]];
/// Way 995947742.
const LIFT: [[f64; 2]; 4] = [[-32.9, -5.4], [-29.4, -5.4], [-29.4, -12.8], [-32.9, -12.8]];
