//! The Administration Building of San José State University, near San
//! Fernando Street: two flat-roofed floors of beige stucco round a court
//! open to the west, its long faces shaded by deep bands of dark horizontal
//! louvres on both floors, its blank west end lettered ADMINISTRATION over
//! the door.
//!
//! Sources: the outline and its height, 7.13 m, are OpenStreetMap's way
//! 25774774 (© OpenStreetMap contributors, ODbL), simplified to half a
//! meter. The louvres, the lettering and the colors are by eye from the
//! photograph "Administration Building (San José State University) -
//! DSC03909.JPG" on Wikimedia Commons, for shape and color only.

use super::kit::{dir, rect, Finish, Kit};
use super::{Landmark, Replace};

pub const ADMINISTRATION: Landmark = Landmark {
    name: "Administration Building",
    // The middle of OpenStreetMap's outline.
    at: (37.336656, -121.883069),
    replaces: &[Replace::Containing(37.336656, -121.883069)],
    bounds: [[-36.0, -1.5, -48.0], [46.0, 9.0, 36.0]],
    build,
};

/// Beige stucco, cooler than it is because the sun warms it.
const STUCCO: Finish = Finish::Stucco(0xDCCFB4);
const LOUVRES: Finish = Finish::Slats(0x4C5156, 0.6, 0.3);
const GLASS: Finish = Finish::Paint(0x262B2F, 0.2, 0.6);
const LETTERS: Finish = Finish::Paint(0x6A6356, 0.8, 0.0);
const COPING: Finish = Finish::Paint(0xB9BCBF, 0.5, 0.5);
const ROOF: Finish = Finish::Deck(0);

/// The campus grid toward 10th Street and toward San Salvador Street.
const ALONG: f64 = 58.6;
const SOUTH: f64 = ALONG + 90.0;
const WEST: f64 = ALONG + 180.0;
const TOP: f64 = 7.13;

/// The point `u` m toward 10th Street and `v` m toward San Salvador Street
/// from OpenStreetMap's middle.
fn at(u: f64, v: f64) -> [f64; 2] {
    let p = dir(ALONG) * u + dir(SOUTH) * v;
    [p.x, p.y]
}

fn block([u0, u1]: [f64; 2], [v0, v1]: [f64; 2]) -> Vec<[f64; 2]> {
    rect(
        at((u0 + u1) / 2.0, (v0 + v1) / 2.0),
        [u1 - u0, v1 - v0],
        ALONG,
    )
}

fn build(kit: &mut Kit) {
    let outline: Vec<[f64; 2]> = PLAN.iter().map(|&[u, v]| at(u, v)).collect();
    kit.body.extrude(&outline, 0.0, TOP, STUCCO, ROOF);
    kit.solid(&outline);
    let f = &mut kit.fine;
    // Louvres on both floors of the north and east faces, and the south.
    for (u, v) in [
        ([-14.8, 34.8], [-32.6, -31.6]),
        ([34.3, 35.3], [-31.6, 25.4]),
        ([-12.6, 34.1], [25.0, 26.0]),
    ] {
        for (from, to) in [(0.9, 2.9), (4.3, 6.3)] {
            f.extrude(&block(u, v), from, to, LOUVRES, LOUVRES);
        }
    }
    // The metal coping round the roof's edge.
    let edge: Vec<[f64; 2]> = PLAN.iter().map(|&[u, v]| at(u, v)).collect();
    f.extrude(&edge, TOP, TOP + 0.12, COPING, COPING);
    // The door and the name on the west end of the north wing.
    let [x, z] = at(-18.38, -21.0);
    let pane = rect([x, z], [1.6, 0.1], WEST + 90.0);
    f.extrude(&pane, 0.0, 2.3, GLASS, GLASS);
    let [x, z] = at(-18.36, -26.5);
    let o = dir(WEST) * 0.02;
    f.letters(
        [x + o.x, 2.75, z + o.y],
        WEST,
        "ADMINISTRATION",
        0.28,
        LETTERS,
    );
}

/// Way 25774774, as corners toward 10th Street and toward San Salvador
/// Street from its middle.
const PLAN: [[f64; 2]; 16] = [
    [-12.6, 24.9],
    [-12.5, 16.1],
    [-6.4, 16.2],
    [-6.4, 15.2],
    [-7.3, 15.2],
    [-7.2, 5.7],
    [-6.3, 5.7],
    [-6.2, 0.7],
    [19.9, 0.9],
    [20.1, -16.9],
    [-18.4, -17.3],
    [-18.3, -26.1],
    [-14.9, -26.1],
    [-14.8, -32.2],
    [34.8, -31.6],
    [34.1, 25.4],
];
