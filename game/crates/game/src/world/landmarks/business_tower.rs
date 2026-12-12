//! The Business Tower and the Boccardo Business Center (1971) of San José
//! State University, on South 10th Street between San Fernando and San
//! Carlos Streets: a white precast tower of nine floors, its faces ribbed
//! from the second floor to under the parapet with piers between narrow
//! slots of dark glass and blank at the corners, over a glass ground floor
//! under a deep fascia; joined at the foot to the Business Center, three
//! floors of thin concrete fins between brick end walls over a recessed
//! ground floor, under a plain cream cornice.
//!
//! Sources: the outlines and heights of the tower (38.6 m, its penthouse
//! 42.5 m), its base (4.6 m) and the Business Center (15.8 m) are
//! OpenStreetMap's (ways 25774833 and 25774691, relations 13093001,
//! 13093002 and 13093003, ways 973338164 to 973338166; © OpenStreetMap
//! contributors, ODbL), simplified to half a meter and squared to the
//! street grid. San José State University's pages give the dates and the
//! nine floors. The rest is by eye from photographs, on Wikimedia Commons
//! ("Boccardo business complex.jpg") and the university's, for shape and
//! color only.

use super::kit::{dir, inset, rect, Finish, Kit, Room, Shapes};
use super::{Landmark, Replace};
use bevy::math::DVec2;

pub const BUSINESS_TOWER: Landmark = Landmark {
    name: "Business Tower",
    // The middle of the tower.
    at: (37.33706, -121.87887),
    replaces: &[
        Replace::Named("Business Tower"),
        Replace::Named("Boccardo Business Center"),
        // The link between them, unnamed in the map.
        Replace::Containing(37.336834, -121.878912),
    ],
    bounds: [[-46.0, -1.5, -21.0], [52.0, 43.0, 84.0]],
    build,
};

/// The tower's white precast concrete, painted cooler than it is because
/// the sun warms it toward cream.
const PRECAST: Finish = Finish::Paint(0xE0E5E8, 0.8, 0.0);
/// The Business Center's fins and cornice, a little warmer.
const CONCRETE: Finish = Finish::Paint(0xDCD8CE, 0.85, 0.0);
/// Its end walls and the band under its fins.
const BRICK: Finish = Finish::Paint(0xA9644F, 0.9, 0.0);
/// Dark glass in the tower's slots onto offices, behind the Center's fins
/// onto classrooms, and round the lobby.
const GLASS: Finish = Finish::Glass {
    room: Room::Office,
    tint: 0x26303A,
    floor: ((PARAPET - BASE) / FLOORS) as f32,
    ground: BASE as f32,
};
const CLASSROOMS: Finish = Finish::Glass {
    room: Room::Classroom,
    tint: 0x26303A,
    floor: ((CORNICE - GROUND) / 3.0) as f32,
    ground: GROUND as f32,
};
const LOBBY: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: 0x26303A,
    floor: 4.0,
    ground: BASE as f32,
};
/// The Business Center's recessed ground floor, glass and teal panels.
const TEAL: Finish = Finish::Paint(0x2F5A60, 0.6, 0.1);
const ROOF: Finish = Finish::Deck(1);
/// Door frames.
const FRAME: Finish = Finish::Paint(0x3A3E42, 0.5, 0.4);

/// The bearing of the street grid, along San Fernando Street.
const GRID: f64 = 59.1;

/// The tower's half length and half width, from its middle, and its top.
const HALF: [f64; 2] = [13.1, 8.75];
const TOP: f64 = 38.6;
/// The base under it, the parapet's foot, and how deep its slots are.
const BASE: f64 = 4.6;
const PARAPET: f64 = 36.8;
const SLOT_DEPTH: f64 = 0.6;
/// The blank width at each corner, the slots across a long and a short
/// face and how wide each is.
const CORNER: f64 = 3.0;
const SLOTS: [usize; 2] = [10, 6];
const SLOT: f64 = 0.6;
/// The floors from the base to the parapet.
const FLOORS: f64 = 8.0;

/// The Business Center: its outline, the top of its ground floor, the
/// band, the foot of its cornice and its roof.
const CENTER: [[f64; 2]; 6] = [
    [-5.8, 19.6],
    [15.7, 19.6],
    [15.7, 68.4],
    [-43.5, 68.4],
    [-43.5, 44.7],
    [-5.8, 44.7],
];
const GROUND: f64 = 3.6;
const BAND: f64 = 4.4;
const CORNICE: f64 = 13.6;
const ROOF_TOP: f64 = 15.8;
/// How far the fins stand from the glass, how wide they are and their
/// spacing.
const FIN: [f64; 3] = [0.9, 0.35, 1.6];

/// A point `u` m along the grid (east-north-east) and `v` m across it
/// (south-south-east) from the tower's middle.
fn g(u: f64, v: f64) -> [f64; 2] {
    (dir(GRID) * u + dir(GRID + 90.0) * v).to_array()
}

/// The rectangle over `u` and `v`, each [from, to].
fn block([u0, u1]: [f64; 2], [v0, v1]: [f64; 2]) -> Vec<[f64; 2]> {
    rect(
        g((u0 + u1) / 2.0, (v0 + v1) / 2.0),
        [u1 - u0, v1 - v0],
        GRID,
    )
}

fn build(kit: &mut Kit) {
    tower(kit);
    center(kit);
}

/// The tower: its glass ground floor under a fascia, the ribbed shaft, the
/// parapet and the penthouse.
fn tower(kit: &mut Kit) {
    let [hu, hv] = HALF;
    let b = &mut kit.body;
    // The base, glass set back under a fascia, and the link to the Center.
    let lobby = block([-14.3, 14.4], [-10.2, 10.2]);
    b.extrude(&lobby, 0.0, BASE - 1.0, LOBBY, ROOF);
    b.extrude(
        &block([-15.8, 15.9], [-11.4, 11.7]),
        BASE - 1.0,
        BASE,
        PRECAST,
        ROOF,
    );
    let link = block([3.5, 8.5], [10.2, 20.1]);
    b.extrude(&link, 0.0, BASE - 1.0, LOBBY, ROOF);
    kit.solid(&lobby);
    kit.solid(&link);
    // Doors into the lobby from the campus and from 10th Street.
    door(kit, g(-14.3, 0.0), GRID + 180.0);
    door(kit, g(14.4, 0.0), GRID);

    let b = &mut kit.body;
    let core = block(
        [-hu + SLOT_DEPTH, hu - SLOT_DEPTH],
        [-hv + SLOT_DEPTH, hv - SLOT_DEPTH],
    );
    b.extrude(&core, BASE, PARAPET, GLASS, ROOF);
    b.extrude(&block([-hu, hu], [-hv, hv]), PARAPET, TOP, PRECAST, ROOF);
    for (su, sv) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
        let u = [su * hu, su * (hu - CORNER)];
        let v = [sv * hv, sv * (hv - CORNER)];
        b.extrude(
            &block(sorted(u), sorted(v)),
            BASE,
            PARAPET,
            PRECAST,
            PRECAST,
        );
    }
    // The piers between the slots, from the base to the parapet.
    for (along, across, slots, piers_along_u) in
        [(hu, hv, SLOTS[0], true), (hv, hu, SLOTS[1], false)]
    {
        let room = 2.0 * (along - CORNER);
        let pier = (room - slots as f64 * SLOT) / (slots - 1) as f64;
        for k in 0..slots - 1 {
            let mid = -along + CORNER + SLOT + k as f64 * (pier + SLOT) + pier / 2.0;
            let span = [mid - pier / 2.0, mid + pier / 2.0];
            for side in [-1.0, 1.0] {
                let depth = sorted([side * across, side * (across - SLOT_DEPTH - 0.1)]);
                let outline = if piers_along_u {
                    block(span, depth)
                } else {
                    block(depth, span)
                };
                b.extrude(&outline, BASE, PARAPET, PRECAST, PRECAST);
            }
        }
    }
    b.extrude(&block([-5.6, 4.7], [-3.2, 3.3]), TOP, 42.5, PRECAST, ROOF);

    // A ledge across each face at every floor, showing only in the slots:
    // the piers hide the rest of it.
    let f = &mut kit.fine;
    let floor = (PARAPET - BASE) / FLOORS;
    for k in 1..FLOORS as usize {
        let y = BASE + floor * k as f64;
        let ledge = [hv - SLOT_DEPTH - 0.05, hv - 0.2];
        for v in [ledge, [-ledge[1], -ledge[0]]] {
            f.extrude(
                &block([-hu + CORNER, hu - CORNER], v),
                y - 0.25,
                y,
                PRECAST,
                PRECAST,
            );
        }
        let ledge = [hu - SLOT_DEPTH - 0.05, hu - 0.2];
        for u in [ledge, [-ledge[1], -ledge[0]]] {
            f.extrude(
                &block(u, [-hv + CORNER, hv - CORNER]),
                y - 0.25,
                y,
                PRECAST,
                PRECAST,
            );
        }
    }
}

/// A pair of glass doors 3 m wide in a dark frame onto a lobby, on the
/// wall at `at` facing `facing`.
fn door(kit: &mut Kit, at: [f64; 2], facing: f64) {
    let [x, z] = (DVec2::from(at) + dir(facing) * 0.06).to_array();
    kit.fine
        .doors([x, 0.0, z], facing, [3.0, 2.6], [FRAME, LOBBY]);
}

/// The Business Center: the recessed ground floor, the band, the glass
/// behind the fins, the brick end walls and the cornice, and the fins.
fn center(kit: &mut Kit) {
    let outline: Vec<[f64; 2]> = CENTER.iter().map(|&[u, v]| g(u, v)).collect();
    let ground = inset(&outline, 2.0);
    let b = &mut kit.body;
    b.extrude(&ground, 0.0, GROUND, TEAL, ROOF);
    b.extrude(&inset(&outline, FIN[0]), GROUND, CORNICE, CLASSROOMS, ROOF);
    b.extrude(&inset(&outline, -0.05), GROUND, BAND, BRICK, BRICK);
    b.extrude(&inset(&outline, -0.15), CORNICE, ROOF_TOP, CONCRETE, ROOF);
    b.extrude(
        &block([-3.6, 2.2], [58.6, 61.4]),
        ROOF_TOP,
        16.8,
        CONCRETE,
        ROOF,
    );
    kit.solid(&ground);
    // Square columns carrying the band along the recessed ground floor,
    // and doors on the campus side and toward 10th Street.
    for (from, to, v) in [(-41.0, -8.0, 45.0), (-41.0, 13.0, 68.1)] {
        let mut u = from;
        while u <= to {
            let column = block([u - 0.25, u + 0.25], [v - 0.25, v + 0.25]);
            kit.body.extrude(&column, 0.0, GROUND, CONCRETE, CONCRETE);
            kit.posts(&[g((u - 0.25 + u + 0.25) / 2.0, v)], 0.3);
            u += 6.6;
        }
    }
    door(kit, g(-24.0, 46.7), GRID - 90.0);
    door(kit, g(13.7, 32.0), GRID);
    // Brick ends: the bar's two and the wing's face toward the tower.
    for (u, v) in [
        ([-43.5, -43.5 + FIN[0] + 0.1], [44.7, 68.4]),
        ([15.7 - FIN[0] - 0.1, 15.7], [44.7, 68.4]),
        ([-5.8, 15.7], [19.6, 19.6 + FIN[0] + 0.1]),
    ] {
        let wall = block(u, v);
        kit.body.extrude(&wall, 0.0, CORNICE, BRICK, BRICK);
        kit.solid(&wall);
    }
    // Fins on the long faces: the bar's north and south, the wing's sides.
    let s = &mut kit.signature;
    for (from, to, at, along_u, side) in [
        (-43.5, -5.8, 44.7, true, -1.0),
        (-43.5, 15.7, 68.4, true, 1.0),
        (20.5, 44.7, -5.8, false, -1.0),
        (20.5, 44.7, 15.7, false, 1.0),
    ] {
        fins(s, [from, to], at, along_u, side);
    }
}

/// Fins every [`FIN`] spacing along a face from `from` to `to` (in u when
/// `along_u`, else in v) standing at `at` across it, on its `side` (-1
/// toward smaller u or v, 1 toward larger).
fn fins(s: &mut Shapes, [from, to]: [f64; 2], at: f64, along_u: bool, side: f64) {
    let [depth, width, spacing] = FIN;
    let n = ((to - from - 1.0) / spacing).floor() as usize;
    let start = (from + to) / 2.0 - spacing * n as f64 / 2.0;
    let across = sorted([at - side * (depth + 0.1), at]);
    for k in 0..=n {
        let mid = start + spacing * k as f64;
        let span = [mid - width / 2.0, mid + width / 2.0];
        let outline = if along_u {
            block(span, across)
        } else {
            block(across, span)
        };
        s.extrude(&outline, BAND, CORNICE, CONCRETE, CONCRETE);
    }
}

fn sorted([a, b]: [f64; 2]) -> [f64; 2] {
    [a.min(b), a.max(b)]
}
