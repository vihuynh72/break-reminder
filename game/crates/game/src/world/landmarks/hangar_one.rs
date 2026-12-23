//! Hangar One at Moffett Field, built for the Navy's airships in 1933: a
//! barrel of steel 61 m tall and 94 m across, closed at each end by a pair
//! of curved doors that meet in the middle like halves of an orange peel
//! and stand a little proud of the barrel. White ribbed walls rise to 44 m
//! under a bare metal crown, with two rows of dark windows round the doors
//! and along the sides, tall ones at the ground and glass panels in the
//! crown.
//!
//! Sources: the outline, its place and its turn are OpenStreetMap's way
//! 4336012 (© OpenStreetMap contributors, ODbL). The sections of the barrel
//! and of the doors are measured in the USGS 3DEP point cloud of Santa
//! Clara County (2020, public domain). Wikipedia gives 345 by 94 m and 60 m
//! tall. The new walls, the metal crown and the windows are by eye from
//! press photographs of 2025 and 2026 and from photographs on Wikimedia
//! Commons, for shape and color only.

use super::kit::{dir, Finish, Kit, Shapes};
use super::{Landmark, Replace};
use crate::world::facade::{tag, Room, Surface};
use bevy::math::{DVec2, DVec3, Vec2};
use bevy::prelude::Color;

pub const HANGAR_ONE: Landmark = Landmark {
    name: "Hangar One",
    at: (37.4129, -122.054),
    replaces: &[Replace::Containing(37.4129, -122.054)],
    bounds: [[-98.0, -1.5, -176.0], [104.0, 64.0, 166.0]],
    build,
};

/// The bearing along the hangar from north to south.
const AXIS: f64 = 157.9;
/// The middle of the hangar from its point.
const MIDDLE: DVec2 = DVec2::new(3.4, -4.9);
/// Half of the barrel's length, and the axis each pair of doors turns
/// about, as far from the middle.
const BARREL: f64 = 131.0;
const HINGE: f64 = 127.0;
/// Where the pale base ends, and where the walls end and the crown begins.
const BASE: f64 = 3.2;
const EAVES: f64 = 44.0;

/// Half the barrel's width at each height, from below the ground up.
const SECTION: [[f64; 2]; 11] = [
    [47.3, -1.0],
    [46.4, BASE],
    [42.6, 12.0],
    [37.3, 24.0],
    [32.0, 36.0],
    [28.4, EAVES],
    [25.7, 48.0],
    [21.9, 52.0],
    [16.9, 56.0],
    [10.6, 59.0],
    [0.0, 61.3],
];
/// The doors' distance from their axis at each height.
const DOOR: [[f64; 2]; 9] = [
    [49.6, -1.0],
    [48.4, BASE],
    [42.2, 17.0],
    [36.2, 31.0],
    [30.4, EAVES],
    [25.0, 51.5],
    [18.6, 57.0],
    [10.0, 61.2],
    [0.0, 63.2],
];
/// Flat strips between ribs round each pair of doors; the two in the middle
/// have no windows.
const STRIPS: usize = 22;
/// Bays of windows along the barrel.
const BAYS: usize = 11;
/// How far the glass stands out of the walls.
const PROUD: f64 = 0.15;

const WALL: Surface = Surface::Panels {
    rgb: 0xE4E9EC,
    size: [2.0, 9.0],
    joint: 0.22,
    tone: 0.14,
};
const CROWN: Surface = Surface::Panels {
    rgb: 0x868D93,
    size: [2.0, 6.0],
    joint: 0.25,
    tone: 0.2,
};
const FOOT: Surface = Surface::Panels {
    rgb: 0xA9AEB1,
    size: [3.0, 5.0],
    joint: 0.1,
    tone: 0.15,
};
const GLASS: Surface = Surface::Glass {
    room: Room::Service,
    tint: 0x4A565C,
    floor: 60.0,
    ground: 60.0,
};
const SKYLIGHT: Surface = Surface::Glass {
    room: Room::Service,
    tint: 0x7F9A96,
    floor: 60.0,
    ground: 60.0,
};
const RIB: Finish = Finish::Paint(0xF1F3F3, 0.6, 0.0);
const RIB_CROWN: Finish = Finish::Paint(0x9AA1A6, 0.5, 0.2);

/// A point `u` m across toward the east side, `y` up and `v` along toward
/// the south doors, from the middle of the hangar.
fn at([u, y, v]: [f64; 3]) -> [f64; 3] {
    let p = MIDDLE + dir(AXIS - 90.0) * u + dir(AXIS) * v;
    [p.x, y, p.y]
}

/// A flat face through `corners`, counter-clockwise from outside, each a
/// point of [`at`] and how far along the wall it lies, for the pattern.
fn face(s: &mut Shapes, corners: &[([f64; 3], f64)], surface: Surface) {
    let p: Vec<DVec3> = corners.iter().map(|c| s.world(at(c.0))).collect();
    let normal = (p[1] - p[0]).cross(p[2] - p[0]).normalize().as_vec3();
    let color: Color = tag(0, 0, surface);
    let ids: Vec<u32> = (p.iter().zip(corners))
        .map(|(&p, &([_, y, _], along))| {
            let uv = Vec2::new(along as f32 / 3.0, y as f32);
            s.geometry.vertex(p, normal, uv, color)
        })
        .collect();
    for k in 1..ids.len() - 1 {
        s.geometry.triangle(ids[0], ids[k], ids[k + 1]);
    }
}

/// What covers the wall that starts at `from` m up.
fn cover(from: f64) -> Surface {
    match from {
        y if y < BASE => FOOT,
        y if y < EAVES => WALL,
        _ => CROWN,
    }
}

/// How far out `profile` is at `y` m up.
fn out(profile: &[[f64; 2]], y: f64) -> f64 {
    let k = profile.iter().position(|p| p[1] >= y).unwrap().max(1);
    let ([r0, y0], [r1, y1]) = (profile[k - 1], profile[k]);
    r0 + (r1 - r0) * (y - y0) / (y1 - y0)
}

/// A point of [`at`] `r` m from the axis of the doors at the south `end`
/// (1) or the north (-1), `y` up, `angle` degrees round from the hangar's
/// own line.
fn round(end: f64, r: f64, y: f64, angle: f64) -> [f64; 3] {
    let (sin, cos) = angle.to_radians().sin_cos();
    [end * r * sin, y, end * (HINGE + r * cos)]
}

fn build(kit: &mut Kit) {
    let mut outline = Vec::new();
    for end in [1.0, -1.0] {
        barrel_side(kit, end);
        doors(kit, end);
        outline.extend((0..=8).map(|k| {
            let [x, _, z] = at(round(end, DOOR[0][0], 0.0, 22.5 * f64::from(k) - 90.0));
            [x, z]
        }));
    }
    let [u, y] = SECTION[0];
    let foot = [
        [-u, y, -BARREL],
        [u, y, -BARREL],
        [u, y, BARREL],
        [-u, y, BARREL],
    ];
    face(&mut kit.body, &foot.map(|p| (p, 0.0)), FOOT);
    kit.solid(&outline);
}

/// The east side of the barrel (`side` 1) or the west (-1), and the end of
/// the barrel inside the south doors or the north.
fn barrel_side(kit: &mut Kit, side: f64) {
    let wall = |u: f64, y: f64, v: f64| ([side * u, y, side * v], v);
    for w in SECTION.windows(2) {
        let ([u0, y0], [u1, y1]) = (w[0], w[1]);
        let corners = [
            wall(u0, y0, BARREL),
            wall(u0, y0, -BARREL),
            wall(u1, y1, -BARREL),
            wall(u1, y1, BARREL),
        ];
        face(&mut kit.body, &corners, cover(y0));
    }
    let left = SECTION[1..SECTION.len() - 1]
        .iter()
        .rev()
        .map(|&[u, y]| [-u, y]);
    let section = [[-SECTION[0][0], SECTION[0][1]]]
        .into_iter()
        .chain(SECTION)
        .chain(left);
    let end: Vec<_> = section.map(|[u, y]| wall(u, y, BARREL)).collect();
    face(&mut kit.body, &end, CROWN);

    let bay = 2.0 * HINGE / BAYS as f64;
    for k in 0..BAYS {
        let v = bay * (k as f64 + 0.5) - HINGE;
        for [from, to, half] in [
            [3.4, 7.8, 7.5],
            [10.8, 13.4, 6.0],
            [22.7, 25.3, 6.0],
            [44.8, 47.8, 6.5],
        ] {
            let glass = if from > EAVES { SKYLIGHT } else { GLASS };
            let (low, high) = (out(&SECTION, from) + PROUD, out(&SECTION, to) + PROUD);
            let corners = [
                wall(low, from, v + half),
                wall(low, from, v - half),
                wall(high, to, v - half),
                wall(high, to, v + half),
            ];
            face(&mut kit.signature, &corners, glass);
        }
        if k > 0 {
            let seam = |y: f64| at([side * out(&SECTION, y), y, side * (v - bay / 2.0)]);
            kit.body.bar(seam(BASE), seam(EAVES), 0.7, RIB);
        }
    }
}

/// The pair of doors at the south `end` (1) or the north (-1), shut.
fn doors(kit: &mut Kit, end: f64) {
    let turn = 180.0 / STRIPS as f64;
    let edge = |k: usize| turn * k as f64 - 90.0;
    let on = |r: f64, y: f64, angle: f64| (round(end, r, y, angle), angle.to_radians() * 46.0);
    for k in 0..STRIPS {
        let (a, b) = (edge(k), edge(k + 1));
        for w in DOOR.windows(2) {
            let ([r0, y0], [r1, y1]) = (w[0], w[1]);
            let mut corners = vec![on(r0, y0, a), on(r0, y0, b), on(r1, y1, b)];
            if r1 > 0.0 {
                corners.push(on(r1, y1, a));
            }
            face(&mut kit.body, &corners, cover(y0));
        }
        if k == STRIPS / 2 || k + 1 == STRIPS / 2 {
            continue;
        }
        for [from, to] in [[6.8, 9.4], [22.7, 25.3]] {
            // On the flat between two ribs, not on the round.
            let pane = |y: f64, t: f64| {
                let r = out(&DOOR, y) + PROUD;
                let ([u0, _, v0], [u1, _, v1]) = (round(end, r, y, a), round(end, r, y, b));
                ([u0 + (u1 - u0) * t, y, v0 + (v1 - v0) * t], 0.0)
            };
            let corners = [
                pane(from, 0.16),
                pane(from, 0.84),
                pane(to, 0.84),
                pane(to, 0.16),
            ];
            face(&mut kit.signature, &corners, GLASS);
        }
    }
    for k in 0..=STRIPS {
        let rib = |[r, y]: [f64; 2]| at(round(end, r, y, edge(k)));
        kit.body
            .bar(rib([DOOR[1][0], BASE]), rib(DOOR[4]), 0.9, RIB);
        for w in DOOR[4..7].windows(2) {
            kit.body.bar(rib(w[0]), rib(w[1]), 0.5, RIB_CROWN);
        }
    }
    let back = |&[r, y]: &[f64; 2], side: f64| on(r, y, side * 90.0);
    let mut rim = vec![back(&DOOR[0], 1.0)];
    rim.extend(DOOR.iter().map(|p| back(p, -1.0)));
    rim.extend(DOOR[1..DOOR.len() - 1].iter().rev().map(|p| back(p, 1.0)));
    face(&mut kit.body, &rim, CROWN);
    let foot: Vec<_> = (0..=STRIPS)
        .rev()
        .map(|k| on(DOOR[0][0], DOOR[0][1], edge(k)))
        .collect();
    face(&mut kit.body, &foot, FOOT);
}
