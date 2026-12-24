//! The old block of South Murphy Avenue in Sunnyvale, from Evelyn to
//! Washington Avenue: two rows of low shops built between 1900 and 1940
//! under strings of bulbs. The ribbon with its name is in `murphy_ribbon`.
//!
//! Sources: every front's width, roof and parapet is measured from the USGS
//! 3DEP lidar of 2020 (public domain), on the outlines the map has. The
//! clapboard hall, the brewery and the white, cream and green
//! fronts by the north end are by eye from a photograph on Wikimedia Commons
//! ("Historic Murphy Avenue, Sunnyvale (May 2025)"), for shape and color
//! only; the fronts it does not show are drawn plainly after them.

use super::kit::{arch, arch_curve, rect, Finish, Kit, Room};
use super::office_walls::{paint, Frame};
use super::san_pedro_parts::{bulbs, glazed};
use super::{Landmark, Replace};

pub const WEST_SIDE: Landmark = Landmark {
    name: "Historic Murphy Avenue",
    // The middle of the block, between the rows.
    at: (37.376_732_5, -122.030_178_5),
    replaces: &[
        Replace::Containing(37.37758, -122.03010),
        Replace::Containing(37.37749, -122.03013),
        Replace::Containing(37.37736, -122.03017),
        Replace::Containing(37.37716, -122.03024),
        Replace::Containing(37.37702, -122.03028),
        Replace::Containing(37.37692, -122.03032),
        Replace::Containing(37.37682, -122.03035),
        Replace::Containing(37.37669, -122.03038),
        Replace::Containing(37.37649, -122.03047),
        Replace::Containing(37.37636, -122.03051),
        Replace::Containing(37.37623, -122.03055),
    ],
    bounds: [[-64.0, -4.0, -112.0], [42.0, 12.0, 86.0]],
    build: west_side,
};

pub const EAST_SIDE: Landmark = Landmark {
    name: "Historic Murphy Avenue, east side",
    replaces: &[
        Replace::Containing(37.37738, -122.02975),
        Replace::Containing(37.37723, -122.02981),
        Replace::Containing(37.37711, -122.02986),
        Replace::Containing(37.37698, -122.02989),
        Replace::Containing(37.37685, -122.02997),
        Replace::Containing(37.37671, -122.02999),
        Replace::Containing(37.37657, -122.03005),
        Replace::Containing(37.37641, -122.03010),
        Replace::Containing(37.37618, -122.03017),
    ],
    bounds: [[-32.0, -4.0, -100.0], [86.0, 16.0, 98.0]],
    build: east_side,
    ..WEST_SIDE
};

/// `u` runs south down the avenue and `v` west across it.
pub(super) const AVENUE: Frame = Frame {
    origin: [0.0, 0.0],
    bearing: 194.8,
};
/// The fronts' lines, from the middle of the avenue.
const FRONT: f64 = 10.4;

const CREAM: Finish = Finish::Stucco(0xDCCFAE);
const WHITE: Finish = Finish::Stucco(0xE4E0D4);
const TAN: Finish = Finish::Stucco(0xC9AD7C);
const OCHRE: Finish = Finish::Stucco(0xC6A468);
const GREEN: Finish = Finish::Stucco(0x8FA98A);
const PINK: Finish = Finish::Stucco(0xC98F80);
const RUST: Finish = Finish::Stucco(0xA2583F);
const STRAW: Finish = Finish::Stucco(0xD9BF85);
const CLAPBOARD: Finish = Finish::Panels {
    rgb: 0xE0C98C,
    size: [60.0, 0.2],
    joint: 0.03,
    tone: 0.3,
};
const TILE: Finish = Finish::Tile(0xA4573E);
const SHAKES: Finish = paint(0x6E655C);
const ROOF: Finish = Finish::Deck(0);
const REDWOOD: Finish = paint(0x7A3B2E);
const DARK: Finish = paint(0x2C2826);
const TEAK: Finish = paint(0x6E4C34);
const SASH: Finish = paint(0xE8E4D8);
const RED: Finish = Finish::Paint(0xB02A2E, 0.9, 0.0);
const NAVY: Finish = Finish::Paint(0x2B3554, 0.9, 0.0);
const FOREST: Finish = Finish::Paint(0x2E5144, 0.9, 0.0);
const SAND: Finish = Finish::Paint(0xD8C093, 0.9, 0.0);
const SHOP: Finish = Finish::Glass {
    room: Room::Dining,
    tint: 0x20262A,
    floor: 4.0,
    ground: 5.4,
};
const ROOMS: Finish = Finish::Glass {
    room: Room::Residence,
    tint: 0x2A3238,
    floor: 3.4,
    ground: 4.0,
};

/// A shop's front: where it runs along the avenue, its roof and its
/// parapet, m over the ground at the middle of the block, its wall, its
/// floors and the awning over its windows.
struct Front {
    u: [f64; 2],
    roof: f64,
    top: f64,
    wall: Finish,
    floors: u32,
    awning: Option<Finish>,
}

const fn front(
    u: [f64; 2],
    [roof, top]: [f64; 2],
    wall: Finish,
    floors: u32,
    awning: Option<Finish>,
) -> Front {
    Front {
        u,
        roof,
        top,
        wall,
        floors,
        awning,
    }
}

/// The west side's plain fronts, north to south; the brewery is on its own.
const WEST: [Front; 13] = [
    front([-86.0, -78.6], [4.0, 6.6], TAN, 1, Some(FOREST)),
    front([-63.0, -56.0], [4.7, 5.4], CREAM, 1, Some(NAVY)),
    front([-56.0, -47.0], [7.4, 8.4], WHITE, 2, Some(DARK)),
    front([-47.0, -40.0], [4.2, 5.0], CREAM, 1, Some(NAVY)),
    front([-40.0, -33.0], [4.3, 5.3], STRAW, 1, Some(RED)),
    front([-33.0, -25.0], [4.9, 6.0], CREAM, 1, None),
    front([-17.0, -9.8], [4.9, 5.7], TAN, 1, Some(RED)),
    front([-9.8, -2.0], [8.4, 10.0], RUST, 2, None),
    front([-2.0, 9.0], [3.6, 5.0], CREAM, 1, Some(FOREST)),
    front([9.0, 20.6], [3.6, 4.9], OCHRE, 1, Some(DARK)),
    front([20.6, 43.6], [4.6, 5.9], WHITE, 1, Some(NAVY)),
    front([43.6, 51.4], [7.7, 9.1], TAN, 2, None),
    front([51.4, 74.4], [9.6, 10.7], CREAM, 2, Some(RED)),
];

/// The east side's, but for the clapboard hall.
const EAST: [Front; 11] = [
    front([-69.4, -63.0], [8.2, 9.4], CREAM, 2, None),
    front([-63.0, -55.5], [6.8, 7.6], CREAM, 2, Some(RED)),
    front([-55.5, -47.8], [4.0, 5.0], PINK, 1, Some(RED)),
    front([-47.8, -40.0], [3.5, 4.8], RUST, 1, None),
    front([-40.0, -25.0], [8.6, 9.8], STRAW, 2, Some(FOREST)),
    front([-25.0, -9.4], [8.4, 9.8], TAN, 2, None),
    front([-9.4, 6.0], [5.3, 6.4], WHITE, 1, Some(NAVY)),
    front([6.0, 28.5], [4.3, 5.6], CREAM, 1, Some(RED)),
    front([28.5, 36.0], [5.2, 6.6], OCHRE, 1, Some(DARK)),
    front([36.0, 43.9], [7.0, 8.2], PINK, 2, None),
    front([43.9, 74.4], [9.6, 10.6], CREAM, 2, Some(SAND)),
];

/// The ground falls a meter toward the north end.
fn ground(u: f64) -> f64 {
    0.0097 * u
}

/// The side of the avenue one stands on: 1 west, -1 east.
pub(super) type Side = f64;

/// The point `u` m down the avenue, `y` m up and `v` m from its middle
/// toward `side`.
pub(super) fn on(side: Side, u: f64, y: f64, v: f64) -> [f64; 3] {
    let [x, z] = AVENUE.at(u, side * v);
    [x, y, z]
}

fn block(side: Side, u: [f64; 2], [v0, v1]: [f64; 2]) -> Vec<[f64; 2]> {
    let v = [side * v0, side * v1];
    AVENUE.block(u, [v[0].min(v[1]), v[0].max(v[1])])
}

/// The bearing the fronts on `side` face.
fn facing(side: Side) -> f64 {
    AVENUE.bearing - 90.0 * side
}

/// A stucco shop: its body, a parapet with a coping, piers at its ends,
/// glass and a door between them under a signboard, an awning, and a row
/// of sash windows upstairs.
fn shop(kit: &mut Kit, side: Side, f: &Front) {
    let [u0, u1] = f.u;
    let b = &mut kit.body;
    b.extrude(&block(side, f.u, [FRONT, 40.0]), 0.0, f.roof, f.wall, ROOF);
    b.extrude(
        &block(side, f.u, [FRONT, FRONT + 0.5]),
        0.0,
        f.top,
        f.wall,
        f.wall,
    );
    b.extrude(
        &block(side, f.u, [FRONT - 0.15, FRONT + 0.6]),
        f.top - 0.05,
        f.top + 0.2,
        SASH,
        SASH,
    );
    kit.solid(&block(side, f.u, [FRONT, 40.0]));
    shopfront(kit, side, f.u, f.awning);
    if f.floors > 1 {
        let y = ground((u0 + u1) / 2.0) + 4.9;
        let count = ((u1 - u0) / 3.4).round().max(2.0);
        for k in 0..count as u32 {
            let u = u0 + (u1 - u0) * (f64::from(k) + 0.5) / count;
            window(kit, side, [u, y], [1.3, 2.0], SASH);
        }
    }
}

/// A sash window with a sill standing out under it.
fn window(kit: &mut Kit, side: Side, [u, y]: [f64; 2], size: [f64; 2], frame: Finish) {
    let at = on(side, u, y, FRONT);
    glazed(kit, at, facing(side), size, [2, 2], [ROOMS, frame]);
    let half = size[0] / 2.0 + 0.15;
    let sill = block(side, [u - half, u + half], [FRONT - 0.14, FRONT + 0.05]);
    kit.fine.extrude(&sill, y - 0.15, y, frame, frame);
}

/// A shop's street floor over `u`, in bays of 8 m or so between piers:
/// glass over a low base, on either side of a pair of doors in every other
/// bay, and a dark signboard over all.
fn shopfront(kit: &mut Kit, side: Side, [u0, u1]: [f64; 2], awning: Option<Finish>) {
    let bays = ((u1 - u0) / 8.0).round().max(1.0);
    let wide = (u1 - u0) / bays;
    for k in 0..bays as u32 {
        let [a, c] = [0.0, 1.0].map(|e| u0 + wide * (f64::from(k) + e));
        let (middle, y) = ((a + c) / 2.0, ground((a + c) / 2.0));
        for pier in [a + 0.2, c - 0.2] {
            let pier = block(side, [pier - 0.2, pier + 0.2], [FRONT - 0.12, FRONT + 0.1]);
            kit.fine.extrude(&pier, 0.0, y + 3.9, SASH, SASH);
        }
        let mut glass = |u: f64, across: f64| {
            let at = on(side, u, y + 0.55, FRONT);
            let columns = (across / 1.3).round().max(1.0) as u32;
            glazed(
                kit,
                at,
                facing(side),
                [across, 2.5],
                [columns, 1],
                [SHOP, DARK],
            );
        };
        if k % 2 == 0 {
            let across = wide / 2.0 - 1.4;
            for way in [-1.0, 1.0] {
                glass(middle + way * (1.0 + across / 2.0), across);
            }
            let door = on(side, middle, y, FRONT - 0.06);
            kit.fine.doors(door, facing(side), [1.6, 2.5], [DARK, SHOP]);
        } else {
            glass(middle, wide - 0.8);
        }
        let board = block(side, [a + 0.5, c - 0.5], [FRONT - 0.1, FRONT + 0.1]);
        kit.fine.extrude(&board, y + 3.3, y + 3.85, DARK, DARK);
        if let Some(cloth) = awning {
            let awning = block(side, [a + 0.4, c - 0.4], [FRONT - 1.5, FRONT]);
            kit.body.slab(
                &awning,
                [y + 2.75, y + 3.5],
                facing(side) + 180.0,
                0.12,
                cloth,
            );
        }
    }
}

fn west_side(kit: &mut Kit) {
    for f in &WEST {
        shop(kit, 1.0, f);
    }
    // The gabled house by Evelyn Avenue.
    let at = |u: f64, v: f64| AVENUE.at(u, v);
    let house = [-94.0, -86.0];
    let across = AVENUE.bearing + 90.0;
    let b = &mut kit.body;
    b.extrude(&block(1.0, house, [FRONT, 26.0]), 0.0, 6.6, TAN, ROOF);
    b.roof(
        at(-90.0, 17.8),
        [16.6, 8.8],
        across,
        [6.4, 9.0],
        false,
        [SHAKES, TAN],
    );
    // A low wing goes round it on Evelyn Avenue.
    let wing = AVENUE.plan(&[
        [-98.4, FRONT + 1.0],
        [-93.0, FRONT + 1.0],
        [-93.0, 25.0],
        [-86.0, 25.0],
        [-86.0, 36.0],
        [-98.4, 36.0],
    ]);
    b.extrude(&wing, 0.0, 3.2, TAN, SHAKES);
    kit.solid(&block(1.0, house, [FRONT, 26.0]));
    kit.solid(&wing);
    shopfront(kit, 1.0, house, None);
    for u in [-92.0, -88.0] {
        window(kit, 1.0, [u, 3.6], [1.3, 1.8], DARK);
    }
    let north = AVENUE.bearing + 180.0;
    for k in 0..5 {
        let v = 14.0 + 4.6 * f64::from(k);
        let [x, z] = AVENUE.at(-98.4, v);
        glazed(kit, [x, -0.2, z], north, [2.6, 2.0], [3, 1], [SHOP, DARK]);
    }
    brewery(kit);
    green_front(kit);
    // The street floor goes on round the corner of Washington Avenue.
    corner(kit, 1.0, RED);
    for u in [-70.0, -45.0, -20.0, 5.0, 30.0, 55.0] {
        let hang = |side: Side| on(side, u + 4.0 * side, ground(u) + 4.6, FRONT - 0.2);
        bulbs(&mut kit.fine, hang(1.0), hang(-1.0), 0.8);
    }
    pavement(kit, 1.0, [RED, SAND]);
}

fn east_side(kit: &mut Kit) {
    for f in &EAST {
        shop(kit, -1.0, f);
    }
    clapboard_hall(kit);
    corner(kit, -1.0, SAND);
    pavement(kit, -1.0, [SAND, FOREST]);
}

/// The brewery: ochre stucco, a stepped gable with an arched louver between
/// two pent roofs of tile on brackets, and wide redwood windows upstairs.
fn brewery(kit: &mut Kit) {
    const U: [f64; 2] = [-78.6, -63.0];
    const MIDDLE: f64 = -70.8;
    let shell = block(1.0, U, [FRONT, 40.0]);
    kit.solid(&shell);
    let b = &mut kit.body;
    b.extrude(&shell, 0.0, 7.2, OCHRE, ROOF);
    let gable = [
        [-2.9, 0.0],
        [2.9, 0.0],
        [2.9, 7.6],
        [2.2, 7.75],
        [2.0, 8.4],
        [-2.0, 8.4],
        [-2.2, 7.75],
        [-2.9, 7.6],
    ];
    let out = facing(1.0);
    b.upright(&gable, on(1.0, MIDDLE, 0.0, FRONT + 0.15), out, 0.5, OCHRE);
    for u in [[U[0], MIDDLE - 2.9], [MIDDLE + 2.9, U[1]]] {
        let eave = block(1.0, u, [FRONT - 0.95, FRONT + 1.0]);
        b.slab(&eave, [6.1, 7.6], out + 180.0, 0.16, TILE);
        for k in 0..3 {
            let u = u[0] + 0.5 + (u[1] - u[0] - 1.0) * f64::from(k) / 2.0;
            let [foot, tip] = [on(1.0, u, 5.3, FRONT), on(1.0, u, 6.0, FRONT - 0.8)];
            kit.fine.bar(foot, tip, 0.14, REDWOOD);
        }
    }
    let louver = arch(1.5, [5.7, 6.5], 0.75);
    let f = &mut kit.fine;
    f.upright(
        &louver,
        on(1.0, MIDDLE, 0.0, FRONT - 0.1),
        out,
        0.1,
        REDWOOD,
    );
    for u in [MIDDLE - 5.2, MIDDLE, MIDDLE + 5.2] {
        let at = on(1.0, u, 2.95, FRONT - 0.1);
        let columns = if u == MIDDLE { 2 } else { 3 };
        glazed(kit, at, out, [3.0, 2.4], [columns, 2], [ROOMS, REDWOOD]);
    }
    shopfront(kit, 1.0, U, Some(DARK));
}

/// The green front with a round-headed parapet, two floors high.
fn green_front(kit: &mut Kit) {
    const U: [f64; 2] = [-25.0, -17.0];
    let shell = block(1.0, U, [FRONT, 40.0]);
    kit.solid(&shell);
    let b = &mut kit.body;
    b.extrude(&shell, 0.0, 7.2, GREEN, ROOF);
    let mut face = vec![[3.95, 0.0], [3.95, 7.6]];
    let mut crown = arch_curve(5.0, [7.6, 1.3], 8);
    crown.reverse();
    face.extend(crown);
    face.extend([[-3.95, 7.6], [-3.95, 0.0]]);
    b.upright(
        &face,
        on(1.0, -21.0, 0.0, FRONT + 0.1),
        facing(1.0),
        0.4,
        GREEN,
    );
    for u in [-23.0, -19.0] {
        window(kit, 1.0, [u, 4.6], [1.5, 1.9], SASH);
    }
    shopfront(kit, 1.0, U, Some(FOREST));
}

/// The old cannery office, moved here: a tall hall of yellow clapboard
/// under a broad gable with a raised middle.
fn clapboard_hall(kit: &mut Kit) {
    const U: [f64; 2] = [-86.0, -69.4];
    const MIDDLE: f64 = -77.7;
    let shell = block(-1.0, U, [FRONT, 41.5]);
    kit.solid(&shell);
    let across = AVENUE.bearing + 90.0;
    let middle = AVENUE.at(MIDDLE, -(FRONT + 41.5) / 2.0);
    let b = &mut kit.body;
    b.extrude(&shell, 0.0, 10.7, CLAPBOARD, ROOF);
    b.roof(
        middle,
        [32.4, 18.2],
        across,
        [10.5, 12.6],
        false,
        [SHAKES, CLAPBOARD],
    );
    let upper = AVENUE.block([MIDDLE - 3.2, MIDDLE + 3.2], [-41.0, -(FRONT + 0.05)]);
    b.extrude(&upper, 10.6, 12.4, CLAPBOARD, SHAKES);
    b.roof(
        middle,
        [32.4, 7.6],
        across,
        [12.2, 14.2],
        false,
        [SHAKES, CLAPBOARD],
    );
    // The pent roof over the shops, on Evelyn Avenue's side too.
    let pent = block(-1.0, [U[0] - 1.3, U[1]], [FRONT - 1.3, FRONT + 0.1]);
    b.slab(&pent, [2.7, 3.4], facing(-1.0) + 180.0, 0.18, SHAKES);
    let end = block(-1.0, [U[0] - 1.3, U[0]], [FRONT - 1.3, 41.5]);
    b.slab(&end, [2.7, 3.4], AVENUE.bearing, 0.18, SHAKES);
    for k in 0..5 {
        let u = U[0] + 1.9 + 3.2 * f64::from(k);
        window(kit, -1.0, [u, 4.6], [1.3, 2.6], DARK);
        window(kit, -1.0, [u, 8.2], [1.3, 1.5], DARK);
    }
    window(kit, -1.0, [MIDDLE, 11.0], [2.6, 1.1], DARK);
    let north = AVENUE.bearing + 180.0;
    for k in 0..7 {
        let v = -(FRONT + 2.6 + 4.2 * f64::from(k));
        for (y, height) in [(4.6, 2.6), (8.2, 1.5)] {
            let [x, z] = AVENUE.at(U[0], v);
            glazed(kit, [x, y, z], north, [1.3, height], [2, 2], [ROOMS, DARK]);
        }
    }
    shopfront(kit, -1.0, U, None);
}

/// The side of the last building on Washington Avenue: shop windows under
/// awnings, and windows over them.
fn corner(kit: &mut Kit, side: Side, cloth: Finish) {
    const U: f64 = 74.4;
    let south = AVENUE.bearing;
    let y = ground(U);
    for k in 0..4 {
        let v = FRONT + 4.0 + 7.0 * f64::from(k);
        let [x, _, z] = on(side, U, 0.0, v);
        glazed(
            kit,
            [x, y + 0.5, z],
            south,
            [5.0, 2.6],
            [4, 1],
            [SHOP, DARK],
        );
        for dv in [-1.7, 1.7] {
            let [x, _, z] = on(side, U, 0.0, v + dv);
            glazed(
                kit,
                [x, y + 5.0, z],
                south,
                [1.3, 2.0],
                [2, 2],
                [ROOMS, SASH],
            );
        }
        let awning = block(side, [U, U + 1.4], [v - 2.8, v + 2.8]);
        kit.body
            .slab(&awning, [y + 2.9, y + 3.7], south + 180.0, 0.12, cloth);
    }
}

/// Tables under umbrellas along the curb of one side, and lamp posts with
/// white globes.
fn pavement(kit: &mut Kit, side: Side, cloth: [Finish; 2]) {
    const POST: Finish = paint(0x1E2A2C);
    const GLOBE: Finish = paint(0xF4F2EA);
    for k in 0..12 {
        let u = -80.0 + 12.6 * f64::from(k);
        let (y, v) = (ground(u), 6.9);
        let at = AVENUE.at(u, side * v);
        let f = &mut kit.fine;
        if k % 3 == 2 {
            f.bar(on(side, u, y, v), on(side, u, y + 3.3, v), 0.14, POST);
            f.turned(
                at,
                &[
                    [0.1, y + 3.3],
                    [0.24, y + 3.55],
                    [0.16, y + 3.9],
                    [0.0, y + 4.1],
                ],
                6,
                0.0,
                GLOBE,
            );
            kit.posts(&[at], 0.15);
            continue;
        }
        f.extrude(
            &rect(at, [0.9, 0.9], AVENUE.bearing),
            y + 0.7,
            y + 0.78,
            TEAK,
            TEAK,
        );
        f.bar(on(side, u, y, v), on(side, u, y + 2.6, v), 0.07, DARK);
        f.cone(at, 1.5, y + 2.2, 0.55, 8, cloth[k as usize % 2]);
        for du in [-0.95, 0.95] {
            let seat = AVENUE.at(u + du, side * v);
            f.extrude(
                &rect(seat, [0.42, 0.42], AVENUE.bearing),
                y + 0.42,
                y + 0.5,
                TEAK,
                TEAK,
            );
            f.extrude(
                &rect(seat, [0.08, 0.3], AVENUE.bearing),
                y,
                y + 0.44,
                TEAK,
                TEAK,
            );
        }
        kit.posts(&[at], 0.4);
    }
}
