//! Checks on a built graph, shared by the fixture tests and the real-data run.

use std::collections::VecDeque;

use glam::{DVec2, DVec3};
use pitstop_map::graph::{Control, LaneKind, RoadGraph};

use super::geom;

fn flat(p: DVec3) -> DVec2 {
    DVec2::new(p.x, p.z)
}

/// Drive lanes with nowhere to go that do not end at a closure.
pub fn stuck_lanes(g: &RoadGraph) -> usize {
    g.lanes
        .iter()
        .filter(|l| l.kind == LaneKind::Drive && l.outgoing.is_empty())
        .filter(|l| {
            let s = &g.segments[l.segment as usize];
            let end = if l.forward { s.to } else { s.from };
            g.nodes[end as usize].control != Control::Closure
        })
        .count()
}

/// The share of segments a car can reach from the segment nearest the
/// origin, leaving out what only one-way roads coming in over the closed map
/// edge lead to, which nothing inside can reach by design.
pub fn reachable_share(g: &RoadGraph) -> f64 {
    let (from_origin, n) = reach(g);
    let entries: Vec<usize> = (0..n)
        .filter(|&s| {
            g.segments[s].oneway && g.nodes[g.segments[s].from as usize].control == Control::Closure
        })
        .collect();
    let from_edge = spread(g, entries);
    let outside_only = (0..n).filter(|&s| from_edge[s] && !from_origin[s]).count();
    from_origin.iter().filter(|&&r| r).count() as f64 / (n - outside_only) as f64
}

/// The same share counting every segment.
pub fn reachable_share_all(g: &RoadGraph) -> f64 {
    let (reached, total) = reach(g);
    reached.iter().filter(|&&r| r).count() as f64 / total as f64
}

/// Segments reachable from the one nearest the origin.
pub fn reach(g: &RoadGraph) -> (Vec<bool>, usize) {
    let start = (0..g.segments.len()).min_by(|&a, &b| {
        let d = |s: usize| {
            geom::project(
                &g.segments[s]
                    .centerline
                    .iter()
                    .map(|&p| flat(p))
                    .collect::<Vec<_>>(),
                DVec2::ZERO,
            )
            .1
        };
        d(a).total_cmp(&d(b))
    });
    (spread(g, start.into_iter().collect()), g.segments.len())
}

fn spread(g: &RoadGraph, starts: Vec<usize>) -> Vec<bool> {
    let mut seen = vec![false; g.segments.len()];
    for &s in &starts {
        seen[s] = true;
    }
    let mut queue = VecDeque::from(starts);
    while let Some(s) = queue.pop_front() {
        let seg = &g.segments[s];
        for &l in seg.lanes_fwd.iter().chain(&seg.lanes_back) {
            for &c in &g.lanes[l as usize].outgoing {
                let next = g.lanes[g.connections[c as usize].to as usize].segment as usize;
                if !seen[next] {
                    seen[next] = true;
                    queue.push_back(next);
                }
            }
        }
    }
    seen
}

pub fn oneway_back_lanes(g: &RoadGraph) -> usize {
    g.segments
        .iter()
        .filter(|s| s.oneway)
        .map(|s| s.lanes_back.len())
        .sum()
}

/// Pairs of connections at one signal that are green together and conflict.
pub fn signal_conflicts(g: &RoadGraph) -> Vec<(u32, u32)> {
    let mut out = Vec::new();
    for signal in &g.signals {
        for phase in &signal.phases {
            let cs = &phase.connections;
            for (i, &a) in cs.iter().enumerate() {
                out.extend(
                    cs[i + 1..]
                        .iter()
                        .filter(|&&b| super::controls::conflict(g, a, b))
                        .map(|&b| (a, b)),
                );
            }
        }
    }
    out
}
