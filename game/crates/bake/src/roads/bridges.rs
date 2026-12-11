//! Bridge decks: straight grades between the ground at the ends of each chain
//! of bridge segments, raised where they pass too low over another road.
//!
//! Bare-earth elevation keeps the embankments, so where a chain meets other
//! roads or ends, the ground is already at deck level.

use std::collections::BTreeMap;

use glam::DVec2;
use pitstop_map::graph::RoadGraph;

use super::geom;
use crate::sources::Dem;

/// The least height of a deck above a road it crosses.
const CLEARANCE: f64 = 5.0;

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct BridgeStats {
    /// Groups of bridge segments joined end to end.
    pub chains: usize,
    /// Places where a deck crosses a road that is not a bridge.
    pub crossings: usize,
    /// The least deck height above a crossed road, before any raising.
    pub min_clearance: Option<f64>,
    /// Crossings where the deck had to be raised, and the largest raise.
    pub raised: usize,
    pub max_raise: f64,
}

/// Sets the heights of bridge segments. For each segment, `centers` holds its
/// trimmed centerline and `heights` the heights along it, `starts` how far
/// along the untrimmed segment the centerline begins, and `lengths` the
/// untrimmed length.
///
/// The deck heights come from a network of points, the chain's nodes plus
/// every place it crosses a road, joined along the segments: points held at
/// the ground or at a raised crossing stay put, and every other point takes
/// the length-weighted mean of its neighbours, which along a simple chain is
/// a straight grade from one held point to the next.
pub fn grade(
    graph: &mut RoadGraph,
    dem: &Dem,
    centers: &[Vec<DVec2>],
    heights: &mut [Vec<f64>],
    starts: &[f64],
    lengths: &[f64],
) -> BridgeStats {
    let bridges: Vec<usize> = (0..graph.segments.len())
        .filter(|&s| graph.segments[s].bridge)
        .collect();
    let mut at: BTreeMap<u32, Vec<usize>> = BTreeMap::new();
    for &s in &bridges {
        let segment = &graph.segments[s];
        at.entry(segment.from).or_default().push(s);
        at.entry(segment.to).or_default().push(s);
    }

    let (mut y, mut held, mut vertex) = (Vec::new(), Vec::new(), BTreeMap::new());
    for (&n, list) in &at {
        let node = &graph.nodes[n as usize];
        // Where roads off the bridge meet the chain, the deck starts at their
        // height there, so it joins them without a step.
        let (mut sum, mut count) = (0.0, 0.0);
        for &r in &node.segments {
            let (r, segment) = (r as usize, &graph.segments[r as usize]);
            if segment.bridge || heights[r].is_empty() {
                continue;
            }
            for (end, y) in [
                (segment.from, heights[r][0]),
                (segment.to, heights[r][heights[r].len() - 1]),
            ] {
                if end == n {
                    (sum, count) = (sum + y, count + 1.0);
                }
            }
        }
        vertex.insert(n, y.len());
        y.push(if count > 0.0 {
            sum / count
        } else {
            geom::height(dem, DVec2::new(node.pos.x, node.pos.z))
        });
        // Held where another road meets the chain or it ends.
        held.push(list.len() < 2 || count > 0.0);
    }
    // Along each bridge segment: meters from `from` and the point there.
    let mut along: Vec<Vec<(f64, usize)>> = Vec::new();
    // Each crossing's point and the height of the road below.
    let mut crossings: Vec<(usize, f64)> = Vec::new();
    for &s in &bridges {
        let segment = &graph.segments[s];
        let (a, b) = (vertex[&segment.from], vertex[&segment.to]);
        let mut list = vec![(0.0, a), (lengths[s], b)];
        for (u, road) in roads_under(s, graph, centers, heights) {
            let u = starts[s] + u;
            list.push((u, y.len()));
            crossings.push((y.len(), road));
            y.push(y[a] + (y[b] - y[a]) * u / lengths[s].max(1e-9));
            held.push(false);
        }
        list.sort_by(|p, q| p.0.total_cmp(&q.0));
        along.push(list);
    }
    let mut links: Vec<Vec<(usize, f64)>> = vec![Vec::new(); y.len()];
    for list in &along {
        for w in list.windows(2) {
            let weight = 1.0 / (w[1].0 - w[0].0).max(0.5);
            links[w[0].1].push((w[1].1, weight));
            links[w[1].1].push((w[0].1, weight));
        }
    }

    solve(&mut y, &held, &links);
    let straight = y.clone();
    let mut stats = BridgeStats {
        chains: chains(&at, &bridges, graph),
        crossings: crossings.len(),
        ..BridgeStats::default()
    };
    for &(v, road) in &crossings {
        let clearance = y[v] - road;
        stats.min_clearance = Some(stats.min_clearance.map_or(clearance, |m| m.min(clearance)));
    }
    // Hold each crossing that is too low at the clearance, until none is.
    for _ in 0..crossings.len() {
        let mut raised = false;
        for &(v, road) in &crossings {
            if !held[v] && y[v] < road + CLEARANCE - 1e-6 {
                (held[v], y[v], raised) = (true, road + CLEARANCE, true);
                stats.raised += 1;
                stats.max_raise = stats.max_raise.max(y[v] - straight[v]);
            }
        }
        if !raised {
            break;
        }
        solve(&mut y, &held, &links);
    }

    for (&n, &v) in &vertex {
        graph.nodes[n as usize].pos.y = y[v];
    }
    for (&s, list) in bridges.iter().zip(&along) {
        let mut u = starts[s];
        for k in 0..heights[s].len() {
            if k > 0 {
                u += centers[s][k - 1].distance(centers[s][k]);
            }
            let i = list.partition_point(|p| p.0 <= u).clamp(1, list.len() - 1);
            let ((u0, v0), (u1, v1)) = (list[i - 1], list[i]);
            let t = ((u - u0) / (u1 - u0).max(1e-9)).clamp(0.0, 1.0);
            heights[s][k] = y[v0] + (y[v1] - y[v0]) * t;
        }
    }
    stats
}

/// Settles every free point at the weighted mean of its neighbours,
/// over-relaxed so long chains settle quickly.
fn solve(y: &mut [f64], held: &[bool], links: &[Vec<(usize, f64)>]) {
    for _ in 0..20_000 {
        let mut moved = 0.0f64;
        for v in 0..y.len() {
            if held[v] || links[v].is_empty() {
                continue;
            }
            let (sum, weight) = links[v].iter().fold((0.0, 0.0), |(sum, weight), &(u, w)| {
                (sum + w * y[u], weight + w)
            });
            let step = 1.8 * (sum / weight - y[v]);
            y[v] += step;
            moved = moved.max(step.abs());
        }
        if moved < 1e-6 {
            break;
        }
    }
}

/// Where bridge segment `s` crosses roads that are not bridges: meters along
/// its trimmed centerline, and the road's height there.
fn roads_under(
    s: usize,
    graph: &RoadGraph,
    centers: &[Vec<DVec2>],
    heights: &[Vec<f64>],
) -> Vec<(f64, f64)> {
    let bounds = |c: &[DVec2]| {
        c.iter()
            .fold((DVec2::INFINITY, DVec2::NEG_INFINITY), |(lo, hi), &p| {
                (lo.min(p), hi.max(p))
            })
    };
    let (lo, hi) = bounds(&centers[s]);
    let mut found = Vec::new();
    for r in 0..centers.len() {
        let (rlo, rhi) = bounds(&centers[r]);
        if graph.segments[r].bridge || (lo.cmpgt(rhi) | rlo.cmpgt(hi)).any() {
            continue;
        }
        let mut u = 0.0;
        for k in 0..centers[s].len().saturating_sub(1) {
            let (a, b) = (centers[s][k], centers[s][k + 1]);
            for j in 0..centers[r].len().saturating_sub(1) {
                if let Some((t, v)) = intersect(a, b, centers[r][j], centers[r][j + 1]) {
                    let road = heights[r][j] + (heights[r][j + 1] - heights[r][j]) * v;
                    found.push((u + a.distance(b) * t, road));
                }
            }
            u += a.distance(b);
        }
    }
    found
}

/// How many groups of bridge segments share nodes.
fn chains(at: &BTreeMap<u32, Vec<usize>>, bridges: &[usize], graph: &RoadGraph) -> usize {
    let mut seen = vec![false; graph.segments.len()];
    let mut count = 0;
    for &start in bridges {
        if seen[start] {
            continue;
        }
        count += 1;
        let mut stack = vec![start];
        seen[start] = true;
        while let Some(s) = stack.pop() {
            for n in [graph.segments[s].from, graph.segments[s].to] {
                for &next in &at[&n] {
                    if !seen[next] {
                        seen[next] = true;
                        stack.push(next);
                    }
                }
            }
        }
    }
    count
}

/// Where segments `a`–`b` and `c`–`d` cross: the fraction along each. Each
/// range leaves out its far end, so a crossing at a shared point counts once.
fn intersect(a: DVec2, b: DVec2, c: DVec2, d: DVec2) -> Option<(f64, f64)> {
    let (r, s) = (b - a, d - c);
    let denom = r.perp_dot(s);
    if denom.abs() < 1e-12 {
        return None;
    }
    let t = (c - a).perp_dot(s) / denom;
    let u = (c - a).perp_dot(r) / denom;
    ((0.0..1.0).contains(&t) && (0.0..1.0).contains(&u)).then_some((t, u))
}
