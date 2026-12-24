//! The north side of East Campbell Avenue between Central Avenue and the
//! railroad: the red brick bank of 1895 with its door across the corner,
//! the cafe with green posts beside it, the two-storey shop house of 1905
//! under a scalloped mission gable, and the building of 1913 with a square
//! tower under a tiled hat. Beyond the tracks stands the gateway sign: an
//! iron arch with the town's name on a low brick wall.
//!
//! Sources: plans and heights (bank 5.8 m, gable 10.4 m, tower eave 8.8 m
//! and peak 11.5 m, cafe 4.4 m) and the sign's place are measured from the
//! 2020 USGS 3DEP lidar survey of the county. The fronts and colors are by
//! eye from the city's "Historic Downtown Walking Tour" and Wikimedia
//! Commons (category "Bank of Campbell (Farley building)"), for shape and
//! color only. Shop names are made up; the plain low shops between are not
//! in any picture.

use super::campbell_fronts::{
    lamp_post, name, shell, Face, DINING, FLAT_ROOF, OFFICE, ROOMS, SHOP,
};
use super::kit::{arch, dir, rect, Finish, Kit};
use super::san_pedro_parts::{lettering, Letter};
use super::trim::bands;
use super::{Landmark, Replace};

pub const NORTH_SIDE: Landmark = Landmark {
    name: "Downtown Campbell",
    // On the front line, before the shop house.
    at: (37.287142, -121.943039),
    replaces: &[
        Replace::Containing(37.287250, -121.943321),
        Replace::Containing(37.287250, -121.942699),
    ],
    bounds: [[-43.5, -2.0, -30.0], [46.0, 12.5, 4.0]],
    build,
};

/// The sign, which the map does not know.
pub const GATEWAY: Landmark = Landmark {
    name: "Downtown Campbell, gateway",
    at: (37.287144, -121.941956),
    replaces: &[],
    bounds: [[-6.0, -2.0, -6.0], [6.0, 5.0, 6.0]],
    build: gateway,
};

const RED_BRICK: Finish = Finish::Brick(0xA5452F);
const RED_TRIM: Finish = Finish::Paint(0xA85038, 0.85, 0.0);
const DARK_BRICK: Finish = Finish::Paint(0x7A2F20, 0.85, 0.0);
const BOTTLE: Finish = Finish::Paint(0x1D5B4C, 0.6, 0.1);
const BLINDS: Finish = Finish::Paint(0xD9D7CC, 0.8, 0.0);
const YELLOW: Finish = Finish::Stucco(0xE8DBA8);
const GREY: Finish = Finish::Stucco(0xB7B1A6);
const BUFF: Finish = Finish::Stucco(0xE6D8B4);
const WHITE: Finish = Finish::Paint(0xEDEBE3, 0.7, 0.0);
const MAUVE: Finish = Finish::Stucco(0xCDB3A0);
const OLD_BRICK: Finish = Finish::Brick(0x92513C);
const RUST: Finish = Finish::Tile(0x9A5038);
const RUST_CLOTH: Finish = Finish::Paint(0xA9654A, 0.85, 0.0);
const TIMBER: Finish = Finish::Paint(0x9C5B36, 0.7, 0.0);
const BROWN: Finish = Finish::Paint(0x5B3A2B, 0.8, 0.0);
const BLACK: Finish = Finish::Paint(0x25241F, 0.7, 0.1);
const CAP: Finish = Finish::Paint(0xC9B48C, 0.85, 0.0);
const STEEL: Finish = Finish::Paint(0xCFC6AE, 0.5, 0.3);

const SOUTH: f64 = 180.0;
const WEST: f64 = 270.0;
const EAST: f64 = 90.0;

fn build(kit: &mut Kit) {
    brick_bank(kit);
    low_shops(kit);
    shop_house(kit);
    tower_block(kit);
    for x in [-20.0, 12.5, 32.0] {
        lamp_post(kit, [x, 2.6], SOUTH);
    }
}

/// A wall over the avenue from `west`: x runs east.
fn front(west: f64, v: f64) -> Face {
    Face {
        left: [west, v],
        facing: SOUTH,
    }
}

/// The bank: one tall storey of red brick, its corner cut across for the
/// door, windows under flat arches and a corbelled band under the coping.
fn brick_bank(kit: &mut Kit) {
    const CUT: f64 = 2.6;
    const LINE: f64 = 0.4;
    const TOP: f64 = 5.8;
    let plan = [
        [-41.5, -12.3],
        [-33.0, -12.3],
        [-33.0, LINE],
        [-41.5 + CUT, LINE],
        [-41.5, LINE - CUT],
    ];
    kit.solid(&plan);
    kit.body.extrude(&plan, 0.0, 5.3, RED_BRICK, FLAT_ROOF);
    bands(&mut kit.body, &plan, [5.0, TOP], 0.3, 0.0, RED_BRICK);
    for (y, depth) in [
        ([4.35, 4.45], 0.12),
        ([4.95, 5.05], 0.42),
        ([5.7, 5.82], 0.4),
    ] {
        bands(&mut kit.fine, &plan, y, depth, -0.05, RED_TRIM);
    }
    let diagonal = CUT * 2.0_f64.sqrt();
    let avenue = front(-41.5 + CUT, LINE);
    let central = Face {
        left: [-41.5, -12.3],
        facing: WEST,
    };
    let corner = Face {
        left: [-41.5, LINE - CUT],
        facing: 225.0,
    };
    // The corbels, a course of teeth under the string.
    for (face, length) in [(avenue, 5.9), (central, 10.1), (corner, diagonal)] {
        let teeth: Vec<_> = (0..(length / 0.36) as u32)
            .map(|k| 0.2 + 0.36 * f64::from(k))
            .map(|x| [[x, 4.72], [x, 4.88]])
            .collect();
        let at = face.p(0.0, 0.0, 0.03);
        kit.fine.strokes(at, face.facing, &teeth, 0.17, DARK_BRICK);
    }
    let look = [OFFICE, BOTTLE, RED_TRIM];
    for (face, x) in [(avenue, 3.1), (central, 3.1), (central, 7.4)] {
        face.arched(kit, [x, 1.1, 2.95], [2.5, 0.6, 0.32], 3, look);
        // The blinds, down behind the lower lights.
        let at = face.p(x, 0.0, 0.03);
        let slats: Vec<_> = (0..9)
            .map(|k| 1.3 + 0.18 * f64::from(k))
            .map(|y| [[-1.1, y], [1.1, y]])
            .collect();
        kit.fine.strokes(at, face.facing, &slats, 0.07, BLINDS);
        let sill = [x - 1.5, x + 1.5];
        face.block(&mut kit.fine, sill, [0.95, 1.1], [-0.1, 0.1], RED_TRIM);
    }
    let x = diagonal / 2.0;
    corner.arched(kit, [x, 0.0, 2.6], [1.1, 0.35, 0.28], 1, look);
    let leaf = [x - 0.42, x + 0.42];
    corner.block(&mut kit.fine, leaf, [0.05, 1.1], [-0.1, 0.06], BOTTLE);
    kit.fine.door_drawn(corner.p(x, 0.0, 0.1), 225.0, 1.1);
    for side in [-0.95, 0.95] {
        let [gx, y, gz] = corner.p(x + side, 2.1, 0.15);
        let globe = [[0.0, y], [0.13, y + 0.1], [0.13, y + 0.2], [0.0, y + 0.3]];
        kit.fine.turned([gx, gz], &globe, 6, 0.0, WHITE);
    }
}

/// The one-storey shops: the cafe and its porch of green posts, a plain
/// pair of shops, and the workshops behind the bank and past the shop house.
fn low_shops(kit: &mut Kit) {
    let behind = [
        [-41.5, -27.5],
        [-10.0, -27.5],
        [-10.0, -14.0],
        [-41.5, -14.0],
    ];
    shell(kit, &behind, [3.2, 4.2, 4.7], GREY);
    let central = Face {
        left: [-41.5, -27.5],
        facing: WEST,
    };
    central.shop(kit, [1.0, 12.5], [0.7, 2.9], [4, 1], [SHOP, BLACK, GREY]);

    let cafe = [[-33.0, -14.0], [-20.5, -14.0], [-20.5, -2.6], [-33.0, -2.6]];
    shell(kit, &cafe, [3.6, 3.8, 4.4], YELLOW);
    let face = front(-33.0, -2.6);
    face.shop(
        kit,
        [0.5, 12.0],
        [0.6, 2.8],
        [5, 2],
        [DINING, BOTTLE, YELLOW],
    );
    let porch = front(-33.0, 0.0);
    let b = &mut kit.body;
    porch.block(b, [0.0, 12.5], [2.75, 3.0], [-2.7, 0.35], BOTTLE);
    porch.block(b, [0.0, 12.5], [2.95, 4.3], [-0.3, 0.15], YELLOW);
    let posts: Vec<_> = (0..5)
        .map(|k| porch.p(0.4 + 2.92 * f64::from(k), 0.0, -0.1))
        .map(|[x, _, z]| [x, z])
        .collect();
    kit.body.columns(&posts, 0.2, 0.0, 2.8, BOTTLE);
    kit.posts(&posts, 0.15);
    name(&mut kit.fine, porch, 6.2, 3.4, "CAFE", BOTTLE);

    let pair = [[-20.5, -14.0], [-3.0, -14.0], [-3.0, 0.2], [-20.5, 0.2]];
    shell(kit, &pair, [3.25, 3.8, 4.5], GREY);
    let face = front(-20.5, 0.2);
    face.shop(
        kit,
        [0.6, 8.0],
        [0.6, 2.8],
        [3, 1],
        [SHOP, BLACK, OLD_BRICK],
    );
    face.shop(kit, [9.4, 16.8], [0.6, 2.8], [3, 1], [SHOP, WHITE, GREY]);
    let s = &mut kit.fine;
    face.awning(s, [0.4, 8.2], [2.6, 3.2], 1.2, BLACK);
    name(s, face, 4.3, 3.5, "SHOES", BLACK);
    name(s, face, 13.1, 3.5, "GIFTS", BLACK);

    let past = [[9.5, -12.0], [22.5, -12.0], [22.5, -0.1], [9.5, -0.1]];
    shell(kit, &past, [2.95, 3.3, 3.9], BUFF);
    let face = front(9.5, -0.1);
    face.shop(kit, [0.7, 12.3], [0.6, 2.7], [5, 2], [DINING, BROWN, BUFF]);
    name(&mut kit.fine, face, 6.5, 3.15, "TAVERN", BROWN);
}

/// The shop house: a gabled house of two storeys behind a front that rises
/// in steps and curves to a round head, with two bay windows upstairs.
fn shop_house(kit: &mut Kit) {
    const WIDE: f64 = 12.5;
    const LINE: f64 = 0.6;
    let middle = WIDE / 2.0;
    let plan = [[-3.0, -15.0], [9.5, -15.0], [9.5, LINE], [-3.0, LINE]];
    kit.solid(&plan);
    let size = [15.4, WIDE - 0.2];
    kit.body
        .gabled([-3.0 + middle, -7.3], size, 0.0, [7.6, 10.0], BUFF, RUST);
    let face = front(-3.0, LINE);
    // Its right half from the crown down, and the left half mirrored.
    let half = [
        [0.6, 10.3],
        [1.2, 10.12],
        [1.8, 9.8],
        [2.75, 9.8],
        [2.8, 9.45],
        [3.3, 9.3],
        [4.0, 8.85],
        [4.6, 8.55],
        [5.05, 8.45],
        [5.1, 8.16],
        [6.25, 8.1],
    ];
    let mut outline = vec![[-middle, -0.8], [middle, -0.8]];
    let mirrored = half.map(|[u, v]| [-u, v]);
    outline.extend(half.iter().rev());
    outline.push([0.0, 10.4]);
    outline.extend(mirrored);
    kit.body
        .upright(&outline, face.p(middle, 0.0, 0.0), SOUTH, 0.4, BUFF);
    let rim: Vec<_> = outline[2..].windows(2).map(|w| [w[0], w[1]]).collect();
    let at = face.p(middle, -0.08, 0.22);
    let face = front(-3.0, LINE + 0.2);
    kit.fine.strokes(at, SOUTH, &rim, 0.2, WHITE);
    kit.fine
        .disc(face.p(middle, 8.75, 0.03), SOUTH, 0.38, 0.1, BLACK);
    face.window(kit, [middle, 4.7], [0.95, 1.9], [1, 2], [ROOMS, WHITE]);
    // The two bays, canted at their sides.
    for x in [2.5, WIDE - 2.5] {
        let corners = [(-1.25, -0.1), (1.25, -0.1), (0.8, 0.7), (-0.8, 0.7)];
        let plan: Vec<_> = corners
            .map(|(u, out)| face.p(x + u, 0.0, out))
            .map(|[x, _, z]| [x, z])
            .to_vec();
        let b = &mut kit.body;
        b.extrude(&plan, 4.1, 7.1, BUFF, WHITE);
        bands(&mut kit.fine, &plan, [6.95, 7.2], 0.3, -0.1, WHITE);
        bands(&mut kit.fine, &plan, [4.55, 4.65], 0.16, -0.05, WHITE);
        let light = [ROOMS, WHITE];
        let pane = Face {
            left: [face.left[0] + x, face.left[1] + 0.7],
            facing: SOUTH,
        };
        pane.window(kit, [0.0, 4.7], [1.3, 2.1], [2, 2], light);
        for (side, facing) in [(-1.0, 209.0), (1.0, 151.0)] {
            let [px, _, pz] = face.p(x + side * 1.0, 0.0, 0.34);
            let cheek = Face {
                left: [px, pz],
                facing,
            };
            cheek.window(kit, [0.0, 4.7], [0.6, 2.1], [1, 2], light);
        }
    }
    let s = &mut kit.fine;
    face.block(s, [0.0, WIDE], [3.55, 3.85], [-0.1, 0.15], WHITE);
    for x in [[0.0, 0.45], [6.0, 6.5], [WIDE - 0.45, WIDE]] {
        face.block(s, x, [0.0, 3.6], [-0.1, 0.12], WHITE);
    }
    face.block(s, [0.9, 5.4], [2.85, 3.5], [-0.1, 0.15], WHITE);
    face.block(s, [6.8, 11.6], [2.85, 3.5], [-0.1, 0.15], WHITE);
    name(s, face, 3.15, 2.97, "FABRICS", BLACK);
    name(s, face, 9.2, 2.97, "FURNITURE", BLACK);
    face.shop(
        kit,
        [0.6, 5.9],
        [0.5, 2.75],
        [3, 2],
        [SHOP, BLACK, OLD_BRICK],
    );
    face.shop(
        kit,
        [6.6, 11.9],
        [0.5, 2.75],
        [3, 1],
        [SHOP, BLACK, OLD_BRICK],
    );
}

/// The building with the tower: shops between brick piers under a tiled
/// skirt, offices over them under rust awnings, and at the corner by the
/// tracks the square tower, three blind arches a side under a hipped roof.
fn tower_block(kit: &mut Kit) {
    const TOP: f64 = 8.6;
    let plan = [[22.5, -18.5], [43.0, -18.5], [43.0, 0.3], [22.5, 0.3]];
    let rear = [[23.0, -25.5], [43.0, -25.5], [43.0, -18.4], [23.0, -18.4]];
    shell(kit, &rear, [2.8, 3.0, 3.5], MAUVE);
    kit.solid(&plan);
    let b = &mut kit.body;
    b.extrude(&plan, 0.0, 7.8, MAUVE, FLAT_ROOF);
    bands(b, &plan, [7.6, TOP], 0.35, 0.0, MAUVE);
    bands(
        &mut kit.fine,
        &plan,
        [TOP - 0.05, TOP + 0.1],
        0.5,
        -0.1,
        RUST_CLOTH,
    );
    let tower = rect([39.7, -3.0], [7.3, 7.3], 0.0);
    b.extrude(&tower, 3.5, 8.8, MAUVE, FLAT_ROOF);
    b.roof(
        [39.7, -3.0],
        [9.2, 9.2],
        0.0,
        [8.75, 11.5],
        true,
        [RUST, BROWN],
    );
    let avenue = front(22.5, 0.3);
    let tracks = Face {
        left: [43.0, 0.3],
        facing: EAST,
    };
    for (face, length) in [(avenue, 20.5), (tracks, 18.8)] {
        // Brick piers and timber windows at the street.
        let bays = 4;
        let bay = length / f64::from(bays);
        for k in 0..=bays {
            let x = (bay * f64::from(k)).clamp(0.5, length - 0.5);
            let pier = [x - 0.5, x + 0.5];
            face.block(&mut kit.body, pier, [0.0, 3.3], [-0.1, 0.25], OLD_BRICK);
        }
        for k in 0..bays {
            let x = bay * f64::from(k);
            let door = if k == 2 { 1 } else { 9 };
            let look = [SHOP, TIMBER, OLD_BRICK];
            face.shop(kit, [x + 1.0, x + bay - 0.7], [0.6, 3.1], [3, door], look);
        }
        // The tiled skirt between the storeys.
        let [px, _, pz] = face.p(length / 2.0, 0.0, 0.65);
        let skirt = rect([px, pz], [1.4, length + 1.6], face.facing);
        kit.body
            .slab(&skirt, [3.3, 3.95], face.facing + 180.0, 0.14, RUST);
    }
    // Offices over the skirt, clear of the tower's own.
    let offices = [OFFICE, TIMBER];
    for (face, xs) in [
        (avenue, &[3.0, 5.6, 8.2, 10.8][..]),
        (tracks, &[8.6, 10.7, 12.8, 14.9][..]),
    ] {
        for &x in xs {
            face.window(kit, [x, 4.8], [1.5, 1.2], [2, 1], offices);
        }
        let run = [xs[0] - 1.1, xs[3] + 1.1];
        face.awning(&mut kit.fine, run, [6.15, 6.75], 0.8, RUST_CLOTH);
    }
    // The pier at each far end, with two round heads.
    for (face, x) in [(avenue, 0.9), (tracks, 17.4)] {
        let shape = arch(1.3, [3.6, 8.9], 0.65);
        for u in [-0.7, 0.7] {
            let at = face.p(x + u, 0.0, 0.0);
            kit.body.upright(&shape, at, face.facing, 0.5, MAUVE);
        }
    }
    let north = Face {
        left: [43.35, -6.65],
        facing: 0.0,
    };
    for (left, facing) in [
        ([36.05, 0.65], SOUTH),
        ([43.35, 0.65], EAST),
        (north.left, north.facing),
        ([36.05, -6.65], WEST),
    ] {
        let face = Face { left, facing };
        let s = &mut kit.fine;
        for (x, tall) in [(2.2, 7.95), (3.65, 8.1), (5.1, 7.95)] {
            let shape = arch(0.85, [7.35, tall], 0.42);
            s.pane(&shape, face.p(x, 0.0, 0.03), facing, CAP);
        }
        face.block(s, [0.9, 6.4], [7.0, 7.3], [-0.1, 0.12], OLD_BRICK);
        if facing == SOUTH || facing == EAST {
            face.window(kit, [3.65, 4.8], [2.6, 1.2], [3, 1], offices);
            face.awning(&mut kit.fine, [2.0, 5.3], [6.15, 6.75], 0.8, RUST_CLOTH);
        }
    }
}

/// The gateway sign: CAMPBELL along an iron arch that curls at its feet,
/// over HISTORIC DOWNTOWN on a low brick wall between two piers. It looks
/// down the avenue at the traffic from the freeway.
fn gateway(kit: &mut Kit) {
    const FACING: f64 = 124.0;
    const HALF: f64 = 2.7;
    const INNER: f64 = 1.6;
    const OUTER: f64 = 2.0;
    // From the wall's middle.
    let face = Face {
        left: [0.0, 0.0],
        facing: FACING,
    };
    let b = &mut kit.body;
    face.block(b, [-HALF, HALF], [0.0, 1.15], [-0.25, 0.25], OLD_BRICK);
    face.block(b, [-HALF, HALF], [1.15, 1.27], [-0.3, 0.3], CAP);
    for x in [-HALF - 0.45, HALF + 0.45] {
        face.block(
            b,
            [x - 0.45, x + 0.45],
            [0.0, 1.45],
            [-0.45, 0.45],
            OLD_BRICK,
        );
        let [px, _, pz] = face.p(x, 0.0, 0.0);
        b.roof(
            [px, pz],
            [1.06, 1.06],
            FACING,
            [1.42, 1.66],
            true,
            [CAP, CAP],
        );
    }
    kit.solid(&rect([0.0, 0.0], [2.0 * HALF + 1.8, 0.9], FACING + 90.0));
    let s = &mut kit.signature;
    let at = face.p(0.0, 0.42, 0.27);
    s.weighted_letters(at, FACING, "HISTORIC DOWNTOWN", 0.35, 0.16, BLACK);
    // The arch: two rails on one bend, the letters between, and a curl at
    // each foot.
    let on = |angle: f64, radius: f64| {
        let (sin, cos) = angle.to_radians().sin_cos();
        [radius * sin, 0.95 + radius * cos * 0.83]
    };
    let mut lines = Vec::new();
    for radius in [INNER, OUTER] {
        let rail: Vec<_> = (-7..=7).map(|k| on(f64::from(k) * 10.0, radius)).collect();
        lines.extend(rail.windows(2).map(|w| [w[0], w[1]]));
    }
    for side in [-1.0, 1.0] {
        let foot = [
            on(70.0, OUTER),
            [2.1, 1.36],
            [2.35, 1.3],
            [2.5, 1.42],
            [2.42, 1.6],
            [2.26, 1.54],
        ];
        let foot = foot.map(|[u, v]| [u * side, v]);
        lines.extend(foot.windows(2).map(|w| [w[0], w[1]]));
        lines.push([on(70.0 * side, INNER), foot[1]]);
    }
    // The round at the crown, with the water tower in it.
    let crown = on(0.0, OUTER)[1] + 0.26;
    let round: Vec<_> = (0..=10)
        .map(|k| (f64::from(k) * 36.0).to_radians())
        .map(|a| [0.3 * a.sin(), crown + 0.3 * a.cos()])
        .collect();
    lines.extend(round.windows(2).map(|w| [w[0], w[1]]));
    lines.push([[-0.12, crown - 0.2], [-0.04, crown + 0.02]]);
    lines.push([[0.12, crown - 0.2], [0.04, crown + 0.02]]);
    let letters: Vec<Letter> = "CAMPBELL"
        .chars()
        .enumerate()
        .map(|(k, c)| {
            let lean = 15.0 * (k as f64 - 3.5);
            Letter {
                c,
                foot: on(lean, INNER + 0.06),
                lean,
                height: 0.26,
                stretch: 1.0,
            }
        })
        .collect();
    let back: Vec<_> = lines.iter().map(|l| l.map(|[u, v]| [-u, v])).collect();
    s.strokes(face.p(0.0, 0.0, 0.02), FACING, &lines, 0.07, STEEL);
    s.strokes(face.p(0.0, 0.0, -0.02), FACING + 180.0, &back, 0.07, STEEL);
    lettering(s, face.p(0.0, 0.0, 0.03), FACING, &letters, 0.05, STEEL);
    let tank = dir(FACING) * 0.03;
    let disc = [tank.x, crown + 0.08, tank.y];
    s.disc(disc, FACING, 0.1, 0.06, STEEL);
}
