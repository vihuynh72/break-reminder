//! Road surfaces with raised walks. Each segment is a cross-section swept
//! along its centerline: asphalt worn along the wheel paths, a concrete
//! gutter, the curb and the walk. Each intersection is a patch of asphalt
//! with the walk carried round its corners.

use super::landcover::{noise, on_road, ASPHALT, CONCRETE, CURB_FACE, GRASS, GUTTER_PAN};
use super::shape::{hull, length, polygon, right_of};
use super::Geometry;
use bevy::{
    math::{DVec2, DVec3},
    prelude::*,
};
use pitstop_map::graph::{Control, LaneKind, NodeId, RoadClass, RoadGraph, SegId, Segment};

/// Height of the pavement above the ground under it.
pub const LIFT: f64 = 0.04;
/// Height of the curb and the walk above the road's centerline.
pub const CURB: f64 = 0.15;
const GUTTER: f64 = 0.45;
/// How far below the road the outer edge of a walk reaches, so no gap shows
/// where the ground falls away.
const FOOTING: f64 = 1.0;
/// Most meters between cross-sections along a road; colors vary between them.
const STEP: f64 = 8.0;
/// The worn wheel paths lie this far either side of a lane's middle.
const WHEEL: f64 = 0.85;
/// A segment end this close to the middle of an outline edge enters there.
const MOUTH: f64 = 0.6;

/// Streets with this many signals within `BUSY_REACH` meters are downtown.
const BUSY: usize = 3;
const BUSY_REACH: f64 = 250.0;

/// Which roads have walks, and how wide.
// shortcut: nearby signals stand in for downtown until roads know the
// buildings around them.
struct Walks(Vec<DVec2>);

impl Walks {
    fn new(graph: &RoadGraph) -> Self {
        Self(
            graph
                .nodes
                .iter()
                .filter(|n| matches!(n.control, Control::Signal(_)))
                .map(|n| DVec2::new(n.pos.x, n.pos.z))
                .collect(),
        )
    }

    /// A planting strip next to the curb, then the paved walk, in meters.
    /// Residential streets downtown are paved to the curb.
    fn of(&self, segment: &Segment) -> Option<(f64, f64)> {
        if segment.bridge {
            return None;
        }
        match segment.class {
            RoadClass::Arterial => Some((0.0, 3.6)),
            RoadClass::Collector => Some((0.0, 3.0)),
            RoadClass::Residential => {
                let line = &segment.centerline;
                let middle = at(line, length(line) / 2.0).0;
                let middle = DVec2::new(middle.x, middle.z);
                let near = self.0.iter().filter(|s| s.distance(middle) < BUSY_REACH);
                Some(if near.count() >= BUSY {
                    (0.0, 3.0)
                } else {
                    (1.2, 1.5)
                })
            }
            _ => None,
        }
    }
}

pub fn build(geometry: &mut Geometry, graph: &RoadGraph, segments: &[SegId], nodes: &[NodeId]) {
    let walks = Walks::new(graph);
    for &id in segments {
        road(geometry, graph, id, &walks);
    }
    for &id in nodes {
        let node = &graph.nodes[id as usize];
        let outline = outline(graph, id);
        let tone = 0.92 + 0.1 * hash(u64::from(id) ^ 0x5eed);
        polygon(
            geometry,
            &outline,
            node.pos.y + LIFT,
            Vec2::ZERO,
            on_road(ASPHALT, tone),
        );
        corners(geometry, graph, id, &outline, &walks);
    }
}

/// One segment: the asphalt across, then a gutter, curb and walk each side.
fn road(geometry: &mut Geometry, graph: &RoadGraph, id: SegId, walks: &Walks) {
    let segment = &graph.segments[id as usize];
    let line = &segment.centerline;
    let Some(stations) = stations(line) else {
        return;
    };
    let edge = f64::from(segment.width) / 2.0;
    let walk = walks.of(segment);
    let gutter = if walk.is_some() { GUTTER } else { 0.0 };

    // Across the asphalt: its edges, and the middle and wheel paths of each
    // drive lane, whose oil and wear shade it.
    let middle = at(line, length(line) / 2.0);
    let lanes: Vec<f64> = segment
        .lanes_fwd
        .iter()
        .chain(&segment.lanes_back)
        .map(|&l| &graph.lanes[l as usize])
        .filter(|l| l.kind == LaneKind::Drive)
        .map(|l| (at(&l.path, length(&l.path) / 2.0).0 - middle.0).dot(middle.1))
        .collect();
    let inner = edge - gutter;
    let mut across = vec![-inner, inner];
    for &c in &lanes {
        across.extend([c - WHEEL, c, c + WHEEL]);
    }
    across.retain(|x| x.abs() <= inner);
    across.sort_by(f64::total_cmp);
    across.dedup_by(|a, b| (*a - *b).abs() < 0.1);
    let tone = 0.9 + 0.2 * hash(u64::from(id));
    let wear = |x: f64| {
        let d = lanes
            .iter()
            .map(|c| (x - c).abs())
            .fold(f64::INFINITY, f64::min);
        if d < 0.1 {
            0.86
        } else if (d - WHEEL).abs() < 0.1 {
            1.06
        } else {
            1.0
        }
    };
    surface(geometry, &stations, &across, LIFT, |p, x| {
        on_road(ASPHALT, tone * wear(x) * (0.92 + 0.16 * noise(p, 23.0)))
    });

    let Some((strip, paved)) = walk else {
        return;
    };
    for side in [-1.0, 1.0] {
        let gutter = [edge - GUTTER, edge].map(|x| side * x);
        let gutter = if side < 0.0 {
            [gutter[1], gutter[0]]
        } else {
            gutter
        };
        surface(geometry, &stations, &gutter, LIFT, |p, _| {
            on_road(GUTTER_PAN, 0.95 + 0.1 * noise(p, 7.0))
        });
        let (profile, colors) = curb_and_walk(edge, strip, paved);
        sweep(geometry, &stations, &profile, side, |k, p| {
            colors[k].map_or(on_road(GRASS, 0.85 + 0.3 * noise(p, 5.0)), |c| {
                on_road(c, 0.96 + 0.08 * noise(p, 9.0))
            })
        });
    }
}

/// The right-hand curb and walk from a road edge `edge` meters out: points
/// across as (offset, height), and each piece's color, `None` for grass.
fn curb_and_walk(edge: f64, strip: f64, paved: f64) -> (Vec<(f64, f64)>, Vec<Option<Color>>) {
    let out = edge + strip + paved;
    let mut profile = vec![(edge, LIFT), (edge, CURB)];
    let mut colors = vec![Some(CURB_FACE)];
    if strip > 0.0 {
        profile.push((edge + strip, CURB));
        colors.push(None);
    }
    profile.extend([(out, CURB), (out, -FOOTING)]);
    colors.extend([Some(CONCRETE), Some(CURB_FACE)]);
    (profile, colors)
}

/// The walk round the corners of an intersection: along each run of its
/// outline between two roads entering it, as wide as the wider of their walks.
fn corners(
    geometry: &mut Geometry,
    graph: &RoadGraph,
    id: NodeId,
    outline: &[DVec2],
    walks: &Walks,
) {
    let node = &graph.nodes[id as usize];
    let n = outline.len();
    if n < 3 {
        return;
    }
    let ends: Vec<(DVec2, f64)> = node
        .segments
        .iter()
        .map(|&s| {
            let segment = &graph.segments[s as usize];
            let line = &segment.centerline;
            let end = if segment.to == id {
                line[line.len() - 1]
            } else {
                line[0]
            };
            let width = walks
                .of(segment)
                .map_or(0.0, |(strip, paved)| strip + paved);
            (DVec2::new(end.x, end.z), width)
        })
        .collect();
    let mouth: Vec<Option<f64>> = (0..n)
        .map(|k| {
            let middle = (outline[k] + outline[(k + 1) % n]) / 2.0;
            ends.iter()
                .find(|(end, _)| end.distance(middle) < MOUTH)
                .map(|&(_, width)| width)
        })
        .collect();
    let Some(first) = mouth.iter().position(Option::is_some) else {
        return;
    };
    // Seen from above, a counter-clockwise outline has its outside on the right.
    let area: f64 = (0..n)
        .map(|k| outline[k].perp_dot(outline[(k + 1) % n]))
        .sum();
    let mut k = first;
    loop {
        let mut curb = vec![outline[(k + 1) % n]];
        let mut j = (k + 1) % n;
        while mouth[j].is_none() {
            j = (j + 1) % n;
            curb.push(outline[j]);
        }
        let width = mouth[k].unwrap_or(0.0).max(mouth[j].unwrap_or(0.0));
        if area > 0.0 {
            curb.reverse();
        }
        let line: Vec<DVec3> = curb
            .iter()
            .map(|p| DVec3::new(p.x, node.pos.y, p.y))
            .collect();
        if let (true, Some(stations)) = (width > 0.0, stations(&line)) {
            let (profile, colors) = curb_and_walk(0.0, 0.0, width);
            sweep(geometry, &stations, &profile, 1.0, |k, p| {
                on_road(colors[k].unwrap_or(CONCRETE), 0.96 + 0.08 * noise(p, 9.0))
            });
        }
        k = j;
        if k == first {
            break;
        }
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

/// Points along `line` at most `STEP` apart, each with the vector to its
/// right, lengthened at bends so offsets keep their distance from the line.
/// `None` when the line has no length.
fn stations(line: &[DVec3]) -> Option<Vec<(DVec3, DVec3)>> {
    let mut points = line.to_vec();
    points.dedup_by(|a, b| (*a - *b).with_y(0.0).length() < 1e-3);
    if points.len() < 2 {
        return None;
    }
    let mut out = Vec::new();
    for k in 0..points.len() - 1 {
        let (a, b) = (points[k], points[k + 1]);
        let right = right_of(a, b);
        let bend = if k == 0 {
            right
        } else {
            let mid = (right_of(points[k - 1], a) + right).normalize_or_zero();
            mid / mid.dot(right).max(0.5)
        };
        out.push((a, bend));
        let pieces = ((b - a).with_y(0.0).length() / STEP).ceil().max(1.0);
        for i in 1..pieces as usize {
            out.push((a.lerp(b, i as f64 / pieces), right));
        }
    }
    let n = points.len();
    out.push((points[n - 1], right_of(points[n - 2], points[n - 1])));
    Some(out)
}

/// A flat strip `height` above the stations through the offsets `across`,
/// left to right, colored by position and offset.
fn surface(
    geometry: &mut Geometry,
    stations: &[(DVec3, DVec3)],
    across: &[f64],
    height: f64,
    color: impl Fn(DVec3, f64) -> Color,
) {
    if across.len() < 2 {
        return;
    }
    let first = geometry.vertex_count();
    let m = across.len() as u32;
    for &(p, right) in stations {
        for &x in across {
            let q = p + right * x + DVec3::Y * height;
            geometry.vertex(q, Vec3::Y, Vec2::ZERO, color(q, x));
        }
    }
    for k in 0..stations.len() as u32 - 1 {
        for i in 0..m - 1 {
            let at = |k: u32, i: u32| first + k * m + i;
            geometry.quad([at(k, i), at(k, i + 1), at(k + 1, i + 1), at(k + 1, i)]);
        }
    }
}

/// Sweeps a cross-section of (offset, height) points along the stations,
/// each piece flat-shaded and colored by its index and position. With
/// `side` -1 the section is mirrored to the left of the line.
fn sweep(
    geometry: &mut Geometry,
    stations: &[(DVec3, DVec3)],
    profile: &[(f64, f64)],
    side: f64,
    color: impl Fn(usize, DVec3) -> Color,
) {
    // Mirrored and reversed, so every piece still faces the same way.
    let points: Vec<(f64, f64)> = if side < 0.0 {
        profile.iter().rev().map(|&(x, y)| (-x, y)).collect()
    } else {
        profile.to_vec()
    };
    for (k, piece) in points.windows(2).enumerate() {
        let ((x0, y0), (x1, y1)) = (piece[0], piece[1]);
        if (x1 - x0).abs() + (y1 - y0).abs() < 1e-6 {
            continue;
        }
        let index = if side < 0.0 { points.len() - 2 - k } else { k };
        let (across, up) = (-(y1 - y0), x1 - x0);
        let first = geometry.vertex_count();
        for &(p, right) in stations {
            let normal = (right.normalize() * across + DVec3::Y * up)
                .normalize()
                .as_vec3();
            let c = color(index, p);
            for (x, y) in [(x0, y0), (x1, y1)] {
                geometry.vertex(p + right * x + DVec3::Y * y, normal, Vec2::ZERO, c);
            }
        }
        for s in 0..stations.len() as u32 - 1 {
            let at = |s: u32, i: u32| first + s * 2 + i;
            geometry.quad([at(s, 0), at(s, 1), at(s + 1, 1), at(s + 1, 0)]);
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
    use pitstop_map::fixtures::grid_city;

    /// The test city with outlines shaped as the bake shapes them: each
    /// street's cut end, then the corner where its curb meets the next one's.
    fn city() -> (RoadGraph, Geometry) {
        let mut graph = grid_city(2);
        let (half, cut) = (f64::from(graph.segments[0].width) / 2.0, 8.0);
        for node in &mut graph.nodes {
            let at = |x: f64, z: f64| DVec2::new(node.pos.x + x, node.pos.z + z);
            node.outline = [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)]
                .iter()
                .flat_map(|&(x, z): &(f64, f64)| {
                    // Toward the next arm by rising angle.
                    let (tx, tz) = (-z, x);
                    [
                        at(x * cut - tx * half, z * cut - tz * half),
                        at(x * cut + tx * half, z * cut + tz * half),
                        at((x + tx) * half, (z + tz) * half),
                    ]
                })
                .collect();
        }
        let segments: Vec<SegId> = (0..graph.segments.len() as SegId).collect();
        let nodes: Vec<NodeId> = (0..graph.nodes.len() as NodeId).collect();
        let mut g = Geometry::new(DVec3::ZERO);
        build(&mut g, &graph, &segments, &nodes);
        (graph, g)
    }

    #[test]
    fn every_face_shows_its_lit_side() {
        let (_, g) = city();
        for t in g.indices.chunks(3) {
            let [a, b, c] = [0, 1, 2].map(|k| Vec3::from(g.positions[t[k] as usize]));
            let face = (b - a).cross(c - a);
            if face.length() > 1e-6 {
                let normal = Vec3::from(g.normals[t[0] as usize]);
                assert!(face.dot(normal) > 0.0, "a face at {a} turns from its light");
            }
        }
    }

    #[test]
    fn walks_run_along_the_streets_and_round_the_corners() {
        let (graph, g) = city();
        let walk_top = |p: &[f32; 3]| (f64::from(p[1]) - CURB).abs() < 1e-4;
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
