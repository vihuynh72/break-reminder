//! Two glass houses beside the ring-shaped office in Cupertino (2017): the
//! round theater on the hill south-east of it, a silver disc floating on a
//! drum of glass, and the visitors' house across Tantau Avenue, a glass box
//! under a broad roof lined with wood.
//!
//! Sources: OpenStreetMap ways 491340789 and 518295584 (© OpenStreetMap
//! contributors, ODbL) and the USGS 3DEP lidar of 2020 (public domain) for
//! the roofs' outlines and heights. The glass lines and the finishes are by
//! eye from photographs on Wikimedia Commons, for shape and color only.

use super::kit::{arc, circle, dir, rect, Finish, Kit, Room};
use super::{Landmark, Replace};

pub const THEATER: Landmark = Landmark {
    name: "Round Glass Theater",
    at: (37.330_885, -122.007_440),
    replaces: &[Replace::Containing(37.330_885, -122.007_440)],
    bounds: [[-28.0, -3.0, -28.0], [28.0, 8.0, 28.0]],
    build: theater,
};

pub const VISITORS: Landmark = Landmark {
    name: "Ring Visitors' House",
    at: (37.332_835, -122.005_349),
    replaces: &[Replace::Containing(37.332_835, -122.005_349)],
    bounds: [[-18.0, -3.0, -41.0], [18.0, 13.0, 41.0]],
    build: visitors,
};

const SILVER: Finish = Finish::Paint(0xA6B0B8, 0.3, 0.3);
const TERRAZZO: Finish = Finish::Paint(0xE4E3DE, 0.5, 0.0);
const STONE: Finish = Finish::Paint(0xE2DDD2, 0.8, 0.0);
const WOOD: Finish = Finish::Paint(0xB98F5F, 0.7, 0.0);
const EDGE: Finish = Finish::Paint(0x8D9294, 0.4, 0.2);
/// The terrace's glass rail.
const RAIL: Finish = Finish::Paint(0x9FB2B8, 0.1, 0.2);
const BLACK: Finish = Finish::Paint(0x1D1F20, 0.5, 0.0);
const HALL: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: 0x9DB4BA,
    floor: 7.0,
    ground: 6.6,
};

/// A drum of glass 41 m across and 6.3 m high in flat panels, under a disc
/// of carbon fiber that runs out over it to a thin edge.
fn theater(kit: &mut Kit) {
    const GLASS: f64 = 20.4;
    const PANELS: usize = 28;
    kit.solid(&circle([0.0, 0.0], GLASS, PANELS));
    let turn = 360.0 / PANELS as f64;
    let b = &mut kit.body;
    b.cylinder([0.0, 0.0], 25.6, 0.0, 0.14, TERRAZZO, TERRAZZO);
    for k in 0..PANELS {
        let ends = [turn * k as f64, turn * (k + 1) as f64];
        let mut panel = arc([0.0, 0.0], GLASS, ends, 1);
        panel.extend(arc([0.0, 0.0], GLASS - 2.0, ends, 1).into_iter().rev());
        b.extrude(&panel, 0.0, 6.4, HALL, SILVER);
        // The joint, turned halfway between its two panels.
        let p = dir(ends[0]) * (GLASS + 0.03);
        let line = [[[0.0, 0.14], [0.0, 6.3]]];
        kit.fine
            .strokes([p.x, 0.0, p.y], ends[0], &line, 0.1, BLACK);
    }
    let disc = [
        [GLASS - 0.4, 6.2],
        [23.7, 6.8],
        [23.7, 7.0],
        [14.0, 7.45],
        [0.0, 7.6],
    ];
    b.turned([0.0, 0.0], &disc, 32, 0.0, SILVER);
}

/// The rectangle over `x` and `z` with its corners rounded by `radius`.
fn rounded([x0, x1]: [f64; 2], [z0, z1]: [f64; 2], radius: f64) -> Vec<[f64; 2]> {
    let r = radius;
    [
        ([x1 - r, z0 + r], 0.0),
        ([x1 - r, z1 - r], 90.0),
        ([x0 + r, z1 - r], 180.0),
        ([x0 + r, z0 + r], 270.0),
    ]
    .into_iter()
    .flat_map(|(middle, from)| arc(middle, r, [from, from + 90.0], 4))
    .collect()
}

/// A long glass box with round corners under a roof that runs out 5 m past
/// it on every side, wood below and thin at the edge; stone cores rise
/// through it to a second, smaller roof over the terrace.
fn visitors(kit: &mut Kit) {
    const X: [f64; 2] = [-14.0, 14.0];
    const Z: [f64; 2] = [-36.7, 36.7];
    const CORNER: f64 = 3.6;
    let by = |[a, b]: [f64; 2], set: f64| [a + set, b - set];
    let glass = |out: f64| rounded(by(X, 4.8 - out), by(Z, 6.0 - out), CORNER);
    kit.solid(&glass(0.0));
    let b = &mut kit.body;
    b.extrude(&rounded(X, Z, 5.0), 0.0, 0.12, TERRAZZO, TERRAZZO);
    // Its four sides are flat, between corners rounded a hair behind them.
    b.extrude(&glass(-0.02), 0.0, 5.2, HALL, EDGE);
    for (dx, dz) in [(0.0, CORNER), (CORNER, 0.0)] {
        let ([x0, x1], [z0, z1]) = (by(X, 4.8 + dx), by(Z, 6.0 + dz));
        let side = [[x0, z0], [x1, z0], [x1, z1], [x0, z1]];
        b.extrude(&side, 0.0, 5.2, HALL, EDGE);
    }
    b.extrude(&glass(0.12), 4.75, 5.2, BLACK, BLACK);
    b.extrude(&rounded(X, Z, 5.0), 5.1, 5.35, WOOD, EDGE);
    b.extrude(&rounded(X, Z, 5.0), 5.35, 5.6, EDGE, EDGE);
    for (set, top) in [(3.0, 6.3), (6.5, 6.95)] {
        b.extrude(&rounded(by(X, set), by(Z, set), 4.0), 5.5, top, EDGE, STONE);
    }
    for z in [-18.0, 17.5] {
        b.extrude(&rect([0.5, z], [6.5, 10.5], 0.0), 0.2, 10.1, STONE, STONE);
    }
    b.extrude(
        &rect([3.5, 15.5], [5.0, 4.2], 0.0),
        10.0,
        12.0,
        STONE,
        STONE,
    );
    b.extrude(
        &rounded([-6.3, 7.0], [-24.0, 22.0], 1.0),
        10.0,
        10.45,
        EDGE,
        SILVER,
    );

    // Its joints, the terrace's rail and a pair of doors to each side.
    let f = &mut kit.fine;
    let half = (Z[1] - 6.0 - CORNER).floor();
    let lines: Vec<_> = (-3..=3)
        .map(|k| f64::from(k) * half / 3.0)
        .map(|u| [[u, 0.12], [u, 4.8]])
        .collect();
    for (x, out) in [(X[0] + 4.77, 270.0), (X[1] - 4.77, 90.0)] {
        f.strokes([x, 0.0, 0.0], out, &lines, 0.12, BLACK);
        for z in [-half + 5.0, 0.0, half - 5.0] {
            let door = [x + if out > 180.0 { -0.06 } else { 0.06 }, 0.12, z];
            f.doors(door, out, [3.4, 3.0], [BLACK, HALL]);
        }
        let rail = rect([x * 0.79, 0.0], [54.0, 0.1], 0.0);
        f.extrude(&rail, 6.9, 8.0, RAIL, SILVER);
    }
}
