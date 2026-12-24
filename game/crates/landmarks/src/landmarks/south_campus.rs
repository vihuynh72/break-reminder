//! San José State University's athletics buildings beside its stadium on
//! the South Campus, off South Seventh Street:
//!
//! - the athletic training center (2001), a weight room and training rooms
//!   in one tall hall of tan block under a low blue metal gable, high
//!   windows along both sides, glass doors onto the turf to the east and a
//!   glass lobby toward the stadium;
//! - the Simpkins Stadium Center (1990s), the football team's offices and
//!   locker rooms: two flat-roofed storeys of beige stucco either side of a
//!   hall under a blue metal gable, a porch under a blue hipped roof toward
//!   Seventh Street and the Hall of Champions' glass entrance under a blue
//!   steel canopy toward the stadium;
//! - the Simpkins Athletic Building (1997), the athletics department's
//!   offices at Seventh Street and Alma Avenue: one tall storey of beige
//!   stucco under a blue coping, its face stepping back along Seventh
//!   Street, glass entrances under blue canopies;
//! - the East Fieldhouse, a long, low block of painted masonry between
//!   Tenth Street and the softball field;
//! - the Stephens Family Pitching and Hitting Facility, batting cages under
//!   an open-sided shed with a blue metal gable beside Tenth Street.
//!
//! Sources: the outlines and heights are the county's, as the pack has them
//! (OpenStreetMap ways 32828201, 32828228, 32828237, 32828249 and 839717524
//! give the names; © OpenStreetMap contributors, ODbL). The roofs, their
//! colors and the parts' extents are from USGS aerial imagery (NAIP, public
//! domain) and the photograph "Aerial view of the southern half of Spartan
//! Keyes" on Wikimedia Commons. The university's athletics pages give the
//! dates and uses, and their photographs the training center's
//! high-windowed hall, the 2020 glass doors onto the turf, the Hall of
//! Champions' entrance and the pitching facility's open steel shed, for
//! shape and color only. Where no photograph shows a face, it is drawn as
//! its neighbours are.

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

pub const STADIUM_CENTER: Landmark = Landmark {
    name: "Simpkins Stadium Center",
    at: (37.3203923, -121.8696022),
    replaces: &[Replace::Named("Simpkins Stadium Center")],
    bounds: [[-28.0, -1.5, -36.0], [45.0, 12.0, 33.0]],
    build: stadium_center,
};

pub const ATHLETIC_BUILDING: Landmark = Landmark {
    name: "Simpkins Athletic Building",
    at: (37.3186018, -121.8694427),
    replaces: &[Replace::Named("Simpkins Athletic Building")],
    bounds: [[-43.0, -1.5, -23.0], [40.0, 9.0, 38.0]],
    build: athletic_building,
};

pub const EAST_FIELDHOUSE: Landmark = Landmark {
    name: "East Fieldhouse",
    at: (37.3226712, -121.8672202),
    replaces: &[Replace::Named("East Fieldhouse")],
    bounds: [[-20.0, -1.5, -26.0], [38.0, 7.0, 51.0]],
    build: east_fieldhouse,
};

pub const PITCHING_FACILITY: Landmark = Landmark {
    name: "Stephens Family Pitching and Hitting Facility",
    at: (37.3224527, -121.8678660),
    replaces: &[Replace::Named(
        "Stephens Family Pitching & Hitting Facility",
    )],
    bounds: [[-23.0, -1.5, -24.0], [23.0, 8.0, 24.0]],
    build: pitching_facility,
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
/// Beige stucco, and the grey concrete of piers and sills.
const STUCCO: Finish = Finish::Stucco(0xC2B7A8);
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
/// The Hall of Champions' dark glass: its front, its doors and the
/// transom its name is lettered on.
const HALL_GLASS: Finish = Finish::Glass {
    room: Room::Service,
    tint: 0x1E2428,
    floor: 3.7,
    ground: 4.1,
};
const GOLD_LETTERS: Finish = Finish::Ink {
    rgb: 0xC9A24A,
    under: 0x1E2428,
    rough: 0.4,
    metal: 0.5,
};
/// Glass onto a weight room, a gym's high windows, offices and a lobby.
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
const OFFICE: Finish = Finish::Glass {
    room: Room::Office,
    tint: 0x2A343C,
    floor: 3.7,
    ground: 4.1,
};
const LOBBY: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: 0x2A343C,
    floor: 3.7,
    ground: 4.1,
};
/// Painted block, smoother and paler than the split-face.
const PAINTED_BLOCK: Finish = Finish::Panels {
    rgb: 0xBDB09A,
    size: [0.4, 0.2],
    joint: 0.01,
    tone: 0.1,
};
/// The athletic building's warmer beige stucco.
const ADMIN_STUCCO: Finish = Finish::Stucco(0xAC9878);
const BLUE_DOOR: Finish = Finish::Paint(0x23548F, 0.5, 0.3);
const TURF: Finish = Finish::Paint(0x2F6E45, 0.95, 0.0);
/// The shed's rust-red steel frame inside, and the black netting of the
/// cages, fading into a dark haze where its strands grow too fine to draw.
const RUST: Finish = Finish::Paint(0x7A3A2A, 0.6, 0.3);
/// The underside of the roof's pale metal decking.
const DECKING: Finish = Finish::Paint(0xC4C7C4, 0.5, 0.4);
const NET: Finish = Finish::Ink {
    rgb: 0x1A1C1C,
    under: 0x2A3330,
    rough: 0.8,
    metal: 0.0,
};
/// Dark green windscreen on a fence.
const SCREEN: Finish = Finish::Paint(0x24342A, 0.9, 0.0);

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

/// A pair of steel service doors drawn as [`door`] draws them.
fn service(s: &mut Shapes, f: Frame, at: [f64; 2], facing: f64, width: f64) {
    let at3 = f.on(at, facing, 0.06, 0.0);
    s.service_doors(at3, facing, [width, 2.2], [FRAME, STEEL]);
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
        s.service_door(f.on([a1, bb], f.face(0), 0.06, 0.0), f.face(0), 3.8);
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
    service(s, f, [0.0, b0], f.face(3), 1.8);
    service(s, f, [18.0, b0], f.face(3), 1.0);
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
    service(s, f, [-11.1, -4.0], f.face(2), 1.0);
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

/// The Simpkins Stadium Center: flat-roofed blocks of beige stucco either
/// side of a hall under a blue gable, a low wing to the north-west, the
/// porch toward Seventh Street and the Hall of Champions' entrance toward
/// the stadium.
fn stadium_center(kit: &mut Kit) {
    const TOP: f64 = 7.8;
    const RIDGE: f64 = 9.4;
    let f = Frame(59.3);
    let west = f.block([-15.6, 0.4], [-16.6, 23.8]);
    let east = f.block([16.0, 34.0], [-16.6, 23.8]);
    let [h0, h1, n, s0] = [0.4, 16.0, -19.0, 26.7];
    let hall = f.block([h0, h1], [n, s0]);
    let wing = f.block([-13.9, -1.0], [-23.2, -16.6]);
    for outline in [&west, &east, &hall, &wing] {
        kit.solid(outline);
    }
    let b = &mut kit.body;
    for block in [&west, &east] {
        b.extrude(block, 0.0, TOP, STUCCO, DECK);
        b.extrude(&inset(block, -0.04), 0.0, 0.9, CONCRETE, CONCRETE);
        bands(b, block, [TOP - 0.3, TOP], 0.3, -0.15, CONCRETE);
    }
    b.extrude(&hall, 0.0, TOP - 0.6, STUCCO, DECK);
    b.extrude(&inset(&hall, -0.04), 0.0, 0.9, CONCRETE, CONCRETE);
    b.roof(
        f.p((h0 + h1) / 2.0, (n + s0) / 2.0),
        [s0 - n, h1 - h0 + 1.0],
        f.face(1),
        [TOP - 0.6, RIDGE],
        false,
        [BLUE_ROOF, STUCCO],
    );
    b.extrude(&wing, 0.0, 4.6, STUCCO, DECK);
    b.extrude(&inset(&wing, -0.04), 0.0, 0.9, CONCRETE, CONCRETE);
    bands(b, &wing, [4.3, 4.6], 0.3, -0.15, CONCRETE);
    // Air handlers on the flat roofs.
    for (a, bb) in [(-9.0, -8.0), (-6.0, 10.0), (24.0, -6.0), (27.0, 12.0)] {
        b.extrude(
            &f.block([a, a + 2.6], [bb, bb + 3.6]),
            TOP,
            TOP + 1.4,
            STEEL,
            STEEL,
        );
    }
    let s = &mut kit.fine;
    // Two rows of windows on the faces toward Seventh Street, the north and
    // the stadium; offices over locker rooms.
    let rows = [[1.2, 2.7], [4.6, 6.4]];
    for bb in [-13.0, -8.5, 8.5, 13.0, 17.5, 21.5] {
        for row in rows {
            window(
                s,
                f,
                [-15.6, bb],
                f.face(2),
                2.2,
                row,
                [OFFICE, MULLIONS],
                2,
                true,
            );
        }
    }
    for (a, faces) in [
        (-10.0, [3, 1]),
        (-4.0, [3, 1]),
        (22.0, [3, 1]),
        (28.0, [3, 1]),
    ] {
        for k in faces {
            let bb = if k == 3 { -16.6 } else { 23.8 };
            // The north-west wing covers the west block's north face.
            let upper_only = k == 3 && a < 0.0;
            for row in rows {
                if upper_only && row[0] < 4.0 {
                    continue;
                }
                window(
                    s,
                    f,
                    [a, bb],
                    f.face(k),
                    2.2,
                    row,
                    [OFFICE, MULLIONS],
                    2,
                    true,
                );
            }
        }
    }
    for bb in [-12.0, -4.0, 4.0, 12.0, 20.0] {
        window(
            s,
            f,
            [34.0, bb],
            f.face(0),
            2.2,
            rows[1],
            [OFFICE, MULLIONS],
            2,
            true,
        );
    }
    door(s, f, [34.0, -8.0], f.face(0), 1.8, STEEL);
    door(s, f, [-7.5, -23.2], f.face(3), 1.0, STEEL);
    porch(kit, f);
    hall_of_champions(kit, f, [h0, h1], s0);
}

/// The porch toward Seventh Street: a blue hipped roof on four stucco piers
/// over glass doors.
fn porch(kit: &mut Kit, f: Frame) {
    let [a0, a1, b0, b1] = [-19.0, -15.6, -4.9, 5.5];
    let out = f.face(2);
    kit.body.roof(
        f.p((a0 + a1) / 2.0, (b0 + b1) / 2.0),
        [b1 - b0 + 0.8, a1 - a0 + 0.8],
        f.face(1),
        [4.2, 5.9],
        true,
        [BLUE_ROOF, STUCCO],
    );
    let mut posts = Vec::new();
    for bb in [b0 + 0.35, b1 - 0.35] {
        for a in [a0 + 0.35, a1 - 0.1] {
            let pier = f.block([a - 0.35, a + 0.35], [bb - 0.35, bb + 0.35]);
            kit.body.extrude(&pier, 0.0, 4.2, STUCCO, STUCCO);
            posts.push(f.p(a, bb));
        }
    }
    let beam = inset(&f.block([a0, a1], [b0, b1]), 0.0);
    bands(&mut kit.body, &beam, [3.6, 4.2], 0.5, -0.25, STUCCO);
    kit.posts(&posts, 0.5);
    let s = &mut kit.fine;
    let glass = rect([0.0, 1.6], [6.4, 3.0], 90.0);
    s.upright(&glass, f.on([a1, 0.3], out, 0.0, 0.0), out, 0.12, LOBBY);
    glazing(s, f, [[a1, 3.5], [a1, -2.9]], out, [0.1, 3.1], [1.6, 3.0]);
    door(s, f, [a1, 0.3], out, 1.8, LOBBY);
}

/// The Hall of Champions' entrance at the hall's end toward the stadium: a
/// glass front with a pair of doors under the hall's name in gold, under a
/// flat canopy on blue steel beams carried by blue posts on concrete piers.
fn hall_of_champions(kit: &mut Kit, f: Frame, [h0, h1]: [f64; 2], front: f64) {
    let out = f.face(1);
    let middle = (h0 + h1) / 2.0;
    let s = &mut kit.fine;
    let glass = rect([0.0, 1.9], [h1 - h0 - 1.6, 3.6], 90.0);
    s.upright(
        &glass,
        f.on([middle, front], out, 0.0, 0.0),
        out,
        0.12,
        HALL_GLASS,
    );
    glazing(
        s,
        f,
        [[h0 + 0.8, front], [h1 - 0.8, front]],
        out,
        [0.1, 3.7],
        [1.55, 2.5],
    );
    door(s, f, [middle, front], out, 1.9, HALL_GLASS);
    // The name in gold on the dark transom over the doors.
    let transom = rect([0.0, 2.82], [2.3, 0.7], 90.0);
    s.upright(
        &transom,
        f.on([middle, front], out, 0.04, 0.0),
        out,
        0.06,
        HALL_GLASS,
    );
    let sign = f.on([middle, front], out, 0.08, 0.0);
    s.weighted_letters(
        [sign[0], 2.88, sign[2]],
        out,
        "JEFF GARCIA",
        0.24,
        0.14,
        GOLD_LETTERS,
    );
    s.weighted_letters(
        [sign[0], 2.55, sign[2]],
        out,
        "HALL OF CHAMPIONS",
        0.15,
        0.14,
        GOLD_LETTERS,
    );
    // The canopy: a deck on beams out from the wall, posts on tapered
    // concrete piers at its outer edge, each braced up to the deck's edge.
    let reach = 3.4;
    let deck = f.block([h0 + 0.5, h1 - 0.5], [front, front + reach]);
    kit.body.extrude(&deck, 3.75, 3.9, CONCRETE, BLUE);
    let mut posts = Vec::new();
    for k in 0..4 {
        let a = h0 + 1.2 + (h1 - h0 - 2.4) * f64::from(k) / 3.0;
        let s = &mut kit.fine;
        s.bar(
            f.on([a, front], out, 0.0, 3.65),
            f.on([a, front], out, reach, 3.65),
            0.22,
            BLUE,
        );
        let edge = f.on([a, front], out, reach - 0.3, 0.0);
        let foot = rect([edge[0], edge[2]], [0.7, 0.7], f.face(0));
        kit.body.extrude(&foot, 0.0, 0.3, CONCRETE, CONCRETE);
        for (side, [from, to]) in [(0.56, [0.3, 0.9]), (0.44, [0.9, 1.5])] {
            let pier = rect([edge[0], edge[2]], [side, side], f.face(0));
            kit.body.extrude(&pier, from, to, CONCRETE, CONCRETE);
        }
        let s = &mut kit.fine;
        s.bar([edge[0], 1.5, edge[2]], [edge[0], 3.62, edge[2]], 0.2, BLUE);
        s.bar(
            [edge[0], 2.6, edge[2]],
            f.on([a, front], out, reach, 3.7),
            0.12,
            BLUE,
        );
        posts.push([edge[0], edge[2]]);
    }
    kit.posts(&posts, 0.35);
}

/// The Simpkins Athletic Building: one tall storey of beige stucco over a
/// concrete base under a blue coping, its face stepping back along Seventh
/// Street, offices' windows along Seventh Street and Alma Avenue, a glass
/// entrance under a blue canopy toward the stadium across Seventh Street, a
/// second toward the car park, and a lower wing to the west.
fn athletic_building(kit: &mut Kit) {
    const TOP: f64 = 6.8;
    let f = Frame(73.8);
    let outline: Vec<[f64; 2]> = [
        [0.1, -9.6],
        [0.1, -14.3],
        [21.3, -14.3],
        [21.3, -9.1],
        [25.6, -9.1],
        [25.6, 9.8],
        [29.9, 9.8],
        [29.9, 27.3],
        [-29.6, 27.3],
        [-29.6, -5.7],
        [-7.7, -5.7],
        [-7.7, -9.6],
    ]
    .iter()
    .map(|&[a, b]| f.p(a, b))
    .collect();
    let wing = f.block([-39.8, -29.6], [-5.7, 1.6]);
    kit.solid(&outline);
    kit.solid(&wing);
    let b = &mut kit.body;
    for (walls, top) in [(&outline, TOP), (&wing, 4.4)] {
        b.extrude(walls, 0.0, top, ADMIN_STUCCO, DECK);
        b.extrude(&inset(walls, -0.04), 0.0, 0.8, CONCRETE, CONCRETE);
        bands(b, walls, [top - 0.4, top], 0.3, -0.15, BLUE);
        // A reveal at the head of the windows.
        bands(b, walls, [3.5, 3.65], 0.1, -0.05, CONCRETE);
    }
    for (a, bb) in [
        (-20.0, 5.0),
        (-8.0, 15.0),
        (4.0, 2.0),
        (12.0, 18.0),
        (16.0, -8.0),
    ] {
        b.extrude(
            &f.block([a, a + 2.6], [bb, bb + 3.6]),
            TOP,
            TOP + 1.3,
            STEEL,
            STEEL,
        );
    }
    let s = &mut kit.fine;
    let row = [1.1, 3.0];
    // Along Alma Avenue, and along Seventh Street.
    for k in 0..12 {
        let a = -27.0 + 4.9 * f64::from(k);
        window(
            s,
            f,
            [a, 27.3],
            f.face(1),
            2.4,
            row,
            [OFFICE, MULLIONS],
            2,
            true,
        );
    }
    for bb in [13.0, 17.4, 21.8, 25.6] {
        window(
            s,
            f,
            [29.9, bb],
            f.face(0),
            2.4,
            row,
            [OFFICE, MULLIONS],
            2,
            true,
        );
    }
    for bb in [-6.0, 6.0] {
        window(
            s,
            f,
            [25.6, bb],
            f.face(0),
            2.4,
            row,
            [OFFICE, MULLIONS],
            2,
            true,
        );
    }
    for a in [-24.0, -18.0, -12.0] {
        window(
            s,
            f,
            [a, -5.7],
            f.face(3),
            2.4,
            row,
            [OFFICE, MULLIONS],
            2,
            true,
        );
    }
    for a in [4.0, 15.0] {
        window(
            s,
            f,
            [a, -14.3],
            f.face(3),
            2.4,
            row,
            [OFFICE, MULLIONS],
            2,
            true,
        );
    }
    entrance(kit, f, [25.6, 0.0], 0);
    entrance(kit, f, [10.0, -14.3], 3);
    let s = &mut kit.fine;
    door(s, f, [-39.8, -2.0], f.face(2), 1.0, STEEL);
    door(s, f, [-20.0, 27.3], f.face(1), 1.0, STEEL);
}

/// A glass entrance 5 m wide in the wall at [a, b] of the face `k` (as
/// [`Frame::face`] numbers them): a glass front with a pair of doors,
/// under a blue canopy.
fn entrance(kit: &mut Kit, f: Frame, at: [f64; 2], k: u8) {
    let facing = f.face(k);
    let s = &mut kit.fine;
    let glass = rect([0.0, 1.6], [5.0, 3.1], 90.0);
    s.upright(&glass, f.on(at, facing, 0.0, 0.0), facing, 0.12, LOBBY);
    let [da, db] = if k % 2 == 0 { [0.0, 2.5] } else { [2.5, 0.0] };
    let ends = [[at[0] - da, at[1] - db], [at[0] + da, at[1] + db]];
    glazing(s, f, ends, facing, [0.1, 3.15], [1.25, 3.0]);
    door(s, f, at, facing, 1.9, LOBBY);
    let [x, _, z] = f.on(at, facing, 1.1, 0.0);
    kit.body.extrude(
        &rect([x, z], [6.0, 2.2], facing + 90.0),
        3.3,
        3.55,
        BLUE,
        BLUE,
    );
}

/// The East Fieldhouse: a long, low block of painted masonry along Tenth
/// Street with the softball field behind it, a blue band under its coping,
/// steel doors to the field and high windows to the street.
fn east_fieldhouse(kit: &mut Kit) {
    const TOP: f64 = 4.1;
    let f = Frame(59.2);
    let outline: Vec<[f64; 2]> = [
        [-6.1, -20.3],
        [8.1, -20.3],
        [8.1, -18.5],
        [12.8, -18.5],
        [12.8, 46.9],
        [-14.8, 46.9],
        [-14.8, -8.0],
        [-6.1, -8.0],
    ]
    .iter()
    .map(|&[a, b]| f.p(a, b))
    .collect();
    kit.solid(&outline);
    let b = &mut kit.body;
    b.extrude(&outline, 0.0, TOP, PAINTED_BLOCK, DECK);
    b.extrude(&inset(&outline, -0.04), 0.0, 0.6, BASE_BLOCK, BASE_BLOCK);
    bands(b, &outline, [TOP - 0.55, TOP - 0.2], 0.14, -0.07, BLUE);
    bands(b, &outline, [TOP - 0.2, TOP + 0.05], 0.3, -0.15, CONCRETE);
    let s = &mut kit.fine;
    // High windows toward Tenth Street, doors toward the field.
    for k in 0..9 {
        let bb = -3.0 + 5.4 * f64::from(k);
        window(
            s,
            f,
            [-14.8, bb],
            f.face(2),
            1.8,
            [2.2, 3.1],
            [OFFICE, MULLIONS],
            3,
            true,
        );
    }
    for bb in [-2.0, 12.0, 26.0, 40.0] {
        door(s, f, [12.8, bb], f.face(0), 1.8, BLUE_DOOR);
        window(
            s,
            f,
            [12.8, bb + 4.0],
            f.face(0),
            1.8,
            [2.2, 3.1],
            [OFFICE, MULLIONS],
            3,
            true,
        );
    }
    door(s, f, [1.0, -20.3], f.face(3), 1.0, BLUE_DOOR);
    door(s, f, [-14.8, 44.0], f.face(2), 1.0, BLUE_DOOR);
}

/// The Stephens Family Pitching and Hitting Facility: batting cages on a
/// turf floor under an open-sided shed: a blue metal gable on steel posts,
/// windscreen on the fence between them.
fn pitching_facility(kit: &mut Kit) {
    const EAVE: f64 = 4.6;
    const RIDGE: f64 = 6.0;
    let f = Frame(59.0);
    let [a0, a1, b0, b1] = [-13.2, 13.2, -16.1, 16.1];
    kit.body.roof(
        f.p(0.0, 0.0),
        [b1 - b0 + 0.6, a1 - a0 + 1.0],
        f.face(1),
        [EAVE, RIDGE],
        false,
        [BLUE_ROOF, DECKING],
    );
    let s = &mut kit.body;
    s.extrude(&f.block([a0, a1], [b0, b1]), 0.0, 0.06, TURF, TURF);
    // Purlins down the length under the roof.
    for a in [-9.0, -4.5, 0.0, 4.5, 9.0] {
        let [from, to] = [b0, b1].map(|bb| f.on([a, bb], f.face(0), 0.0, EAVE - 0.25));
        kit.fine.bar(from, to, 0.15, RUST);
    }
    let mut posts = Vec::new();
    for k in 0..=6 {
        let bb = b0 + 0.2 + (b1 - b0 - 0.4) * f64::from(k) / 6.0;
        for a in [a0 + 0.2, a1 - 0.2] {
            let q = f.p(a, bb);
            kit.fine
                .extrude(&rect(q, [0.3, 0.3], f.0), 0.0, EAVE, RUST, RUST);
            posts.push(q);
        }
    }
    kit.posts(&posts, 0.25);
    // Windscreen on the fence round all four sides but the gate.
    let s = &mut kit.fine;
    for (from, to, facing) in [
        ([a0, b0], [a1, b0], f.face(3)),
        ([a1, b0], [a1, b1], f.face(0)),
        ([a1, b1], [a0, b1], f.face(1)),
        ([a0, b1], [a0, b0], f.face(2)),
    ] {
        let mid = [(from[0] + to[0]) / 2.0, (from[1] + to[1]) / 2.0];
        let length = (to[0] - from[0]).abs() + (to[1] - from[1]).abs();
        let screen = rect([0.0, 1.25], [length - 0.4, 2.3], 90.0);
        s.upright(&screen, f.on(mid, facing, 0.0, 0.1), facing, 0.06, SCREEN);
    }
    // Four cages down the length: netting hung from a cable along each
    // side, seen from both sides.
    let [n0, n1] = [b0 + 1.2, b1 - 1.2];
    let (length, high) = (n1 - n0, 3.8);
    let mut mesh: Vec<[[f64; 2]; 2]> = (0..=(length / 0.2) as usize)
        .map(|k| {
            let u = 0.2 * k as f64;
            [[u, 0.0], [u, high]]
        })
        .collect();
    mesh.extend((0..=19).map(|k| {
        let v = high * f64::from(k) / 19.0;
        [[0.0, v], [length, v]]
    }));
    let back: Vec<[[f64; 2]; 2]> = mesh
        .iter()
        .map(|&[[u0, v0], [u1, v1]]| [[-u0, v0], [-u1, v1]])
        .collect();
    for k in 0..4 {
        let a = a0 + 3.3 + 6.6 * f64::from(k);
        for side in [-2.4, 2.4] {
            // Seen from +a, u runs toward -b; from -a, toward +b.
            let from = f.on([a + side, n1], f.face(0), 0.0, 0.0);
            s.strokes(from, f.face(0), &mesh, 0.015, NET);
            s.strokes(from, f.face(2), &back, 0.015, NET);
            let [top0, top1] = [n0, n1].map(|bb| f.on([a + side, bb], f.face(0), 0.0, high));
            s.bar(top0, top1, 0.05, STEEL);
        }
    }
}
