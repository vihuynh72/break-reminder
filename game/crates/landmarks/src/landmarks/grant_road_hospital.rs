//! The hospital on Grant Road in Mountain View: the main building's five
//! pale floors curving round its entrance court, the outpatient tower of
//! seven floors in blue glass behind close-set pale fins over a ribbed gray
//! base, its dark meshed garage, and the lower women's wing.
//!
//! Sources: the outlines are OpenStreetMap's (ways 344644099, 921084217,
//! 921084216 and 344644103, © OpenStreetMap contributors, ODbL); the masses
//! and heights are measured, to a quarter of a meter, in the public survey
//! from the air of 2020 (USGS 3DEP, Santa Clara County). The fronts and
//! colors are by eye from a photograph on Wikimedia Commons and the tower's
//! architects' own, for shape and color only; the sides no photograph shows
//! repeat their neighbors. The map has all of it as one block.

use super::kit::{dir, rect, stations, Finish, Kit, Room};
use super::office_walls::{Frame, Wall, Walls, SHADE};
use super::{Landmark, Replace};

const REPLACES: &[Replace] = &[Replace::Containing(37.369174, -122.079342)];

pub const MAIN: Landmark = Landmark {
    name: "Hospital on Grant Road",
    // In the east wing.
    at: (37.369174, -122.079342),
    replaces: REPLACES,
    bounds: [[-106.0, -4.0, -62.0], [48.0, 30.0, 72.0]],
    build: main_building,
};

pub const TOWER: Landmark = Landmark {
    name: "Hospital on Grant Road, the outpatient tower",
    at: (37.369066, -122.080756),
    replaces: REPLACES,
    bounds: [[-75.0, -4.0, -24.0], [46.0, 36.0, 58.0]],
    build: tower,
};

pub const WOMENS_WING: Landmark = Landmark {
    name: "Hospital on Grant Road, the women's wing",
    at: (37.369624, -122.080982),
    replaces: REPLACES,
    bounds: [[-47.0, -4.0, -72.0], [45.0, 20.0, 26.0]],
    build: womens_wing,
};

/// It stands square to the compass: u runs east, v south.
const AXES: Frame = Frame {
    origin: [0.0, 0.0],
    bearing: 90.0,
};

const PALE: Finish = Finish::Panels {
    rgb: 0xDDD3C3,
    size: [2.7, 2.1],
    joint: 0.04,
    tone: 0.2,
};
const PLANT: Finish = Finish::Slats(0xC9C6BE, 0.7, 0.1);
const SALMON: Finish = Finish::Stucco(0xCFA58A);
const FIN: Finish = Finish::Paint(0xCFC6B4, 0.6, 0.1);
/// The tower's base: upright ribs of uneven gray.
const RIBS: Finish = Finish::Panels {
    rgb: 0x9C9484,
    size: [0.45, 3.1],
    joint: 0.08,
    tone: 0.35,
};
const MESH: Finish = Finish::Slats(0x4A4641, 0.8, 0.1);
const BROWN: Finish = Finish::Paint(0x55352B, 0.8, 0.1);
const COLUMN: Finish = Finish::Paint(0xE3E0D8, 0.7, 0.0);
const ROOF: Finish = Finish::Paint(0xD9D7D0, 0.9, 0.0);
const WARDS: Finish = Finish::Glass {
    room: Room::Residence,
    tint: 0x3A5450,
    floor: 4.1,
    ground: 4.1,
};
const BLUE: Finish = Finish::Glass {
    room: Room::Office,
    tint: 0x35586B,
    floor: 4.3,
    ground: 8.0,
};
const DARK: Finish = Finish::Paint(0x26353F, 0.4, 0.1);
const LOBBY: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: 0x2C3A3D,
    floor: 4.6,
    ground: 4.6,
};

/// Five floors of wide windows between broad piers.
const FLOORS: Walls = Walls {
    from: 0.0,
    floors: 5,
    floor: 4.1,
    band: 2.0,
    cap: 0.8,
    bay: 5.4,
    pier: 1.4,
    recess: 0.45,
};

/// The main building: two wings joined round the curve of the entrance, a
/// taller plant floor on each, and lower halls round a garden behind.
fn main_building(kit: &mut Kit) {
    const TOP: f64 = 21.3;
    let b = &mut kit.body;
    let plan = AXES.plan(&MAIN_PLAN);
    FLOORS.build(b, &plan, [PALE, WARDS]);
    for (u, v) in [
        ([-84.0, -46.0], [-48.0, -28.5]),
        ([-20.0, 35.0], [-9.5, 10.0]),
        ([-30.0, 24.0], [33.0, 55.0]),
    ] {
        b.extrude(&AXES.block(u, v), TOP - 0.3, 26.8, PLANT, ROOF);
    }
    kit.solid(&plan);
    // The halls round the garden, glazed toward it, and the link west.
    let low = [
        ([-90.0, -62.0], [-19.0, 30.5], 6.7),
        ([-62.0, -25.0], [-19.0, -8.0], 6.7),
        ([-36.0, -27.0], [-8.0, 30.5], 6.7),
        ([-83.0, -27.0], [30.0, 35.0], 11.5),
        ([-90.0, -52.0], [35.0, 67.0], 6.8),
        ([-104.0, -89.0], [-52.0, -47.0], 6.5),
    ];
    for (u, v, height) in low {
        let hall = AXES.block(u, v);
        let b = &mut kit.body;
        b.extrude(&hall, 0.0, height - 1.4, LOBBY, ROOF);
        b.extrude(&hall, height - 1.45, height, PALE, ROOF);
        kit.solid(&hall);
    }

    // The entrance: round columns along the curve, a louvred brown canopy
    // over the drive and a long rusted wall before it.
    let curve = &MAIN_PLAN[4..11];
    let feet = AXES.plan(&stations(curve, 6.0));
    let feet: Vec<[f64; 2]> = feet
        .iter()
        .map(|&[x, z]| {
            let d = dir(45.0) * 0.9;
            [x + d.x, z + d.y]
        })
        .collect();
    let b = &mut kit.body;
    b.columns(&feet, 0.9, 0.0, 8.2, COLUMN);
    let canopy = [[-14.0, -42.0], [-8.0, -45.5], [8.0, -30.5], [3.5, -25.5]];
    b.extrude(&AXES.plan(&canopy), 5.0, 5.5, BROWN, BROWN);
    let posts = AXES.plan(&[[-12.0, -42.0], [-8.0, -43.6], [6.0, -30.5], [3.0, -27.5]]);
    b.columns(&posts, 0.5, 0.0, 5.05, BROWN);
    b.extrude(
        &AXES.block([8.0, 31.0], [-31.2, -30.7]),
        0.0,
        2.2,
        BROWN,
        BROWN,
    );
    kit.posts(&feet, 0.5);
    kit.posts(&posts, 0.3);
}

/// The outpatient tower: glass in two tiers behind fins, hung out over a
/// base of ribbed panels with two long windows, and the garage in dark mesh.
fn tower(kit: &mut Kit) {
    const US: [f64; 2] = [-41.5, 41.5];
    const VS: [f64; 2] = [-15.0, 15.5];
    const FOOT: f64 = 7.0;
    const WAIST: f64 = 17.8;
    const TOP: f64 = 29.1;
    let b = &mut kit.body;
    // The base: its north part taller, a window over a window in it.
    let base = AXES.block([-39.0, 41.0], [-13.0, 14.0]);
    b.extrude(&base, 0.0, FOOT + 0.05, RIBS, ROOF);
    let north = AXES.block([-39.0, 7.0], [-20.0, -13.0]);
    b.extrude(&north, 0.0, 9.8, RIBS, ROOF);
    b.extrude(
        &AXES.block([-49.0, -39.0], [-9.0, 10.0]),
        3.7,
        4.2,
        FIN,
        ROOF,
    );
    kit.solid(&base);
    kit.solid(&north);
    for wall in [
        AXES.wall([-39.0, 14.0], [-39.0, -13.0]),
        AXES.wall([7.0, -13.0], [41.0, -13.0]),
    ] {
        let half = wall.length() / 2.0;
        for (y, height) in [(0.6, 2.4), (4.6, 1.9)] {
            wall.pane(&mut kit.fine, half, y, [wall.length() - 3.0, height], LOBBY);
        }
    }
    let wall = AXES.wall([-39.0, -20.0], [7.0, -20.0]);
    wall.pane(&mut kit.fine, 30.0, 6.6, [24.0, 1.3], LOBBY);
    wall.pane(&mut kit.fine, 26.0, 0.8, [34.0, 1.8], LOBBY);

    let b = &mut kit.body;
    let glass = AXES.block([US[0] + 0.4, US[1] - 0.4], [VS[0] + 0.4, VS[1] - 0.4]);
    b.extrude(&glass, FOOT, TOP - 0.05, BLUE, ROOF);
    let round = AXES.block(US, VS);
    for (y, deep) in [(FOOT - 0.25, 0.45), (WAIST, 0.35), (TOP - 0.35, 0.55)] {
        b.extrude(&round, y, y + deep, FIN, ROOF);
    }
    b.extrude(
        &AXES.block([-30.0, 22.0], [-5.0, 14.8]),
        TOP,
        34.2,
        PLANT,
        ROOF,
    );
    let corners = |by: f64| {
        let [[w, e], [n, s]] = [US, VS].map(|[a, b]| [a + by, b - by]);
        AXES.walls(&[[w, n], [e, n], [e, s], [w, s]])
    };
    for (wall, glass) in corners(0.0).into_iter().zip(corners(0.36)) {
        fins(kit, wall, [FOOT, TOP - 0.1]);
        // The darker glass at every floor, behind them.
        glass.lines(&mut kit.fine, &[11.5, 15.7, 22.1, 26.3], 1.0, DARK);
    }

    // The lower blocks behind, and the garage.
    let b = &mut kit.body;
    let back = AXES.block([5.0, 41.0], [14.0, 36.0]);
    b.extrude(&back, 0.0, 19.4, PALE, ROOF);
    let garage = AXES.block([-70.0, 5.0], [16.0, 55.0]);
    b.extrude(&garage, 0.0, 11.5, MESH, ROOF);
    b.extrude(
        &AXES.block([-54.0, -45.0], [16.5, 22.0]),
        11.0,
        17.0,
        MESH,
        ROOF,
    );
    kit.solid(&back);
    kit.solid(&garage);
}

/// Pale fins 2.2 m apart up a wall.
fn fins(kit: &mut Kit, wall: Wall, [from, to]: [f64; 2]) {
    let count = (wall.length() / 2.2).round();
    for k in 0..count as usize {
        let along = wall.length() * (k as f64 + 0.5) / count;
        let fin = rect(wall.at(along, -0.2), [0.5, 0.42], wall.facing());
        kit.signature.extrude(&fin, from, to, FIN, FIN);
    }
}

/// The women's wing: four floors with a lower front between its ends, and
/// the parking decks behind it.
fn womens_wing(kit: &mut Kit) {
    let floors = Walls {
        floors: 3,
        floor: 4.6,
        band: 2.2,
        cap: 1.4,
        ..FLOORS
    };
    let plan = [
        [-33.0, -17.0],
        [-21.0, -17.0],
        [-21.0, -10.0],
        [22.0, -10.0],
        [22.0, -17.0],
        [32.0, -17.0],
        [32.0, 20.0],
        [22.0, 20.0],
        [22.0, 13.0],
        [-21.0, 13.0],
        [-21.0, 20.0],
        [-33.0, 20.0],
    ];
    let wing = AXES.plan(&plan);
    let b = &mut kit.body;
    floors.build(b, &wing, [SALMON, WARDS]);
    let front = AXES.block([-21.0, 22.0], [13.0, 21.0]);
    b.extrude(&front, 0.0, 5.6, LOBBY, ROOF);
    b.extrude(&front, 5.5, 7.0, SALMON, ROOF);
    for u in [[-42.5, -33.0], [32.0, 40.0]] {
        let end = AXES.block(u, [-5.0, 10.0]);
        kit.body.extrude(&end, 0.0, 15.2, SALMON, ROOF);
        kit.solid(&end);
    }
    let decks = AXES.block([-32.5, 32.5], [-67.5, -17.0]);
    let open = Walls {
        floors: 3,
        floor: 3.4,
        band: 1.3,
        cap: 1.1,
        bay: 8.0,
        pier: 0.7,
        recess: 0.5,
        ..FLOORS
    };
    let b = &mut kit.body;
    open.build(b, &decks, [PALE, SHADE]);
    for outline in [&wing, &front, &decks] {
        kit.solid(outline);
    }
}

/// The main building's plan at its five floors, clockwise from its
/// north-west corner; points 4 to 10 are the curve round the entrance.
const MAIN_PLAN: [[f64; 2]; 33] = [
    [-90.0, -54.0],
    [-45.5, -54.0],
    [-45.5, -56.0],
    [-24.4, -56.0],
    [-27.0, -48.0],
    [-26.0, -41.0],
    [-23.0, -32.5],
    [-18.0, -25.5],
    [-12.0, -21.5],
    [-4.0, -18.7],
    [4.0, -18.5],
    [28.5, -18.5],
    [28.5, -21.0],
    [36.5, -24.0],
    [40.0, -14.0],
    [42.3, -2.0],
    [43.0, 12.0],
    [39.5, 13.0],
    [39.3, 30.0],
    [41.7, 30.5],
    [39.8, 42.0],
    [39.7, 54.0],
    [42.0, 67.0],
    [-23.5, 67.0],
    [-23.5, 57.5],
    [-31.0, 57.5],
    [-30.0, 30.0],
    [-25.0, 10.0],
    [-20.0, -7.0],
    [-40.0, -19.0],
    [-93.5, -19.0],
    [-93.5, -33.0],
    [-90.0, -33.0],
];
