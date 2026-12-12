//! Sweeney Hall at San José State University, on Paseo de San Carlos west
//! of Paseo de César Chávez: white stucco round a courtyard, three long
//! bands of blue ribbon windows in light frames under a thin flat roof,
//! and toward the paseo the upper floors carried over a recessed ground
//! floor on round columns, its back wall glass and terracotta, reached
//! over a low ledge by steps with rails.
//!
//! Sources: the outline and height are OpenStreetMap's (relation 22496,
//! outer way 25774824, 15.6 m; © OpenStreetMap contributors, ODbL). The
//! courtyard (inner way 25774825) is closed over, as it cannot be seen
//! from the paths. The rest is by eye from the university's photograph of
//! the paseo face on its College of Education pages, for shape and color
//! only.

use super::kit::{bearing, inset, rect, stations, Finish, Kit};
use super::{Landmark, Replace};
use bevy::math::DVec2;

pub const SWEENEY_HALL: Landmark = Landmark {
    name: "Sweeney Hall",
    // The middle of the courtyard.
    at: (37.333885, -121.880985),
    replaces: &[Replace::Named("Sweeney Hall")],
    bounds: [[-40.0, -1.5, -42.0], [43.0, 16.5, 40.0]],
    build,
};

/// White stucco, a little warm.
const STUCCO: Finish = Finish::Stucco(0xEAE8E0);
/// The blue glass of the ribbons and its light frames. Flat paint reads
/// as blue panels at eye level, where the ground floor's glass wants the
/// reflection and depth of the facade shader's glass when it is retuned.
const GLASS: Finish = Finish::Paint(0x4D6C8A, 0.08, 0.6);
const FRAMES: Finish = Finish::Paint(0xD8DBD8, 0.5, 0.3);
/// The columns, the ledge and the steps.
const CONCRETE: Finish = Finish::Paint(0xC9C7BF, 0.85, 0.0);
/// The terracotta wall in the recess.
const TERRACOTTA: Finish = Finish::Paint(0xC65A30, 0.8, 0.0);
const DOORS: Finish = Finish::Paint(0x2C343A, 0.1, 0.5);
const RAILS: Finish = Finish::Paint(0x3A3D40, 0.4, 0.6);
/// The pale edge of the roof's overhang.
const FASCIA: Finish = Finish::Paint(0xD9D8D0, 0.6, 0.1);
const ROOF: Finish = Finish::Deck(0);

/// The ground floor's top, the floors above it, the walls' top and the
/// overhanging roof slab's.
const GROUND: f64 = 4.2;
const FLOOR: f64 = 3.7;
const EAVES: f64 = 15.3;
const TOP: f64 = 15.65;
/// How far the ground floor on the paseo stands back behind its columns.
const RECESS: f64 = 3.0;
/// The face toward the paseo, from its west corner to its north.
const PASEO: [usize; 2] = [7, 8];

fn build(kit: &mut Kit) {
    let ground = ground_floor();
    kit.body.extrude(&ground, 0.0, GROUND, STUCCO, ROOF);
    kit.body.extrude(&OUTLINE, GROUND, EAVES, STUCCO, ROOF);
    kit.body
        .extrude(&inset(&OUTLINE, -0.6), EAVES, TOP, FASCIA, ROOF);
    kit.solid(&ground);
    // The ribbons: a band of glass round every face on each upper floor,
    // and the ground floor's windows, with light sills and heads.
    let ring = inset(&OUTLINE, -0.06);
    let lines = inset(&OUTLINE, -0.12);
    for k in 0..3 {
        let sill = GROUND + FLOOR * f64::from(k) + 0.9;
        kit.body.extrude(&ring, sill, sill + 1.6, GLASS, GLASS);
        for y in [sill - 0.08, sill + 1.6] {
            kit.fine.extrude(&lines, y, y + 0.08, FRAMES, FRAMES);
        }
    }
    kit.body
        .extrude(&inset(&ground, -0.06), 1.0, 3.2, GLASS, GLASS);
    paseo_front(kit);
}

/// The paseo face's two ends, its way along and its way out.
fn paseo() -> (DVec2, DVec2, DVec2, DVec2) {
    let [a, b] = PASEO.map(|k| DVec2::from(OUTLINE[k]));
    let along = (b - a).normalize();
    // The outline runs clockwise on the map, so out is the perpendicular
    // turned back.
    (a, b, along, -along.perp())
}

/// The outline with the paseo face's ground floor set back `RECESS` m,
/// all but a meter at each end.
fn ground_floor() -> Vec<[f64; 2]> {
    let (a, b, along, out) = paseo();
    let (p, q) = (a + along, b - along);
    let back = -out * RECESS;
    let recess = [p, p + back, q + back, q].map(|v| v.to_array());
    OUTLINE[..=PASEO[0]]
        .iter()
        .copied()
        .chain(recess)
        .chain(OUTLINE[PASEO[1]..].iter().copied())
        .collect()
}

/// The paseo front: round columns at the face, mullions in the ribbons
/// above, the recess's glass and terracotta wall with doors, and the low
/// ledge in front with steps and rails up to the doors.
fn paseo_front(kit: &mut Kit) {
    let (a, b, along, out) = paseo();
    let facing = bearing([0.0, 0.0], out.to_array());
    let length = a.distance(b);
    let at = |u: f64, v: f64| a + along * u + out * v;
    let f = &mut kit.fine;
    // Mullions every 1.1 m across the ribbons on this face.
    let line = [at(1.0, 0.0).to_array(), at(length - 1.0, 0.0).to_array()];
    for p in stations(&line, 1.1) {
        let q = (DVec2::from(p) + out * 0.1).to_array();
        for k in 0..3 {
            let sill = GROUND + FLOOR * f64::from(k) + 0.9;
            f.extrude(
                &rect(q, [0.08, 0.07], facing),
                sill,
                sill + 1.6,
                FRAMES,
                FRAMES,
            );
        }
    }
    // The columns, under the face's edge.
    let columns: Vec<[f64; 2]> = stations(&line, 6.0)
        .into_iter()
        .map(|p| (DVec2::from(p) - out * 0.4).to_array())
        .collect();
    f.columns(&columns, 0.55, 0.0, GROUND, CONCRETE);
    kit.posts(&columns, 0.3);
    // The terracotta wall at the west end of the recess, glass beyond it.
    let wall = |u0: f64, u1: f64| {
        [
            at(u0, -RECESS),
            at(u1, -RECESS),
            at(u1, -RECESS + 0.12),
            at(u0, -RECESS + 0.12),
        ]
        .map(|v| v.to_array())
    };
    let f = &mut kit.fine;
    f.extrude(&wall(1.0, 9.0), 0.0, GROUND, TERRACOTTA, TERRACOTTA);
    f.extrude(&wall(9.0, length - 1.0), 0.3, GROUND - 0.4, GLASS, GLASS);
    for u in [12.5, 24.0] {
        let p = at(u, -RECESS + 0.14).to_array();
        f.extrude(&rect(p, [0.1, 3.4], facing), 0.0, 2.8, FRAMES, FRAMES);
        let p = at(u, -RECESS + 0.2).to_array();
        f.extrude(&rect(p, [0.06, 3.0], facing), 0.05, 2.6, DOORS, DOORS);
    }
    // The ledge along the front, broken by steps up at the doors.
    let ledge = |u0: f64, u1: f64| {
        [at(u0, 0.4), at(u1, 0.4), at(u1, 1.0), at(u0, 1.0)].map(|v| v.to_array())
    };
    for [u0, u1] in [[1.0, 10.5], [14.5, 22.0], [26.0, length - 1.0]] {
        kit.body
            .extrude(&ledge(u0, u1), 0.0, 0.55, CONCRETE, CONCRETE);
        kit.solid(&ledge(u0, u1));
    }
    let f = &mut kit.fine;
    for u in [12.5, 24.0] {
        for (k, v) in [1.6, 1.2, 0.8].into_iter().enumerate() {
            let rise = 0.18 * (k + 1) as f64;
            let step = rect(at(u, v).to_array(), [0.4, 4.0], facing);
            f.extrude(&step, 0.0, rise, CONCRETE, CONCRETE);
        }
        for side in [-2.1, 2.1] {
            let p = at(u + side, 1.2).to_array();
            f.extrude(&rect(p, [1.6, 0.06], facing), 0.9, 0.96, RAILS, RAILS);
            for v in [0.5, 1.9] {
                let post = at(u + side, v).to_array();
                f.extrude(&rect(post, [0.06, 0.06], facing), 0.0, 0.96, RAILS, RAILS);
            }
        }
    }
}

/// Outer way 25774825 of relation 22496, from its south corner.
const OUTLINE: [[f64; 2]; 22] = [
    [-13.5, 38.6],
    [-15.8, 34.8],
    [-17.6, 35.8],
    [-24.8, 23.7],
    [-19.7, 20.7],
    [-37.2, -8.7],
    [-34.8, -10.1],
    [-38.2, -15.9],
    [0.1, -38.8],
    [0.8, -37.6],
    [5.5, -40.4],
    [8.1, -35.9],
    [10.5, -37.3],
    [13.9, -31.5],
    [19.3, -34.8],
    [36.4, -6.0],
    [35.3, -5.4],
    [41.7, 5.4],
    [34.9, 9.5],
    [35.5, 10.6],
    [-9.5, 37.5],
    [-10.1, 36.5],
];
