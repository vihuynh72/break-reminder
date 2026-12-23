//! The Don Burnett Bicycle-Pedestrian Bridge over Interstate 280 in
//! Cupertino (2009), the cable-stayed bridge one drives under by Highway
//! 85: a slim deck 155 m long hung from two white masts 26 m tall, each a
//! pair of legs that meet in a point, stand widest at the deck and lean
//! back in under it, with a fan of cables to either side.
//!
//! Sources: the deck and the masts are OpenStreetMap's (ways 967460983 to
//! 967460985, © OpenStreetMap contributors, ODbL). Their heights, the lean
//! of the legs and the fence's posts are measured in the USGS 3DEP point
//! cloud of Santa Clara County (2020, public domain). The cables' places
//! and the colors are by eye from photographs on Wikimedia Commons, for
//! shape and color only.

use super::kit::{rect, Finish, Kit};
use super::theme_park::{paint, run, stick};
use super::Landmark;
use bevy::math::{dvec3, DVec3};

/// At the level of the freeway, between the masts.
pub const BICYCLE_BRIDGE: Landmark = Landmark {
    name: "Don Burnett Bicycle-Pedestrian Bridge",
    at: (37.3335, -122.0507),
    replaces: &[],
    bounds: [[-5.0, -1.5, -80.0], [9.0, 27.0, 81.0]],
    build,
};

const WHITE: u32 = 0xE4E6E5;
const CONCRETE: u32 = 0xB9B4A8;
const CABLE: u32 = 0xC9CDCE;

/// How far down the bridge the masts and its two ends are.
const MASTS: [f64; 2] = [-48.2, 50.9];
const ENDS: [f64; 2] = [-78.0, 79.0];
/// A mast's knees: half as far apart, and how high.
const KNEE: [f64; 2] = [3.3, 6.2];
const TOP: f64 = 25.7;

/// The place `out` m across from the middle of the deck and `up` m over
/// it, `z` m down the bridge.
fn on(z: f64, out: f64, up: f64) -> DVec3 {
    dvec3(across(z) + out, 6.88 - 0.00015 * z * z + up, z)
}

/// The deck's middle line, which is not quite north to south.
fn across(z: f64) -> f64 {
    2.23 + 0.0172 * z
}

fn build(kit: &mut Kit) {
    deck(kit);
    for mast in MASTS {
        legs(kit, mast);
        cables(kit, mast);
    }
}

/// The walk, the steel beams under its edges, and the fence that leans out
/// on either side, a rail and the wires of its mesh between white posts.
fn deck(kit: &mut Kit) {
    let [from, to] = ENDS;
    let line = |out: f64, up: f64| -> Vec<DVec3> {
        (0..=8)
            .map(|k| on(from + (to - from) * f64::from(k) / 8.0, out, up))
            .collect()
    };
    let body = &mut kit.body;
    run(body, &line(0.0, 0.0), 4.4, [-0.28, 0.0], paint(CONCRETE));
    for side in [-1.0, 1.0] {
        let edge = line(side * 2.4, 0.0);
        run(body, &edge, 0.36, [-0.75, 0.05], paint(WHITE));
        let posts = 47;
        for k in 0..posts {
            let z = from + 1.0 + (to - from - 2.0) * f64::from(k) / f64::from(posts - 1);
            let (foot, head) = (on(z, side * 2.35, 0.0), on(z, side * 2.95, 2.4));
            stick(&mut kit.fine, foot, head, 0.13, paint(WHITE));
        }
        for (out, up, thick) in [
            (2.3, 1.1, 0.1),
            (2.5, 0.6, 0.06),
            (2.75, 1.6, 0.06),
            (2.94, 2.35, 0.06),
        ] {
            let wire = line(side * out, up);
            run(&mut kit.fine, &wire, thick, [0.0, thick], paint(WHITE));
        }
    }
}

/// The two legs of the mast at `z`, the beam between their knees and the
/// footing they come down to.
fn legs(kit: &mut Kit, z: f64) {
    let white = Finish::Paint(WHITE, 0.6, 0.0);
    let gray = Finish::Paint(CONCRETE, 0.9, 0.0);
    let (x, [wide, high]) = (across(z), KNEE);
    for side in [-1.0, 1.0] {
        let knee = [x + side * wide, high, z];
        kit.body.bar([x + side * 0.38, TOP, z], knee, 0.8, white);
        kit.body.bar(knee, [x + side * 1.4, 0.0, z], 0.7, white);
        // The leg's pointed end.
        let tip = [x + side * 0.14, TOP + 0.35, z];
        kit.body
            .bar([x + side * 0.38, TOP - 0.6, z], tip, 0.45, white);
    }
    let beam = high - 0.35;
    kit.body
        .bar([x - wide, beam, z], [x + wide, beam, z], 0.6, white);
    let footing = rect([x, z], [4.6, 2.2], 90.0);
    kit.body.extrude(&footing, 0.0, 0.5, gray, gray);
    kit.solid(&footing);
}

/// The fan of the mast at `z`: from the top quarter of each leg to the
/// deck's edge, five cables toward the shore and six over the freeway.
fn cables(kit: &mut Kit, z: f64) {
    let shore = z.signum();
    for side in [-1.0, 1.0] {
        for (toward, count, step) in [(shore, 5, 5.3), (-shore, 6, 7.7)] {
            for k in 1..=count {
                let up = TOP - 1.0 - 0.95 * f64::from(count - k);
                let share = (TOP - up) / (TOP - KNEE[1]);
                let out = 0.38 + (KNEE[0] - 0.38) * share;
                let head = dvec3(across(z) + side * out, up, z + toward * 0.3);
                let foot = on(z + toward * step * f64::from(k), side * 2.5, -0.2);
                stick(&mut kit.signature, head, foot, 0.1, paint(CABLE));
            }
        }
    }
}
