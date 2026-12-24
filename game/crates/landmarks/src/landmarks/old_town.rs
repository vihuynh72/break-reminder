//! Old Town in Los Gatos, the shops made of the old school on University
//! Avenue: a cream hall with a tiled gable beside a square bell tower with
//! arched openings and green pilasters, a scrolled iron arch over the way in
//! with the name on it, a long wing under tile along the creek, seen from
//! the freeway, and the peach and pink fronts with green awnings across the
//! avenue.
//!
//! Sources: the outlines are Santa Clara County's as the map has them. The
//! heights are from the USGS lidar survey of 2020 (public domain), well
//! under the map's for the hall and the wing. The hall, the tower, the arch
//! and the fronts across the avenue are by eye from photographs on Flickr
//! ("Old Town, Los Gatos", CC BY-SA, and "Old Town Los Gatos", CC BY), for
//! shape and color only; none shows the wing, whose windows are plain.

use super::first_street::{glass, plan, spot, Front, ROOF};
use super::kit::{arch, dir, Finish, Kit, Room};
use super::la_canada::block;
use super::los_gatos_theatre::{low_shops, Shop};
use super::park_vista::tiled_eaves;
use super::san_pedro_parts::{both_ways, lettering, Letter};
use super::{Landmark, Replace};

/// The hall and its wing are one building on the map.
const SCHOOL: &[Replace] = &[Replace::Containing(37.223103, -121.981381)];
pub const HALL: Landmark = Landmark {
    name: "Old Town Los Gatos",
    at: (37.223423, -121.981391),
    replaces: SCHOOL,
    bounds: [[-45.0, -2.5, -26.0], [47.0, 15.5, 28.0]],
    build: hall,
};
pub const WING: Landmark = Landmark {
    name: "Old Town Los Gatos, the wing along the creek",
    at: (37.222985, -121.981461),
    replaces: SCHOOL,
    bounds: [[-28.0, -6.0, -44.0], [45.0, 11.5, 57.0]],
    build: wing,
};
pub const PAD: Landmark = Landmark {
    name: "Old Town Los Gatos, the low shops on the avenue",
    at: (37.222778, -121.981916),
    replaces: &[Replace::Containing(37.222788, -121.98194)],
    bounds: [[-26.0, -2.5, -19.0], [21.0, 8.0, 18.0]],
    build: pad,
};
pub const PEACH: Landmark = Landmark {
    name: "Old Town Los Gatos, the peach fronts across the avenue",
    at: (37.222989, -121.98267),
    replaces: &[Replace::Containing(37.222907, -121.982706)],
    bounds: [[-32.0, -2.5, -26.0], [27.0, 11.0, 29.0]],
    build: peach,
};
pub const PINK: Landmark = Landmark {
    name: "Old Town Los Gatos, the pink fronts across the avenue",
    at: (37.223286, -121.982285),
    replaces: &[Replace::Containing(37.223367, -121.982494)],
    bounds: [[-43.0, -2.5, -38.0], [14.0, 11.0, 23.0]],
    build: pink,
};

const CREAM: Finish = Finish::Stucco(0xDDD5C0);
const SMOOTH: Finish = Finish::Paint(0xE4DDCB, 0.85, 0.0);
const TILE: Finish = Finish::Tile(0xA0523B);
/// The pilasters and the doors, and the molding and window frames.
const GREEN: Finish = Finish::Paint(0x2F6A50, 0.7, 0.0);
const OXBLOOD: Finish = Finish::Paint(0x6A2B28, 0.8, 0.0);
const SHADE: Finish = Finish::Paint(0x3B3733, 0.9, 0.0);
const RUST: Finish = Finish::Paint(0x5B3A2C, 0.6, 0.4);
const COPPER: Finish = Finish::Paint(0x9A4E2C, 0.6, 0.2);
/// The fronts across the avenue.
const PEACH_WALL: Finish = Finish::Stucco(0xCDA48A);
const PINK_WALL: Finish = Finish::Stucco(0xC99A86);
const YELLOW: Finish = Finish::Stucco(0xDDC084);
const WHITE: Finish = Finish::Paint(0xF0EDE5, 0.6, 0.0);
const AWNING: Finish = Finish::Paint(0x1D5742, 0.9, 0.0);
const IRON: Finish = Finish::Paint(0x25262A, 0.6, 0.4);
const LAMP: Finish = Finish::Paint(0xF3E2B8, 0.4, 0.0);
const TIMBER: Finish = Finish::Paint(0x6B4630, 0.85, 0.0);
const SHOP: Finish = glass(Room::Shop, 3.6, 4.6);
const ROOMS: Finish = glass(Room::Office, 3.6, 4.6);

/// The bearing of University Avenue away from Main Street, which plans run
/// along; the hall's side of it is to the right, and its fronts face left.
const UP: f64 = 27.5;
const EAST: f64 = UP + 90.0;
const WEST: f64 = UP + 270.0;

/// The front facing the avenue from its east side, `v` m to the right of
/// the point and with its middle `u` m along it. Seen from in front, right
/// is back toward Main Street.
fn west(u: f64, v: f64) -> Front {
    Front {
        foot: spot(UP, [u, v]),
        facing: WEST,
    }
}

fn hall(kit: &mut Kit) {
    /// The gable's middle, its half width, and the line of the front.
    const MIDDLE: f64 = 7.6;
    const HALF: f64 = 8.3;
    const LINE: f64 = -6.0;
    for (u, v, top) in [
        ([MIDDLE - HALF, MIDDLE + HALF], [LINE, 39.0], 8.8),
        ([MIDDLE + HALF, 22.0], [LINE + 5.0, 38.5], 5.6),
        ([MIDDLE + HALF, 20.4], [LINE + 0.4, LINE + 8.0], 8.6),
    ] {
        let outline = plan(UP, &block(u, v));
        kit.solid(&outline);
        kit.body.extrude(&outline, 0.0, top, CREAM, ROOF);
    }
    kit.body.roof(
        spot(UP, [MIDDLE, (LINE + 39.0) / 2.0]),
        [46.4, 2.0 * HALF + 1.2],
        EAST,
        [8.7, 11.5],
        false,
        [TILE, CREAM],
    );
    let front = west(MIDDLE, LINE);
    let f = &mut kit.fine;
    f.barge(
        front.on(0.0, 8.7, 0.55),
        WEST,
        [HALF + 0.6, 2.85],
        0.3,
        TILE,
    );
    let vent = [[-0.3, 9.5], [0.3, 9.5], [0.3, 10.5], [-0.3, 10.5]];
    f.pane(&vent, front.on(0.0, 0.0, 0.03), WEST, SHADE);
    front.block(f, [-1.3, 1.3], [8.7, 8.95], 0.1, SMOOTH);
    // Three arched windows over a door between green pilasters.
    for u in [-4.6, 0.0, 4.2] {
        front.window(f, u, 5.6, [1.3, 2.3], 0.5, [OXBLOOD, ROOMS]);
        front.block(f, [u - 0.9, u + 0.9], [5.3, 5.45], 0.14, SMOOTH);
    }
    for u in [-1.5, 1.5] {
        front.block(f, [u - 0.22, u + 0.22], [0.0, 3.9], 0.14, GREEN);
    }
    front.block(f, [-1.9, 1.9], [3.9, 4.2], 0.7, OXBLOOD);
    f.doors(front.on(0.0, 0.0, 0.12), WEST, [2.0, 2.7], [OXBLOOD, SHOP]);
    for u in [-5.0, 5.0] {
        front.window(f, u, 1.0, [1.8, 2.3], 0.0, [WHITE, SHOP]);
    }
    let lot = Front {
        foot: spot(UP, [22.0, 18.0]),
        facing: UP,
    };
    for k in 0..7 {
        let u = 4.8 * (f64::from(k) - 3.0);
        lot.window(f, u, 1.0, [1.8, 2.2], 0.0, [WHITE, SHOP]);
    }
    // Its back, over the creek.
    let creek = Front {
        foot: spot(UP, [MIDDLE, 39.0]),
        facing: EAST,
    };
    for u in [-4.8, 0.0, 4.8] {
        for (sill, rise) in [(1.2, 0.0), (5.4, 0.5)] {
            creek.window(f, u, sill, [1.8, 2.0], rise, [OXBLOOD, ROOMS]);
        }
    }
    f.barge(
        creek.on(0.0, 8.7, 0.55),
        EAST,
        [HALF + 0.6, 2.85],
        0.3,
        TILE,
    );
    tower(kit);
    gate(kit);
}

/// The bell tower: plain below, then an arched opening in each face between
/// green pilasters, under a hipped roof of tile.
fn tower(kit: &mut Kit) {
    const U: [f64; 2] = [-5.2, 1.4];
    const V: [f64; 2] = [-6.5, 0.1];
    const BELL: f64 = 8.6;
    const EAVE: f64 = 12.4;
    let middle = [(U[0] + U[1]) / 2.0, (V[0] + V[1]) / 2.0];
    let half = (U[1] - U[0]) / 2.0;
    let foot = plan(UP, &block(U, V));
    kit.solid(&foot);
    let b = &mut kit.body;
    b.extrude(&foot, 0.0, EAVE, CREAM, ROOF);
    let roof = spot(UP, middle);
    b.roof(
        roof,
        [2.0 * half + 1.8; 2],
        UP,
        [EAVE, 14.4],
        true,
        [TILE, OXBLOOD],
    );
    for y in [BELL - 0.25, EAVE - 0.3] {
        let ring = plan(
            UP,
            &block([U[0] - 0.14, U[1] + 0.14], [V[0] - 0.14, V[1] + 0.14]),
        );
        b.extrude(&ring, y, y + 0.22, OXBLOOD, OXBLOOD);
    }
    let s = &mut kit.signature;
    for turn in [0.0, 90.0, 180.0, 270.0] {
        let facing = UP + turn;
        let out = dir(facing) * half;
        let face = Front {
            foot: [roof[0] + out.x, roof[1] + out.y],
            facing,
        };
        // The opening is dark, with a pale sill of the arch inside it.
        let opening = arch(1.5, [BELL + 0.15, 11.1], 0.75);
        s.pane(&opening, face.on(0.0, 0.0, 0.03), facing, SHADE);
        for u in [-1.55, 1.55] {
            face.block(s, [u - 0.28, u + 0.28], [BELL, EAVE - 0.3], 0.1, GREEN);
        }
        for u in [-half + 0.25, half - 0.25] {
            face.block(s, [u - 0.25, u + 0.25], [BELL, EAVE - 0.3], 0.1, GREEN);
        }
    }
    let front = west(middle[0], V[0]);
    let f = &mut kit.fine;
    f.weighted_letters(front.on(0.0, 7.0, 0.05), WEST, "BOOKS", 0.95, 0.2, OXBLOOD);
    front.window(f, 0.0, 3.4, [1.2, 2.4], 0.0, [WHITE, ROOMS]);
}

/// A curl of iron: a spiral of `turns` round `hub`, `radius` m at its start
/// `from` degrees clockwise from the top, tightening as it goes.
fn curl(hub: [f64; 2], radius: f64, from: f64, turns: f64) -> Vec<[[f64; 2]; 2]> {
    const PIECES: u32 = 12;
    let at = |k: u32| {
        let t = f64::from(k) / f64::from(PIECES);
        let (sin, cos) = (from + turns * 360.0 * t).to_radians().sin_cos();
        let r = radius * (1.0 - 0.75 * t);
        [hub[0] + r * sin, hub[1] + r * cos]
    };
    (0..PIECES).map(|k| [at(k), at(k + 1)]).collect()
}

/// The arch over the way in from the avenue: curls of iron on two cream
/// pillars, and the name in copper letters along its curve.
fn gate(kit: &mut Kit) {
    const AT: [f64; 2] = [0.5, -38.8];
    const PILLAR: f64 = 3.35;
    /// The circle its letters stand on.
    const HUB: f64 = -0.6;
    const RADIUS: f64 = 4.35;
    for side in [-1.0, 1.0] {
        let u = AT[0] + side * PILLAR;
        let foot = plan(UP, &block([u - 0.65, u + 0.65], [AT[1] - 0.5, AT[1] + 0.5]));
        kit.solid(&foot);
        kit.body.extrude(&foot, 0.0, 1.35, CREAM, CREAM);
        let cap = plan(UP, &block([u - 0.75, u + 0.75], [AT[1] - 0.6, AT[1] + 0.6]));
        kit.fine.extrude(&cap, 1.35, 1.5, SMOOTH, SMOOTH);
        let diamond = [[0.0, 0.45], [0.32, 0.77], [0.0, 1.09], [-0.32, 0.77]];
        let face = west(u, AT[1] - 0.5);
        kit.fine
            .pane(&diamond, face.on(0.0, 0.0, 0.02), WEST, COPPER);
    }
    let on = |radius: f64, turn: f64| {
        let (sin, cos) = turn.to_radians().sin_cos();
        [radius * sin, HUB + radius * cos]
    };
    let mut lines = Vec::new();
    // The two rails of the arch, over and under the name.
    for radius in [RADIUS - 0.12, RADIUS + 0.78] {
        for k in 0..12 {
            let turn = |k: i32| 42.0 * (f64::from(k) / 6.0 - 1.0);
            lines.push([on(radius, turn(k)), on(radius, turn(k + 1))]);
        }
    }
    for side in [-1.0, 1.0] {
        let mirror = |mut piece: Vec<[[f64; 2]; 2]>| {
            for p in piece.iter_mut().flatten() {
                p[0] *= side;
            }
            piece
        };
        // A leg curving up from the pillar into a curl, one below it, and
        // the curls along the top.
        let leg = [[3.5, 1.5], [3.05, 2.0], [2.8, 2.7], [2.9, 3.4], [3.35, 4.0]];
        lines.extend(mirror(leg.windows(2).map(|w| [w[0], w[1]]).collect()));
        lines.extend(mirror(curl([3.3, 3.5], 0.75, 20.0, -1.4)));
        lines.extend(mirror(curl([3.75, 2.2], 0.6, 200.0, 1.3)));
        lines.extend(mirror(curl([2.0, 4.6], 0.55, 180.0, 1.3)));
        lines.extend(mirror(curl([1.0, 4.95], 0.45, 200.0, -1.3)));
        lines.extend(mirror(curl([0.42, 5.55], 0.45, 200.0, 1.3)));
    }
    let [x, z] = spot(UP, AT);
    let south = dir(UP + 180.0);
    let s = &mut kit.fine;
    both_ways(
        s,
        [x, 0.0, z],
        [x + south.x, 0.0, z + south.y],
        &lines,
        0.09,
        RUST,
    );
    let name = "OLD TOWN";
    for (facing, out) in [(WEST, -0.06), (EAST, 0.06)] {
        let letters: Vec<Letter> = name
            .chars()
            .enumerate()
            .map(|(k, c)| {
                let turn = 9.4 * (k as f64 - (name.len() as f64 - 1.0) / 2.0);
                Letter {
                    c,
                    foot: on(RADIUS, turn),
                    lean: turn,
                    height: 0.66,
                    stretch: 1.0,
                }
            })
            .collect();
        let [x, z] = spot(UP, [AT[0], AT[1] + out]);
        lettering(s, [x, 0.0, z], facing, &letters, 0.13, COPPER);
    }
}

/// The long wing: two floors of shops on the court under a tiled roof, and
/// a third below them where the ground falls to the creek.
fn wing(kit: &mut Kit) {
    const LONG: [f64; 2] = [-41.8, 41.0];
    const COURT: f64 = -1.8;
    const CREEK: f64 = 21.5;
    for (v, top) in [([COURT, 17.0], 6.9), ([17.0, CREEK], 5.2)] {
        let outline = plan(UP, &block(LONG, v));
        kit.solid(&outline);
        kit.body.extrude(&outline, 0.0, top, CREAM, ROOF);
    }
    let middle = (LONG[0] + LONG[1]) / 2.0;
    kit.body.roof(
        spot(UP, [middle, (COURT + 17.0) / 2.0]),
        [LONG[1] - LONG[0] + 1.2, 17.0 - COURT + 1.6],
        UP,
        [6.8, 9.5],
        true,
        [TILE, OXBLOOD],
    );
    let court = west(middle, COURT);
    let creek = Front {
        foot: spot(UP, [middle, CREEK]),
        facing: EAST,
    };
    let f = &mut kit.fine;
    court.block(f, [-41.4, 41.4], [3.7, 3.95], 0.15, SMOOTH);
    creek.block(f, [-41.4, 41.4], [5.1, 5.4], 0.2, SMOOTH);
    for k in 0..15 {
        let u = 5.4 * (f64::from(k) - 7.0);
        court.window(f, u, 4.6, [1.7, 1.5], 0.0, [WHITE, ROOMS]);
        let ends = [u - 2.2, u + 2.2];
        if k % 3 == 1 {
            court.awning(f, ends, 3.5, 1.3, AWNING);
        }
        court.shops(f, ends, 3.0, 5.0, [SMOOTH, SHOP]);
        for sill in [-1.9, 0.6, 3.1] {
            creek.window(f, u, sill, [2.3, 1.5], 0.0, [WHITE, ROOMS]);
        }
    }
}

/// The low shops between the avenue and the court.
fn pad(kit: &mut Kit) {
    const LONG: [f64; 2] = [-7.4, 7.2];
    const DEEP: [f64; 2] = [-19.8, 15.0];
    let outline = plan(UP, &block(LONG, DEEP));
    kit.solid(&outline);
    kit.body.extrude(&outline, 0.0, 4.9, CREAM, ROOF);
    tiled_eaves(&mut kit.body, UP, [LONG, DEEP], [4.7, 5.9], 1.7, TILE);
    let f = &mut kit.fine;
    west(-0.1, DEEP[0]).shops(f, [-6.8, 6.8], 3.2, 3.4, [GREEN, SHOP]);
    for (u, facing) in [(LONG[0], UP + 180.0), (LONG[1], UP)] {
        let side = Front {
            foot: spot(UP, [u, -2.4]),
            facing,
        };
        side.shops(f, [-16.0, 16.0], 3.2, 4.0, [GREEN, SHOP]);
        for d in [-11.0, 0.0, 11.0] {
            side.awning(f, [d - 2.6, d + 2.6], 3.7, 1.2, AWNING);
        }
    }
}

/// A front of the west side of the avenue: its span along it, `line` m out,
/// up to `top`: square pilasters under a cornice, tall upper windows of
/// small panes, and shops under awnings between lanterns.
fn pilasters(kit: &mut Kit, span: [f64; 2], line: f64, top: f64, bays: u32, wall: Finish) {
    let front = Front {
        foot: spot(UP, [0.0, line]),
        facing: EAST,
    };
    front.block(&mut kit.body, span, [0.0, top], 0.05, wall);
    let f = &mut kit.fine;
    front.block(f, span, [top - 0.75, top - 0.5], 0.3, SMOOTH);
    front.block(f, span, [top - 0.05, top + 0.12], 0.2, SMOOTH);
    let pitch = (span[1] - span[0]) / f64::from(bays);
    for k in 0..=bays {
        let u = (span[0] + pitch * f64::from(k)).clamp(span[0] + 0.45, span[1] - 0.45);
        front.block(f, [u - 0.45, u + 0.45], [0.0, top - 0.75], 0.32, wall);
        front.block(
            f,
            [u - 0.55, u + 0.55],
            [top - 1.1, top - 0.75],
            0.42,
            SMOOTH,
        );
        // A lantern on each.
        front.block(f, [u - 0.13, u + 0.13], [2.75, 3.15], 0.75, LAMP);
        front.block(f, [u - 0.18, u + 0.18], [3.15, 3.28], 0.8, IRON);
    }
    for k in 0..bays {
        let u = span[0] + pitch * (f64::from(k) + 0.5);
        let half = pitch / 2.0 - 0.55;
        front.shops(f, [u - half, u + half], 3.0, 4.0, [IRON, SHOP]);
        front.awning(f, [u - half, u + half], 3.9, 1.3, AWNING);
        let window = half.min(1.3);
        front.window(f, u, 4.4, [2.0 * window, top - 6.0], 0.0, [WHITE, ROOMS]);
        let panes: Vec<_> = [-0.5, 0.0, 0.5]
            .map(|d| u + d * window)
            .map(|u| [[u, 4.4], [u, top - 1.6]])
            .to_vec();
        f.strokes(front.on(0.0, 0.0, 0.12), EAST, &panes, 0.07, WHITE);
    }
}

/// The first building across the avenue: peach plaster, and a pink front
/// under a tiled eave at its north end.
fn peach(kit: &mut Kit) {
    const LINE: f64 = 17.8;
    let outline = [
        [-17.6, LINE],
        [17.2, LINE],
        [17.2, -18.9],
        [-28.3, -19.0],
        [-28.4, 5.4],
        [-17.5, 5.4],
    ];
    let outline = plan(UP, &outline);
    kit.solid(&outline);
    kit.body.extrude(&outline, 0.0, 5.6, PEACH_WALL, ROOF);
    pilasters(kit, [-17.6, 7.0], LINE, 7.4, 5, PEACH_WALL);
    pilasters(kit, [7.0, 17.2], LINE, 7.0, 2, PINK_WALL);
    tiled_corner(kit, [7.0, 17.2], LINE, 7.0);
}

/// A shallow hipped roof of tile over the end of a front.
fn tiled_corner(kit: &mut Kit, u: [f64; 2], line: f64, top: f64) {
    let v = [line - 7.0, line];
    let b = &mut kit.body;
    b.extrude(&plan(UP, &block(u, v)), 5.0, top, PINK_WALL, ROOF);
    tiled_eaves(b, UP, [u, v], [top - 0.05, top + 1.0], 2.4, TILE);
}

/// The second: a yellow front with a timber balcony between two pink ends
/// under tile.
fn pink(kit: &mut Kit) {
    const LINE: f64 = 3.3;
    let outline = [
        [-21.5, LINE],
        [22.0, LINE],
        [22.0, -31.0],
        [-2.0, -30.9],
        [-2.0, -34.1],
        [-21.5, -34.1],
    ];
    let outline = plan(UP, &outline);
    kit.solid(&outline);
    kit.body.extrude(&outline, 0.0, 5.2, YELLOW, ROOF);
    for u in [[-21.5, -11.5], [8.0, 22.0]] {
        pilasters(kit, u, LINE, 7.2, 2, PINK_WALL);
        tiled_corner(kit, u, LINE, 7.2);
    }
    let front = Front {
        foot: spot(UP, [0.0, LINE]),
        facing: EAST,
    };
    front.block(&mut kit.body, [-11.5, 8.0], [5.0, 6.6], 0.0, YELLOW);
    let eave = plan(UP, &block([-11.5, 8.0], [LINE - 1.5, LINE + 1.5]));
    kit.body.slab(&eave, [6.3, 7.5], WEST, 0.16, TILE);
    let f = &mut kit.fine;
    let shops: &[Shop] = &[
        ([-11.0, -4.8], TIMBER, None, ""),
        ([-4.8, 1.4], TIMBER, None, ""),
        ([1.4, 7.6], TIMBER, None, ""),
    ];
    low_shops(f, &front, shops, 3.4);
    // The balcony over the shops.
    front.block(f, [-11.0, 7.6], [3.5, 3.7], 1.3, TIMBER);
    front.block(f, [-11.0, 7.6], [4.6, 4.7], 1.3, TIMBER);
    front.beat(f, [-11.0, 7.6], [3.7, 4.65], 1.27, [0.3, 0.08], TIMBER);
    for k in 0..5 {
        let u = -10.9 + 4.6 * f64::from(k);
        f.bar(front.on(u, 0.0, 1.2), front.on(u, 6.5, 1.2), 0.2, TIMBER);
    }
    for u in [-8.5, -4.0, 0.5, 5.0] {
        front.window(f, u, 3.9, [1.6, 2.1], 0.0, [WHITE, ROOMS]);
    }
}
