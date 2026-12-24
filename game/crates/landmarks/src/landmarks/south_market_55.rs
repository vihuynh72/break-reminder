//! The gold tower at 55 South Market Street, San José (1985), and its low
//! neighbour at 95 South Market: fifteen floors of gold mirror glass with a
//! dark band under the windows of every floor, broken at the four corners
//! by chamfered turrets of plain gold that stand a little proud of the
//! faces and over the roof. Its corner on Market Street opens in a glass
//! lobby two floors tall inside a pale stone portal, with the number 55.
//! A low link joins it to the other, four floors of dark windows in pairs
//! between pale concrete piers under a flat overhanging roof, on a wide
//! podium whose heavy band shades a dark row of shops.
//!
//! Sources: the outlines, addresses and the color of the glass are
//! OpenStreetMap's (ways 39018550 and 39018551; © OpenStreetMap
//! contributors, ODbL), simplified. The plan of the turrets and every
//! height (roof 60.7 m, turrets 61.5 m, plant 64.9 m, the neighbour 22.6 m,
//! link and podium 8.4 m) are measured from the 2020 USGS 3DEP lidar survey
//! of the county. Floors, bands, the lobby and colors are by eye from
//! photographs on Wikimedia Commons, for shape and color only. The sides
//! of the podium away from Market Street are drawn plainly.

use super::kit::{inset, rect, Finish, Kit, Room};
use super::office_walls::Frame;
use super::{Landmark, Replace};

pub const SOUTH_MARKET_55: Landmark = Landmark {
    name: "55 South Market",
    at: (37.33396, -121.89150),
    replaces: &[Replace::Containing(37.33396, -121.89150)],
    bounds: [[-65.0, -1.5, -62.0], [62.0, 66.0, 65.0]],
    build,
};

const GOLD: u32 = 0xD8C272;
const GLASS: Finish = Finish::Glass {
    room: Room::Service,
    tint: GOLD,
    floor: FLOOR as f32,
    ground: FOOT as f32,
};
/// The dark bands, the lines between the panes, and the dark glass and
/// stone of the ground floors.
const BAND: Finish = Finish::Paint(0x191A22, 0.6, 0.0);
const LINE: Finish = Finish::Ink {
    rgb: 0x23242E,
    under: 0x8E7C40,
    rough: 0.6,
    metal: 0.0,
};
const LOBBY: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: 0x4A6A6C,
    floor: 7.0,
    ground: 7.0,
};
const SHOP: Finish = Finish::Glass {
    room: Room::Shop,
    tint: 0x1C2024,
    floor: 5.0,
    ground: 5.0,
};
const BASE: Finish = Finish::Paint(0x4C443F, 0.8, 0.0);
const PORTAL: Finish = Finish::Paint(0xA8A6A2, 0.7, 0.0);
/// The neighbour's concrete and windows.
const CONCRETE: Finish = Finish::Paint(0xC9C2B4, 0.85, 0.0);
/// The podium's band, weathered darker.
const PLINTH: Finish = Finish::Paint(0x968C7E, 0.85, 0.0);
const WINDOW: Finish = Finish::Glass {
    room: Room::Office,
    tint: 0x20262C,
    floor: 3.4,
    ground: PODIUM as f32,
};
const FRAME: Finish = Finish::Paint(0x8E9296, 0.4, 0.5);
const ROOF: Finish = Finish::Deck(1);

/// u runs along Post Street toward Market Street, v along Market Street,
/// south-south-east.
const AXES: Frame = Frame {
    origin: [0.0, 0.0],
    bearing: 59.0,
};

/// The foot of the gold glass, the height of its floors, its roof and the
/// turrets' tops.
const FOOT: f64 = 9.0;
const FLOOR: f64 = 4.0;
const TOP: f64 = 60.7;
const TURRET: f64 = 61.5;
const PODIUM: f64 = 8.4;

/// The faces between the turrets: west and east in u, north and south in v.
const FACES: [[f64; 2]; 2] = [[-28.8, 25.4], [-46.9, -12.4]];
/// The turrets: how far they stand proud and their chamfer.
const PROUD: f64 = 1.1;
const CHAMFER: f64 = 1.6;
/// Their widths along the long and the short faces.
const WIDE: [f64; 2] = [5.6, 4.6];

fn build(kit: &mut Kit) {
    tower(kit);
    lobby(kit);
    neighbour(kit);
}

fn tower(kit: &mut Kit) {
    let [[west, east], [north, south]] = FACES;
    let b = &mut kit.body;
    b.extrude(&AXES.block(FACES[0], FACES[1]), FOOT, TOP, GLASS, ROOF);
    // A dark soffit where the glass overhangs its foot.
    b.extrude(
        &AXES.block(FACES[0], FACES[1]),
        FOOT - 0.3,
        FOOT + 0.1,
        BAND,
        BAND,
    );
    b.extrude(
        &AXES.block([-25.0, 15.5], [-34.6, -24.9]),
        TOP,
        64.9,
        BASE,
        ROOF,
    );
    b.extrude(
        &AXES.block([-13.8, 13.8], [-42.5, -34.7]),
        TOP,
        63.6,
        BASE,
        ROOF,
    );

    let floors: Vec<f64> = (1..=13).map(|k| FOOT + FLOOR * k as f64).collect();
    // The turrets, clockwise from the north-west: each corner's plan, its
    // three faces outward.
    for (su, sv) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let u = if su < 0.0 { west } else { east };
        let v = if sv < 0.0 { north } else { south };
        let corner = |along: f64, across: f64| [u + su * along, v + sv * across];
        let mut p = [
            corner(-WIDE[0], -0.4),
            corner(-WIDE[0] + 0.9, PROUD),
            corner(PROUD - CHAMFER, PROUD),
            corner(PROUD, PROUD - CHAMFER),
            corner(PROUD, -WIDE[1] + 0.9),
            corner(-0.4, -WIDE[1]),
        ];
        // Two of them mirror to counter-clockwise.
        if su * sv > 0.0 {
            p.reverse();
        }
        kit.body.extrude(&AXES.plan(&p), FOOT, TURRET, GLASS, ROOF);
        for pair in p.windows(2) {
            let wall = AXES.wall(pair[0], pair[1]);
            wall.lines(&mut kit.fine, &floors, 0.12, LINE);
            let count = (wall.length() / 1.6).round().max(1.0) as usize;
            wall.uprights(&mut kit.fine, count, [FOOT, TURRET], 0.1, LINE);
        }
        // A dark hem round the foot of the glass.
        for pair in p.windows(2) {
            AXES.wall(pair[0], pair[1])
                .lines(&mut kit.signature, &[FOOT + 0.3], 0.6, BAND);
        }
    }

    // The faces between them, a dark band at the foot of every floor.
    let bands: Vec<f64> = (0..13).map(|k| FOOT + 0.7 + FLOOR * k as f64).collect();
    let [w, e] = [west + WIDE[0] - 0.5, east - WIDE[0] + 0.5];
    let [n, s] = [north + WIDE[1] - 0.5, south - WIDE[1] + 0.5];
    for (a, z) in [
        ([w, north], [e, north]),
        ([east, n], [east, s]),
        ([e, south], [w, south]),
        ([west, s], [west, n]),
    ] {
        let wall = AXES.wall(a, z);
        wall.lines(&mut kit.signature, &bands, 1.4, BAND);
        let count = (wall.length() / 1.5).round() as usize;
        wall.uprights(&mut kit.fine, count, [FOOT, TOP], 0.14, LINE);
        wall.lines(&mut kit.fine, &[TOP - 0.1], 0.2, LINE);
    }
}

/// The tower's foot: dark stone and glass set back under it, and at the
/// corner of the two streets the glass lobby in its portal.
fn lobby(kit: &mut Kit) {
    let b = &mut kit.body;
    let foot = [
        [-28.0, -46.0],
        [6.0, -46.0],
        [6.0, -36.0],
        [22.0, -34.0],
        [24.6, -34.0],
        [24.6, -12.6],
        [-28.0, -12.6],
    ];
    b.extrude(&AXES.plan(&foot), 0.0, FOOT + 0.2, BASE, ROOF);
    let glass = [[5.0, -45.0], [23.4, -45.0], [23.4, -33.0], [5.0, -33.0]];
    b.extrude(&AXES.plan(&glass), 0.0, FOOT + 0.2, LOBBY, ROOF);
    kit.solid(&AXES.plan(&foot));
    kit.solid(&AXES.plan(&glass));

    // The portal: a deep pale lintel on a pier at each end, and a wall
    // with the number at the end on Post Street.
    let b = &mut kit.body;
    let lintel = [
        [5.4, -48.6],
        [26.7, -48.6],
        [26.7, -31.6],
        [22.6, -31.6],
        [22.6, -44.2],
        [5.4, -44.2],
    ];
    b.extrude(&AXES.plan(&lintel), 6.2, 7.2, PORTAL, PORTAL);
    let piers = [
        AXES.block([5.4, 6.4], [-48.6, -44.2]),
        AXES.block([22.8, 26.7], [-32.6, -31.6]),
    ];
    for pier in &piers {
        kit.body.extrude(pier, 0.0, 6.3, PORTAL, PORTAL);
        kit.solid(pier);
    }
    for (a, z) in [
        ([6.4, -45.0], [23.4, -45.0]),
        ([23.4, -45.0], [23.4, -33.0]),
    ] {
        let wall = AXES.wall(a, z);
        let count = (wall.length() / 1.5).round() as usize;
        wall.uprights(&mut kit.fine, count, [0.0, FOOT], 0.07, FRAME);
    }
    let post = AXES.wall([5.4, -48.6], [6.4, -48.6]);
    let [x, z] = post.at(0.5, 0.02);
    kit.fine
        .letters([x, 3.4, z], post.facing(), "55", 0.55, BAND);
    let market = AXES.wall([23.4, -45.0], [23.4, -33.0]);
    let [x, z] = market.at(6.5, 0.08);
    kit.fine
        .doors([x, 0.0, z], market.facing(), [3.4, 2.8], [FRAME, LOBBY]);

    // Dark shop windows along the rest of both streets.
    for (a, z, count) in [
        ([-28.0, -46.0], [5.0, -46.0], 7),
        ([24.6, -31.6], [24.6, -12.6], 4),
        ([-28.0, -12.6], [-28.0, -46.0], 7),
    ] {
        let wall = AXES.wall(a, z);
        let bay = wall.length() / count as f64;
        for k in 0..count {
            let along = bay * (k as f64 + 0.5);
            let s = &mut kit.signature;
            wall.pane(s, along, 0.5, [bay - 1.0, 3.6], SHOP);
            wall.pane(s, along, 4.8, [bay - 1.0, 3.4], WINDOW);
        }
    }
}

/// The four floors at 95 South Market on their podium, and the link.
fn neighbour(kit: &mut Kit) {
    let link = AXES.block([-29.5, 24.0], [-12.7, 0.0]);
    let podium = [
        [-33.0, -0.8],
        [28.2, -0.8],
        [28.2, 57.0],
        [-27.5, 57.0],
        [-27.5, 43.0],
        [-33.0, 43.0],
    ];
    let shops = inset(&AXES.plan(&podium), 3.4);
    let b = &mut kit.body;
    b.extrude(&link, 0.0, PODIUM, BASE, ROOF);
    b.extrude(&shops, 0.0, 5.0, SHOP, ROOF);
    b.extrude(&AXES.plan(&podium), 5.0, PODIUM - 0.4, PLINTH, ROOF);
    kit.solid(&link);
    kit.solid(&shops);

    let [u, v] = [[-9.8, 24.6], [7.4, 52.8]];
    let b = &mut kit.body;
    b.extrude(&AXES.block(u, v), PODIUM - 0.5, 21.8, CONCRETE, ROOF);
    let eaves = AXES.block([u[0] - 1.3, u[1] + 1.3], [v[0] - 1.3, v[1] + 1.3]);
    b.extrude(&eaves, 21.8, 22.6, CONCRETE, ROOF);
    b.extrude(
        &AXES.block([4.0, 10.6], [32.5, 41.0]),
        22.5,
        26.9,
        CONCRETE,
        ROOF,
    );

    // Square columns under the podium's edge.
    let mut posts = Vec::new();
    for k in 0..8 {
        posts.push([27.4, 1.0 + 7.86 * k as f64]);
    }
    for k in 0..7 {
        posts.push([19.4 - 7.6 * k as f64, 56.0]);
    }
    for &[u, v] in &posts {
        let post = AXES.block([u - 0.45, u + 0.45], [v - 0.45, v + 0.45]);
        kit.body.extrude(&post, 0.0, 5.1, PLINTH, PLINTH);
    }
    kit.posts(&AXES.plan(&posts), 0.6);

    // Windows in pairs, a pier up the wall between each pair and the next.
    let corners = [[u[0], v[0]], [u[1], v[0]], [u[1], v[1]], [u[0], v[1]]];
    for wall in AXES.walls(&corners) {
        let count = (wall.length() / 5.6).round();
        let bay = wall.length() / count;
        for k in 0..count as usize {
            let mid = bay * (k as f64 + 0.5);
            for floor in 0..4 {
                let y = PODIUM + 0.7 + 3.4 * floor as f64;
                for side in [-1.05, 1.05] {
                    wall.pane(&mut kit.signature, mid + side, y, [1.4, 2.0], WINDOW);
                }
            }
        }
        for k in 0..=count as usize {
            let [x, z] = wall.at(bay * k as f64, 0.0);
            let pier = rect([x, z], [0.9, 1.0], wall.facing() + 90.0);
            kit.fine
                .extrude(&pier, PODIUM - 0.4, 21.9, CONCRETE, CONCRETE);
        }
    }
    let front = AXES.wall([24.8, 0.0], [24.8, 53.0]);
    let [x, z] = front.at(26.0, 0.08);
    kit.fine
        .doors([x, 0.0, z], front.facing(), [3.2, 2.6], [FRAME, SHOP]);
}
