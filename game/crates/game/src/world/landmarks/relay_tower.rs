//! The old microwave relay tower on Communications Hill (1972), alone on
//! the bare crest above Highway 87: four fins of tan concrete 35 m tall set
//! like a pinwheel, with decks between them and four horn antennas, white
//! faces in rust-red cases, at the corners near the top.
//!
//! Sources: the plan of the fins and decks and every height are measured in
//! the USGS 3DEP point cloud of Santa Clara County (2020, public domain);
//! the antennas' shape and the colors are by eye from a photograph on
//! Wikimedia Commons. Of the small antennas only a few are here.

use super::kit::{dir, rect, Finish, Kit};
use super::theme_park::{paint, tube};
use super::Landmark;
use bevy::math::{DVec2, DVec3};

pub const RELAY_TOWER: Landmark = Landmark {
    name: "Communications Hill Tower",
    at: (37.2853, -121.8575),
    replaces: &[],
    bounds: [[-11.0, -2.5, -11.0], [7.0, 36.5, 7.0]],
    build,
};

const CONCRETE: Finish = Finish::Paint(0x998270, 0.9, 0.0);
const RUST: u32 = 0x9C4534;
const FACE: Finish = Finish::Paint(0xE6E9EA, 0.5, 0.0);
const PALE: Finish = Finish::Paint(0xD6D8D6, 0.6, 0.0);

/// The middle of the tower from its point, and the bearing one of its fins
/// points along.
const MIDDLE: DVec2 = DVec2::new(-1.9, -2.55);
const TURN: f64 = 39.0;

/// The lower decks' feet: each is 1.1 m deep.
const DECKS: [f64; 4] = [4.7, 8.6, 12.3, 19.3];

/// The point `u` m from the middle along the first fin's bearing and `v` m
/// to the right of it.
fn at(u: f64, v: f64) -> [f64; 2] {
    let p = MIDDLE + dir(TURN) * u + dir(TURN + 90.0) * v;
    [p.x, p.y]
}

fn build(kit: &mut Kit) {
    for k in 0..4 {
        let bearing = TURN + 90.0 * f64::from(k);
        let (out, right) = (dir(bearing), dir(bearing + 90.0));
        // The fin stands to one side of the middle.
        let root = MIDDLE + right * 0.85;
        let fin = [[-0.3, -2.0], [5.9, -2.0], [5.25, 34.9], [-0.3, 33.1]];
        let foot = [root.x, 0.0, root.y];
        kit.body.upright(&fin, foot, bearing + 90.0, 0.9, CONCRETE);
        // The deck near the top, past the fin on one side only.
        let deck = MIDDLE + out * 3.3 - right * 1.35;
        let deck = rect(deck.into(), [3.9, 4.1], bearing);
        kit.body.extrude(&deck, 28.5, 29.6, CONCRETE, CONCRETE);
        horn(kit, bearing + 45.0);
        let mast = MIDDLE + out * 1.6 - right * 1.2;
        let foot = [mast.x, 29.5, mast.y];
        kit.fine.bar(foot, [mast.x, 35.8, mast.y], 0.14, PALE);
        let panel = MIDDLE + out * 4.5 - right * 1.6;
        let panel = rect(panel.into(), [0.3, 0.5], bearing);
        kit.fine.extrude(&panel, 13.3, 16.0, PALE, PALE);
    }
    for foot in DECKS {
        let deck = rect(at(0.0, 0.0), [8.7, 8.7], TURN);
        kit.body
            .extrude(&deck, foot, foot + 1.1, CONCRETE, CONCRETE);
    }
    let wide = rect(at(0.0, 0.0), [10.9, 10.9], TURN);
    kit.body.extrude(&wide, 24.0, 25.1, CONCRETE, CONCRETE);
    let shaft = rect(at(0.0, 0.0), [2.2, 2.2], TURN);
    kit.body.extrude(&shaft, 0.0, 28.6, CONCRETE, CONCRETE);
    let base = rect(at(0.0, 0.0), [11.6, 11.6], TURN);
    kit.body.extrude(&base, -0.4, 1.4, CONCRETE, CONCRETE);
    kit.solid(&base);
}

/// A horn antenna on the wide deck, looking out toward `bearing`: a case
/// that widens upward, and its white face.
fn horn(kit: &mut Kit, bearing: f64) {
    let (out, right) = (dir(bearing), dir(bearing + 90.0));
    let ring = |far: f64, up: f64, [deep, wide]: [f64; 2]| -> Vec<DVec3> {
        let corner = |a: f64, b: f64| {
            let p = MIDDLE + out * (far + a * deep) + right * (b * wide);
            DVec3::new(p.x, up, p.y)
        };
        vec![
            corner(-1.0, -1.0),
            corner(-1.0, 1.0),
            corner(1.0, 1.0),
            corner(1.0, -1.0),
        ]
    };
    let rings = [
        ring(4.2, 22.6, [0.35, 0.35]),
        ring(5.0, 25.2, [0.7, 0.85]),
        ring(5.4, 28.3, [1.1, 1.55]),
    ];
    tube(&mut kit.body, &rings, paint(RUST));
    let middle = MIDDLE + out * 6.2;
    let face = [[-0.85, 25.4], [0.85, 25.4], [1.45, 28.2], [-1.45, 28.2]];
    kit.body
        .upright(&face, [middle.x, 0.0, middle.y], bearing, 0.7, FACE);
}
