//! San José State University's athletics buildings beside its stadium on
//! the South Campus, off South Seventh Street:
//!
//! - the athletic training center (2001), a weight room and training rooms
//!   in one tall hall of tan block under a low blue metal gable, high
//!   windows along both sides, glass doors onto the turf to the east and a
//!   glass lobby toward the stadium.
//!
//! Sources: the outlines and heights are the county's, as the pack has them
//! (OpenStreetMap way 32828201 gives the name; ©
//! OpenStreetMap contributors, ODbL). The roofs, their colors and the
//! parts' extents are from USGS aerial imagery (NAIP, public domain) and
//! the photograph "Aerial view of the southern half of Spartan Keyes" on
//! Wikimedia Commons. The university's athletics pages give the dates and
//! uses, and their photographs the training center's high-windowed hall
//! and the 2020 glass doors onto the turf, for shape and color only. Where no photograph shows a face, it is drawn
//! as its neighbours are.

use super::kit::{dir, inset, rect, Finish, Kit, Room, Shapes};
use super::trim::{bands, curtain};
use super::{Landmark, Replace};

pub const TRAINING_CENTER: Landmark = Landmark {
    // The real name carries a foundation's; the place takes the plain one.
    name: "Athletic Training Center",
    // The middle of the outline.
    at: (37.3209724, -121.8702288),
    replaces: &[Replace::Named("Koret Athletic Training Center")],
    bounds: [[-28.0, -1.5, -48.0], [31.0, 11.0, 18.0]],
    build: training_center,
};

/// Split-face block in a warm tan, its base course darker.
const BLOCK: Finish = Finish::Panels {
    rgb: 0xB5A794,
    size: [0.4, 0.2],
    joint: 0.012,
    tone: 0.3,
};
const BASE_BLOCK: Finish = Finish::Panels {
    rgb: 0x8E8170,
    size: [0.4, 0.2],
    joint: 0.012,
    tone: 0.3,
};
/// The grey concrete of sills.
const CONCRETE: Finish = Finish::Paint(0xB9B4AA, 0.9, 0.0);
/// The university's blue on standing-seam roofs, fascias and steel.
const BLUE_ROOF: Finish = Finish::Paint(0x3D6EA8, 0.45, 0.35);
const BLUE: Finish = Finish::Paint(0x23548F, 0.5, 0.3);
/// Flat roofs' grey membrane.
const DECK: Finish = Finish::Deck(0);
/// Steel doors and louvres in a grey that goes with the block.
const STEEL: Finish = Finish::Paint(0x8C8A84, 0.5, 0.3);
const LOUVRE: Finish = Finish::Slats(0x8C8A84, 0.5, 0.3);
/// Anodized frames, as ink over glass.
const FRAME: Finish = Finish::Paint(0xA9ADB0, 0.4, 0.6);
const MULLIONS: Finish = Finish::Ink {
    rgb: 0xA9ADB0,
    under: 0x2A343C,
    rough: 0.4,
    metal: 0.6,
};
/// Glass onto a weight room, a gym's high windows and a lobby.
const FITNESS: Finish = Finish::Glass {
    room: Room::Fitness,
    tint: 0x2A343C,
    floor: 4.0,
    ground: 7.0,
};
const HIGH: Finish = Finish::Glass {
    room: Room::Gym,
    tint: 0x2A343C,
    floor: 4.0,
    ground: 7.0,
};
const LOBBY: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: 0x2A343C,
    floor: 3.7,
    ground: 4.1,
};

/// A building's own frame, square to its walls: `a` m along the bearing it
/// holds and `b` m along the bearing a quarter turn right of it, from its
/// middle.
#[derive(Clone, Copy)]
struct Frame(f64);

impl Frame {
    fn p(self, a: f64, b: f64) -> [f64; 2] {
        let v = dir(self.0) * a + dir(self.0 + 90.0) * b;
        [v.x, v.y]
    }

    /// The rectangle over `a` and `b`, each [from, to].
    fn block(self, [a0, a1]: [f64; 2], [b0, b1]: [f64; 2]) -> Vec<[f64; 2]> {
        rect(
            self.p((a0 + a1) / 2.0, (b0 + b1) / 2.0),
            [a1 - a0, b1 - b0],
            self.0,
        )
    }

    /// The way the face looking along +a (0), +b (1), -a (2) or -b (3) looks.
    fn face(self, k: u8) -> f64 {
        self.0 + 90.0 * f64::from(k)
    }

    /// The point `out` m out along `facing` from [a, b], `y` m up.
    fn on(self, [a, b]: [f64; 2], facing: f64, out: f64, y: f64) -> [f64; 3] {
        let q = self.p(a, b);
        let d = dir(facing) * out;
        [q[0] + d.x, y, q[1] + d.y]
    }

    /// The same on the ground plan.
    fn out(self, at: [f64; 2], facing: f64, out: f64) -> [f64; 2] {
        let [x, _, z] = self.on(at, facing, out, 0.0);
        [x, z]
    }
}

/// The frame of a glass front from [a, b] `from` to `to` in the wall that
/// looks `facing`, on the face of glass set as [`window`] sets it: mullions
/// about `across` m apart and transoms `up` m apart.
#[allow(clippy::too_many_arguments)]
fn glazing(
    s: &mut Shapes,
    f: Frame,
    [from, to]: [[f64; 2]; 2],
    facing: f64,
    [sill, head]: [f64; 2],
    [across, up]: [f64; 2],
) {
    let ends = [f.out(from, facing, 0.05), f.out(to, facing, 0.05)];
    curtain(
        s,
        ends,
        facing,
        [sill, head, head],
        [across, up, 0.08],
        MULLIONS,
    );
}

/// A window `width` m wide from `sill` to `head` m up in the wall at [a, b]
/// that looks `facing`: its glass a little proud of the wall, a frame round
/// it and `across` lights, and a sill under it if `ledge`.
#[allow(clippy::too_many_arguments)]
fn window(
    s: &mut Shapes,
    f: Frame,
    at: [f64; 2],
    facing: f64,
    width: f64,
    [sill, head]: [f64; 2],
    [glass, ink]: [Finish; 2],
    across: u32,
    ledge: bool,
) {
    let pane = rect([0.0, (sill + head) / 2.0], [width, head - sill], 90.0);
    s.upright(&pane, f.on(at, facing, 0.0, 0.0), facing, 0.12, glass);
    let half = width / 2.0;
    let mut bars = vec![
        [[-half, sill], [half, sill]],
        [[-half, head], [half, head]],
        [[-half, sill], [-half, head]],
        [[half, sill], [half, head]],
    ];
    bars.extend((1..across).map(|i| {
        let u = -half + width * f64::from(i) / f64::from(across);
        [[u, sill], [u, head]]
    }));
    s.strokes(f.on(at, facing, 0.07, 0.0), facing, &bars, 0.07, ink);
    if ledge {
        let [x, _, z] = f.on(at, facing, 0.08, 0.0);
        let sill_stone = rect([x, z], [width + 0.2, 0.22], facing + 90.0);
        s.extrude(&sill_stone, sill - 0.1, sill, CONCRETE, CONCRETE);
    }
}

/// A pair of steel or glass doors in the wall at [a, b] that looks
/// `facing`, `width` m wide and 2.2 m tall, standing on the ground.
fn door(s: &mut Shapes, f: Frame, at: [f64; 2], facing: f64, width: f64, leaves: Finish) {
    s.doors(
        f.on(at, facing, 0.06, 0.0),
        facing,
        [width, 2.2],
        [FRAME, leaves],
    );
}

/// The training center: a hall of tan block 7 m to its eaves under a blue
/// standing-seam gable running down its length, a band of high windows
/// along both sides, a low block toward Seventh Street, glass doors onto
/// the turf to the east and the glass lobby toward the stadium.
fn training_center(kit: &mut Kit) {
    const EAVE: f64 = 7.0;
    const RIDGE: f64 = 9.7;
    let f = Frame(59.3);
    let [a0, a1] = [-7.3, 25.7];
    let [b0, b1] = [-36.3, 9.5];
    let hall = f.block([a0, a1], [b0, b1]);
    let annex = f.block([-11.1, a0], [-11.7, 3.0]);
    let lobby = f.block([-3.3, 4.6], [b1, 12.8]);
    for outline in [&hall, &annex, &lobby] {
        kit.solid(outline);
    }
    let b = &mut kit.body;
    b.extrude(&hall, 0.0, EAVE, BLOCK, DECK);
    b.extrude(&inset(&hall, -0.04), 0.0, 1.0, BASE_BLOCK, BASE_BLOCK);
    // The gable's ends stand flush with the end walls; its eaves overhang.
    let middle = f.p((a0 + a1) / 2.0, (b0 + b1) / 2.0);
    b.roof(
        middle,
        [b1 - b0, a1 - a0 + 1.2],
        f.face(1),
        [EAVE, RIDGE],
        false,
        [BLUE_ROOF, BLOCK],
    );
    // A blue fascia along the eaves of both sides, and blue trim up the
    // gables' edges.
    for edge in [a0 - 0.6, a1 + 0.6] {
        let fascia = f.block([edge - 0.08, edge + 0.08], [b0 - 0.1, b1 + 0.1]);
        b.extrude(&fascia, EAVE - 0.35, EAVE + 0.08, BLUE, BLUE);
    }
    let s = &mut kit.fine;
    for bb in [b0, b1] {
        let out = if bb == b0 { f.face(3) } else { f.face(1) };
        for a in [a0 - 0.6, a1 + 0.6] {
            let eave = f.on([a, bb], out, 0.12, EAVE - 0.1);
            let peak = f.on([(a0 + a1) / 2.0, bb], out, 0.12, RIDGE + 0.12);
            s.bar(eave, peak, 0.3, BLUE);
        }
    }
    // High windows along both sides, a band of them over the weight room.
    for (a, facing) in [(a0, f.face(2)), (a1, f.face(0))] {
        for k in 0..8 {
            let bb = b0 + (b1 - b0) * (f64::from(k) + 0.5) / 8.0;
            window(
                s,
                f,
                [a, bb],
                facing,
                3.4,
                [4.5, 6.3],
                [HIGH, MULLIONS],
                3,
                true,
            );
        }
    }
    // The east side: glass overhead doors onto the turf.
    for bb in [-29.0, -19.5, -10.0, -0.5] {
        window(
            s,
            f,
            [a1, bb],
            f.face(0),
            3.8,
            [0.05, 3.1],
            [FITNESS, MULLIONS],
            4,
            false,
        );
        let rails: Vec<[[f64; 2]; 2]> = (1..4)
            .map(|k| {
                let y = 0.05 + 3.05 * f64::from(k) / 4.0;
                [[-1.9, y], [1.9, y]]
            })
            .collect();
        s.strokes(
            f.on([a1, bb], f.face(0), 0.08, 0.0),
            f.face(0),
            &rails,
            0.08,
            MULLIONS,
        );
        let [x, _, z] = f.on([a1, bb], f.face(0), 0.15, 0.0);
        s.extrude(
            &rect([x, z], [4.2, 0.3], f.face(0) + 90.0),
            3.15,
            3.45,
            BLUE,
            BLUE,
        );
    }
    door(s, f, [a1, 6.0], f.face(0), 1.0, STEEL);
    // The north end: service doors and a louvre.
    door(s, f, [0.0, b0], f.face(3), 1.8, STEEL);
    door(s, f, [18.0, b0], f.face(3), 1.0, STEEL);
    let louvre = rect([0.0, 5.0], [3.0, 1.2], 90.0);
    s.upright(
        &louvre,
        f.on([9.2, b0], f.face(3), 0.0, 0.0),
        f.face(3),
        0.14,
        LOUVRE,
    );
    // The low block toward Seventh Street, with a door and a louvre.
    let b = &mut kit.body;
    b.extrude(&annex, 0.0, 4.2, BLOCK, DECK);
    b.extrude(&inset(&annex, -0.04), 0.0, 1.0, BASE_BLOCK, BASE_BLOCK);
    bands(b, &annex, [3.85, 4.2], 0.2, -0.1, BLUE);
    let s = &mut kit.fine;
    door(s, f, [-11.1, -4.0], f.face(2), 1.0, STEEL);
    let vent = rect([0.0, 2.9], [2.4, 0.9], 90.0);
    s.upright(
        &vent,
        f.on([-11.1, -9.0], f.face(2), 0.0, 0.0),
        f.face(2),
        0.14,
        LOUVRE,
    );
    // The south end: tall windows into the weight room either side of the
    // lobby.
    for a in [9.5, 15.5, 21.5] {
        window(
            s,
            f,
            [a, b1],
            f.face(1),
            2.0,
            [1.1, 5.6],
            [FITNESS, MULLIONS],
            2,
            true,
        );
    }
    lobby_front(kit, f, b1);
}

/// The training center's lobby: a glass box toward the stadium under a
/// flat roof with a blue fascia, its doors in the middle under a canopy.
fn lobby_front(kit: &mut Kit, f: Frame, b1: f64) {
    let [a0, a1, front] = [-3.3, 4.6, 12.8];
    let walls = f.block([a0, a1], [b1, front]);
    let b = &mut kit.body;
    b.extrude(&walls, 0.0, 4.0, BLOCK, DECK);
    b.extrude(&inset(&walls, -0.25), 3.6, 4.3, BLUE, DECK);
    let out = f.face(1);
    let s = &mut kit.fine;
    let middle = (a0 + a1) / 2.0;
    let glass = rect([0.0, 1.75], [a1 - a0 - 0.6, 3.3], 90.0);
    s.upright(
        &glass,
        f.on([middle, front], out, 0.0, 0.0),
        out,
        0.12,
        LOBBY,
    );
    glazing(
        s,
        f,
        [[a0 + 0.3, front], [a1 - 0.3, front]],
        out,
        [0.1, 3.4],
        [1.5, 3.3],
    );
    door(s, f, [middle, front], out, 1.8, LOBBY);
    let [x, _, z] = f.on([middle, front], out, 1.0, 0.0);
    kit.body
        .extrude(&rect([x, z], [4.0, 2.0], f.face(0)), 3.3, 3.5, BLUE, BLUE);
}
