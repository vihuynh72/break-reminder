//! Heights of freeways and ramps: the smoothed ground, the same for both where
//! their pavement touches.

use glam::DVec2;
use pitstop_map::graph::{Control, RoadGraph, SegId, Segment};

use super::shoulders::freeway;
use super::{ends_at, geom, SMOOTHING, STEP};
use crate::sources::Dem;

/// The road a ramp leaves or joins keeps the ramp at its own height until
/// their pavement is this far apart.
const APART: f64 = 1.0;

/// What heights are worked out from, by segment unless it says otherwise.
pub struct Plan<'a> {
    pub dem: &'a Dem,
    /// Middle lines from node to node, and how much of each is cut away
    /// at its ends to leave `centers`.
    pub lines: &'a [Vec<DVec2>],
    pub trims: &'a [[f64; 2]],
    pub centers: &'a [Vec<DVec2>],
    /// By node, at joints of freeways and ramps: the roads in and out that
    /// run straight through.
    pub through: &'a [Option<[SegId; 2]>],
}

/// Points along the roads, `STEP` meters apart or less, one to each node
/// first. A ramp shares the freeway's points while their pavement touches.
#[derive(Default)]
struct Net {
    /// Each segment's points: meters along its line, and the point.
    rows: Vec<Vec<(f64, usize)>>,
    /// The segment each point was made for.
    owner: Vec<Option<usize>>,
    /// The points along the road from each point that shape its height, and
    /// how far they are.
    hears: Vec<Vec<(usize, f64)>>,
}

/// Sets the heights of `graph`'s nodes and the `heights` along its segments'
/// centers, given those of the ground there, meeting at each node.
pub fn grade(graph: &mut RoadGraph, plan: &Plan, heights: &mut [Vec<f64>]) {
    let net = Net::new(graph, plan);
    let y = net.ground(graph, plan, heights);
    for (n, node) in graph.nodes.iter_mut().enumerate() {
        node.pos.y = y[n];
    }
    for (s, segment) in graph.segments.iter().enumerate() {
        if !laid(segment) {
            continue;
        }
        let mut u = plan.trims[s][0];
        for (k, h) in heights[s].iter_mut().enumerate() {
            if k > 0 {
                u += plan.centers[s][k - 1].distance(plan.centers[s][k]);
            }
            *h = net.at(&y, s, u);
        }
    }
}

/// Whether a segment is a freeway or ramp whose heights are worked out here
/// from the ground up.
fn laid(s: &Segment) -> bool {
    freeway(s.class) && s.oneway
}

impl Net {
    fn new(graph: &RoadGraph, plan: &Plan) -> Net {
        let (nodes, segments) = (graph.nodes.len(), graph.segments.len());
        let mut net = Net {
            rows: vec![Vec::new(); segments],
            owner: vec![None; nodes],
            ..Net::default()
        };
        // Freeways first, then the ramps beside those already done.
        let mut left: Vec<usize> = (0..segments).collect();
        while !left.is_empty() {
            let count = left.len();
            let ready = |net: &Net, s: usize| {
                [false, true]
                    .iter()
                    .all(|&to| beside(graph, plan, s, to).is_none_or(|m| !net.rows[m].is_empty()))
            };
            left.retain(|&s| {
                let ready = ready(&net, s);
                if ready {
                    net.lay(graph, plan, s, true);
                }
                !ready
            });
            if left.len() == count {
                // Ramps beside one another in a ring.
                net.lay(graph, plan, left.remove(0), false);
            }
        }

        let points = net.owner.len();
        net.hears = vec![Vec::new(); points];
        for s in 0..segments {
            for w in net.rows[s].windows(2) {
                let ((u0, a), (u1, b)) = (w[0], w[1]);
                let far = apart(u0, u1);
                for (v, other) in [(a, b), (b, a)] {
                    if net.owner[v] == Some(s) {
                        net.hears[v].push((other, far));
                    }
                }
            }
        }
        // A node goes by the roads straight through it, or by its streets.
        for (n, node) in graph.nodes.iter().enumerate() {
            let mut ends = ends_at(&graph.segments, n as u32, &node.segments);
            let street = ends
                .iter()
                .any(|&(s, _)| !laid(&graph.segments[s as usize]));
            ends.retain(|&(s, at_to)| match plan.through[n] {
                Some(through) => through[usize::from(!at_to)] == s,
                None => !street || !laid(&graph.segments[s as usize]),
            });
            for &(s, at_to) in &ends {
                let row = &net.rows[s as usize];
                let ((a, _), (b, v)) = if at_to {
                    (row[row.len() - 1], row[row.len() - 2])
                } else {
                    (row[0], row[1])
                };
                net.hears[n].push((v, apart(a, b)));
            }
        }
        net
    }

    fn point(&mut self, owner: usize) -> usize {
        self.owner.push(Some(owner));
        self.owner.len() - 1
    }

    /// Lays the points of segment `s`: at each end the node's, or the
    /// freeway's while the ramp runs beside it.
    fn lay(&mut self, graph: &RoadGraph, plan: &Plan, s: usize, ramps: bool) {
        let segment = &graph.segments[s];
        let len = geom::length(&plan.lines[s]);
        let mut ends = [Vec::new(), Vec::new()];
        for (end, at_to) in ends.iter_mut().zip([false, true]) {
            let n = if at_to { segment.to } else { segment.from } as usize;
            let cut = if plan.through[n].is_some() {
                0.0
            } else {
                plan.trims[s][usize::from(at_to)].min(len * 0.49)
            };
            end.push((cut, n));
            if ramps {
                self.along(graph, plan, s, at_to, end);
            }
        }
        let [mut row, end] = ends;
        let (u0, u1) = (row[row.len() - 1].0, len - end[end.len() - 1].0);
        let n = ((u1 - u0) / STEP).ceil().max(1.0) as usize;
        for k in 1..n {
            let v = self.point(s);
            row.push((u0 + (u1 - u0) * k as f64 / n as f64, v));
        }
        row.extend(end.iter().rev().map(|&(u, v)| (len - u, v)));
        self.rows[s] = row;
    }

    /// Adds to `row` the points at the end of ramp `s`, from the joint out,
    /// that go by the freeway beside it.
    fn along(
        &mut self,
        graph: &RoadGraph,
        plan: &Plan,
        s: usize,
        at_to: bool,
        row: &mut Vec<(f64, usize)>,
    ) {
        let Some(mut main) = beside(graph, plan, s, at_to) else {
            return;
        };
        let mut line = plan.lines[s].clone();
        if at_to {
            line.reverse();
        }
        let len = geom::length(&line);
        let other = beside(graph, plan, s, !at_to).is_some();
        let most = len * if other { 0.45 } else { 0.7 };
        for _ in 0..20 {
            let mut points = self.rows[main].clone();
            if at_to {
                points.reverse();
            }
            let touch =
                f64::from(graph.segments[main].width + graph.segments[s].width) / 2.0 + APART;
            for &(m, v) in points.iter().skip(1) {
                let (u, far) = geom::project(&line, geom::at(&plan.lines[main], m).0);
                if far > touch || u > most {
                    return;
                }
                if u > row[row.len() - 1].0 + 1.0 {
                    row.push((u, v));
                }
            }
            let segment = &graph.segments[main];
            let n = if at_to { segment.from } else { segment.to };
            match plan.through[n as usize] {
                Some(t) if t[usize::from(at_to)] as usize == main => {
                    main = t[usize::from(!at_to)] as usize;
                }
                _ => return,
            }
            if self.rows[main].is_empty() {
                return;
            }
        }
    }

    /// The heights `y` at `u` meters along segment `s`.
    fn at(&self, y: &[f64], s: usize, u: f64) -> f64 {
        sum(&self.beside(s, u), y)
    }

    /// The two points either side of `u` meters along segment `s`, and the part
    /// each has in the height there.
    fn beside(&self, s: usize, u: f64) -> [(usize, f64); 2] {
        let row = &self.rows[s];
        let i = row.partition_point(|p| p.0 <= u).clamp(1, row.len() - 1);
        let ((u0, a), (u1, b)) = (row[i - 1], row[i]);
        let t = ((u - u0) / (u1 - u0).max(1e-9)).clamp(0.0, 1.0);
        [(a, 1.0 - t), (b, t)]
    }

    /// The heights to start from: streets as they meet the ground, freeways
    /// along the smoothed ground, and bridges straight between their ends.
    fn ground(&self, graph: &RoadGraph, plan: &Plan, heights: &[Vec<f64>]) -> Vec<f64> {
        let mut y = vec![f64::NAN; self.owner.len()];
        let mut at_node = vec![(0.0, 0.0); graph.nodes.len()];
        for (s, segment) in graph.segments.iter().enumerate() {
            let row = &self.rows[s];
            if segment.bridge {
                continue;
            }
            let along: Vec<f64> = if laid(segment) {
                let points: Vec<DVec2> = (row.iter())
                    .map(|&(u, _)| geom::at(&plan.lines[s], u).0)
                    .collect();
                geom::smooth_heights(plan.dem, &points, SMOOTHING)
            } else {
                let mut from = vec![plan.trims[s][0]];
                for w in plan.centers[s].windows(2) {
                    from.push(from[from.len() - 1] + w[0].distance(w[1]));
                }
                let h = |u: f64| {
                    let i = from.partition_point(|&f| f <= u).clamp(1, from.len() - 1);
                    let t = (u - from[i - 1]) / (from[i] - from[i - 1]).max(1e-9);
                    heights[s][i - 1] + (heights[s][i] - heights[s][i - 1]) * t.clamp(0.0, 1.0)
                };
                row.iter().map(|&(u, _)| h(u)).collect()
            };
            for (&(_, v), &h) in row.iter().zip(&along) {
                if self.owner[v] == Some(s) {
                    y[v] = h;
                }
            }
            for (n, to, h) in [
                (segment.from, false, along[0]),
                (segment.to, true, along[along.len() - 1]),
            ] {
                let goes_by = match plan.through[n as usize] {
                    Some(t) => t[usize::from(!to)] as usize == s,
                    None => true,
                };
                if goes_by {
                    // A street's ends all meet at one height already.
                    let weight = if laid(segment) { 1.0 } else { 1e6 };
                    let m = &mut at_node[n as usize];
                    *m = (m.0 + h * weight, m.1 + weight);
                }
            }
        }
        let mut free = vec![false; y.len()];
        for (n, node) in graph.nodes.iter().enumerate() {
            let (sum, weight) = at_node[n];
            let ends = ends_at(&graph.segments, n as u32, &node.segments).len();
            free[n] = weight == 0.0 && (ends > 1 || node.control == Control::Closure);
            y[n] = if weight > 0.0 {
                sum / weight
            } else {
                geom::height(plan.dem, DVec2::new(node.pos.x, node.pos.z))
            };
        }
        for v in graph.nodes.len()..y.len() {
            free[v] = y[v].is_nan();
            if free[v] {
                y[v] = 0.0;
            }
        }
        // Bridges settle straight between the points that stand still.
        relax(&mut y, |v, y| {
            if !free[v] || self.hears[v].is_empty() {
                return None;
            }
            let heard = self.hears[v]
                .iter()
                .map(|&(w, far)| (y[w] / far, 1.0 / far));
            let (sum, weight) = heard.fold((0.0, 0.0), |s, h| (s.0 + h.0, s.1 + h.1));
            Some(sum / weight)
        });
        y
    }
}

/// The sum of the heights `y` of some points, each times its part.
fn sum(parts: &[(usize, f64)], y: &[f64]) -> f64 {
    parts.iter().map(|&(v, part)| part * y[v]).sum()
}

/// Moves each point to where `settle` says, over and over until none moves.
fn relax(y: &mut [f64], settle: impl Fn(usize, &[f64]) -> Option<f64>) {
    for _ in 0..20_000 {
        let mut moved = 0.0f64;
        for v in 0..y.len() {
            if let Some(to) = settle(v, y) {
                moved = moved.max((to - y[v]).abs());
                y[v] += 1.5 * (to - y[v]);
            }
        }
        if moved < 1e-5 {
            break;
        }
    }
}

/// Meters between two points of a road, never so few that a hair's difference
/// in height counts as a slope.
fn apart(a: f64, b: f64) -> f64 {
    (a - b).abs().max(0.5)
}

/// The road that ramp `s` runs beside at one of its ends, if any.
fn beside(graph: &RoadGraph, plan: &Plan, s: usize, at_to: bool) -> Option<usize> {
    let segment = &graph.segments[s];
    let n = if at_to { segment.to } else { segment.from };
    let main = plan.through[n as usize]?[usize::from(!at_to)] as usize;
    (main != s).then_some(main)
}
