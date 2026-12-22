//! San José State University's football stadium on South Seventh Street
//! at East Alma Avenue, opened as Spartan Stadium in 1933: a sunken bowl
//! whose field lies about 4 m below the streets, ringed by earth berms. The
//! home stand on the west rises in a lower bowl of pale bleachers, with
//! blue seats at midfield, to a row of glass suites under a steel upper
//! deck of gold benches (1985), whose open frame of columns and braces
//! stands over the berm toward Seventh Street under a blue fascia, flagpoles
//! and light towers. The lower bowl wraps round the south-west corner into
//! the south end stand, whose taller back faces Alma Avenue under a video
//! board. The north end is a paved terrace under the big video board; the
//! east side, emptied of its seats in 2019, is the Spartan Athletics Center
//! (2023) above a sloping lawn, in its own file.
//!
//! Sources: the outline of the stands, the field and the stadium are
//! OpenStreetMap's (ways 503822366, 285841346, 28462717 and 1077882680;
//! © OpenStreetMap contributors, ODbL); the field runs 149.3° from north.
//! The stands' extent, the seat colors, the suites, the end stands and the
//! north terrace are from USGS aerial imagery (NAIP, public domain); the
//! heights of the field, berms and streets from USGS 3DEP elevations (public
//! domain) and the map's terrain. Wikipedia's article on the stadium gives
//! the history: berms on every side, the upper deck and boxes of the 1980s,
//! the east seats removed in 2019. The rest is by eye from photographs in
//! the stadium's category on Wikimedia Commons, for shape and color only.

use super::kit::{band, rect, Finish, Kit, Shapes};
use super::{Landmark, Replace};
use crate::world::buildings::Kind;

/// The west stand carries the stadium's name, as the place to drive to; the
/// stadium's other parts are named after it.
pub const WEST_STAND: Landmark = Landmark {
    name: "San José State's stadium",
    at: FIELD,
    replaces: GRANDSTAND,
    bounds: [[-110.0, -1.5, -50.0], [70.0, 40.0, 115.0]],
    build: west_stand,
};

/// The middle of the field, at its level; every height is measured from it.
pub(super) const FIELD: (f64, f64) = (37.319721, -121.868275);
/// The map's one outline for the stands, the U round the west side and the
/// south end, picked by a point in its west side.
pub(super) const GRANDSTAND: &[Replace] = &[Replace::Containing(37.319468, -121.868810)];
/// The bearing down the field from north to south.
pub(super) const AXIS: f64 = 149.3;

/// Aluminum bleachers and the concrete under them.
pub(super) const BENCH: Finish = Finish::Paint(0xC6C9C8, 0.55, 0.3);
pub(super) const CONCRETE: Finish = Finish::Paint(0xB7B2A8, 0.9, 0.0);
/// The upper deck's gold benches.
const GOLD_BENCH: Finish = Finish::Paint(0xC2A35E, 0.55, 0.2);
/// Chair seats in the university's blue.
pub(super) const BLUE_SEATS: Finish = Finish::Paint(0x1D4C8E, 0.6, 0.0);
/// The blue of the fascias, rails and padding.
pub(super) const BLUE: Finish = Finish::Paint(0x0B4F9A, 0.5, 0.1);
/// Painted steel.
pub(super) const STEEL: Finish = Finish::Paint(0x7A8288, 0.55, 0.4);
/// The upper deck's frame, painted a dark oxide red, and the weathered
/// concrete of its precast steps, which the street sees from below.
const FRAME: Finish = Finish::Paint(0x42191D, 0.6, 0.3);
const SOFFIT: Finish = Finish::Paint(0x6E6A63, 0.9, 0.0);
pub(super) const WHITE: Finish = Finish::Paint(0xEDEDE8, 0.6, 0.0);
/// The light towers' frames and their lamps' rims.
const LAMP_BACK: Finish = Finish::Paint(0x4E555A, 0.6, 0.4);
const LAMP: Finish = Finish::Paint(0xD9DCDA, 0.3, 0.3);
/// The suites' glass, one floor over the concourse.
const SUITES: Finish = Finish::Windows {
    kind: Kind::Office,
    look: 13,
    floor: 3.5,
    ground: CONCOURSE as f32,
};

/// The front of the west stand, the wall at the edge of the field.
const WALL: f64 = -33.5;
/// The lower bowl's rows: how far out from the wall, and their treads'
/// heights from the first to the last.
const LOWER: [f64; 2] = [0.0, 18.5];
const LOWER_RISE: [f64; 2] = [1.2, 9.4];
/// The concourse under the upper deck, on the berm's crest.
const CONCOURSE: f64 = 10.0;
/// The upper deck: its front and back across the field, its ends along it,
/// its treads' heights and the depth of its precast steps.
const DECK: [f64; 2] = [-52.5, -73.5];
const DECK_ENDS: [f64; 2] = [-56.0, 61.0];
const DECK_RISE: [f64; 2] = [14.6, 27.0];
const STEP: f64 = 1.0;
/// The thickness of the soffit under the steps.
const SLAB: f64 = 0.3;
/// The top of the blue fascia along the back of the upper deck.
const FASCIA: f64 = 28.4;

/// A point `u` m across the field toward the east side and `v` m down it
/// toward the south end, from its middle.
pub(super) fn at(u: f64, v: f64) -> [f64; 2] {
    let (a, b) = (super::kit::dir(AXIS - 90.0), super::kit::dir(AXIS));
    let p = a * u + b * v;
    [p.x, p.y]
}

/// Points given across and down the field, as [`at`] takes them.
pub(super) fn path(points: &[[f64; 2]]) -> Vec<[f64; 2]> {
    points.iter().map(|&[u, v]| at(u, v)).collect()
}

/// The outline from `u[0]` to `u[1]` across the field and `v[0]` to `v[1]`
/// down it, in either order.
pub(super) fn block(u: [f64; 2], v: [f64; 2]) -> Vec<[f64; 2]> {
    let middle = at((u[0] + u[1]) / 2.0, (v[0] + v[1]) / 2.0);
    rect(middle, [(v[1] - v[0]).abs(), (u[1] - u[0]).abs()], AXIS)
}

/// The open `path` moved `by` m to its left, as [`band`] reckons it: the
/// outside of a stand whose path runs with the field on its right.
fn offset(path: &[[f64; 2]], by: f64) -> Vec<[f64; 2]> {
    band(path, 2.0 * by)[..path.len()].to_vec()
}

/// Rows of seats behind `path` (in kit meters, the field on its right):
/// `count` rows from `out[0]` to `out[1]` m out from it, their treads rising
/// evenly from `rise[0]` to `rise[1]` m, their risers and undersides in
/// the first finish and their treads in the second. Each row stands on the
/// ground, or with `step`, is a precast step that deep, as an upper deck's
/// are.
// shortcut: raked seating belongs in the kit, beside `colonnade`; move it
// there when a second landmark needs it.
#[allow(clippy::too_many_arguments)]
pub(super) fn rows(
    shapes: &mut Shapes,
    path: &[[f64; 2]],
    out: [f64; 2],
    rise: [f64; 2],
    count: usize,
    step: Option<f64>,
    [risers, treads]: [Finish; 2],
) {
    let depth = (out[1] - out[0]) / count as f64;
    for k in 0..count {
        let near = out[0] + depth * k as f64;
        let tread = rise[0] + (rise[1] - rise[0]) * k as f64 / (count - 1).max(1) as f64;
        let outline = band(&offset(path, near + depth / 2.0), depth);
        let from = step.map_or(0.0, |s| tread - s);
        shapes.extrude(&outline, from, tread, risers, treads);
    }
}

/// A light tower on the ground at `p`: a steel pole to `top` m carrying a
/// frame of four crossarms, each with four lamps aimed toward `facing`.
pub(super) fn light_tower(kit: &mut Kit, p: [f64; 2], top: f64, facing: f64) {
    let pole = rect(p, [0.7, 0.7], facing);
    kit.signature.extrude(&pole, 0.0, top - 0.5, STEEL, STEEL);
    let (ahead, side) = (super::kit::dir(facing), super::kit::dir(facing + 90.0));
    let on = |out: f64, across: f64| {
        let q = ahead * out + side * across;
        [p[0] + q.x, p[1] + q.y]
    };
    let frame = rect(on(0.5, 0.0), [0.2, 4.4], facing);
    kit.signature
        .extrude(&frame, top - 4.4, top, LAMP_BACK, LAMP_BACK);
    for k in 0..4 {
        let y = top - 4.0 + 1.1 * f64::from(k);
        for j in 0..4 {
            let lamp = rect(on(0.85, -1.65 + 1.1 * f64::from(j)), [0.5, 0.75], facing);
            kit.fine.extrude(&lamp, y, y + 0.7, LAMP, LAMP);
        }
    }
    kit.posts(&[p], 0.5);
}

/// The west stand: the lower bowl round the south-west corner into the
/// front of the south end, the concourse on the berm, the suites, the
/// upper deck on its open frame, its fascia, flagpoles and light towers.
fn west_stand(kit: &mut Kit) {
    lower_bowl(kit);
    let back = DECK[1] - 1.0;
    let concourse = block(
        [WALL - LOWER[1], back],
        [DECK_ENDS[0] - 4.0, DECK_ENDS[1] + 1.0],
    );
    kit.body
        .extrude(&concourse, 0.0, CONCOURSE, CONCRETE, CONCRETE);
    kit.solid(&concourse);
    suites(kit);
    upper_deck(kit);
    frame(kit);
    stair(kit);
    for v in [-50.0, 22.0, 44.0] {
        light_tower(kit, at(DECK[1] - 3.5, v), 38.0, AXIS - 90.0);
    }
}

/// The stair from the gate on Seventh Street up the berm to the
/// concourse, between low concrete walls.
fn stair(kit: &mut Kit) {
    let (street, top) = (-96.5, DECK[1] - 1.0);
    let rise = [4.0, CONCOURSE];
    let outward = AXIS - 90.0;
    kit.body.slab(
        &block([street, top], [-7.0, -3.0]),
        rise,
        outward,
        2.5,
        CONCRETE,
    );
    for v in [-7.2, -2.8] {
        let wall = block([street, top], [v - 0.2, v + 0.2]);
        kit.body
            .slab(&wall, rise.map(|y| y + 1.0), outward, 3.5, CONCRETE);
    }
}

/// The lower bowl's front, from beyond the north end line round the
/// south-west corner to the south end.
fn lower_path() -> Vec<[f64; 2]> {
    path(&[[WALL, -72.0], [WALL, 52.0], [-21.0, 62.5], [23.0, 62.5]])
}

/// The lower bowl: 22 rows of bleachers on the berm, blue seats either
/// side of midfield, stairs between its sections and blue padding on the
/// wall at the front.
fn lower_bowl(kit: &mut Kit) {
    let front = lower_path();
    rows(
        &mut kit.body,
        &front,
        LOWER,
        LOWER_RISE,
        22,
        None,
        [CONCRETE, BENCH],
    );
    let middle = (LOWER[0] + LOWER[1]) / 2.0;
    kit.solid(&band(&offset(&front, middle), LOWER[1] - LOWER[0]));
    let wall = band(&offset(&front, -0.08), 0.12);
    kit.fine.extrude(&wall, 0.0, 1.1, BLUE, BLUE);
    // Chair seats from the 40s to midfield: a seat back at the back of
    // each tread.
    let depth = (LOWER[1] - LOWER[0]) / 22.0;
    for k in 0..22 {
        let s = depth * (f64::from(k) + 0.8);
        let u = WALL - s;
        let y = LOWER_RISE[0] + (LOWER_RISE[1] - LOWER_RISE[0]) * f64::from(k) / 21.0;
        kit.fine.extrude(
            &block([u, u - 0.25], [-9.0, 9.0]),
            y,
            y + 0.45,
            BLUE_SEATS,
            BLUE_SEATS,
        );
    }
    // Stairs up through the rows, every 12 m along the side.
    for k in 0..10 {
        let v = -66.0 + 12.0 * f64::from(k);
        stairs(&mut kit.fine, [WALL, WALL - LOWER[1]], v, LOWER_RISE, 22);
    }
}

/// A stair 1.3 m wide up rows like those [`rows`] lays, across the field
/// from `u[0]` to `u[1]` at `v` down it: a slab on the rows' nosings.
fn stairs(shapes: &mut Shapes, u: [f64; 2], v: f64, rise: [f64; 2], count: usize) {
    let depth = (u[0] - u[1]).abs() / count as f64;
    let slope = (rise[1] - rise[0]) / (count as f64 - 1.0) / depth;
    let reach = (u[0] - u[1]).abs();
    let outline = block(u, [v - 0.65, v + 0.65]);
    let low = rise[0] + 0.12;
    let outward = if u[1] < u[0] {
        AXIS + 90.0
    } else {
        AXIS - 90.0
    };
    shapes.slab(
        &outline,
        [low, low + slope * reach],
        outward,
        0.75,
        CONCRETE,
    );
}

/// The suites along the top of the lower bowl: a floor of glass on the
/// concourse over a blue band, under the front of the upper deck.
fn suites(kit: &mut Kit) {
    let span = [-44.0, 44.0];
    let front = DECK[0] - 0.5;
    kit.body.extrude(
        &block([front, front - 5.5], span),
        CONCOURSE,
        DECK_RISE[0] - STEP - 0.05,
        SUITES,
        CONCRETE,
    );
    kit.fine.extrude(
        &block([front + 0.05, front + 0.2], span),
        CONCOURSE,
        CONCOURSE + 0.9,
        BLUE,
        BLUE,
    );
}

/// The upper deck: 25 precast steps of gold benches, blue at their front,
/// stairs between the sections, and a tall blue fascia along the back
/// with "HOME OF THE SPARTANS" toward the field.
fn upper_deck(kit: &mut Kit) {
    let [front, back] = DECK;
    let [north, south] = DECK_ENDS;
    let line = path(&[[front, north], [front, south]]);
    let out = [0.0, front - back];
    rows(
        &mut kit.body,
        &line,
        out,
        DECK_RISE,
        25,
        Some(STEP),
        [SOFFIT, GOLD_BENCH],
    );
    // The front edge and its rail.
    kit.body.extrude(
        &block([front + 0.3, front], [north, south]),
        DECK_RISE[0] - STEP - 0.4,
        DECK_RISE[0] + 0.9,
        BLUE,
        BLUE,
    );
    for v in [-44.0, -30.0, -16.0, -2.0, 12.0, 26.0, 40.0, 54.0] {
        stairs(&mut kit.fine, [front, back], v, DECK_RISE, 25);
    }
    // The soffit under the steps, which the street sees in shade.
    kit.body.slab(
        &block([front, back], [north, south]),
        [soffit(front), soffit(back)].map(|y| y + SLAB),
        AXIS + 90.0,
        SLAB,
        SOFFIT,
    );
    let fascia = block([back, back - 0.4], [north, south]);
    kit.body
        .extrude(&fascia, DECK_RISE[1] - 2.2, FASCIA, BLUE, BLUE);
    let [x, z] = at(back + 0.02, 0.0);
    kit.fine.letters(
        [x, FASCIA - 1.25, z],
        AXIS - 90.0,
        "HOME OF THE SPARTANS",
        0.9,
        WHITE,
    );
    for v in [-40.0, -20.0, 0.0, 20.0, 40.0] {
        let [x, z] = at(back - 0.7, v);
        kit.fine.bar([x, 24.0, z], [x, FASCIA + 8.0, z], 0.22, BLUE);
    }
}

/// The underside of the upper deck's soffit `u` m across the field: a
/// slab `SLAB` m thick under the back corners of its precast steps.
fn soffit(u: f64) -> f64 {
    let rise = (DECK_RISE[1] - DECK_RISE[0]) / 24.0;
    let depth = (DECK[0] - DECK[1]) / 25.0;
    DECK_RISE[0] - STEP - rise + rise / depth * (DECK[0] - u) - SLAB
}

/// The open steel frame under the upper deck: a bent of a column and a
/// raking girder every 8.7 m or so, and along the back a row of V legs, two
/// to a foot on the concourse, carrying the back of the deck.
fn frame(kit: &mut Kit) {
    let [front, back] = DECK;
    let [north, south] = DECK_ENDS;
    let (inner, outer) = (front - 6.5, back + 0.6);
    let bays = 13;
    let bent = |k: u32| north + 1.0 + (south - north - 2.0) * f64::from(k) / f64::from(bays);
    let top = soffit(outer) - 0.3;
    for k in 0..=bays {
        let v = bent(k);
        let [x, z] = at(inner, v);
        kit.fine.extrude(
            &rect([x, z], [0.7, 0.7], AXIS),
            0.0,
            soffit(inner) - 0.6,
            FRAME,
            FRAME,
        );
        // The raking girder under the soffit, from the front to the back.
        let ([xa, za], [xb, zb]) = (at(front, v), at(outer, v));
        kit.fine
            .bar([xa, soffit(front) - 0.3, za], [xb, top, zb], 0.6, FRAME);
        if k < bays {
            let foot = at(outer, (v + bent(k + 1)) / 2.0);
            for w in [v, bent(k + 1)] {
                let [xb, zb] = at(outer, w);
                kit.fine
                    .bar([foot[0], CONCOURSE, foot[1]], [xb, top, zb], 0.5, FRAME);
            }
        }
    }
}
