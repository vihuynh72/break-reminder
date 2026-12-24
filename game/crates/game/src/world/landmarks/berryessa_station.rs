//! Berryessa Station (2020), in north San José: an elevated station over a
//! glazed ground floor, its roof five rising and falling waves carried on
//! sage green trees of steel pipe that stand on the concrete walls of the
//! trackway, the signal tower at its south end, and the raised tracks north
//! over Berryessa Road and south toward Mabury Road; and beside them a
//! garage of seven open decks with a waving ribbon of golden mesh round it.
//!
//! Sources: the outlines, the platform and the tracks are OpenStreetMap's
//! (ways 550740936, 592924171, 682397822, 689345625, 697290528, 504023585,
//! 504023586;
//! © OpenStreetMap contributors, ODbL). The roof's waves, the canopies, the
//! trackway and every height are measured in the USGS 3DEP lidar survey of
//! Santa Clara County (2020, public domain). The steel, the walls, the
//! glass and the colors are by eye from photographs on Wikimedia Commons
//! (category "Berryessa/North San José station"), for shape and color only.
//! Where the trackway's piers stand is a guess, clear of the roads.

use super::kit::{dir, inset, Finish, Kit, Room};
use super::milpitas_station::{rails, solar};
use super::office_walls::{glass, Frame, Walls, ROOF, SHADE};
use super::trim::bold;
use super::{Landmark, Replace};
use pitstop_core::geo::to_local;

pub const STATION: Landmark = Landmark {
    name: "Berryessa Station",
    at: (37.368438, -121.874686),
    replaces: &[Replace::Containing(37.368438, -121.874686)],
    bounds: [[-55.0, -1.5, -195.0], [50.0, 19.0, 132.0]],
    build: station,
};

pub const NORTH: Landmark = Landmark {
    name: "Berryessa Station, north trackway",
    at: (37.370794, -121.875469),
    // The map leaves out rails on bridges.
    replaces: &[],
    bounds: [[-58.0, -4.0, -165.0], [58.0, 10.0, 165.0]],
    build: north,
};

pub const SOUTH: Landmark = Landmark {
    name: "Berryessa Station, south trackway",
    at: (37.365662, -121.873776),
    replaces: &[],
    bounds: [[-72.0, -2.5, -220.0], [72.0, 10.0, 220.0]],
    build: south,
};

pub const GARAGE: Landmark = Landmark {
    name: "Berryessa Station, garage",
    // The middle of the garage.
    at: (37.366645, -121.873369),
    replaces: &[Replace::Containing(37.366645, -121.873369)],
    bounds: [[-62.0, -1.5, -64.0], [62.0, 32.0, 64.0]],
    build: garage,
};

/// The point `u` and `v` are measured from, u to the east-north-east, v
/// down the tracks to the south-south-east.
const HERE: (f64, f64) = (37.3683, -121.8745);
const EAST: f64 = 75.4;
const DOWN: f64 = 165.4;
const WEST: f64 = 255.4;

const CONCRETE: Finish = Finish::Paint(0xB9B6AE, 0.9, 0.0);
const SHADED: Finish = Finish::Paint(0xA29F97, 0.9, 0.0);
/// The trackway's smooth cast walls through the station.
const CAST: Finish = Finish::Panels {
    rgb: 0xB7B5AE,
    size: [5.5, 3.0],
    joint: 0.03,
    tone: 0.3,
};
const BED: Finish = Finish::Paint(0xBDB8AC, 0.95, 0.0);
/// The sage green steel and the roof's grey sheets.
const SAGE: Finish = Finish::Paint(0x87926C, 0.55, 0.1);
const SHEET: Finish = Finish::Paint(0x858C80, 0.6, 0.2);
const SILVER: Finish = Finish::Paint(0xB4B6B4, 0.4, 0.5);
const BEIGE: Finish = Finish::Panels {
    rgb: 0xCFC9BD,
    size: [6.0, 0.85],
    joint: 0.03,
    tone: 0.3,
};
const FROSTED: Finish = Finish::Paint(0xBFD0D6, 0.35, 0.1);
const RED: Finish = Finish::Paint(0xB8322B, 0.6, 0.0);
/// The round stones along the forecourt.
const STONE: Finish = Finish::Paint(0xB79B90, 0.85, 0.0);
/// The garage's concrete, the mesh hung round it and the leaves on that.
const DECKS: Finish = Finish::Paint(0xB3AFA6, 0.9, 0.0);
const MESH: Finish = Finish::Paint(0x8C7750, 0.9, 0.0);
const LEAF: Finish = Finish::Paint(0xE6E4DA, 0.6, 0.0);
const SHOPS: Finish = glass(Room::Lobby, 0x33413F, 3.7, 3.7);
const STAIR: Finish = glass(Room::Stair, 0x4A6F8E, 2.9, 3.7);
const HALL: Finish = glass(Room::Lobby, 0x34434A, 5.9, 5.9);
const CABIN: Finish = glass(Room::Office, 0x3C4A52, 3.0, 3.0);

/// The bed the rails lie on, and the top of the walls along it.
const TRACK: f64 = 7.6;
const WALL: f64 = 8.5;
/// The trackway through the station and either side of it: how far down the
/// tracks, and its west and east faces there.
const MIDDLE: [[f64; 3]; 4] = [
    [-131.0, -23.0, -2.4],
    [-100.0, -23.6, -1.4],
    [58.0, -23.6, -1.0],
    [82.0, -21.7, -1.9],
];
const NORTHWARD: [[f64; 3]; 2] = [[-452.0, -22.3, -3.8], [-131.0, -23.0, -2.4]];
const SOUTHWARD: [[f64; 3]; 2] = [[82.0, -21.7, -1.9], [517.0, -18.9, -1.9]];
/// The great roof's sides, where its five waves start, one wave's length
/// and its rise and fall: how far along it, and how high.
const SIDES: [f64; 2] = [-23.7, 0.7];
const FIRST: f64 = -42.2;
const WAVE: f64 = 10.9;
const RISE: [[f64; 2]; 5] = [
    [0.0, 15.65],
    [3.0, 16.5],
    [6.0, 17.3],
    [8.5, 17.7],
    [9.8, 17.2],
];
/// Where the steel trees stand along both walls.
const TREES: [f64; 6] = [-43.2, -32.4, -21.5, -10.6, 0.3, 9.6];

fn frame(at: (f64, f64)) -> Frame {
    let origin = to_local(HERE.0, HERE.1) - to_local(at.0, at.1);
    Frame {
        origin: origin.to_array(),
        bearing: EAST,
    }
}

/// The point `y` m up over a frame's.
fn up(f: &Frame, u: f64, y: f64, v: f64) -> [f64; 3] {
    let [x, z] = f.at(u, v);
    [x, y, z]
}

fn station(kit: &mut Kit) {
    let f = &frame(STATION.at);
    trackway(kit, f, &MIDDLE, 5.9, CAST);
    piers(kit, f, &MIDDLE, &[-124.0, -106.0, 50.0, 70.0]);
    ground_floor(kit, f);
    platform(kit, f);
    great_roof(kit, f);
    for v in TREES {
        for side in SIDES {
            tree(kit, f, side, v);
        }
    }
    signal_tower(kit, f);
    forecourt(kit, f);
}

fn north(kit: &mut Kit) {
    let f = &frame(NORTH.at);
    trackway(kit, f, &NORTHWARD, TRACK - 1.3, CONCRETE);
    // Berryessa Road runs under between these, a carriageway each side of
    // the last but one.
    let mut at: Vec<f64> = (0..9).map(|k| -146.0 - 28.5 * f64::from(k)).collect();
    at.extend([-411.0, -437.0]);
    piers(kit, f, &NORTHWARD, &at);
    // Where the tracks come down onto their bank.
    let end = f.block([-22.4, -3.7], [-452.2, -446.0]);
    kit.body.extrude(&end, 0.0, WALL, CONCRETE, BED);
    kit.solid(&end);
}

fn south(kit: &mut Kit) {
    let f = &frame(SOUTH.at);
    trackway(kit, f, &SOUTHWARD, TRACK - 1.3, CONCRETE);
    let mut at: Vec<f64> = (0..13).map(|k| 96.0 + 28.0 * f64::from(k)).collect();
    at.extend([484.0, 512.0]);
    piers(kit, f, &SOUTHWARD, &at);
}

/// The raised tracks along `line`: a bed on a pair of girders between
/// `walls` that reach down to `foot` m.
fn trackway(kit: &mut Kit, f: &Frame, line: &[[f64; 3]], foot: f64, walls: Finish) {
    let b = &mut kit.body;
    for w in line.windows(2) {
        let [a, z] = [w[0], w[1]];
        let strip = |from: [f64; 2], to: [f64; 2]| {
            f.plan(&[
                [from[0], a[0]],
                [to[0], a[0]],
                [to[1], z[0]],
                [from[1], z[0]],
            ])
        };
        let (west, east) = ([a[1], z[1]], [a[2], z[2]]);
        b.extrude(&strip(west, east), TRACK - 0.6, TRACK, SHADED, BED);
        for (face, inward) in [(west, 1.0), (east, -1.0)] {
            let from = |d: f64| face.map(|u| u + d * inward);
            b.extrude(&strip(face, from(0.3)), foot, WALL, walls, CONCRETE);
            let girder = strip(from(2.2), from(6.6));
            b.extrude(&girder, TRACK - 2.6, TRACK - 0.5, SHADED, SHADED);
        }
    }
}

/// Pairs of piers under hammerheads at `at` along a trackway.
fn piers(kit: &mut Kit, f: &Frame, line: &[[f64; 3]], at: &[f64]) {
    for &v in at {
        let k = line.iter().rposition(|l| l[0] <= v).unwrap_or(0);
        let [a, z] = [line[k], line[k + 1]];
        let t = (v - a[0]) / (z[0] - a[0]);
        for (side, inward) in [(1, 4.4), (2, -4.4)] {
            let u = a[side] + (z[side] - a[side]) * t + inward;
            let shaft = f.block([u - 1.1, u + 1.1], [v - 0.8, v + 0.8]);
            let head = f.block([u - 2.4, u + 2.4], [v - 1.0, v + 1.0]);
            let b = &mut kit.body;
            b.extrude(&shaft, 0.0, TRACK - 3.4, CONCRETE, CONCRETE);
            b.extrude(&head, TRACK - 3.5, TRACK - 2.55, CONCRETE, CONCRETE);
            kit.solid(&shaft);
        }
    }
}

/// The glazed ground floor under the tracks: glass between concrete piers
/// on the forecourt, beige walls and service doors on the market's side.
fn ground_floor(kit: &mut Kit, f: &Frame) {
    const LENGTH: [f64; 2] = [-92.0, 38.0];
    let hall = f.block([-21.8, -2.6], LENGTH);
    let b = &mut kit.body;
    b.extrude(&hall, 0.0, 6.0, HALL, ROOF);
    let west = f.block([-22.4, -21.7], LENGTH);
    b.extrude(&west, 0.0, 4.2, BEIGE, CONCRETE);
    let band = f.block([-2.7, -2.2], LENGTH);
    b.extrude(&band, 3.1, 3.9, CONCRETE, CONCRETE);
    b.extrude(&band, 0.0, 0.35, CONCRETE, CONCRETE);
    kit.solid(&f.block([-22.4, -2.2], LENGTH));
    for k in 0..=20 {
        let v = LENGTH[0] + (LENGTH[1] - LENGTH[0]) * f64::from(k) / 20.0;
        let pier = f.block([-2.8, -2.0], [v - 0.32, v + 0.32]);
        kit.fine.extrude(&pier, 0.0, 6.0, CONCRETE, CONCRETE);
        if k % 2 == 0 {
            let bar = f.block([-22.2, -21.7], [v - 0.12, v + 0.12]);
            kit.fine.extrude(&bar, 4.2, 6.0, SILVER, SILVER);
        }
    }
    for v in [-70.0, -55.0, -38.0, -15.0, 20.0] {
        let [x, z] = f.at(-22.5, v);
        kit.fine.service_door([x, 0.0, z], WEST, 2.2);
        let door = f.block([-22.48, -22.3], [v - 1.1, v + 1.1]);
        kit.fine.extrude(&door, 0.0, 2.5, SILVER, SILVER);
    }
    for v in [-82.5, -19.0, 35.0] {
        let [x, z] = f.at(-2.1, v);
        kit.fine
            .doors([x, 0.0, z], EAST, [3.0, 2.7], [SILVER, HALL]);
    }
}

/// The island platform between the tracks and the low roof along it.
fn platform(kit: &mut Kit, f: &Frame) {
    let b = &mut kit.body;
    let island = f.block([-17.9, -8.7], [-131.0, 82.0]);
    b.extrude(&island, TRACK - 0.1, 8.85, SHADED, BED);
    for (us, rise) in [([-18.7, -12.7], EAST), ([-12.7, -6.5], WEST)] {
        let half = f.block(us, [-98.0, 57.0]);
        b.slab(&half, [12.75, 13.25], rise, 0.3, SAGE);
    }
    for k in 0..15 {
        let v = -93.0 + 10.5 * f64::from(k);
        kit.fine
            .bar(up(f, -12.7, 8.8, v), up(f, -12.7, 13.0, v), 0.35, SAGE);
    }
}

/// The great roof's line: how far down the tracks, and how high.
fn waves() -> Vec<[f64; 2]> {
    let mut line = vec![[-47.2, 15.0]];
    for k in 0..5 {
        let start = FIRST + WAVE * f64::from(k);
        line.extend(RISE.map(|[along, y]| [start + along, y]));
    }
    line
}

/// How high the roof is at `v`.
fn roof_at(v: f64) -> f64 {
    let line = waves();
    let k = line.iter().rposition(|p| p[0] <= v).unwrap_or(0);
    let k = k.min(line.len() - 2);
    let [a, b] = [line[k], line[k + 1]];
    a[1] + (b[1] - a[1]) * (v - a[0]) / (b[0] - a[0])
}

/// Five waves of sheet metal between sage green pipes, trusses across
/// under them, and a glass screen hung in the south end.
fn great_roof(kit: &mut Kit, f: &Frame) {
    for w in waves().windows(2) {
        let [[v0, y0], [v1, y1]] = [w[0], w[1]];
        let sheet = f.block([SIDES[0] - 0.5, SIDES[1] + 0.5], [v0, v1]);
        if y1 >= y0 {
            kit.body.slab(&sheet, [y0, y1], DOWN, 0.22, SHEET);
        } else {
            kit.body.slab(&sheet, [y1, y0], DOWN + 180.0, 0.22, SHEET);
        }
        for u in SIDES {
            let y = 0.35;
            kit.body
                .bar(up(f, u, y0 - y, v0), up(f, u, y1 - y, v1), 0.5, SAGE);
        }
    }
    for v in TREES {
        let y = roof_at(v) - 0.6;
        let [a, b] = SIDES;
        let s = &mut kit.fine;
        s.bar(up(f, a, y, v), up(f, b, y, v), 0.35, SAGE);
        s.bar(up(f, a, 14.2, v), up(f, b, 14.2, v), 0.3, SAGE);
        for k in 0..4 {
            let [u0, u1] = [k, k + 1].map(|k| a + (b - a) * f64::from(k) / 4.0);
            let (y0, y1) = if k % 2 == 0 { (14.2, y) } else { (y, 14.2) };
            s.bar(up(f, u0, y0, v), up(f, u1, y1, v), 0.2, SAGE);
        }
    }
    let end = waves()[waves().len() - 1];
    let glass = f.block([SIDES[0] + 0.3, SIDES[1] - 0.3], [end[0] - 0.15, end[0]]);
    kit.body
        .extrude(&glass, 14.4, end[1] - 0.1, FROSTED, FROSTED);
}

/// A tree of pipes from a corbel on the trackway's wall up to the edge of
/// the great roof at `u`, fanned along the tracks and braced twice.
fn tree(kit: &mut Kit, f: &Frame, u: f64, v: f64) {
    let out = if u > -12.0 { 1.0 } else { -1.0 };
    let foot = |dv: f64| up(f, u - 0.2 * out, WALL - 0.4, v + dv * 0.18);
    let corbel = f.block([u - 0.75, u + 0.75], [v - 1.1, v + 1.1]);
    kit.body
        .extrude(&corbel, 5.9, WALL + 0.12, CONCRETE, CONCRETE);
    let last = waves()[waves().len() - 1][0];
    let head = |dv: f64| {
        let v = (v + dv).clamp(-47.0, last - 0.1);
        up(f, u, roof_at(v) - 0.4, v)
    };
    let part = |dv: f64, t: f64| {
        let [a, b] = [foot(dv), head(dv)];
        [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t)
    };
    for dv in [-3.2, 3.2] {
        kit.body.bar(foot(dv), head(dv), 0.42, SAGE);
    }
    let s = &mut kit.fine;
    for dv in [-1.1, 1.1] {
        s.bar(foot(dv), head(dv), 0.3, SAGE);
    }
    for t in [0.42, 0.72] {
        s.bar(part(-3.2, t), part(3.2, t), 0.2, SAGE);
    }
    // In toward the trusses across the roof.
    let [x, y, z] = up(f, u - 3.6 * out, 14.2, v);
    s.bar(foot(0.0), [x, y, z], 0.26, SAGE);
}

/// The signal tower at the platform's south end: silver panels, a glazed
/// cabin leaning out over the tracks, a low bowed roof.
fn signal_tower(kit: &mut Kit, f: &Frame) {
    let b = &mut kit.body;
    let tower = f.block([-15.6, -8.8], [82.0, 109.0]);
    b.extrude(&tower, TRACK, 15.0, SILVER, ROOF);
    let cabin = f.block([-16.0, -8.4], [99.0, 109.5]);
    b.extrude(&cabin, 12.6, 14.9, CABIN, SILVER);
    for (vs, y) in [([81.0, 100.0], 15.2), ([99.0, 111.0], 16.0)] {
        for (us, up) in [([-18.0, -12.2], EAST), ([-12.2, -6.4], WEST)] {
            let half = f.block(us, vs);
            b.slab(&half, [y - 0.35, y + 0.35], up, 0.3, SHEET);
        }
    }
    let neck = f.block([-15.0, -9.4], [99.5, 108.5]);
    b.extrude(&neck, 14.8, 15.9, SILVER, SILVER);
}

/// The forecourt: canopies over the ways in, the name in red, the row of
/// round stones, and the bus shelter.
fn forecourt(kit: &mut Kit, f: &Frame) {
    let b = &mut kit.body;
    for (us, vs, y) in [
        ([-2.4, 0.8], [-76.0, -49.0], 3.5),
        ([-2.4, 0.8], [9.0, 31.0], 3.5),
        ([-1.1, 5.3], [-88.5, -76.5], 4.9),
        ([-1.1, 4.0], [-48.0, 8.5], 4.9),
        ([-1.1, 5.3], [31.5, 38.5], 4.9),
        ([-29.0, -23.5], [-88.5, -76.5], 4.9),
        ([-29.0, -23.5], [31.5, 38.5], 4.9),
    ] {
        b.extrude(&f.block(us, vs), y - 0.3, y, SAGE, SHEET);
    }
    let posts: Vec<_> = [-87.0, -78.0, 33.0, 37.0]
        .iter()
        .flat_map(|&v| [-28.4, 4.7].map(|u| f.at(u, v)))
        .collect();
    b.columns(&posts, 0.35, 0.0, 4.7, SAGE);
    kit.posts(&posts, 0.18);
    let at = up(f, 4.05, 4.95, -19.0);
    bold(&mut kit.signature, at, EAST, "BERRYESSA", 1.1, RED);
    let stones: Vec<_> = (0..12)
        .map(|k| {
            let v = -88.0 + 11.0 * f64::from(k);
            f.at(9.0 + 1.5 * (v / 40.0).sin(), v)
        })
        .collect();
    let round = [
        [0.38, 0.0],
        [0.64, 0.35],
        [0.66, 0.7],
        [0.44, 1.12],
        [0.0, 1.28],
    ];
    for &p in &stones {
        kit.fine.turned(p, &round, 9, EAST, STONE);
    }
    kit.posts(&stones, 0.5);
    let shelter = f.block([13.0, 17.2], [-192.0, -100.0]);
    kit.body.slab(&shelter, [3.4, 4.0], EAST, 0.16, FROSTED);
    let posts: Vec<_> = (0..11)
        .map(|k| f.at(15.4, -190.0 + 8.8 * f64::from(k)))
        .collect();
    for &[x, z] in &posts {
        kit.fine.bar([x, -0.5, z], [x, 3.7, z], 0.25, SAGE);
    }
    kit.posts(&posts, 0.15);
}

/// The garage's axes, as the station's: u toward the avenue, v away from
/// the station.
const G: Frame = Frame {
    origin: [0.0, 0.0],
    bearing: EAST,
};

/// The garage: seven decks behind a low front of two, a stair tower on the
/// tracks' side, solar panels on the roof, and the ribbon of mesh.
fn garage(kit: &mut Kit) {
    let main = G.plan(&[
        [-34.2, -17.7],
        [23.2, -17.7],
        [23.3, 7.4],
        [38.1, 7.3],
        [42.8, 12.7],
        [42.4, 48.9],
        [37.7, 53.0],
        [-33.8, 53.6],
    ]);
    let front = G.plan(&[
        [-34.6, -58.9],
        [17.9, -59.3],
        [17.9, -53.4],
        [22.8, -53.4],
        [23.1, -17.8],
        [-34.4, -17.8],
    ]);
    let decks = Walls {
        from: 3.7,
        floors: 6,
        floor: 2.9,
        band: 0.85,
        cap: 0.8,
        bay: 8.6,
        pier: 0.9,
        recess: 1.5,
    };
    let low = Walls { floors: 1, ..decks };
    for (plan, decks, top) in [(&main, decks, 21.1), (&front, low, 6.6)] {
        let b = &mut kit.body;
        decks.build(b, plan, [DECKS, SHADE]);
        b.extrude(&inset(plan, 0.9), 0.0, 3.9, SHOPS, SHOPS);
        b.extrude(&inset(plan, 0.35), top + 0.4, top + 0.86, DECKS, BED);
        for pier in decks.piers(plan) {
            kit.fine.extrude(&pier, 0.0, 3.7, DECKS, DECKS);
        }
        rails(kit, plan, &decks);
        kit.solid(plan);
    }
    let rows = [[-25.0, 24.6, 25.8], [-3.6, 24.7, 25.8]];
    solar(kit, G, &rows, [-3.0, 41.0], 21.0);
    let b = &mut kit.body;
    let tower = G.block([-39.0, -27.0], [-18.4, -3.4]);
    b.sloped(&tower, 0.0, [29.5, 30.9], DOWN, BEIGE, ROOF);
    kit.solid(&tower);
    let b = &mut kit.body;
    let stair = G.block([-39.15, -38.0], [-14.6, -7.2]);
    b.extrude(&stair, 3.7, 27.8, STAIR, STAIR);
    let high = G.block([-36.2, -29.8], [-18.55, -17.0]);
    b.extrude(&high, 22.6, 27.6, STAIR, STAIR);
    ribbon(kit);
}

/// The mesh round the garage's south and east sides, rising and falling
/// over its upper decks, and the white leaves blown along it.
fn ribbon(kit: &mut Kit) {
    #[rustfmt::skip]
    let south = [
        [-33.8, 16.4], [-26.7, 16.4], [-14.0, 15.0], [-6.5, 13.3], [5.2, 9.7],
        [13.0, 9.0], [20.6, 10.5], [25.0, 12.4], [29.5, 12.8], [37.9, 15.0],
        [37.9, 18.7], [29.5, 16.7], [25.0, 17.6], [20.6, 20.8], [13.0, 21.5],
        [5.2, 21.3], [-1.0, 20.0], [-6.5, 18.8], [-14.0, 20.0], [-26.7, 21.5],
        [-33.8, 21.2],
    ];
    let corner = [[-3.1, 15.0], [3.1, 15.4], [3.1, 21.0], [-3.1, 18.7]];
    #[rustfmt::skip]
    let east = [
        [-18.1, 15.4], [-10.0, 15.6], [0.0, 15.2], [8.0, 15.0], [18.1, 16.2],
        [18.1, 21.6], [10.0, 21.0], [2.0, 18.6], [-9.0, 18.4], [-18.1, 21.0],
    ];
    let leaf = |[x, y]: [f64; 2]| {
        let shape = [
            [-2.7, -0.6],
            [-1.0, 0.9],
            [1.2, 1.1],
            [2.7, 0.3],
            [1.2, -0.9],
            [-0.8, -1.1],
        ];
        shape.map(|[u, v]| [x + u, y + v])
    };
    for (at, facing, mesh, leaves) in [
        (
            [0.0, 54.2],
            DOWN,
            &south[..],
            &[[18.5, 12.6], [7.5, 16.6], [-21.0, 18.4]][..],
        ),
        ([40.4, 51.5], 124.2, &corner[..], &[][..]),
        ([43.4, 30.8], EAST, &east[..], &[[5.0, 17.0]][..]),
    ] {
        let [x, z] = G.at(at[0], at[1]);
        kit.body.upright(mesh, [x, 0.0, z], facing, 0.12, MESH);
        // Pegs back to the decks.
        let along = G.at(at[0], at[1]);
        let half = mesh.iter().map(|p| p[0]).fold(0.0, f64::max) - 1.0;
        for t in [-0.7, 0.0, 0.7] {
            let right = dir(facing - 90.0) * half * t;
            let back = dir(facing) * -1.4;
            let from = [along[0] + right.x, 16.9, along[1] + right.y];
            let to = [from[0] + back.x, 16.9, from[2] + back.y];
            kit.fine.bar(from, to, 0.2, SILVER);
        }
        let out = dir(facing) * 0.12;
        for &p in leaves {
            let shape = leaf(p);
            kit.body
                .upright(&shape, [x + out.x, 0.0, z + out.y], facing, 0.1, LEAF);
        }
    }
}
