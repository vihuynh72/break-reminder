//! The Great Mall in Milpitas (1994), in the shell of the car factory of
//! 1955: a quarter of a square kilometer of low pale walls round a white
//! slab of a tower with the name on it, the old water tank's, seen from
//! the freeways; ways in through tall framed screens of white hexagons; and
//! rows of fan palms and a tall blue sign down its drives. With it stand the cinema and the
//! parking deck on its north side.
//!
//! Sources: the outlines and the ways in are OpenStreetMap's (ways
//! 158925764, 158925759 and 117914878; © OpenStreetMap contributors, ODbL),
//! squared to the walls. The roofs, the tower, the screens' size and every
//! palm's place and height are measured in the USGS 3DEP lidar survey of
//! Santa Clara County (2020, public domain). The screens, walls and
//! lettering are by eye from photographs on Wikimedia Commons (categories
//! "Great Mall of the Bay Area" and "Milpitas station"), for shape and color
//! only. The map has none of these buildings: they stand too far from a
//! street for it to keep them.

use super::kit::{Finish, Kit, Room};
use super::office_walls::{glass, Frame, ROOF};
use super::trim::bands;
use super::Landmark;

pub const GREAT_MALL: Landmark = Landmark {
    name: "Great Mall",
    at: (37.4152, -121.8986),
    replaces: &[],
    bounds: [[-118.0, -4.0, -372.0], [350.0, 39.0, 270.0]],
    build: mall,
};

pub const CINEMA: Landmark = Landmark {
    name: "Great Mall, cinema and parking deck",
    at: (37.4152, -121.8986),
    replaces: &[],
    bounds: [[-116.0, -4.0, -385.0], [304.0, 16.0, -168.0]],
    build: cinema,
};

/// The palms in three groups, for small parts show by how far the middle of
/// their landmark is.
pub const DRIVE_PALMS: Landmark = Landmark {
    name: "Great Mall, the drive's palms",
    at: (37.4152, -121.8986),
    replaces: &[],
    bounds: [[-10.0, -4.0, 215.0], [40.0, 21.0, 275.0]],
    build: |kit| palms(kit, &DRIVE),
};

pub const CORNER_PALMS: Landmark = Landmark {
    name: "Great Mall, the corner's palms",
    at: (37.4152, -121.8986),
    replaces: &[],
    bounds: [[100.0, -4.0, 180.0], [165.0, 23.0, 218.0]],
    build: |kit| palms(kit, &CORNER),
};

pub const WEST_PALMS: Landmark = Landmark {
    name: "Great Mall, the west side's palms",
    at: (37.4152, -121.8986),
    replaces: &[],
    bounds: [[-85.0, -4.0, -80.0], [-35.0, 22.0, 30.0]],
    build: |kit| palms(kit, &WEST_SIDE),
};

/// The walls' axes: u to the east-north-east, v to the south-south-east.
const A: Frame = Frame {
    origin: [0.0, 0.0],
    bearing: 67.0,
};
const EAST: f64 = 67.0;
const SOUTH: f64 = 157.0;
const WEST: f64 = 247.0;
const NORTH: f64 = 337.0;

const WALLS: Finish = Finish::Panels {
    rgb: 0xC6C2B8,
    size: [7.5, 3.4],
    joint: 0.05,
    tone: 0.3,
};
/// The ribbed metal along the walls' tops.
const RIBBED: Finish = Finish::Slats(0x8B9092, 0.6, 0.2);
const PALE: Finish = Finish::Paint(0xD8D7D1, 0.8, 0.0);
const FLAT: Finish = Finish::Deck(0);
/// The screens' frames, their field and the hexagons on it.
const WHITE: Finish = Finish::Paint(0xECECE9, 0.6, 0.0);
const FIELD: Finish = Finish::Paint(0xD2D1CC, 0.8, 0.0);
const HEXAGONS: [Finish; 4] = [
    Finish::Paint(0xF4F4F1, 0.7, 0.0),
    Finish::Paint(0xACABA5, 0.8, 0.0),
    Finish::Paint(0x86857F, 0.8, 0.0),
    Finish::Paint(0xC7C6C0, 0.8, 0.0),
];
const PIER: Finish = Finish::Stucco(0xB9B9B5);
const ORANGE: Finish = Finish::Paint(0xD8683A, 0.6, 0.0);
const INK: Finish = Finish::Paint(0x33383A, 0.6, 0.0);
const NAVY: Finish = Finish::Paint(0x26365C, 0.6, 0.1);
const RED: Finish = Finish::Paint(0xA3343A, 0.6, 0.0);
const DOORS: Finish = glass(Room::Lobby, 0x3A4448, 5.6, 5.6);
const DARK: Finish = Finish::Paint(0x3B3E40, 0.6, 0.2);
/// The palms' trunks and fans.
const TRUNK: Finish = Finish::Paint(0x7D6C58, 0.95, 0.0);
const FAN: Finish = Finish::Paint(0x5C6B3C, 0.9, 0.0);

/// The mall's walls as blocks that meet: their outlines and heights.
#[rustfmt::skip]
const BLOCKS: [(&[[f64; 2]], f64); 7] = [
    // The factory's own floor, cut off at the corner to the parkway.
    (&[
        [-1.0, -243.5], [99.0, -243.7], [98.6, -271.4], [146.9, -271.7], [146.0, -313.8],
        [196.4, -314.4], [209.0, -303.3], [209.7, -218.0], [212.9, 17.8], [213.6, 72.0],
        [214.0, 305.9], [170.1, 306.3], [170.0, 292.6], [109.3, 292.8], [108.7, 266.3],
        [100.3, 266.4], [15.7, 184.5], [15.3, 157.5], [-1.0, 157.5],
    ], 7.6),
    (&[[-17.7, -232.0], [-10.8, -243.6], [-0.9, -243.5], [-0.9, 157.4], [-17.5, 157.4]], 6.1),
    (&[[-54.5, -6.5], [-17.6, -6.8], [-17.6, 72.5], [-53.9, 72.5]], 6.2),
    (&[[209.8, -217.7], [237.5, -218.1], [240.4, 17.4], [213.0, 17.7]], 9.2),
    (&[[213.7, 71.5], [293.2, 70.6], [294.7, 181.9], [213.9, 182.4]], 8.6),
    (&[[214.0, 182.5], [242.9, 182.6], [245.4, 305.6], [214.1, 305.8]], 9.7),
    (&[[109.4, 292.9], [156.0, 292.7], [156.7, 334.9], [109.7, 335.3]], 8.1),
];
/// The rows of high windows and the plant rooms on the roof: what they
/// cover, and their tops.
const RAISED: [([f64; 2], [f64; 2], f64); 15] = [
    ([108.0, 128.0], [-256.0, -168.0], 10.5),
    ([100.0, 130.0], [-271.0, -255.0], 10.6),
    ([105.0, 128.0], [-169.0, -147.0], 10.6),
    ([124.0, 201.0], [49.0, 58.0], 10.7),
    ([110.0, 125.0], [42.0, 72.0], 10.6),
    ([200.0, 213.0], [42.0, 71.0], 10.6),
    ([-17.0, 13.0], [-145.0, -125.0], 11.1),
    ([42.0, 60.0], [-148.0, -133.0], 12.2),
    ([148.0, 166.0], [-148.0, -133.0], 12.2),
    ([44.0, 60.0], [-24.0, -10.0], 12.2),
    ([150.0, 168.0], [-24.0, -9.0], 12.2),
    ([44.0, 60.0], [98.0, 114.0], 12.4),
    ([150.0, 168.0], [98.0, 115.0], 12.4),
    ([153.0, 172.0], [221.0, 239.0], 12.4),
    ([237.0, 240.7], [-55.0, -38.0], 11.6),
];
/// The four framed ways in: the middle of each screen's face and the way
/// it looks.
const SCREENS: [([f64; 2], f64); 4] = [
    ([-21.8, -94.9], WEST),
    ([53.0, 227.2], 201.1),
    ([249.5, 214.8], EAST),
    ([243.9, -183.8], EAST),
];

fn mall(kit: &mut Kit) {
    for (corners, top) in BLOCKS {
        let outline = A.plan(corners);
        kit.body.extrude(&outline, 0.0, top, WALLS, FLAT);
        let band = [top - 1.3, top + 0.12];
        bands(&mut kit.body, &outline, band, 0.24, -0.12, RIBBED);
        kit.solid(&outline);
    }
    for (u, v, top) in RAISED {
        kit.body.extrude(&A.block(u, v), 5.8, top, PALE, FLAT);
    }
    for (face, facing) in SCREENS {
        screen(kit, A.at(face[0], face[1]), facing);
    }
    tower(kit);
    pole_sign(kit);
}

/// The tower: a white slab over the roof, a little stouter at its foot,
/// with the name high on both broad sides.
fn tower(kit: &mut Kit) {
    let foot = A.block([186.4, 203.1], [-162.6, -153.7]);
    let slab = A.block([186.7, 202.8], [-162.3, -154.0]);
    kit.body.extrude(&foot, 7.0, 14.3, WHITE, WHITE);
    kit.body.extrude(&slab, 14.3, 36.9, WHITE, FLAT);
    for (v, facing) in [(-153.92, SOUTH), (-162.38, NORTH)] {
        let [x, z] = A.at(194.75, v);
        name(kit, [x, 32.4, z], facing, 1.7, INK);
    }
}

/// The mall's name, its letters `height` m tall.
fn name(kit: &mut Kit, at: [f64; 3], facing: f64, height: f64, ink: Finish) {
    kit.signature
        .weighted_letters(at, facing, "GREAT MALL", height, 0.17, ink);
}

/// The blue sign on two dark posts by the west drive, with a red band.
fn pole_sign(kit: &mut Kit) {
    const TURN: f64 = 68.0;
    let f = Frame {
        origin: [-109.0, 66.2],
        bearing: TURN,
    };
    let posts = [-1.5, 1.5].map(|u| f.block([u - 0.55, u + 0.55], [-0.4, 0.4]));
    for post in &posts {
        kit.body.extrude(post, 0.0, 16.0, NAVY, NAVY);
        kit.solid(post);
    }
    let panel = f.block([-5.3, 5.3], [-0.7, 0.7]);
    kit.body.extrude(&panel, 15.6, 21.9, NAVY, NAVY);
    let band = f.block([-5.2, 5.2], [-0.76, 0.76]);
    kit.body.extrude(&band, 17.6, 18.9, RED, RED);
    for (v, facing) in [(0.74, TURN + 90.0), (-0.74, TURN - 90.0)] {
        let [x, z] = f.at(0.0, v);
        name(kit, [x, 19.7, z], facing, 1.2, WHITE);
    }
}

/// A way in: glass doors at the back of a porch under a white framed
/// screen of hexagons on two piers, with the name on a plate.
fn screen(kit: &mut Kit, face: [f64; 2], facing: f64) {
    // u to the right as one faces it, v out from its face.
    let f = Frame {
        origin: face,
        bearing: facing - 90.0,
    };
    let b = &mut kit.body;
    let link = f.block([-6.5, 6.5], [-9.0, -3.9]);
    b.extrude(&link, 0.0, 5.7, DOORS, FLAT);
    let porch = f.block([-6.9, 6.9], [-9.0, -3.3]);
    b.extrude(&porch, 5.7, 6.1, PALE, FLAT);
    b.extrude(&f.block([-7.6, 7.6], [-3.5, 0.0]), 4.3, 10.3, WHITE, FLAT);
    for u in [[-7.1, -4.4], [4.4, 7.1]] {
        let pier = f.block(u, [-3.4, -0.3]);
        b.extrude(&pier, 0.0, 4.3, PIER, PIER);
    }
    b.extrude(
        &f.block([-4.5, 4.5], [-1.3, -0.7]),
        3.6,
        4.35,
        ORANGE,
        ORANGE,
    );
    // The frame round the field, and the name's plate on it.
    for (u, y) in [
        ([-7.6, 7.6], [9.8, 10.3]),
        ([-7.6, 7.6], [4.3, 4.75]),
        ([-7.6, -7.05], [4.7, 9.85]),
        ([7.05, 7.6], [4.7, 9.85]),
    ] {
        b.extrude(&f.block(u, [-0.05, 0.4]), y[0], y[1], WHITE, WHITE);
    }
    b.extrude(&f.block([-3.7, 3.7], [-0.05, 0.3]), 5.9, 8.7, WHITE, WHITE);
    kit.solid(&f.block([-7.1, -4.4], [-3.4, -0.3]));
    kit.solid(&f.block([4.4, 7.1], [-3.4, -0.3]));
    kit.solid(&link);
    let at = |v: f64, y: f64| {
        let [x, z] = f.at(0.0, v);
        [x, y, z]
    };
    name(kit, at(0.34, 6.85), facing, 0.85, INK);
    let field = [[-7.05, 4.75], [7.05, 4.75], [7.05, 9.8], [-7.05, 9.8]];
    kit.fine.pane(&field, at(0.02, 0.0), facing, FIELD);
    for k in 0..19 * 8 {
        let (column, row) = (k % 19, k / 19);
        // A scatter that looks thrown but is always the same.
        let toss = (k * 37 + row * 11 + column * column * 5) % 23;
        let u = -6.6 + 0.73 * f64::from(column) + 0.36 * f64::from(row % 2);
        let y = 5.12 + 0.62 * f64::from(row);
        let behind = u.abs() < 4.0 && (5.6..9.0).contains(&y);
        if behind || toss > 11 || u > 6.7 {
            continue;
        }
        let corners = [30.0, 90.0, 150.0, 210.0, 270.0, 330.0].map(|a: f64| {
            let a = a.to_radians();
            [u + 0.4 * a.cos(), y + 0.4 * a.sin()]
        });
        let of = HEXAGONS[(toss % 4) as usize];
        kit.fine.pane(&corners, at(0.05, 0.0), facing, of);
    }
    for u in [-3.6, -1.2, 1.2, 3.6] {
        let [x, z] = f.at(u, -3.8);
        kit.fine
            .doors([x, 0.0, z], facing, [2.0, 2.5], [DARK, DOORS]);
    }
}

/// The cinema and the parking deck, plainly.
fn cinema(kit: &mut Kit) {
    let halls = A.plan(&[
        [29.0, -350.3],
        [51.4, -350.8],
        [51.4, -355.2],
        [104.6, -360.5],
        [118.4, -352.0],
        [140.3, -352.1],
        [141.3, -296.1],
        [104.0, -293.0],
        [92.0, -288.0],
        [78.0, -288.0],
        [66.0, -292.0],
        [29.6, -293.9],
    ]);
    kit.body.extrude(&halls, 0.0, 9.3, WALLS, FLAT);
    bands(&mut kit.body, &halls, [8.2, 9.4], 0.24, -0.12, RIBBED);
    kit.solid(&halls);
    let lobby = A.plan(&[
        [70.0, -296.0],
        [66.0, -291.8],
        [78.0, -287.8],
        [92.0, -287.8],
        [102.0, -291.8],
        [98.0, -296.0],
    ]);
    kit.body.extrude(&lobby, 0.0, 6.0, DOORS, FLAT);
    kit.body.extrude(&lobby, 6.0, 11.0, PALE, FLAT);
    kit.solid(&lobby);
    let deck = A.block([255.5, 356.5], [-174.5, -79.5]);
    kit.solid(&deck);
    let inner = A.block([256.8, 355.2], [-173.2, -80.8]);
    let b = &mut kit.body;
    b.extrude(&inner, 0.0, 7.4, DARK, ROOF);
    for y in [3.0, 6.6] {
        b.extrude(&deck, y, y + 1.2, PALE, FLAT);
    }
    for k in 0..=10 {
        let t = f64::from(k) / 10.0;
        for (u, v) in [
            (255.9 + 100.2 * t, -174.1),
            (255.9 + 100.2 * t, -79.9),
            (255.9, -174.1 + 94.2 * t),
            (356.1, -174.1 + 94.2 * t),
        ] {
            let post = A.block([u - 0.3, u + 0.3], [v - 0.3, v + 0.3]);
            kit.fine.extrude(&post, 0.0, 6.7, PALE, PALE);
        }
    }
}

/// The palms down the drive from the parkway, at the way in by the cut
/// corner and along the west side: where each stands, and how high its
/// head is.
#[rustfmt::skip]
const DRIVE: [[f64; 3]; 13] = [
    [-66.9, 216.0, 16.0], [-70.1, 218.1, 15.7], [-73.0, 220.8, 16.6], [-76.3, 223.8, 15.3],
    [-80.6, 226.2, 16.8], [-84.8, 229.4, 18.2], [-87.4, 230.9, 15.7], [-91.6, 234.2, 16.8],
    [-94.6, 236.3, 16.5], [-97.0, 238.0, 15.9], [-99.4, 240.3, 16.4], [-102.8, 242.3, 14.8],
    [-105.4, 244.9, 16.0],
];
#[rustfmt::skip]
const CORNER: [[f64; 3]; 11] = [
    [25.4, 217.0, 16.9], [24.9, 219.7, 16.7], [28.8, 221.0, 18.1], [31.4, 223.4, 18.4],
    [33.2, 224.6, 19.1], [28.2, 225.9, 18.0],
    [53.8, 245.6, 17.9], [60.4, 248.6, 15.4], [57.0, 250.3, 19.9], [61.5, 251.4, 16.3],
    [58.8, 253.6, 17.4],
];
#[rustfmt::skip]
const WEST_SIDE: [[f64; 3]; 14] = [
    [-33.0, -94.0, 13.6], [-37.2, -93.2, 13.4], [-32.6, -90.2, 16.6], [-36.9, -88.6, 14.9],
    [-33.4, -85.6, 15.9],
    [-19.8, -73.6, 15.0], [-20.4, -69.2, 16.8], [-20.6, -64.6, 18.6], [-20.2, -57.2, 16.4],
    [-22.6, -55.0, 17.7], [-24.2, -52.4, 19.2],
    [-31.4, -40.0, 16.5], [-36.9, -33.2, 15.7], [-54.3, -2.0, 15.7],
];

/// Tall thin fan palms: a trunk, and a star of fans that shows from every
/// side.
fn palms(kit: &mut Kit, heads: &[[f64; 3]]) {
    let mut feet = Vec::new();
    for &[u, v, top] in heads {
        let [x, z] = A.at(u, v);
        feet.push([x, z]);
        let head = top - 1.6;
        let b = &mut kit.body;
        b.bar([x, -1.2, z], [x, head, z], 0.34, TRUNK);
        let heart = [[0.4, head - 1.0], [0.75, head - 0.2], [0.0, head + 0.7]];
        b.turned([x, z], &heart, 5, EAST, FAN);
        // Turned a little from palm to palm.
        let turn = (u * 7.0 + v * 3.0) % 45.0;
        let fans: Vec<[[f64; 2]; 2]> = [
            -32.0, -4.0, 24.0, 52.0, 80.0, 108.0, 136.0, 164.0, 192.0, 218.0,
        ]
        .iter()
        .map(|a: &f64| {
            let (up, out) = a.to_radians().sin_cos();
            let long = 1.65;
            [[out * 0.2, up * 0.2], [out * long, up * long - 0.25]]
        })
        .collect();
        for k in 0..4 {
            kit.fine
                .strokes([x, head, z], turn + 90.0 * f64::from(k), &fans, 0.42, FAN);
        }
    }
    kit.posts(&feet, 0.25);
}
