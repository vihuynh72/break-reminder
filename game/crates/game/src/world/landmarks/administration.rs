//! The Administration Building of San José State University, near San
//! Fernando Street: two flat-roofed floors of beige stucco round a court
//! open to the west, its long faces shaded by deep bands of dark horizontal
//! louvres on both floors; the blank west end of its south wing, on a
//! small parking lot, lettered ADMINISTRATION over a sunk doorway.
//!
//! Sources: the outline and its height, 7.13 m, are OpenStreetMap's way
//! 25774774 (© OpenStreetMap contributors, ODbL), simplified to half a
//! meter. The louvres, the west end's doors, lamp and vent, the lettering
//! and the colors are by eye from the photograph "Administration Building
//! (San José State University) - DSC03909.JPG" on Wikimedia Commons, for
//! shape and color only; which end it shows is from its parking lot in
//! USGS aerial imagery (public domain).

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
/// Dark metal letters, as photographed.
const LETTERS: Finish = Finish::Paint(0x3A342C, 0.6, 0.3);
const COPING: Finish = Finish::Paint(0xB9BCBF, 0.5, 0.5);
/// The shadow in the sunk doorway, the white service door, the vent's
/// louvres and the lamp.
const SHADE: Finish = Finish::Paint(0x5E574A, 0.9, 0.0);
const DOOR: Finish = Finish::Paint(0xE6E2D6, 0.6, 0.0);
const VENT: Finish = Finish::Slats(0xC9BFA8, 0.8, 0.0);
const LAMP: Finish = Finish::Paint(0x2E2B27, 0.5, 0.4);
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
    // Louvres on both floors of the north and east faces, and the south
    // but for its blank west end.
    for (u, v) in [
        ([-14.8, 34.8], [-32.6, -31.6]),
        ([34.3, 35.3], [-31.6, 25.4]),
        ([-8.5, 34.1], [25.0, 26.0]),
    ] {
        for (from, to) in [(0.9, 2.9), (4.3, 6.3)] {
            f.extrude(&block(u, v), from, to, LOUVRES, LOUVRES);
        }
    }
    // The metal coping round the roof's edge.
    let edge: Vec<[f64; 2]> = PLAN.iter().map(|&[u, v]| at(u, v)).collect();
    f.extrude(&edge, TOP, TOP + 0.12, COPING, COPING);
    west_end(kit);
}

/// The blank west end of the south wing, on the parking lot: the name over
/// a doorway sunk into the wall with a lamp beside it, a white service
/// door, and a louvred vent high up.
fn west_end(kit: &mut Kit) {
    // The face runs from PLAN[0] to PLAN[1], a little skewed; `v` along
    // it, `d` out of it. Parts reach 6 cm into the wall to meet it all
    // along.
    const FACE: f64 = -12.55;
    let out = |v: f64, d: f64| at(FACE - d, v);
    let panel = |[v0, v1]: [f64; 2], d: f64| -> Vec<[f64; 2]> {
        rect(
            out((v0 + v1) / 2.0, d / 2.0 - 0.06),
            [v1 - v0, d + 0.12],
            WEST + 90.0,
        )
    };
    let f = &mut kit.fine;
    // The doorway's shadow, the glass door in it and its frame.
    f.extrude(&panel([17.1, 18.9], 0.06), 0.0, 2.3, SHADE, SHADE);
    f.extrude(&panel([17.35, 18.65], 0.1), 0.0, 2.15, GLASS, GLASS);
    f.extrude(&panel([17.97, 18.03], 0.13), 0.0, 2.15, COPING, COPING);
    f.extrude(&panel([17.0, 17.15], 0.09), 0.0, 2.3, COPING, COPING);
    f.extrude(&panel([18.85, 19.0], 0.09), 0.0, 2.3, COPING, COPING);
    f.extrude(&panel([17.4, 17.6], 0.22), 3.2, 3.5, LAMP, LAMP);
    f.extrude(&panel([22.0, 23.0], 0.08), 0.0, 2.1, DOOR, DOOR);
    f.extrude(&panel([22.2, 22.9], 0.08), 5.6, 6.5, VENT, VENT);
    // The name, real size, its strokes thickened to read across the lot.
    let middle = out(18.0, 0.03);
    for (dv, dy) in [(-0.015, 0.0), (0.015, 0.0), (0.0, -0.015), (0.0, 0.015)] {
        let shift = dir(WEST + 90.0) * dv;
        f.letters(
            [middle[0] + shift.x, 2.45 + dy, middle[1] + shift.y],
            WEST,
            "ADMINISTRATION",
            0.28,
            LETTERS,
        );
    }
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
