//! Milpitas Station (2020), at Capitol Avenue and Montague Expressway: a
//! long mint-green metal roof that rises and falls in one wave over a white
//! hall, with glazed drums standing out of it, the station's name in blue
//! over both ways in, white bus shelters, a roofed bridge of white trusses
//! to the light rail, and across the drop-off a garage of six open decks
//! with a glazed stair tower under a bowed green cap.
//!
//! Sources: the outlines are OpenStreetMap's (ways 394227414, the hall;
//! 394227415, the garage; 593355324, the bridge; 593355340, the plant
//! building; © OpenStreetMap contributors, ODbL). Heights, the roof's wave,
//! the drums, the shelters and the panels over the garage are measured in
//! the USGS 3DEP lidar survey of Santa Clara County (2020, public domain).
//! Colors, columns and windows are by eye from photographs on Wikimedia
//! Commons (category "Milpitas station"), for shape and color only.

use super::kit::{circle, dir, inset, Finish, Kit, Room, Shapes};
use super::office_walls::{glass, Frame, Walls, ROOF, SHADE};
use super::trim::{bold, curtain};
use super::{Landmark, Replace};
use bevy::math::DVec2;

pub const STATION: Landmark = Landmark {
    name: "Milpitas Station",
    // Under the roof's crest.
    at: (37.4101, -121.8911),
    replaces: &[
        Replace::Containing(37.4101, -121.8911),
        // The bus shelters, which the map draws as solid blocks.
        Replace::Containing(37.409992, -121.892159),
        Replace::Containing(37.410064, -121.891959),
        Replace::Containing(37.410195, -121.891588),
        Replace::Containing(37.410386, -121.891492),
    ],
    bounds: [[-120.0, -3.0, -90.0], [48.0, 15.5, 122.0]],
    build: station,
};

pub const GARAGE: Landmark = Landmark {
    name: "Milpitas Station, garage",
    // The middle of the garage.
    at: (37.410595, -121.890105),
    replaces: &[Replace::Containing(37.410595, -121.890105)],
    bounds: [[-56.0, -1.5, -58.0], [56.0, 31.0, 58.0]],
    build: garage,
};

/// The mint-green standing-seam roofs, and their white edges and undersides.
const MINT: Finish = Finish::Paint(0x9CCDB6, 0.5, 0.1);
const WHITE: Finish = Finish::Paint(0xDDE0E0, 0.55, 0.1);
const UNDER: Finish = Finish::Paint(0xA9AEAF, 0.7, 0.1);
/// The low roof over the north end.
const SAND: Finish = Finish::Paint(0xD8CDBB, 0.8, 0.0);
/// The hall's white metal panels and the grey course through them.
const PANELS: Finish = Finish::Panels {
    rgb: 0xDADDE0,
    size: [2.4, 1.6],
    joint: 0.03,
    tone: 0.35,
};
const COURSE: Finish = Finish::Paint(0x7E868C, 0.6, 0.2);
const LOUVRES: Finish = Finish::Slats(0xA9AFB3, 0.5, 0.4);
/// The drums' perforated metal.
const DRUM: Finish = Finish::Panels {
    rgb: 0xC3C9CA,
    size: [2.0, 3.0],
    joint: 0.12,
    tone: 0.55,
};
const LID: Finish = Finish::Paint(0x46618E, 0.35, 0.3);
const HALL: Finish = glass(Room::Lobby, 0x3A4A50, 6.0, 6.0);
const BLUE: Finish = Finish::Paint(0x1F74C8, 0.5, 0.0);
const FROSTED: Finish = Finish::Paint(0xC9DCD8, 0.3, 0.1);
const CONCRETE: Finish = Finish::Paint(0xC9C7C0, 0.85, 0.0);
/// The garage's precast decks, its rails and its solar panels.
const PRECAST: Finish = Finish::Paint(0xCDCBC4, 0.85, 0.0);
const RAIL: Finish = Finish::Paint(0xE3E5E4, 0.5, 0.2);
const SOLAR: Finish = Finish::Paint(0x6F9A95, 0.35, 0.3);
const SHOPS: Finish = glass(Room::Shop, 0x33413F, 4.4, 4.4);
const STAIR: Finish = glass(Room::Stair, 0x4F7FA8, 3.0, 4.4);

/// The hall's axes: u across it to the east-north-east, v down its length
/// to Capitol Avenue.
const A: Frame = Frame {
    origin: [0.0, 0.0],
    bearing: 67.0,
};
const EAST: f64 = 67.0;
const SOUTH: f64 = 157.0;
const WEST: f64 = 247.0;

/// The roof's wave from the north end to Capitol Avenue: how far down the
/// hall, the roof's top there, and its west and east edges.
const WAVE: [[f64; 4]; 15] = [
    [-60.0, 5.1, -10.2, 24.8],
    [-50.0, 5.4, -10.2, 25.6],
    [-42.0, 5.9, -10.3, 26.2],
    [-34.0, 6.65, -11.0, 27.2],
    [-26.0, 7.9, -11.8, 28.3],
    [-18.0, 9.5, -12.9, 29.6],
    [-10.0, 10.9, -14.2, 31.0],
    [-2.0, 11.9, -15.6, 32.2],
    [6.0, 12.4, -16.6, 33.0],
    [14.0, 12.5, -17.0, 33.0],
    [22.0, 12.15, -16.6, 32.6],
    [30.0, 11.35, -15.2, 31.6],
    [38.0, 10.1, -13.0, 30.0],
    [46.0, 8.3, -9.8, 27.6],
    [56.0, 5.6, -5.6, 24.6],
];
/// The sand roof over the north end.
const NORTH: [[f64; 4]; 5] = [
    [-80.0, 8.2, -5.2, 19.4],
    [-72.0, 7.0, -5.2, 19.4],
    [-64.0, 6.25, -5.2, 19.6],
    [-54.0, 6.25, -5.6, 20.0],
    [-44.0, 7.1, -6.0, 20.4],
];
/// The drums on the roof: their middles, radius and how far they stand up.
const DRUMS: [([f64; 2], f64, f64); 3] = [
    ([8.0, -16.5], 6.4, 2.2),
    ([8.5, 11.5], 10.8, 1.3),
    ([8.5, 37.5], 6.2, 2.2),
];
/// The way in runs right through the hall between these, under a lintel.
const WAY: [f64; 2] = [7.5, 20.5];
const DOOR: f64 = 4.9;
const SHELL: f64 = 7.0;
/// The white walls' faces either side of it.
const EAST_FACE: f64 = 29.6;
const WEST_FACE: f64 = -13.6;

/// The wave at `v`: its height and its edges.
fn wave(v: f64) -> [f64; 3] {
    let k = WAVE.iter().rposition(|s| s[0] <= v).unwrap_or(0);
    let (a, b) = (WAVE[k], WAVE[(k + 1).min(WAVE.len() - 1)]);
    let t = (v - a[0]) / (b[0] - a[0]).max(1e-9);
    [1, 2, 3].map(|i| a[i] + (b[i] - a[i]) * t.min(1.0))
}

/// A plane roof `thick` m thick over the corners of `plan`, each [x, z],
/// whose top is `top` there: `top` rises evenly.
fn plane(s: &mut Shapes, plan: &[[f64; 2]], top: impl Fn(DVec2) -> f64, thick: f64, of: Finish) {
    let o = DVec2::from(plan[0]);
    let up = DVec2::new(top(o + DVec2::X) - top(o), top(o + DVec2::Y) - top(o));
    let heights = plan.iter().map(|&p| top(p.into()));
    let (low, high) = heights.fold((f64::MAX, f64::MIN), |(l, h), y| (l.min(y), h.max(y)));
    let bearing = up.x.atan2(-up.y).to_degrees();
    s.slab(plan, [low, high], bearing, thick, of);
}

fn station(kit: &mut Kit) {
    roofs(kit);
    walls(kit);
    ways_in(kit);
    shelters(kit);
    bridge(kit);
}

/// The strip of a roof between two of its stations, `by` m in from its
/// edges, and which way it climbs from what to what.
fn strip([a, b]: [[f64; 4]; 2], by: f64) -> (Vec<[f64; 2]>, [f64; 2], f64) {
    let plan = A.plan(&[
        [a[2] + by, a[0]],
        [a[3] - by, a[0]],
        [b[3] - by, b[0]],
        [b[2] + by, b[0]],
    ]);
    if b[1] >= a[1] {
        (plan, [a[1], b[1]], SOUTH)
    } else {
        (plan, [b[1], a[1]], SOUTH + 180.0)
    }
}

fn roofs(kit: &mut Kit) {
    let b = &mut kit.body;
    for (line, skin) in [(&WAVE[..], MINT), (&NORTH[..], SAND)] {
        for w in line.windows(2) {
            let (plan, tops, up) = strip([w[0], w[1]], 0.0);
            b.slab(&plan, tops.map(|y| y - 0.08), up, 0.5, WHITE);
            let (plan, tops, up) = strip([w[0], w[1]], 0.25);
            b.slab(&plan, tops, up, 0.2, skin);
            // The ribbed deck seen from under it, darker than its edge.
            let (plan, tops, up) = strip([w[0], w[1]], 0.7);
            b.slab(&plan, tops.map(|y| y - 0.5), up, 0.14, UNDER);
        }
    }
    for (middle, radius, rise) in DRUMS {
        let ends = [middle[1] - radius, middle[1] + radius].map(|v| wave(v)[0]);
        let (low, high, up) = if ends[1] >= ends[0] {
            (ends[0], ends[1], SOUTH)
        } else {
            (ends[1], ends[0], SOUTH + 180.0)
        };
        let at = A.at(middle[0], middle[1]);
        let tops = [low + rise, high + rise];
        b.sloped(&circle(at, radius, 20), low - 0.3, tops, up, DRUM, WHITE);
        let lid = tops.map(|y| y + 0.12);
        b.slab(&circle(at, radius * 0.86, 20), lid, up, 0.3, LID);
    }
    // Beams under the roof, and the struts up to its edges from round
    // columns standing on the white walls.
    let f = &mut kit.fine;
    let up = |u: f64, y: f64, v: f64| {
        let [x, z] = A.at(u, v);
        [x, y, z]
    };
    for v in [-14.0, -5.0, 4.0, 9.5, 18.5, 27.5, 36.0] {
        let [y, west, east] = wave(v);
        let under = y - 0.75;
        f.bar(
            up(west + 0.3, under, v),
            up(east - 0.3, under, v),
            0.35,
            WHITE,
        );
        for (edge, foot, sign) in [(east, shell(v)[1], 1.0), (west, shell(v)[0], -1.0)] {
            let u = foot - 0.5 * sign;
            f.columns(&[A.at(u, v)], 0.55, SHELL - 0.1, under, WHITE);
            let fork = up(u, under - 2.2, v);
            for dv in [-2.6, 2.6] {
                let [y, ..] = wave(v + dv);
                f.bar(fork, up(edge - 0.6 * sign, y - 0.6, v + dv), 0.16, WHITE);
            }
        }
    }
}

/// The faces of the white walls at `v`, west and east.
fn shell(v: f64) -> [f64; 2] {
    let t = |a: f64, b: f64, c: f64, d: f64| b + (d - b) * ((v - a) / (c - a)).clamp(0.0, 1.0);
    if v < WAY[0] {
        [
            t(-22.0, -9.4, 4.0, WEST_FACE),
            t(-22.0, 25.2, 4.0, EAST_FACE),
        ]
    } else {
        [
            t(WAY[1], WEST_FACE, 41.0, -9.2),
            t(WAY[1], EAST_FACE, 41.0, 25.0),
        ]
    }
}

fn walls(kit: &mut Kit) {
    // Glass from the ground to the roof, set back behind everything.
    for w in WAVE
        .windows(2)
        .filter(|w| w[0][0] > -45.0 && w[1][0] < 50.0)
    {
        let (plan, tops, up) = strip([w[0], w[1]], 6.5);
        let tops = tops.map(|y| y - 0.45);
        kit.body.sloped(&plan, 0.0, tops, up, HALL, WHITE);
    }
    let south = A.plan(&[[-4.6, 46.0], [22.4, 46.0], [21.6, 52.5], [-3.8, 52.5]]);
    kit.body
        .sloped(&south, 0.0, [6.1, 7.8], SOUTH + 180.0, HALL, WHITE);
    let ends = [A.at(-3.8, 52.5), A.at(21.6, 52.5)];
    let grid = [3.2, 1.6, 0.14];
    curtain(&mut kit.fine, ends, SOUTH, [0.4, 5.7, 5.7], grid, WHITE);
    // The white walls, in two halves the way in runs between.
    let half = |vs: [f64; 4]| {
        let mut p: Vec<[f64; 2]> = vs.iter().map(|&v| [shell(v)[1], v]).collect();
        p.extend(vs.iter().rev().map(|&v| [shell(v)[0], v]));
        A.plan(&p)
    };
    let halves = [
        half([-22.0, -9.0, 4.0, WAY[0]]),
        half([WAY[1], 28.0, 35.0, 41.0]),
    ];
    let north = A.plan(&[
        [-8.0, -59.0],
        [22.6, -59.0],
        [24.0, -42.0],
        [25.2, -22.0],
        [-9.4, -22.0],
        [-8.0, -42.0],
    ]);
    let end = A.block([-3.2, 17.4], [-78.0, -44.0]);
    let b = &mut kit.body;
    b.extrude(&halves[0], 0.0, SHELL, PANELS, ROOF);
    b.extrude(&halves[1], 0.0, SHELL, PANELS, ROOF);
    b.extrude(&north, 0.0, 4.75, PANELS, ROOF);
    b.extrude(&end, 0.0, 5.8, PANELS, ROOF);
    // Up to the roof where it climbs at the north end, glazed to the road.
    let head = A.block([-3.0, 17.2], [-77.8, -70.0]);
    b.sloped(&head, 5.8, [6.35, 7.4], SOUTH + 180.0, LOUVRES, WHITE);
    let ground = A.block([-2.0, 16.2], [-78.15, -77.8]);
    b.extrude(&ground, 0.5, 5.0, HALL, HALL);
    // Louvres over dark glass between the white walls and the north end.
    for (u, facing) in [(24.75, EAST), (-9.0, WEST)] {
        let [x, z] = A.at(u, -29.0);
        let shape = |y0: f64, y1: f64| [[-6.0, y0], [6.0, y0], [6.0, y1], [-6.0, y1]];
        b.upright(&shape(0.6, 3.0), [x, 0.0, z], facing, 1.4, HALL);
        b.upright(&shape(3.0, 4.6), [x, 0.0, z], facing, 1.4, LOUVRES);
    }
    for half in &halves {
        b.extrude(&inset(half, -0.05), DOOR, DOOR + 0.35, COURSE, COURSE);
    }
    // The stairs and lift up to the bridge, at the south-west corner.
    let low = A.block([-19.0, -10.5], [21.5, 34.0]);
    let tall = A.block([-17.6, -8.6], [33.0, 41.0]);
    b.extrude(&low, 0.0, 7.6, PANELS, ROOF);
    b.extrude(&tall, 0.0, 9.0, PANELS, ROOF);
    for v in [25.0, 30.0] {
        let slot = A.block([-19.12, -18.9], [v - 0.6, v + 0.6]);
        b.extrude(&slot, 3.6, 6.2, HALL, HALL);
    }
    for outline in [&halves[0], &halves[1], &north, &end, &south, &low, &tall] {
        kit.solid(outline);
    }
    // The plant building under the bridge.
    let plant = A.plan(&[
        [-36.4, 41.8],
        [-50.7, 50.1],
        [-70.8, 58.4],
        [-65.9, 67.1],
        [-43.6, 56.7],
        [-36.7, 66.6],
        [-26.0, 61.2],
    ]);
    kit.body.extrude(&plant, 0.0, 3.8, PANELS, SAND);
    kit.solid(&plant);
}

/// The two ways in, one through from the other, under the name.
fn ways_in(kit: &mut Kit) {
    let [v0, v1] = WAY;
    let middle = (v0 + v1) / 2.0;
    let b = &mut kit.body;
    let lintel = A.block([WEST_FACE, EAST_FACE], [v0 - 0.02, v1 + 0.02]);
    b.extrude(&lintel, DOOR, SHELL, WHITE, ROOF);
    let inside = A.block([WEST_FACE + 5.0, EAST_FACE - 5.0], WAY);
    b.extrude(&inside, 0.0, DOOR, HALL, HALL);
    kit.solid(&inside);
    let columns: Vec<_> = [EAST_FACE - 0.9, WEST_FACE + 0.9]
        .iter()
        .flat_map(|&u| [10.3, 17.7].map(|v| A.at(u, v)))
        .collect();
    kit.body.columns(&columns, 0.9, 0.0, DOOR, WHITE);
    kit.posts(&columns, 0.45);
    for (u, facing) in [(EAST_FACE - 5.0, EAST), (WEST_FACE + 5.0, WEST)] {
        let out = if facing == EAST { 0.1 } else { -0.1 };
        for v in [11.6, 16.4] {
            let [x, z] = A.at(u + out, v);
            kit.fine
                .doors([x, 0.0, z], facing, [2.6, 2.8], [COURSE, HALL]);
        }
    }
    let [x, z] = A.at(EAST_FACE + 0.08, middle);
    let s = &mut kit.signature;
    bold(s, [x, DOOR + 0.45, z], EAST, "MILPITAS", 1.15, BLUE);
    // On the west the name stands on a glass canopy.
    let canopy = [-20.2, WEST_FACE - 0.1];
    let edge = A.at(canopy[0] + 0.1, middle);
    bold(s, [edge[0], 5.75, edge[1]], WEST, "MILPITAS", 1.25, BLUE);
    let glazing = A.block(canopy, [2.5, 20.8]);
    let b = &mut kit.body;
    b.extrude(&glazing, 5.4, 5.5, FROSTED, FROSTED);
    for u in [canopy[0] + 0.15, canopy[1] - 0.2] {
        let beam = A.block([u - 0.15, u + 0.15], [2.4, 20.9]);
        b.extrude(&beam, 5.3, 5.7, WHITE, WHITE);
    }
    for k in 0..7 {
        let v = 2.65 + 3.0 * f64::from(k);
        let rib = A.block(canopy, [v - 0.08, v + 0.08]);
        kit.fine.extrude(&rib, 5.2, 5.6, WHITE, WHITE);
    }
}

/// Bus shelters: a curved white roof on one row of round columns.
fn shelters(kit: &mut Kit) {
    for (u, vs, top) in [
        (-90.9, [-70.0, 18.8], 3.9),
        (-71.5, [-70.3, 18.3], 3.8),
        (-35.6, [-71.0, 17.9], 3.6),
        (-19.5, [-71.1, -14.6], 3.5),
    ] {
        for (side, drop) in [([0.0, 2.1], -0.12), ([-2.1, 0.0], 0.35)] {
            let plan = A.block([u + side[0], u + side[1]], vs);
            let base = DVec2::from(A.at(u, 0.0));
            let slope = |p: DVec2| top + drop * (p - base).dot(dir(EAST));
            plane(&mut kit.body, &plan, slope, 0.14, WHITE);
        }
        let count = ((vs[1] - vs[0]) / 9.0).round();
        let columns: Vec<_> = (0..=count as usize)
            .map(|k| vs[0] + 1.5 + (vs[1] - vs[0] - 3.0) * k as f64 / count)
            .map(|v| A.at(u, v))
            .collect();
        kit.fine.columns(&columns, 0.5, 0.0, top - 0.1, WHITE);
        kit.posts(&columns, 0.25);
    }
}

/// The bridge to the light rail: white trusses under a green roof, falling
/// a little on its way, on round piers, to a lift and stairs.
fn bridge(kit: &mut Kit) {
    const LENGTH: f64 = 76.0;
    let line = Frame {
        origin: [-0.7, 40.2],
        bearing: 207.5,
    };
    let up = |u: f64, y: f64, v: f64| {
        let [x, z] = line.at(u, v);
        [x, y - 1.1 * u / LENGTH, z]
    };
    let from = DVec2::from(line.origin);
    let along = |p: DVec2| (p - from).dot(dir(line.bearing));
    let across = |p: DVec2| (p - from).dot(dir(line.bearing + 90.0));
    let b = &mut kit.body;
    for side in [1.0, -1.0] {
        let plan = line.block([0.0, LENGTH], [0.0, 3.3 * side]);
        let roof = |p: DVec2| 10.4 - 1.1 * along(p) / LENGTH - 0.27 * side * across(p);
        plane(b, &plan, roof, 0.22, MINT);
    }
    let floor = line.block([-3.0, LENGTH], [-2.6, 2.6]);
    plane(b, &floor, |p| 5.6 - 1.1 * along(p) / LENGTH, 0.55, WHITE);
    for v in [-2.6, 2.6] {
        for y in [5.5, 6.7, 9.3] {
            b.bar(up(0.0, y, v), up(LENGTH, y, v), 0.26, WHITE);
        }
        for k in 0..=12 {
            let u = LENGTH * f64::from(k) / 12.0;
            let f = &mut kit.fine;
            f.bar(up(u, 5.5, v), up(u, 9.3, v), 0.2, WHITE);
            if k < 12 {
                let to = u + LENGTH / 12.0;
                let ends = if k % 2 == 0 { [6.7, 9.3] } else { [9.3, 6.7] };
                f.bar(up(u, ends[0], v), up(to, ends[1], v), 0.16, WHITE);
            }
        }
    }
    let piers = [20.0, 48.0].map(|u| line.at(u, 0.0));
    kit.body.columns(&piers, 1.3, 0.0, 4.6, CONCRETE);
    kit.posts(&piers, 0.65);
    let lift = line.block([LENGTH - 0.1, LENGTH + 5.5], [-3.0, 3.0]);
    kit.body.extrude(&lift, 0.0, 9.6, PANELS, ROOF);
    kit.body.extrude(&inset(&lift, -0.06), 5.6, 8.4, HALL, HALL);
    kit.body.extrude(&inset(&lift, -0.5), 9.6, 9.9, MINT, MINT);
    kit.solid(&lift);
}

/// The garage's axes: u toward its east side, v toward the south.
const G: Frame = Frame {
    origin: [0.0, 0.0],
    bearing: 66.4,
};

/// The garage: six decks behind precast bands and white rails, shops along
/// its foot under a thin green canopy, solar panels over the roof and a
/// glazed stair tower on the station's side.
fn garage(kit: &mut Kit) {
    let plan = G.plan(&[
        [-37.9, -40.3],
        [-33.3, -40.3],
        [-33.3, -44.2],
        [32.3, -44.2],
        [32.3, -40.4],
        [38.7, -40.4],
        [38.7, 35.6],
        [32.3, 35.6],
        [32.3, 40.7],
        [-11.1, 40.7],
        [-11.1, 45.0],
        [-30.2, 45.0],
        [-30.2, 36.5],
        [-40.5, 36.5],
        [-40.5, -3.3],
        [-37.9, -3.3],
    ]);
    let decks = Walls {
        from: 4.3,
        floors: 5,
        floor: 2.95,
        band: 1.15,
        cap: 0.95,
        bay: 9.0,
        pier: 0.9,
        recess: 1.6,
    };
    let b = &mut kit.body;
    decks.build(b, &plan, [PRECAST, SHADE]);
    b.extrude(&inset(&plan, 1.2), 0.0, 4.5, SHOPS, SHOPS);
    b.extrude(&inset(&plan, 0.35), 19.6, 20.05, PRECAST, CONCRETE);
    let foot = Walls {
        pier: 1.1,
        recess: 0.9,
        ..decks
    };
    for pier in foot.piers(&plan) {
        kit.fine.extrude(&pier, 0.0, 4.3, PRECAST, PRECAST);
    }
    kit.solid(&plan);
    rails(kit, &plan, &decks);
    let b = &mut kit.body;
    for (u, v) in [
        ([-43.0, -40.4], [-3.0, 36.5]),
        ([-30.0, -11.0], [44.9, 47.4]),
        ([-11.0, 32.3], [40.6, 43.2]),
    ] {
        b.extrude(&G.block(u, v), 3.7, 3.95, MINT, MINT);
    }
    let rows = [[-26.0, 23.0, 24.0], [-8.0, 23.4, 24.5], [10.0, 23.2, 24.4]];
    solar(kit, G, &rows, [-28.0, 24.0], 19.3);
    stair_tower(kit);
}

/// A white rail across every opening of a garage's `decks` round `plan`.
pub(super) fn rails(kit: &mut Kit, plan: &[[f64; 2]], decks: &Walls) {
    for (a, b) in plan.iter().zip(plan.iter().cycle().skip(1)) {
        let (a, b) = (DVec2::from(*a), DVec2::from(*b));
        if a.distance(b) < 8.0 {
            continue;
        }
        let out = (b - a).normalize().perp() * 0.3;
        for k in 0..decks.floors {
            let y = decks.from + decks.floor * f64::from(k) + decks.band + 0.35;
            let [p, q] = [a + out, b + out];
            kit.fine.bar([p.x, y, p.y], [q.x, y, q.y], 0.14, RAIL);
        }
    }
}

/// Solar panels over a garage's roof: rows 17.6 m wide over `v`, each
/// where its west edge is, how high that is and how high the east one, on
/// steel posts that stand on the `roof`.
pub(super) fn solar(kit: &mut Kit, axes: Frame, rows: &[[f64; 3]], v: [f64; 2], roof: f64) {
    let b = &mut kit.body;
    for &[u, low, high] in rows {
        let row = axes.block([u, u + 17.6], v);
        b.slab(&row, [low, high], axes.bearing, 0.3, SOLAR);
        let feet: Vec<_> = [0.12, 0.5, 0.88]
            .iter()
            .map(|t| v[0] + (v[1] - v[0]) * t)
            .flat_map(|v| [u + 4.0, u + 13.6].map(|u| axes.at(u, v)))
            .collect();
        b.columns(&feet, 0.45, roof, low + 0.1, PRECAST);
    }
}

fn stair_tower(kit: &mut Kit) {
    let (u, v) = ([-41.6, -29.6], [-5.6, 8.4]);
    let tower = G.block(u, v);
    let b = &mut kit.body;
    b.extrude(&tower, 0.0, 28.3, PRECAST, ROOF);
    let (north, south) = ([v[0], v[0] + 2.2], [v[1] - 2.2, v[1]]);
    // Glass on three sides between white corners, in a grid of white bars.
    let bay = G.block([u[0] - 0.15, u[0] + 2.0], [north[1], south[0]]);
    b.extrude(&bay, 4.4, 27.6, STAIR, STAIR);
    for (y, facing) in [
        (v[0] - 0.12, G.bearing - 90.0),
        (v[1] + 0.12, G.bearing + 90.0),
    ] {
        let [x, z] = G.at(-35.6, y);
        let pane = [[-3.4, 20.6], [3.4, 20.6], [3.4, 27.6], [-3.4, 27.6]];
        b.upright(&pane, [x, 0.0, z], facing, 0.3, STAIR);
        let ends = [G.at(-39.0, y), G.at(-32.2, y)].map(DVec2::from);
        let out = dir(facing) * 0.16;
        let ends = ends.map(|p| (p + out).to_array());
        curtain(
            &mut kit.fine,
            ends,
            facing,
            [20.6, 27.6, 27.6],
            [1.7, 1.5, 0.16],
            RAIL,
        );
    }
    let ends = [G.at(u[0] - 0.16, north[1]), G.at(u[0] - 0.16, south[0])];
    curtain(
        &mut kit.signature,
        ends,
        G.bearing + 180.0,
        [4.4, 27.6, 27.6],
        [1.9, 1.5, 0.2],
        RAIL,
    );
    // The bowed cap.
    let bow = [
        [-7.6, 28.2],
        [-3.8, 29.15],
        [0.0, 29.5],
        [3.8, 29.15],
        [7.6, 28.2],
    ];
    let middle = (v[0] + v[1]) / 2.0;
    for w in bow.windows(2) {
        let piece = G.block(
            [u[0] - 0.8, u[1] + 0.8],
            [middle + w[0][0], middle + w[1][0]],
        );
        let (tops, up) = if w[1][1] > w[0][1] {
            ([w[0][1], w[1][1]], G.bearing + 90.0)
        } else {
            ([w[1][1], w[0][1]], G.bearing - 90.0)
        };
        kit.body.slab(&piece, tops, up, 0.45, MINT);
    }
}
