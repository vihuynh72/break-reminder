//! The seven shelters on the island in the terminal road, before Terminal B
//! of San José's airport: long white roofs like opened wings, each on a row
//! of round posts with a fence of glass between them.
//!
//! Outlines and heights are OpenStreetMap's ways 366017862 to 366017868
//! (© OpenStreetMap contributors, ODbL); the rest is by eye from a
//! photograph.

use super::airport::{at, block, AXIS, WHITE};
use super::kit::{circle, Finish, Kit};
use super::{Landmark, Replace};

pub const SHELTERS: Landmark = Landmark {
    name: "San José Airport, shelters",
    at: (37.364461, -121.923092),
    replaces: &[
        Replace::Containing(37.365269, -121.923975),
        Replace::Containing(37.364770, -121.923430),
        Replace::Containing(37.364461, -121.923092),
        Replace::Containing(37.364027, -121.922617),
        Replace::Containing(37.363718, -121.922280),
        Replace::Containing(37.363284, -121.921805),
        Replace::Containing(37.362971, -121.921463),
    ],
    bounds: [[-100.0, -3.0, -115.0], [160.0, 6.0, 185.0]],
    build: shelters,
};

/// Where each begins and ends along the road, m.
const ROOFS: [[f64; 2]; 7] = [
    [-145.5, -92.5],
    [-62.5, -28.5],
    [-17.5, 17.5],
    [47.5, 80.5],
    [92.5, 126.5],
    [156.5, 190.5],
    [202.5, 236.5],
];
/// A roof's section, [across, up] m.
const WING: [[f64; 2]; 6] = [
    [-2.6, 5.05],
    [0.0, 4.45],
    [2.6, 5.05],
    [2.6, 5.2],
    [0.0, 4.85],
    [-2.6, 5.2],
];

fn shelters(kit: &mut Kit) {
    let glass = Finish::Paint(0xB9C9C4, 0.2, 0.0);
    for [from, to] in ROOFS {
        let [x, z] = at((from + to) / 2.0, 0.0);
        kit.body.upright(&WING, [x, 0.0, z], AXIS, to - from, WHITE);
        let count = ((to - from - 4.0) / 10.0).round();
        for k in 0..=count as usize {
            let u = from + 2.0 + (to - from - 4.0) * k as f64 / count;
            let post = circle(at(u, 0.0), 0.2, 8);
            kit.body.extrude(&post, 0.0, 4.7, WHITE, WHITE);
        }
        let fence = block([from + 2.0, to - 2.0], [-0.04, 0.04]);
        kit.fine.extrude(&fence, 0.15, 1.35, glass, glass);
        kit.solid(&block([from + 1.8, to - 1.8], [-0.2, 0.2]));
    }
}
