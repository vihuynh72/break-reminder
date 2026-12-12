//! Campus Village Building B (2005), the tower of San José State
//! University's student housing on South 10th Street north of East San
//! Salvador: a U of fifteen floors in dusty rose render with cream bays and a
//! cream top, opening onto 10th Street; in the middle of its face to the
//! campus, a cream bay under a clock in a round pediment, and behind it a
//! dark red metal hip roof with a cupola and a spire. Wings of nine floors under
//! red hip roofs run along 10th Street, their ends seven, over two floors
//! of brick, with deep slots between the bays.
//!
//! Sources: the outline and the heights of its parts are OpenStreetMap's
//! (way 25774742 and ways 1020998385 to 1020998399; © OpenStreetMap
//! contributors, ODbL), simplified to half a meter. The tower's U and the
//! floors (fifteen, the wings nine and their ends seven) are from the
//! university's published floor plans of Building B. The rest is by eye
//! from photographs on Wikimedia Commons (category "Campus Village Building
//! B"), for shape and color only.

use super::kit::{arch, arch_curve, dir, inset, rect, Finish, Kit, Render, Room, Shapes};
use super::trim::curtain;
use super::{Landmark, Replace};
use crate::world::buildings::Kind;
use bevy::math::DVec2;
use pitstop_map::tile::inside;

pub const CAMPUS_VILLAGE_B: Landmark = Landmark {
    name: "Campus Village B",
    // In front of the tower's face to the campus, in the same map tile as
    // the building; the ground in the tower's court dips.
    at: (37.335032, -121.877619),
    replaces: &[Replace::Named("Campus Village B")],
    bounds: [[-46.0, -1.5, -92.0], [90.0, 66.0, 82.0]],
    build,
};

/// Dusty rose render with a window to each bay, floors 3 m apart over a
/// 4.5 m ground floor.
const ROSE: Finish = Finish::Rendered {
    kind: Kind::Apartment,
    look: 82,
    floor: FLOOR as f32,
    ground: GROUND as f32,
    render: Render::Rose,
};
/// Cream render: the top floors, the middle bay and the base of the tower.
pub(super) const CREAM: Finish = Finish::Rendered {
    kind: Kind::Apartment,
    look: 0,
    floor: FLOOR as f32,
    ground: GROUND as f32,
    render: Render::Cream,
};
/// The wings' two floors of red brick, its courses drawn by the shader;
/// their windows and doors are drawn.
const BRICK: Finish = Finish::Brick(0x7A4842);
/// The brick floors' windows about this far apart, and the length of wall
/// that has a door in its middle.
const BAY: f64 = 4.5;
const ENTRY: f64 = 20.0;
/// How high a stoop climbs to its door.
const STOOP: f64 = 0.9;
/// The glass in the slots either side of the middle bay.
const GLASS: Finish = Finish::Windows {
    kind: Kind::Tower,
    look: 5,
    floor: FLOOR as f32,
    ground: GROUND as f32,
};
/// The brick floors' windows' glass, onto the residents' rooms, and the
/// doors' glass, onto the lobby.
const PANE: Finish = Finish::Glass {
    room: Room::Residence,
    tint: 0x3E4A52,
    floor: FLOOR as f32,
    ground: GROUND as f32,
};
const LOBBY: Finish = Finish::Glass {
    room: Room::Lobby,
    tint: 0x4A5660,
    floor: FLOOR as f32,
    ground: GROUND as f32,
};
/// The glazed stairs' glass, onto their flights.
const STAIR: Finish = Finish::Glass {
    room: Room::Stair,
    tint: 0x3E4A52,
    floor: FLOOR as f32,
    ground: GROUND as f32,
};
/// The brick floors' dark green window and door frames, and their glazing
/// bars over the glass.
const FRAME: Finish = Finish::Paint(0x2E4A40, 0.5, 0.2);
const BARS: Finish = Finish::Ink {
    rgb: 0x2E4A40,
    under: 0x3E4A52,
    rough: 0.5,
    metal: 0.2,
};
/// The balconies' dark railings, over the glass behind them.
const RAIL: Finish = Finish::Ink {
    rgb: 0x1F2624,
    under: 0x3E4A52,
    rough: 0.5,
    metal: 0.4,
};
/// Cornices, bands and the pediment.
const TRIM: Finish = Finish::Paint(0xE8DCC6, 0.8, 0.0);
/// The cream render of the pilasters at the blocks' corners, as the cream
/// render under the windows.
const PILASTER: Finish = Finish::Stucco(0xE6D9BF);
/// The Resident Activity Center's cream render.
const PAVILION: Finish = Finish::Stucco(0xE6D9C2);
/// The roofs' dark red-brown metal.
const TILES: Finish = Finish::Paint(0x6E3A36, 0.5, 0.2);
/// The dark brown eaves of the blocks under their hip roofs.
const EAVE: Finish = Finish::Paint(0x4D3B31, 0.7, 0.0);
const ROOF: Finish = Finish::Deck(2);
const FACE: Finish = Finish::Paint(0xF3F0E6, 0.5, 0.0);
const DARK: Finish = Finish::Paint(0x2A2C2E, 0.5, 0.3);
const SPIRE: Finish = Finish::Paint(0xDCD8CE, 0.5, 0.4);

/// The ground floor and the floors above it, in meters.
const GROUND: f64 = 4.5;
const FLOOR: f64 = 3.0;
/// The tops of the brick, the end bays' walls, the wings' walls and the
/// tower's walls.
pub(super) const BASE: f64 = GROUND + FLOOR;
const ENDS: f64 = GROUND + 6.0 * FLOOR;
const WINGS: f64 = GROUND + 8.0 * FLOOR;
const TOWER: f64 = GROUND + 14.0 * FLOOR;
/// The cornice's depth, and the top of the tower's parapet (OpenStreetMap
/// gives the arms 47.8 m).
const CORNICE: f64 = 0.8;
const PARAPET: f64 = TOWER + 1.3;
/// The bearing from the campus toward 10th Street, and along 10th Street
/// southward.
const ACROSS: f64 = 59.5;
const ALONG: f64 = ACROSS + 90.0;
/// The middle of the tower's U, in meters across and along from the point.
const MIDDLE: [f64; 2] = [15.0, 5.0];

fn build(kit: &mut Kit) {
    tower(kit);
    for (wing, end) in [(&WING_NORTH, &END_NORTH), (&WING_SOUTH, &END_SOUTH)] {
        block(kit, wing, WINGS, 4.1);
        block(kit, end, ENDS, 1.7);
    }
    let court = plan(&COURT);
    kit.body.extrude(&court, 0.0, GROUND, CREAM, ROOF);
    kit.body.extrude(&court, GROUND, GROUND + 0.5, TRIM, ROOF);
    kit.solid(&court);
    crown(kit);
}

/// The point `u` m across toward 10th Street and `v` m along it southward
/// from the middle of the tower's U.
fn at(u: f64, v: f64) -> [f64; 2] {
    (dir(ACROSS) * (u + MIDDLE[0]) + dir(ALONG) * (v + MIDDLE[1])).to_array()
}

fn plan(points: &[[f64; 2]]) -> Vec<[f64; 2]> {
    points.iter().map(|&[u, v]| at(u, v)).collect()
}

/// An outline pushed `by` m out from every side, for cornices and bands.
fn proud(points: &[[f64; 2]], by: f64) -> Vec<[f64; 2]> {
    super::kit::inset(&plan(points), -by)
}

/// The tower: cream to the second floor, rose to the thirteenth, cream
/// above under a cornice; the stair and lift cores standing higher at the
/// ends of the U, and the cream middle bay with glass slots either side.
fn tower(kit: &mut Kit) {
    let outline = plan(&TOWER_U);
    kit.solid(&outline);
    let b = &mut kit.body;
    b.extrude(&outline, 0.0, BASE, CREAM, ROOF);
    b.extrude(&proud(&TOWER_U, 0.15), BASE, BASE + 0.4, TRIM, TRIM);
    b.extrude(&outline, BASE + 0.4, TOWER - 2.0 * FLOOR, ROSE, ROOF);
    b.extrude(&outline, TOWER - 2.0 * FLOOR, TOWER, CREAM, ROOF);
    b.extrude(&proud(&TOWER_U, 0.4), TOWER, TOWER + CORNICE, TRIM, TRIM);
    b.extrude(&outline, TOWER + CORNICE, PARAPET, TRIM, ROOF);
    for side in [1.0, -1.0] {
        // The lift and stair cores at the ends of the arms.
        let core = plan(&[
            [10.6, side * 12.9],
            [20.3, side * 12.9],
            [20.3, side * 20.4],
            [10.6, side * 20.4],
        ]);
        b.extrude(&core, PARAPET, 55.0, CREAM, ROOF);
        // The glass slot between the middle bay and a corner bay, a little
        // proud of its recess.
        let slot = plan(&[
            [-15.3, side * 10.05],
            [-15.05, side * 10.05],
            [-15.05, side * 13.85],
            [-15.3, side * 13.85],
        ]);
        b.extrude(&slot, BASE + 0.4, TOWER, GLASS, ROOF);
    }
    // The middle bay: cream, standing out of the rose face.
    let bay = plan(&[[-20.2, -2.9], [-19.0, -2.9], [-19.0, 4.0], [-20.2, 4.0]]);
    b.extrude(&bay, 0.0, TOWER, CREAM, ROOF);
    kit.solid(&bay);
    activity_center(kit);
}

/// The Resident Activity Center's front at the foot of the middle bay: a
/// cream pavilion of two floors, glass doors between glazed bays, over
/// them an arched window behind a railing between two square ones, and the
/// name on the frieze under its cornice.
fn activity_center(kit: &mut Kit) {
    let facing = ACROSS + 180.0;
    let front = -22.8;
    let pavilion = plan(&[[front, -6.0], [-19.3, -6.0], [-19.3, 7.1], [front, 7.1]]);
    kit.solid(&pavilion);
    kit.body.extrude(&pavilion, 0.0, 9.6, PAVILION, ROOF);
    kit.body.extrude(
        &proud(
            &[[front, -6.0], [-19.6, -6.0], [-19.6, 7.1], [front, 7.1]],
            0.25,
        ),
        9.6,
        10.1,
        TRIM,
        TRIM,
    );
    let on = |v: f64, ahead: f64| {
        let [x, z] = at(front - ahead, v);
        [x, 0.0, z]
    };
    let f = &mut kit.fine;
    // The ground floor: doors in the middle, a glazed bay either side.
    f.doors(on(0.55, 0.02), facing, [2.4, 2.8], [FRAME, LOBBY]);
    let transom = rect([0.0, 3.3], [2.6, 0.8], 90.0);
    f.pane(&transom, on(0.55, 0.01), facing, FRAME);
    f.pane(
        &rect([0.0, 3.3], [2.4, 0.6], 90.0),
        on(0.55, 0.02),
        facing,
        LOBBY,
    );
    for v in [-3.6, 4.7] {
        f.pane(
            &rect([0.0, 1.9], [2.8, 3.4], 90.0),
            on(v, 0.01),
            facing,
            FRAME,
        );
        f.pane(
            &rect([0.0, 1.95], [2.6, 3.2], 90.0),
            on(v, 0.02),
            facing,
            LOBBY,
        );
        let bars = [[[0.0, 0.35], [0.0, 3.55]], [[-1.3, 2.7], [1.3, 2.7]]];
        f.strokes(on(v, 0.03), facing, &bars, 0.07, BARS);
        // A lantern on the pier beside the doors.
        let side = if v < 0.0 { -1.9 } else { 1.9 };
        let [x, _, z] = on(0.55 + side, 0.1);
        f.extrude(&rect([x, z], [0.22, 0.22], facing), 2.3, 2.75, DARK, DARK);
    }
    // The floor above: an arched window behind a railing, and a square one
    // either side.
    let mut arched = vec![[2.6, 4.9]];
    arched.extend(arch_curve(5.2, [7.0, 1.1], 6).into_iter().rev());
    arched.push([-2.6, 4.9]);
    f.pane(&arched, on(0.55, 0.01), facing, FRAME);
    let glass: Vec<[f64; 2]> = inset(&arched, 0.1);
    f.pane(&glass, on(0.55, 0.02), facing, LOBBY);
    let bars: Vec<[[f64; 2]; 2]> = [-1.25, 0.0, 1.25]
        .map(|u| [[u, 5.0], [u, 7.9]])
        .into_iter()
        .chain([[[-2.5, 7.0], [2.5, 7.0]]])
        .collect();
    f.strokes(on(0.55, 0.03), facing, &bars, 0.08, BARS);
    let mut rail = vec![[[-2.7, 5.95], [2.7, 5.95]]];
    rail.extend((0..=18).map(|k| {
        let u = -2.6 + 5.2 * f64::from(k) / 18.0;
        [[u, 4.9], [u, 5.95]]
    }));
    f.strokes(on(0.55, 0.3), facing, &rail, 0.05, RAIL);
    let [x, _, z] = on(0.55, 0.17);
    f.extrude(&rect([x, z], [0.36, 5.8], facing), 4.72, 4.9, TRIM, TRIM);
    for v in [-3.95, 5.05] {
        let [x, _, z] = on(v, 0.0);
        window(f, [x, z], facing, [5.0, 7.2], false);
    }
    for (line, y) in [
        ("SAN JOSE STATE UNIVERSITY", 8.85),
        ("RESIDENT ACTIVITY CENTER", 8.3),
    ] {
        let [x, _, z] = on(0.55, 0.02);
        f.letters([x, y, z], facing, line, 0.36, DARK);
    }
}

/// A wing or an end bay along 10th Street: brick for two floors under a
/// band, dusty rose render, a cream top floor, a cornice and a dark red
/// metal hip roof
/// `rise` m tall.
fn block(kit: &mut Kit, points: &[[f64; 2]], walls: f64, rise: f64) {
    // The roof covers the block's box, its slots too.
    let (lo, hi) = points
        .iter()
        .fold(([f64::MAX; 2], [f64::MIN; 2]), |(lo, hi), &[u, v]| {
            ([lo[0].min(u), lo[1].min(v)], [hi[0].max(u), hi[1].max(v)])
        });
    let middle = at((lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0);
    let size = [hi[1] - lo[1], hi[0] - lo[0]];
    village(
        kit,
        &plan(points),
        walls,
        &[(middle, size, ALONG)],
        rise,
        Arches::Second,
        &[],
    );
}

/// Which brick floor of a block has round-headed windows: the ground
/// floor, as on Building A, or the second, as on B and C.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Arches {
    Ground,
    Second,
}

/// A block of Campus Village, whose buildings A, B and C are dressed
/// alike: on `outline`, two floors of brick under a band, dusty rose render, a
/// cream top floor under a dark eave whose top is `walls` m up, and over
/// each of `roofs` (its middle, its [length along its bearing, width] and
/// its bearing) a dark red metal hip roof `rise` m tall. The entrances in
/// the walls facing one of `stoops` stand up a stoop.
pub(super) fn village(
    kit: &mut Kit,
    outline: &[[f64; 2]],
    walls: f64,
    roofs: &[([f64; 2], [f64; 2], f64)],
    rise: f64,
    arches: Arches,
    stoops: &[f64],
) {
    kit.solid(outline);
    let b = &mut kit.body;
    b.extrude(outline, 0.0, BASE, BRICK, ROOF);
    b.extrude(&inset(outline, -0.15), BASE, BASE + 0.4, TRIM, TRIM);
    b.extrude(outline, BASE + 0.4, walls - FLOOR, ROSE, ROOF);
    b.extrude(outline, walls - FLOOR, walls, CREAM, ROOF);
    b.extrude(&inset(outline, -0.5), walls, walls + CORNICE, EAVE, EAVE);
    corners(
        b,
        outline,
        [BASE + 0.4, walls - FLOOR],
        [1.6, 10.0],
        PILASTER,
    );
    let eave = walls + CORNICE;
    for &(middle, size, bearing) in roofs {
        b.roof(
            middle,
            size,
            bearing,
            [eave, eave + rise],
            true,
            [TILES, EAVE],
        );
    }
    brick_floors(kit, outline, arches, stoops);
}

/// Cream corners standing a little out of the rose render at the outer
/// corners of `outline` between walls at least `least` m long, from `from`
/// to `to` m up, reaching `width` m along each wall: narrow pilasters of
/// `finish`, or bays wide enough for windows.
pub(super) fn corners(
    s: &mut Shapes,
    outline: &[[f64; 2]],
    [from, to]: [f64; 2],
    [width, least]: [f64; 2],
    finish: Finish,
) {
    let p: Vec<DVec2> = outline.iter().map(|&q| DVec2::from(q)).collect();
    let n = p.len();
    let area: f64 = (0..n).map(|k| p[k].perp_dot(p[(k + 1) % n])).sum();
    for k in 0..n {
        let (a, c, b) = (p[(k + n - 1) % n], p[k], p[(k + 1) % n]);
        let turn = (c - a).perp_dot(b - c) * area.signum();
        if turn <= 0.0 || a.distance(c) < least || c.distance(b) < least {
            continue;
        }
        let (back, on) = ((a - c).normalize() * width, (b - c).normalize() * width);
        let square = [c, c + on, c + on + back, c + back].map(|q| q.to_array());
        s.extrude(&inset(&square, -0.12), from, to, finish, finish);
    }
}

/// The two brick floors on every wall of `outline` long enough for a
/// window: a cream water table and a cream course at the second floor
/// along the brick, windows about [`BAY`] m apart, round-headed on the
/// floor `arches` names; in the middle of each wall over [`ENTRY`] m long
/// an entrance instead, up a stoop on the walls facing one of `stoops`.
fn brick_floors(kit: &mut Kit, outline: &[[f64; 2]], arches: Arches, stoops: &[f64]) {
    let ring: Vec<DVec2> = outline.iter().map(|&p| DVec2::from(p)).collect();
    let n = ring.len();
    for k in 0..n {
        let (a, b) = (ring[k], ring[(k + 1) % n]);
        let length = a.distance(b);
        let count = ((length - 3.0) / BAY).floor();
        if count < 1.0 {
            continue;
        }
        let along = (b - a) / length;
        // Of the two sides, the one away from the block's inside.
        let mut out = along.perp();
        if inside(std::slice::from_ref(&ring), (a + b) / 2.0 + out * 0.5) {
            out = -out;
        }
        let facing = super::kit::bearing([0.0, 0.0], out.to_array());
        // The courses, seen from in front: u runs to the right.
        let right = super::kit::dir(facing - 90.0);
        let (ua, ub) = ((a - b).dot(right) / 2.0, (b - a).dot(right) / 2.0);
        let middle = (a + b) / 2.0 + out * 0.03;
        let courses = [[[ua, 0.55], [ub, 0.55]], [[ua, GROUND], [ub, GROUND]]];
        kit.fine
            .strokes([middle.x, 0.0, middle.y], facing, &courses, 0.22, TRIM);
        let door = (length > ENTRY).then_some((count / 2.0).floor() as i32);
        for j in 0..=count as i32 {
            let s = 1.5 + (length - 3.0) * f64::from(j) / count;
            let at = |ahead: f64| (a + along * s + out * ahead).to_array();
            let second = arches == Arches::Second;
            // The second floor's windows: a round head springs lower.
            let upper = [GROUND + 0.7, GROUND + if second { 2.0 } else { 2.6 }];
            window(&mut kit.fine, at(0.0), facing, upper, second);
            if Some(j) == door {
                let up = stoops
                    .iter()
                    .any(|&b| ((facing - b).rem_euclid(360.0) + 10.0) % 360.0 < 20.0);
                entrance(kit, at(0.0), facing, if up { STOOP } else { 0.0 });
            } else if second {
                window(&mut kit.fine, at(0.0), facing, [0.8, 3.4], false);
            } else {
                window(&mut kit.fine, at(0.0), facing, [0.75, 2.75], true);
            }
        }
    }
}

/// An entrance in the brick at `on` facing `facing`: glass doors in a dark
/// green frame under a glazed transom, in a cream surround, `rise` m up:
/// at the walk under a canopy, or up a stoop.
fn entrance(kit: &mut Kit, on: [f64; 2], facing: f64, rise: f64) {
    let out = dir(facing);
    let at = |ahead: f64| (DVec2::from(on) + out * ahead).to_array();
    let s = &mut kit.fine;
    s.extrude(
        &rect(at(0.1), [0.3, 3.4], facing),
        rise,
        rise + 3.6,
        TRIM,
        TRIM,
    );
    let [x, z] = at(0.26);
    s.doors([x, rise, z], facing, [2.0, 2.6], [FRAME, LOBBY]);
    let transom = rect([0.0, rise + 3.05], [2.2, 0.7], 90.0);
    s.pane(&transom, [x, 0.0, z], facing, FRAME);
    let [x, z] = at(0.27);
    let glass = rect([0.0, rise + 3.05], [2.0, 0.5], 90.0);
    s.pane(&glass, [x, 0.0, z], facing, LOBBY);
    if rise == 0.0 {
        s.extrude(&rect(at(0.9), [1.6, 3.8], facing), 3.7, 3.95, TRIM, TRIM);
    } else {
        stoop(kit, on, facing, rise);
    }
}

/// A stoop up to a door `rise` m up in the wall at `on` facing `facing`: a
/// landing before the door, steps down along the wall to its right, and
/// black railings of pickets round them.
fn stoop(kit: &mut Kit, on: [f64; 2], facing: f64, rise: f64) {
    let (out, right) = (dir(facing), dir(facing - 90.0));
    let on = DVec2::from(on);
    let (deep, half) = (1.5, 1.5);
    let landing = rect(
        (on + out * deep / 2.0).to_array(),
        [deep, 2.0 * half],
        facing,
    );
    kit.body.extrude(&landing, 0.0, rise, TRIM, TRIM);
    let steps = (rise / 0.15).round() as usize;
    for k in 1..steps {
        let middle = on + out * deep / 2.0 + right * (half + 0.3 * k as f64 - 0.15);
        let step = rect(middle.to_array(), [deep, 0.3], facing);
        kit.fine
            .extrude(&step, 0.0, rise - 0.15 * k as f64, TRIM, TRIM);
    }
    let foot = half + 0.3 * (steps - 1) as f64;
    let bottom = on + right * foot + out * deep / 2.0;
    kit.fine.steps_foot(bottom.to_array(), facing - 90.0, deep);
    kit.solid(&rect(
        (on + out * deep / 2.0 + right * (foot - half) / 2.0).to_array(),
        [deep, half + foot],
        facing,
    ));
    // The railings, pickets 0.12 m apart under a rail: along the landing's
    // front and down the steps' outer edge, and along its left side.
    let floor = |u: f64| rise - 0.15 * ((u - half) / 0.3).ceil().clamp(0.0, (steps - 1) as f64);
    let pickets = |from: f64, to: f64, floor: &dyn Fn(f64) -> f64| {
        let count = ((to - from) / 0.12).ceil() as usize;
        let mut lines: Vec<[[f64; 2]; 2]> = (0..=count)
            .map(|k| from + (to - from) * k as f64 / count as f64)
            .map(|u| [[u, floor(u)], [u, floor(u) + 0.95]])
            .collect();
        lines.push([
            [from, floor(from) + 0.95],
            [to.min(half), floor(to.min(half)) + 0.95],
        ]);
        lines
    };
    let mut front = pickets(-half, foot, &floor);
    front.push([[half, rise + 0.95], [foot, floor(foot) + 0.95]]);
    let edge = (on + out * (deep - 0.04)).to_array();
    kit.fine
        .strokes([edge[0], 0.0, edge[1]], facing, &front, 0.035, RAIL);
    let side = on - right * (half - 0.04);
    let lines = pickets(0.0, deep, &|_| rise);
    kit.fine
        .strokes([side.x, 0.0, side.y], facing + 90.0, &lines, 0.035, RAIL);
}

/// A window 1.5 m wide from `sill` to `head` m up in the wall at `on`
/// facing `facing`, flat on the brick: a dark green frame, the glass inside
/// it, a bar down the middle and one across, and a cream sill; with
/// `arched`, a round head springing from `head`, the bar across there.
/// Flat panes rather than solids, as the village has some 200 of them a
/// building.
fn window(s: &mut Shapes, [x, z]: [f64; 2], facing: f64, [sill, head]: [f64; 2], arched: bool) {
    let (half, out) = (0.75, dir(facing));
    let place = |d: f64| [x + out.x * d, 0.0, z + out.y * d];
    let shape = |half: f64, sill: f64| {
        if arched {
            let mut o = vec![[half, sill]];
            o.extend(arch_curve(2.0 * half, [head, half], 5).into_iter().rev());
            o.push([-half, sill]);
            o
        } else {
            rect([0.0, (sill + head) / 2.0], [2.0 * half, head - sill], 90.0)
        }
    };
    let f = 0.07;
    let frame = if arched {
        shape(half + f, sill - f)
    } else {
        rect(
            [0.0, (sill + head) / 2.0],
            [2.0 * half + 2.0 * f, head - sill + 2.0 * f],
            90.0,
        )
    };
    s.pane(&frame, place(0.01), facing, FRAME);
    s.pane(&shape(half, sill), place(0.02), facing, PANE);
    let cross = if arched {
        head
    } else {
        sill + 0.65 * (head - sill)
    };
    let bars = [[[0.0, sill], [0.0, cross]], [[-half, cross], [half, cross]]];
    s.strokes(place(0.03), facing, &bars, 0.06, BARS);
    let ledge = [[
        [-half - 0.12, sill - f - 0.05],
        [half + 0.12, sill - f - 0.05],
    ]];
    s.strokes(place(0.035), facing, &ledge, 0.12, TRIM);
}

/// A glazed stair `width` m wide standing a little out of the wall at `on`
/// that faces `facing`, from the ground to `top`: glass onto its flights
/// in a dark green grid.
pub(super) fn stair_slot(kit: &mut Kit, on: [f64; 2], facing: f64, width: f64, top: f64) {
    let (out, right) = (dir(facing), dir(facing - 90.0));
    let front = DVec2::from(on) + out * 0.3;
    let middle = DVec2::from(on) + out * 0.1;
    let glass = rect(middle.to_array(), [0.4, width], facing);
    kit.body.extrude(&glass, 0.0, top, STAIR, ROOF);
    kit.solid(&glass);
    let ends = [front - right * width / 2.0, front + right * width / 2.0].map(|p| p.to_array());
    curtain(
        &mut kit.fine,
        ends,
        facing,
        [0.0, top, top],
        [1.3, 1.5, 0.09],
        BARS,
    );
}

/// A balcony on the floor `floor` m up in the wall at `on` facing
/// `facing`: a glazed door behind it, a cream slab standing out half a
/// meter and a dark railing of pickets round it.
pub(super) fn balcony(s: &mut Shapes, on: [f64; 2], facing: f64, floor: f64) {
    let out = dir(facing);
    let at = |ahead: f64, y: f64| {
        let p = DVec2::from(on) + out * ahead;
        [p.x, y, p.y]
    };
    let door = rect([0.0, floor + 1.2], [1.4, 2.3], 90.0);
    s.pane(&door, at(0.01, 0.0), facing, FRAME);
    s.pane(
        &rect([0.0, floor + 1.22], [1.26, 2.16], 90.0),
        at(0.02, 0.0),
        facing,
        PANE,
    );
    let [x, _, z] = at(0.27, 0.0);
    s.extrude(
        &rect([x, z], [0.52, 1.9], facing),
        floor - 0.22,
        floor,
        TRIM,
        TRIM,
    );
    let (half, deep) = (0.88, 0.5);
    let mut front = vec![[[-half, 1.05], [half, 1.05]], [[-half, 0.12], [half, 0.12]]];
    front.extend((0..=16).map(|k| {
        let u = -half + 0.04 + (2.0 * half - 0.08) * f64::from(k) / 16.0;
        [[u, 0.12], [u, 1.05]]
    }));
    s.strokes(at(deep, floor), facing, &front, 0.035, RAIL);
    for side in [1.0, -1.0] {
        let p = DVec2::from(on) + dir(facing + 90.0) * half * side;
        let lines: Vec<[[f64; 2]; 2]> = [[[0.0, 1.05], [deep, 1.05]], [[0.0, 0.12], [deep, 0.12]]]
            .into_iter()
            .chain([0.15, 0.3, 0.45].map(|t| [[t, 0.12], [t, 1.05]]))
            .map(|l| l.map(|[u, v]| [u * side, v]))
            .collect();
        s.strokes([p.x, floor, p.y], facing + 90.0 * side, &lines, 0.035, RAIL);
    }
}

/// The crown of the middle bay: a round pediment with the clock facing the
/// campus, the red hip roof behind it, its cupola and spire.
fn crown(kit: &mut Kit) {
    let facing = ACROSS + 180.0;
    let [x, z] = at(-19.7, 0.55);
    kit.body.upright(
        &arch(7.0, [0.0, 2.6], 3.5),
        [x, TOWER, z],
        facing,
        1.0,
        TRIM,
    );
    let center = TOWER + 2.9;
    let out = |by: f64| {
        let [x, z] = at(-20.2 - by, 0.55);
        [x, center, z]
    };
    let s = &mut kit.signature;
    s.disc(out(0.05), facing, 1.75, 0.1, DARK);
    s.disc(out(0.12), facing, 1.55, 0.06, FACE);
    // Ten past ten.
    let hand = |length: f64, clock: f64| {
        let d = DVec2::new(clock.to_radians().sin(), clock.to_radians().cos()) * length;
        let across = dir(facing - 90.0) * d.x;
        let [x, y, z] = out(0.2);
        [x + across.x, y + d.y, z + across.y]
    };
    s.bar(out(0.2), hand(0.8, -60.0), 0.14, DARK);
    s.bar(out(0.2), hand(1.25, 60.0), 0.1, DARK);

    // Way 1020998393: over the middle bay, 58 m to the cupola's top.
    let middle = at(-9.75, 0.45);
    kit.body.roof(
        middle,
        [21.5, 12.9],
        ALONG,
        [PARAPET, 54.0],
        true,
        [TILES, TRIM],
    );
    let cupola = rect(middle, [2.4, 2.4], ACROSS);
    kit.body.extrude(&cupola, 52.5, 56.0, TRIM, TRIM);
    kit.body.cone(middle, 1.75, 56.0, 2.0, 8, TILES);
    kit.signature.cone(middle, 0.22, 58.0, 7.0, 6, SPIRE);
}

// Outlines in meters across toward 10th Street and along it southward from
// the middle of the tower's U (see [`at`]).

/// Floors 4 to 15 of the floor plans, which OpenStreetMap's parts follow:
/// two arms reaching toward 10th Street, a chamfered bay at each corner to
/// the campus, and the middle bay between glass slots.
const TOWER_U: [[f64; 2]; 32] = [
    [20.3, -20.4],
    [20.3, -13.0],
    [-0.9, -13.0],
    [-0.9, 13.2],
    [20.3, 13.2],
    [20.3, 20.5],
    [14.2, 20.5],
    [14.2, 22.9],
    [11.8, 28.4],
    [7.9, 28.4],
    [7.9, 31.8],
    [-2.5, 31.8],
    [-2.5, 30.0],
    [-10.8, 30.0],
    [-17.7, 23.0],
    [-17.7, 14.0],
    [-15.2, 14.0],
    [-15.2, 10.0],
    [-19.3, 10.0],
    [-19.3, -9.9],
    [-15.2, -9.9],
    [-15.2, -13.8],
    [-17.7, -13.8],
    [-17.7, -22.8],
    [-10.8, -29.9],
    [-2.5, -29.9],
    [-2.5, -31.8],
    [7.9, -31.8],
    [7.9, -28.4],
    [11.8, -28.4],
    [14.2, -22.8],
    [14.2, -20.4],
];
/// Ways 1020998398 and 1020998390, the north wing, with the slots between
/// its bays on 10th Street; its west end hides in the tower's arm.
const WING_NORTH: [[f64; 2]; 20] = [
    [13.2, -72.2],
    [31.5, -72.2],
    [31.5, -56.9],
    [29.0, -56.9],
    [29.0, -55.6],
    [31.5, -55.6],
    [31.5, -45.2],
    [29.0, -45.2],
    [29.0, -43.9],
    [31.5, -43.9],
    [31.5, -33.5],
    [29.0, -33.5],
    [29.0, -32.3],
    [31.5, -32.3],
    [31.5, -21.6],
    [32.5, -21.6],
    [32.5, -13.0],
    [21.0, -13.0],
    [21.0, -24.0],
    [13.2, -24.0],
];
/// Ways 1020998391 and 1020998386, the south wing.
const WING_SOUTH: [[f64; 2]; 20] = [
    [13.2, 72.5],
    [31.5, 72.5],
    [31.5, 57.2],
    [29.0, 57.2],
    [29.0, 55.9],
    [31.5, 55.9],
    [31.5, 45.4],
    [29.0, 45.4],
    [29.0, 44.1],
    [31.5, 44.1],
    [31.5, 33.8],
    [29.0, 33.8],
    [29.0, 32.5],
    [31.5, 32.5],
    [31.5, 22.0],
    [32.5, 22.0],
    [32.5, 13.2],
    [21.0, 13.2],
    [21.0, 24.0],
    [13.2, 24.0],
];
/// Way 1020998394, the north end of seven floors.
const END_NORTH: [[f64; 2]; 4] = [[16.9, -80.2], [30.8, -80.2], [30.8, -72.2], [16.9, -72.2]];
/// The south end of seven floors, from the building's outline.
const END_SOUTH: [[f64; 2]; 4] = [[12.8, 72.5], [30.8, 72.5], [30.8, 83.4], [12.8, 83.4]];
/// Way 1020998396, the one floor that fills the back of the court opening
/// onto 10th Street; its sides hide in the arms.
const COURT: [[f64; 2]; 12] = [
    [-0.6, -14.0],
    [13.5, -14.0],
    [13.5, -11.1],
    [8.6, -11.1],
    [8.6, -3.6],
    [12.4, -3.6],
    [12.4, 4.6],
    [8.6, 4.6],
    [8.6, 10.1],
    [13.5, 10.1],
    [13.5, 14.2],
    [-0.6, 14.2],
];
