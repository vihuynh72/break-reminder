//! The Park Vista Building in Los Gatos (1932), a bank to begin with, on
//! the corner of Main Street and North Santa Cruz Avenue across from the
//! round bay: pale grey concrete under a roof of red tile, three tall
//! openings between fluted piers on each street, carved panels at the
//! corners and a flagpole, with the low tiled shops that carry on its
//! frieze up the avenue.
//!
//! Sources: the outline is Santa Clara County's as the map has it. The
//! heights are from the USGS lidar survey of 2020 (public domain). The
//! building's parts are as the National Register of Historic Places form
//! for the Los Gatos Historic Commercial District describes them; their
//! sizes and the colors are by eye from photographs on Wikimedia Commons
//! ("USA-Los Gatos-2-8 North Santa Cruz Avenue" and "Business -
//! 2498112763"), for shape and color only.

use super::first_street::{glass, plan, spot, Front, ROOF};
use super::kit::{Finish, Kit, Room, Shapes};
use super::la_canada::block;
use super::{Landmark, Replace};

pub const PARK_VISTA: Landmark = Landmark {
    name: "Park Vista Building",
    at: (37.222647, -121.983657),
    replaces: &[Replace::Named("The Park Vista Building")],
    bounds: [[-16.5, -2.5, -27.0], [22.0, 15.0, 15.0]],
    build,
};

const CONCRETE: Finish = Finish::Stucco(0xBFBDB5);
const SMOOTH: Finish = Finish::Paint(0xCAC8C0, 0.85, 0.0);
/// The carved panels and the piers' capitals.
const RELIEF: Finish = Finish::Paint(0xEFEDE6, 0.8, 0.0);
/// The lines carved into both.
const CARVED: Finish = Finish::Ink {
    rgb: 0xA5A299,
    under: 0xEFEDE6,
    rough: 0.85,
    metal: 0.0,
};
const GRANITE: Finish = Finish::Paint(0x8E8F92, 0.7, 0.0);
const TILE: Finish = Finish::Tile(0x9E4A38);
const BURGUNDY: Finish = Finish::Paint(0x5E1F2C, 0.9, 0.0);
const SASH: Finish = Finish::Paint(0xE8E8E4, 0.6, 0.0);
const POLE: Finish = Finish::Paint(0xDCDCDA, 0.4, 0.3);
const STORE: Finish = glass(Room::Shop, 3.2, 3.2);
const OFFICE: Finish = glass(Room::Office, 3.2, 3.2);

/// The bearing of Main Street here, away from the avenue.
const ALONG: f64 = 115.4;
/// The corner building's ends along Main Street from its point and out
/// toward it, and where the shops behind it stop.
const WIDE: [f64; 2] = [-9.0, 9.0];
const DEEP: [f64; 2] = [-10.8, 10.0];
const SHOPS: f64 = -22.2;
/// The eaves of the corner building.
const EAVE: f64 = 7.9;

fn build(kit: &mut Kit) {
    let tall = plan(ALONG, &block(WIDE, DEEP));
    let low = plan(ALONG, &block(WIDE, [SHOPS, DEEP[0]]));
    for (outline, top) in [(&tall, EAVE), (&low, 5.3)] {
        kit.solid(outline);
        kit.body.extrude(outline, 0.0, top, CONCRETE, ROOF);
    }
    let slope = [EAVE - 0.15, 9.2];
    tiled_eaves(&mut kit.body, ALONG, [WIDE, DEEP], slope, 1.7, TILE);
    // Tile along the avenue only, over the shops.
    let pent = [
        [WIDE[0] - 0.5, SHOPS],
        [WIDE[0] + 1.4, SHOPS],
        [WIDE[0] + 1.4, DEEP[0]],
        [WIDE[0] - 0.5, DEEP[0]],
    ];
    kit.body
        .slab(&plan(ALONG, &pent), [5.4, 6.4], ALONG, 0.15, TILE);
    let main = Front {
        foot: spot(ALONG, [0.0, DEEP[1]]),
        facing: ALONG + 90.0,
    };
    let avenue = Front {
        foot: spot(ALONG, [WIDE[0], (DEEP[0] + DEEP[1]) / 2.0]),
        facing: ALONG + 180.0,
    };
    for (front, half) in [(&main, 9.0), (&avenue, 10.4)] {
        bank_front(&mut kit.fine, front, half);
    }
    shops(&mut kit.fine);
    let [x, z] = spot(ALONG, [-0.5, 3.0]);
    kit.signature.bar([x, 7.5, z], [x, 13.9, z], 0.12, POLE);
    kit.signature.cylinder([x, z], 0.14, 13.9, 14.1, POLE, POLE);
}

/// Slopes round the four sides of a flat roof over the block
/// between spans `[u, v]` along `along` and to its right: from eaves half a
/// meter out from the walls up to a rim `rim` m in from them.
pub(super) fn tiled_eaves(
    s: &mut Shapes,
    along: f64,
    [[u0, u1], [v0, v1]]: [[f64; 2]; 2],
    slope: [f64; 2],
    rim: f64,
    finish: Finish,
) {
    let ring = |by: f64| {
        [
            [u0 + by, v0 + by],
            [u1 - by, v0 + by],
            [u1 - by, v1 - by],
            [u0 + by, v1 - by],
        ]
    };
    let (out, inner) = (ring(-0.5), ring(rim));
    // Which way each side rises: away from its wall, over the roof.
    for (k, inward) in [90.0, 180.0, 270.0, 0.0].into_iter().enumerate() {
        let n = (k + 1) % 4;
        let side = plan(along, &[out[k], out[n], inner[n], inner[k]]);
        s.slab(&side, slope, along + inward, 0.18, finish);
    }
}

/// One street front of the bank, `half` m either side of its middle: plain
/// corners with a carved panel, four fluted piers, and between them tall
/// windows over burgundy awnings and the way in.
fn bank_front(f: &mut Shapes, front: &Front, half: f64) {
    let facing = front.facing;
    front.block(f, [-half, half], [0.0, 1.0], 0.1, GRANITE);
    front.block(f, [-half, half], [6.15, 6.35], 0.12, SMOOTH);
    front.block(f, [-half, half], [7.3, EAVE], 0.22, SMOOTH);
    front.beat(f, [-half, half], [7.4, 7.65], 0.22, [0.5, 0.2], CARVED);
    let outer = half - 2.6;
    let piers = [-outer, -outer / 3.0, outer / 3.0, outer];
    for u in piers {
        front.block(f, [u - 0.5, u + 0.5], [1.0, 5.2], 0.2, SMOOTH);
        front.block(f, [u - 0.55, u + 0.55], [5.2, 6.15], 0.26, RELIEF);
        let flutes = [-0.3, -0.1, 0.1, 0.3].map(|d| [[u + d, 1.1], [u + d, 5.15]]);
        f.strokes(front.on(0.0, 0.0, 0.22), facing, &flutes, 0.07, CARVED);
    }
    // The carved corners: a sheaf in a frame.
    for side in [-1.0, 1.0] {
        let u = side * (half - 0.95);
        front.block(f, [u - 0.75, u + 0.75], [5.2, 7.3], 0.16, RELIEF);
        let mut sheaf = vec![[[u, 5.45], [u, 7.0]]];
        for y in [5.5, 5.85, 6.2, 6.55] {
            sheaf.extend([-0.4, 0.4].map(|d| [[u, y], [u + d, y + 0.4]]));
        }
        f.strokes(front.on(0.0, 0.0, 0.18), facing, &sheaf, 0.1, CARVED);
    }
    for (k, pair) in piers.windows(2).enumerate() {
        let (u0, u1) = (pair[0] + 0.55, pair[1] - 0.55);
        let middle = (u0 + u1) / 2.0;
        let sheet = |from: f64, to: f64| [[u0, from], [u1, from], [u1, to], [u0, to]];
        f.pane(&sheet(3.7, 5.9), front.on(0.0, 0.0, 0.03), facing, OFFICE);
        let mut bars: Vec<_> = (0..=4)
            .map(|k| u0 + (u1 - u0) * f64::from(k) / 4.0)
            .map(|u| [[u, 3.75], [u, 5.85]])
            .collect();
        bars.extend([3.75, 4.8, 5.85].map(|y| [[u0, y], [u1, y]]));
        f.strokes(front.on(0.0, 0.0, 0.05), facing, &bars, 0.1, SASH);
        if k == 1 {
            f.pane(&sheet(0.1, 3.4), front.on(0.0, 0.0, 0.12), facing, STORE);
            let sill = front.on(middle, 0.0, 0.2);
            f.doors(sill, facing, [1.9, 2.5], [SASH, STORE]);
            let frame = [
                [[u0 + 0.05, 0.0], [u0 + 0.05, 3.4]],
                [[u1 - 0.05, 0.0], [u1 - 0.05, 3.4]],
                [[u0, 2.75], [u1, 2.75]],
                [[u0, 3.4], [u1, 3.4]],
            ];
            f.strokes(front.on(0.0, 0.0, 0.14), facing, &frame, 0.14, SASH);
        } else {
            f.pane(&sheet(1.15, 3.0), front.on(0.0, 0.0, 0.04), facing, STORE);
            front.awning(f, [u0, u1], 3.65, 1.0, BURGUNDY);
        }
    }
}

/// The two low shops up the avenue, between plain piers.
fn shops(f: &mut Shapes) {
    let front = Front {
        foot: spot(ALONG, [WIDE[0], (SHOPS + DEEP[0]) / 2.0]),
        facing: ALONG + 180.0,
    };
    front.block(f, [-5.7, 5.7], [4.6, 5.3], 0.12, SMOOTH);
    front.beat(f, [-5.7, 5.7], [4.8, 5.1], 0.12, [0.5, 0.2], CARVED);
    for u in [-5.3, 0.0, 5.3] {
        front.block(f, [u - 0.35, u + 0.35], [0.0, 4.6], 0.18, SMOOTH);
    }
    for (span, name) in [([-4.9, -0.4], "BAR"), ([0.4, 4.9], "FLORIST")] {
        front.shops(f, span, 3.3, 2.2, [GRANITE, STORE]);
        let at = front.on((span[0] + span[1]) / 2.0, 3.75, 0.05);
        f.weighted_letters(at, front.facing, name, 0.42, 0.15, BURGUNDY);
    }
}
