//! Road surfaces with raised walks. Each segment is a cross-section swept
//! along its centerline: asphalt worn along the wheel paths, a concrete
//! gutter, the curb and the walk. Each intersection is a patch of asphalt
//! with the walk carried round its corners. Where the walks and curbs run
//! is `pitstop_map::street`'s rule, which the car's ground follows too.

use super::landcover::{noise, shade, ASPHALT, CONCRETE, CURB_FACE, GRASS, GUTTER_PAN};
use super::shape::{hull, length, polygon, right_of};
use super::Geometry;
use bevy::{
    math::{DVec2, DVec3},
    prelude::*,
};
use pitstop_map::graph::{LaneKind, NodeId, RoadGraph, SegId};
pub use pitstop_map::street::LIFT;
use pitstop_map::street::{self, stations, Walks, WALK};

const GUTTER: f64 = 0.45;
/// How far below the road the outer edge of a walk reaches, so no gap shows
/// where the ground falls away.
const FOOTING: f64 = 1.0;
/// The worn wheel paths lie this far either side of a lane's middle.
const WHEEL: f64 = 0.85;

pub fn build(geometry: &mut Geometry, graph: &RoadGraph, segments: &[SegId], nodes: &[NodeId]) {
    let rule = Walks::new(graph);
    for &id in segments {
        road(geometry, graph, id, &rule);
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
            shade(ASPHALT, tone),
        );
    }
    walks(geometry, graph, segments, nodes);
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
        shade(ASPHALT, tone * wear(x) * (0.92 + 0.16 * noise(p, 23.0)))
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
        surface(geometry, &stations, &gutter, LIFT, |p, _| {
            shade(GUTTER_PAN, 0.95 + 0.1 * noise(p, 7.0))
        });
    }
}

/// The walks, each piece between two cross-sections: the curb's face, a
/// planting strip, the paving and the walk's back falling to its footing,
/// closed at each end where it was cut; and pavement where a curb was set
/// back from the road's edge.
fn walks(geometry: &mut Geometry, graph: &RoadGraph, segments: &[SegId], nodes: &[NodeId]) {
    for walk in street::walks(graph, segments, nodes) {
        let n = walk.stations.len();
        let at = |k: usize, x: f64, y: f64| {
            let (p, r) = walk.stations[k];
            p + r * walk.side * x + DVec3::Y * y
        };
        let out = |k: usize| walk.stations[k].1 * walk.side;
        for k in 0..n - 1 {
            let (a, b, p) = (walk.across[k], walk.across[k + 1], walk.stations[k].0);
            let kept = walk.kept(k);
            let curb = |c: [f64; 3]| if kept { c[0] } else { c[2] };
            if curb(a).max(curb(b)) > walk.edge + 1e-6 {
                let pavement = [
                    (k, walk.edge),
                    (k + 1, walk.edge),
                    (k + 1, curb(b)),
                    (k, curb(a)),
                ];
                let tone = 0.95 + 0.1 * noise(p, 23.0);
                face(
                    geometry,
                    pavement.map(|(j, x)| at(j, x, LIFT)),
                    DVec3::Y,
                    shade(ASPHALT, tone),
                );
            }
            if !kept {
                continue;
            }
            let concrete = |c: Color| shade(c, 0.96 + 0.08 * noise(p, 9.0));
            let rows = [
                (0, LIFT, 0, WALK, -out(k), concrete(CURB_FACE)),
                (
                    0,
                    WALK,
                    1,
                    WALK,
                    DVec3::Y,
                    shade(GRASS, 0.85 + 0.3 * noise(p, 5.0)),
                ),
                (1, WALK, 2, WALK, DVec3::Y, concrete(CONCRETE)),
                (2, WALK, 2, -FOOTING, out(k), concrete(CURB_FACE)),
            ];
            for (x0, y0, x1, y1, toward, color) in rows {
                if x0 != x1 && a[x1] - a[x0] + b[x1] - b[x0] < 1e-6 {
                    continue;
                }
                let quad = [
                    at(k, a[x0], y0),
                    at(k + 1, b[x0], y0),
                    at(k + 1, b[x1], y1),
                    at(k, a[x1], y1),
                ];
                face(geometry, quad, toward, color);
            }
            // Closed where the walk was cut, before and after.
            let along = walk.stations[k + 1].0 - walk.stations[k].0;
            for (j, c, open, toward) in [
                (k, a, k > 0 && !walk.kept(k.max(1) - 1), -along),
                (k + 1, b, k + 2 < n && !walk.kept(k + 1), along),
            ] {
                if open {
                    let quad = [
                        at(j, c[0], LIFT),
                        at(j, c[2], LIFT),
                        at(j, c[2], WALK),
                        at(j, c[0], WALK),
                    ];
                    face(geometry, quad, toward, concrete(CURB_FACE));
                }
            }
        }
    }
}

/// A flat-shaded four-sided face through `corners`, turned to show its lit
/// side toward `toward`.
fn face(geometry: &mut Geometry, corners: [DVec3; 4], toward: DVec3, color: Color) {
    let [a, b, c, d] = corners;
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
    for p in corners {
        geometry.vertex(p, normal, Vec2::ZERO, color);
    }
    let order = if flip { [3, 2, 1, 0] } else { [0, 1, 2, 3] };
    let [a, b, c, d] = order.map(|i| first + i);
    // Split a quad bent in at a corner across its other diagonal.
    let [p, q, r, s] = order.map(|i| corners[i as usize]);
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
    use pitstop_map::fixtures::shaped_city;

    /// The test city with outlines shaped as the bake shapes them.
    fn city() -> (RoadGraph, Geometry) {
        let graph = shaped_city(2);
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
                assert!(
                    face.dot(normal) > 0.0,
                    "a face at {a} {b} {c} turns from its light {normal}"
                );
            }
        }
    }

    #[test]
    fn the_car_drives_on_the_walks_as_drawn() {
        use pitstop_core::ground::Ground;
        use pitstop_map::{ground::MapGround, tile::Tile};
        let (graph, g) = city();
        let mut ground = MapGround::paved(std::sync::Arc::new(graph));
        for (tx, tz) in [(-1, -1), (0, -1), (-1, 0), (0, 0)] {
            ground.add_tile(&Tile {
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
