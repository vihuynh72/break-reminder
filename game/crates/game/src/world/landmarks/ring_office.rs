//! The ring-shaped office north of Interstate 280 in Cupertino (2017): four
//! floors of curved glass on a circle 473 m across, with a white fin round
//! it at every floor and a dark roof of solar panels.
//!
//! It is drawn in four quarters from one point, so that they meet and each
//! keeps to the budget. The courtyard is open.
//!
//! Sources: the circles are fitted to OpenStreetMap's outline (© OpenStreetMap
//! contributors, ODbL), relation 5281838, to within 1.5 m, and to the USGS
//! 3DEP lidar of 2020 (public domain), which gives every height: the fins'
//! tops, the roof's slopes and the ridge. The finishes are by eye from
//! photographs on Wikimedia Commons, for shape and color only.

use super::kit::{arc, dir, Finish, Kit, Room};
use super::{Landmark, Replace};

pub const EAST: Landmark = Landmark {
    name: "Ring-Shaped Office",
    bounds: [[-192.5, -2.5, -71.0], [46.0, 24.0, 168.0]],
    build: |kit| quarter(kit, 90.0),
    ..NORTH
};

pub const NORTH: Landmark = Landmark {
    name: "Ring-Shaped Office, north-east",
    // In the ring's east side, where the ground is the floor's lowest.
    at: (37.334_230_1, -122.006_837_1),
    replaces: &[Replace::Containing(37.334_230_1, -122.006_837_1)],
    bounds: [[-192.5, -2.5, -307.0], [46.0, 24.0, -69.0]],
    build: |kit| quarter(kit, 0.0),
};

pub const SOUTH: Landmark = Landmark {
    name: "Ring-Shaped Office, south-west",
    bounds: [[-429.0, -2.5, -71.0], [-191.0, 24.0, 168.0]],
    build: |kit| quarter(kit, 180.0),
    ..NORTH
};

pub const WEST: Landmark = Landmark {
    name: "Ring-Shaped Office, north-west",
    bounds: [[-429.0, -2.5, -307.0], [-191.0, 24.0, -69.0]],
    build: |kit| quarter(kit, 270.0),
    ..NORTH
};

/// The ring's middle.
const MIDDLE: [f64; 2] = [-191.7, -69.8];
/// The glass on the outside and in the courtyard, and how far the fins
/// reach from each.
const GLASS: [f64; 2] = [232.0, 176.8];
const FINS: [f64; 2] = [236.4, 172.0];
/// The ground floor's level, the fins' tops and the roof's edge, over the
/// lowest ground.
const FLOOR: f64 = 1.3;
const LEVELS: [f64; 4] = [4.3, 8.6, 12.8, 16.9];
const EAVE: f64 = 17.9;
const RIDGE: f64 = 21.5;

/// Pieces of a quarter: outside, where one drives, and in the courtyard.
const STEPS: usize = 18;

const WHITE: Finish = Finish::Paint(0xEDF0EC, 0.35, 0.0);
const SOFFIT: Finish = Finish::Paint(0xDDE3DC, 0.4, 0.0);
const SHADOW: Finish = Finish::Paint(0x2B2D2D, 0.9, 0.0);
const SOLAR: Finish = Finish::Paint(0x0C1E36, 0.35, 0.0);
const RIM: Finish = Finish::Paint(0x23272E, 0.5, 0.0);
const SKYLIGHT: Finish = Finish::Paint(0x47617A, 0.15, 0.3);
/// The stone-colored walls of the rooms between the open floors.
const PODS: Finish = Finish::Paint(0x7F7F78, 0.5, 0.0);
const JOINT: Finish = Finish::Paint(0x24292B, 0.5, 0.0);
const OFFICES: Finish = Finish::Glass {
    room: Room::Office,
    tint: 0x4A5A5C,
    floor: 4.2,
    ground: 4.3,
};

/// The strip between two radii of the ring from one bearing to another.
fn strip([inner, outer]: [f64; 2], ends: [f64; 2], steps: usize) -> Vec<[f64; 2]> {
    let mut plan = arc(MIDDLE, outer, ends, steps);
    plan.extend(arc(MIDDLE, inner, ends, steps).into_iter().rev());
    plan
}

/// The quarter of the ring clockwise from bearing `from`.
fn quarter(kit: &mut Kit, from: f64) {
    let ends = [from, from + 90.0];
    let ring = |inner, outer| strip([inner, outer], ends, STEPS);
    let court = |inner, outer| strip([inner, outer], ends, STEPS / 2);
    kit.solid(&ring(FINS[1] + 4.0, GLASS[0] + 0.6));
    let b = &mut kit.body;
    // The glass stands on a white sill over a shadow. Each piece of it is
    // flat: a curved one's rooms are measured along the way it faces, so
    // they would shrink to slivers this far from the map's middle.
    for [glass, back, steps] in [[GLASS[0], 226.0, 18.0], [GLASS[1], 183.0, 9.0]] {
        let turn = 90.0 / steps;
        for k in 0..steps as usize {
            let a = from + turn * k as f64;
            let pane = strip([back, glass], [a, a + turn], 1);
            b.extrude(&pane, 0.0, EAVE - 0.6, OFFICES, SOLAR);
        }
    }
    b.extrude(&ring(231.0, 232.4), 0.0, FLOOR - 0.4, SHADOW, SHADOW);
    b.extrude(&ring(231.0, 232.7), FLOOR - 0.4, FLOOR, WHITE, WHITE);
    // The fins: thick at the glass and thin at their edge.
    for y in LEVELS {
        b.extrude(&ring(231.0, 233.8), y - 0.85, y + 0.3, SOFFIT, WHITE);
        b.extrude(&ring(231.0, FINS[0]), y - 0.4, y, WHITE, WHITE);
        b.extrude(&court(FINS[1], 178.0), y - 0.5, y + 0.1, WHITE, WHITE);
    }

    // The roof rises from both edges to a ridge of plant and skylights.
    let turn = 90.0 / STEPS as f64;
    for k in 0..STEPS {
        let a = from + turn * k as f64;
        for (edges, up) in [([233.6, 210.0], 180.0), ([175.2, 198.0], 0.0)] {
            let slope = strip(edges, [a, a + turn], 1);
            let bearing = a + turn / 2.0 + up;
            b.sloped(&slope, EAVE - 0.7, [EAVE, RIDGE], bearing, RIM, SOLAR);
        }
    }
    for [inner, outer] in [[197.5, 202.4], [205.6, 210.5]] {
        b.extrude(&ring(inner, outer), EAVE, 23.5, RIM, SOLAR);
    }
    b.extrude(&court(202.0, 206.0), EAVE, 22.6, SKYLIGHT, SKYLIGHT);

    // Behind the glass, walled rooms alternate with open floors.
    let flat = GLASS[0] * (turn / 2.0).to_radians().cos();
    let half = GLASS[0] * (turn / 2.0).to_radians().sin();
    for k in 0..STEPS {
        let out = from + turn * (k as f64 + 0.5);
        let p = dir(out) * (flat + 0.04);
        let at = [MIDDLE[0] + p.x, 0.0, MIDDLE[1] + p.y];
        for (level, y) in LEVELS.into_iter().enumerate().take(3) {
            let u = if level % 2 == 0 { -4.6 } else { 4.6 };
            let [low, high] = [y + 0.3, y + 3.35];
            let pod = [
                [u - 2.6, low],
                [u + 2.6, low],
                [u + 2.6, high],
                [u - 2.6, high],
            ];
            kit.signature.pane(&pod, at, out, PODS);
        }
        let joints = [-half, 0.0].map(|u| [[u, FLOOR], [u, EAVE - 1.0]]);
        kit.fine.strokes(at, out, &joints, 0.1, JOINT);
    }
}
