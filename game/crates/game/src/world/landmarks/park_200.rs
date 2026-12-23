//! 200 Park Avenue (2023), nineteen floors at Almaden Boulevard: blue glass
//! in a silver grid, split into slabs by leaning slots of terraces lined
//! with copper.
//!
//! Sources: the outline and the height are OpenStreetMap's (© OpenStreetMap
//! contributors, ODbL), way 1018464952. The floors, the slots and the
//! colors are by eye from photographs on Wikimedia Commons and the
//! architects' page, for shape and color only.

use super::kit::{band, inset, Finish, Kit, Room};
use super::office_walls::{glass, paint, Frame, Walls, ROOF};
use super::Landmark;
use bevy::math::DVec2;

pub const PARK_200: Landmark = Landmark {
    name: "200 Park Avenue",
    at: (37.3307, -121.8916),
    // The map has nothing here: it was built after the map's data.
    replaces: &[],
    bounds: [[-53.0, -1.5, -57.0], [55.0, 92.0, 55.0]],
    build: park_200,
};

/// Blue glass in a silver grid, on a frame of gray concrete.
const BLUE: Finish = glass(Room::Service, 0x1D4066, 4.3, 13.4);
const SILVER: Finish = Finish::Paint(0x8A9CBA, 0.45, 0.3);
const CONCRETE: Finish = paint(0x7F7F7F);
/// The screen round the plant on the roof, and the terraces' glass rails.
const SCREEN: Finish = paint(0x74797D);
const RAIL: Finish = Finish::Paint(0x7F9DBE, 0.1, 0.3);
/// The terraces' undersides.
const COPPER: Finish = Finish::Paint(0x75402F, 0.6, 0.1);

const P200: Frame = Frame {
    origin: [0.0, 0.0],
    bearing: 58.9,
};
/// Its corners, from the one at the boulevard and Park Avenue round by the
/// boulevard's side.
const CORNERS: [[f64; 2]; 4] = [[-33.7, -41.4], [-33.7, 40.9], [35.8, 40.9], [35.8, -41.4]];

/// A slot of terraces up one side of the tower.
struct Slot {
    /// The side it is in, of those from each of `CORNERS`.
    side: usize,
    /// Where it runs along that side at the roof, and at its foot.
    head: [f64; 2],
    foot: [f64; 2],
    /// The first floor of glass it opens.
    from: u32,
}

const SLOTS: [Slot; 6] = [
    Slot {
        side: 0,
        head: [21.5, 34.5],
        foot: [21.5, 31.5],
        from: 6,
    },
    Slot {
        side: 0,
        head: [51.0, 63.0],
        foot: [56.0, 63.0],
        from: 2,
    },
    Slot {
        side: 1,
        head: [28.0, 40.0],
        foot: [31.0, 38.0],
        from: 2,
    },
    Slot {
        side: 2,
        head: [18.3, 30.7],
        foot: [21.0, 29.0],
        from: 4,
    },
    Slot {
        side: 2,
        head: [49.0, 62.4],
        foot: [52.0, 60.7],
        from: 0,
    },
    Slot {
        side: 3,
        head: [28.0, 42.0],
        foot: [32.0, 40.0],
        from: 2,
    },
];
/// The top of the street floors, the floors of glass over them and how deep
/// the slots are.
const GLASS_FROM: f64 = 13.4;
const GLASS_FLOORS: u32 = 17;
const GLASS_FLOOR: f64 = 4.3;
const SLOT_DEPTH: f64 = 5.0;

/// The point `s` m along side `side` of 200 Park and `depth` m in from it.
fn on_side(side: usize, s: f64, depth: f64) -> [f64; 2] {
    let (a, b) = (
        DVec2::from(CORNERS[side]),
        DVec2::from(CORNERS[(side + 1) % 4]),
    );
    let along = (b - a).normalize();
    // The corners run anticlockwise in [u, v] with v down.
    let [u, v] = (a + along * s - along.perp() * depth).to_array();
    P200.at(u, v)
}

/// Where `slot` runs at floor `k`, leaning from its foot to its head.
fn opening(slot: &Slot, k: u32) -> [f64; 2] {
    let t = f64::from(k) / f64::from(GLASS_FLOORS - 1);
    [0, 1].map(|e| slot.foot[e] + (slot.head[e] - slot.foot[e]) * t)
}

/// The outline of floor `k`, cut by the slots that open it.
fn floor_plan(k: u32) -> Vec<[f64; 2]> {
    let mut plan = Vec::new();
    for (side, &[u, v]) in CORNERS.iter().enumerate() {
        plan.push(P200.at(u, v));
        for slot in SLOTS.iter().filter(|s| s.side == side && k >= s.from) {
            let [a, c] = opening(slot, k);
            plan.extend(
                [(a, 0.0), (a, SLOT_DEPTH), (c, SLOT_DEPTH), (c, 0.0)]
                    .map(|(s, depth)| on_side(side, s, depth)),
            );
        }
    }
    plan
}

/// Two street floors in a concrete frame, seventeen of glass whose slabs
/// step out a little on each floor beside the slots, a terrace across the
/// slots on every second floor, and the plant on the roof.
fn park_200(kit: &mut Kit) {
    let site = P200.plan(&CORNERS);
    kit.solid(&site);
    let street = Walls {
        from: 0.0,
        floors: 2,
        floor: 6.4,
        band: 0.9,
        cap: 0.6,
        bay: 6.6,
        pier: 0.9,
        recess: 0.6,
    };
    let b = &mut kit.body;
    let lobby = glass(Room::Lobby, 0x2A3136, 6.4, 6.4);
    street.build(b, &inset(&site, 0.2), [CONCRETE, lobby]);

    for k in 0..GLASS_FLOORS {
        let y = GLASS_FROM + f64::from(k) * GLASS_FLOOR;
        let plan = floor_plan(k);
        b.extrude(&inset(&plan, 0.15), y, y + GLASS_FLOOR, BLUE, ROOF);
        // The terraces lie on every second floor's edge.
        let edge = if k % 2 == 0 { &site } else { &plan };
        b.extrude(edge, y, y + 0.7, SILVER, ROOF);
    }
    let top = GLASS_FROM + f64::from(GLASS_FLOORS) * GLASS_FLOOR;
    b.extrude(&floor_plan(GLASS_FLOORS - 1), top, top + 0.6, SILVER, ROOF);
    b.extrude(
        &P200.block([-24.0, 27.0], [-33.0, 32.0]),
        top,
        91.4,
        SCREEN,
        ROOF,
    );

    // The grid's uprights, up to the foot of any slot over them.
    for side in 0..4 {
        let (a, c) = (CORNERS[side], CORNERS[(side + 1) % 4]);
        let length = DVec2::from(a).distance(DVec2::from(c));
        let bays = (length / 3.4).round() as usize;
        for j in 0..=bays {
            let s = (length * j as f64 / bays as f64).clamp(0.25, length - 0.25);
            let under = SLOTS.iter().filter(|slot| slot.side == side).find(|slot| {
                let from = slot.head[0].min(slot.foot[0]) - 0.6;
                let to = slot.head[1].max(slot.foot[1]) + 0.6;
                (from..to).contains(&s)
            });
            let up = under.map_or(top, |slot| {
                GLASS_FROM + f64::from(slot.from) * GLASS_FLOOR + 0.1
            });
            let ends = [on_side(side, s, 0.02), on_side(side, s, 0.3)];
            b.extrude(&band(&ends, 0.6), GLASS_FROM, up, SILVER, SILVER);
        }
    }
    // The slabs' leaning edges, and the copper under each terrace and the
    // rail on it.
    for slot in &SLOTS {
        let foot = GLASS_FROM + f64::from(slot.from) * GLASS_FLOOR;
        let (low, high) = (opening(slot, slot.from), slot.head);
        for (e, out) in [(0, -0.2), (1, 0.2)] {
            let [x0, z0] = on_side(slot.side, low[e] + out, 0.1);
            let [x1, z1] = on_side(slot.side, high[e] + out, 0.1);
            b.bar([x0, foot, z0], [x1, top, z1], 0.45, SILVER);
        }
        for k in (slot.from..GLASS_FLOORS).filter(|k| k % 2 == 0 && *k > slot.from) {
            let [a, c] = opening(slot, k);
            let ends = [on_side(slot.side, a, 2.6), on_side(slot.side, c, 2.6)];
            let y = GLASS_FROM + f64::from(k) * GLASS_FLOOR;
            kit.fine
                .extrude(&band(&ends, 4.6), y - 0.35, y + 0.1, COPPER, COPPER);
            let ends = [on_side(slot.side, a, 0.2), on_side(slot.side, c, 0.2)];
            kit.fine
                .extrude(&band(&ends, 0.1), y + 0.7, y + 1.8, RAIL, RAIL);
        }
    }
}
