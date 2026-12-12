//! Sweeney Hall at San José State University, on Paseo de San Carlos west
//! of Paseo de César Chávez: white stucco round a courtyard, three long
//! bands of blue ribbon windows set back in the stucco and parted by light
//! mullions, under a thin flat roof; toward the paseo the upper floors
//! carried over a recessed ground floor on round columns, its back wall
//! glass and terracotta, reached over a low ledge by steps with rails.
//!
//! Sources: the outline and height are OpenStreetMap's (relation 22496,
//! outer way 25774824, 15.6 m; © OpenStreetMap contributors, ODbL). The
//! courtyard (inner way 25774825) is closed over, as it cannot be seen
//! from the paths. The rest is by eye from the university's photograph of
//! the paseo face on its College of Education pages, for shape and color
//! only. No photograph of the other faces was found: their doors are where
//! the university's building access map (2017) marks doors, and where the
//! café terrace by MacQuarrie Hall reaches the building.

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
/// How far the ground floor on the paseo stands back behind its columns,
/// and how high its floor stands, level with the ledge along the front.
const RECESS: f64 = 3.0;
const LEDGE: f64 = 0.54;
/// The paseo face's doors, in meters from its west corner.
const DOOR_AT: [f64; 2] = [12.5, 24.0];
/// The face toward the paseo, from its west corner to its north.
const PASEO: [usize; 2] = [7, 8];
/// How far the glass stands back behind the stucco round it.
const REVEAL: f64 = 0.15;
/// Each ribbon's sill over its floor, and its height; the ground floor's
/// windows' sill and head.
const SILL: f64 = 0.9;
const RIBBON: f64 = 1.6;
const LOW: [f64; 2] = [1.0, 3.2];
/// The doors on the other faces: a face of the outline and how far along
/// it. East toward Paseo de César Chávez and south to the path past the
/// South Garage, where the university's access map has them; west to the
/// café terrace by MacQuarrie Hall, where the terrace meets the wall.
const ENTRANCES: [(usize, f64); 3] = [(4, 0.2), (14, 0.15), (19, 0.5)];

fn build(kit: &mut Kit) {
    let ground = ground_floor();
    let b = &mut kit.body;
    // Glass all round, set back, and in front of it the stucco under and
    // over the ground floor's windows and between the ribbons above. The
    // upper glass starts a little up, clear of the arcade's ceiling.
    b.extrude(&inset(&ground, REVEAL), 0.0, GROUND, GLASS, ROOF);
    b.extrude(&inset(&OUTLINE, REVEAL), GROUND + 0.02, EAVES, GLASS, ROOF);
    b.extrude(&ground, 0.0, LOW[0], STUCCO, STUCCO);
    b.extrude(&ground, LOW[1], GROUND, STUCCO, STUCCO);
    let mut from = GROUND;
    for k in 0..3 {
        let sill = GROUND + FLOOR * f64::from(k) + SILL;
        b.extrude(&OUTLINE, from, sill, STUCCO, STUCCO);
        from = sill + RIBBON;
    }
    b.extrude(&OUTLINE, from, EAVES, STUCCO, ROOF);
    b.extrude(&inset(&OUTLINE, -0.6), EAVES, TOP, FASCIA, ROOF);
    kit.solid(&ground);
    mullions(kit);
    for (_, at, out) in side_doors() {
        door(kit, at, out, 3.0, 0.0);
        let canopy = rect((at + out * 1.1).to_array(), [2.2, 4.4], bearing_of(out));
        kit.fine.extrude(&canopy, 3.0, 3.25, FASCIA, FASCIA);
    }
    paseo_front(kit);
}

/// Light mullions every 1.2 m round every face, each one bar standing in
/// the reveal from the ground floor's sill to the top ribbon's head: the
/// stucco between the windows hides it, so it parts all four rows of glass
/// at once. Over a door it starts above the door; on the paseo, whose
/// ground floor stands back, above the ground floor.
fn mullions(kit: &mut Kit) {
    let top = GROUND + FLOOR * 2.0 + SILL + RIBBON;
    let doors = side_doors();
    for (k, (a, b, out)) in faces().into_iter().enumerate() {
        let lowest = if k == PASEO[0] { GROUND } else { LOW[0] };
        for p in stations(&[a.to_array(), b.to_array()], 1.2)
            .into_iter()
            .skip(1)
        {
            let p = DVec2::from(p);
            let over_door = doors
                .iter()
                .any(|&(d, at, _)| d == k && at.distance(p) < 2.0);
            let from = if over_door { 3.0 } else { lowest - 0.1 };
            let q = (p - out * (REVEAL + 0.03) / 2.0).to_array();
            kit.fine.extrude(
                &rect(q, [REVEAL - 0.03, 0.07], bearing_of(out)),
                from,
                top + 0.1,
                FRAMES,
                FRAMES,
            );
        }
    }
}

/// The doors on the other faces: each one's face, its middle and its way
/// out.
fn side_doors() -> Vec<(usize, DVec2, DVec2)> {
    let faces = faces();
    ENTRANCES
        .iter()
        .map(|&(k, t)| {
            let (a, b, out) = faces[k];
            (k, a.lerp(b, t), out)
        })
        .collect()
}

/// A pair of glass doors `width` m wide in a light frame, standing on the
/// wall at `on` whose way out is `out`, on a floor `floor` m up.
fn door(kit: &mut Kit, on: DVec2, out: DVec2, width: f64, floor: f64) {
    let facing = bearing_of(out);
    let f = &mut kit.fine;
    let frame = (on + out * 0.1).to_array();
    f.extrude(
        &rect(frame, [0.2, width + 0.4], facing),
        0.0,
        floor + 2.8,
        FRAMES,
        FRAMES,
    );
    let leaves = (on + out * 0.21).to_array();
    f.extrude(
        &rect(leaves, [0.06, width], facing),
        floor + 0.05,
        floor + 2.6,
        DOORS,
        DOORS,
    );
    // The stiles where the two leaves meet.
    let middle = (on + out * 0.26).to_array();
    f.extrude(
        &rect(middle, [0.06, 0.1], facing),
        floor + 0.05,
        floor + 2.6,
        FRAMES,
        FRAMES,
    );
}

/// Each face of the outline, from its first corner to its second, with
/// the way out of it.
fn faces() -> Vec<(DVec2, DVec2, DVec2)> {
    let n = OUTLINE.len();
    (0..n)
        .map(|k| {
            let (a, b) = (DVec2::from(OUTLINE[k]), DVec2::from(OUTLINE[(k + 1) % n]));
            (a, b, outward((b - a).normalize()))
        })
        .collect()
}

/// The way out of a face running `along`: the outline runs clockwise on
/// the map, so out is the perpendicular turned back.
fn outward(along: DVec2) -> DVec2 {
    -along.perp()
}

fn bearing_of(out: DVec2) -> f64 {
    bearing([0.0, 0.0], out.to_array())
}

/// The paseo face's two ends, its way along and its way out.
fn paseo() -> (DVec2, DVec2, DVec2, DVec2) {
    let [a, b] = PASEO.map(|k| DVec2::from(OUTLINE[k]));
    let along = (b - a).normalize();
    (a, b, along, outward(along))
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

/// The paseo front: round columns at the face, the recess's glass and
/// terracotta wall with doors, and the low ledge in front with steps and
/// rails up to the doors.
fn paseo_front(kit: &mut Kit) {
    let (a, b, along, out) = paseo();
    let facing = bearing_of(out);
    let length = a.distance(b);
    let at = |u: f64, v: f64| a + along * u + out * v;
    // The columns, under the face's edge.
    let line = [at(1.0, 0.0).to_array(), at(length - 1.0, 0.0).to_array()];
    let columns: Vec<[f64; 2]> = stations(&line, 6.0)
        .into_iter()
        .map(|p| (DVec2::from(p) - out * 0.4).to_array())
        .collect();
    kit.fine.columns(&columns, 0.55, 0.0, GROUND, CONCRETE);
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
    // The glass as a storefront: dark mullions every 1.5 m but at the
    // doors, a dark base along the floor and a transom over the doors.
    let front = |u0: f64, u1: f64| {
        [
            at(u0, -RECESS + 0.12),
            at(u1, -RECESS + 0.12),
            at(u1, -RECESS + 0.18),
            at(u0, -RECESS + 0.18),
        ]
        .map(|v| v.to_array())
    };
    f.extrude(&front(9.0, length - 1.0), 0.0, LEDGE + 0.35, RAILS, RAILS);
    f.extrude(
        &front(9.0, length - 1.0),
        LEDGE + 2.85,
        LEDGE + 2.95,
        RAILS,
        RAILS,
    );
    for p in stations(
        &[at(9.0, 0.0).to_array(), at(length - 1.0, 0.0).to_array()],
        1.5,
    ) {
        let u = (DVec2::from(p) - a).dot(along);
        if DOOR_AT.iter().all(|&d| (u - d).abs() > 2.0) {
            let q = at(u, -RECESS + 0.15).to_array();
            f.extrude(
                &rect(q, [0.06, 0.08], facing),
                LEDGE,
                GROUND - 0.4,
                RAILS,
                RAILS,
            );
        }
    }
    for u in DOOR_AT {
        door(kit, at(u, -RECESS), out, 3.0, LEDGE);
    }
    // The arcade's floor, up level with the ledge along the front, which is
    // broken by steps up at the doors.
    let ledge = |u0: f64, u1: f64| {
        [at(u0, 0.4), at(u1, 0.4), at(u1, 1.0), at(u0, 1.0)].map(|v| v.to_array())
    };
    let floor = [
        at(1.0, -RECESS),
        at(length - 1.0, -RECESS),
        at(length - 1.0, 0.4),
        at(1.0, 0.4),
    ];
    kit.body
        .extrude(&floor.map(|v| v.to_array()), 0.0, LEDGE, CONCRETE, CONCRETE);
    for [u0, u1] in [[1.0, 10.5], [14.5, 22.0], [26.0, length - 1.0]] {
        kit.body
            .extrude(&ledge(u0, u1), 0.0, LEDGE + 0.01, CONCRETE, CONCRETE);
        kit.solid(&ledge(u0, u1));
    }
    let f = &mut kit.fine;
    for u in DOOR_AT {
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
