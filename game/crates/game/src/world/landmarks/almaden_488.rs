//! The office tower at 488 South Almaden Boulevard, San José (2002), over
//! the junction of Highway 87 and Interstate 280: seventeen floors of deep
//! blue mirror glass ruled with a silver line at every floor, bowed toward
//! the boulevard. Up the middle of the bow runs a bay of tan granite bands
//! between two dark slots, ending in an open loggia of four fat white
//! columns before teal glass under a pale fascia; the north, east and south
//! sides stand in frames of tan granite with punched square windows, a
//! floor lower than the glass, each with a tall slot cut in it. In front a
//! granite podium of shop windows opens on a recessed entrance, and a
//! parking garage fills the back of the block.
//!
//! Sources: the outline and address are OpenStreetMap's (ways 38579460 and
//! 496515705, relation 7290837; © OpenStreetMap contributors, ODbL). The
//! plan of the glass, the frames and the crown and every height (glass 79.6
//! m, crown 84.2 m, frames 74.7 m, podium 12.9 m, garage 19.4 to 22 m) are
//! measured from the 2020 USGS 3DEP lidar survey of the county. Windows,
//! bands and colors are by eye from photographs on Wikimedia Commons, for
//! shape and color only; the sign on the front is left out. The east side,
//! which no picture shows, repeats the north.

use super::kit::{bearing, dir, inset, Finish, Kit, Room, Shapes};
use super::{Landmark, Replace};
use bevy::math::DVec2;

pub const ALMADEN_488: Landmark = Landmark {
    name: "488 South Almaden",
    at: (37.32729, -121.88900),
    replaces: &[Replace::Containing(37.32729, -121.88900)],
    bounds: [[-60.0, -1.5, -60.0], [60.0, 86.0, 60.0]],
    build,
};

const MIRROR: u32 = 0x2C5E96;
const GLASS: Finish = mirror(MIRROR);
const TEAL: Finish = mirror(0x2E8078);
const SHOP: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: 0x26343C,
    floor: 6.0,
    ground: 6.0,
};
const GRANITE: Finish = Finish::Panels {
    rgb: 0xB59B86,
    size: [1.5, 1.4],
    joint: 0.03,
    tone: 0.35,
};
/// Plain granite for the bands, and the podium's dark stripe.
const BAND: Finish = Finish::Paint(0xB59B86, 0.8, 0.0);
const STRIPE: Finish = Finish::Paint(0x5A5653, 0.7, 0.0);
/// The metal of the crown, the copings and the columns, and the line at
/// every floor of the glass.
const METAL: Finish = Finish::Paint(0x9FA7AE, 0.5, 0.3);
const COLUMN: Finish = Finish::Paint(0xE6E8EA, 0.5, 0.0);
const LINE: Finish = Finish::Ink {
    rgb: 0xB4C2CE,
    under: MIRROR,
    rough: 0.4,
    metal: 0.4,
};
const SILL: Finish = Finish::Paint(0xE4E2DC, 0.7, 0.0);
const FRAME: Finish = Finish::Paint(0x3A4046, 0.5, 0.3);
/// The dark of the slots in the front and of the garage's open decks.
const DARK: Finish = Finish::Paint(0x171B20, 0.6, 0.0);
const ROOF: Finish = Finish::Deck(1);

const fn mirror(tint: u32) -> Finish {
    Finish::Glass {
        room: Room::Service,
        tint,
        floor: FLOOR as f32,
        ground: BASE as f32,
    }
}

/// The bearing u runs along, away from the boulevard; v runs along it,
/// south-south-east.
const GRID: f64 = 59.4;
/// The foot of the tower over the entrance and the height of a floor.
const BASE: f64 = 11.0;
const FLOOR: f64 = 4.2;
const GLASS_TOP: f64 = 79.6;
const FRAME_TOP: f64 = 74.7;
/// The top of the slots cut in the frames.
const SLOT_TOP: f64 = 68.4;
/// The loggia: its floor, the foot of its fascia and its top.
const LOGGIA: [f64; 3] = [BASE + 14.0 * FLOOR, 82.0, 84.2];
const PODIUM: f64 = 12.9;

/// The dark slots each side of the granite bay, from and to in v.
const SLOTS: [[f64; 2]; 2] = [[-3.5, -2.3], [22.4, 23.6]];

/// The granite frames' outer corners: the north wall, the east wall's two
/// halves and the south wall, clockwise seen from above.
const NORTH: [[f64; 2]; 2] = [[-15.7, -26.2], [14.8, -19.0]];
const SOUTH: [[f64; 2]; 2] = [[14.8, 38.7], [-15.4, 46.1]];

fn g([u, v]: [f64; 2]) -> [f64; 2] {
    (dir(GRID) * u + dir(GRID + 90.0) * v).to_array()
}

fn plan(points: &[[f64; 2]]) -> Vec<[f64; 2]> {
    points.iter().copied().map(g).collect()
}

/// The bowed front at `v`.
fn bow(v: f64) -> [f64; 2] {
    [-24.5 + 2.95 * ((v - 10.0) / 34.0).powi(2), v]
}

/// The front from `from` to `to` in v, `set` m back from its bow.
fn front([from, to]: [f64; 2], set: f64) -> Vec<[f64; 2]> {
    let steps = ((to - from).abs() / 7.0).ceil();
    (0..=steps as usize)
        .map(|k| bow(from + (to - from) * k as f64 / steps))
        .map(|[u, v]| [u + set, v])
        .collect()
}

/// A wall with its outside on the left going from its first end to its
/// second: the point `along` m from the first, `out` m proud of it, and
/// the bearing it faces.
fn on([a, b]: [[f64; 2]; 2], along: f64, out: f64) -> ([f64; 2], f64) {
    let (p, q) = (DVec2::from(g(a)), DVec2::from(g(b)));
    let facing = bearing(g(a), g(b)) - 90.0;
    let at = p + (q - p).normalize() * along + dir(facing) * out;
    (at.to_array(), facing)
}

fn length([a, b]: [[f64; 2]; 2]) -> f64 {
    DVec2::from(a).distance(DVec2::from(b))
}

/// A pane `size` across and up on a wall, its foot `y` m up.
fn pane(s: &mut Shapes, wall: [[f64; 2]; 2], along: f64, y: f64, size: [f64; 2], finish: Finish) {
    let ([x, z], facing) = on(wall, along, 0.05);
    let (w, h) = (size[0] / 2.0, size[1]);
    let outline = [[-w, 0.0], [w, 0.0], [w, h], [-w, h]];
    s.pane(&outline, [x, y, z], facing, finish);
}

/// Level strokes the length of a wall at each height: a stroke runs half
/// its width past its ends.
fn lines(s: &mut Shapes, wall: [[f64; 2]; 2], ys: &[f64], width: f64, ink: Finish) {
    let half = length(wall) / 2.0;
    let ([x, z], facing) = on(wall, half, 0.06);
    let end = half - width / 2.0;
    let strokes: Vec<_> = ys.iter().map(|&y| [[-end, y], [end, y]]).collect();
    s.strokes([x, 0.0, z], facing, &strokes, width, ink);
}

fn build(kit: &mut Kit) {
    glass(kit);
    bay(kit);
    frames(kit);
    podium(kit);
}

/// The mirror glass: the bowed front with the dark slots cut in it, the
/// ends the frames stand before, the coping and the line at every floor.
fn glass(kit: &mut Kit) {
    let [north, south] = SLOTS;
    let ends = [[11.2, 36.0], [11.2, -16.4]];
    let outline = |bay: Vec<[f64; 2]>, set: f64| {
        let mut p = front([-24.1, north[0]], 0.0);
        p.push([bow(north[0])[0] + set, north[0]]);
        p.extend(bay);
        p.push([bow(south[1])[0] + set, south[1]]);
        p.extend(front([south[1], 44.0], 0.0));
        p.extend(ends);
        plan(&p)
    };
    // Below the loggia the bay comes forward between the slots.
    let mut bay = vec![[bow(north[1])[0] + 1.2, north[1]]];
    bay.extend(front([north[1], south[0]], 0.0));
    bay.push([bow(south[0])[0] + 1.2, south[0]]);
    let b = &mut kit.body;
    b.extrude(&outline(bay, 1.2), BASE, LOGGIA[0], GLASS, ROOF);
    let shaft = outline(Vec::new(), 3.4);
    b.extrude(&shaft, LOGGIA[0], GLASS_TOP - 0.8, GLASS, ROOF);
    b.extrude(
        &inset(&shaft, -0.15),
        GLASS_TOP - 0.8,
        GLASS_TOP,
        METAL,
        ROOF,
    );
    let floors: Vec<f64> = (0..=16).map(|k| BASE + FLOOR * k as f64).collect();
    let mut walls: Vec<[[f64; 2]; 2]> = Vec::new();
    for side in [[north[0], -24.1], [44.0, south[1]]] {
        walls.extend(front(side, 0.0).windows(2).map(|w| [w[0], w[1]]));
    }
    // The ends, seen past the frames and at the back of their slots.
    walls.push([bow(-24.1), ends[1]]);
    walls.push([ends[0], bow(44.0)]);
    walls.push([[11.2, 2.0], [11.2, 17.2]]);
    for wall in walls {
        lines(&mut kit.signature, wall, &floors, 0.3, LINE);
    }
    for [from, to] in SLOTS {
        let wall = [to, from].map(|v| [bow(v)[0] + 1.2, v]);
        pane(&mut kit.signature, wall, 0.6, BASE, [1.2, 58.0], DARK);
    }
}

/// The granite bay: a double band at every floor, the loggia over them and
/// its fascia.
fn bay(kit: &mut Kit) {
    let span = [SLOTS[0][1], SLOTS[1][0]];
    // The bay between two setbacks from the bow, wide by `over` each end.
    let strip = |[out, back]: [f64; 2], over: f64| {
        let span = [span[0] - over, span[1] + over];
        let mut p = front(span, out);
        p.extend(front([span[1], span[0]], back));
        plan(&p)
    };
    let band = strip([-0.2, 0.6], 0.0);
    let b = &mut kit.body;
    for k in 0..14 {
        let y = BASE + FLOOR * k as f64;
        for [from, to] in [[0.0, 0.85], [1.15, 1.95]] {
            b.extrude(&band, y + from, y + to, BAND, BAND);
        }
    }
    let [foot, fascia, top] = LOGGIA;
    b.extrude(&band, foot, foot + 0.85, BAND, BAND);
    let back = [[1.4, 19.0], [1.4, 1.0]];
    let mut core = front([span[0] + 0.4, span[1] - 0.4], 2.9);
    core.extend(back);
    b.extrude(&plan(&core), foot, fascia, TEAL, ROOF);
    let mut crown = front([span[0] - 0.2, span[1] + 0.2], -1.0);
    crown.extend(back);
    b.extrude(&plan(&crown), fascia, top, METAL, ROOF);
    for [from, to] in [[span[0], span[0] + 1.3], [span[1] - 1.3, span[1]]] {
        let mut p = front([from, to], -0.1);
        p.extend(front([to, from], 3.0));
        b.extrude(&plan(&p), foot, fascia, BAND, BAND);
    }
    let columns: Vec<_> = [1.9, 7.3, 12.8, 18.2]
        .map(|v| [bow(v)[0] + 0.8, v])
        .into_iter()
        .collect();
    b.columns(&plan(&columns), 1.2, foot + 0.8, fascia, COLUMN);
}

/// The granite frames round the back of the tower and their windows.
fn frames(kit: &mut Kit) {
    // A slot from `a` to `b` m along a wall, `deep` m into it.
    let cut = |wall: [[f64; 2]; 2], a: f64, b: f64, deep: f64| {
        let [p, q] = wall.map(DVec2::from);
        let along = (q - p).normalize();
        let inward = along.perp() * deep;
        [
            p + along * a,
            p + along * a + inward,
            p + along * b + inward,
            p + along * b,
        ]
        .map(|p| p.to_array())
    };
    let outline = |slots: bool| {
        let mut p = vec![NORTH[0]];
        if slots {
            p.extend(cut(NORTH, SLOT[0], SLOT[1], 4.2));
        }
        p.extend([NORTH[1], [14.8, 2.0], [10.8, 2.0], [10.8, 17.2]]);
        p.extend([[14.8, 17.2], SOUTH[0]]);
        if slots {
            let whole = length(SOUTH);
            p.extend(cut(SOUTH, whole - SLOT[1], whole - SLOT[0], 4.2));
        }
        p.extend([SOUTH[1], [-15.4, 40.0], [-15.7, -20.0]]);
        plan(&p)
    };
    let b = &mut kit.body;
    b.extrude(&outline(true), 0.0, SLOT_TOP, GRANITE, ROOF);
    b.extrude(&outline(false), SLOT_TOP, FRAME_TOP, GRANITE, ROOF);

    // Ten bays of windows on the north and south walls, with the slot
    // through the middle four below the top row; the first three clear the
    // podium, the rest the garage.
    let mut punch = |wall: [[f64; 2]; 2], along: f64, rows: std::ops::Range<usize>| {
        for k in rows {
            let y = BASE + FLOOR * k as f64 + 1.1;
            pane(&mut kit.signature, wall, along, y, [1.6, 2.2], GLASS);
            let ([x, z], facing) = on(wall, along, 0.06);
            kit.fine.strokes(
                [x, y, z],
                facing,
                &[[[-0.8, -0.12], [0.8, -0.12]], [[-0.8, 2.3], [0.8, 2.3]]],
                0.24,
                SILL,
            );
        }
    };
    for k in 0..10 {
        let along = 2.0 + 3.05 * k as f64;
        let slot = (3..7).contains(&k);
        let first = match (slot, along < 10.4) {
            (true, _) => 14,
            (_, true) => 1,
            _ => 3,
        };
        punch(NORTH, along, first..15);
        punch(SOUTH, length(SOUTH) - along, first.max(1)..15);
    }
    for wall in [[NORTH[1], [14.8, 2.0]], [[14.8, 17.2], SOUTH[0]]] {
        for k in 0..7 {
            let along = length(wall) / 2.0 + 2.9 * (k as f64 - 3.0);
            punch(wall, along, 3..15);
        }
    }
    punch([[-15.7, -22.6], NORTH[0]], 1.8, 1..15);
    punch([SOUTH[1], [-15.4, 42.4]], 1.8, 1..15);
}

/// The slot in the north wall, from and to along it from its front end.
const SLOT: [f64; 2] = [10.3, 21.5];

/// The podium's two wings with their shop windows, the entrance between
/// them, the low block at the corner and the garage behind.
fn podium(kit: &mut Kit) {
    let north = [
        [-27.6, -28.8],
        [-15.0, -26.0],
        [-15.0, -4.8],
        [-31.2, -4.8],
        [-29.9, -17.0],
    ];
    let south = [
        [-31.0, 24.8],
        [-15.0, 24.8],
        [-15.0, 46.0],
        [-26.6, 48.8],
        [-29.6, 36.0],
    ];
    let b = &mut kit.body;
    for wing in [&north, &south] {
        b.extrude(&plan(wing), 0.0, PODIUM, GRANITE, ROOF);
    }
    let corner = [[-25.6, -44.4], [-5.0, -44.4], [-5.0, -24.0], [-25.6, -28.0]];
    b.extrude(&plan(&corner), 0.0, 12.2, GRANITE, ROOF);
    let lobby = [[-19.6, -6.0], [-10.0, -6.0], [-10.0, 26.0], [-19.6, 26.0]];
    b.extrude(&plan(&lobby), 0.0, BASE, SHOP, ROOF);
    let garage = [
        [-6.0, -44.5],
        [32.9, -44.5],
        [32.9, 33.9],
        [14.0, 38.6],
        [14.0, -19.5],
        [-6.0, -24.2],
    ];
    kit.body.sloped(
        &plan(&garage),
        0.0,
        [19.4, 22.0],
        GRID - 90.0,
        GRANITE,
        ROOF,
    );
    let decks: Vec<f64> = (0..5).map(|k| 4.6 + 3.1 * k as f64).collect();
    for k in 0..3 {
        let wall = [garage[k], garage[k + 1]];
        lines(&mut kit.signature, wall, &decks, 1.1, DARK);
    }
    for part in [&north[..], &south, &corner, &lobby, &garage] {
        kit.solid(&plan(part));
    }
    // The tower's back, down to the ground behind the entrance.
    kit.solid(&plan(&[
        [-15.7, -26.2],
        [14.8, -19.0],
        [14.8, 38.7],
        [-15.4, 46.1],
    ]));

    // Tall shop windows along the wings, a cross of mullions in each, and
    // the dark stripe over them.
    let fronts = [
        ([north[4], north[0]], 2),
        ([north[3], north[4]], 2),
        ([south[4], south[0]], 2),
        ([south[3], south[4]], 2),
        ([[-25.6, -28.4], corner[0]], 2),
        ([corner[0], corner[1]], 3),
        ([north[2], north[3]], 2),
        ([south[0], south[1]], 2),
        ([south[2], south[3]], 2),
    ];
    for (wall, count) in fronts {
        let bay = length(wall) / count as f64;
        let wide = bay - 1.6;
        for k in 0..count {
            let along = bay * (k as f64 + 0.5);
            pane(&mut kit.signature, wall, along, 0.6, [wide, 6.4], SHOP);
            let ([x, z], facing) = on(wall, along, 0.07);
            let half = wide / 2.0;
            let mut bars = vec![[[-half, 4.6], [half, 4.6]], [[-half, 6.4], [half, 6.4]]];
            bars.extend([-half, -half / 3.0, half / 3.0, half].map(|u| [[u, 0.0], [u, 6.4]]));
            kit.fine.strokes([x, 0.6, z], facing, &bars, 0.12, FRAME);
        }
        lines(&mut kit.signature, wall, &[9.9], 0.9, STRIPE);
    }
    // Round columns carry the tower's front over the entrance.
    let columns = [-1.5, 6.5, 14.0, 22.0].map(|v| [bow(v)[0] + 1.0, v]);
    kit.body.columns(&plan(&columns), 1.1, 0.0, BASE, METAL);
    kit.posts(&plan(&columns), 0.6);
    let [x, z] = g([-19.66, 10.2]);
    for along in [-3.0, 3.0] {
        let d = dir(GRID + 90.0) * along;
        kit.fine.doors(
            [x + d.x, 0.0, z + d.y],
            GRID + 180.0,
            [3.4, 2.8],
            [METAL, SHOP],
        );
    }
}
