//! The Santa Clara County Government Center on West Hedding Street, San
//! José: an eleven-floor box of blue mirror glass (1970s) held between two
//! windowless slabs of rust-brown weathering steel that stand taller than
//! it, one along its west side and one along its south, each with a tall
//! slot in its narrow end where an open stair zigzags; the county's name
//! and seal along the top of the glass toward Hedding Street; and beside
//! it, over a low cream link with a round-cornered meeting room, the older
//! six-floor west wing.
//!
//! Sources: the outline is OpenStreetMap's (way 363641421; ©
//! OpenStreetMap contributors, ODbL), simplified to half a meter and
//! squared to the street grid; the height of every part, the slabs (60.0
//! m), the glass (53.4 m), the wing (26.8 m, its plant 30.5 m) and the
//! link (4.8 m, its room 6.8 m), and the glass standing out between the
//! slabs are measured from the 2020 USGS 3DEP lidar survey of the county.
//! The slots, stairs, windows and colors are by eye from photographs on
//! Wikimedia Commons, for shape and color only. The west wing and the
//! link's windows are drawn plainly: no picture of them was found.

use super::kit::{arc, dir, rect, Finish, Kit, Room, Shapes};
use super::trim::curtain;
use super::{Landmark, Replace};
use crate::world::buildings::Kind;

pub const COUNTY_CENTER: Landmark = Landmark {
    name: "County Government Center",
    at: (37.35232, -121.90412),
    replaces: &[Replace::Named("Santa Clara County Government Center")],
    bounds: [[-85.0, -1.5, -68.0], [85.0, 62.0, 70.0]],
    build,
};

/// Weathering steel in upright ribs, each a shade off the next as the rust
/// runs, with a joint every other floor.
const RUST: Finish = Finish::Panels {
    rgb: 0x4C281F,
    size: [0.9, (2.0 * FLOOR) as f32],
    joint: 0.06,
    tone: 0.3,
};
/// The same inside the slots, in their own shadow, and as plain bars.
const SHADE: Finish = Finish::Paint(0x2C1B17, 0.9, 0.0);
const BAR: Finish = Finish::Paint(0x44251D, 0.85, 0.0);
/// The stairs' faded red rails and grey landings.
const RAIL: Finish = Finish::Paint(0x7C4234, 0.8, 0.0);
const LANDING: Finish = Finish::Paint(0x77726D, 0.85, 0.0);
/// The mirror glass and its white frame.
const MIRROR: u32 = 0x5C94B4;
const GLASS: Finish = Finish::Glass {
    room: Room::Service,
    tint: MIRROR,
    floor: FLOOR as f32,
    ground: (GLASS_TOP - 11.0 * FLOOR) as f32,
};
const FRAME: Finish = Finish::Ink {
    rgb: 0xD5DEE2,
    under: MIRROR,
    rough: 0.4,
    metal: 0.3,
};
const DARK_GLASS: Finish = Finish::Glass {
    room: Room::Office,
    tint: 0x20262C,
    floor: FLOOR as f32,
    ground: FLOOR as f32,
};
const LOBBY: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: 0x2A3238,
    floor: 4.0,
    ground: 4.2,
};
const CREAM: Finish = Finish::Stucco(0xDCD6C8);
const WING: Finish = Finish::Windows {
    kind: Kind::Office,
    look: 67,
    floor: 4.2,
    ground: 4.8,
};
const WHITE: Finish = Finish::Paint(0xF4F6F6, 0.5, 0.0);
const ROOF: Finish = Finish::Deck(1);

/// The bearing of Hedding Street, along which u runs; v runs away from it.
const GRID: f64 = 67.2;
/// The height of a floor, two panes of the glass.
const FLOOR: f64 = 4.6;
const SLAB_TOP: f64 = 60.0;
const GLASS_TOP: f64 = 53.4;
/// The tops of the stairs' slots and of the grid in the west slab.
const SLOT_TOP: f64 = 10.0 * FLOOR;
const GRID_TOP: f64 = 9.0 * FLOOR;
const LINK: f64 = 4.8;

/// The slabs, each [from, to] in u and in v.
const WEST: [[f64; 2]; 2] = [[24.5, 30.9], [-43.3, -3.5]];
const SOUTH: [[f64; 2]; 2] = [[36.4, 75.8], [2.2, 8.6]];
/// The glass box between them.
const BOX: [[f64; 2]; 2] = [[30.3, 70.2], [-38.1, 3.8]];

fn g(u: f64, v: f64) -> [f64; 2] {
    (dir(GRID) * u + dir(GRID + 90.0) * v).to_array()
}

fn block([u0, u1]: [f64; 2], [v0, v1]: [f64; 2]) -> Vec<[f64; 2]> {
    rect(
        g((u0 + u1) / 2.0, (v0 + v1) / 2.0),
        [u1 - u0, v1 - v0],
        GRID,
    )
}

fn plan(points: &[[f64; 2]]) -> Vec<[f64; 2]> {
    points.iter().map(|&[u, v]| g(u, v)).collect()
}

fn build(kit: &mut Kit) {
    glass_box(kit);
    west_slab(kit);
    south_slab(kit);
    low(kit);
}

/// The mirror box, its frame and the county's name.
fn glass_box(kit: &mut Kit) {
    let [u, v] = BOX;
    let outline = block(u, v);
    kit.body.extrude(&outline, 0.0, GLASS_TOP, GLASS, ROOF);
    kit.solid(&outline);
    let corners = [[u[0], v[0]], [u[1], v[0]], [u[1], v[1]], [u[0], v[1]]].map(|[u, v]| g(u, v));
    let base = GLASS_TOP - 23.0 * FLOOR / 2.0;
    for (k, facing) in [(0, -90.0), (1, 0.0), (2, 90.0), (3, 180.0)] {
        curtain(
            &mut kit.fine,
            [corners[k], corners[(k + 1) % 4]],
            GRID + facing,
            [base, GLASS_TOP, GLASS_TOP],
            [1.35, FLOOR / 2.0, 0.09],
            FRAME,
        );
    }
    // Seen from the street the seal is at the left, the east.
    let y = GLASS_TOP - 3.4;
    let [x, z] = g(51.0, v[0] - 0.12);
    kit.signature.weighted_letters(
        [x, y, z],
        GRID - 90.0,
        "COUNTY OF SANTA CLARA",
        1.5,
        0.17,
        WHITE,
    );
    let [x, z] = g(66.6, v[0] - 0.12);
    kit.signature
        .disc([x, y + 0.75, z], GRID - 90.0, 1.35, 0.2, WHITE);
}

/// The slab along the glass's west side: the grid of deep windows toward
/// the link, the stair in its north end.
fn west_slab(kit: &mut Kit) {
    let [[u0, u1], [v0, v1]] = WEST;
    // The grid's recess and the stair's slot, cut out of the plan.
    let [a, b] = [v1 - 16.0, v1 - 5.0];
    let deep = 0.7;
    let slot = [[u0 + 0.5, v0], [u0 + 4.7, v0 + 4.6]];
    let mut p = vec![[u0, v0], slot[0], [slot[0][0], slot[1][1]], slot[1]];
    p.extend([[slot[1][0], v0], [u1, v0], [u1, v1], [u0, v1]]);
    let high = plan(&p);
    p.extend([[u0, b], [u0 + deep, b], [u0 + deep, a], [u0, a]]);
    let cut = plan(&p);
    let whole = block(WEST[0], WEST[1]);
    let s = &mut kit.body;
    s.extrude(&cut, 0.0, GRID_TOP, RUST, RUST);
    s.extrude(&high, GRID_TOP, SLOT_TOP, RUST, RUST);
    s.extrude(&whole, SLOT_TOP, SLAB_TOP, RUST, ROOF);
    kit.solid(&whole);
    // The glass at the back of the recess, and the grid before it.
    let [x, z] = g(u0 + deep - 0.03, (a + b) / 2.0);
    let half = (b - a) / 2.0;
    kit.signature.pane(
        &[
            [-half, 0.0],
            [half, 0.0],
            [half, GRID_TOP],
            [-half, GRID_TOP],
        ],
        [x, 0.0, z],
        GRID + 180.0,
        DARK_GLASS,
    );
    for k in 1..4 {
        let v = a + (b - a) * k as f64 / 4.0;
        let bar = block([u0 + 0.1, u0 + deep + 0.1], [v - 0.3, v + 0.3]);
        kit.body.extrude(&bar, 0.0, GRID_TOP, BAR, BAR);
    }
    for k in 1..9 {
        let y = k as f64 * FLOOR;
        let bar = block([u0 + 0.2, u0 + deep + 0.1], [a - 0.05, b + 0.05]);
        kit.body.extrude(&bar, y - 0.45, y + 0.45, BAR, BAR);
    }
    stair(kit, slot, GRID - 90.0);
}

/// The slab along the glass's south side: a column of strip windows on its
/// broad face, the stair in its east end.
fn south_slab(kit: &mut Kit) {
    let [[u0, u1], [v0, v1]] = SOUTH;
    let slot = [[u1 - 4.6, v1 - 4.7], [u1, v1 - 0.5]];
    let cut = plan(&[
        [u0, v0],
        [u1, v0],
        [u1, slot[0][1]],
        slot[0],
        [slot[0][0], slot[1][1]],
        slot[1],
        [u1, v1],
        [u0, v1],
    ]);
    let whole = block(SOUTH[0], SOUTH[1]);
    kit.body.extrude(&cut, 0.0, SLOT_TOP, RUST, RUST);
    kit.body.extrude(&whole, SLOT_TOP, SLAB_TOP, RUST, ROOF);
    kit.solid(&whole);
    let facing = GRID + 90.0;
    for k in 1..=9 {
        let [x, z] = g(58.0, v1 + 0.04);
        let y = k as f64 * FLOOR + 1.0;
        kit.signature.pane(
            &[[-3.9, 0.0], [3.9, 0.0], [3.9, 2.0], [-3.9, 2.0]],
            [x, y, z],
            facing,
            GLASS,
        );
        let [x, z] = g(58.0, v1 + 0.07);
        let bars: Vec<_> = (0..=5)
            .map(|k| k as f64 * 1.56 - 3.9)
            .map(|u| [[u, 0.0], [u, 2.0]])
            .chain([[[-3.9, 0.0], [3.9, 0.0]], [[-3.9, 2.0], [3.9, 2.0]]])
            .collect();
        kit.fine.strokes([x, y, z], facing, &bars, 0.14, BAR);
    }
    stair(kit, slot, GRID);
}

/// The open stair in a slot given by two of its corners in the plan, seen
/// from `facing`: a landing at every floor, and from it a flight down to a
/// half landing at the right, with rails.
fn stair(kit: &mut Kit, [[u0, v0], [u1, v1]]: [[f64; 2]; 2], facing: f64) {
    // The slot's lining, so its depth stays dark.
    let along = dir(facing - 90.0);
    let c = g((u0 + u1) / 2.0, (v0 + v1) / 2.0);
    let (wide, back) = (4.2 / 2.0, 4.6 / 2.0 - 0.05);
    let out = dir(facing);
    let place = |right: f64, front: f64, y: f64| {
        [
            c[0] + along.x * right + out.x * front,
            y,
            c[1] + along.y * right + out.y * front,
        ]
    };
    kit.signature.pane(
        &[
            [-wide, 0.0],
            [wide, 0.0],
            [wide, SLOT_TOP],
            [-wide, SLOT_TOP],
        ],
        place(0.0, -back, 0.0),
        facing,
        SHADE,
    );
    let slab = |s: &mut Shapes, right: [f64; 2], y: f64, thick: f64, finish| {
        let mid = place((right[0] + right[1]) / 2.0, -0.5, 0.0);
        let r = rect([mid[0], mid[2]], [right[1] - right[0], 3.4], facing - 90.0);
        s.extrude(&r, y - thick, y, finish, finish);
    };
    for k in 1..=10 {
        let y = k as f64 * FLOOR;
        if k < 10 {
            slab(&mut kit.body, [-wide - 0.05, wide + 0.05], y, 0.3, LANDING);
        }
        let half = y - FLOOR / 2.0;
        let s = &mut kit.fine;
        slab(s, [0.7, wide + 0.05], half, 0.25, RAIL);
        for front in [1.0, -0.4] {
            s.bar(
                place(-1.7, front, y - 0.4),
                place(0.8, front, half - 0.1),
                0.22,
                RAIL,
            );
        }
        for up in [0.55, 1.05] {
            s.bar(
                place(-1.7, 1.1, y - 0.2 + up),
                place(0.7, 1.1, half + up),
                0.09,
                RAIL,
            );
            s.bar(
                place(0.7, 1.1, half + up),
                place(wide, 1.1, half + up),
                0.09,
                RAIL,
            );
        }
    }
}

/// The west wing, the link and its round-cornered meeting room.
fn low(kit: &mut Kit) {
    let wing = block([-68.0, -40.4], [-22.7, 39.2]);
    kit.body.extrude(&wing, 0.0, 26.8, WING, ROOF);
    kit.body.extrude(
        &block([-61.1, -47.0], [-4.8, 22.4]),
        26.8,
        30.5,
        CREAM,
        ROOF,
    );
    kit.solid(&wing);

    // The link: glass set back under a flat cream roof on columns.
    let hall = block([-40.5, 24.6], [2.6, 18.8]);
    let roof = block([-40.5, 24.6], [0.7, 20.6]);
    kit.body.extrude(&hall, 0.0, LINK - 0.6, LOBBY, ROOF);
    kit.body.extrude(&roof, LINK - 0.6, LINK, CREAM, ROOF);
    kit.solid(&hall);
    let annex = block([-30.3, 0.4], [18.0, 26.7]);
    kit.body.extrude(&annex, 0.0, LINK + 0.1, CREAM, ROOF);
    kit.solid(&annex);
    let mut posts = Vec::new();
    for k in 0..11 {
        posts.push(g(-37.0 + 5.8 * k as f64, 1.1));
    }
    kit.fine.columns(&posts, 0.4, 0.0, LINK - 0.5, CREAM);
    kit.posts(&posts, 0.3);
    let [x, z] = g(-8.0, 2.52);
    kit.fine
        .doors([x, 0.0, z], GRID - 90.0, [3.6, 2.7], [BAR, LOBBY]);

    // The meeting room's outer corner is a quarter circle.
    let mut room = plan(&[[31.7, 8.5], [6.2, 8.5], [6.2, 33.7]]);
    room.extend(arc(g(17.5, 19.5), 14.2, [GRID + 90.0, GRID], 8));
    kit.body.extrude(&room, 0.0, 6.8, CREAM, ROOF);
    kit.solid(&room);
    let foot = block([24.0, 36.6], [-3.6, 8.6]);
    kit.body.extrude(&foot, 0.0, LINK + 0.3, LOBBY, ROOF);
    kit.solid(&foot);
}
