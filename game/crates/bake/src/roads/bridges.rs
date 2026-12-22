//! Where bridges start, and where they cross the roads below.

use glam::DVec2;
use pitstop_map::graph::RoadGraph;

use super::heights::Plan;
use super::{ends_at, geom};

/// The least height free under a deck: California's 16 feet over a freeway.
pub const HEADROOM: f64 = 4.9;
/// How far back along the road up to a bridge the top of its embankment is
/// looked for, as a mapped bridge may end on the slope.
const APPROACH: f64 = 30.0;
/// Roads may run over one another this close to a node they share.
const JOINT: f64 = 60.0;

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct BridgeStats {
    /// Places where a deck crosses a road at a lower level.
    pub crossings: usize,
    /// The least height free under a deck.
    pub headroom: Option<f64>,
    /// Crossings where the deck had to be raised, and the largest raise.
    pub raised: usize,
    pub max_raise: f64,
}

/// Where a deck crosses a lower road, there and at the corners of the area
/// they share: meters along the line of each.
pub struct Crossing {
    pub over: usize,
    pub under: usize,
    pub spots: Vec<(f64, f64)>,
}

/// Where a road leads onto a bridge, the height its deck starts at to clear
/// the ground there: a mapped bridge may end below the top of the slope.
pub fn tops(graph: &RoadGraph, plan: &Plan) -> Vec<(usize, f64)> {
    let mut found = Vec::new();
    for (n, node) in graph.nodes.iter().enumerate() {
        let ends = ends_at(&graph.segments, n as u32, &node.segments);
        if !ends.iter().any(|&(s, _)| graph.segments[s as usize].bridge) {
            continue;
        }
        for (s, at_to) in ends {
            let segment = &graph.segments[s as usize];
            if segment.bridge {
                continue;
            }
            let mut line = plan.centers[s as usize].clone();
            if at_to {
                line.reverse();
            }
            let reach = APPROACH.min(geom::length(&line));
            let top = (0..=(reach / 2.0) as usize)
                .map(|i| 2.0 * i as f64)
                .map(|u| geom::height(plan.dem, geom::at(&line, u).0) - 0.08 * u)
                .fold(f64::NEG_INFINITY, f64::max);
            found.push((n, top));
        }
    }
    found
}

/// Where each bridge crosses roads at lower levels. At a joint a road goes on
/// to the node, as the pavement there is part of it.
pub fn crossings(graph: &RoadGraph, plan: &Plan) -> Vec<Crossing> {
    let trim = |s: usize, to: usize| {
        let segment = &graph.segments[s];
        let n = [segment.from, segment.to][to] as usize;
        if plan.through[n].is_some() {
            0.0
        } else {
            plan.trims[s][to]
        }
    };
    let lines: Vec<Vec<DVec2>> = (plan.lines.iter().enumerate())
        .map(|(s, line)| geom::cut(line, trim(s, 0), geom::length(line) - trim(s, 1)))
        .collect();
    let boxes: Vec<_> = lines.iter().map(|l| bounds(l)).collect();

    let mut found = Vec::new();
    for over in (0..lines.len()).filter(|&s| plan.levels[s] > 0) {
        for under in 0..lines.len() {
            if plan.levels[under] >= plan.levels[over] || !overlap(boxes[over], boxes[under]) {
                continue;
            }
            let mut u = trim(over, 0);
            for p in lines[over].windows(2) {
                let mut v = trim(under, 0);
                for q in lines[under].windows(2) {
                    let crossed = intersect(p[0], p[1], q[0], q[1])
                        .filter(|&(s, _)| !beside_joint(graph, over, under, p[0].lerp(p[1], s)));
                    if let Some((s, t)) = crossed {
                        let (a, b) = (p[1] - p[0], q[1] - q[0]);
                        let (u, v) = (u + a.length() * s, v + b.length() * t);
                        let half = |s: usize| f64::from(graph.segments[s].width) / 2.0;
                        let (a, b) = (a.normalize(), b.normalize());
                        let mut spots = vec![(u, v)];
                        for (i, j) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
                            // The corner lies `side` from where the lines cross.
                            let side =
                                geom::right(b) * j * half(under) - geom::right(a) * i * half(over);
                            let turn = a.perp_dot(b);
                            let far = |x: f64| x.clamp(-40.0, 40.0);
                            spots.push((
                                u + far(side.perp_dot(b) / turn),
                                v + far(side.perp_dot(a) / turn),
                            ));
                        }
                        found.push(Crossing { over, under, spots });
                    }
                    v += q[0].distance(q[1]);
                }
                u += p[0].distance(p[1]);
            }
        }
    }
    found
}

/// Whether two roads meet close to point `p`, and so do not cross there.
pub fn beside_joint(graph: &RoadGraph, a: usize, b: usize, p: DVec2) -> bool {
    let ends = |s: usize| [graph.segments[s].from, graph.segments[s].to];
    ends(a).iter().filter(|n| ends(b).contains(n)).any(|&n| {
        let at = graph.nodes[n as usize].pos;
        DVec2::new(at.x, at.z).distance(p) < JOINT
    })
}

/// The corners of the box around a line.
pub fn bounds(line: &[DVec2]) -> [DVec2; 2] {
    let start = [DVec2::INFINITY, DVec2::NEG_INFINITY];
    line.iter()
        .fold(start, |[lo, hi], &p| [lo.min(p), hi.max(p)])
}

pub fn overlap(a: [DVec2; 2], b: [DVec2; 2]) -> bool {
    (a[0].cmple(b[1]) & b[0].cmple(a[1])).all()
}

/// Where segments `a`–`b` and `c`–`d` cross: the fraction along each. Each
/// range leaves out its far end, so a crossing at a shared point counts once.
pub fn intersect(a: DVec2, b: DVec2, c: DVec2, d: DVec2) -> Option<(f64, f64)> {
    let (r, s) = (b - a, d - c);
    let denom = r.perp_dot(s);
    if denom.abs() < 1e-12 {
        return None;
    }
    let t = (c - a).perp_dot(s) / denom;
    let u = (c - a).perp_dot(r) / denom;
    ((0.0..1.0).contains(&t) && (0.0..1.0).contains(&u)).then_some((t, u))
}
