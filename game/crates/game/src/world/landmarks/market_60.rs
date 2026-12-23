//! 60 South Market, Market and Post Streets: an office tower of tan precast
//! in slabs side by side that step up to the middle one like books on a
//! shelf, their top edges rounded, with a wide window to each floor and a
//! dark glass foot. Its garage stands behind it, four floors of open decks.
//!
//! Sources: the outlines and every slab's height are OpenStreetMap's (ways
//! 39018554, 39018565 and 1065760274 to 1065760284; © OpenStreetMap
//! contributors, ODbL), simplified to half a meter. The rest is by eye from
//! a photograph on Wikimedia Commons of the corner of Market and Post
//! Streets, for shape and color only; the two sides it does not show repeat
//! those.

use super::kit::{dir, inset, Finish, Kit, Room};
use super::tower::{entrance, strip, wall_pane, walls, windows, Precast, LOBBY, ROOF};
use super::{Landmark, Replace};
use crate::world::buildings::Kind;
use bevy::math::DVec2;

pub const MARKET_60: Landmark = Landmark {
    name: "60 South Market",
    // The tower's middle; the map has it as one block with its garage.
    at: (37.33452, -121.89092),
    replaces: &[Replace::Containing(37.33474, -121.89050)],
    bounds: [[-29.0, -1.5, -77.0], [104.0, 65.0, 31.0]],
    build,
};

const WIDTH: f64 = 43.6;
const DEPTH: f64 = 37.4;
const FOOT: f64 = 6.0;
const FLOOR: f64 = 3.8;

const TAN: Finish = Finish::Panels {
    rgb: 0xAD9A8D,
    size: [6.2, 1.9],
    joint: 0.04,
    tone: 0.15,
};
const GLASS: Finish = Finish::Glass {
    room: Room::Service,
    tint: 0x486A8C,
    floor: FLOOR as f32,
    ground: FOOT as f32,
};
const STONE: Finish = Finish::Paint(0x3E3B3A, 0.6, 0.0);

/// From the corner of Market and Post Streets, `u` along Market Street and
/// `v` back along Post Street.
fn at([u, v]: [f64; 2]) -> [f64; 2] {
    const MARKET: f64 = 149.1;
    let p = DVec2::new(-27.1, -9.4) + dir(MARKET) * u + dir(MARKET - 90.0) * v;
    p.to_array()
}

/// The block over [u0, u1] along Market Street, `set` m in from it and from
/// the back. Its sides look to Market Street, the south-east, the garage
/// and Post Street.
fn block([u0, u1]: [f64; 2], set: f64) -> [[f64; 2]; 4] {
    [[u0, set], [u1, set], [u1, DEPTH - set], [u0, DEPTH - set]].map(at)
}

fn build(kit: &mut Kit) {
    foot(kit);
    // Along Market Street, each slab's top, and how far it stands back so
    // its edge reads against the next. The middle one is cut in two by a
    // strip of glass set deeper.
    let slabs = [
        ([0.0, 5.7], 55.1, 0.8),
        ([5.7, 11.4], 59.3, 0.4),
        ([11.4, 18.3], 63.8, 0.0),
        ([18.3, 25.3], 63.8, 2.4),
        ([25.3, 32.2], 63.8, 0.0),
        ([32.2, 37.9], 58.7, 0.4),
        ([37.9, 43.6], 54.5, 0.8),
    ];
    for (k, (along, top, set)) in slabs.into_iter().enumerate() {
        let slab = block(along, set);
        kit.body.extrude(&slab, FOOT, top - 1.6, TAN, ROOF);
        // Its top edges on the street and the garage, rounded in steps.
        for (low, back) in [(1.6, 0.25), (1.0, 0.7), (0.5, 1.5)] {
            let step = block(along, set + back);
            let high = if back < 0.5 {
                1.0
            } else if back < 1.0 {
                0.5
            } else {
                0.0
            };
            kit.body.extrude(&step, top - low, top - high, TAN, ROOF);
        }
        let precast = Precast {
            finish: TAN,
            from: FOOT,
            top: top - 1.6,
            floor: FLOOR,
            window: [1.0, 3.1],
        };
        let width = along[1] - along[0];
        let window = [[width / 2.0 - 2.1, width / 2.0 + 2.1]];
        let long = [[8.4, 13.2], [15.6, 20.4], [22.8, 27.6], [30.0, 34.0]];
        for (side, wall) in walls(&slab).enumerate() {
            let columns: &[_] = match side {
                0 | 2 => &window,
                1 if k == 6 => &long,
                3 if k == 0 => &long,
                _ => continue,
            };
            let up = [FOOT, top - 1.6];
            wall_pane(&mut kit.signature, wall, [0.0, 1.0], up, GLASS);
            precast.on(kit, wall, columns);
        }
    }
    // A strip of glass up either end, near its Market Street corner.
    for (slab, side, along) in [(0, 3, [30.2, 33.4]), (6, 1, [2.4, 5.6])] {
        let (across, top, set) = slabs[slab];
        let wall = walls(&block(across, set)).nth(side).unwrap();
        let slot = strip(wall, along, -0.5);
        kit.body.extrude(&slot, FOOT, top - 1.6, GLASS, ROOF);
    }
}

/// The dark glass ground floor, the link behind it and the garage.
fn foot(kit: &mut Kit) {
    let plan = block([0.0, WIDTH], 0.0);
    let decks = [[12.6, -33.1], [33.5, 2.0], [102.3, -38.3], [80.9, -74.3]];
    let link = [[8.4, -23.0], [26.1, 6.5], [33.5, 2.0], [16.0, -27.5]];
    kit.solid(&plan);
    kit.solid(&decks);
    let ground = inset(&plan, 0.9);
    kit.body.extrude(&ground, 0.0, FOOT, STONE, ROOF);
    for wall in walls(&ground) {
        windows(&mut kit.fine, wall, [0.3, 5.2], [4.8, 6.0], LOBBY);
    }
    entrance(kit, [ground[0], ground[1]], 0.5);
    kit.body.extrude(&link, 0.0, 5.9, LOBBY, ROOF);
    let garage = Finish::Windows {
        kind: Kind::Garage,
        look: 3,
        floor: 3.0,
        ground: 3.4,
    };
    kit.body.extrude(&decks, 0.0, 12.4, garage, ROOF);
}
