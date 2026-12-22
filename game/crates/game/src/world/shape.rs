//! Flat shapes on the ground: bands along polylines and filled polygons.
//! Seen from above (X east, Z south), counter-clockwise outlines have a
//! negative signed area in (x, z).

use super::Geometry;
use bevy::{
    math::{DVec2, DVec3},
    prelude::*,
};
use std::collections::HashMap;

/// Horizontal length of a polyline.
pub fn length(line: &[DVec3]) -> f64 {
    line.windows(2)
        .map(|w| (w[1] - w[0]).with_y(0.0).length())
        .sum()
}

/// The horizontal unit vector to the right of travel from `a` to `b`.
pub fn right_of(a: DVec3, b: DVec3) -> DVec3 {
    let d = (b - a).with_y(0.0).normalize_or_zero();
    DVec3::new(-d.z, 0.0, d.x)
}

/// The point at arc length `s` and the right vector there. Beyond either end
/// the line continues straight.
fn station(line: &[DVec3], s: f64) -> (DVec3, DVec3) {
    let mut s = s;
    let last = line.len() - 2;
    for k in 0..=last {
        let (a, b) = (line[k], line[k + 1]);
        let len = (b - a).with_y(0.0).length();
        if s <= len || k == last {
            let t = if len > 0.0 { s / len } else { 0.0 };
            return (a.lerp(b, t), right_of(a, b));
        }
        s -= len;
    }
    unreachable!("a line has at least one piece")
}

/// Adds a flat band following `line` from arc length `s0` to `s1`, centered
/// `offset` meters to its right, `width` wide and `lift` above it.
#[allow(clippy::too_many_arguments)]
pub fn band(
    geometry: &mut Geometry,
    line: &[DVec3],
    s0: f64,
    s1: f64,
    offset: f64,
    width: f64,
    lift: f64,
    color: Color,
) {
    if line.len() < 2 || s1 <= s0 {
        return;
    }
    let mut stations = vec![station(line, s0)];
    let mut along = 0.0;
    for v in 1..line.len() - 1 {
        along += (line[v] - line[v - 1]).with_y(0.0).length();
        if along > s0 && along < s1 {
            // Mitre the corner so the band keeps its width.
            let (r0, r1) = (
                right_of(line[v - 1], line[v]),
                right_of(line[v], line[v + 1]),
            );
            let mid = (r0 + r1).normalize_or_zero();
            stations.push((line[v], mid / mid.dot(r0).max(0.5)));
        }
    }
    stations.push(station(line, s1));

    let mut previous = None;
    for (p, right) in stations {
        let p = p + DVec3::Y * lift;
        let left = geometry.vertex(
            p + right * (offset - width / 2.0),
            Vec3::Y,
            Vec2::ZERO,
            color,
        );
        let right = geometry.vertex(
            p + right * (offset + width / 2.0),
            Vec3::Y,
            Vec2::ZERO,
            color,
        );
        if let Some((l0, r0)) = previous {
            geometry.quad([l0, r0, right, left]);
        }
        previous = Some((left, right));
    }
}

/// How far a polygon's triangles may stray from the surface they lie on, m,
/// and how often each may be cut in four to come so near.
const OFF: f64 = 0.01;
const CUTS: usize = 3;

/// Adds a polygon given as (x, z) points, facing up, laid on the surface that
/// has height `y` at each point.
pub fn polygon(
    geometry: &mut Geometry,
    outline: &[DVec2],
    y: impl Fn(DVec2) -> f64,
    uv: Vec2,
    color: Color,
) {
    let lay = |p: DVec2| DVec3::new(p.x, y(p), p.y);
    let strays = |on: DVec3| (y(DVec2::new(on.x, on.z)) - on.y).abs() > OFF;
    let mut points: Vec<DVec3> = outline.iter().map(|&p| lay(p)).collect();
    let mut triangles = triangulate(outline);
    for _ in 0..CUTS {
        let near = triangles.iter().all(|t| {
            let [a, b, c] = t.map(|i| points[i]);
            let sides = [(a, b), (b, c), (c, a)];
            !strays((a + b + c) / 3.0)
                && !sides
                    .iter()
                    .any(|(p, q)| [0.25, 0.5, 0.75].iter().any(|&t| strays(p.lerp(*q, t))))
        });
        if near {
            break;
        }
        // All are cut alike, so no gap opens between two of them.
        let mut middles = HashMap::new();
        triangles = triangles
            .iter()
            .flat_map(|&[a, b, c]| {
                let [d, e, f] = [(a, b), (b, c), (c, a)].map(|(a, b)| {
                    *middles.entry((a.min(b), a.max(b))).or_insert_with(|| {
                        let m = (points[a] + points[b]) / 2.0;
                        points.push(lay(DVec2::new(m.x, m.z)));
                        points.len() - 1
                    })
                });
                [[a, d, f], [d, b, e], [f, e, c], [d, e, f]]
            })
            .collect();
    }
    let first = geometry.vertex_count();
    for p in points {
        geometry.vertex(p, Vec3::Y, uv, color);
    }
    for [a, b, c] in triangles {
        geometry.triangle(first + a as u32, first + b as u32, first + c as u32);
    }
}

/// Splits a simple polygon of (x, z) points into triangles, by ear clipping.
/// Each triangle runs counter-clockwise seen from above.
pub fn triangulate(points: &[DVec2]) -> Vec<[usize; 3]> {
    let n = points.len();
    if n < 3 {
        return Vec::new();
    }
    let turn =
        |a: usize, b: usize, c: usize| (points[b] - points[a]).perp_dot(points[c] - points[a]);
    let area: f64 = (0..n)
        .map(|i| points[i].perp_dot(points[(i + 1) % n]))
        .sum();
    let mut left: Vec<usize> = if area < 0.0 {
        (0..n).collect()
    } else {
        (0..n).rev().collect()
    };
    let mut triangles = Vec::with_capacity(n - 2);
    while left.len() > 3 {
        let m = left.len();
        let corner = |k: usize| (left[(k + m - 1) % m], left[k], left[(k + 1) % m]);
        let ear = (0..m).find(|&k| {
            let (a, b, c) = corner(k);
            turn(a, b, c) < 0.0
                && !left.iter().any(|&p| {
                    p != a
                        && p != b
                        && p != c
                        && turn(a, b, p) < 0.0
                        && turn(b, c, p) < 0.0
                        && turn(c, a, p) < 0.0
                })
        });
        // A self-touching outline has no ear left: keep what was found.
        let Some(k) = ear else { return triangles };
        let (a, b, c) = corner(k);
        triangles.push([a, b, c]);
        left.remove(k);
    }
    triangles.push([left[0], left[1], left[2]]);
    triangles
}

/// The convex hull of (x, z) points.
pub fn hull(mut points: Vec<DVec2>) -> Vec<DVec2> {
    points.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    points.dedup();
    if points.len() < 3 {
        return points;
    }
    let mut chain: Vec<DVec2> = Vec::new();
    for pass in [points.clone(), points.into_iter().rev().collect()] {
        let start = chain.len();
        for p in pass {
            while chain.len() >= start + 2 {
                let (a, b) = (chain[chain.len() - 2], chain[chain.len() - 1]);
                if (b - a).perp_dot(p - a) > 0.0 {
                    break;
                }
                chain.pop();
            }
            chain.push(p);
        }
        chain.pop();
    }
    chain
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area(a: DVec2, b: DVec2, c: DVec2) -> f64 {
        (b - a).perp_dot(c - a) / 2.0
    }

    #[test]
    fn triangulates_an_l_shape() {
        let l = [
            (0.0, 0.0),
            (2.0, 0.0),
            (2.0, 1.0),
            (1.0, 1.0),
            (1.0, 2.0),
            (0.0, 2.0),
        ];
        let points: Vec<DVec2> = l.iter().map(|&(x, z)| DVec2::new(x, z)).collect();
        let triangles = triangulate(&points);
        assert_eq!(triangles.len(), 4);
        let areas: Vec<f64> = triangles
            .iter()
            .map(|&[a, b, c]| area(points[a], points[b], points[c]))
            .collect();
        assert!(areas.iter().all(|&a| a < 0.0), "all face up: {areas:?}");
        assert!((areas.iter().sum::<f64>() + 3.0).abs() < 1e-9);
    }

    #[test]
    fn hull_drops_inner_points() {
        let points = vec![
            DVec2::new(0.0, 0.0),
            DVec2::new(1.0, 1.0),
            DVec2::new(2.0, 0.0),
            DVec2::new(2.0, 2.0),
            DVec2::new(0.0, 2.0),
        ];
        assert_eq!(hull(points).len(), 4);
    }
}
