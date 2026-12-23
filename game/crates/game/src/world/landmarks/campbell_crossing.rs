//! The west side of the crossing of East Campbell and Central Avenues: on
//! the south corner the bank of 1911, cream brick with tall arched windows
//! under a cornice on paired scrolls, and west of it the row of shops to
//! First Street with the white Spanish clubhouse of 1923 at its end; on the
//! north corner a shop building under a sloping brown roof edge.
//!
//! Sources: plans and heights (bank 6.9 m, shops 4.3 to 6.7 m, clubhouse
//! 6.4 and 8.8 m, the north corner's roof edge 5.0 to 6.6 m) are measured
//! from the 2020 USGS 3DEP lidar survey of the county. The bank and the
//! clubhouse are by eye from the city's "Historic Downtown Walking Tour",
//! for shape and color only. No picture shows the shops between or the
//! north corner, which are plain; the shops' names are made up.

use super::campbell_fronts::{lamp_post, name, shell, Face, DINING, FLAT_ROOF, OFFICE, SHOP};
use super::kit::{rect, Finish, Kit};
use super::trim::bands;
use super::{Landmark, Replace};

pub const BANK_CORNER: Landmark = Landmark {
    name: "Downtown Campbell, bank corner",
    // On the front line, x and z square to the avenue.
    at: (37.286980, -121.944000),
    replaces: &[Replace::Containing(37.286890, -121.943774)],
    bounds: [[-72.0, -2.0, -4.0], [29.5, 11.0, 47.0]],
    build: south,
};

pub const NORTH_WEST_CORNER: Landmark = Landmark {
    name: "Downtown Campbell, north-west corner",
    // On the front line; `NORTH_WEST` says how far along.
    at: (37.287124, -121.943887),
    replaces: &[Replace::Containing(37.287250, -121.943830)],
    bounds: [[-6.0, -2.0, -36.0], [22.0, 9.0, 4.0]],
    build: north_west,
};

const CREAM_BRICK: Finish = Finish::Brick(0xD3C8AE);
const CREAM_TRIM: Finish = Finish::Paint(0xDDD3BC, 0.8, 0.0);
const SASH: Finish = Finish::Paint(0x584338, 0.7, 0.0);
const GREEN: Finish = Finish::Paint(0x1D5240, 0.8, 0.0);
const WHITEWASH: Finish = Finish::Stucco(0xEBECEA);
const WHITE: Finish = Finish::Paint(0xECEBE6, 0.7, 0.0);
const SLATE: Finish = Finish::Paint(0x55606C, 0.7, 0.0);
const TILE: Finish = Finish::Tile(0xA04F3C);
const STEP: Finish = Finish::Paint(0x9A4F41, 0.85, 0.0);
const PALE: Finish = Finish::Stucco(0xD8CDB8);
const OCHRE: Finish = Finish::Stucco(0xCFAE7C);
const BLUE_GREY: Finish = Finish::Stucco(0xA9B3B8);
const PINK: Finish = Finish::Stucco(0xD9BEB0);
const SHAKES: Finish = Finish::Tile(0x76523F);
const BLACK: Finish = Finish::Paint(0x282624, 0.7, 0.1);
const NAVY: Finish = Finish::Paint(0x2B3A5C, 0.85, 0.0);
const RUST: Finish = Finish::Paint(0xA2482F, 0.85, 0.0);

const NORTH: f64 = 0.0;
const EAST: f64 = 90.0;
const SOUTH: f64 = 180.0;

/// The plan over `x` east and `z` south, each [from, to], clockwise.
fn block([x0, x1]: [f64; 2], [z0, z1]: [f64; 2]) -> [[f64; 2]; 4] {
    [[x0, z0], [x1, z0], [x1, z1], [x0, z1]]
}

/// A wall over the avenue from its `east` end: x runs west.
fn front(east: f64, z: f64) -> Face {
    Face {
        left: [east, z],
        facing: NORTH,
    }
}

fn south(kit: &mut Kit) {
    bank(kit);
    shops(kit);
    clubhouse(kit);
    for x in [12.0, -16.0, -42.0] {
        lamp_post(kit, [x, -2.4], NORTH);
    }
}

/// The bank: cream brick on a plain foot, tall arched windows down Central
/// Avenue between shallow piers, two arched lights over a green awning on
/// the front, and all round a deep cornice on paired scrolls.
fn bank(kit: &mut Kit) {
    const TOP: f64 = 6.9;
    let plan = block([17.5, 27.0], [0.2, 17.0]);
    kit.solid(&plan);
    let b = &mut kit.body;
    b.extrude(&plan, 0.0, 6.4, CREAM_BRICK, FLAT_ROOF);
    bands(b, &plan, [6.35, 6.6], 1.3, -0.65, CREAM_TRIM);
    bands(b, &plan, [6.6, TOP], 1.0, -0.5, CREAM_TRIM);
    bands(b, &plan, [0.95, 1.15], 0.22, -0.1, CREAM_TRIM);
    bands(b, &plan, [4.85, 5.0], 0.2, -0.1, CREAM_TRIM);
    let avenue = front(27.0, 0.2);
    let central = Face {
        left: [27.0, 17.0],
        facing: EAST,
    };
    let look = [OFFICE, SASH, CREAM_TRIM];
    for k in 0..5 {
        let x = 1.9 + 3.25 * f64::from(k);
        central.arched(kit, [x, 1.25, 3.6], [1.35, 0.67, 0.2], 1, look);
        let rail = [x - 0.67, x + 0.67];
        central.block(&mut kit.fine, rail, [2.35, 2.6], [-0.1, 0.06], SASH);
        let pier = [x + 1.35, x + 1.9];
        if k < 4 {
            central.block(&mut kit.body, pier, [1.1, 4.9], [-0.1, 0.12], CREAM_BRICK);
        }
    }
    for x in [2.6, 6.9] {
        avenue.arched(kit, [x, 2.95, 3.65], [1.7, 0.75, 0.2], 1, look);
    }
    let cafe = [DINING, SASH, CREAM_BRICK];
    avenue.shop(kit, [0.9, 8.6], [0.6, 2.5], [4, 1], cafe);
    let s = &mut kit.fine;
    avenue.awning(s, [0.5, 9.0], [2.4, 2.95], 1.5, GREEN);
    // Pairs of scrolls: a stem down the wall and a nose under the cornice.
    for (face, count, first) in [(avenue, 3, 0.55), (central, 5, 0.55)] {
        let length = if count == 3 { 9.5 } else { 16.8 };
        for k in 0..count {
            let x = first + (length - 2.0 * first) * f64::from(k) / f64::from(count - 1);
            for side in [-0.24, 0.24] {
                let at = [x + side - 0.09, x + side + 0.09];
                face.block(s, at, [5.35, 6.36], [-0.05, 0.16], CREAM_TRIM);
                face.block(s, at, [6.02, 6.36], [0.1, 0.55], CREAM_TRIM);
            }
        }
    }
}

/// The shops from the bank to First Street, and the gabled sheds behind.
fn shops(kit: &mut Kit) {
    // The dry goods store next to the bank, a storey and a half.
    shell(kit, &block([8.0, 17.4], [0.6, 14.0]), [3.6, 5.0, 5.6], PALE);
    let face = front(17.4, 0.6);
    let look = [SHOP, SASH, CREAM_BRICK];
    face.shop(kit, [0.7, 8.7], [0.6, 3.1], [3, 1], look);
    face.awning(&mut kit.fine, [0.5, 8.9], [2.8, 3.5], 1.2, NAVY);
    name(&mut kit.fine, face, 4.7, 4.2, "DRY GOODS", BLACK);

    shell(
        kit,
        &block([-0.1, 8.0], [0.8, 14.0]),
        [3.3, 4.2, 4.9],
        OCHRE,
    );
    let face = front(8.0, 0.8);
    face.shop(kit, [0.6, 7.5], [0.6, 2.9], [3, 0], [DINING, BLACK, OCHRE]);
    name(&mut kit.fine, face, 4.0, 3.8, "NOODLES", BLACK);

    // Past the alley, a pair under one parapet.
    let pair = block([-19.0, -3.2], [0.5, 27.5]);
    shell(kit, &pair, [3.2, 3.7, 4.4], BLUE_GREY);
    let face = front(-3.2, 0.5);
    face.shop(
        kit,
        [0.6, 7.4],
        [0.6, 2.8],
        [3, 1],
        [SHOP, WHITE, BLUE_GREY],
    );
    face.shop(
        kit,
        [8.6, 15.2],
        [0.6, 2.8],
        [3, 1],
        [SHOP, WHITE, BLUE_GREY],
    );
    let s = &mut kit.fine;
    face.awning(s, [8.4, 15.4], [2.6, 3.15], 1.2, RUST);
    name(s, face, 4.0, 3.55, "CANDLES", BLACK);
    name(s, face, 11.9, 3.55, "BICYCLES", BLACK);

    // A gabled store behind a square front.
    let gable = [27.0, 16.2];
    kit.body
        .gabled([-27.2, 14.0], gable, 0.0, [3.6, 5.7], PINK, FLAT_ROOF);
    shell(
        kit,
        &block([-35.4, -19.0], [0.4, 3.0]),
        [3.4, 4.6, 5.9],
        PINK,
    );
    kit.solid(&block([-35.4, -19.0], [0.4, 27.5]));
    let face = front(-19.0, 0.4);
    face.shop(kit, [0.8, 7.8], [0.6, 3.0], [3, 1], [SHOP, WHITE, STEP]);
    face.shop(kit, [8.7, 15.7], [0.6, 3.0], [3, 1], [DINING, WHITE, STEP]);
    name(&mut kit.fine, face, 4.3, 4.1, "ANTIQUES", BLACK);
    name(&mut kit.fine, face, 12.2, 4.1, "PIZZA", BLACK);

    // The tall front by the clubhouse, stepping down behind.
    let tall = block([-47.8, -35.4], [2.7, 45.0]);
    shell(kit, &tall, [3.7, 5.5, 6.0], PALE);
    let face = front(-35.4, 2.7);
    face.block(&mut kit.body, [0.0, 12.4], [5.9, 7.6], [-0.6, 0.0], PALE);
    face.shop(kit, [0.7, 11.7], [0.6, 3.2], [5, 2], [DINING, BLACK, PALE]);
    face.awning(&mut kit.fine, [0.5, 11.9], [2.9, 3.6], 1.3, BLACK);
    name(&mut kit.fine, face, 6.2, 4.4, "WINE BAR", BLACK);

    // Plain work rooms behind the bank, and a gabled shed.
    kit.solid(&block([11.0, 27.0], [17.0, 28.8]));
    let rear = block([11.0, 27.0], [16.9, 28.8]);
    kit.body.extrude(&rear, 0.0, 4.9, PALE, FLAT_ROOF);
    let shed = rect([0.0, 26.4], [22.2, 13.6], EAST);
    kit.solid(&shed);
    kit.body
        .gabled([0.0, 26.4], [22.2, 13.6], EAST, [5.4, 8.0], PALE, SHAKES);
}

/// The clubhouse: a low white wing with a fan window, a porch with an arch
/// up red steps in the angle, and a tall block with one long arched window,
/// each under a strip of red tile, behind a terrace with sunshades.
fn clubhouse(kit: &mut Kit) {
    const LINE: f64 = 9.2;
    let wing = block([-59.6, -47.8], [LINE, 33.4]);
    let hall = block([-69.4, -59.5], [LINE, 18.7]);
    let rear = block([-69.4, -59.5], [18.6, 33.4]);
    for plan in [&wing, &hall, &rear] {
        kit.solid(plan);
    }
    let b = &mut kit.body;
    b.extrude(&wing, 0.0, 5.3, WHITEWASH, FLAT_ROOF);
    b.extrude(&rear, 0.0, 5.3, WHITEWASH, FLAT_ROOF);
    b.extrude(&hall, 0.0, 8.1, WHITEWASH, FLAT_ROOF);
    bands(b, &wing, [5.2, 6.1], 0.3, 0.0, WHITEWASH);
    bands(b, &hall, [8.0, 8.8], 0.3, 0.0, WHITEWASH);
    // The tile strips, sloping out from the walls.
    let low = front(-47.8, LINE);
    let high = front(-59.5, LINE);
    let street = Face {
        left: [-69.4, LINE],
        facing: 270.0,
    };
    let s = &mut kit.fine;
    low.awning(s, [-0.4, 11.7], [4.95, 5.25], 0.55, TILE);
    high.awning(s, [-0.5, 10.4], [7.75, 8.05], 0.55, TILE);
    street.awning(s, [-0.5, 10.0], [7.75, 8.05], 0.55, TILE);
    let look = [DINING, SLATE, WHITE];
    low.arched(kit, [4.0, 1.5, 3.0], [2.5, 1.2, 0.0], 5, look);
    high.arched(kit, [5.2, 1.3, 4.6], [2.3, 1.15, 0.0], 5, look);
    for x in [2.6, 7.1] {
        street.arched(kit, [x, 1.3, 4.2], [1.6, 0.8, 0.0], 3, look);
    }
    // The porch, canted, in the angle between the two.
    let porch = [
        [-59.7, LINE + 0.1],
        [-59.7, LINE - 1.2],
        [-58.9, LINE - 1.9],
        [-55.9, LINE - 1.9],
        [-55.1, LINE - 1.2],
        [-55.1, LINE + 0.1],
    ];
    kit.solid(&porch);
    kit.body.extrude(&porch, 0.0, 4.6, WHITEWASH, FLAT_ROOF);
    let mouth = front(-55.9, LINE - 1.9);
    mouth.arched(
        kit,
        [1.5, 0.6, 2.5],
        [1.9, 0.95, 0.0],
        1,
        [DINING, WHITE, WHITE],
    );
    let s = &mut kit.fine;
    mouth.awning(s, [-0.6, 3.6], [4.15, 4.45], 0.5, TILE);
    let [x, _, z] = mouth.p(1.5, 0.0, 0.0);
    s.flight([x, z], NORTH, 2.4, [0.6, 0.32], 4, STEP);
    // The terrace: a low wall and five sunshades.
    let wall = front(-48.4, 0.6);
    wall.block(s, [0.0, 7.4], [0.0, 0.8], [-0.15, 0.15], WHITE);
    wall.block(s, [10.6, 20.6], [0.0, 0.8], [-0.15, 0.15], WHITE);
    let shades = [-50.0, -53.0, -62.0, -65.0, -68.0].map(|x| [x, 4.6]);
    kit.posts(&shades, 0.4);
    let s = &mut kit.fine;
    for at in shades {
        s.columns(&[at], 0.08, 0.0, 2.1, BLACK);
        s.cone(at, 1.5, 1.95, 0.55, 8, NAVY);
        s.extrude(&rect(at, [0.9, 0.9], 0.0), 0.68, 0.74, SASH, SASH);
    }
}

/// The north-west corner: shop windows set back behind posts under a roof
/// edge that slopes out over the walk on both streets and across the corner.
fn north_west(kit: &mut Kit) {
    const EDGE: [f64; 2] = [19.8, -0.6];
    const CUT: f64 = 1.9;
    const DEEP: f64 = 2.5;
    let wall = [
        [-4.4, -33.4],
        [EDGE[0] - 1.8, -33.4],
        [EDGE[0] - 1.8, EDGE[1] - 1.8 - CUT],
        [EDGE[0] - 1.8 - CUT, EDGE[1] - 1.8],
        [-4.4, EDGE[1] - 1.8],
    ];
    kit.solid(&wall);
    let b = &mut kit.body;
    b.extrude(&wall, 0.0, 6.5, PALE, FLAT_ROOF);
    let far = Face {
        left: [-4.4, -33.4],
        facing: 270.0,
    };
    far.block(b, [0.0, 31.0], [6.4, 7.7], [-0.3, 0.0], PALE);
    // The roof edge, mitred at the corner's two bends.
    let avenue = [
        [-4.4, EDGE[1]],
        [EDGE[0] - CUT, EDGE[1]],
        [EDGE[0] - CUT - 1.0, EDGE[1] - DEEP],
        [-4.4, EDGE[1] - DEEP],
    ];
    let central = [
        [EDGE[0], EDGE[1] - CUT],
        [EDGE[0], -33.4],
        [EDGE[0] - DEEP, -33.4],
        [EDGE[0] - DEEP, EDGE[1] - CUT - 1.0],
    ];
    let corner = [
        [EDGE[0] - CUT, EDGE[1]],
        [EDGE[0], EDGE[1] - CUT],
        [EDGE[0] - DEEP, EDGE[1] - CUT - 1.0],
        [EDGE[0] - CUT - 1.0, EDGE[1] - DEEP],
    ];
    for (plan, up) in [(&avenue, NORTH), (&central, 270.0), (&corner, 315.0)] {
        b.slab(plan, [4.7, 6.65], up, 0.35, SHAKES);
    }
    let front = Face {
        left: [-4.4, EDGE[1] - 1.8],
        facing: SOUTH,
    };
    let side = Face {
        left: [EDGE[0] - 1.8, EDGE[1] - 1.8 - CUT],
        facing: EAST,
    };
    let look = [SHOP, BLACK, STEP];
    front.shop(kit, [0.8, 9.6], [0.6, 3.0], [4, 1], look);
    front.shop(kit, [10.8, 19.6], [0.6, 3.0], [4, 2], [DINING, BLACK, STEP]);
    side.shop(kit, [1.0, 12.0], [0.6, 3.0], [5, 2], [DINING, BLACK, STEP]);
    side.shop(kit, [14.0, 25.0], [0.6, 3.0], [5, 2], look);
    let mut posts = vec![
        [EDGE[0] - CUT, EDGE[1] - 0.25],
        [EDGE[0] - 0.25, EDGE[1] - CUT],
    ];
    posts.extend((0..4).map(|k| [-4.0 + 5.4 * f64::from(k), EDGE[1] - 0.25]));
    posts.extend((1..6).map(|k| [EDGE[0] - 0.25, EDGE[1] - CUT - 6.0 * f64::from(k)]));
    kit.posts(&posts, 0.2);
    for at in posts {
        kit.body
            .extrude(&rect(at, [0.22, 0.22], 0.0), 0.0, 4.75, PALE, PALE);
    }
}
