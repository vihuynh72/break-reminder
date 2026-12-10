//! Road surfaces: a band along each segment and a patch over each intersection.

use super::shape::{band, hull, length, polygon, right_of};
use super::Geometry;
use bevy::{math::DVec2, prelude::*};
use pitstop_map::graph::{NodeId, RoadGraph, SegId};

/// Height of the pavement above the ground under it.
pub const LIFT: f64 = 0.04;

pub fn build(geometry: &mut Geometry, graph: &RoadGraph, segments: &[SegId], nodes: &[NodeId]) {
    for &id in segments {
        let segment = &graph.segments[id as usize];
        let line = &segment.centerline;
        band(
            geometry,
            line,
            0.0,
            length(line),
            0.0,
            f64::from(segment.width),
            LIFT,
            Color::WHITE,
        );
    }
    for &id in nodes {
        let y = graph.nodes[id as usize].pos.y + LIFT;
        polygon(geometry, &outline(graph, id), y, Vec2::ZERO, Color::WHITE);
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
