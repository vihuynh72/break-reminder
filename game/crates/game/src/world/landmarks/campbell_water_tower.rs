//! The Campbell water tower (1928) on Orchard City Drive, the emblem of the
//! town: a cream steel tank with a round bottom and a peaked roof on four
//! laced black legs, CAMPBELL across its north and south-east sides, and beside
//! it the little white pump house of 1927 with its scalloped front.
//!
//! Sources: the pump house's outline is OpenStreetMap's (way 398077407; ©
//! OpenStreetMap contributors, ODbL). The tower's middle, the heights and
//! widths of its roof, tank and balcony (peak 42.1 m, eave 39.3 m, balcony
//! 32.9 m) are measured from the 2020 USGS 3DEP lidar survey of the county.
//! The legs, the bracing, the lettering, the pump house's front and the
//! colors are by eye from photographs on Wikimedia Commons (category "Water
//! tower, Campbell, California"), for shape and color only.

use super::kit::{arch, dir, rect, Finish, Kit, Room, Shapes};
use super::san_pedro_parts::{glazed, lettering, Letter};
use super::{Landmark, Replace};
use bevy::math::DVec2;

pub const CAMPBELL_WATER_TOWER: Landmark = Landmark {
    name: "Campbell Water Tower",
    at: (37.285951, -121.944652),
    // The pump house; the map has no tower.
    replaces: &[Replace::Named("Campbell Water Co.")],
    bounds: [[-9.0, -2.0, -9.0], [18.0, 43.0, 18.0]],
    build,
};

const CREAM: Finish = Finish::Paint(0xEBDCBC, 0.6, 0.0);
const ROOF: Finish = Finish::Paint(0xDDCDAE, 0.7, 0.0);
const BLACK: Finish = Finish::Paint(0x262B33, 0.6, 0.2);
const INK: Finish = Finish::Paint(0x263040, 0.6, 0.0);
const PIPE: Finish = Finish::Paint(0xA9B2B8, 0.5, 0.2);
const CONCRETE: Finish = Finish::Paint(0xB3AEA4, 0.9, 0.0);
const WHITE: Finish = Finish::Stucco(0xE9E5DB);
const DOOR: Finish = Finish::Paint(0xEDEADF, 0.7, 0.0);
const OXBLOOD: Finish = Finish::Paint(0x8E3A32, 0.7, 0.0);
const TILE: Finish = Finish::Tile(0xA84F3E);
const GRAVEL: Finish = Finish::Deck(0);
const GLASS: Finish = Finish::Glass {
    room: Room::Service,
    tint: 0x20262A,
    floor: 4.0,
    ground: 4.0,
};

/// The bearings of the legs, square to the streets but for a hair.
const LEGS: [f64; 4] = [43.0, 133.0, 223.0, 313.0];
/// How far a leg stands from the middle at its foot and under the balcony.
const FOOT: f64 = 8.0;
const HEAD: f64 = 3.75;
const BALCONY: f64 = 32.6;
const EAVE: f64 = 39.3;
const TANK: f64 = 3.5;
/// The heights of the two rings of struts.
const STRUTS: [f64; 2] = [11.0, 22.0];

/// The point `y` m up the leg at bearing `leg`, `aside` m round from it.
fn leg(leg: f64, y: f64, aside: f64) -> [f64; 3] {
    let out = FOOT + (HEAD - FOOT) * y / BALCONY;
    let p = dir(leg) * out + dir(leg + 90.0) * aside;
    [p.x, y, p.y]
}

fn build(kit: &mut Kit) {
    tank(kit);
    frame(kit);
    pump_house(kit);
}

/// The tank: a round bottom, a riveted drum, a roof that overhangs it and a
/// ball on the peak, with the town's name to the north and the south-east.
fn tank(kit: &mut Kit) {
    const SIDES: usize = 32;
    let middle = [0.0, 0.0];
    let b = &mut kit.body;
    let bottom: Vec<[f64; 2]> = (0..=5)
        .map(|k| (f64::from(k) * 18.0).to_radians())
        .map(|a| [TANK * a.sin(), BALCONY - 3.3 * a.cos()])
        .chain([[0.0, BALCONY]])
        .collect();
    b.turned(middle, &bottom, SIDES, 0.0, CREAM);
    let drum = [
        [0.0, BALCONY - 0.1],
        [TANK, BALCONY - 0.1],
        [TANK, EAVE],
        [0.0, EAVE],
    ];
    b.turned(middle, &drum, SIDES, 0.0, CREAM);
    let roof = [
        [0.0, EAVE - 0.1],
        [4.25, EAVE - 0.15],
        [4.25, EAVE],
        [0.0, 42.05],
    ];
    b.turned(middle, &roof, SIDES, 0.0, ROOF);
    let ball = [[0.0, 41.9], [0.25, 42.1], [0.25, 42.3], [0.0, 42.5]];
    b.turned(middle, &ball, 8, 0.0, ROOF);
    // The name, each letter on its own flat of the drum, the two names
    // toward the main street and toward the tracks.
    for face in [345.0, 130.0] {
        let name = "CAMPBELL";
        for (k, c) in name.chars().enumerate() {
            let round = 15.6 * (k as f64 - 3.5);
            let facing = face - round;
            let p = dir(facing) * (TANK + 0.04);
            let letter = Letter {
                c,
                foot: [0.0, 0.0],
                lean: 0.0,
                height: 1.85,
                stretch: 0.62,
            };
            let at = [p.x, BALCONY + 3.05, p.y];
            lettering(&mut kit.signature, at, facing, &[letter], 0.27, INK);
        }
    }
}

/// The balcony, the legs with their lacing, struts and rods, and the pipe
/// up the middle with the landing round its head.
fn frame(kit: &mut Kit) {
    let b = &mut kit.body;
    let deck = [
        [0.0, BALCONY - 0.3],
        [4.3, BALCONY - 0.3],
        [4.3, BALCONY],
        [0.0, BALCONY],
    ];
    b.turned([0.0, 0.0], &deck, 32, 0.0, BLACK);
    b.columns(&[[0.0, 0.0]], 0.5, 0.0, BALCONY - 3.2, PIPE);
    let feet = LEGS.map(|l| leg(l, 0.0, 0.0)).map(|[x, _, z]| [x, z]);
    for (&bearing, foot) in LEGS.iter().zip(feet) {
        b.extrude(
            &rect(foot, [1.1, 1.1], bearing),
            0.0,
            0.35,
            CONCRETE,
            CONCRETE,
        );
        for side in [-0.2, 0.2] {
            b.bar(
                leg(bearing, 0.0, side),
                leg(bearing, BALCONY - 0.2, side),
                0.16,
                BLACK,
            );
        }
        // The lacing between a leg's two channels.
        let steps = 28;
        let y = |k: u32| 1.0 + (BALCONY - 1.6) * f64::from(k) / f64::from(steps);
        for k in 0..steps {
            let side = if k % 2 == 0 { 0.2 } else { -0.2 };
            let ends = [leg(bearing, y(k), side), leg(bearing, y(k + 1), -side)];
            kit.fine.bar(ends[0], ends[1], 0.07, BLACK);
        }
    }
    b.extrude(
        &rect([0.0, 0.0], [2.8, 2.8], 0.0),
        0.0,
        0.15,
        CONCRETE,
        CONCRETE,
    );
    kit.posts(&feet, 0.45);
    kit.posts(&[[0.0, 0.0]], 0.4);
    let levels = [0.6, STRUTS[0], STRUTS[1], BALCONY - 0.4];
    for (k, &a) in LEGS.iter().enumerate() {
        let next = LEGS[(k + 1) % 4];
        for y in STRUTS {
            kit.body.bar(leg(a, y, 0.0), leg(next, y, 0.0), 0.24, BLACK);
        }
        for y in levels.windows(2) {
            for [from, to] in [[a, next], [next, a]] {
                kit.fine
                    .bar(leg(from, y[0], 0.0), leg(to, y[1], 0.0), 0.06, BLACK);
            }
        }
    }
    // The rail round the balcony, on its zigzag.
    const BAYS: usize = 20;
    let on = |k: usize, y: f64| {
        let p = dir(360.0 * k as f64 / (2 * BAYS) as f64) * 4.22;
        [p.x, BALCONY + y, p.y]
    };
    for k in 0..BAYS {
        let (a, b) = (2 * k, 2 * k + 2);
        kit.signature.bar(on(a, 1.05), on(b, 1.05), 0.09, BLACK);
        kit.fine.bar(on(a, 0.0), on(a + 1, 1.05), 0.06, BLACK);
        kit.fine.bar(on(a + 1, 1.05), on(b, 0.0), 0.06, BLACK);
    }
    // The landing under the tank, out to the ladder up the south-east leg.
    const LANDING: f64 = 27.9;
    let toward = LEGS[1];
    let out = dir(toward);
    let deck = rect((out * 1.5).to_array(), [5.6, 1.7], toward);
    kit.body
        .extrude(&deck, LANDING, LANDING + 0.15, BLACK, BLACK);
    let rail: Vec<[f64; 3]> = deck.iter().map(|&[x, z]| [x, LANDING + 1.1, z]).collect();
    for k in 0..4 {
        let [x, y, z] = rail[k];
        kit.fine.bar(rail[k], rail[(k + 1) % 4], 0.07, BLACK);
        kit.fine.bar([x, LANDING, z], [x, y, z], 0.07, BLACK);
    }
}

/// The pump house's front, which looks west: `[u, v]` from its middle, u to
/// the south.
const FRONT: [[f64; 2]; 21] = [
    [-4.2, -0.8],
    [4.2, -0.8],
    [4.2, 2.5],
    [4.07, 2.8],
    [3.8, 3.3],
    [3.57, 3.6],
    [3.4, 3.8],
    [3.03, 3.8],
    [3.03, 3.66],
    [2.75, 3.66],
    [2.75, 3.8],
    [1.9, 4.0],
    [0.0, 4.3],
    [-1.9, 4.0],
    [-2.75, 3.8],
    [-3.08, 3.66],
    [-3.08, 3.85],
    [-3.45, 3.85],
    [-3.6, 3.68],
    [-3.87, 3.4],
    [-4.2, 2.65],
];

/// The pump house: a white stucco box behind a scalloped front, with a
/// tiled porch over the door and tiled hoods over two windows.
fn pump_house(kit: &mut Kit) {
    const WEST: f64 = 270.0;
    let middle = DVec2::new(8.0, 12.4);
    let on = |u: f64, v: f64, out: f64| {
        let p = middle + dir(WEST - 90.0) * u + dir(WEST) * out;
        [p.x, v, p.y]
    };
    let walls = rect([12.3, 12.4], [8.4, 8.3], 90.0);
    kit.solid(&walls);
    let b = &mut kit.body;
    b.extrude(&walls, 0.0, 3.3, WHITE, GRAVEL);
    b.upright(&FRONT, on(0.0, 0.0, 0.0), WEST, 0.35, WHITE);
    // The porch: two cheeks and a lintel round the arched way in.
    let s = &mut kit.fine;
    let mut porch = vec![[-0.85, -0.6], [-0.85, 2.75], [0.85, 2.75], [0.85, -0.6]];
    porch.extend(arch(1.0, [-0.6, 1.75], 0.5));
    s.upright(&porch, on(-2.45, 0.0, 0.85), WEST, 0.2, WHITE);
    for side in [-0.75, 0.75] {
        let [x, _, z] = on(-2.45 + side, 0.0, 0.5);
        s.extrude(&rect([x, z], [0.8, 0.2], WEST), 0.0, 2.75, WHITE, WHITE);
    }
    let hood = |s: &mut Shapes, u: f64, [width, reach]: [f64; 2], [low, high]: [f64; 2]| {
        let [x, _, z] = on(u, 0.0, 0.15 + reach / 2.0);
        s.slab(
            &rect([x, z], [reach, width], WEST),
            [low, high],
            WEST - 180.0,
            0.12,
            TILE,
        );
    };
    hood(s, -2.45, [2.0, 1.1], [2.75, 3.15]);
    let [x, _, z] = on(-2.45, 0.0, 0.2);
    s.extrude(&rect([x, z], [0.1, 1.05], WEST), 0.0, 2.05, DOOR, DOOR);
    s.door_drawn(on(-2.45, 0.0, 0.9), WEST, 1.0);
    for u in [0.1, 2.1] {
        glazed(
            kit,
            on(u, 0.95, 0.2),
            WEST,
            [0.95, 1.35],
            [2, 2],
            [GLASS, OXBLOOD],
        );
        hood(&mut kit.fine, u, [1.2, 0.45], [2.35, 2.6]);
    }
    // The name, bent along the top.
    let bend = 6.4;
    let name = "CAMPBELL WATER";
    let letters: Vec<Letter> = name
        .chars()
        .enumerate()
        .map(|(k, c)| {
            let lean = 2.75 * (k as f64 - 6.5);
            let (sin, cos) = lean.to_radians().sin_cos();
            Letter {
                c,
                foot: [bend * sin, 3.72 - bend * (1.0 - cos)],
                lean,
                height: 0.27,
                stretch: 1.0,
            }
        })
        .collect();
    lettering(
        &mut kit.fine,
        on(0.0, 0.0, 0.2),
        WEST,
        &letters,
        0.05,
        OXBLOOD,
    );
}
