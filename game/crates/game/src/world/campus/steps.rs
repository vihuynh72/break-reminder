//! What rises from the campus ground and stops the car: flights of steps
//! and low walls.
//!
//! The map's terrain is smoother than the campus, so a flight cannot climb
//! to a real terrace; it is drawn as the few risers OpenStreetMap's line
//! suggests, up to a landing at its top end, its treads stretched into
//! terraces where the line is long. Steps against a building are the
//! building's, so flights that end at one are left to it.

use super::osm::LINES;
use super::plan::Stroke;
use super::{point, Lot};
use crate::world::landmarks::kit::{bearing, rect, Finish};
use bevy::math::DVec2;

const CONCRETE: Finish = Finish::Paint(0xa9a69f, 0.9, 0.0);
/// A riser, the shortest and longest tread, and the longest landing, m.
const RISER: f64 = 0.15;
const TREAD: [f64; 2] = [0.3, 0.45];
const LANDING: f64 = 1.2;
/// The most risers drawn in one flight.
const RISERS: usize = 5;
/// A low wall's height and thickness, m.
const WALL: [f64; 2] = [0.9, 0.3];
/// Steps whose top end is this near a building are the building's.
const AGAINST: f64 = 1.5;

pub fn build(lot: &mut Lot) {
    for line in LINES {
        let path: Vec<DVec2> = line.path.iter().map(|&p| point(p)).collect();
        match line.stroke {
            Stroke::Steps
                if lot.owns(line.path[0]) && !lot.at_building(path[path.len() - 1], AGAINST) =>
            {
                flight(
                    lot,
                    line.path[0],
                    path[0],
                    path[path.len() - 1],
                    f64::from(line.width),
                )
            }
            Stroke::Wall if lot.owns(line.path[0]) => wall(lot, line.path[0], &path),
            _ => {}
        }
    }
}

/// A flight `width` wide from `foot` up to `top`, its last tread a landing.
fn flight(lot: &mut Lot, at: [f32; 2], foot: DVec2, top: DVec2, width: f64) {
    let length = foot.distance(top);
    if length < TREAD[0] {
        return;
    }
    let risers = ((length / TREAD[1]).ceil() as usize).clamp(1, RISERS);
    let landing = (length / risers as f64).clamp(TREAD[0], LANDING);
    let tread = (length - landing) / (risers - 1).max(1) as f64;
    let mut kit = lot.kit(at);
    let o = kit.origin();
    let local = |p: DVec2| [p.x - o.x, p.y - o.z];
    let along = bearing(local(foot), local(top));
    let dir = (top - foot) / length;
    for k in 0..risers {
        let (from, to) = (
            tread * k as f64,
            if k + 1 == risers {
                tread * k as f64 + landing
            } else {
                tread * (k + 1) as f64
            },
        );
        let middle = local(foot + dir * (from + to) / 2.0);
        let outline = rect(middle, [to - from, width], along);
        kit.fine
            .extrude(&outline, 0.0, RISER * (k + 1) as f64, CONCRETE, CONCRETE);
    }
    kit.solid(&rect(local((foot + top) / 2.0), [length, width], along));
    lot.keep(kit);
}

/// A low wall along `path`.
fn wall(lot: &mut Lot, at: [f32; 2], path: &[DVec2]) {
    let mut kit = lot.kit(at);
    let o = kit.origin();
    let local = |p: DVec2| [p.x - o.x, p.y - o.z];
    for (k, w) in path.windows(2).enumerate() {
        let (a, b) = (local(w[0]), local(w[1]));
        // Pieces overlap at the bends; every other one stands a little
        // taller, so their tops do not flicker where they meet.
        let length = w[0].distance(w[1]) + WALL[1];
        let height = WALL[0] + 0.004 * (k % 2) as f64;
        let outline = rect(local((w[0] + w[1]) / 2.0), [length, WALL[1]], bearing(a, b));
        kit.fine.extrude(&outline, 0.0, height, CONCRETE, CONCRETE);
        kit.solid(&outline);
    }
    lot.keep(kit);
}
