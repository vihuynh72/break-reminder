//! The Bank of Italy Building (Henry A. Minton, 1926), on the south-east
//! corner of South 1st and East Santa Clara Streets: thirteen floors, a
//! granite base with a colonnade along 1st Street, a brown brick shaft and
//! a cream terracotta crown under a red-tiled hipped roof, topped by a
//! cupola with an open belfry, a copper lantern and a white needle 78 m up.
//! The low buildings east of it along Santa Clara Street and Fountain Alley
//! are drawn too, as the map outlines them all as one block.
//!
//! Sources: the tower's outline is OpenStreetMap's way 435413143 and its
//! neighbours' are ways 1063080320 to 1063080325 and 435413138 to 435413146
//! with their heights (© OpenStreetMap contributors, ODbL), simplified to
//! half a meter. Wikipedia's "Bank of Italy Building (San Jose,
//! California)" gives the year, the architect, 69.2 m to the roof, taken
//! here as the belfry's top, and 77.7 m to the needle's. The cornice's
//! height and the rest are by eye from photographs on Wikimedia Commons
//! (category "Bank of Italy Building (San Jose, California)"), measured
//! against the 17.6 m width of the tower's narrow face, for shape and color
//! only.

use super::kit::{dir, rect, stations, Finish, Kit};
use super::{Landmark, Replace};
use crate::world::buildings::Kind;

pub const BANK_OF_ITALY: Landmark = Landmark {
    name: "Bank of Italy Building",
    // The middle of the map's block, which falls in the block's tile; the
    // tower stands at its west end.
    at: (37.336159, -121.889858),
    replaces: &[Replace::Containing(37.336159, -121.889858)],
    bounds: [[-48.5, -1.5, -39.0], [47.0, 78.0, 41.0]],
    build,
};

/// Granite walls with the banking hall's tall glass and a floor of windows.
const GRANITE_WALLS: Finish = Finish::Windows {
    kind: Kind::Office,
    look: 102,
    floor: 4.4,
    ground: 11.8,
};
const GRANITE: Finish = Finish::Paint(0xB3A899, 0.85, 0.0);
/// Brown brick with its windows in pairs.
const BRICK: Finish = Finish::Windows {
    kind: Kind::Mixed,
    look: 70,
    floor: 3.6,
    ground: BASE as f32,
};
const BRICK_PLAIN: Finish = Finish::Wall(Kind::Mixed, 70);
/// Cream terracotta with its windows in pairs.
const TERRACOTTA_WALLS: Finish = Finish::Windows {
    kind: Kind::Mixed,
    look: 48,
    floor: 3.6,
    ground: BASE as f32,
};
const TERRACOTTA: Finish = Finish::Paint(0xD9C7A6, 0.8, 0.0);
/// The cupola's stage: two windows a face. Floors 4 m apart from 0.9 m up
/// put one on the terrace.
const STAGE: Finish = Finish::Windows {
    kind: Kind::Office,
    look: 4,
    floor: 4.0,
    ground: 0.9,
};
/// The red spandrels and frames of the top two floors' windows.
const RED_FRAMES: Finish = Finish::Windows {
    kind: Kind::Mixed,
    look: 10,
    floor: 3.6,
    ground: BASE as f32,
};
/// Clay tile.
const TILE: Finish = Finish::Roof(1);
const COPPER: Finish = Finish::Paint(0x5C9485, 0.55, 0.3);
const WHITE: Finish = Finish::Paint(0xE8E6E0, 0.5, 0.0);
const ROOF: Finish = Finish::Deck(0);

/// The bearing of 1st Street, down the tower's long side.
const FIRST: f64 = 149.3;
/// The tower's north-west corner, at 1st and Santa Clara.
const CORNER: [f64; 2] = [-46.36, 4.57];
/// The tower's length along 1st Street and width along Santa Clara.
const LENGTH: f64 = 39.9;
const WIDTH: f64 = 17.62;

/// Heights: the top of the granite base, of the brick, of the floor of
/// carved panels, of the top two floors, the eaves, the roof's ridge, the
/// cupola's terrace and the needle's tip.
const BASE: f64 = 16.2;
const SHAFT: f64 = 41.4;
const PANELS: f64 = 45.0;
const ORDER: f64 = 52.2;
const EAVE: f64 = 54.0;
const RIDGE: f64 = 56.6;
const TERRACE: f64 = 56.9;
const NEEDLE: f64 = 77.7;
/// The depth of the colonnade along 1st Street.
const LOGGIA: f64 = 3.0;

fn build(kit: &mut Kit) {
    base(kit);
    tower(kit);
    cupola(kit);
    for (outline, height, walls) in NEIGHBOURS {
        kit.body.extrude(outline, 0.0, height, walls, ROOF);
    }
}

/// The point `u` m down 1st Street from the corner and `v` m east along
/// Santa Clara Street.
fn at(u: f64, v: f64) -> [f64; 2] {
    let p = dir(FIRST) * u + dir(FIRST - 90.0) * v;
    [CORNER[0] + p.x, CORNER[1] + p.y]
}

/// The block from `u0` to `u1` down 1st Street and `v0` to `v1` along
/// Santa Clara Street.
fn block([u0, u1]: [f64; 2], [v0, v1]: [f64; 2]) -> Vec<[f64; 2]> {
    rect(
        at((u0 + u1) / 2.0, (v0 + v1) / 2.0),
        [u1 - u0, v1 - v0],
        FIRST,
    )
}

/// The granite base: the banking hall, nine columns along 1st Street under
/// an entablature and a floor of windows, tall windows between piers on
/// Santa Clara Street, and a band at the foot of the brick.
fn base(kit: &mut Kit) {
    let b = &mut kit.body;
    b.extrude(
        &block([0.5, LENGTH], [LOGGIA, WIDTH]),
        0.0,
        BASE,
        GRANITE_WALLS,
        ROOF,
    );
    for u in [[0.0, 3.0], [LENGTH - 3.0, LENGTH]] {
        b.extrude(&block(u, [0.0, 4.6]), 0.0, BASE, GRANITE, ROOF);
    }
    let over = block([3.0, LENGTH - 3.0], [0.0, LOGGIA]);
    b.extrude(&over, 10.4, 11.8, GRANITE, GRANITE);
    b.extrude(&over, 11.8, BASE, GRANITE_WALLS, ROOF);
    let columns = stations(&[at(4.6, 1.2), at(LENGTH - 4.6, 1.2)], 3.85);
    // Columns on square bases; they and their capitals run up into the
    // entablature.
    b.columns(&columns, 1.1, 0.0, 10.8, GRANITE);
    for &[x, z] in &columns {
        let square = rect([x, z], [1.5, 1.5], FIRST);
        b.extrude(&square, 0.0, 0.8, GRANITE, GRANITE);
        b.extrude(&square, 9.7, 10.8, GRANITE, GRANITE);
    }
    for v in [[8.2, 9.5], [12.4, 13.7], [16.4, WIDTH]] {
        b.extrude(&block([0.0, 0.5], v), 0.0, 7.8, GRANITE, GRANITE);
    }
    b.extrude(
        &block([0.0, 0.5], [4.6, WIDTH]),
        7.8,
        11.8,
        GRANITE,
        GRANITE,
    );
    b.extrude(
        &block([-0.3, LENGTH + 0.3], [-0.3, WIDTH + 0.3]),
        15.4,
        BASE,
        GRANITE,
        GRANITE,
    );
}

/// The brick shaft, with a core standing out on its east side, the cream
/// crown of a floor of carved panels and two floors of red-framed windows
/// between pilasters, the cornice and the hipped roof.
fn tower(kit: &mut Kit) {
    let b = &mut kit.body;
    let whole = block([0.0, LENGTH], [0.0, WIDTH]);
    b.extrude(&whole, BASE, SHAFT, BRICK, ROOF);
    let core = block([17.7, 24.75], [WIDTH, 19.87]);
    b.extrude(&core, 0.0, BASE, GRANITE, ROOF);
    b.extrude(&core, BASE, SHAFT, BRICK, ROOF);
    b.extrude(&whole, SHAFT, PANELS, TERRACOTTA_WALLS, ROOF);

    // The top two floors stand back between pilasters on the frames' bays.
    let inset = 0.3;
    b.extrude(
        &block([inset, LENGTH - inset], [inset, WIDTH - inset]),
        PANELS,
        ORDER,
        RED_FRAMES,
        ROOF,
    );
    let bays = |length: f64| {
        let span = length - 2.0 * inset;
        let n = (span / 3.6).round();
        (1..n as usize).map(move |k| inset + span * k as f64 / n)
    };
    let pilaster = |p: f64| [p - 0.3, p + 0.3];
    let mut pilasters = Vec::new();
    for u in bays(LENGTH) {
        pilasters.push(block(pilaster(u), [0.0, inset]));
        pilasters.push(block(pilaster(u), [WIDTH - inset, WIDTH]));
    }
    for v in bays(WIDTH) {
        pilasters.push(block([0.0, inset], pilaster(v)));
        pilasters.push(block([LENGTH - inset, LENGTH], pilaster(v)));
    }
    for u in [[0.0, 0.75], [LENGTH - 0.75, LENGTH]] {
        for v in [[0.0, 0.75], [WIDTH - 0.75, WIDTH]] {
            pilasters.push(block(u, v));
        }
    }
    for outline in &pilasters {
        b.extrude(outline, PANELS, ORDER, TERRACOTTA, ROOF);
    }

    // Bands where the brick meets the terracotta and over the panels.
    let out = |d: f64| block([-d, LENGTH + d], [-d, WIDTH + d]);
    for y in [SHAFT, PANELS] {
        kit.fine
            .extrude(&out(0.25), y - 0.3, y + 0.3, TERRACOTTA, TERRACOTTA);
    }
    // The cornice, a meter out, tiled on top as the roof is.
    b.extrude(&out(0.4), ORDER, 53.2, TERRACOTTA, TERRACOTTA);
    b.extrude(&out(1.0), 53.2, EAVE, TERRACOTTA, TILE);
    // A hipped block's walls rise from the ground: 3.5 m in from the
    // tower's faces they stay inside it and clear of the colonnade, and the
    // tiled cornice fills the edge.
    let roof = 3.5;
    b.hipped(
        at(LENGTH / 2.0, WIDTH / 2.0),
        [LENGTH - 2.0 * roof, WIDTH - 2.0 * roof],
        FIRST,
        [EAVE, RIDGE],
        BRICK_PLAIN,
        TILE,
    );
}

/// The cupola in the middle of the roof: a brick foot under a terrace with
/// a balustrade, a square terracotta stage, an open belfry of four arches
/// between corner piers and paired columns, and a copper lantern carrying
/// the needle.
fn cupola(kit: &mut Kit) {
    let middle = [LENGTH / 2.0, WIDTH / 2.0];
    let square = |side: f64| {
        let h = side / 2.0;
        block(
            [middle[0] - h, middle[0] + h],
            [middle[1] - h, middle[1] + h],
        )
    };
    // Measured across the cupola from its middle: `across` m out along
    // 1st Street and `along` m along Santa Clara Street.
    let off = |across: f64, along: f64| at(middle[0] + across, middle[1] + along);

    let b = &mut kit.body;
    b.extrude(&square(9.6), EAVE - 1.0, TERRACE - 0.4, BRICK_PLAIN, ROOF);
    b.extrude(&square(9.9), TERRACE - 0.4, TERRACE, TERRACOTTA, ROOF);
    b.extrude(&square(6.6), TERRACE, 62.4, STAGE, ROOF);
    b.extrude(&square(7.3), 62.4, 63.0, TERRACOTTA, TERRACOTTA);

    // The belfry: arches 3.4 m wide spring at 65.7 m and reach 67.6 m,
    // under a frieze and a cornice whose top is at `belfry`.
    let (spring, crown, radius, belfry) = (65.7, 67.6, 1.7, 69.6);
    let corners = [[-1.0, -1.0], [-1.0, 1.0], [1.0, 1.0], [1.0, -1.0]];
    for [su, sv] in corners {
        let pier = rect(off(su * 2.45, sv * 2.45), [1.5, 1.5], FIRST);
        b.extrude(&pier, 63.0, crown, TERRACOTTA, TERRACOTTA);
        let pair = [off(su * 3.4, sv * 2.45), off(su * 2.45, sv * 3.4)];
        kit.fine.columns(&pair, 0.5, 63.0, belfry - 0.6, TERRACOTTA);
    }
    b.extrude(&square(6.4), crown, belfry - 0.6, TERRACOTTA, TERRACOTTA);
    b.extrude(&square(7.6), belfry - 0.6, belfry, TERRACOTTA, COPPER);
    // Each arch's head in three steps between the piers, at 30, 55 and 75
    // degrees round the arch.
    for [from, to, half] in [
        [spring, spring + 0.85, 1.47],
        [spring + 0.85, spring + 1.39, 0.98],
        [spring + 1.39, crown, 0.44],
    ] {
        let side = radius - half;
        for s in [-1.0, 1.0] {
            let mid = s * (half + side / 2.0);
            for face in [-2.45, 2.45] {
                let heads = [
                    rect(off(face, mid), [1.5, side], FIRST),
                    rect(off(mid, face), [side, 1.5], FIRST),
                ];
                for head in &heads {
                    kit.fine.extrude(head, from, to, TERRACOTTA, TERRACOTTA);
                }
            }
        }
    }

    // The terrace's balustrade with posts at its corners, and copper
    // pinnacles on the belfry's.
    for s in [-4.75, 4.75] {
        for rail in [
            rect(off(s, 0.0), [0.3, 9.5], FIRST),
            rect(off(0.0, s), [9.5, 0.3], FIRST),
        ] {
            kit.fine
                .extrude(&rail, TERRACE, TERRACE + 0.9, TERRACOTTA, TERRACOTTA);
        }
    }
    for [su, sv] in corners {
        let post = rect(off(su * 4.75, sv * 4.75), [0.5, 0.5], FIRST);
        kit.fine
            .extrude(&post, TERRACE, TERRACE + 1.4, TERRACOTTA, TERRACOTTA);
        let pinnacle = off(su * 3.4, sv * 3.4);
        let foot = rect(pinnacle, [0.7, 0.7], FIRST);
        kit.fine
            .extrude(&foot, belfry, belfry + 0.6, COPPER, COPPER);
        kit.fine.cone(pinnacle, 0.35, belfry + 0.6, 1.8, 4, COPPER);
    }

    // The lantern: a copper drum, an open ring of columns round a core, a
    // cap and a copper spire, then the white needle.
    let center = off(0.0, 0.0);
    b.cylinder(center, 2.2, belfry, belfry + 0.7, COPPER, COPPER);
    b.cylinder(center, 1.0, belfry + 0.7, belfry + 3.3, COPPER, COPPER);
    b.cylinder(center, 1.6, belfry + 3.3, belfry + 3.8, COPPER, COPPER);
    b.cone(center, 1.3, belfry + 3.8, 1.9, 8, COPPER);
    b.cylinder(center, 0.38, belfry + 5.3, NEEDLE - 0.3, WHITE, WHITE);
    b.cylinder(center, 0.45, NEEDLE - 0.3, NEEDLE, WHITE, WHITE);
    let ring: Vec<[f64; 2]> = (0..8)
        .map(|k| {
            let d = dir(FIRST + 22.5 + 45.0 * f64::from(k)) * 1.5;
            [center[0] + d.x, center[1] + d.y]
        })
        .collect();
    kit.fine
        .columns(&ring, 0.3, belfry + 0.7, belfry + 3.3, COPPER);
}

/// Shops and offices of two and three floors.
const SHOPS: Finish = Finish::Windows {
    kind: Kind::Mixed,
    look: 2,
    floor: 3.4,
    ground: 4.6,
};
const OFFICES: Finish = Finish::Windows {
    kind: Kind::Mixed,
    look: 31,
    floor: 3.4,
    ground: 4.6,
};
const SHOP: Finish = Finish::Windows {
    kind: Kind::Shop,
    look: 3,
    floor: 3.6,
    ground: 4.8,
};
/// The bank's old banking hall beside the tower on Santa Clara Street.
const HALL: Finish = Finish::Windows {
    kind: Kind::Office,
    look: 102,
    floor: 4.0,
    ground: 9.0,
};

// Outlines from OpenStreetMap, in meters from the middle of the block.

/// The low buildings east of the tower: outline, height and walls.
const NEIGHBOURS: [(&[[f64; 2]], f64, Finish); 11] = [
    (&HALL_EAST, 15.52, HALL),
    (&BEHIND_HALL, 11.24, SHOPS),
    (&ALLEY_WEST, 6.54, SHOP),
    (&FOUNTAIN_ALLEY_OFFICES, 11.24, OFFICES),
    (&SANTA_CLARA_A, 13.76, SHOPS),
    (&SANTA_CLARA_B, 11.24, OFFICES),
    (&SANTA_CLARA_C, 13.76, SHOP),
    (&SANTA_CLARA_D, 11.24, SHOPS),
    (&ALLEY_A, 12.33, SHOPS),
    (&ALLEY_B, 12.33, OFFICES),
    (&ALLEY_C, 5.53, SHOP),
];
/// Way 1063080325.
const HALL_EAST: [[f64; 2]; 4] = [[-23.8, 8.1], [-30.9, -3.8], [-9.7, -16.4], [-2.6, -4.5]];
/// Way 435413138.
const BEHIND_HALL: [[f64; 2]; 9] = [
    [1.8, 3.0],
    [4.8, 8.0],
    [-16.4, 20.6],
    [-18.6, 16.9],
    [-16.6, 15.7],
    [-20.2, 9.6],
    [-22.2, 10.8],
    [-23.8, 8.1],
    [-2.6, -4.5],
];
/// Way 1063080321.
const ALLEY_WEST: [[f64; 2]; 4] = [[9.9, 16.5], [-11.3, 29.1], [-16.4, 20.6], [4.8, 8.0]];
/// Way 435413139, the Fountain Alley Office Building.
const FOUNTAIN_ALLEY_OFFICES: [[f64; 2]; 6] = [
    [22.5, -11.2],
    [7.4, -2.0],
    [8.1, -0.8],
    [1.8, 3.0],
    [-10.0, -17.0],
    [11.7, -29.5],
];
/// Ways 1063080320, 1063080323, 1063080322 and 1063080324.
const SANTA_CLARA_A: [[f64; 2]; 4] = [[22.5, -11.2], [15.6, -22.9], [20.4, -25.8], [27.3, -14.1]];
const SANTA_CLARA_B: [[f64; 2]; 6] = [
    [27.3, -14.1],
    [20.4, -25.8],
    [15.6, -22.9],
    [11.9, -29.1],
    [26.6, -37.9],
    [37.3, -20.0],
];
const SANTA_CLARA_C: [[f64; 2]; 4] = [[24.1, -12.2], [28.0, -5.6], [23.7, -3.0], [19.8, -9.6]];
const SANTA_CLARA_D: [[f64; 2]; 6] = [
    [37.3, -20.0],
    [46.2, -5.0],
    [28.7, 5.4],
    [23.7, -3.0],
    [28.0, -5.6],
    [24.1, -12.2],
];
/// Ways 435413140, 435413145 and 435413146.
const ALLEY_A: [[f64; 2]; 5] = [
    [8.1, -0.8],
    [7.4, -2.0],
    [13.7, -5.7],
    [22.5, 9.1],
    [16.2, 12.8],
];
const ALLEY_B: [[f64; 2]; 9] = [
    [16.2, 12.8],
    [16.2, 14.2],
    [14.7, 15.1],
    [12.9, 14.8],
    [12.9, 16.2],
    [11.7, 16.9],
    [9.9, 16.5],
    [1.8, 3.0],
    [8.1, -0.8],
];
const ALLEY_C: [[f64; 2]; 4] = [[13.7, -5.7], [19.9, -9.4], [28.7, 5.4], [22.5, 9.1]];
