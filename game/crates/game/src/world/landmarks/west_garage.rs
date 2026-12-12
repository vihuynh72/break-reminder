//! The West Garage of San José State University, on 4th Street north of
//! San Salvador Street: a long concrete parking garage of open floors,
//! its stair towers rising past the roof at the corners.
//!
//! Sources: the outline and height are OpenStreetMap's (way 25774765,
//! 13.7 m; © OpenStreetMap contributors, ODbL), simplified to half a
//! meter; the stair towers are the outline's bumps, and the entrance is
//! where its driveway (way 749675338) meets the face. No photograph of its
//! name sign was found, so it carries none.

use super::kit::{bearing, dir, rect, Finish, Kit};
use super::{Landmark, Replace};
use crate::world::buildings::Kind;
use bevy::math::DVec2;

pub const WEST_GARAGE: Landmark = Landmark {
    name: "SJSU West Garage",
    // The middle of the garage.
    at: (37.332455, -121.883123),
    replaces: &[Replace::Named("SJSU West Garage")],
    bounds: [[-48.0, -1.5, -72.0], [68.0, 17.0, 88.0]],
    build,
};

/// Open floors between concrete spandrels.
const DECKS: Finish = Finish::Windows {
    kind: Kind::Garage,
    look: 10,
    floor: 3.05,
    ground: 3.5,
};
/// The stair towers' concrete.
const CONCRETE: Finish = Finish::Paint(0xCFCBC0, 0.85, 0.0);
const ROOF: Finish = Finish::Deck(1);
/// The dark of the entrance and the yellow of its clearance bar.
const DARK: Finish = Finish::Paint(0x161616, 0.9, 0.0);
const YELLOW: Finish = Finish::Paint(0xE6B422, 0.5, 0.2);
/// The stair doors' dark metal frames and their glass.
const METAL: Finish = Finish::Paint(0x3A3D40, 0.4, 0.6);
const GLASS: Finish = Finish::Paint(0x2A3138, 0.1, 0.5);

fn build(kit: &mut Kit) {
    kit.body.extrude(&OUTLINE, 0.0, 13.7, DECKS, ROOF);
    kit.solid(&OUTLINE);
    for tower in [&SOUTH_STAIR, &NORTH_STAIR] {
        kit.body.extrude(tower, 0.0, 16.6, CONCRETE, ROOF);
        kit.solid(tower);
    }
    // The ramp from 4th Street, where the driveway meets the face.
    entrance(kit, DVec2::new(-6.6, 17.0), DVec2::new(-0.860, 0.511), 7.0);
    // The stairs' doors: onto 4th Street, and toward the paseo's gate, where
    // the university's access map marks a door.
    stair_door(kit, &SOUTH_STAIR, 240.0);
    stair_door(kit, &NORTH_STAIR, 329.0);
}

/// A pair of glass doors in a dark frame under a concrete hood, in the
/// middle of the face of a stair `tower` that faces nearest `facing`.
/// The South Garage's stairs have these too.
pub(super) fn stair_door(kit: &mut Kit, tower: &[[f64; 2]; 4], facing: f64) {
    let middle = tower.iter().map(|&p| DVec2::from(p)).sum::<DVec2>() / 4.0;
    let (on, out) = (0..4)
        .map(|k| {
            let (a, b) = (DVec2::from(tower[k]), DVec2::from(tower[(k + 1) % 4]));
            let mut out = (b - a).normalize().perp();
            if out.dot((a + b) / 2.0 - middle) < 0.0 {
                out = -out;
            }
            ((a + b) / 2.0, out)
        })
        .max_by(|x, y| x.1.dot(dir(facing)).total_cmp(&y.1.dot(dir(facing))))
        .expect("four faces");
    let facing = bearing([0.0, 0.0], out.to_array());
    let at = |d: f64| (on + out * d).to_array();
    let f = &mut kit.fine;
    f.extrude(&rect(at(0.05), [0.1, 2.2], facing), 0.0, 2.6, METAL, METAL);
    f.extrude(
        &rect(at(0.12), [0.06, 1.8], facing),
        0.05,
        2.4,
        GLASS,
        GLASS,
    );
    f.extrude(
        &rect(at(0.16), [0.06, 0.08], facing),
        0.05,
        2.4,
        METAL,
        METAL,
    );
    f.extrude(
        &rect(at(0.6), [1.2, 2.8], facing),
        2.75,
        2.95,
        CONCRETE,
        CONCRETE,
    );
}

/// A car entrance `width` m wide in the face at `on` whose way out is
/// `out`: a dark opening under a concrete header, and a yellow clearance
/// bar hung before it. The South Garage's entrances are these too.
pub(super) fn entrance(kit: &mut Kit, on: DVec2, out: DVec2, width: f64) {
    let facing = bearing([0.0, 0.0], out.to_array());
    let at = |d: f64| (on + out * d).to_array();
    kit.body
        .extrude(&rect(at(0.06), [0.12, width], facing), 0.0, 3.2, DARK, DARK);
    kit.body.extrude(
        &rect(at(0.2), [0.4, width + 1.2], facing),
        3.2,
        3.9,
        CONCRETE,
        CONCRETE,
    );
    let f = &mut kit.fine;
    f.extrude(
        &rect(at(1.2), [0.15, width], facing),
        2.35,
        2.5,
        YELLOW,
        YELLOW,
    );
    for side in [-0.5, 0.5] {
        let p = on + out * 1.2 + out.perp() * (width - 0.3) * side;
        f.extrude(
            &rect(p.to_array(), [0.06, 0.06], facing),
            2.5,
            3.2,
            DARK,
            DARK,
        );
    }
}

/// Way 25774765, the garage, from its east corner, its stair towers left
/// out.
const OUTLINE: [[f64; 2]; 4] = [[34.6, 86.4], [-46.4, -50.0], [-14.0, -68.6], [66.3, 66.7]];
/// The bumps in the outline, the stair towers.
const SOUTH_STAIR: [[f64; 2]; 4] = [[1.9, 31.5], [-0.5, 31.9], [-3.0, 27.6], [-1.5, 25.7]];
const NORTH_STAIR: [[f64; 2]; 4] = [
    [-22.2, -63.7],
    [-23.7, -66.2],
    [-17.3, -70.1],
    [-15.2, -66.7],
];
