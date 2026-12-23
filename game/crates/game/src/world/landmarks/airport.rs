//! What the airport's buildings share: the way they all run, with the
//! runways, and curved metal sheets.

use super::kit::{dir, Finish, Shapes};
use crate::world::facade::{tag, Pattern, Surface};
use bevy::{
    math::{DVec2, DVec3, Vec2},
    prelude::Color,
};

pub const WHITE: Finish = Finish::Paint(0xF0F1F0, 0.5, 0.0);
pub const CONCRETE: Finish = Finish::Paint(0xB4B1A9, 0.9, 0.0);
pub const DARK: Finish = Finish::Paint(0x3A3E42, 0.8, 0.0);

/// The way the terminals run, south-east, as the runways do.
pub const AXIS: f64 = 139.0;

/// The point `u` m south-east along the terminals and `v` m north-east,
/// toward the road and Highway 87, of a landmark's point.
pub fn at(u: f64, v: f64) -> [f64; 2] {
    (dir(AXIS) * u + dir(AXIS - 90.0) * v).to_array()
}

/// An outline given along and across the terminals, as [`at`] takes them.
pub fn plan(outline: &[[f64; 2]]) -> Vec<[f64; 2]> {
    outline.iter().map(|&[u, v]| at(u, v)).collect()
}

/// A rectangle from `u[0]` to `u[1]` along and `v[0]` to `v[1]` across.
pub fn block(u: [f64; 2], v: [f64; 2]) -> Vec<[f64; 2]> {
    plan(&[[u[0], v[0]], [u[1], v[0]], [u[1], v[1]], [u[0], v[1]]])
}

pub fn paint(rgb: u32, rough: f32, metal: f32, pattern: Pattern) -> Color {
    let surface = Surface::Paint {
        rgb,
        rough,
        metal,
        pattern,
    };
    tag(0, 0, surface)
}

fn length(path: &[[f64; 2]]) -> f64 {
    path.windows(2)
        .map(|w| DVec2::from(w[0]).distance(w[1].into()))
        .sum()
}

/// The point a `share`, 0 to 1, of its length along a path.
pub fn part_way(path: &[[f64; 2]], share: f64) -> [f64; 2] {
    let mut left = share * length(path);
    for w in path.windows(2) {
        let (a, b) = (DVec2::from(w[0]), DVec2::from(w[1]));
        let run = a.distance(b);
        if left <= run {
            return a.lerp(b, left / run).to_array();
        }
        left -= run;
    }
    path[path.len() - 1]
}

/// A closed curved sheet `thick` m thick whose outside follows `section`,
/// [out, up] m from its foot, in `pieces` = [along, up] pieces. `corner(s,
/// r)`, for `s` from 0 to 1 along it and `r` from 0 to 1 up it, gives the
/// meters along it and the share of the section the sheet has come to
/// there, so its edges can sweep; `place` takes meters along, out and up to
/// the landmark's. Its outside is on the left of the way along.
pub fn sheet(
    shapes: &mut Shapes,
    section: &[[f64; 2]],
    [long, high]: [usize; 2],
    thick: f64,
    corner: impl Fn(f64, f64) -> [f64; 2],
    place: impl Fn([f64; 3]) -> [f64; 3],
    [outer, inner]: [Color; 2],
) {
    let length = length(section);
    let (rows, columns) = (high + 1, long + 1);
    let id = |i: usize, j: usize| i * columns + j;
    let (mut outside, mut uvs) = (Vec::new(), Vec::new());
    for i in 0..rows {
        for j in 0..columns {
            let [u, share] = corner(j as f64 / long as f64, i as f64 / high as f64);
            let [out, y] = part_way(section, share);
            outside.push(shapes.world(place([u, out, y])));
            // As the shader's panels want it: 3 m bays along, meters up.
            uvs.push(Vec2::new((u / 3.0) as f32, (share * length) as f32));
        }
    }
    let normals: Vec<DVec3> = (0..rows * columns)
        .map(|k| {
            let (i, j) = (k / columns, k % columns);
            let rise = outside[id((i + 1).min(high), j)] - outside[id(i.saturating_sub(1), j)];
            let run = outside[id(i, (j + 1).min(long))] - outside[id(i, j.saturating_sub(1))];
            rise.cross(run).normalize()
        })
        .collect();
    let inside: Vec<DVec3> = outside
        .iter()
        .zip(&normals)
        .map(|(&p, &n)| p - n * thick)
        .collect();
    let g = &mut shapes.geometry;
    for (points, out, color) in [(&outside, 1.0, outer), (&inside, -1.0, inner)] {
        let first = g.vertex_count();
        for k in 0..rows * columns {
            g.vertex(points[k], (normals[k] * out).as_vec3(), uvs[k], color);
        }
        for i in 0..high {
            for j in 0..long {
                let [a, b, c, d] = [id(i, j), id(i, j + 1), id(i + 1, j + 1), id(i + 1, j)]
                    .map(|k| first + k as u32);
                g.quad(if out > 0.0 {
                    [a, d, c, b]
                } else {
                    [a, b, c, d]
                });
            }
        }
    }
    // The edge between them, round the way the outside's triangles run.
    let edge: Vec<usize> = (0..high)
        .map(|i| id(i, 0))
        .chain((0..long).map(|j| id(high, j)))
        .chain((1..=high).rev().map(|i| id(i, long)))
        .chain((1..=long).rev().map(|j| id(0, j)))
        .collect();
    for (k, &p) in edge.iter().enumerate() {
        let q = edge[(k + 1) % edge.len()];
        let quad = [outside[q], outside[p], inside[p], inside[q]];
        let normal = (quad[1] - quad[0]).cross(quad[2] - quad[0]);
        let normal = normal.normalize().as_vec3();
        let corners = quad.map(|p| g.vertex(p, normal, Vec2::ZERO, inner));
        g.quad(corners);
    }
}
