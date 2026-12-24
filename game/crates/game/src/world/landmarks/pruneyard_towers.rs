//! The Pruneyard Towers (1970) beside Highway 17 in Campbell, the mark of
//! the town on the skyline: a slim slab of eighteen floors of bronze glass
//! with a higher core pushed through its middle and shoulders eight floors
//! up on three sides, a square block of ten floors and a long one of six,
//! all on granite piers over a recessed ground floor.
//!
//! Sources: the plans and every height (slab 68.4 m, core 72.4 m,
//! shoulders 31.9 m, square block 38.4 m, long block 23.6 m, and the plant
//! on their roofs) are measured from the 2020 USGS 3DEP lidar survey of the
//! county. Floors, bands, piers and colors are by eye from photographs on
//! Wikimedia Commons (category "Pruneyard Shopping Center"), for shape and
//! color only. The sides no photograph shows repeat the others.

use super::kit::{dir, inset, rect, stations, Finish, Kit, Room, Shapes};
use super::office_walls::Frame;
use super::{Landmark, Replace};
use bevy::math::DVec2;

pub const PRUNEYARD_TOWERS: Landmark = Landmark {
    name: "Pruneyard Towers",
    // In the drive east of them.
    at: (37.2885, -121.9347),
    replaces: &[
        Replace::Containing(37.28874, -121.9353),
        Replace::Containing(37.28777, -121.93519),
        Replace::Containing(37.28825, -121.9357),
    ],
    bounds: [[-108.0, -3.0, -42.0], [0.0, 83.0, 102.0]],
    build,
};

/// The bands of windows, onto offices with their blinds, and the blank
/// glass between them: bronze both, which the sky makes darker or lighter.
const WINDOWS: Finish = Finish::Glass {
    room: Room::Office,
    tint: 0x2A2321,
    floor: FLOOR as f32,
    ground: (GROUND + 0.9) as f32,
};
const SPANDREL: Finish = Finish::Glass {
    room: Room::Service,
    tint: 0x3E2A26,
    floor: FLOOR as f32,
    ground: GROUND as f32,
};
/// The lower towers' glass: near black all over.
const BLACK: Finish = Finish::Glass {
    room: Room::Service,
    tint: 0x231D1C,
    floor: FLOOR as f32,
    ground: GROUND as f32,
};
const BLACK_BAND: Finish = Finish::Glass {
    room: Room::Service,
    tint: 0x2F2523,
    floor: FLOOR as f32,
    ground: GROUND as f32,
};
const LOBBY: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: 0x2A211C,
    floor: GROUND as f32,
    ground: GROUND as f32,
};
const MULLION: Finish = Finish::Ink {
    rgb: 0x16110F,
    under: 0x2A2321,
    rough: 0.5,
    metal: 0.2,
};
const SLOT: Finish = Finish::Paint(0x14100F, 0.8, 0.0);
const GRANITE: Finish = Finish::Paint(0x6C6864, 0.8, 0.0);
const SOFFIT: Finish = Finish::Paint(0x6A6460, 0.8, 0.0);
const PLANT: Finish = Finish::Paint(0x55483F, 0.8, 0.0);
const ROOF: Finish = Finish::Paint(0xCFCCC5, 0.9, 0.0);
const RAIL: Finish = Finish::Paint(0x3A3532, 0.6, 0.3);
const BRONZE: Finish = Finish::Paint(0x6E5A40, 0.5, 0.4);
const POLE: Finish = Finish::Paint(0xD9DADB, 0.4, 0.4);
const RED: Finish = Finish::Paint(0xA3232E, 0.8, 0.0);
const WHITE: Finish = Finish::Paint(0xECEBE6, 0.8, 0.0);
const BLUE: Finish = Finish::Paint(0x24305E, 0.8, 0.0);

/// The town's streets run true: u is east and v south.
const AXES: Frame = Frame {
    origin: [0.0, 0.0],
    bearing: 90.0,
};
/// The underside of the glass, a floor's height, and how much of it is the
/// blank glass under its windows.
const GROUND: f64 = 5.4;
const FLOOR: f64 = 3.78;
const BAND: f64 = 1.7;
const PANE: f64 = 1.5;

/// The slab and its core, `[u from, to]` and `[v from, to]`.
const SLAB: [[f64; 2]; 2] = [[-65.25, -31.25], [-33.0, -20.1]];
const CORE: [[f64; 2]; 2] = [[-56.0, -45.7], [-38.0, -15.2]];
const SHOULDERS: [[f64; 2]; 2] = [[-72.5, -31.7], [-37.4, -15.8]];
const WEST_SHOULDER: [[f64; 2]; 2] = [[-73.0, -60.0], [-33.0, -20.1]];
const SHOULDER_TOP: f64 = 31.9;
const SQUARE: [[f64; 2]; 2] = [[-59.3, -25.3], [64.7, 98.6]];
const LONG: [[f64; 2]; 12] = [
    [-98.5, -2.9],
    [-74.2, -2.9],
    [-74.2, 8.0],
    [-70.3, 8.0],
    [-70.3, 51.3],
    [-74.2, 51.3],
    [-74.2, 63.7],
    [-101.5, 63.7],
    [-101.5, 50.2],
    [-103.7, 50.2],
    [-100.4, 7.0],
    [-98.5, 7.0],
];

fn block([u, v]: [[f64; 2]; 2]) -> Vec<[f64; 2]> {
    AXES.block(u, v)
}

fn build(kit: &mut Kit) {
    slab(kit);
    let square = block(SQUARE);
    tower(kit, &square, 38.4, [BLACK, BLACK_BAND]);
    ground_floor(kit, &square, 5.6);
    let b = &mut kit.body;
    b.extrude(
        &block([[-49.0, -32.8], [70.0, 91.0]]),
        38.0,
        42.6,
        PLANT,
        ROOF,
    );
    tower(kit, &LONG, 23.6, [BLACK, BLACK_BAND]);
    ground_floor(kit, &LONG, 6.2);
    let plant = [[-88.0, 8.0], [-76.8, 8.0], [-76.8, 51.0], [-91.2, 51.0]];
    kit.body.extrude(&plant, 23.0, 28.0, PLANT, ROOF);
    // Their doors, toward the drive.
    for (at, facing) in [([-42.0, 97.2], 180.0), ([-71.7, 29.0], 90.0)] {
        let [x, z] = (DVec2::from(at) + dir(facing) * 0.1).to_array();
        kit.fine
            .doors([x, 0.0, z], facing, [2.0, 2.6], [BRONZE, LOBBY]);
    }
}

/// The tall tower: the slab, the core through it and the shoulders, a dark
/// slot where each meets the next, and a flag on the core.
fn slab(kit: &mut Kit) {
    let shoulders = block(SHOULDERS);
    for (plan, top) in [
        (&shoulders, SHOULDER_TOP),
        (&block(WEST_SHOULDER), SHOULDER_TOP),
        (&block(SLAB), 68.4),
        (&block(CORE), 72.4),
    ] {
        tower(kit, plan, top, [WINDOWS, SPANDREL]);
    }
    ground_floor(kit, &shoulders, 4.9);
    let [[u0, u1], [v0, v1]] = SHOULDERS;
    let s = &mut kit.signature;
    let up = [0.7, SHOULDER_TOP - GROUND - 0.3];
    for (from, to, cuts) in [
        ([u0, v0], [u1, v0], CORE[0]),
        ([u1, v0], [u1, v1], SLAB[1]),
        ([u1, v1], [u0, v1], CORE[0]),
        ([u0, v1], [u0, v0], SLAB[1]),
    ] {
        let wall = AXES.wall(from, to);
        // The ends of what stands through it, from the wall's first corner.
        let start = if from[0] == to[0] { from[1] } else { from[0] };
        let [a, b] = cuts.map(|c| (c - start).abs());
        for along in [a.min(b) - 0.3, a.max(b) + 0.3] {
            let [x, z] = wall.at(along, 0.09);
            let half = up[0] / 2.0;
            let slot = [[-half, 0.0], [half, 0.0], [half, up[1]], [-half, up[1]]];
            s.pane(&slot, [x, GROUND, z], wall.facing(), SLOT);
        }
    }
    // The rails round the roofs.
    for (outline, top) in [
        (shoulders, SHOULDER_TOP),
        (block(SLAB), 68.4),
        (block(CORE), 72.4),
    ] {
        let line = inset(&outline, 0.2);
        for (p, q) in line.iter().zip(line.iter().cycle().skip(1)) {
            let at = |p: &[f64; 2]| [p[0], top + 0.9, p[1]];
            kit.fine.bar(at(p), at(q), 0.07, RAIL);
            for post in stations(&[*p, *q], 3.0) {
                let foot = [post[0], top - 0.05, post[1]];
                kit.fine.bar(foot, at(&post), 0.06, RAIL);
            }
        }
    }
    flag(&mut kit.signature, [-50.4, -26.4]);
    // The way in from the drive, between the piers.
    let [x, z] = [SHOULDERS[0][1] - 1.4 + 0.1, -26.5];
    kit.fine
        .doors([x, 0.0, z], 90.0, [2.4, 2.8], [BRONZE, LOBBY]);
}

/// A glass shaft over `plan`, whose corners go clockwise, up to `top` m:
/// a band of windows on every floor over a blank one, blank glass above the
/// last, and thin mullions.
fn tower(kit: &mut Kit, plan: &[[f64; 2]], top: f64, [windows, band]: [Finish; 2]) {
    kit.body.extrude(plan, GROUND, top, windows, ROOF);
    let floors = ((top - GROUND - BAND) / FLOOR).floor() as u32;
    for wall in AXES.walls(plan) {
        let length = wall.length();
        for k in 0..=floors {
            let y = GROUND + FLOOR * f64::from(k);
            let height = if k == floors { top - y } else { BAND };
            wall.pane(&mut kit.signature, length / 2.0, y, [length, height], band);
        }
        let panes = (length / PANE).round().max(1.0) as usize;
        wall.uprights(&mut kit.fine, panes, [GROUND, top], 0.11, MULLION);
    }
}

/// The ground floor under a shaft: glass set back under a pale soffit, and
/// granite piers about `spacing` m apart along the edge.
fn ground_floor(kit: &mut Kit, plan: &[[f64; 2]], spacing: f64) {
    let glass = inset(plan, 1.4);
    kit.solid(plan);
    kit.body.extrude(&glass, 0.0, GROUND, LOBBY, ROOF);
    kit.body.extrude(
        &inset(plan, -0.12),
        GROUND - 0.3,
        GROUND + 0.05,
        SOFFIT,
        SOFFIT,
    );
    let line = inset(plan, 0.45);
    for (p, q) in line.iter().zip(line.iter().cycle().skip(1)) {
        let side = [*p, *q];
        let along = super::kit::bearing(*p, *q);
        let points = stations(&side, spacing);
        for at in &points[..points.len() - 1] {
            let pier = rect(*at, [1.5, 0.8], along);
            kit.body.extrude(&pier, 0.0, GROUND - 0.3, GRANITE, GRANITE);
        }
    }
}

/// The flag on the core's roof, on its pole at `at`.
fn flag(s: &mut Shapes, at: [f64; 2]) {
    const TOP: f64 = 81.7;
    const FLY: [f64; 2] = [4.4, 2.4];
    let [x, z] = at;
    s.bar([x, 72.3, z], [x, TOP, z], 0.22, POLE);
    // Seen from both sides, flying east.
    for facing in [0.0, 180.0] {
        let side = if facing == 0.0 { -1.0 } else { 1.0 };
        let out = dir(facing) * 0.02;
        let p = |by: f64| [x + out.x * by, TOP - FLY[1] - 0.1, z + out.y * by];
        let sheet =
            |u: f64, v: [f64; 2]| [[0.0, v[0]], [u * side, v[0]], [u * side, v[1]], [0.0, v[1]]];
        s.pane(&sheet(FLY[0], [0.0, FLY[1]]), p(1.0), facing, RED);
        for k in 0..3 {
            let v = FLY[1] * (2.0 * f64::from(k) + 1.0) / 7.0;
            let stripe = sheet(FLY[0], [v, v + FLY[1] / 7.0]);
            s.pane(&stripe, p(2.5), facing, WHITE);
        }
        let canton = sheet(FLY[0] * 0.4, [FLY[1] * 3.0 / 7.0, FLY[1]]);
        s.pane(&canton, p(4.0), facing, BLUE);
    }
}
