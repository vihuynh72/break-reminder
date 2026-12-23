//! The Grad, San Carlos Street between 2nd and 3rd: a U of student flats of
//! 19 floors, its sides white and slate grids over blue glass. The corner at
//! 3rd Street is a box of glass between white shelves over a white canopy,
//! with a terracotta strip beside it, and the U's two ends are white walls
//! split by a slot with a terracotta strip and grey louvres.
//!
//! Sources: the outline is OpenStreetMap's (ways 496389304 and 1526217009;
//! © OpenStreetMap contributors, ODbL), simplified to half a meter; the
//! height is from Wikipedia's list of the city's tallest buildings. The rest
//! is by eye from photographs on Wikimedia Commons, for shape and color
//! only: they show 3rd Street and its corners, which 2nd Street repeats.
//! How wide the U's arms are and how deep its court is are read from one.

use super::kit::{dir, Finish, Kit};
use super::tower::{
    entrance, mirror, walls, windows, Grid, Tower, DARK, GLASS_RAIL, LOBBY, ROOF, SHOP, WHITE,
};
use super::{Landmark, Replace};
use bevy::math::DVec2;

pub const THE_GRAD: Landmark = Landmark {
    name: "The Grad",
    at: (37.3319, -121.8852),
    replaces: &[Replace::Named("The Grad")],
    bounds: [[-61.0, -1.5, -51.0], [53.0, 67.0, 56.0]],
    build,
};

/// The canopy's top, where the floors start, and the top of the walls.
const FROM: f64 = 7.4;
const FLOORS: usize = 17;
const FLOOR: f64 = 3.14;
const TOP: f64 = 61.6;

const BLUE: u32 = 0x5B87B4;
const SLATE: Finish = Finish::Paint(0x4A566C, 0.7, 0.0);
const SPANDREL: Finish = Finish::Paint(0xC4CCD2, 0.6, 0.0);
const TERRACOTTA: Finish = Finish::Paint(0xB4562F, 0.7, 0.0);
const STONE: Finish = Finish::Panels {
    rgb: 0x44474D,
    size: [1.6, 0.8],
    joint: 0.03,
    tone: 0.3,
};
const PANELS: Finish = Finish::Panels {
    rgb: 0xE9EBEB,
    size: [3.4, 3.14],
    joint: 0.05,
    tone: 0.12,
};

/// From the south corner of the site, `u` along its south-east side and `v`
/// back to San Carlos Street.
fn at([u, v]: [f64; 2]) -> [f64; 2] {
    const ALONG: f64 = 58.8;
    let p = DVec2::new(-22.7, 52.8) + dir(ALONG) * u + dir(ALONG - 90.0) * v;
    p.to_array()
}

fn build(kit: &mut Kit) {
    let site = [[0.0, 0.0], [83.3, 0.0], [83.3, 67.0], [0.0, 67.0]].map(at);
    kit.solid(&site);
    kit.body.extrude(&site, 0.0, FROM, STONE, ROOF);
    for (k, wall) in walls(&site).enumerate() {
        // The south-east side is a blank wall to its neighbour.
        if k > 0 {
            windows(&mut kit.fine, wall, [0.3, 5.4], [5.2, 6.4], SHOP);
        }
    }

    // A U open to the south-east over a court on the podium.
    let plan = [
        [0.0, 0.0],
        [24.0, 0.0],
        [24.0, 45.0],
        [61.0, 45.0],
        [61.0, 0.0],
        [83.3, 0.0],
        [83.3, 67.0],
        [0.0, 67.0],
    ]
    .map(at);
    let tower = Tower {
        plan: &plan,
        from: FROM,
        floors: FLOORS,
        floor: FLOOR,
        top: TOP,
        walls: mirror(BLUE, FLOOR, FROM),
        slab: WHITE,
        rail: GLASS_RAIL,
        lining: WHITE,
        frame: Some((
            Finish::Ink {
                rgb: 0xDCE2E6,
                under: BLUE,
                rough: 0.6,
                metal: 0.0,
            },
            [0.3, 0.1, 1.6],
        )),
        bays: &[],
    };
    tower.build(kit);
    let white = Grid {
        every: 1,
        band: WHITE,
        pier: WHITE,
        sill: SPANDREL,
    };
    let slate = Grid {
        every: 1,
        band: SLATE,
        pier: SLATE,
        sill: SLATE,
    };
    // 3rd Street from its south end, San Carlos Street from 3rd Street, and
    // 2nd Street: what stands between the grids is bare glass.
    for (side, along, grid) in [
        (5, [8.0, 22.0], &white),
        (5, [24.5, 41.5], &slate),
        (5, [44.0, 58.0], &white),
        (6, [12.8, 28.0], &slate),
        (6, [34.5, 82.0], &white),
        (7, [1.0, 22.0], &white),
        (7, [24.5, 41.5], &slate),
        (7, [44.0, 58.0], &white),
    ] {
        let [a, b, ..] = tower.block(side, along, 0.0);
        grid.on(kit, [a, b], [FROM, TOP], [FLOOR, 2.8]);
    }
    ends(kit, &tower);
    corner(kit, &tower);

    // White roofs that oversail 3rd Street, and the penthouse behind them.
    let roof = [[60.0, 12.0], [85.0, 12.0], [85.0, 30.0], [60.0, 30.0]].map(at);
    kit.body.extrude(&roof, TOP + 3.0, TOP + 3.7, WHITE, WHITE);
    let plant = [[63.0, 14.0], [81.0, 14.0], [81.0, 28.0], [63.0, 28.0]].map(at);
    kit.body.extrude(&plant, TOP, TOP + 3.0, tower.walls, ROOF);
    let penthouse = [[26.0, 49.0], [48.0, 49.0], [48.0, 64.0], [26.0, 64.0]].map(at);
    kit.body.extrude(&penthouse, TOP, TOP + 4.4, PANELS, ROOF);
}

/// The two ends to the south-east: white walls either side of a slot of
/// windows, with louvres across it every other floor. The 3rd Street end
/// leaves its corner glass, with white shelves round it.
fn ends(kit: &mut Kit, tower: &Tower) {
    let louvres = Finish::Slats(0x8E9694, 0.5, 0.3);
    for (side, end) in [(0, 24.0), (4, 15.4)] {
        for (along, foot) in [
            ([0.0, 3.4], FROM),
            ([8.8, end], FROM),
            ([3.4, 8.8], TOP - 4.0),
        ] {
            let wall = tower.block(side, along, -0.7);
            kit.body.extrude(&wall, foot, TOP, PANELS, WHITE);
        }
        let strip = tower.block(side, [6.7, 7.5], -0.4);
        kit.signature
            .extrude(&strip, FROM, TOP - 4.0, TERRACOTTA, TERRACOTTA);
        for k in 0..8 {
            let y = FROM + 4.2 + 2.0 * FLOOR * f64::from(k);
            let shade = tower.block(side, [3.1, 9.1], -1.3);
            kit.body.extrude(&shade, y, y + 1.3, louvres, louvres);
        }
        // Dark stone under it, taller than the canopies on the streets.
        let foot = tower.block(side, [0.0, end], -0.9);
        kit.body.extrude(&foot, 0.0, 11.6, STONE, STONE);
    }
    shelves(kit, tower, (4, [15.4, 23.2]), (5, [0.0, 7.6]));
}

/// White shelves round a glass corner on every other floor, from one side
/// to the next.
fn shelves(kit: &mut Kit, tower: &Tower, a: (usize, [f64; 2]), b: (usize, [f64; 2])) {
    for k in 1..=FLOORS / 2 {
        let y = FROM + 2.0 * FLOOR * k as f64;
        for (side, along) in [a, b] {
            let shelf = tower.block(side, along, -0.9);
            kit.body.extrude(&shelf, y - 0.35, y, WHITE, WHITE);
        }
    }
}

/// The corner of 3rd and San Carlos Streets: the lobby under a white canopy
/// round it, the glass box over that and the terracotta strip.
fn corner(kit: &mut Kit, tower: &Tower) {
    shelves(kit, tower, (5, [59.4, 67.9]), (6, [-0.9, 11.0]));
    let strip = tower.block(6, [11.0, 12.6], -0.6);
    kit.body.extrude(&strip, 0.0, TOP + 0.4, TERRACOTTA, WHITE);
    for (side, along, out) in [
        (5, [30.0, 69.2], 2.2),
        (6, [-2.2, 20.0], 2.2),
        (6, [20.0, 83.3], 0.8),
        (5, [7.6, 30.0], 0.8),
    ] {
        let canopy = tower.block(side, along, -out);
        kit.body.extrude(&canopy, 6.0, FROM, WHITE, WHITE);
    }
    let [a, b, ..] = tower.block(6, [0.0, 11.0], -0.05);
    windows(&mut kit.fine, [a, b], [0.1, 5.9], [2.0, 2.2], LOBBY);
    entrance(kit, [a, b], 0.6);
    // Terracotta piers by the lobby, and a dark one at the far end.
    for (u, finish) in [(15.0, TERRACOTTA), (18.6, TERRACOTTA), (82.0, DARK)] {
        let pier = tower.block(6, [u, u + 1.0], -0.5);
        kit.body.extrude(&pier, 0.0, 6.0, finish, finish);
    }
}
