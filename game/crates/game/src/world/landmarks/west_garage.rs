//! The West Garage of San José State University, on 4th Street north of
//! San Salvador Street: a long concrete parking garage of open floors
//! between spandrels and columns standing out of them every 8 m, on a solid
//! base, with steel cables across its openings; its stair towers rising
//! past the roof at the corners in precast panels,
//! each with a glass door under a hood, a slot of glass up over the
//! stair's flights, louvres high on its side and a coping.
//!
//! Sources: the outline and height are OpenStreetMap's (way 25774765,
//! 13.7 m; © OpenStreetMap contributors, ODbL), simplified to half a
//! meter; the stair towers are the outline's bumps, and the entrance is
//! where its driveway (way 749675338) meets the face. No photograph of its
//! name sign, its entrance or its stair towers was found: it carries no
//! sign or lettering, and the towers and decks are dressed as such
//! garages commonly are.

use super::kit::{bearing, dir, inset, rect, stations, Finish, Kit, Room};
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
/// The stair towers' concrete: the hoods and copings, and the precast
/// panels of their walls.
const CONCRETE: Finish = Finish::Paint(0xCFCBC0, 0.85, 0.0);
const PRECAST: Finish = Finish::Panels {
    rgb: 0xCFCBC0,
    size: [1.5, 1.5],
    joint: 0.03,
    tone: 0.4,
};
/// The steel cables across the decks' openings.
const CABLE: Finish = Finish::Paint(0x55595C, 0.5, 0.5);
/// The louvres high on the stair towers.
const LOUVRES: Finish = Finish::Slats(0x8E9396, 0.5, 0.4);
const ROOF: Finish = Finish::Deck(1);
/// The dark of the entrance and the yellow of its clearance bar.
const DARK: Finish = Finish::Paint(0x161616, 0.9, 0.0);
const YELLOW: Finish = Finish::Paint(0xE6B422, 0.5, 0.2);
/// The stair doors' dark metal frames, and their glass onto the stair.
const METAL: Finish = Finish::Paint(0x3A3D40, 0.4, 0.6);
const GLASS: Finish = Finish::Glass {
    room: Room::Stair,
    tint: 0x5A6670,
    floor: 3.05,
    ground: 3.5,
};

fn build(kit: &mut Kit) {
    kit.body.extrude(&OUTLINE, 0.0, 13.7, DECKS, ROOF);
    kit.solid(&OUTLINE);
    decks(kit, &OUTLINE, [3.5, 3.05], 13.7);
    // The ramp from 4th Street, where the driveway meets the face.
    entrance(kit, DVec2::new(-6.6, 17.0), DVec2::new(-0.860, 0.511), 7.0);
    // The stairs, their doors onto 4th Street and toward the paseo's gate,
    // where the university's access map marks a door.
    stair_tower(kit, &SOUTH_STAIR, 16.6, 240.0);
    stair_tower(kit, &NORTH_STAIR, 16.6, 329.0);
}

/// The decks' faces round `outline`: concrete columns standing out of the
/// spandrels where the facade's 8 m bays part, a solid base along the
/// ground level, and two steel cables across each level's openings over
/// its spandrel. Levels start at the ground and at `ground` m, `floor` m
/// apart, below `top`. The South Garage's decks are these too.
pub(super) fn decks(kit: &mut Kit, outline: &[[f64; 2]; 4], [ground, floor]: [f64; 2], top: f64) {
    let levels: Vec<f64> = std::iter::once(0.0)
        .chain((0..).map(|k| ground + floor * f64::from(k)))
        .take_while(|&y| y + floor <= top)
        .collect();
    let middle = outline.iter().map(|&p| DVec2::from(p)).sum::<DVec2>() / 4.0;
    for k in 0..4 {
        let (a, b) = (DVec2::from(outline[k]), DVec2::from(outline[(k + 1) % 4]));
        let mut out = (b - a).normalize().perp();
        if out.dot((a + b) / 2.0 - middle) < 0.0 {
            out = -out;
        }
        let facing = bearing([0.0, 0.0], out.to_array());
        let f = &mut kit.fine;
        for p in stations(&[a.to_array(), b.to_array()], 8.0) {
            let column = rect(
                (DVec2::from(p) + out * 0.17).to_array(),
                [0.35, 0.7],
                facing,
            );
            f.extrude(&column, 0.0, top, CONCRETE, CONCRETE);
        }
        let (mid, length) = ((a + b) / 2.0, a.distance(b));
        let run = bearing(a.to_array(), b.to_array());
        let base = rect((mid + out * 0.04).to_array(), [length, 0.08], run);
        f.extrude(&base, 0.0, 1.05, CONCRETE, CONCRETE);
        let [x, z] = (mid + out * 0.03).to_array();
        let cables: Vec<[[f64; 2]; 2]> = levels
            .iter()
            .flat_map(|&y| [y + 1.3, y + 1.6])
            .map(|v| [[-length / 2.0, v], [length / 2.0, v]])
            .collect();
        f.strokes([x, 0.0, z], facing, &cables, 0.04, CABLE);
    }
}

/// A stair tower over `tower` to `top` m in precast panels: its door under
/// a hood in the face nearest `facing`, a slot of glass up that face over
/// the stair's flights, louvres high on the face next round, and a coping.
/// The South Garage's stairs are these too.
pub(super) fn stair_tower(kit: &mut Kit, tower: &[[f64; 2]; 4], top: f64, facing: f64) {
    kit.body.extrude(tower, 0.0, top, PRECAST, ROOF);
    kit.solid(tower);
    stair_door(kit, tower, facing);
    let k = nearest_face(tower, facing);
    let f = &mut kit.fine;
    let (on, out) = face(tower, k);
    let slot = rect(
        (on + out * 0.04).to_array(),
        [0.12, 1.2],
        bearing([0.0, 0.0], out.to_array()),
    );
    f.extrude(&slot, 3.3, top - 1.2, GLASS, GLASS);
    let (on, out) = face(tower, (k + 1) % 4);
    let louvre = rect(
        (on + out * 0.04).to_array(),
        [0.12, 1.6],
        bearing([0.0, 0.0], out.to_array()),
    );
    f.extrude(&louvre, top - 2.6, top - 1.4, LOUVRES, LOUVRES);
    f.extrude(&inset(tower, -0.08), top - 0.3, top, CONCRETE, CONCRETE);
}

/// The middle of face `k` of a stair `tower` and its way out.
fn face(tower: &[[f64; 2]; 4], k: usize) -> (DVec2, DVec2) {
    let middle = tower.iter().map(|&p| DVec2::from(p)).sum::<DVec2>() / 4.0;
    let (a, b) = (DVec2::from(tower[k]), DVec2::from(tower[(k + 1) % 4]));
    let mut out = (b - a).normalize().perp();
    if out.dot((a + b) / 2.0 - middle) < 0.0 {
        out = -out;
    }
    ((a + b) / 2.0, out)
}

/// The face of a stair `tower` that faces nearest `facing`.
fn nearest_face(tower: &[[f64; 2]; 4], facing: f64) -> usize {
    (0..4)
        .max_by(|&x, &y| {
            let toward = |k| face(tower, k).1.dot(dir(facing));
            toward(x).total_cmp(&toward(y))
        })
        .expect("four faces")
}

/// A pair of glass doors in a dark frame under a concrete hood, in the
/// middle of the face of a stair `tower` that faces nearest `facing`.
fn stair_door(kit: &mut Kit, tower: &[[f64; 2]; 4], facing: f64) {
    let (on, out) = face(tower, nearest_face(tower, facing));
    let facing = bearing([0.0, 0.0], out.to_array());
    let at = |d: f64| (on + out * d).to_array();
    let f = &mut kit.fine;
    let [x, z] = at(0.12);
    f.doors([x, 0.0, z], facing, [1.8, 2.35], [METAL, GLASS]);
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
