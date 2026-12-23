//! The old Hotel Sainte Claire (Weeks and Day, 1926), at San Carlos and
//! Market Streets: six storeys of tawny brick over a stone arcade, wrapped
//! round the corner, which is cut off and faces the crossing: three arched
//! doors under a long black canopy, pedimented windows, a stone balcony, a
//! row of pilasters and a pale frieze with three medallions under a low
//! tile roof. White doors and striped awnings run along San Carlos Street,
//! and near the corner a black sign hangs over it with the name.
//!
//! Sources: the outlines and heights are OpenStreetMap's (ways 995947740,
//! 995947741, 995947743 to 995947745, 995947747 and 995947749; ©
//! OpenStreetMap contributors, ODbL), simplified. The year and the
//! architects are Wikipedia's. The rest is by eye from photographs on
//! Wikimedia Commons, for shape and color only.

use super::kit::{arch_curve, bearing, circle, dir, inset, rect, Finish, Kit, Room, Shapes};
use super::{Landmark, Replace};
use crate::world::buildings::Kind;
use bevy::math::DVec2;

/// Shares its map building with the theatre beside it.
pub const SAINTE_CLAIRE: Landmark = Landmark {
    name: "Hotel Sainte Claire",
    // Just inside the doors on the cut corner.
    at: (37.330849, -121.888035),
    replaces: &[Replace::Named("California Theatre")],
    bounds: [[-5.0, -1.6, -39.5], [68.5, 34.5, 29.0]],
    build,
};

/// The brick between the floors' stone courses, with and without windows.
const LOOK: u8 = 128;
const FLOORS: Finish = Finish::Windows {
    kind: Kind::Mixed,
    look: LOOK,
    floor: 3.5,
    ground: BASE as f32,
};
const BRICK: Finish = Finish::Wall(Kind::Mixed, LOOK);
/// The rusticated stone of the ground floor, and the plain stone of the
/// courses, the frames and the frieze.
const RUSTIC: Finish = Finish::Panels {
    rgb: 0xCFBEA7,
    size: [1.5, 0.6],
    joint: 0.03,
    tone: 0.3,
};
const STONE: Finish = Finish::Paint(0xDCCBB2, 0.85, 0.0);
const CARVED: Finish = Finish::Paint(0xB9A488, 0.9, 0.0);
const SHADOW: Finish = Finish::Paint(0x7D6850, 0.9, 0.0);
const RENDER: Finish = Finish::Paint(0xC4B9A2, 0.9, 0.0);
const WHITE: Finish = Finish::Paint(0xF0EEE8, 0.6, 0.0);
const BLACK: Finish = Finish::Paint(0x1D1E20, 0.55, 0.1);
const GOLD: Finish = Finish::Paint(0xCDA95C, 0.4, 0.3);
const RED: Finish = Finish::Paint(0xC23A2C, 0.5, 0.0);
const STEEL: Finish = Finish::Paint(0x4A4C4E, 0.6, 0.5);
const ROOMS: Finish = glass(Room::Residence, 0x56646F);
const LOBBY: Finish = glass(Room::Lobby, 0x232A31);
const DINING: Finish = glass(Room::Dining, 0x232A31);
const ROOF: Finish = Finish::Deck(0);

const fn glass(room: Room, tint: u32) -> Finish {
    Finish::Glass {
        room,
        tint,
        floor: 3.5,
        ground: BASE as f32,
    }
}

const ALONG: f64 = 149.2;
const FRONT: f64 = ALONG - 90.0;
/// The top of the stone ground floor, the foot of the sixth floor and the
/// roof.
const BASE: f64 = 6.25;
const SIXTH: f64 = 20.25;
const TOP: f64 = 24.8;
/// Below the sidewalk at the corner, half a meter under the point.
const FOOT: f64 = -0.5;
/// Where the arches of the ground floor spring, and their width.
const SPRING: f64 = 3.35;
const ARCH: f64 = 2.45;

/// The point `u` m down 1st Street and `v` m toward it from the middle of
/// the California Theatre's front, as the whole block is measured.
fn at(u: f64, v: f64) -> [f64; 2] {
    let p = dir(ALONG) * (u + 73.0) + dir(FRONT) * (v + 96.0);
    [p.x, p.y]
}

fn plan(corners: &[[f64; 2]]) -> Vec<[f64; 2]> {
    corners.iter().map(|&[u, v]| at(u, v)).collect()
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

    /// The middles of `n` bays across it.
    fn bays(&self, n: usize) -> impl Iterator<Item = f64> {
        let pitch = self.length / n as f64;
        let start = (pitch - self.length) / 2.0;
        (0..n).map(move |k| start + pitch * k as f64)
    }
}

/// San Carlos Street as far as the blank pier at the corner, the corner
/// itself, and Market Street from the pier beyond it.
const SAN_CARLOS: [[f64; 2]; 2] = [[-79.7, -33.4], [-79.7, -89.4]];
const CORNER: [[f64; 2]; 2] = [[-78.1, -92.6], [-68.5, -100.2]];
const MARKET: [[f64; 2]; 2] = [[-64.9, -101.0], [-40.8, -95.3]];

/// An upright rectangle `width` m wide about its middle.
fn oblong(width: f64, [y0, y1]: [f64; 2]) -> [[f64; 2]; 4] {
    let h = width / 2.0;
    [[-h, y0], [h, y0], [h, y1], [-h, y1]]
}

/// A round-headed panel `width` m wide, its curve in `steps` pieces.
fn round(width: f64, [sill, spring]: [f64; 2], steps: usize) -> Vec<[f64; 2]> {
    let mut panel = arch_curve(width, [spring, width / 2.0], steps);
    panel.extend([[width / 2.0, sill], [-width / 2.0, sill]]);
    panel
}

fn build(kit: &mut Kit) {
    shell(kit);
    let [san_carlos, corner, market] = [SAN_CARLOS, CORNER, MARKET].map(|[a, b]| Face::new(a, b));
    arcade(kit, &san_carlos, 16);
    arcade(kit, &market, 7);
    awnings(kit, &san_carlos);
    for (face, n) in [(&san_carlos, 16), (&corner, 3), (&market, 7)] {
        for s in face.bays(n) {
            twin(&mut kit.fine, face, s);
            for floor in 0..4 {
                let sill = BASE + 3.5 * f64::from(floor) + 0.72;
                let width = 0.43 * face.length / n as f64;
                sash(&mut kit.fine, face, s, sill, [width, 2.13]);
            }
        }
    }
    corbels(&mut kit.fine);
    doors(kit, &corner);
    balconies(kit, &corner);
    frieze(kit, &corner);
    returns(&mut kit.fine);
    end_wall(kit);
    street_sign(kit);
    roof_sign(kit);
}

/// The brick and stone, the courses round them and the low courts behind.
fn shell(kit: &mut Kit) {
    let outline = plan(&OUTLINE);
    kit.solid(&outline);
    let b = &mut kit.body;
    b.extrude(&outline, 0.0, BASE, RUSTIC, ROOF);
    b.extrude(&outline, BASE, SIXTH, FLOORS, ROOF);
    b.extrude(&outline, SIXTH, TOP - 0.3, BRICK, ROOF);
    for (by, y) in [
        (0.25, [BASE - 0.35, BASE + 0.1]),
        (0.14, [13.05, 13.35]),
        (0.14, [SIXTH - 0.2, SIXTH + 0.1]),
        (0.22, [24.0, 24.45]),
        (0.45, [24.45, TOP]),
    ] {
        b.extrude(&inset(&outline, -by), y[0], y[1], STONE, ROOF);
    }
    // The pier either side of the corner has no windows, and stands out.
    for (a, c) in [
        ([-79.8, -89.4], [-79.8, -92.8]),
        ([-68.2, -101.9], [-64.9, -101.1]),
    ] {
        let pier = Face::new(a, c);
        let half = pier.length / 2.0;
        b.extrude(
            &pier.block([-half, half], [-0.3, 0.08]),
            BASE,
            24.1,
            BRICK,
            BRICK,
        );
    }
    let parts: [(&[[f64; 2]], f64, Finish); 5] = [
        (&LIFTS, 33.8, STONE),
        (&STAIR, 27.7, STONE),
        (&EAST_STAIR, 28.8, STONE),
        (&COURT, 7.2, BRICK),
        (&KITCHENS, 10.5, BRICK),
    ];
    for (part, top, walls) in parts {
        let part = plan(part);
        kit.body.extrude(&part, 0.0, top, walls, ROOF);
        kit.solid(&part);
    }
}

/// The ground floor: `n` stone arches between piers, each with a fan of
/// glass over white glazed doors.
fn arcade(kit: &mut Kit, face: &Face, n: usize) {
    let f = &mut kit.fine;
    let half = face.length / n as f64 / 2.0;
    let mut spokes = Vec::new();
    for s in face.bays(n) {
        let pier = face.block([s - half - 0.22, s - half + 0.22], [-0.1, 0.22]);
        f.extrude(&pier, FOOT, 5.3, STONE, STONE);
        let foot = |out: f64| face.on(s, 0.0, out);
        f.pane(
            &round(ARCH + 0.5, [FOOT, SPRING], 6),
            foot(0.03),
            face.facing,
            STONE,
        );
        f.pane(
            &round(ARCH, [SPRING, SPRING], 6),
            foot(0.06),
            face.facing,
            DINING,
        );
        f.pane(
            &oblong(ARCH, [FOOT, SPRING + 0.06]),
            foot(0.06),
            face.facing,
            WHITE,
        );
        for x in [-0.78, 0.0, 0.78] {
            let light = [
                [x - 0.3, 0.75],
                [x + 0.3, 0.75],
                [x + 0.3, 2.9],
                [x - 0.3, 2.9],
            ];
            f.pane(&light, foot(0.09), face.facing, DINING);
        }
        for turn in [-60.0_f64, -30.0, 0.0, 30.0, 60.0] {
            let (sin, cos) = turn.to_radians().sin_cos();
            let ray = |r: f64| [s + r * sin, SPRING + r * cos];
            spokes.push([ray(0.4), ray(ARCH / 2.0)]);
        }
        f.pane(&oblong(0.42, [4.55, 5.3]), foot(0.1), face.facing, CARVED);
    }
    let white = Finish::Ink {
        rgb: 0xF0EEE8,
        under: 0x232A31,
        rough: 0.6,
        metal: 0.0,
    };
    f.strokes(face.on(0.0, 0.0, 0.09), face.facing, &spokes, 0.07, white);
}

/// Striped awnings along San Carlos Street, and flat black canopies over
/// the three arches nearest the corner.
fn awnings(kit: &mut Kit, face: &Face) {
    let f = &mut kit.fine;
    // The awning's profile, out from the wall, for seeing from its side.
    let profile = [[0.0, 2.62], [1.15, 2.62], [1.15, 2.8], [0.0, 3.4]];
    for (k, s) in face.bays(16).enumerate() {
        if k >= 13 {
            let canopy = face.block([s - 1.45, s + 1.45], [0.0, 1.5]);
            f.extrude(&canopy, 3.1, 3.35, BLACK, BLACK);
            continue;
        }
        let side = face.facing + 90.0;
        f.upright(&profile, face.on(s, 0.0, 0.0), side, 2.8, BLACK);
        for x in [-1.0, -0.5, 0.0, 0.5, 1.0] {
            let stripe = [[0.0, 3.43], [1.17, 2.82], [0.0, 2.82]];
            let at = face.on(s + x, 0.0, 0.0);
            f.upright(&stripe, at, side, 0.25, WHITE);
        }
    }
}

/// A white sash window in two halves, its foot `sill` m up.
fn sash(f: &mut Shapes, face: &Face, s: f64, sill: f64, [width, height]: [f64; 2]) {
    let foot = |out: f64| face.on(s, sill, out);
    let frame = oblong(width, [0.0, height]);
    f.pane(&frame, foot(0.04), face.facing, WHITE);
    let half = height / 2.0;
    for y in [0.1, half + 0.04] {
        let pane = oblong(width - 0.24, [y, y + half - 0.14]);
        f.pane(&pane, foot(0.07), face.facing, ROOMS);
    }
}

/// A pair of round-headed sashes in a stone arch, on the sixth floor.
fn twin(f: &mut Shapes, face: &Face, s: f64) {
    let foot = |x: f64, out: f64| face.on(s + x, 0.0, out);
    let frame = round(2.1, [SIXTH + 0.1, 22.2], 6);
    f.pane(&frame, foot(0.0, 0.04), face.facing, STONE);
    for x in [-0.45, 0.45] {
        let sash = round(0.78, [20.5, 22.1], 3);
        f.pane(&sash, foot(x, 0.07), face.facing, WHITE);
        let pane = round(0.6, [20.62, 22.08], 3);
        f.pane(&pane, foot(x, 0.1), face.facing, ROOMS);
    }
}

/// The row of little arches that carries the cornice over both streets.
fn corbels(f: &mut Shapes) {
    for [a, b] in [
        [[-79.8, -33.4], [-79.8, -92.8]],
        [[-68.2, -101.9], [-40.8, -95.4]],
    ] {
        let face = Face::new(a, b);
        let band = oblong(face.length, [23.4, 24.05]);
        f.pane(&band, face.on(0.0, 0.0, 0.1), face.facing, STONE);
        for s in face.bays((face.length / 0.95).round() as usize) {
            let hollow = arch_curve(0.68, [23.42, 0.34], 3);
            f.pane(&hollow, face.on(s, 0.0, 0.13), face.facing, SHADOW);
        }
    }
}

/// The three arched doors on the corner under their canopy, with a carved
/// shield between each two.
fn doors(kit: &mut Kit, face: &Face) {
    let f = &mut kit.fine;
    for s in [-4.1, 0.0, 4.1] {
        let foot = |out: f64| face.on(s, 0.0, out);
        f.pane(&round(3.3, [FOOT, 3.2], 8), foot(0.03), face.facing, STONE);
        f.pane(&round(2.7, [FOOT, 3.2], 8), foot(0.06), face.facing, LOBBY);
        f.pane(&oblong(0.5, [4.4, 5.2]), foot(0.1), face.facing, CARVED);
        f.doors(
            face.on(s, FOOT, 0.12),
            face.facing,
            [1.7, 2.7],
            [GOLD, LOBBY],
        );
    }
    let shield = [
        [-0.45, 0.5],
        [-0.55, -0.1],
        [-0.3, -0.65],
        [0.0, -0.85],
        [0.3, -0.65],
        [0.55, -0.1],
        [0.45, 0.5],
        [0.0, 0.75],
    ];
    for s in [-2.05, 2.05] {
        f.upright(&shield, face.on(s, 6.1, 0.35), face.facing, 0.25, STONE);
        f.pane(
            &oblong(0.5, [-0.35, 0.3]),
            face.on(s, 6.1, 0.5),
            face.facing,
            CARVED,
        );
    }
    let b = &mut kit.body;
    b.extrude(
        &face.block([-6.7, 6.7], [0.0, 2.6]),
        3.45,
        3.8,
        BLACK,
        BLACK,
    );
    b.extrude(
        &face.block([-6.9, 6.9], [0.0, 2.8]),
        3.75,
        3.95,
        BLACK,
        BLACK,
    );
    b.extrude(
        &face.block([-2.6, 2.6], [2.4, 2.75]),
        3.9,
        4.55,
        BLACK,
        BLACK,
    );
    let name = face.on(0.0, 4.02, 2.78);
    kit.signature
        .letters(name, face.facing, "THE SAINTE CLAIRE", 0.42, GOLD);
    for s in [-5.9, -2.05, 2.05, 5.9] {
        let rod = [face.on(s, 5.0, 0.0), face.on(s, 3.9, 2.0)];
        kit.fine.bar(rod[0], rod[1], 0.07, BLACK);
    }
}

/// Pediments over the second floor's windows, flagpoles between them, and
/// the stone balcony over them.
fn balconies(kit: &mut Kit, face: &Face) {
    let f = &mut kit.fine;
    for s in face.bays(3) {
        for x in [-0.95, 0.95] {
            let jamb = face.block([s + x - 0.16, s + x + 0.16], [-0.1, 0.14]);
            f.extrude(&jamb, BASE, 9.15, STONE, STONE);
        }
        let head = face.block([s - 1.2, s + 1.2], [-0.1, 0.2]);
        f.extrude(&head, 9.1, 9.45, STONE, STONE);
        let gable = [[-1.35, 0.0], [1.35, 0.0], [0.0, 0.6]];
        f.upright(&gable, face.on(s, 9.45, 0.05), face.facing, 0.4, STONE);
        let rail = face.block([s - 0.95, s + 0.95], [0.2, 0.42]);
        f.extrude(&rail, 6.4, 7.05, BLACK, BLACK);
    }
    for (k, s) in [-6.1, -2.05, 2.05, 6.1].into_iter().enumerate() {
        let (foot, tip) = (face.on(s, 6.8, 0.1), face.on(s + 0.5, 9.0, 1.6));
        f.bar(foot, tip, 0.08, BLACK);
        // The country's flag, then the state's; the others are bare.
        let hung = face.on(s + 0.5, 8.85, 1.5);
        if k < 2 {
            let cloth = [[0.0, 0.0], [0.75, -0.35], [0.6, -1.5], [-0.05, -1.1]];
            f.pane(&cloth, hung, face.facing, WHITE);
        }
        let mut stripe = |[y0, y1]: [f64; 2], finish| {
            let bar = [
                [-0.03, y1],
                [-0.04, y0],
                [0.63, y0 - 0.4],
                [0.68, y1 - 0.38],
            ];
            let [x, y, z] = face.on(s + 0.5, 8.85, 1.53);
            f.pane(&bar, [x, y, z], face.facing, finish);
        };
        match k {
            0 => {
                stripe([-0.75, -0.6], RED);
                stripe([-1.05, -0.9], RED);
                stripe([-0.45, -0.05], Finish::Paint(0x2F3E73, 0.7, 0.0));
            }
            1 => stripe([-1.05, -0.85], RED),
            _ => {}
        }
    }
    let floor = face.block([-1.75, 1.75], [0.0, 1.1]);
    f.extrude(&floor, 12.75, 13.05, STONE, STONE);
    f.extrude(
        &face.block([-1.75, 1.75], [0.92, 1.1]),
        13.0,
        13.95,
        STONE,
        STONE,
    );
    for s in [-1.66, 1.66] {
        let end = face.block([s - 0.09, s + 0.09], [0.0, 1.0]);
        f.extrude(&end, 13.0, 13.95, STONE, STONE);
    }
    let gaps: Vec<_> = (0..10)
        .filter(|k| k % 5 != 4)
        .map(|k| -1.4 + 0.33 * f64::from(k))
        .map(|x| [[x, 13.2], [x, 13.7]])
        .collect();
    f.strokes(face.on(0.0, 0.0, 1.13), face.facing, &gaps, 0.16, SHADOW);
    for s in [-1.45, -0.5, 0.5, 1.45] {
        let bracket = [[0.0, 0.0], [0.9, 0.0], [0.7, -0.3], [0.0, -0.65]];
        let at = face.on(s, 12.8, 0.0);
        f.upright(&bracket, at, face.facing + 90.0, 0.28, STONE);
    }
}

/// The top of the corner: pilasters between the sixth floor's windows, and
/// over the cornice a pale frieze with three medallions under a tile roof.
fn frieze(kit: &mut Kit, face: &Face) {
    const EAVE: f64 = 27.1;
    let b = &mut kit.body;
    let half = face.length / 2.0;
    let block = |by: f64| face.block([-half - by, half + by], [-5.8, by]);
    b.extrude(&block(0.05), TOP - 0.1, EAVE, STONE, STONE);
    b.extrude(&block(0.3), EAVE - 0.25, EAVE, STONE, STONE);
    let [x, _, z] = face.on(0.0, 0.0, -2.75);
    let tile = Finish::Tile(0x8E4E38);
    let size = [face.length + 0.7, 6.8];
    let along = face.facing - 90.0;
    b.roof([x, z], size, along, [EAVE, 29.4], true, [tile, tile]);

    let f = &mut kit.fine;
    for s in [-5.75, -2.4, -1.7, 1.7, 2.4, 5.75] {
        let pilaster = face.block([s - 0.26, s + 0.26], [-0.1, 0.16]);
        f.extrude(&pilaster, SIXTH + 0.1, 24.1, STONE, STONE);
        let cap = face.block([s - 0.34, s + 0.34], [-0.1, 0.24]);
        f.extrude(&cap, 23.5, 24.05, STONE, STONE);
        let panel = face.on(s, 0.0, 0.09);
        f.pane(&oblong(0.42, [25.1, 26.6]), panel, face.facing, CARVED);
    }
    let mut scrolls = Vec::new();
    for s in face.bays(3) {
        let panel = face.on(s, 0.0, 0.08);
        f.pane(&oblong(2.7, [25.1, 26.6]), panel, face.facing, CARVED);
        let disc = face.on(s, 25.85, 0.12);
        f.pane(&circle([0.0, 0.0], 0.62, 10), disc, face.facing, WHITE);
        for x in [-1.0, 1.0] {
            scrolls.push([[s + 0.75 * x, 25.35], [s + 1.2 * x, 25.95]]);
            scrolls.push([[s + 1.2 * x, 25.95], [s + 0.8 * x, 26.4]]);
        }
    }
    f.strokes(face.on(0.0, 0.0, 0.11), face.facing, &scrolls, 0.14, STONE);
}

/// The small windows in the short returns either side of the corner.
fn returns(f: &mut Shapes) {
    for [a, b] in [
        [[-79.8, -92.8], [-78.1, -92.6]],
        [[-68.5, -100.2], [-68.2, -101.9]],
    ] {
        let face = Face::new(a, b);
        for k in 1..5 {
            let sill = BASE + 3.5 * f64::from(k) + 0.95;
            sash(f, &face, 0.0, sill, [0.85, 1.35]);
        }
    }
}

/// The south end of the Market Street wing: bare render, a few small windows.
fn end_wall(kit: &mut Kit) {
    let face = Face::new([-40.8, -95.3], [-45.1, -79.1]);
    let half = face.length / 2.0;
    let skin = face.block([-half, half], [-0.3, 0.3]);
    kit.body.extrude(&skin, 0.0, TOP - 0.35, RENDER, RENDER);
    for k in 1..5 {
        let sill = BASE + 3.5 * f64::from(k) + 0.9;
        for s in [-5.0, 0.5] {
            let small = Face {
                middle: face.middle + dir(face.facing) * 0.3,
                ..face
            };
            sash(&mut kit.fine, &small, s, sill, [0.8, 1.4]);
        }
    }
}

/// The black sign over San Carlos Street by the corner: the name down both
/// faces in white, edged in white, under a cap that reads THE.
fn street_sign(kit: &mut Kit) {
    const FROM: f64 = 6.9;
    const TO: f64 = 17.6;
    const NAME: &str = "SAINTE CLAIRE";
    let pier = Face::new([-79.8, -89.4], [-79.8, -92.8]);
    let s = &mut kit.signature;
    s.extrude(
        &pier.block([-0.2, 0.2], [0.45, 1.75]),
        FROM,
        TO,
        BLACK,
        BLACK,
    );
    s.extrude(
        &pier.block([-0.24, 0.24], [0.1, 2.1]),
        TO,
        TO + 1.05,
        BLACK,
        BLACK,
    );
    let step = (TO - FROM) / NAME.len() as f64;
    for side in [-1.0, 1.0] {
        let facing = pier.facing - 90.0 * side;
        for (k, c) in NAME.chars().rev().enumerate() {
            let y = FROM + step * (k as f64 + 0.5) - 0.31;
            let foot = pier.on(0.22 * side, y, 1.1);
            s.weighted_letters(foot, facing, &c.to_string(), 0.62, 0.16, WHITE);
        }
        let cap = pier.on(0.26 * side, TO + 0.28, 1.1);
        s.weighted_letters(cap, facing, "THE", 0.5, 0.16, WHITE);
        let edge = |u: f64, y0: f64, y1: f64| [[[-u, y0], [-u, y1]], [[u, y0], [u, y1]]];
        let mut lines = edge(0.59, FROM + 0.06, TO).to_vec();
        lines.push([[-0.59, FROM + 0.06], [0.59, FROM + 0.06]]);
        s.strokes(pier.on(0.22 * side, 0.0, 1.1), facing, &lines, 0.07, WHITE);
        let mut lines = edge(0.93, TO + 0.06, TO + 0.99).to_vec();
        lines.push([[-0.93, TO + 0.99], [0.93, TO + 0.99]]);
        lines.push([[-0.93, TO + 0.06], [0.93, TO + 0.06]]);
        s.strokes(pier.on(0.26 * side, 0.0, 1.1), facing, &lines, 0.07, WHITE);
    }
    for y in [8.0, 12.0, 16.5] {
        kit.fine
            .bar(pier.on(0.0, y, -0.1), pier.on(0.0, y, 0.5), 0.12, STEEL);
    }
}

/// The name in red letters on an open frame over the Market Street wing,
/// facing south.
fn roof_sign(kit: &mut Kit) {
    let face = Face::new([-43.6, -94.8], [-47.4, -80.4]);
    let half = 7.0;
    let s = &mut kit.signature;
    s.weighted_letters(
        face.on(0.0, 29.0, 0.12),
        face.facing,
        "SAINTE CLAIRE",
        1.75,
        0.15,
        RED,
    );
    for y in [28.8, 30.95] {
        s.bar(face.on(-half, y, 0.0), face.on(half, y, 0.0), 0.12, STEEL);
    }
    for k in 0..4 {
        let x = -half + half * 2.0 / 3.0 * f64::from(k);
        let (head, back) = (face.on(x, 31.0, 0.0), face.on(x, TOP - 0.4, -2.4));
        s.bar(face.on(x, TOP - 0.4, 0.0), head, 0.14, STEEL);
        kit.fine.bar(head, back, 0.1, STEEL);
    }
}

// Outlines from OpenStreetMap, in the block's own measure.

/// Way 995947741 and the corner, way 995947745: round from San Carlos
/// Street by the corner and Market Street to the court.
const OUTLINE: [[f64; 2]; 15] = [
    [-79.7, -33.4],
    [-79.7, -89.4],
    [-79.8, -89.4],
    [-79.8, -92.8],
    [-78.1, -92.6],
    [-68.5, -100.2],
    [-68.2, -101.9],
    [-64.9, -101.1],
    [-64.9, -101.0],
    [-40.8, -95.3],
    [-45.1, -79.1],
    [-61.9, -83.3],
    [-63.3, -82.3],
    [-63.4, -41.6],
    [-62.8, -33.4],
];
/// Way 995947747.
const LIFTS: [[f64; 2]; 5] = [
    [-65.8, -82.2],
    [-65.7, -89.2],
    [-60.6, -88.3],
    [-61.9, -83.3],
    [-63.3, -82.3],
];
/// Way 995947740.
const STAIR: [[f64; 2]; 4] = [
    [-45.1, -79.1],
    [-43.5, -84.3],
    [-46.8, -85.1],
    [-48.1, -79.8],
];
/// Way 995947749.
const EAST_STAIR: [[f64; 2]; 4] = [
    [-70.7, -33.4],
    [-70.7, -41.6],
    [-62.8, -41.6],
    [-62.8, -33.4],
];
/// Way 995947744.
const COURT: [[f64; 2]; 7] = [
    [-44.3, -45.8],
    [-44.2, -73.8],
    [-46.3, -73.8],
    [-45.1, -79.1],
    [-61.9, -83.3],
    [-63.3, -82.3],
    [-63.4, -45.8],
];
/// Way 995947743.
const KITCHENS: [[f64; 2]; 6] = [
    [-62.8, -33.4],
    [-45.9, -33.4],
    [-45.9, -43.0],
    [-44.3, -43.0],
    [-44.3, -45.8],
    [-63.4, -45.8],
];
