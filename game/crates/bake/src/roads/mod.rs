//! The lane-level road graph, built from the map sources.
//!
//! Written by hand rather than with `osm2streets`: that crate builds, but
//! only from git, cannot use the city's curb widths, and its intersection
//! shapes overlapped at downtown's complex junctions.

mod bridges;
mod connections;
mod controls;
mod geom;
mod intersections;
mod lanes;
mod topology;
mod ways;

#[cfg(test)]
mod check;
#[cfg(test)]
mod svg;
#[cfg(test)]
mod tests;

use std::collections::HashMap;

use glam::{DVec2, DVec3};
use pitstop_map::graph::{
    path_length, Control, Lane, LaneKind, Node, RoadClass, RoadGraph, SegId, Segment,
};

use crate::Raw;
pub use bridges::BridgeStats;
use ways::Way;

/// Points along roads are at most this far apart, so heights follow the terrain.
const STEP: f64 = 10.0;
/// Meters each way road heights are averaged over, so roads follow the ground
/// without its bumps.
const SMOOTHING: f64 = 20.0;
/// The most a road's grade may change per meter, so crests and dips stay
/// gentle at the road's speed.
fn grade_change(class: RoadClass) -> f64 {
    match class {
        RoadClass::Motorway | RoadClass::Ramp => 0.0005,
        _ => 0.002,
    }
}

/// What later steps need to know about where the graph came from.
pub(crate) struct Context<'a> {
    pub ways: HashMap<i64, &'a Way<'a>>,
    /// The OpenStreetMap node of each graph node, or a clip id at the map edge.
    pub node_keys: Vec<i64>,
    pub node_of: HashMap<i64, u32>,
    /// The way at the `from` end and at the `to` end of each segment.
    pub end_ways: Vec<[i64; 2]>,
    /// Where each OpenStreetMap node on a road lies: segment and meters from `from`.
    pub along: HashMap<i64, Vec<(SegId, f64)>>,
    /// Untrimmed segment lengths.
    pub lengths: Vec<f64>,
}

/// The road graph alone.
pub fn build_graph(raw: &Raw) -> RoadGraph {
    build(raw).0
}

/// The road graph, and what grading the bridges found.
pub fn build(raw: &Raw) -> (RoadGraph, BridgeStats) {
    let ways = ways::select(&raw.osm);
    let dem = &raw.dem;
    let lo = dem.origin - DVec2::splat(dem.spacing / 2.0);
    let hi = lo + DVec2::new(dem.cols as f64, dem.rows as f64) * dem.spacing;
    let edges = topology::edges(&raw.osm, &ways, lo, hi);
    let city = lanes::CityIndex::new(&raw.streets);

    let mut graph = RoadGraph::default();
    let mut ctx = Context {
        ways: ways.iter().map(|w| (w.osm.id, w)).collect(),
        node_keys: Vec::new(),
        node_of: HashMap::new(),
        end_ways: Vec::new(),
        along: HashMap::new(),
        lengths: Vec::new(),
    };
    let mut lines = Vec::new();
    let mut layouts = Vec::new();
    for edge in &edges {
        let [from, to] = [
            (edge.from(), edge.points[0]),
            (edge.to(), *edge.points.last().unwrap()),
        ]
        .map(|(key, p)| {
            *ctx.node_of.entry(key).or_insert_with(|| {
                graph.nodes.push(Node {
                    pos: DVec3::new(p.x, geom::height(dem, p), p.y),
                    control: if topology::is_clip(key) {
                        Control::Closure
                    } else {
                        Control::None
                    },
                    outline: Vec::new(),
                    segments: Vec::new(),
                });
                ctx.node_keys.push(key);
                (graph.nodes.len() - 1) as u32
            })
        });
        let way = &ways[edge.way];
        let name = ways::name(way.tags());
        let street = city.find(&edge.points, &name).map(|s| s.0);
        let layout = lanes::layout(way, city.width(&edge.points, &name, way.oneway));
        let speed = ways::maxspeed(way.tags())
            .or(street.and_then(|s| s.speed_limit).map(|v| v as f32))
            .unwrap_or_else(|| ways::default_speed(way.class));
        let id = graph.segments.len() as SegId;
        let mut s = 0.0;
        for (i, &key) in edge.osm.iter().enumerate() {
            if i > 0 {
                s += edge.points[i - 1].distance(edge.points[i]);
            }
            ctx.along.entry(key).or_default().push((id, s));
        }
        graph.nodes[from as usize].segments.push(id);
        graph.nodes[to as usize].segments.push(id);
        graph.segments.push(Segment {
            from,
            to,
            name,
            class: way.class,
            speed_limit: speed,
            oneway: way.oneway,
            centerline: Vec::new(),
            width: layout.width(),
            lanes_fwd: Vec::new(),
            lanes_back: Vec::new(),
            bridge: ways::bridge(way.tags()),
            way_id: way.osm.id,
        });
        ctx.end_ways.push(edge.end_ways);
        ctx.lengths.push(geom::length(&edge.points));
        lines.push(geom::resample(&edge.points, STEP));
        layouts.push(layout);
    }

    // Cut each road end back to its intersection.
    let mut trims = vec![[0.0f64; 2]; graph.segments.len()];
    for (n, node) in graph.nodes.iter_mut().enumerate() {
        let ends = ends_at(&graph.segments, n as u32, &node.segments);
        let reversed: Vec<Vec<DVec2>> = ends
            .iter()
            .map(|&(s, at_to)| {
                if at_to {
                    lines[s as usize].iter().rev().copied().collect()
                } else {
                    lines[s as usize].clone()
                }
            })
            .collect();
        let arms: Vec<intersections::Arm> = ends
            .iter()
            .zip(&reversed)
            .map(|(&(s, _), line)| intersections::Arm {
                line,
                half_width: f64::from(graph.segments[s as usize].width) / 2.0,
            })
            .collect();
        let (cut, outline) = intersections::shape(&arms);
        for (&(s, at_to), t) in ends.iter().zip(cut) {
            trims[s as usize][usize::from(at_to)] = t;
        }
        if node.control != Control::Closure {
            node.outline = outline;
        }
    }

    // Heights along each trimmed centerline: the smoothed ground, then
    // straight grades for bridges.
    let (mut centers, mut heights, mut lengths) = (Vec::new(), Vec::new(), Vec::new());
    for (s, line) in lines.iter().enumerate() {
        let len = geom::length(line);
        let center = geom::cut(line, trims[s][0], len - trims[s][1]);
        let mut h = geom::smooth_heights(dem, &center, SMOOTHING);
        geom::limit_grade_change(&center, &mut h, grade_change(graph.segments[s].class));
        centers.push(center);
        heights.push(h);
        lengths.push(len);
    }
    let starts: Vec<f64> = trims.iter().map(|t| t[0]).collect();
    let stats = bridges::grade(&mut graph, dem, &centers, &mut heights, &starts, &lengths);

    for (s, layout) in layouts.iter().enumerate() {
        let (center, heights) = (&centers[s], &heights[s]);
        let lift = |p: &[DVec2]| -> Vec<DVec3> {
            p.iter()
                .zip(heights)
                .map(|(q, &y)| DVec3::new(q.x, y, q.y))
                .collect()
        };
        let mut left = -f64::from(layout.width()) / 2.0;
        let (mut fwd, mut back) = (Vec::new(), Vec::new());
        for slot in &layout.0 {
            let mid = left + f64::from(slot.width) / 2.0;
            left += f64::from(slot.width);
            let Some(kind) = slot.kind else { continue };
            let mut path = lift(&geom::offset(center, mid));
            if !slot.forward {
                path.reverse();
            }
            let lane = Lane {
                segment: s as SegId,
                forward: slot.forward,
                index: 0,
                kind,
                width: slot.width,
                length: path_length(&path),
                path,
                outgoing: Vec::new(),
            };
            if slot.forward {
                fwd.push(lane)
            } else {
                back.insert(0, lane)
            }
        }
        let segment = &mut graph.segments[s];
        segment.centerline = lift(center);
        for (lanes, ids) in [
            (fwd, &mut segment.lanes_fwd),
            (back, &mut segment.lanes_back),
        ] {
            let mut lanes = lanes;
            // Drive lanes first, nearest the middle of the road first.
            lanes.sort_by_key(|l| l.kind != LaneKind::Drive);
            for (i, mut lane) in lanes.into_iter().enumerate() {
                lane.index = i as u8;
                ids.push(graph.lanes.len() as u32);
                graph.lanes.push(lane);
            }
        }
    }

    connections::connect(&mut graph, &ctx, &raw.osm);
    controls::assign(&mut graph, &ctx, &raw.osm);
    (graph, stats)
}

/// The segment ends at node `n`: each segment, and whether it is its `to` end.
/// A segment that loops back to the same node shows up once per end.
pub(crate) fn ends_at(segments: &[Segment], n: u32, ids: &[SegId]) -> Vec<(SegId, bool)> {
    let mut ends = Vec::new();
    let mut seen = Vec::new();
    for &s in ids {
        if seen.contains(&s) {
            continue;
        }
        seen.push(s);
        let seg = &segments[s as usize];
        if seg.from == n {
            ends.push((s, false));
        }
        if seg.to == n {
            ends.push((s, true));
        }
    }
    ends
}
