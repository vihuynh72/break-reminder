//! Duncan Hall, the science building of San José State University south
//! of Paseo de San Carlos: a white nine-storey slab and a six-storey wing
//! side by side, joined by a nine-storey tower and a low block, every face
//! a close grid of white precast fins and floor bands over dark glass,
//! the glass's rooms on the floors the bands mark; the slab stands on a
//! podium, its ground floor of dark stone set back behind white columns,
//! reached by steps with black rails, broad ones at its east end; and
//! glass doors under white hoods open from the courtyard between the
//! wings into the tower and the south wing, from San Salvador Street and
//! toward the South Garage.
//!
//! Sources: the outline and the heights of its parts are OpenStreetMap's
//! (way 25774763 and parts 962992410, 34.2 m and nine floors; 962992412,
//! 8.4 m; 962992416, 26.4 m and six floors; © OpenStreetMap contributors,
//! ODbL); the north slab, which has no part of its own, is taken at the
//! tower's nine floors. The grid and the color, and the slab's podium,
//! columns, dark stone and steps at its east end, are by eye from
//! photographs of the Interdisciplinary Science Building that show Duncan
//! Hall behind it, for shape and color only. No photograph of the other faces was
//! found: the slab's doors and the one on San Salvador Street are where
//! the university's building access map (2017) marks them, the others
//! where OpenStreetMap's courtyard (way 762193693) and paths meet the
//! walls.

use super::kit::{bearing, inset, rect, stations, Finish, Kit, Room};
use super::{Landmark, Replace};
use bevy::math::DVec2;

pub const DUNCAN_HALL: Landmark = Landmark {
    name: "Duncan Hall",
    // In the tower between the wings.
    at: (37.332554, -121.882048),
    // With a small outline between it and the science building that the
    // map has from before the lawn there.
    replaces: &[
        Replace::Containing(37.332554, -121.882048),
        Replace::Containing(37.333056, -121.882204),
    ],
    bounds: [[-68.0, -1.5, -52.0], [45.0, 35.0, 58.0]],
    build,
};

/// The white precast of the fins and floor bands.
const WHITE: Finish = Finish::Paint(0xE6E6E0, 0.75, 0.0);
/// The north slab's blank ends, of square white panels.
const END: Finish = Finish::Panels {
    rgb: 0xE6E6E0,
    size: [1.2, 1.2],
    joint: 0.02,
    tone: 0.25,
};
/// The dark glass between them, onto labs and classrooms on floors `floor`
/// m apart, as each block's bands are.
fn glass(floor: f64) -> Finish {
    Finish::Glass {
        room: Room::Lab,
        tint: 0x2E3740,
        floor: floor as f32,
        ground: GROUND as f32,
    }
}
/// The dark stone of the north slab's ground floor behind its columns,
/// the concrete of the podium it stands on and its steps, and the steps'
/// black rails.
const DARK: Finish = Finish::Paint(0x2B2D30, 0.45, 0.1);
const PAVING: Finish = Finish::Paint(0xC4C1B8, 0.85, 0.0);
const RAIL: Finish = Finish::Paint(0x1E1F21, 0.5, 0.4);
/// The doors' glass, onto the lobby.
const DOORS: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: 0x5A6670,
    floor: 3.6,
    ground: GROUND as f32,
};
const ROOF: Finish = Finish::Deck(0);

/// The ground floor's top.
const GROUND: f64 = 4.6;

/// How far the north slab's ground floor stands back behind its columns,
/// and how high the podium under them stands.
const RECESS: f64 = 2.5;
const PODIUM: f64 = 0.75;

fn build(kit: &mut Kit) {
    // The north slab and the tower, nine floors to 34.2 m; the south wing,
    // six floors to 26.4 m; the low block between them.
    block(kit, &NORTH, 8, 34.2);
    block(kit, &TOWER, 8, 34.2);
    block(kit, &SOUTH, 5, 26.4);
    kit.body.extrude(&LINK, 0.0, 8.0, glass(8.0 - GROUND), ROOF);
    kit.body.extrude(&LINK, 8.0, 8.4, WHITE, ROOF);
    for outline in [&NORTH, &TOWER, &SOUTH, &LINK] {
        kit.solid(outline);
    }
    north_ground_floor(kit);
    // The other doors, each under a white hood: the tower's lobby and the
    // south wing toward the courtyard between the wings, the south wing
    // toward San Salvador Street, where the university's access map marks
    // a door, and the low block toward the South Garage.
    for (outline, k, t) in ENTRANCES {
        let (at, out, along) = entrance(outline, k, t);
        let facing = bearing([0.0, 0.0], out.to_array());
        let pairs = pairs(outline);
        for &s in pairs {
            door(kit, at + along * s, out, 0.0);
        }
        let hood = (at + out * 1.2).to_array();
        let width = 4.4 + pairs.len() as f64 * 4.0 - 4.0;
        kit.fine
            .extrude(&rect(hood, [2.4, width], facing), 3.2, 3.5, WHITE, WHITE);
    }
}

/// The other doors: a block, a face of it and how far along it.
const ENTRANCES: [(&[[f64; 2]; 4], usize, f64); 4] = [
    (&TOWER, 3, 0.5),
    (&SOUTH, 0, 0.3),
    (&SOUTH, 2, 0.45),
    (&LINK, 0, 0.5),
];

/// Where an entrance stands on a face of `outline`: its middle, its way
/// out and the way along the face.
fn entrance(outline: &[[f64; 2]; 4], k: usize, t: f64) -> (DVec2, DVec2, DVec2) {
    let middle = outline.iter().map(|&p| DVec2::from(p)).sum::<DVec2>() / 4.0;
    let (a, c) = (DVec2::from(outline[k]), DVec2::from(outline[(k + 1) % 4]));
    (a.lerp(c, t), outward(a, c, middle), (c - a).normalize())
}

/// Where along its face each pair of doors of an entrance stands: two
/// pairs into the tower's lobby, one elsewhere.
fn pairs(outline: &[[f64; 2]; 4]) -> &'static [f64] {
    if outline == &TOWER {
        &[-2.2, 2.2]
    } else {
        &[0.0]
    }
}

/// A pair of glass doors 3.2 m wide in a white frame, standing on the wall
/// at `on` whose way out is `out`, on a floor `floor` m up.
fn door(kit: &mut Kit, on: DVec2, out: DVec2, floor: f64) {
    let at = on + out * 0.16;
    let facing = bearing([0.0, 0.0], out.to_array());
    kit.fine
        .doors([at.x, floor, at.y], facing, [3.2, 2.65], [WHITE, DOORS]);
}

/// Four steps up from the walk to the podium, `width` m wide, centered on
/// `on` at the podium's edge whose way out is `out`, with a black rail at
/// each side.
fn steps(kit: &mut Kit, on: DVec2, out: DVec2, width: f64) {
    let facing = bearing([0.0, 0.0], out.to_array());
    let across = out.perp();
    for k in 0..4 {
        let middle = on + out * (0.35 * (4 - k) as f64 - 0.175);
        let step = rect(middle.to_array(), [0.35, width], facing);
        kit.fine
            .extrude(&step, 0.0, 0.15 * (k + 1) as f64, PAVING, PAVING);
    }
    kit.fine
        .steps_foot((on + out * 1.4).to_array(), facing, width);
    for side in [-0.5, 0.5] {
        let at = |reach: f64, y: f64| {
            let q = on + across * (width * side - side * 0.5) + out * reach;
            [q.x, y, q.y]
        };
        let (low, high) = (at(1.25, 0.15 + 0.9), at(0.05, PODIUM + 0.9));
        kit.fine.bar(low, high, 0.05, RAIL);
        kit.fine.bar(at(1.25, 0.15), low, 0.05, RAIL);
        kit.fine.bar(at(0.05, PODIUM), high, 0.05, RAIL);
    }
}

/// The north slab's ground floor: glass set back behind square white
/// columns, with doors toward the paseo and toward the science building.
fn north_ground_floor(kit: &mut Kit) {
    kit.body.extrude(&NORTH, 0.0, PODIUM, PAVING, PAVING);
    let middle = NORTH.iter().map(|&p| DVec2::from(p)).sum::<DVec2>() / 4.0;
    let mut posts = Vec::new();
    for k in 0..4 {
        let (a, c) = (DVec2::from(NORTH[k]), DVec2::from(NORTH[(k + 1) % 4]));
        // The ends are blank walls to the ground (see `block`).
        if a.distance(c) < 30.0 {
            continue;
        }
        let out = outward(a, c, middle);
        let facing = bearing([0.0, 0.0], out.to_array());
        for p in stations(&[a.to_array(), c.to_array()], 6.0) {
            let q = (DVec2::from(p) - out * 0.4).to_array();
            kit.fine
                .extrude(&rect(q, [0.8, 0.8], facing), 0.0, GROUND, WHITE, WHITE);
            posts.push(q);
        }
        // Doors in the middle of the long faces, up steps.
        if a.distance(c) > 50.0 {
            door(kit, (a + c) / 2.0 - out * RECESS, out, PODIUM);
            steps(kit, (a + c) / 2.0, out, 5.0);
        }
    }
    // The broad steps at the east end of the face toward the paseo.
    let (a, c) = (DVec2::from(NORTH[0]), DVec2::from(NORTH[1]));
    steps(
        kit,
        c + (a - c).normalize() * 9.0,
        outward(a, c, middle),
        9.0,
    );
    kit.posts(&posts, 0.45);
}

/// The way out of the face from `a` to `c` of a block whose middle is
/// `middle`.
fn outward(a: DVec2, c: DVec2, middle: DVec2) -> DVec2 {
    let out = (c - a).normalize().perp();
    if out.dot((a + c) / 2.0 - middle) < 0.0 {
        -out
    } else {
        out
    }
}

/// A block over `outline` to `top` m: dark glass with `floors` floors over
/// the ground floor, a white band at each floor and the parapet, and
/// white fins every 1.5 m round it. The north slab's ground floor stands
/// back behind columns; the others' fins come down to the ground.
fn block(kit: &mut Kit, outline: &[[f64; 2]; 4], floors: u32, top: f64) {
    let floor = (top - 1.0 - GROUND) / f64::from(floors);
    let b = &mut kit.body;
    if outline == &NORTH {
        b.extrude(&inset(outline, RECESS), 0.0, GROUND, DARK, ROOF);
        b.extrude(outline, GROUND, top, glass(floor), ROOF);
    } else {
        b.extrude(outline, 0.0, top, glass(floor), ROOF);
    }
    let ring = inset(outline, -0.3);
    for k in 0..=floors {
        let y = GROUND + floor * f64::from(k);
        let band = if k == floors { top - y } else { 0.6 };
        b.extrude(&ring, y, y + band, WHITE, ROOF);
    }
    let middle = outline.iter().map(|&p| DVec2::from(p)).sum::<DVec2>() / 4.0;
    // Where the ground floor is flush, the fins come down it, but over the
    // doors.
    let doors: Vec<(usize, DVec2, f64)> = ENTRANCES
        .iter()
        .filter(|(o, _, _)| *o == outline)
        .map(|&(o, k, t)| (k, entrance(o, k, t).0, 2.4 * pairs(o).len() as f64))
        .collect();
    for k in 0..4 {
        let (a, c) = (DVec2::from(outline[k]), DVec2::from(outline[(k + 1) % 4]));
        let out = outward(a, c, middle);
        let facing = bearing([0.0, 0.0], out.to_array());
        if outline == &NORTH && a.distance(c) < 30.0 {
            // The slab's ends: blank walls of square white panels from the
            // ground to the parapet, standing out over the bands' ends.
            let wall = rect(
                ((a + c) / 2.0 + out * 0.18).to_array(),
                [0.4, a.distance(c) + 0.6],
                facing,
            );
            kit.body.extrude(&wall, 0.0, top, END, ROOF);
            continue;
        }
        for p in stations(&[a.to_array(), c.to_array()], 1.5)
            .into_iter()
            .skip(1)
        {
            let p = DVec2::from(p);
            let over_door = doors
                .iter()
                .any(|&(d, at, reach)| d == k && at.distance(p) < reach);
            let from = if outline == &NORTH {
                GROUND
            } else if over_door {
                3.5
            } else {
                0.3
            };
            let q = (p + out * 0.25).to_array();
            kit.fine
                .extrude(&rect(q, [0.5, 0.45], facing), from, top - 1.0, WHITE, WHITE);
        }
    }
}

// Outlines in meters from the landmark's point, from way 25774763 and its
// parts.

/// The north slab.
const NORTH: [[f64; 2]; 4] = [[-66.6, -7.4], [5.7, -50.9], [18.6, -29.3], [-53.8, 14.1]];
/// Part 962992410, the tower between the wings.
const TOWER: [[f64; 2]; 4] = [[-0.7, 12.0], [9.0, 6.4], [-3.9, -15.9], [-13.6, -10.2]];
/// Part 962992412, the low block east of the tower.
const LINK: [[f64; 2]; 4] = [[13.0, -25.9], [26.1, -3.9], [10.2, 5.7], [-2.9, -16.2]];
/// The south wing, part 962992416 less its light wells.
const SOUTH: [[f64; 2]; 4] = [[-40.6, 36.1], [31.6, -7.1], [43.6, 13.1], [-28.5, 56.4]];
