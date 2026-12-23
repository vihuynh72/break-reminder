//! Road surfaces with raised walks. Each segment is a cross-section swept
//! along its centerline: asphalt, a concrete gutter, the curb and the walk.
//! Each intersection is a patch of asphalt with the walk carried round its
//! corners. Where the walks and curbs run is `pitstop_map::street`'s rule,
//! which the car's ground follows too. The vertices tell the ground shader
//! what each surface is and where in its street it lies (see `ground.rs`);
//! the shader draws the wear on them.

use super::ground::{self, Surface};
use super::shape::{length, polygon, right_of, triangulate};
use super::Geometry;
use crate::ground::{DeckEdge, BARRIER};
use bevy::{
    math::{DVec2, DVec3},
    prelude::*,
};
use pitstop_map::graph::{Control, LaneKind, NodeId, RoadClass, RoadGraph, SegId};
use pitstop_map::ground::{hull, Patch};
pub use pitstop_map::street::LIFT;
use pitstop_map::street::{self, stations, Walks, DECK, WALK};

const GUTTER: f64 = 0.45;
/// How far below the road the outer edge of a walk reaches, so no gap shows
/// where the ground falls away.
const FOOTING: f64 = 1.0;
/// The distance to a lane's middle that stands for no lane at all.
const NO_LANE: f32 = 99.0;
/// How thick a bridge parapet is, m.
const PARAPET: f64 = 0.3;
/// Meters between a bridge's piers at most, and a pier's side.
const PIER_EVERY: f64 = 24.0;
const PIER: f64 = 1.4;

/// Adds the streets that start in a tile and its intersections to
/// `geometry`, and the decks of its bridges to `decks`.
pub fn build(
    geometry: &mut Geometry,
    decks: &mut Geometry,
    graph: &RoadGraph,
    segments: &[SegId],
    nodes: &[NodeId],
) {
    let rule = graph.walks();
    for &id in segments {
        road(geometry, graph, id, &rule);
        let segment = &graph.segments[id as usize];
        if let (true, Some(stations)) = (
            segment.bridge || freeway(segment.class),
            stations(&segment.centerline),
        ) {
            deck(
                decks,
                &stations,
                f64::from(segment.width) / 2.0,
                age(u64::from(id)),
            );
        }
    }
    for &id in nodes {
        patch(geometry, decks, graph, id);
    }
    walks(geometry, graph, segments, nodes);
}

pub(super) fn freeway(class: RoadClass) -> bool {
    matches!(class, RoadClass::Motorway | RoadClass::Ramp)
}

fn asphalt(freeway: bool) -> Surface {
    if freeway {
        Surface::Freeway
    } else {
        Surface::Asphalt
    }
}

/// The pavement of an intersection or joint, at the height a car drives on,
/// and the slab below it where it is part of a bridge or freeway, as [`deck`]
/// has it.
fn patch(geometry: &mut Geometry, decks: &mut Geometry, graph: &RoadGraph, id: NodeId) {
    let patch = Patch::new(graph, id);
    let outline = outline(graph, id);
    let arms = &graph.nodes[id as usize].segments;
    let joint = arms
        .iter()
        .all(|&s| freeway(graph.segments[s as usize].class));
    // A joint is as worn as a road that runs on through it.
    let age = age(match arms.first() {
        Some(&s) if joint => u64::from(s),
        _ => u64::from(id) ^ 0x5eed,
    });
    polygon(
        geometry,
        &outline,
        |p| patch.height(p) + LIFT,
        Vec2::new(NO_LANE, 0.0),
        ground::road(asphalt(joint), 0, age, 0.0, 0.0),
    );
    if !patch.elevated && !joint {
        return;
    }
    let color = ground::road(Surface::Deck, 0, age, 0.0, 0.0);
    let at = |p: DVec2, up: f64| DVec3::new(p.x, patch.height(p) + up, p.y);
    let first = decks.vertex_count();
    for &p in &outline {
        decks.vertex(at(p, -DECK), Vec3::NEG_Y, Vec2::ZERO, color);
    }
    for t in triangulate(&outline) {
        let [a, b, c] = t.map(|k| first + k as u32);
        decks.triangle(a, c, b);
    }
    let next = |k: usize| outline[(k + 1) % outline.len()];
    let area: f64 = (0..outline.len())
        .map(|k| outline[k].perp_dot(next(k)))
        .sum();
    // Whether one of its roads runs on over `p`: the pavement has no side
    // there, which would show as a line across the road.
    let runs_on = |p: DVec2| {
        arms.iter().any(|&s| {
            let segment = &graph.segments[s as usize];
            segment.centerline.windows(2).any(|w| {
                let [a, b] = [w[0], w[1]].map(|p| DVec2::new(p.x, p.z));
                let t = (p - a).dot(b - a) / a.distance_squared(b);
                let off = p.distance(a.lerp(b, t));
                (0.0..=1.0).contains(&t) && off < f64::from(segment.width) / 2.0
            })
        })
    };
    for (k, &a) in outline.iter().enumerate() {
        let b = next(k);
        let out = (b - a).perp() * -area.signum();
        // In four pieces, to keep to the pavement's edge where it curves.
        for q in 0..4 {
            let [a, b] = [q, q + 1].map(|q| a.lerp(b, f64::from(q) / 4.0));
            if runs_on((a + b) / 2.0 + out.normalize_or_zero() * 0.1) {
                continue;
            }
            let corners = [at(a, LIFT), at(b, LIFT), at(b, -DECK), at(a, -DECK)];
            let along = [0.0, a.distance(b) as f32, a.distance(b) as f32, 0.0];
            face(
                decks,
                [0, 1, 2, 3].map(|i| (corners[i], Vec2::new(0.0, along[i]), color)),
                DVec3::new(out.x, 0.0, out.y),
            );
        }
    }
}

/// How worn a surface is, from 0 for new to 1, fixed for `seed`.
fn age(seed: u64) -> f64 {
    0.1 + 0.9 * hash(seed)
}

/// One segment: the asphalt across, and a gutter each side before a walk.
fn road(geometry: &mut Geometry, graph: &RoadGraph, id: SegId, walks: &Walks) {
    let segment = &graph.segments[id as usize];
    let line = &segment.centerline;
    let Some(stations) = stations(line) else {
        return;
    };
    let edge = f64::from(segment.width) / 2.0;
    let walk = walks.of(segment);
    let gutter = if walk.is_some() { GUTTER } else { 0.0 };

    // The middle of each drive lane, right of the street's middle.
    let middle = at(line, length(line) / 2.0);
    let mut lanes: Vec<f64> = segment
        .lanes_fwd
        .iter()
        .chain(&segment.lanes_back)
        .map(|&l| &graph.lanes[l as usize])
        .filter(|l| l.kind == LaneKind::Drive)
        .map(|l| (at(&l.path, length(&l.path) / 2.0).0 - middle.0).dot(middle.1))
        .collect();
    lanes.sort_by(f64::total_cmp);
    // Across the asphalt: its edges, and each lane's middle and the line
    // halfway to the next, where the distance to the nearest middle turns.
    let inner = edge - gutter;
    let mut across = vec![-inner, inner];
    across.extend(&lanes);
    across.extend(lanes.windows(2).map(|w| (w[0] + w[1]) / 2.0));
    across.retain(|x| x.abs() <= inner);
    across.sort_by(f64::total_cmp);
    across.dedup_by(|a, b| (*a - *b).abs() < 0.05);
    let nearest = |x: f64| {
        lanes
            .iter()
            .map(|c| (x - c).abs() as f32)
            .fold(NO_LANE, f32::min)
    };
    let controlled = |n: NodeId| graph.nodes[n as usize].control != Control::None;
    let stops = u32::from(controlled(segment.from)) | u32::from(controlled(segment.to)) << 1;
    let (age, len) = (age(u64::from(id)), length(line));
    let surface = asphalt(freeway(segment.class));
    strip(geometry, &stations, &across, |x, s| {
        (
            Vec2::new(nearest(x), s as f32),
            ground::road(surface, stops, age, len, x),
        )
    });

    if walk.is_none() {
        return;
    }
    for side in [-1.0, 1.0] {
        let gutter = [edge - GUTTER, edge].map(|x| side * x);
        let gutter = if side < 0.0 {
            [gutter[1], gutter[0]]
        } else {
            gutter
        };
        strip(geometry, &stations, &gutter, |x, s| {
            (
                Vec2::new((x.abs() - (edge - GUTTER)) as f32, s as f32),
                ground::road(Surface::Gutter, stops, age, len, x),
            )
        });
    }
}

/// The slab below a road: its two sides, which close the step to lower ground
/// beside it, and its underside, so a road over a street, or over the bank of a
/// lower road, is not a strip seen only from above.
fn deck(geometry: &mut Geometry, stations: &[(DVec3, DVec3)], edge: f64, age: f64) {
    let color = ground::road(Surface::Deck, 0, age, 0.0, 0.0);
    let mut along = 0.0;
    for w in stations.windows(2) {
        let ((p, r), (q, s)) = (w[0], w[1]);
        let next = along + (q - p).with_y(0.0).length();
        let at = |o: DVec3, right: DVec3, x: f64, y: f64| o + right * x + DVec3::Y * y;
        // Each face from x0, y0 to x1, y1 across, with the way it faces.
        let mut slab = |x0: f64, y0: f64, x1: f64, y1: f64, toward: DVec3| {
            let corners = [
                (at(p, r, x0, y0), along),
                (at(q, s, x0, y0), next),
                (at(q, s, x1, y1), next),
                (at(p, r, x1, y1), along),
            ];
            face(
                geometry,
                corners.map(|(c, a)| (c, Vec2::new(0.0, a as f32), color)),
                toward,
            );
        };
        for side in [-1.0, 1.0] {
            slab(side * edge, LIFT, side * edge, -DECK, r * side);
        }
        slab(-edge, -DECK, edge, -DECK, -DVec3::Y);
        along = next;
    }
}

/// A concrete parapet along each open deck edge (`ground::deck_edges`), as
/// high as the barrier the car meets there, its outer face on the edge and
/// its body on the deck.
pub fn parapets(geometry: &mut Geometry, edges: &[DeckEdge]) {
    let color = ground::road(Surface::Deck, 0, 0.5, 0.0, 0.0);
    for edge in edges {
        let inward = edge.inward;
        let up = DVec3::Y * BARRIER;
        let (a, b) = (edge.a, edge.b);
        let (c, d) = (a + inward * PARAPET, b + inward * PARAPET);
        let length = (b - a).with_y(0.0).length() as f32;
        for (quad, toward) in [
            ([a, b, b + up, a + up], -inward),
            ([c, d, d + up, c + up], inward),
            ([a + up, b + up, d + up, c + up], DVec3::Y),
        ] {
            let along = [0.0, length, length, 0.0];
            face(
                geometry,
                [0, 1, 2, 3].map(|k| (quad[k], Vec2::new(0.0, along[k]), color)),
                toward,
            );
        }
    }
}

/// Piers under the bridges among `segments`, every `PIER_EVERY` meters
/// where the deck stands well clear of the `ground` (its height at x, z)
/// and no road runs below: one under a narrow deck, a pair under a wide
/// one, reaching a meter into the ground.
pub fn piers(
    geometry: &mut Geometry,
    graph: &RoadGraph,
    segments: &[SegId],
    ground: impl Fn(f64, f64) -> f64,
) {
    for &id in segments {
        let segment = &graph.segments[id as usize];
        let line = &segment.centerline;
        let (len, half) = (length(line), f64::from(segment.width) / 2.0);
        if !segment.bridge || len < PIER_EVERY {
            continue;
        }
        let n = (len / PIER_EVERY).floor();
        let color = ground::road(Surface::Deck, 0, age(u64::from(id)), 0.0, 0.0);
        for k in 0..n as usize {
            let (p, right) = at(line, (k as f64 + 0.5) * len / n);
            let across: &[f64] = if half < 5.0 {
                &[0.0]
            } else {
                &[-(half - 2.5), half - 2.5]
            };
            for &x in across {
                let c = p + right * x;
                let floor = ground(c.x, c.z);
                if c.y - DECK - floor < 2.0 || under_road(graph, c) {
                    continue;
                }
                let ahead = DVec3::new(right.z, 0.0, -right.x);
                let corner = |a: f64, b: f64| c + ahead * a * PIER / 2.0 + right * b * PIER / 2.0;
                let sides = [
                    (1.0, -1.0, 1.0, 1.0),
                    (1.0, 1.0, -1.0, 1.0),
                    (-1.0, 1.0, -1.0, -1.0),
                    (-1.0, -1.0, 1.0, -1.0),
                ];
                for (a0, b0, a1, b1) in sides {
                    let (u, v) = (corner(a0, b0), corner(a1, b1));
                    let out = ((u + v) / 2.0 - c).with_y(0.0);
                    let quad = [
                        (u.with_y(c.y - DECK), 0.0),
                        (v.with_y(c.y - DECK), PIER),
                        (v.with_y(floor - 1.0), PIER),
                        (u.with_y(floor - 1.0), 0.0),
                    ];
                    face(
                        geometry,
                        quad.map(|(q, s)| (q, Vec2::new(0.0, s as f32), color)),
                        out,
                    );
                }
            }
        }
    }
}

/// Whether a road at ground level or an intersection lies under `p`.
fn under_road(graph: &RoadGraph, p: DVec3) -> bool {
    let flat = |q: DVec3| DVec2::new(q.x, q.z);
    let lower = |y: f64| y < p.y - 2.0;
    let (lo, hi) = (flat(p) - 15.0, flat(p) + 15.0);
    let mut nodes = graph
        .nodes_near(lo, hi)
        .into_iter()
        .map(|n| &graph.nodes[n as usize]);
    let segments = graph
        .segments_near(lo, hi)
        .into_iter()
        .map(|s| &graph.segments[s as usize]);
    nodes.any(|n| lower(n.pos.y) && flat(n.pos).distance(flat(p)) < 15.0)
        || segments.filter(|s| !s.bridge).any(|s| {
            let clear = f64::from(s.width) / 2.0 + 1.5;
            s.centerline.windows(2).any(|w| {
                let (a, d) = (flat(w[0]), flat(w[1]) - flat(w[0]));
                let t = ((flat(p) - a).dot(d) / d.length_squared().max(1e-9)).clamp(0.0, 1.0);
                lower(w[0].y) && (a + d * t).distance(flat(p)) < clear
            })
        })
}

/// The walks, each piece between two cross-sections: the curb's face, a
/// planting strip, the paving and the walk's back falling to its footing,
/// closed at each end where it was cut; and pavement where a curb was set
/// back from the road's edge. Each vertex knows how far out from the curb
/// and along the walk it is; curb faces know the road's height beside them.
fn walks(geometry: &mut Geometry, graph: &RoadGraph, segments: &[SegId], nodes: &[NodeId]) {
    for walk in street::walks(graph, segments, nodes) {
        let n = walk.stations.len();
        let at = |k: usize, x: f64, y: f64| {
            let (p, r) = walk.stations[k];
            p + r * walk.side * x + DVec3::Y * y
        };
        let out = |k: usize| walk.stations[k].1 * walk.side;
        let first = walk.stations[0].0;
        let age =
            age((first.x * 8.0) as i64 as u64 ^ ((first.z * 8.0) as i64 as u64).rotate_left(32));
        // Round an intersection's corner rather than along a street.
        let corner = u32::from(walk.edge == 0.0);
        let mut along = vec![0.0];
        for w in walk.stations.windows(2) {
            along.push(along[along.len() - 1] + (w[1].0 - w[0].0).with_y(0.0).length());
        }
        let data = |surface: Surface, j: usize, x: f64, curb: f64| {
            let road = walk.stations[j].0.y + LIFT;
            (
                Vec2::new((x - curb) as f32, along[j] as f32),
                ground::road(surface, corner, age, 0.0, road),
            )
        };
        for k in 0..n - 1 {
            let (a, b) = (walk.across[k], walk.across[k + 1]);
            let kept = walk.kept(k);
            let curb = |c: [f64; 3]| if kept { c[0] } else { c[2] };
            if curb(a).max(curb(b)) > walk.edge + 1e-6 {
                let pavement = [
                    (k, walk.edge),
                    (k + 1, walk.edge),
                    (k + 1, curb(b)),
                    (k, curb(a)),
                ];
                let color = ground::road(Surface::Asphalt, 0, age, 0.0, 0.0);
                face(
                    geometry,
                    pavement.map(|(j, x)| (at(j, x, LIFT), Vec2::new(NO_LANE, 0.0), color)),
                    DVec3::Y,
                );
            }
            if !kept {
                continue;
            }
            let rows = [
                (0, LIFT, 0, WALK, -out(k), Surface::Curb),
                (0, WALK, 1, WALK, DVec3::Y, Surface::Strip),
                (1, WALK, 2, WALK, DVec3::Y, Surface::Walk),
                (2, WALK, 2, -FOOTING, out(k), Surface::Curb),
            ];
            for (x0, y0, x1, y1, toward, surface) in rows {
                if x0 != x1 && a[x1] - a[x0] + b[x1] - b[x0] < 1e-6 {
                    continue;
                }
                let corners = [
                    (k, a, x0, y0),
                    (k + 1, b, x0, y0),
                    (k + 1, b, x1, y1),
                    (k, a, x1, y1),
                ];
                face(
                    geometry,
                    corners.map(|(j, c, x, y)| {
                        let (uv, color) = data(surface, j, c[x], c[0]);
                        (at(j, c[x], y), uv, color)
                    }),
                    toward,
                );
            }
            // Closed where the walk was cut, before and after.
            let ahead = walk.stations[k + 1].0 - walk.stations[k].0;
            for (j, c, open, toward) in [
                (k, a, k > 0 && !walk.kept(k.max(1) - 1), -ahead),
                (k + 1, b, k + 2 < n && !walk.kept(k + 1), ahead),
            ] {
                if open {
                    let corners = [(c[0], LIFT), (c[2], LIFT), (c[2], WALK), (c[0], WALK)];
                    face(
                        geometry,
                        corners.map(|(x, y)| {
                            let (_, color) = data(Surface::Curb, j, x, c[0]);
                            // Along the cut, so its texture runs across it.
                            (at(j, x, y), Vec2::new(0.0, (x - c[0]) as f32), color)
                        }),
                        toward,
                    );
                }
            }
        }
    }
}

/// A flat-shaded four-sided face through the corners, each with its uv and
/// color, turned to show its lit side toward `toward`.
pub fn face(geometry: &mut Geometry, corners: [(DVec3, Vec2, Color); 4], toward: DVec3) {
    let [a, b, c, d] = corners.map(|(p, _, _)| p);
    let mut normal = (b - a).cross(c - a) + (c - a).cross(d - a);
    if normal.length_squared() < 1e-18 {
        return;
    }
    let flip = normal.dot(toward) < 0.0;
    if flip {
        normal = -normal;
    }
    let normal = normal.normalize().as_vec3();
    let first = geometry.vertex_count();
    for (p, uv, color) in corners {
        geometry.vertex(p, normal, uv, color);
    }
    let order = if flip { [3, 2, 1, 0] } else { [0, 1, 2, 3] };
    let [a, b, c, d] = order.map(|i| first + i);
    // Split a quad bent in at a corner across its other diagonal.
    let [p, q, r, s] = order.map(|i| corners[i as usize].0);
    if (q - p).cross(r - p).dot((r - p).cross(s - p)) < 0.0 {
        geometry.triangle(a, b, d);
        geometry.triangle(b, c, d);
    } else {
        geometry.quad([a, b, c, d]);
    }
}

/// The intersection area: the node's own outline, or else the hull of the
/// segment ends that meet there.
pub fn outline(graph: &RoadGraph, id: NodeId) -> Vec<DVec2> {
    let node = &graph.nodes[id as usize];
    if !node.outline.is_empty() {
        return node.outline.clone();
    }
    let mut points = Vec::new();
    let mut half = 0.0f64;
    for &s in &node.segments {
        let segment = &graph.segments[s as usize];
        let line = &segment.centerline;
        let (end, inner) = if segment.to == id {
            (line[line.len() - 1], line[line.len() - 2])
        } else {
            (line[0], line[1])
        };
        let side = right_of(inner, end) * f64::from(segment.width / 2.0);
        points.extend([end + side, end - side].map(|p| DVec2::new(p.x, p.z)));
        half = half.max(f64::from(segment.width / 2.0));
    }
    // The square where the roads cross fills the outer corner of a bend.
    let center = DVec2::new(node.pos.x, node.pos.z);
    points.extend(
        [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
            .map(|(x, z)| center + DVec2::new(x, z) * half),
    );
    hull(points)
}

/// A flat strip on the pavement through the offsets `across`, left to
/// right, each vertex given its uv and color by its offset and how far
/// along the stations it is, station by station.
pub fn strip(
    geometry: &mut Geometry,
    stations: &[(DVec3, DVec3)],
    across: &[f64],
    mut data: impl FnMut(f64, f64) -> (Vec2, Color),
) {
    if across.len() < 2 {
        return;
    }
    let first = geometry.vertex_count();
    let m = across.len() as u32;
    let mut along = 0.0;
    let mut last = stations[0].0;
    for &(p, right) in stations {
        along += (p - last).with_y(0.0).length();
        last = p;
        for &x in across {
            let (uv, color) = data(x, along);
            geometry.vertex(p + right * x + DVec3::Y * LIFT, Vec3::Y, uv, color);
        }
    }
    for k in 0..stations.len() as u32 - 1 {
        for i in 0..m - 1 {
            let at = |k: u32, i: u32| first + k * m + i;
            geometry.quad([at(k, i), at(k, i + 1), at(k + 1, i + 1), at(k + 1, i)]);
        }
    }
}

/// The point at arc length `s` along `line` and the right vector there.
fn at(line: &[DVec3], s: f64) -> (DVec3, DVec3) {
    let mut left = s;
    for w in line.windows(2) {
        let len = (w[1] - w[0]).with_y(0.0).length();
        if left <= len && len > 0.0 {
            return (w[0].lerp(w[1], left / len), right_of(w[0], w[1]));
        }
        left -= len;
    }
    let n = line.len();
    (line[n - 1], right_of(line[n - 2], line[n - 1]))
}

/// A number in [0, 1) that looks random but is fixed for `seed`.
pub fn hash(seed: u64) -> f64 {
    let mut x = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15);
    x ^= x >> 31;
    x = x.wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x ^= x >> 29;
    (x >> 11) as f64 / (1u64 << 53) as f64
}

#[cfg(test)]
mod tests {
    use super::*;
    use pitstop_core::ground::Ground;
    use pitstop_map::{
        fixtures::shaped_city,
        ground::{inside, MapGround},
    };
    use std::collections::HashMap;

    /// The test city with outlines shaped as the bake shapes them.
    fn city() -> (RoadGraph, Geometry) {
        let graph = shaped_city(2);
        let segments: Vec<SegId> = (0..graph.segments.len() as SegId).collect();
        let nodes: Vec<NodeId> = (0..graph.nodes.len() as NodeId).collect();
        let (mut g, mut decks) = (Geometry::new(DVec3::ZERO), Geometry::new(DVec3::ZERO));
        build(&mut g, &mut decks, &graph, &segments, &nodes);
        (graph, g)
    }

    fn lit_side_out(g: &Geometry) {
        for t in g.indices.chunks(3) {
            let [a, b, c] = [0, 1, 2].map(|k| Vec3::from(g.positions[t[k] as usize]));
            let face = (b - a).cross(c - a);
            if face.length() > 1e-6 {
                let normal = Vec3::from(g.normals[t[0] as usize]);
                assert!(
                    face.dot(normal) > 0.0,
                    "a face at {a} {b} {c} turns from its light {normal}"
                );
            }
        }
    }

    #[test]
    fn every_face_shows_its_lit_side() {
        lit_side_out(&city().1);
    }

    #[test]
    fn a_freeway_on_the_ground_has_an_underside() {
        let mut graph = crate::world::freeway::rail::tests::bridges(12.0);
        graph.segments.iter_mut().for_each(|s| s.bridge = false);
        let underside = |segments: &[SegId], nodes: &[NodeId]| {
            let (mut g, mut decks) = (Geometry::new(DVec3::ZERO), Geometry::new(DVec3::ZERO));
            build(&mut g, &mut decks, &graph, segments, nodes);
            lit_side_out(&decks);
            decks.normals.iter().any(|n| n[1] < -0.99)
        };
        assert!(underside(&[0], &[]) && underside(&[], &[0]));
    }

    #[test]
    fn a_joint_has_no_side_across_the_roads_that_run_on() {
        let graph = crate::world::freeway::rail::tests::bridges(12.0);
        let (mut g, mut decks) = (Geometry::new(DVec3::ZERO), Geometry::new(DVec3::ZERO));
        patch(&mut g, &mut decks, &graph, 0);
        let facing = |way: Vec3| {
            let normals = decks.normals.iter();
            normals.filter(|&&n| Vec3::from(n).dot(way) > 0.9).count()
        };
        assert_eq!(facing(Vec3::Z) + facing(Vec3::NEG_Z), 0);
        assert!(facing(Vec3::X) > 0 && facing(Vec3::NEG_X) > 0);
    }

    #[test]
    fn bridges_hang_a_deck_under_their_road() {
        let mut graph = shaped_city(2);
        graph.segments[0].bridge = true;
        let (mut g, mut decks) = (Geometry::new(DVec3::ZERO), Geometry::new(DVec3::ZERO));
        build(&mut g, &mut decks, &graph, &[0], &[]);
        lit_side_out(&decks);
        let line = &graph.segments[0].centerline;
        let (lo, hi) = line
            .iter()
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| {
                (lo.min(p.y), hi.max(p.y))
            });
        assert!(decks.normals.iter().any(|n| n[1] < -0.99), "no underside");
        let top = decks
            .positions
            .iter()
            .map(|p| f64::from(p[1]))
            .fold(f64::MIN, f64::max);
        assert!((top - hi - LIFT).abs() < 1e-3, "the deck reaches {top}");
        // Its parapets stand on its edges as high as the barrier, on the deck.
        let tile = pitstop_map::tile::tile_of(line[0].x, line[0].z);
        let edges = crate::ground::deck_edges(&graph, tile);
        assert!(!edges.is_empty());
        let mut walls = Geometry::new(DVec3::ZERO);
        parapets(&mut walls, &edges);
        lit_side_out(&walls);
        let half = f64::from(graph.segments[0].width) / 2.0;
        let from_middle = |q: DVec2| {
            line.windows(2)
                .map(|w| {
                    let (a, d) = (
                        DVec2::new(w[0].x, w[0].z),
                        DVec2::new(w[1].x - w[0].x, w[1].z - w[0].z),
                    );
                    let t = ((q - a).dot(d) / d.length_squared()).clamp(0.0, 1.0);
                    q.distance(a + d * t)
                })
                .fold(f64::INFINITY, f64::min)
        };
        for p in &walls.positions {
            let y = f64::from(p[1]);
            assert!(y > hi && y < hi + LIFT + BARRIER + 1e-3, "a parapet at {y}");
            let off = from_middle(DVec2::new(f64::from(p[0]), f64::from(p[2])));
            assert!(
                off > half - PARAPET - 1e-3 && off < half + 1e-3,
                "a parapet {off} out"
            );
        }
        // Piers reach the ground far below, but not where the deck is low.
        let mut under = Geometry::new(DVec3::ZERO);
        piers(&mut under, &graph, &[0], |_, _| lo - 20.0);
        assert!(under.positions.iter().any(|p| f64::from(p[1]) < lo - 20.0));
        let mut none = Geometry::new(DVec3::ZERO);
        piers(&mut none, &graph, &[0], |_, _| lo - 2.0);
        assert!(none.positions.is_empty());
        for p in &decks.positions {
            let y = f64::from(p[1]);
            assert!(
                y >= lo - DECK - 1e-3 && y <= hi + LIFT + 1e-3,
                "a deck at {y}"
            );
        }
    }

    /// Adds level land at 0 m to `ground`, all round the test city.
    fn land(ground: &mut MapGround) {
        for (tx, tz) in [(-1, -1), (0, -1), (-1, 0), (0, 0)] {
            ground.add_tile(&pitstop_map::tile::Tile {
                tx,
                tz,
                terrain: pitstop_map::tile::HeightGrid {
                    n: 2,
                    cell: 512.0,
                    heights: vec![0.0; 4],
                },
                buildings: Vec::new(),
                trees: Vec::new(),
                lights: Vec::new(),
                areas: Vec::new(),
                rails: Vec::new(),
            });
        }
    }

    #[test]
    fn the_car_drives_on_sloped_intersections_as_drawn() {
        let mut graph = shaped_city(2);
        let climb = |p: &mut DVec3| p.y = 20.0 + 0.08 * p.x - 0.05 * p.z;
        for segment in &mut graph.segments {
            segment.centerline.iter_mut().for_each(climb);
        }
        graph.nodes.iter_mut().for_each(|n| climb(&mut n.pos));
        let mut ground = MapGround::new(std::sync::Arc::new(graph.clone()));
        land(&mut ground);
        for id in 0..graph.nodes.len() as NodeId {
            let mut g = Geometry::new(DVec3::ZERO);
            patch(&mut g, &mut Geometry::new(DVec3::ZERO), &graph, id);
            let middle = graph.nodes[id as usize].pos;
            // Each side of a triangle, how many share it and its length.
            let mut sides = HashMap::new();
            for t in g.indices.chunks(3) {
                let corners =
                    [0, 1, 2].map(|k| (t[k], DVec3::from(Vec3::from(g.positions[t[k] as usize]))));
                let [a, b, c] = corners.map(|(_, p)| p);
                for (u, v) in [
                    (0.5, 0.0),
                    (0.5, 0.5),
                    (0.0, 0.5),
                    (0.3, 0.3),
                    (0.2, 0.6),
                    (0.6, 0.2),
                ] {
                    let p = a + (b - a) * u + (c - a) * v;
                    // A hair inside, as past the outline there is no pavement.
                    let q = p.lerp(middle, 1e-4);
                    let felt = ground.contact(q.x, q.z, p.y).unwrap().height + LIFT;
                    assert!((felt - p.y).abs() < 0.02, "drawn at {p}, felt at {felt}");
                }
                for (i, j) in [(0, 1), (1, 2), (2, 0)] {
                    let ((m, p), (n, q)) = (corners[i], corners[j]);
                    let side = sides.entry((m.min(n), m.max(n))).or_insert((0, 0.0));
                    *side = (side.0 + 1, (q - p).with_y(0.0).length());
                }
            }
            assert!(
                g.indices.len() / 3 > 10,
                "a slope in {} triangles",
                g.indices.len() / 3
            );
            // No gap between them: only sides on the outline are not shared.
            let open: f64 = sides.values().filter(|s| s.0 == 1).map(|s| s.1).sum();
            let edge = outline(&graph, id);
            let round: f64 = (0..edge.len())
                .map(|k| edge[k].distance(edge[(k + 1) % edge.len()]))
                .sum();
            assert!(
                (open - round).abs() < 1e-2,
                "{open} m of open sides, {round} m around"
            );
        }
    }

    #[test]
    fn sides_of_a_joint_face_away_from_its_pavement() {
        let mut graph = shaped_city(2);
        for segment in &mut graph.segments {
            segment.class = RoadClass::Ramp;
        }
        // Bent so far that its middle lies beside it.
        let bent = [(0, 0), (40, 0), (40, 4), (4, 4), (4, 40), (0, 40)];
        let bent = bent.map(|(x, z)| DVec2::new(x.into(), z.into()));
        let turned = bent.iter().rev().copied().collect();
        for outline in [bent.to_vec(), turned] {
            graph.nodes[0].outline = outline.clone();
            let mut decks = Geometry::new(DVec3::ZERO);
            patch(&mut Geometry::new(DVec3::ZERO), &mut decks, &graph, 0);
            // Its underside, and four pieces of side along each edge.
            assert_eq!(decks.indices.len() / 3, 4 + 6 * 4 * 2);
            let side = |t: &&[u32]| decks.normals[t[0] as usize][1] > -0.99;
            for t in decks.indices.chunks(3).filter(side) {
                let middle = t
                    .iter()
                    .map(|&k| Vec3::from(decks.positions[k as usize]))
                    .sum::<Vec3>()
                    / 3.0;
                let past = middle + Vec3::from(decks.normals[t[0] as usize]) * 0.01;
                assert!(
                    !inside(&outline, DVec2::new(past.x.into(), past.z.into())),
                    "a side faces in at {past}"
                );
            }
        }
    }

    #[test]
    fn the_car_drives_on_the_walks_as_drawn() {
        let (graph, g) = city();
        let mut ground = MapGround::paved(std::sync::Arc::new(graph));
        land(&mut ground);
        let (mut walk, mut road) = (0, 0);
        for t in g.indices.chunks(3) {
            let [a, b, c] = [0, 1, 2].map(|k| DVec3::from(Vec3::from(g.positions[t[k] as usize])));
            let area = (b - a).cross(c - a).length();
            if Vec3::from(g.normals[t[0] as usize]).y < 0.99 || area < 1e-6 {
                continue;
            }
            let m = (a + b + c) / 3.0;
            let felt = ground.contact(m.x, m.z, m.y).unwrap().height;
            if (m.y - WALK).abs() < 1e-3 {
                walk += 1;
                assert!(
                    (felt - WALK).abs() < 1e-3,
                    "walk drawn at {m}, felt at {felt}"
                );
            } else if (m.y - LIFT).abs() < 1e-3 {
                road += 1;
                assert!(
                    felt < WALK - 1e-3,
                    "road drawn at {m}, a walk felt at {felt}"
                );
            }
        }
        assert!(
            walk > 100 && road > 100,
            "{walk} walk and {road} road faces"
        );
    }

    #[test]
    fn walks_run_along_the_streets_and_round_the_corners() {
        let (graph, g) = city();
        let walk_top = |p: &[f32; 3]| (f64::from(p[1]) - WALK).abs() < 1e-4;
        // A point on the walk beside each corner of each intersection.
        for node in &graph.nodes {
            for (dx, dz) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                let corner = DVec2::new(node.pos.x + dx * 4.8, node.pos.z + dz * 4.8);
                let near =
                    g.positions.iter().filter(|p| walk_top(p)).any(|p| {
                        DVec2::new(f64::from(p[0]), f64::from(p[2])).distance(corner) < 2.0
                    });
                assert!(near, "no walk at the corner {corner}");
            }
        }
    }
}
