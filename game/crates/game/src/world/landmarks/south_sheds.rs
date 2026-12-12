//! The small service buildings the map has on the south half of San José
//! State University's campus: a white shed on the plaza between Campus
//! Village 2 and Joe West Hall, an enclosure under a blue metal roof
//! beside Joe West Hall, and a shed by Washburn Hall. Plain, as service
//! buildings are: stucco walls under a coping, steel doors and a louvre.
//!
//! Sources: the outlines and heights are the county's as the map has them
//! (OpenStreetMap has none of them), simplified to a few centimeters; the
//! white walls and the blue roof are from the USGS National Agriculture
//! Imagery Program's photograph (public domain). No photograph of them
//! from the ground was found: their doors and louvres are plausible, not
//! known.

use super::kit::{bearing, inset, rect, Finish, Kit};
use super::{Landmark, Replace};
use bevy::math::DVec2;

pub const PLAZA_SHED: Landmark = Landmark {
    name: "Campus Village 2, shed",
    at: (37.334579, -121.878316),
    replaces: &[Replace::Containing(37.334579, -121.878316)],
    bounds: [[-5.0, -1.5, -5.0], [5.0, 5.0, 5.0]],
    build: plaza_shed,
};

pub const ENCLOSURE: Landmark = Landmark {
    name: "Joe West Hall, enclosure",
    at: (37.334259, -121.878308),
    replaces: &[Replace::Containing(37.334259, -121.878308)],
    bounds: [[-5.0, -1.5, -5.0], [5.0, 3.5, 5.0]],
    build: enclosure,
};

pub const WASHBURN_SHED: Landmark = Landmark {
    name: "Washburn Hall, shed",
    at: (37.333502, -121.879551),
    replaces: &[Replace::Containing(37.333502, -121.879551)],
    bounds: [[-3.5, -1.5, -3.5], [3.5, 4.5, 3.5]],
    build: washburn_shed,
};

const WHITE: Finish = Finish::Stucco(0xE4E2DA);
const BUFF: Finish = Finish::Stucco(0xCFC6B2);
const COPING: Finish = Finish::Paint(0xD8D6CE, 0.7, 0.0);
const BASE: Finish = Finish::Paint(0x9A968C, 0.85, 0.0);
const STEEL: Finish = Finish::Paint(0x6A6E70, 0.5, 0.4);
const LOUVRE: Finish = Finish::Slats(0x8A8E90, 0.5, 0.4);
const BLUE: Finish = Finish::Paint(0x2E5C9A, 0.45, 0.5);
const ROOF: Finish = Finish::Deck(6);

/// The outlines, in meters east and south of each one's point.
const PLAZA: [[f64; 2]; 4] = [[-3.83, 0.36], [2.01, -3.29], [3.83, -0.36], [-2.01, 3.29]];
const BESIDE_HALL: [[f64; 2]; 4] = [[3.84, 0.68], [-1.16, 3.74], [-3.84, -0.68], [1.16, -3.74]];
const BY_WASHBURN: [[f64; 2]; 4] = [[-1.96, 1.70], [-1.45, -2.15], [1.96, -1.70], [1.45, 2.15]];

/// The bearing toward 10th Street along the campus grid.
const EAST: f64 = 59.5;

fn plaza_shed(kit: &mut Kit) {
    shed(kit, &PLAZA, 3.95, WHITE);
    let (on, facing, _) = face(&PLAZA, EAST);
    kit.fine
        .service_doors(on(0.05), facing, [1.8, 2.3], [STEEL, STEEL]);
    let (on, facing, _) = face(&PLAZA, EAST + 180.0);
    let [x, _, z] = on(0.04);
    kit.fine
        .extrude(&rect([x, z], [0.1, 1.6], facing), 2.2, 3.1, LOUVRE, LOUVRE);
}

fn washburn_shed(kit: &mut Kit) {
    shed(kit, &BY_WASHBURN, 3.57, BUFF);
    let (on, facing, _) = face(&BY_WASHBURN, EAST + 180.0);
    kit.fine
        .service_doors(on(0.05), facing, [1.0, 2.2], [STEEL, STEEL]);
}

/// Block walls to 2 m under a blue metal roof on posts, a gap between for
/// air, and steel gates in the face toward 9th Street.
fn enclosure(kit: &mut Kit) {
    let b = &mut kit.body;
    b.extrude(&BESIDE_HALL, 0.0, 2.0, BUFF, COPING);
    kit.solid(&BESIDE_HALL);
    let roof = inset(&BESIDE_HALL, -0.3);
    kit.body.extrude(&roof, 2.2, 2.38, BLUE, BLUE);
    let posts: Vec<[f64; 2]> = inset(&BESIDE_HALL, 0.1);
    kit.fine.columns(&posts, 0.2, 2.0, 2.2, STEEL);
    let (on, facing, width) = face(&BESIDE_HALL, EAST + 180.0);
    kit.fine
        .service_doors(on(0.05), facing, [width.min(3.0), 1.9], [STEEL, STEEL]);
}

/// Walls of `walls` to `top` on a grey base under a coping, with a flat
/// roof.
fn shed(kit: &mut Kit, outline: &[[f64; 2]], top: f64, walls: Finish) {
    kit.body.extrude(outline, 0.0, top, walls, ROOF);
    kit.solid(outline);
    let f = &mut kit.fine;
    f.extrude(
        &inset(outline, -0.06),
        top - 0.25,
        top + 0.05,
        COPING,
        COPING,
    );
    f.extrude(&inset(outline, -0.03), 0.0, 0.3, BASE, BASE);
}

/// The middle of the face of `outline` that looks most nearly toward
/// `toward`, as a point that far out of it; the way it looks and its
/// length.
fn face(outline: &[[f64; 2]], toward: f64) -> (impl Fn(f64) -> [f64; 3], f64, f64) {
    let p: Vec<DVec2> = outline.iter().map(|&q| DVec2::from(q)).collect();
    let middle = p.iter().sum::<DVec2>() / p.len() as f64;
    let n = p.len();
    let want = super::kit::dir(toward);
    let (a, b, out) = (0..n)
        .map(|k| {
            let (a, b) = (p[k], p[(k + 1) % n]);
            let mut out = (b - a).normalize().perp();
            if out.dot((a + b) / 2.0 - middle) < 0.0 {
                out = -out;
            }
            (a, b, out)
        })
        .max_by(|x, y| x.2.dot(want).total_cmp(&y.2.dot(want)))
        .expect("a face");
    let mid = (a + b) / 2.0;
    let on = move |ahead: f64| {
        let q = mid + out * ahead;
        [q.x, 0.0, q.y]
    };
    (on, bearing([0.0, 0.0], out.to_array()), a.distance(b))
}
