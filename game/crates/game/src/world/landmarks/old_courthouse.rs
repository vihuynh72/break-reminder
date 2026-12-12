//! The Old Santa Clara County Courthouse (Levi Goodrich, 1868; rebuilt by
//! Binder and Curtis after the fire of 1931), on North 1st Street facing
//! St. James Park: a square classical block on a plinth, ringed by giant
//! fluted Corinthian columns two floors tall under a white entablature
//! lettered SANTA CLARA COUNTY COURT HOUSE, with the attic floor of 1932 in
//! place of the burnt dome under a low hipped roof of red clay tile and a
//! palmette at each end of its ridge. Its walls are a peach render, its
//! columns, cornices and window surrounds white, and a broad flight of
//! steps climbs to its door from 1st Street.
//!
//! Sources: the plinth is OpenStreetMap's way 158248752 and the walls under
//! the cornice its part 998962129, 22.2 m to the ridge (© OpenStreetMap
//! contributors, ODbL). The Superior Court's history page and the Pacific
//! Coast Architecture Database (building 22419) give the dates, the three
//! floors and the tile roof added in 1932. The heights of the plinth,
//! columns, entablature and attic are by eye from photographs on Wikimedia
//! Commons ("USA-San Jose-Old Santa Clara County Court House" 1, 2, 5 and
//! 9, and "Historic Santa Clara County Superior Courthouse"), measured
//! against the bays between the columns, for shape and color only.

use super::kit::{arch, arch_curve, dir, rect, Finish, Kit, Room, Shapes};
use super::{Landmark, Replace};

pub const OLD_COURTHOUSE: Landmark = Landmark {
    name: "Old Santa Clara County Courthouse",
    // The middle of the walls.
    at: (37.338339, -121.892748),
    replaces: &[Replace::Containing(37.338339, -121.892748)],
    bounds: [[-26.0, -1.5, -26.0], [27.5, 24.0, 26.0]],
    build,
};

/// The peach render of the walls.
const RENDER: Finish = Finish::Stucco(0xD9AE98);
/// White paint on columns, entablature, cornices and window surrounds.
const WHITE: Finish = Finish::Paint(0xEEEAE2, 0.7, 0.0);
/// The granite of the plinth and the steps.
const GRANITE: Finish = Finish::Paint(0xCFCCC6, 0.85, 0.0);
/// Windows, dark from outside, onto the courts' offices.
const GLASS: Finish = Finish::Glass {
    room: Room::Office,
    tint: 0x262A2F,
    floor: 6.5,
    ground: 6.8,
};
/// The front door's dark wood.
const DOOR: Finish = Finish::Paint(0x5A3A26, 0.7, 0.0);
/// Clay tile.
const TILE: Finish = Finish::Tile(0xA8553C);
/// Gilt letters on the frieze.
const GOLD: Finish = Finish::Paint(0xC9A247, 0.35, 0.7);

/// The bearing the front faces, across 1st Street to the park.
const FRONT: f64 = 59.3;
/// Half the plinth, the column lines, the walls and the attic: [toward
/// the front, toward St. James Street].
const PLINTH: [f64; 2] = [17.95, 16.4];
const COLUMNS: [f64; 2] = [16.25, 14.75];
const WALLS: [f64; 2] = [15.25, 13.75];
const ATTIC: [f64; 2] = [15.95, 14.45];
/// The entablature reaches as far out as the capitals' abaci, the cornice
/// 0.4 m further.
const ENTABLATURE: [f64; 2] = [17.15, 15.65];
const CORNICE: [f64; 2] = [17.55, 16.05];

/// Heights: the top of the plinth, the foot of the capitals, the top of
/// the columns, of the architrave and frieze, of the cornice, of the attic
/// and its cornice, and the roof's ridge.
const FLOOR: f64 = 2.0;
const CAPITAL: f64 = 12.4;
const ABACUS: f64 = 13.3;
const COLUMN_TOP: f64 = 13.6;
const FRIEZE: f64 = 15.6;
const CORNICE_TOP: f64 = 16.2;
const ATTIC_TOP: f64 = 19.0;
const EAVE: f64 = 19.4;
const RIDGE: f64 = 22.2;
/// The columns' shafts, and the bells of the capitals at their top.
const SHAFT: f64 = 1.2;
const BELL: f64 = 1.7;

/// The point `u` m toward the front and `v` m toward St. James Street from
/// the middle.
fn at(u: f64, v: f64) -> [f64; 2] {
    let p = dir(FRONT) * u + dir(FRONT - 90.0) * v;
    [p.x, p.y]
}

/// The rectangle reaching `half` each way from the middle, squared to the
/// building.
fn square([u, v]: [f64; 2]) -> Vec<[f64; 2]> {
    rect([0.0, 0.0], [2.0 * u, 2.0 * v], FRONT)
}

/// The four faces: the bearing each faces, how far its column line runs
/// each way along it, and how far out its wall and its attic stand from
/// the middle.
fn faces() -> [(f64, f64, f64, f64); 4] {
    let [cu, cv] = COLUMNS;
    let [wu, wv] = WALLS;
    let [au, av] = ATTIC;
    [
        (FRONT, cv, wu, au),
        (FRONT - 90.0, cu, wv, av),
        (FRONT + 180.0, cv, wu, au),
        (FRONT + 90.0, cu, wv, av),
    ]
}

/// The point `along` m to the right, seen from in front, and `out` m out
/// from the middle on a face facing `facing`.
fn on(facing: f64, along: f64, out: f64) -> [f64; 2] {
    let p = dir(facing) * out + dir(facing - 90.0) * along;
    [p.x, p.y]
}

/// Where the columns stand on a face whose column line runs `half` m each
/// way from its middle: eight, the end ones at the corners.
fn stations(half: f64) -> impl Iterator<Item = f64> {
    (0..8).map(move |k| -half + 2.0 * half * f64::from(k) / 7.0)
}

fn build(kit: &mut Kit) {
    body(kit);
    columns(kit);
    windows(kit);
    steps(kit);
    kit.solid(&square(PLINTH));
}

/// The plinth, the walls, the entablature with its lettered frieze and
/// cornice, the attic and the hipped tile roof with its palmettes.
fn body(kit: &mut Kit) {
    let b = &mut kit.body;
    b.extrude(&square(PLINTH), 0.0, FLOOR, GRANITE, GRANITE);
    b.extrude(&square(WALLS), FLOOR - 0.1, CORNICE_TOP, RENDER, RENDER);
    b.extrude(&square(ENTABLATURE), COLUMN_TOP, FRIEZE, WHITE, WHITE);
    b.extrude(&square(CORNICE), FRIEZE, CORNICE_TOP, WHITE, WHITE);
    b.extrude(&square(ATTIC), CORNICE_TOP - 0.1, ATTIC_TOP, RENDER, RENDER);
    let lid = [ATTIC[0] + 0.25, ATTIC[1] + 0.25];
    b.extrude(&square(lid), ATTIC_TOP, EAVE, WHITE, WHITE);
    let (u, v) = (2.0 * ATTIC[0] + 1.2, 2.0 * ATTIC[1] + 1.2);
    b.roof(
        [0.0, 0.0],
        [u, v],
        FRONT,
        [EAVE - 0.05, RIDGE],
        true,
        [TILE, WHITE],
    );
    // A palmette at each end of the short ridge, its face to the sides.
    let run = (u - v) / 2.0;
    for end in [-1.0, 1.0] {
        let [x, z] = at(end * run, 0.0);
        let fan = arch(1.3, [RIDGE - 0.6, RIDGE - 0.1], 0.65);
        kit.fine
            .upright(&fan, [x, 0.0, z], FRONT - 90.0, 0.2, WHITE);
    }
    let [x, z] = on(FRONT, 0.0, ENTABLATURE[0] + 0.01);
    kit.fine.letters(
        [x, 14.45, z],
        FRONT,
        "SANTA  CLARA  COUNTY  COURT  HOUSE",
        0.62,
        GOLD,
    );
}

/// The columns all round on their square bases, with bell capitals under
/// square abaci.
fn columns(kit: &mut Kit) {
    let [cu, cv] = COLUMNS;
    let mut points: Vec<[f64; 2]> = Vec::new();
    for v in stations(cv) {
        points.push(at(cu, v));
        points.push(at(-cu, v));
    }
    for u in stations(cu).skip(1).take(6) {
        points.push(at(u, cv));
        points.push(at(u, -cv));
    }
    let b = &mut kit.body;
    b.columns(&points, SHAFT, FLOOR + 0.4, CAPITAL, WHITE);
    for &p in &points {
        b.frustum(
            p,
            [SHAFT / 2.0, BELL / 2.0],
            [CAPITAL - 0.05, ABACUS],
            8,
            [WHITE, WHITE],
        );
        b.extrude(
            &rect(p, [1.7, 1.7], FRONT),
            ABACUS - 0.05,
            COLUMN_TOP,
            WHITE,
            WHITE,
        );
        kit.fine.extrude(
            &rect(p, [1.5, 1.5], FRONT),
            FLOOR - 0.05,
            FLOOR + 0.45,
            WHITE,
            WHITE,
        );
    }
}

/// The surround of an upper window, under its pediment.
const PEDIMENT: [[f64; 2]; 7] = [
    [-0.95, 7.7],
    [0.95, 7.7],
    [0.95, 11.45],
    [1.15, 11.45],
    [0.0, 12.35],
    [-1.15, 11.45],
    [-0.95, 11.45],
];

/// Two tall windows in each bay between the columns, the lower under a
/// segmental hood and the upper under a pediment, the door in the middle
/// of the front, and a square window over each bay in the attic. The back,
/// a few meters from the newer courthouse, has none.
fn windows(kit: &mut Kit) {
    let mut hood = vec![[0.95, 2.35]];
    hood.extend(arch_curve(1.9, [6.05, 0.6], 3).into_iter().rev());
    hood.push([-0.95, 2.35]);
    let f = &mut kit.fine;
    for (facing, half, wall, attic) in faces() {
        if facing == FRONT + 180.0 {
            continue;
        }
        let columns: Vec<f64> = stations(half).collect();
        for pair in columns.windows(2) {
            let along = (pair[0] + pair[1]) / 2.0;
            let c = on(facing, along, wall);
            if facing == FRONT && along.abs() < 0.1 {
                door(f, c);
            } else {
                opening(f, facing, c, &hood, [1.1, 2.65, 5.65]);
            }
            opening(f, facing, c, &PEDIMENT, [1.1, 8.05, 11.05]);
            let frame = rect([0.0, 17.6], [1.4, 1.7], 90.0);
            opening(
                f,
                facing,
                on(facing, along, attic),
                &frame,
                [1.0, 16.95, 18.25],
            );
        }
    }
}

/// A white surround `outline` of `[u, v]` standing out of a wall facing
/// `facing` at `c`, with dark glass `[width, sill, head]` in front of it.
fn opening(shapes: &mut Shapes, facing: f64, c: [f64; 2], outline: &[[f64; 2]], glass: [f64; 3]) {
    let [width, sill, head] = glass;
    let out = |d: f64| {
        let p = dir(facing) * d;
        [c[0] + p.x, 0.0, c[1] + p.y]
    };
    shapes.upright(outline, out(0.1), facing, 0.3, WHITE);
    let pane = rect([0.0, (sill + head) / 2.0], [width, head - sill], 90.0);
    shapes.upright(&pane, out(0.1), facing, 0.34, GLASS);
}

/// The front door at `c` under its round-headed surround.
fn door(shapes: &mut Shapes, c: [f64; 2]) {
    let p = dir(FRONT) * 0.1;
    let at = [c[0] + p.x, 0.0, c[1] + p.y];
    shapes.upright(&arch(2.8, [FLOOR, 6.3], 1.4), at, FRONT, 0.3, WHITE);
    let leaves = rect([0.0, (FLOOR + 6.0) / 2.0], [1.9, 6.0 - FLOOR], 90.0);
    shapes.upright(&leaves, at, FRONT, 0.34, DOOR);
}

/// The broad flight up to the front between two low cheek walls; each step
/// reaches to the ground.
fn steps(kit: &mut Kit) {
    const STEPS: usize = 7;
    const TREAD: f64 = 0.62;
    let front = PLINTH[0];
    let b = &mut kit.body;
    for k in 0..STEPS {
        let reach = TREAD * (STEPS - k) as f64;
        let rise = FLOOR * (k + 1) as f64 / STEPS as f64;
        let u = front - 0.5 + reach / 2.0;
        b.extrude(
            &rect(at(u, 0.0), [reach + 0.5, 27.4], FRONT),
            0.0,
            rise,
            GRANITE,
            GRANITE,
        );
    }
    let reach = TREAD * STEPS as f64;
    for side in [-1.0, 1.0] {
        let cheek = rect(at(front + reach / 2.0, side * 14.25), [reach, 1.5], FRONT);
        b.extrude(&cheek, 0.0, FLOOR + 0.3, GRANITE, GRANITE);
    }
    // The flight and its cheeks.
    kit.solid(&rect(at(front + reach / 2.0, 0.0), [reach, 30.0], FRONT));
}
