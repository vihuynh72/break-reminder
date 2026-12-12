//! The Student Wellness Center of San José State University (Ratcliff,
//! 2015), on the north-west corner of Paseo de San Carlos and Paseo de
//! César Chávez: three floors of glass and pale grey metal panels, its
//! first floor up wrapped in crimson-framed glass boxes standing out over a
//! glass ground floor on grey columns, the top floor set back behind a
//! glass rail under a deep crimson eave, and a stair tower of grey panels
//! banded darker at the south-west corner.
//!
//! Sources: the outline is OpenStreetMap's way 411545037 (© OpenStreetMap
//! contributors, ODbL), simplified to half a meter; three floors and its
//! height, 17.3 m to the tower's top, are the map's. The crimson frames, the
//! eave, the panels and the colors are by eye from the architect's
//! photographs of the building, for shape and color only.

use super::kit::{dir, rect, Finish, Kit};
use super::{Landmark, Replace};

pub const WELLNESS_CENTER: Landmark = Landmark {
    name: "Student Wellness Center",
    // The middle of OpenStreetMap's outline.
    at: (37.334806, -121.881256),
    replaces: &[Replace::Named("Student Wellness Center")],
    bounds: [[-36.0, -1.5, -40.0], [36.0, 18.0, 40.0]],
    build,
};

/// The pale grey metal panels, and the darker bands on the tower.
const PANEL: Finish = Finish::Paint(0xC4C8CC, 0.5, 0.3);
const BAND: Finish = Finish::Paint(0x8E949A, 0.5, 0.3);
const GLASS: Finish = Finish::Paint(0x4F6474, 0.08, 0.8);
const CRIMSON: Finish = Finish::Paint(0x9E1F2E, 0.5, 0.1);
const RAIL: Finish = Finish::Paint(0x9FB4BF, 0.05, 0.6);
const ROOF: Finish = Finish::Deck(0);

/// The campus grid toward 10th Street and toward San Salvador Street.
const ALONG: f64 = 58.6;
const SOUTH: f64 = ALONG + 90.0;
/// The floors: the ground floor's top, the first floor's, the roof and
/// the tower's top.
const GROUND: f64 = 4.6;
const FIRST: f64 = 9.4;
const ROOF_TOP: f64 = 14.6;
const TOWER_TOP: f64 = 17.3;
/// The faces on Paseo de San Carlos and Paseo de César Chávez.
const PASEO: f64 = 27.2;
const CHAVEZ: f64 = 8.0;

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
    kit.body.extrude(&outline, 0.0, ROOF_TOP, PANEL, ROOF);
    kit.solid(&outline);
    // The stair tower at the south-west corner, banded.
    let tower = block([-24.2, -17.0], [20.0, PASEO]);
    kit.body.extrude(&tower, 0.0, TOWER_TOP, PANEL, ROOF);
    for y in [5.6, 10.2, 14.8] {
        let band = block([-24.25, -16.95], [19.95, PASEO + 0.05]);
        kit.fine.extrude(&band, y, y + 0.9, BAND, BAND);
    }
    // The crimson-framed glass boxes over the ground floor, and the deep
    // crimson eave over the glass of the top floor, on the paseo and on
    // Paseo de César Chávez.
    for (span, face, out) in [
        ([-17.0, -7.0], PASEO, [0.0, 1.0]),
        ([-6.9, 5.9], 30.6, [0.0, 1.0]),
        ([-27.8, 1.9], CHAVEZ, [1.0, 0.0]),
        ([17.6, 30.5], 5.9, [1.0, 0.0]),
    ] {
        let piece = |from: f64, to: f64| {
            let [a, b] = [face + from, face + to];
            if out[1] > 0.0 {
                block(span, [a, b])
            } else {
                block([a, b], span)
            }
        };
        let b = &mut kit.body;
        b.extrude(&piece(0.0, 1.4), GROUND, GROUND + 0.8, CRIMSON, CRIMSON);
        b.extrude(&piece(0.0, 1.4), FIRST - 0.7, FIRST, CRIMSON, CRIMSON);
        b.extrude(&piece(0.0, 2.2), ROOF_TOP - 0.8, ROOF_TOP, CRIMSON, CRIMSON);
        let f = &mut kit.fine;
        f.extrude(&piece(1.2, 1.3), GROUND + 0.8, FIRST - 0.7, GLASS, GLASS);
        f.extrude(&piece(0.0, 0.05), 0.0, GROUND, GLASS, GLASS);
        f.extrude(&piece(0.0, 0.05), FIRST + 0.2, ROOF_TOP - 0.8, GLASS, GLASS);
        f.extrude(&piece(1.3, 1.36), FIRST, FIRST + 1.1, RAIL, RAIL);
    }
    // Grey columns under the boxes along the paseo.
    let columns: Vec<[f64; 2]> = [-15.5, -12.0, -8.5]
        .iter()
        .map(|&u| at(u, PASEO + 1.0))
        .collect();
    for &c in &columns {
        kit.fine
            .extrude(&rect(c, [0.5, 0.5], ALONG), 0.0, GROUND, PANEL, PANEL);
    }
    kit.posts(&columns, 0.35);
}

/// Way 411545037, as corners toward 10th Street and toward San Salvador
/// Street from its middle.
const PLAN: [[f64; 2]; 18] = [
    [8.8, -30.5],
    [-20.6, -30.9],
    [-20.8, -1.0],
    [-23.9, -1.3],
    [-24.2, PASEO],
    [-7.0, PASEO],
    [-6.9, 30.6],
    [5.9, 30.5],
    [5.9, 17.6],
    [4.3, 17.5],
    [4.5, 1.8],
    [CHAVEZ, 1.9],
    [CHAVEZ, -2.6],
    [9.0, -2.6],
    [9.0, -10.6],
    [7.8, -10.6],
    [CHAVEZ, -27.8],
    [8.9, -27.7],
];
