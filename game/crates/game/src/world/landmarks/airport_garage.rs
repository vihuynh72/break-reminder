//! The big garage across the terminal road at San José's airport (2010).
//! Its long curved side to Highway 87 is a dark metal mesh with a row of
//! raised hands on it five storeys tall, each made of white discs ("Hands",
//! by Christian Moeller); its side to the terminal is hung with bowed,
//! ribbed metal screens.
//!
//! Sources: the outline and the roof, 28.2 m up, are the county's, in the
//! map pack (OpenStreetMap's way 189013556 is the same building). The
//! screens and the hands are by eye from photographs on Wikimedia Commons
//! ("Hands, San Jose, California 2010", "Screen walls at the SJC parking
//! garage"), for shape only: the hands here are not the artist's.

use super::airport::{at, block, paint, plan, sheet, AXIS, CONCRETE, DARK, WHITE};
use super::kit::{bearing, circle, dir, inset, Finish, Kit};
use super::{Landmark, Replace};
use crate::world::facade::{tag, Pattern, Surface};
use crate::world::shape::triangulate;
use bevy::math::{DVec2, DVec3, Vec2};

pub const GARAGE: Landmark = Landmark {
    name: "San José Airport, garage",
    at: (37.364947, -121.922462),
    replaces: &[Replace::Containing(37.364947, -121.922462)],
    bounds: [[-185.0, -3.0, -140.0], [125.0, 29.5, 145.0]],
    build: garage,
};

/// The dark metal mesh, the decks' edges showing faintly through it.
const MESH: Finish = Finish::Panels {
    rgb: 0x5F6468,
    size: [50.0, 3.3],
    joint: 0.4,
    tone: 0.14,
};
const WALL: Finish = Finish::Panels {
    rgb: 0xB4B1A9,
    size: [6.0, 4.7],
    joint: 0.06,
    tone: 0.4,
};

/// The garage's screen, from its rounded north-west end along the side to
/// Highway 87 to the ramp at the south-east.
const SCREEN: [[f64; 2]; 11] = [
    [-188.0, -54.0],
    [-195.4, -50.2],
    [-198.4, -43.0],
    [-197.2, -32.0],
    [-188.3, -19.5],
    [-109.1, 14.4],
    [-72.8, 29.2],
    [-36.3, 41.3],
    [-2.8, 47.6],
    [57.5, 47.6],
    [130.7, 34.7],
];
/// The garage's face to the terminal.
const FRONT: f64 = -54.0;
/// The foot and the top of the mesh, and the line the hands stand under.
const MESH_FOOT: f64 = 5.0;
const MESH_TOP: f64 = 28.2;
const LINE: f64 = 23.6;

/// The metal screens on the garage's side to the terminal: each one's
/// south-east edge, where it stands off the wall, and its width.
const SCREENS: [f64; 5] = [88.0, 40.0, -8.0, -56.0, -104.0];
const SCREEN_WIDTH: f64 = 44.0;
/// A screen's bow at that edge, [out, up] m.
const BOW: [[f64; 2]; 6] = [
    [0.9, 4.8],
    [2.2, 8.0],
    [3.1, 12.0],
    [3.2, 16.0],
    [2.6, 20.0],
    [1.5, 23.4],
];

fn garage(kit: &mut Kit) {
    let mut outline = SCREEN.to_vec();
    outline.extend([[131.0, 3.2], [113.0, 3.0], [113.0, FRONT]]);
    let outline = plan(&outline);
    kit.solid(&outline);
    let body = &mut kit.body;
    body.extrude(&outline, 0.0, MESH_FOOT - 0.4, WALL, CONCRETE);
    let gap = inset(&outline, 0.35);
    body.extrude(&gap, MESH_FOOT - 0.4, MESH_FOOT, DARK, CONCRETE);
    body.extrude(&outline, MESH_FOOT, MESH_TOP, MESH, CONCRETE);
    // The open ground floor toward the terminal, between columns.
    let open = block([-180.0, 111.0], [FRONT - 0.15, FRONT + 0.2]);
    body.extrude(&open, 0.4, 4.3, DARK, DARK);
    for k in 0..21 {
        let u = -176.0 + 14.0 * f64::from(k);
        let column = block([u, u + 1.1], [FRONT - 0.6, FRONT]);
        kit.fine
            .extrude(&column, 0.0, MESH_FOOT, CONCRETE, CONCRETE);
    }
    screens(kit);
    hands(kit);

    // The ramp's drum: a deck every 3.9 m round a dark well.
    let middle = at(127.5, -12.3);
    let drum = circle(middle, 14.0, 12);
    let well = circle(middle, 13.0, 12);
    kit.body.extrude(&well, 0.0, 27.0, DARK, CONCRETE);
    for k in 0..7 {
        let y = 3.2 + 3.9 * f64::from(k);
        kit.body.extrude(&drum, y, y + 1.1, CONCRETE, CONCRETE);
    }
    kit.solid(&drum);
}

fn screens(kit: &mut Kit) {
    let light = paint(0x9BA0A3, 0.4, 0.4, Pattern::Slats);
    let dark = paint(0x74797D, 0.4, 0.4, Pattern::Slats);
    let back = paint(0x5A5E62, 0.7, 0.2, Pattern::Flat);
    // One white arc runs across them all, from the ground at the north-west
    // up to six tenths of their height.
    let arc_at = |u: f64| {
        let s = ((SCREENS[0] - u) / 232.0).min(0.998);
        0.64 * (1.0 - s * s).sqrt()
    };
    for edge in SCREENS {
        // Along the wall north-west and out from it, turned right round
        // from the terminals' own way; the far edge lies near the wall.
        let place = |[along, out, y]: [f64; 3]| {
            let off = 1.0 - 0.8 * along / SCREEN_WIDTH;
            let [x, z] = at(edge - along, FRONT - 0.3 - out * off);
            [x, y, z]
        };
        let split = |along: f64| arc_at(edge - along);
        let lower = |s: f64, r: f64| [SCREEN_WIDTH * s, split(SCREEN_WIDTH * s) * r];
        let upper = |s: f64, r: f64| {
            let low = split(SCREEN_WIDTH * s);
            [SCREEN_WIDTH * s, low + (1.0 - low) * r]
        };
        let body = &mut kit.body;
        sheet(body, &BOW, [5, 4], 0.2, lower, place, [dark, back]);
        sheet(body, &BOW, [5, 3], 0.2, upper, place, [light, back]);
        // The white edge standing off the wall, and its struts.
        for w in BOW.windows(2) {
            let [a, b] = [w[0], w[1]].map(|[out, y]| place([-0.2, out, y]));
            body.bar(a, b, 0.45, WHITE);
            let wall = at(edge + 0.2, FRONT);
            let foot = [wall[0], w[1][1], wall[1]];
            kit.fine.bar(a, foot, 0.2, WHITE);
        }
        // The decks seen past that edge, dark between their walls.
        let gap = |out: f64| block([edge + 0.6, edge + 3.6], [FRONT - out, FRONT + 0.2]);
        kit.fine.extrude(&gap(0.1), 5.4, LINE, DARK, DARK);
        for k in 0..5 {
            let y = 5.6 + 3.7 * f64::from(k);
            kit.fine.extrude(&gap(0.3), y, y + 1.1, CONCRETE, CONCRETE);
        }
    }
    // The way in, under its canopy.
    let canopy = block([-22.0, 6.0], [FRONT - 7.0, FRONT]);
    kit.body.extrude(&canopy, 4.7, 5.4, WHITE, WHITE);
    let [x, z] = at(-14.0, FRONT - 6.6);
    let ink = Finish::Paint(0xE4E6E7, 0.5, 0.2);
    kit.fine
        .weighted_letters([x, 5.4, z], AXIS + 90.0, "PARKING", 1.5, 0.16, ink);
}

/// Raised hands, their forearms cut off at the foot: outlines
/// counter-clockwise, [right, up] in shares of their height.
const HANDS: [&[[f64; 2]]; 4] = [
    // Open, its fingers apart.
    &[
        [-0.06, 0.0],
        [0.06, 0.0],
        [0.055, 0.22],
        [0.085, 0.41],
        [0.1, 0.59],
        [0.135, 0.74],
        [0.126, 0.764],
        [0.1, 0.76],
        [0.06, 0.63],
        [0.047, 0.645],
        [0.042, 0.935],
        [0.024, 0.95],
        [0.005, 0.935],
        [-0.007, 0.71],
        [-0.025, 1.0],
        [-0.045, 1.016],
        [-0.065, 1.0],
        [-0.07, 0.72],
        [-0.1, 0.968],
        [-0.122, 0.982],
        [-0.14, 0.963],
        [-0.125, 0.63],
        [-0.14, 0.53],
        [-0.257, 0.62],
        [-0.289, 0.621],
        [-0.297, 0.59],
        [-0.2, 0.44],
        [-0.154, 0.28],
        [-0.066, 0.118],
    ],
    // Bent at the wrist, its fingers hanging.
    &[
        [0.12, 0.0],
        [0.27, 0.0],
        [0.215, 0.35],
        [0.19, 0.55],
        [0.14, 0.72],
        [0.05, 0.85],
        [-0.06, 0.92],
        [-0.15, 0.86],
        [-0.28, 0.6],
        [-0.274, 0.567],
        [-0.24, 0.565],
        [-0.13, 0.7],
        [-0.21, 0.44],
        [-0.198, 0.414],
        [-0.17, 0.42],
        [-0.06, 0.62],
        [-0.1, 0.36],
        [-0.084, 0.334],
        [-0.055, 0.345],
        [0.03, 0.57],
        [0.06, 0.4],
        [0.105, 0.2],
    ],
    // Straight, its fingers nearly closed.
    &[
        [-0.06, 0.0],
        [0.07, 0.0],
        [0.075, 0.25],
        [0.12, 0.42],
        [0.125, 0.6],
        [0.115, 0.8],
        [0.09, 0.95],
        [0.074, 0.971],
        [0.05, 0.96],
        [0.035, 0.76],
        [0.005, 1.0],
        [-0.018, 1.018],
        [-0.04, 1.0],
        [-0.045, 0.74],
        [-0.075, 0.93],
        [-0.099, 0.941],
        [-0.115, 0.92],
        [-0.1, 0.6],
        [-0.17, 0.7],
        [-0.197, 0.697],
        [-0.2, 0.67],
        [-0.13, 0.47],
        [-0.09, 0.27],
    ],
    // Two fingers up, the thumb and the others wide.
    &[
        [-0.02, 0.0],
        [0.12, 0.0],
        [0.1, 0.3],
        [0.14, 0.48],
        [0.12, 0.64],
        [0.2, 0.86],
        [0.19, 0.889],
        [0.16, 0.885],
        [0.06, 0.68],
        [0.035, 0.94],
        [0.013, 0.958],
        [-0.01, 0.94],
        [-0.02, 0.66],
        [-0.15, 0.81],
        [-0.179, 0.809],
        [-0.185, 0.78],
        [-0.07, 0.55],
        [-0.19, 0.51],
        [-0.212, 0.487],
        [-0.195, 0.46],
        [-0.05, 0.42],
        [-0.04, 0.25],
    ],
];

/// The hands along the screen, made of white discs on the mesh: a bright
/// row, and a fainter one of others behind it, seen between them.
fn hands(kit: &mut Kit) {
    // Which hand, its height, m, and whether it is turned over.
    let row = [
        (0, 16.5, false),
        (2, 14.0, true),
        (1, 17.0, false),
        (0, 15.0, true),
        (3, 16.0, false),
        (2, 17.0, false),
        (1, 14.5, true),
        (3, 17.0, true),
    ];
    let layers = [
        (&mut kit.signature, 0xDCDEE0, 0.10, 0.5, 0),
        (&mut kit.fine, 0x85898C, 0.05, 0.0, 3),
    ];
    for (shapes, rgb, off, shift, start) in layers {
        let surface = Surface::Panels {
            rgb,
            size: [0.2, 0.2],
            joint: 0.06,
            tone: 0.7,
        };
        let discs = tag(0, 0, surface);
        let mut next = row.iter().cycle().skip(start);
        for w in SCREEN.windows(2) {
            let [a, b] = [w[0], w[1]].map(|[u, v]| DVec2::from(at(u, v)));
            let (long, ahead) = (a.distance(b), (b - a).normalize());
            // The screen runs clockwise seen from above: out is on the left.
            let out = DVec2::new(ahead.y, -ahead.x);
            let count = (long / 7.0).floor().max(1.0);
            for k in 0..count as usize {
                let &(which, height, turned) = next.next().expect("a cycle never ends");
                let mut hand: Vec<DVec2> = HANDS[which]
                    .iter()
                    .map(|&[u, v]| DVec2::new(if turned { -u } else { u }, v) * height)
                    .collect();
                if turned {
                    hand.reverse();
                }
                // Kept off the screen's corners. Right, seen from in front,
                // is back along the screen.
                let left = hand.iter().fold(0.0, |m: f64, q| m.max(-q.x));
                let right = hand.iter().fold(0.0, |m: f64, q| m.max(q.x));
                let scale = (long / (left + right)).min(1.0);
                let along = long * (k as f64 + shift) / count;
                let along = along.clamp(right * scale, (long - left * scale).max(right * scale));
                // Neighbours whose fingers cross lie one over the other.
                let foot = a + ahead * along + out * (off + 0.03 * (k % 2) as f64);
                let normal = DVec3::new(out.x, 0.0, out.y).as_vec3();
                let first = shapes.geometry.vertex_count();
                for q in hand.iter().map(|&q| q * scale) {
                    let p = foot - ahead * q.x;
                    let p = shapes.world([p.x, MESH_FOOT + 0.3 + q.y, p.y]);
                    // The discs' rows run aslant, so they do not read as tiles.
                    let uv = DVec2::from_angle(0.5).rotate(q);
                    let uv = Vec2::new((uv.x / 3.0) as f32, uv.y as f32);
                    shapes.geometry.vertex(p, normal, uv, discs);
                }
                // Clockwise in (u, -v): counter-clockwise from in front.
                let flat: Vec<DVec2> = hand.iter().map(|q| DVec2::new(q.x, -q.y)).collect();
                for t in triangulate(&flat) {
                    let [a, b, c] = t.map(|k| first + k as u32);
                    shapes.geometry.triangle(a, b, c);
                }
            }
        }
    }
    // The line over the hands, where the plain top storey starts.
    for w in SCREEN.windows(2) {
        let [a, b] = [w[0], w[1]].map(|[u, v]| DVec2::from(at(u, v)));
        let facing = bearing(a.to_array(), b.to_array()) - 90.0;
        let (half, middle) = (a.distance(b) / 2.0, (a + b) / 2.0 + dir(facing) * 0.06);
        let line = [[[-half, 0.0], [half, 0.0]]];
        let grey = Finish::Paint(0x8A8F93, 0.6, 0.2);
        kit.fine
            .strokes([middle.x, LINE, middle.y], facing, &line, 0.3, grey);
    }
}
