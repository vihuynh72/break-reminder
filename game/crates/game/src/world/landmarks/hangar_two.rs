//! Hangar Two at Moffett Field (1943), across the runways from Hangar One:
//! a barrel of timber arches 303 m long and 53 m tall under a grey-green
//! roof. A portal stands free before each end, four concrete piers with a
//! brown timber box girder between them that sticks out past both sides,
//! and six tall pale doors hang under it.
//!
//! Sources: the outline is OpenStreetMap's (way 23630854, © OpenStreetMap
//! contributors, ODbL). The section of the roof, the girders, the piers and
//! the sheds are measured in the USGS 3DEP point cloud of Santa Clara
//! County (2020, public domain). The doors, the windows and the colors are
//! by eye from the Historic American Engineering Record's photographs of
//! its twin, Hangar Three, taken down in 2024.

use super::kit::{dir, rect, Finish, Kit, Room};
use super::theme_park::{paint, tube};
use super::Landmark;
use bevy::math::{DVec2, DVec3};

/// The hangar stands past the edge of the map, so its point is on the
/// nearest ground there is, 190 m south of its doors.
pub const HANGAR_TWO: Landmark = Landmark {
    name: "Hangar Two",
    at: (37.4131, -122.0440),
    replaces: &[],
    bounds: [[-92.0, -6.5, -528.0], [131.0, 53.5, -178.0]],
    build,
};

/// The bearing along the hangar from north to south.
const AXIS: f64 = 157.8;
/// The middle of the barrel from the point, and the ground there, which
/// lies lower.
const MIDDLE: DVec2 = DVec2::new(20.9, -352.5);
const GROUND: f64 = -1.4;
/// Half of the barrel's length.
const BARREL: f64 = 151.5;
/// Half the barrel's width at each height, from below the ground up.
const SECTION: [[f64; 2]; 12] = [
    [45.9, -4.0],
    [42.0, 9.2],
    [38.0, 19.4],
    [34.0, 27.0],
    [30.0, 33.3],
    [26.0, 38.7],
    [22.0, 42.8],
    [18.0, 46.2],
    [14.0, 49.0],
    [10.0, 50.8],
    [5.0, 52.6],
    [0.0, 53.4],
];
/// The girder: half its length, its foot and top, and its near and far side
/// along the hangar.
const GIRDER: f64 = 46.6;
const BEAM: [f64; 2] = [37.7, 44.0];
const SIDES: [f64; 2] = [155.5, 162.6];

const ROOF: Finish = Finish::Panels {
    rgb: 0x8D9C92,
    size: [12.0, 1.8],
    joint: 0.08,
    tone: 0.12,
};
const CONCRETE: Finish = Finish::Panels {
    rgb: 0xB9B4A5,
    size: [12.0, 1.8],
    joint: 0.06,
    tone: 0.12,
};
const DOOR: Finish = Finish::Panels {
    rgb: 0xCBCABD,
    size: [1.9, 1.25],
    joint: 0.05,
    tone: 0.16,
};
const TIMBER: Finish = Finish::Paint(0x5E4534, 0.85, 0.0);
const SHED: Finish = Finish::Paint(0xD9C9A6, 0.8, 0.0);
const GLASS: Finish = Finish::Glass {
    room: Room::Service,
    tint: 0x4A565C,
    floor: 8.0,
    ground: 8.0,
};

/// A point `u` m across toward the east side, `y` over the ground and `v`
/// along toward the south doors, from the middle of the hangar.
fn at(u: f64, y: f64, v: f64) -> [f64; 3] {
    let p = MIDDLE + dir(AXIS - 90.0) * u + dir(AXIS) * v;
    [p.x, GROUND + y, p.y]
}

/// A box standing on the ground: how far across and along it reaches, and
/// its foot and top.
fn block(kit: &mut Kit, u: [f64; 2], v: [f64; 2], y: [f64; 2], finish: Finish) {
    let [x, _, z] = at((u[0] + u[1]) / 2.0, 0.0, (v[0] + v[1]) / 2.0);
    let outline = rect([x, z], [(v[1] - v[0]).abs(), (u[1] - u[0]).abs()], AXIS);
    kit.body
        .extrude(&outline, GROUND + y[0], GROUND + y[1], finish, finish);
}

fn build(kit: &mut Kit) {
    let left = SECTION[..SECTION.len() - 1].iter().rev();
    let section: Vec<[f64; 2]> = SECTION
        .iter()
        .copied()
        .chain(left.map(|&[u, y]| [-u, y]))
        .collect();
    let middle = at(0.0, 0.0, 0.0);
    kit.body.upright(&section, middle, AXIS, 2.0 * BARREL, ROOF);
    // The low vent along the ridge.
    block(kit, [-2.2, 2.2], [-146.0, 146.0], [52.6, 54.2], ROOF);
    for (side, wide, high) in [(1.0, 46.9, 7.8), (-1.0, 45.4, 5.0)] {
        shed(kit, side, wide, high);
    }
    for end in [1.0, -1.0] {
        portal(kit, end);
    }
    let [u, _] = SECTION[0];
    let foot = [(-u, -BARREL), (u, -BARREL), (u, BARREL), (-u, BARREL)].map(|(u, v)| {
        let [x, _, z] = at(u, 0.0, v);
        [x, z]
    });
    kit.solid(&foot);
}

/// The shops along the foot of the roof, `wide` m from the middle and
/// `high` m tall, with a window in every other bay.
fn shed(kit: &mut Kit, side: f64, wide: f64, high: f64) {
    let u = [side * 41.0, side * wide];
    block(kit, u, [-BARREL + 0.5, BARREL - 0.5], [-4.0, high], SHED);
    for k in -10..=10 {
        let sill = at(side * (wide + 0.12), 0.0, 14.0 * f64::from(k));
        let window = [[-3.2, 1.4], [3.2, 1.4], [3.2, 3.9], [-3.2, 3.9]];
        kit.signature.pane(&window, sill, AXIS - 90.0 * side, GLASS);
    }
}

/// The portal before the south `end` (1) or the north (-1).
fn portal(kit: &mut Kit, end: f64) {
    let [near, far] = SIDES;
    let along = |a: f64, b: f64| [end * a, end * b];
    block(kit, [-GIRDER, GIRDER], along(near, far), BEAM, TIMBER);
    for side in [-1.0, 1.0] {
        let u = [side * 33.2, side * 39.0];
        for (a, b) in [(near - 2.3, near - 0.02), (far + 0.02, far + 2.5)] {
            block(kit, u, along(a, b), [-4.0, 45.2], CONCRETE);
        }
    }
    // Six leaves on tracks of their own, the middle ones outermost, each
    // with a window at its foot.
    for k in 0..6 {
        let u = -33.6 + 11.2 * f64::from(k);
        let track = near + 1.0 + 1.7 * f64::from([0, 1, 2, 2, 1, 0][k as usize]);
        let leaf = along(track, track + 1.2);
        block(kit, [u, u + 11.2], leaf, [-4.0, BEAM[0]], DOOR);
        let sill = at(u + 5.6, 0.0, end * (track + 1.3));
        let window = [[-1.1, 2.2], [1.1, 2.2], [1.1, 4.0], [-1.1, 4.0]];
        let facing = if end > 0.0 { AXIS } else { AXIS + 180.0 };
        kit.signature.pane(&window, sill, facing, GLASS);
    }
    // The roof comes down over the gap onto the girder.
    let crown: Vec<[f64; 2]> = SECTION[6..].to_vec();
    let mut arch = vec![[20.8, BEAM[1] - 0.3]];
    arch.extend(crown.iter().skip(1));
    let left: Vec<[f64; 2]> = arch[..arch.len() - 1]
        .iter()
        .rev()
        .map(|&[u, y]| [-u, y])
        .collect();
    arch.extend(left);
    let ring = |v: f64, share: f64| -> Vec<DVec3> {
        let foot = BEAM[1] - 0.3;
        arch.iter()
            .map(|&[u, y]| DVec3::from(at(end * u, foot + (y - foot) * share, end * v)))
            .collect()
    };
    let rings = [ring(BARREL - 0.5, 1.0), ring(far - 0.4, 0.09)];
    tube(&mut kit.body, &rings, paint(0x8D9C92));
}
