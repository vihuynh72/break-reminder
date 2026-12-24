//! 360 Residences, South Market and San Salvador Streets: a tower of 23
//! floors whose long sides are pale stone grids over blue glass, the north
//! half on Market Street standing on columns under a wide flat cornice, the
//! south half running down to the street; then a glass bow round the south
//! corner that ends in a stack of curved balconies against a white blade.
//! Its feet are a block of the same stone on grey tile, with a wing to 1st
//! Street under a pent roof.
//!
//! Sources: the outlines and the height are OpenStreetMap's (ways 37919262
//! and 435412645; © OpenStreetMap contributors, ODbL), simplified to half a
//! meter. The rest is by eye from photographs on Wikimedia Commons, for
//! shape and color only.

use super::kit::{Finish, Kit};
use super::tower::{
    balconies, entrance, mirror, strip, wall_pane, walls, windows, Grid, Tower, DARK, GLASS_RAIL,
    LOBBY, RAIL, ROOF, SHOP, WHITE,
};
use super::{Landmark, Replace};

/// Shares its map building with the theatre and the hotel beside it, which
/// go when it does.
pub const RESIDENCES_360: Landmark = Landmark {
    name: "360 Residences",
    at: (37.3305, -121.8871),
    replaces: &[Replace::Named("California Theatre")],
    bounds: [[-36.0, -1.5, -17.0], [65.0, 87.0, 86.0]],
    build,
};

/// The tops of the tiled ground floor and of the podium, where the tower's
/// floors start, and the top of its glass.
const FOOT: f64 = 4.8;
const FROM: f64 = 16.5;
const FLOOR: f64 = 3.35;
const TOP: f64 = 82.0;

const BLUE: u32 = 0x4A8FBA;
const STONE: Finish = Finish::Paint(0xE0D8CB, 0.8, 0.0);
const GREY: Finish = Finish::Paint(0x7E7E86, 0.8, 0.0);
const TILE: Finish = Finish::Panels {
    rgb: 0x8A8B90,
    size: [1.2, 0.6],
    joint: 0.04,
    tone: 0.35,
};

/// Down Market Street, with the way in cut back between the tower's stone
/// and the south corner, then round by San Salvador and 1st Streets.
const PODIUM: [[f64; 2]; 12] = [
    [-33.0, 22.0],
    [1.2, 55.7],
    [2.6, 54.3],
    [7.6, 59.2],
    [6.2, 60.6],
    [29.6, 83.7],
    [46.2, 72.5],
    [24.7, 36.5],
    [61.2, 14.7],
    [44.1, -13.7],
    [6.7, 8.8],
    [-12.6, 9.8],
];
/// The tower's glass: Market Street, the bow, the wall behind the curved
/// balconies, the blade, the south-east tip and the long side to the
/// north-east.
const GLASS: [[f64; 2]; 11] = [
    [-23.0, 22.2],
    [2.5, 54.3],
    [5.0, 58.4],
    [8.2, 62.4],
    [12.0, 65.6],
    [13.4, 63.6],
    [22.6, 67.4],
    [27.6, 66.4],
    [28.2, 60.9],
    [26.6, 54.8],
    [-11.6, 15.4],
];
/// The curved balconies' edge, from the end of the bow to the blade.
const CURVE: [[f64; 2]; 5] = [
    [12.0, 65.6],
    [14.2, 67.3],
    [16.9, 68.5],
    [19.7, 69.1],
    [22.4, 69.0],
];
const BLADE: [[f64; 2]; 4] = [[22.2, 69.2], [28.1, 67.5], [27.9, 66.2], [22.0, 67.9]];
/// The stone's south half on Market Street, out to the podium's face.
const SOUTH_HALF: [[f64; 2]; 4] = [[-11.5, 43.6], [1.0, 55.9], [2.6, 54.2], [-8.4, 40.4]];

/// The stone: pale bands and ends, grey between the windows and under them.
const GRID: Grid = Grid {
    every: 1,
    band: STONE,
    pier: GREY,
    sill: GREY,
};

fn build(kit: &mut Kit) {
    podium(kit);
    let tower = Tower {
        plan: &GLASS,
        from: FROM,
        floors: 19,
        floor: FLOOR,
        top: TOP,
        walls: mirror(BLUE, FLOOR, FROM),
        slab: STONE,
        rail: GLASS_RAIL,
        lining: STONE,
        frame: Some((
            Finish::Ink {
                rgb: 0xC9D6D6,
                under: BLUE,
                rough: 0.5,
                metal: 0.3,
            },
            [0.3, 0.12, 1.7],
        )),
        // Between the two halves of the stone on either long side, and at
        // the south-east tip.
        bays: &[
            balconies(0, [20.0, 23.4], 1.0, 1, 0),
            balconies(8, [2.6, 6.0], 1.4, 1, 0),
            balconies(9, [24.6, 28.0], 0.8, 1, 0),
        ],
    };
    tower.build(kit);
    let level = |k: usize| FROM + k as f64 * FLOOR;
    let on = |side, along| {
        let [p, q, ..] = tower.block(side, along, 0.0);
        [p, q]
    };
    // The north half on Market Street: columns, stone, cornice.
    let north = on(0, [0.0, 20.0]);
    GRID.on(kit, north, [level(1), level(18)], [FLOOR, 2.9]);
    let cornice = strip(north, [-0.6, 20.4], -3.0);
    kit.body
        .extrude(&cornice, level(18), level(18) + 1.2, STONE, WHITE);
    for k in 0..7 {
        let u = 0.4 + 3.2 * f64::from(k);
        kit.body.extrude(
            &strip(north, [u, u + 0.7], -0.7),
            FROM,
            level(1),
            STONE,
            STONE,
        );
    }
    // The south half, from the tiles to a floor under the top, with the
    // grey end it turns to the glass.
    let top = level(18) + 2.6;
    let glass = mirror(BLUE, FLOOR, FROM);
    kit.body.extrude(&SOUTH_HALF, FOOT, top, glass, ROOF);
    let [a, b, c, _] = SOUTH_HALF;
    GRID.on(kit, [a, b], [FROM, level(18)], [FLOOR, 5.8]);
    GRID.on(kit, [a, b], [FOOT, FROM], [3.9, 5.8]);
    let cap = strip([a, b], [0.0, 17.5], -0.42);
    kit.body.extrude(&cap, level(18), top, STONE, WHITE);
    let panels = Finish::Panels {
        rgb: 0xA6A5AA,
        size: [1.2, 0.8],
        joint: 0.04,
        tone: 0.4,
    };
    let end = strip([b, c], [-0.4, 2.3], -0.3);
    kit.body.extrude(&end, FOOT, top, panels, WHITE);
    // The other long side, two halves again.
    for (along, pitch) in [([8.0, 24.6], 5.5), ([28.0, 53.0], 4.2)] {
        GRID.on(kit, on(9, along), [FROM, level(18)], [FLOOR, pitch]);
    }
    // The curved balconies, edged in teal, and the blade they end against.
    let teal = Finish::Paint(0x3F8088, 0.4, 0.1);
    let mut slab = CURVE.to_vec();
    slab.extend([[22.4, 67.2], [13.5, 63.4]]);
    for k in 1..=19 {
        let y = level(k);
        kit.body.extrude(&slab, y - 0.4, y, STONE, STONE);
        for edge in CURVE.windows(2) {
            let edge = [edge[0], edge[1]];
            for (up, finish) in [([y - 0.38, y], teal), ([y, y + RAIL], GLASS_RAIL)] {
                wall_pane(&mut kit.fine, edge, [0.0, 1.0], up, finish);
            }
        }
    }
    let blade = Finish::Panels {
        rgb: 0xE6E0D6,
        size: [3.0, 1.1],
        joint: 0.03,
        tone: 0.3,
    };
    kit.body.extrude(&BLADE, FROM, TOP + 2.0, blade, WHITE);
}

fn podium(kit: &mut Kit) {
    kit.solid(&PODIUM);
    kit.body.extrude(&PODIUM, 0.0, FOOT, TILE, ROOF);
    let glass = mirror(BLUE, 3.9, FOOT);
    kit.body.extrude(&PODIUM, FOOT, FROM, glass, ROOF);
    let sides: Vec<_> = walls(&PODIUM).collect();
    for (k, &wall) in sides.iter().enumerate() {
        // The way in is glass from the ground up.
        match k {
            0..=3 => continue,
            // Two floors of tall glass on 1st Street, over one of stone.
            8 => {
                GRID.on(kit, wall, [FOOT, FOOT + 3.9], [3.9, 6.6]);
                GRID.on(kit, wall, [FOOT + 3.9, FROM], [7.8, 4.1]);
            }
            _ => GRID.on(kit, wall, [FOOT, FROM], [3.9, 6.6]),
        }
        windows(&mut kit.fine, wall, [0.6, 3.9], [4.8, 6.6], SHOP);
    }
    // Shops down Market Street as far as the garage's two mouths.
    let [a, b, ..] = strip(sides[0], [0.0, 30.5], 0.0);
    GRID.on(kit, [a, b], [FOOT, FROM], [3.9, 3.9]);
    windows(&mut kit.fine, [a, b], [0.6, 3.9], [4.8, 6.4], SHOP);
    let dark = mirror(0x1A1D20, 5.0, 5.0);
    for along in [[31.6, 38.0], [39.6, 46.0]] {
        let [p, q, ..] = strip(sides[0], along, 0.0);
        wall_pane(&mut kit.fine, [p, q], [0.0, 1.0], [0.0, 4.0], dark);
    }
    wall_pane(&mut kit.fine, sides[2], [0.0, 1.0], [0.0, FOOT], LOBBY);
    entrance(kit, sides[2], 0.5);
    let canopy = strip(sides[2], [-0.8, 7.8], -3.4);
    kit.body.extrude(&canopy, 4.3, 4.6, GREY, GREY);
    // The wing's pent roof over 1st Street.
    let roof = strip(sides[8], [-0.6, 33.7], -1.8);
    kit.body.extrude(&roof, FROM + 0.7, FROM + 1.1, DARK, DARK);
    let clerestory = strip(sides[8], [0.0, 33.1], 7.0);
    kit.body.extrude(&clerestory, FROM, FROM + 0.8, STONE, ROOF);
}
