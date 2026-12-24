//! The Triangle Building beside Interstate 280 at Lawrence Expressway in
//! San José (1981): a wedge of six floors in plan a triangle, its sides
//! smoked glass in bands of dark and light, and up each of its three sharp
//! corners a blade of tan concrete with a deck across the corner at every
//! floor.
//!
//! Sources: the outline is the one the map has of it (Santa Clara County);
//! the heights and the machine room are measured in the USGS 3DEP point
//! cloud of Santa Clara County (2020, public domain); the glass and the
//! corners are by eye from a photograph on Wikimedia Commons.

use super::kit::{Finish, Kit, Room};
use super::office_walls::{Wall, ROOF};
use super::{Landmark, Replace};
use bevy::math::DVec2;

pub const TRIANGLE_BUILDING: Landmark = Landmark {
    name: "Triangle Building",
    at: (37.32234, -121.9969),
    replaces: &[Replace::Containing(37.32234, -121.9969)],
    bounds: [[-39.0, -1.5, -43.0], [24.0, 30.5, 27.0]],
    build,
};

/// Its corners, x and z, clockwise seen from above.
const CORNERS: [[f64; 2]; 3] = [[-36.4, -11.3], [21.4, -40.6], [18.3, 24.6]];
const FLOOR: f64 = 4.2;
const TOP: f64 = 25.6;
/// How far from its point each corner's glass begins, along both sides.
const CUT: f64 = 5.0;

const GLASS: Finish = Finish::Glass {
    room: Room::Office,
    tint: 0x36434E,
    floor: FLOOR as f32,
    ground: FLOOR as f32,
};
const LIGHT: Finish = Finish::Paint(0x666F7B, 0.6, 0.1);
const LINE: Finish = Finish::Paint(0x252B31, 0.6, 0.0);
const CONCRETE: Finish = Finish::Paint(0xBDAA8A, 0.9, 0.0);
const MACHINES: Finish = Finish::Paint(0xA69C8C, 0.9, 0.0);

fn build(kit: &mut Kit) {
    let [a, b, c] = CORNERS.map(DVec2::from);
    let toward = |p: DVec2, q: DVec2, by: f64| p + (q - p).normalize() * by;
    let mut plan = Vec::new();
    for (before, corner, after) in [(c, a, b), (a, b, c), (b, c, a)] {
        let ends = [toward(corner, before, CUT), toward(corner, after, CUT)];
        plan.extend(ends.map(|p| p.to_array()));
        // The blade up the corner, and the decks between it and the glass.
        let inward = ((ends[0] + ends[1]) / 2.0 - corner).normalize();
        let half = inward.perp() * 0.7;
        let (tip, back) = (corner - inward * 0.6, corner + inward * 3.4);
        let blade = [tip - half, back - half, back + half, tip + half];
        let blade = blade.map(|p| p.to_array());
        kit.body.extrude(&blade, 0.0, 26.9, CONCRETE, CONCRETE);
        let deck = [ends[0], corner, ends[1]].map(|p| p.to_array());
        for k in 1..=6 {
            let y = FLOOR * f64::from(k);
            kit.body
                .extrude(&deck, y - 0.75, y + 0.95, CONCRETE, CONCRETE);
        }
    }
    kit.body.extrude(&plan, 0.0, TOP, GLASS, ROOF);
    kit.solid(&CORNERS);
    // The long sides, past the cut corners.
    for k in [1, 3, 5] {
        let wall = Wall::between(plan[k], plan[(k + 1) % 6]);
        let length = wall.length();
        for k in 0..5 {
            let y = 4.6 + FLOOR * f64::from(k);
            let band = [length - 0.1, FLOOR / 2.0];
            wall.pane(&mut kit.signature, length / 2.0, y, band, LIGHT);
        }
        let bays = (length / 1.6).round() as usize;
        wall.uprights(&mut kit.fine, bays, [0.1, TOP - 0.1], 0.09, LINE);
    }
    let machines = [
        [-11.0, -9.0],
        [1.4, -15.8],
        [9.5, -10.0],
        [9.5, 3.5],
        [1.8, 6.4],
        [-10.5, -2.4],
    ];
    kit.body.extrude(&machines, TOP - 0.1, 29.3, MACHINES, ROOF);
}
