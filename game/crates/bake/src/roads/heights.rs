//! Road heights: the smoothed ground, straight decks for bridges, raised
//! where they pass too low over another road, no grade steeper than its
//! road's limit, and every change of grade eased out.
//!
//! Bare-earth elevation keeps the embankments, so where a bridge meets other
//! roads or ends, the ground is already at deck level.

use std::collections::{HashMap, HashSet};

use glam::{DVec2, DVec3};
use pitstop_map::graph::{Control, RoadClass, RoadGraph, SegId, Segment};
use pitstop_map::ground::inside;
use pitstop_map::street::DECK;

use super::bridges::{
    beside_joint, bounds, crossings, intersect, overlap, tops, BridgeStats, Crossing, HEADROOM,
};
use super::shoulders::freeway;
use super::{ends_at, geom, SMOOTHING, STEP};
use crate::sources::Dem;

/// The road a ramp leaves or joins keeps the ramp at its own height until
/// their pavement is this far apart.
const APART: f64 = 1.0;
/// Roads side by side on the ground differ by less than this in height
/// before they are drawn level.
const LEVEL: f64 = 2.0;
/// How far apart in height they may still be then, and how often along a road
/// that is seen to, m.
const SLACK: f64 = 0.03;
const BESIDE: f64 = 4.0;
/// They need not be within this of where one passes over the other, m along
/// both.
const PARTS: f64 = 150.0;
/// How hard that holds them: harder than a road is to bend, but it gives way to
/// the rules for grades, bends and headroom.
const YIELD: f64 = 10.0;

/// The steepest a road is built. A ramp from one street to another goes up
/// and down as they do.
fn steepest(graph: &RoadGraph, s: &Segment) -> f64 {
    let street = |n: u32| {
        let arms = &graph.nodes[n as usize].segments;
        let class = |&s: &SegId| graph.segments[s as usize].class;
        !arms.iter().map(class).all(freeway)
    };
    match s.class {
        RoadClass::Motorway => 0.05,
        RoadClass::Ramp if !street(s.from) || !street(s.to) => 0.07,
        _ => 0.08,
    }
}

/// The most a road's grade changes by each meter. At 70 mph a car leaves the
/// ground at 0.01.
fn sharpest(class: RoadClass) -> f64 {
    match class {
        RoadClass::Motorway => 0.003,
        RoadClass::Ramp => 0.006,
        _ => 0.008,
    }
}

/// The most a street's grade changes at a point as it follows the ground.
const BEND: f64 = 0.03;

/// The steepest a deck or a ramp meets the level pavement of an intersection.
const LAND: f64 = 0.05;

/// Meters over which a change of grade is eased out, each way.
fn easing(class: RoadClass) -> f64 {
    match class {
        RoadClass::Motorway => 35.0,
        RoadClass::Ramp => 22.0,
        _ => 10.0,
    }
}

/// What heights are worked out from, by segment unless it says otherwise.
pub struct Plan<'a> {
    pub dem: &'a Dem,
    /// Middle lines from node to node, and how much of each is cut away
    /// at its ends to leave `centers`.
    pub lines: &'a [Vec<DVec2>],
    pub trims: &'a [[f64; 2]],
    pub centers: &'a [Vec<DVec2>],
    /// 0 on the ground, higher for bridges over bridges.
    pub levels: &'a [i32],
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
    bends: Vec<Bend>,
}

/// How much the grade changes at a point: the sum of the heights of the points
/// around it, each times its part.
struct Bend {
    parts: Vec<(usize, f64)>,
    /// Half the way between the points around it.
    length: f64,
    /// How hard it is to bend.
    stiff: f64,
    /// The most the grade may change by each meter.
    sharpest: f64,
    /// The bend it lies still with.
    rest: f64,
}

/// The least and most that the sum of the heights of some points, each times
/// its part, may be, and how hard that holds them.
struct Limit {
    parts: Vec<(usize, f64)>,
    range: (f64, f64),
    /// How many of the points, from the first, give way to it.
    give: usize,
    force: f64,
    /// The hardest it may push: a rule goes as far as it must.
    most: f64,
}

/// Sets the heights of `graph`'s nodes and the `heights` along its segments'
/// centers, given those of the ground there, meeting at each node.
pub fn grade(graph: &mut RoadGraph, plan: &Plan, heights: &mut [Vec<f64>]) -> BridgeStats {
    let mut net = Net::new(graph, plan);
    let ground = net.ground(graph, plan, heights);
    // Up to the top of the embankment at each end of a bridge.
    let mut goal = ground.clone();
    for (n, top) in tops(graph, plan) {
        goal[n] = goal[n].max(top);
    }
    net.rest(graph, &ground);

    let mut limits = Vec::new();
    for (row, segment) in net.rows.iter().zip(&graph.segments) {
        for w in row.windows(2) {
            let ((u0, a), (u1, b)) = (w[0], w[1]);
            let most = steepest(graph, segment) * apart(u0, u1);
            limits.push(Limit {
                parts: vec![(a, -1.0), (b, 1.0)],
                range: (-most, most),
                give: 2,
                force: 0.0,
                most: f64::INFINITY,
            });
        }
    }
    for bend in net.bends.iter().filter(|b| b.sharpest.is_finite()) {
        let parts = bend.parts.iter().map(|&(v, part)| (v, part * bend.length));
        let most = bend.sharpest * bend.length.powi(2);
        limits.push(Limit {
            parts: parts.collect(),
            range: (-most, most),
            give: 3,
            force: 0.0,
            most: f64::INFINITY,
        });
    }
    // An intersection is level across, so a deck or a ramp comes to it gently.
    for (n, node) in graph.nodes.iter().enumerate() {
        let ends = ends_at(&graph.segments, n as u32, &node.segments);
        if plan.through[n].is_some() || ends.len() < 3 {
            continue;
        }
        for &(s, at_to) in ends.iter().filter(|e| built(&graph.segments[e.0 as usize])) {
            let (a, b) = net.end(s as usize, at_to);
            let most = LAND * apart(a.0, b.0);
            limits.push(Limit {
                parts: vec![(a.1, -1.0), (b.1, 1.0)],
                range: (-most, most),
                give: 2,
                force: 0.0,
                most: f64::INFINITY,
            });
        }
    }
    let mut y = goal.clone();
    net.settle(&mut y, &goal, &mut limits);
    let before = y.clone();

    // Each deck clear of the roads below.
    let crossings = crossings(graph, plan);
    let clear = HEADROOM + DECK;
    let above = |y: &[f64], c: &Crossing, &(u, v): &(f64, f64)| {
        net.at(y, c.over, u) - net.at(y, c.under, v)
    };
    let over: HashSet<usize> = crossings.iter().map(|c| c.over).collect();
    for c in &crossings {
        for &(u, v) in &c.spots {
            let mut parts = net.beside(c.over, u).to_vec();
            parts.extend(net.beside(c.under, v).map(|(v, part)| (v, -part)));
            limits.push(Limit {
                parts,
                // The pieces of a road cut a little off its crests.
                range: (clear + 0.12, f64::INFINITY),
                // A street stays on the ground, and so does its bridge over
                // a creek.
                give: if laid(&graph.segments[c.under]) || over.contains(&c.under) {
                    4
                } else {
                    2
                },
                force: 0.0,
                most: f64::INFINITY,
            });
        }
    }
    net.settle(&mut y, &goal, &mut limits);
    // Then roads level where their pavement lies side by side.
    net.level(graph, plan, &y, &crossings, &mut limits);
    net.settle(&mut y, &goal, &mut limits);

    let mut stats = BridgeStats {
        crossings: crossings.len(),
        ..BridgeStats::default()
    };
    for c in &crossings {
        for spot in &c.spots {
            let free = above(&y, c, spot) - DECK;
            stats.headroom = Some(stats.headroom.map_or(free, |m| m.min(free)));
        }
        let up = net.at(&y, c.over, c.spots[0].0) - net.at(&before, c.over, c.spots[0].0);
        stats.raised += usize::from(up > 0.05);
        stats.max_raise = stats.max_raise.max(up);
    }

    for (n, node) in graph.nodes.iter_mut().enumerate() {
        node.pos.y = y[n];
    }
    let moved: Vec<f64> = y.iter().zip(&ground).map(|(y, g)| y - g).collect();
    for (s, segment) in graph.segments.iter().enumerate() {
        let own = built(segment);
        let mut u = plan.trims[s][0];
        for (k, h) in heights[s].iter_mut().enumerate() {
            if k > 0 {
                u += plan.centers[s][k - 1].distance(plan.centers[s][k]);
            }
            *h = if own {
                net.at(&y, s, u)
            } else {
                *h + net.at(&moved, s, u)
            };
        }
    }
    stats
}

/// Whether a segment is a freeway or ramp whose heights are worked out here
/// from the ground up.
fn laid(s: &Segment) -> bool {
    freeway(s.class) && s.oneway
}

/// Whether a road stands on what was built for it, and not on the ground.
fn built(s: &Segment) -> bool {
    s.bridge || laid(s)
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
        let mut heard = Vec::new();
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
                let ((a, _), (b, v)) = net.end(s as usize, at_to);
                net.hears[n].push((v, apart(a, b)));
            }
            heard.push(ends);
        }

        for (s, segment) in graph.segments.iter().enumerate() {
            for w in 1..net.rows[s].len() - 1 {
                let [(u0, a), (u1, v), (u2, b)] = [w - 1, w, w + 1].map(|i| net.rows[s][i]);
                let around = [(a, apart(u0, u1)), (b, apart(u1, u2))];
                net.bend(v, &around, segment.class);
            }
        }
        for (n, ends) in heard.iter().enumerate() {
            if ends.len() > 1 {
                let around = net.hears[n].clone();
                // The gentlest of them.
                let class = (ends.iter())
                    .map(|end| graph.segments[end.0 as usize].class)
                    .max_by(|a, b| easing(*a).total_cmp(&easing(*b)))
                    .unwrap();
                net.bend(n, &around, class);
            }
        }
        net
    }

    /// Adds the bend at point `v` between those `around` it, on a road of `class`.
    fn bend(&mut self, v: usize, around: &[(usize, f64)], class: RoadClass) {
        let length = around.iter().map(|a| a.1).sum::<f64>() / 2.0;
        let mut parts = vec![(v, -around.iter().map(|a| 1.0 / a.1).sum::<f64>())];
        parts.extend(around.iter().map(|&(w, far)| (w, 1.0 / far)));
        self.bends.push(Bend {
            parts,
            length,
            stiff: easing(class).powi(4) / length,
            sharpest: if around.len() == 2 {
                sharpest(class)
            } else {
                f64::INFINITY
            },
            rest: 0.0,
        });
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

    /// Holds roads level with one another while their pavement overlaps, as
    /// where one has just left the other; the heights so far, `y`, tell those
    /// from roads passing over or under.
    fn level(
        &self,
        graph: &RoadGraph,
        plan: &Plan,
        y: &[f64],
        crossings: &[Crossing],
        limits: &mut Vec<Limit>,
    ) {
        // Roads that cross, or whose next pieces do, part near there to do so.
        // The piece that crosses at `u` and those next to it: where on each the
        // crossing is nearest, and how far it still is from there.
        let near = |s: usize, u: f64| {
            let segment = &graph.segments[s];
            let mut found = vec![(s, u, 0.0)];
            for (n, way) in [
                (segment.from, u),
                (segment.to, geom::length(&plan.lines[s]) - u),
            ] {
                for (o, to) in ends_at(&graph.segments, n, &graph.nodes[n as usize].segments) {
                    let end = if to {
                        geom::length(&plan.lines[o as usize])
                    } else {
                        0.0
                    };
                    found.push((o as usize, end, way));
                }
            }
            found
        };
        let mut crossed: HashMap<[usize; 2], Vec<[(f64, f64); 2]>> = HashMap::new();
        for c in crossings {
            let (u, v) = c.spots[0];
            for (a, u, to_a) in near(c.over, u) {
                for (b, v, to_b) in near(c.under, v) {
                    let (a_at, b_at) = ((u, to_a), (v, to_b));
                    crossed.entry([a, b]).or_default().push([a_at, b_at]);
                    crossed.entry([b, a]).or_default().push([b_at, a_at]);
                }
            }
        }
        // Whether `s` at `u` and `o` at `v` are both that near a crossing by road.
        let parts = |s: usize, u: f64, o: usize, v: f64| {
            let near = |x: f64, (at, way): (f64, f64)| way + (x - at).abs() < PARTS;
            (crossed.get(&[s, o]).into_iter().flatten()).any(|c| near(u, c[0]) && near(v, c[1]))
        };

        let segments = &graph.segments;
        let half = |s: usize| f64::from(segments[s].width) / 2.0;
        let boxes: Vec<_> = (plan.lines.iter().enumerate())
            .map(|(s, l)| {
                let [lo, hi] = bounds(l);
                [lo - half(s), hi + half(s)]
            })
            .collect();
        // Where the pavement of a road begins and ends along its line, with that
        // of the joint where it only goes on as another piece.
        let paved = |s: usize| {
            let on = |n: u32| ends_at(segments, n, &graph.nodes[n as usize].segments).len() == 2;
            let [from, to] = plan.trims[s];
            (
                if on(segments[s].from) { 0.0 } else { from },
                geom::length(&plan.lines[s]) - if on(segments[s].to) { 0.0 } else { to },
            )
        };
        // All of them give way, but for roads that pass over or under.
        let mut hold = |parts: Vec<(usize, f64)>| {
            if sum(&parts, y).abs() <= LEVEL {
                limits.push(Limit {
                    give: parts.len(),
                    parts,
                    range: (-SLACK, SLACK),
                    force: 0.0,
                    most: YIELD,
                });
            }
        };
        for s in 0..segments.len() {
            let others: Vec<usize> = (0..segments.len())
                .filter(|&o| o != s && overlap(boxes[s], boxes[o]))
                .filter(|&o| laid(&segments[s]) || !laid(&segments[o]))
                .collect();
            let (from, to) = paved(s);
            let steps = ((to - from) / BESIDE).ceil().max(1.0);
            for k in 0..=steps as usize {
                let u = from + (to - from) * k as f64 / steps;
                let (p, d) = geom::at(&plan.lines[s], u);
                for &o in &others {
                    let line = &plan.lines[o];
                    let (v, far) = geom::project(line, p);
                    let (from, to) = paved(o);
                    if far < half(s) + half(o)
                        && v > from
                        && v < to
                        && geom::at(line, v).1.dot(d).abs() > 0.5
                        && !parts(s, u, o, v)
                    {
                        let mut parts = self.beside(s, u).to_vec();
                        parts.extend(self.beside(o, v).map(|(w, part)| (w, -part)));
                        hold(parts);
                    }
                }
            }
        }
        // And with the pavement of an intersection they run into or past, as long
        // as it is no farther from them than a corner is rounded.
        for (n, node) in graph.nodes.iter().enumerate() {
            let street =
                plan.through[n].is_none() && ends_at(segments, n as u32, &node.segments).len() > 2;
            if !street || node.outline.is_empty() {
                continue;
            }
            let area = bounds(&node.outline);
            for s in (0..segments.len()).filter(|&s| overlap(area, boxes[s])) {
                let steps = (geom::length(&plan.lines[s]) / BESIDE).ceil() * 2.0;
                for k in 0..=steps as usize {
                    let u = geom::length(&plan.lines[s]) * k as f64 / steps;
                    let (p, d) = geom::at(&plan.lines[s], u);
                    let side = geom::right(d) * (half(s) + 2.0);
                    if [p, p - side, p + side]
                        .iter()
                        .any(|&p| inside(&node.outline, p))
                    {
                        let mut parts = self.beside(s, u).to_vec();
                        parts.push((n, -1.0));
                        hold(parts);
                    }
                }
            }
        }
    }

    /// The point at one end of segment `s`, and the next one in.
    fn end(&self, s: usize, at_to: bool) -> ((f64, usize), (f64, usize)) {
        let row = &self.rows[s];
        if at_to {
            (row[row.len() - 1], row[row.len() - 2])
        } else {
            (row[0], row[1])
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

    /// Lets a street lie still with the bends of the ground `y`, so only what is
    /// added to it is eased, but for those sharper than a street has.
    fn rest(&mut self, graph: &RoadGraph, y: &[f64]) {
        for (v, bend) in self.bends.iter_mut().map(|b| (b.parts[0].0, b)) {
            let mut on: Vec<SegId> = match self.owner[v] {
                Some(s) => vec![s as SegId],
                None => graph.nodes[v].segments.clone(),
            };
            on.retain(|&s| !built(&graph.segments[s as usize]));
            if !on.is_empty() {
                bend.rest = sum(&bend.parts, y).clamp(-BEND, BEND);
            }
        }
    }

    /// Lets the heights `y` settle like springy strips that weigh towards
    /// `goal`, held within `limits`.
    fn settle(&self, y: &mut [f64], goal: &[f64], limits: &mut [Limit]) {
        /// How hard a limit pushes back for each meter past it.
        const PUSH: f64 = 300.0;
        let mut bent: Vec<f64> = self
            .bends
            .iter()
            .map(|b| sum(&b.parts, y) - b.rest)
            .collect();
        let mut held: Vec<f64> = limits.iter().map(|l| sum(&l.parts, y)).collect();
        // The bends and the limits each point has a part in, and how much it
        // takes to move it: as if every limit held, so no step goes too far.
        let (mut bends, mut holds) = (vec![Vec::new(); y.len()], vec![Vec::new(); y.len()]);
        let mass: Vec<f64> = (self.hears.iter())
            .map(|h| h.iter().map(|h| h.1).sum::<f64>() / 2.0)
            .collect();
        let mut weight = mass.clone();
        for (i, bend) in self.bends.iter().enumerate() {
            for &(v, part) in &bend.parts {
                bends[v].push((i, part));
                weight[v] += bend.stiff * part * part;
            }
        }
        for (i, limit) in limits.iter().enumerate() {
            for (k, &(v, part)) in limit.parts.iter().enumerate() {
                let push = if k < limit.give { PUSH * part } else { 0.0 };
                holds[v].push((i, part, push));
                weight[v] += push * part;
            }
        }
        for round in 1..=20_000 {
            let mut moved = 0.0f64;
            for v in 0..y.len() {
                if mass[v] == 0.0 {
                    continue;
                }
                let mut push = mass[v] * (goal[v] - y[v]);
                for &(i, part) in &bends[v] {
                    push -= self.bends[i].stiff * part * bent[i];
                }
                for &(i, _, part) in &holds[v] {
                    push += part * limits[i].give_way(held[i]);
                }
                let step = 1.6 * push / weight[v];
                moved = moved.max(step.abs());
                y[v] += step;
                for &(i, part) in &bends[v] {
                    bent[i] += part * step;
                }
                for &(i, part, _) in &holds[v] {
                    held[i] += part * step;
                }
            }
            if round % 20 == 0 {
                let mut past = 0.0f64;
                for (limit, &held) in limits.iter_mut().zip(&held) {
                    limit.force = limit.give_way(held);
                    if limit.force.abs() < limit.most {
                        past = past.max(limit.range.0 - held).max(held - limit.range.1);
                    }
                }
                if moved < 1e-4 && past < 0.01 {
                    break;
                }
            }
        }
    }
}

impl Limit {
    /// How far the sum `held` still has to move, with what it took so far to
    /// hold it within the limit.
    fn give_way(&self, held: f64) -> f64 {
        let up = self.force + self.range.0 - held;
        let down = self.force + self.range.1 - held;
        (up.max(0.0) + down.min(0.0)).clamp(-self.most, self.most)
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

/// What is wrong with the heights of a finished graph: freeways and ramps too
/// steep, or bent so sharply that a car leaves the ground at 70 mph, steps
/// where they meet or lie side by side, and decks too low over other roads.
pub fn breaches(graph: &RoadGraph) -> Vec<String> {
    let mut found = Vec::new();
    let flat = |p: DVec3| DVec2::new(p.x, p.z);
    let run = |a: DVec3, b: DVec3| flat(a).distance(flat(b));
    for s in graph.segments.iter().filter(|s| freeway(s.class)) {
        let pieces = || s.centerline.windows(2).filter(|w| run(w[0], w[1]) > 2.0);
        let grades: Vec<(f64, f64)> = pieces()
            .map(|w| (run(w[0], w[1]), (w[1].y - w[0].y) / run(w[0], w[1])))
            .collect();
        let steep = grades.iter().fold(0.0, |most: f64, g| most.max(g.1.abs()));
        let bent = (grades.windows(2))
            .map(|w| 2.0 * (w[1].1 - w[0].1).abs() / (w[0].0 + w[1].0))
            .fold(0.0, f64::max);
        let at = flat(s.centerline[0]);
        if steep > steepest(graph, s) + 0.01 {
            found.push(format!(
                "way {} at {at:.0} climbs {:.1}%",
                s.way_id,
                100.0 * steep
            ));
        }
        if bent > 0.01 {
            found.push(format!(
                "way {} at {at:.0} bends by {bent:.4} a meter",
                s.way_id
            ));
        }
    }
    for c in &graph.connections {
        let [from, to] = [c.from, c.to].map(|l| &graph.lanes[l as usize]);
        let arms = &graph.nodes[c.node as usize].segments;
        let street = arms
            .iter()
            .any(|&s| !freeway(graph.segments[s as usize].class));
        let (a, b) = (from.path[from.path.len() - 1], to.path[0]);
        if !street && (a.y - b.y).abs() > 0.05 + 0.1 * run(a, b) {
            found.push(format!("a step of {:.2} m at {:.0}", b.y - a.y, flat(a)));
        }
    }
    // The pavement of a junction is part of the roads there.
    let line = |s: &Segment| -> Vec<DVec3> {
        let end = |n: u32| graph.nodes[n as usize].pos;
        let mut line = vec![end(s.from)];
        line.extend(&s.centerline);
        line.push(end(s.to));
        line
    };
    let lines: Vec<Vec<DVec3>> = graph.segments.iter().map(line).collect();
    let boxes: Vec<_> = (lines.iter())
        .map(|l| bounds(&l.iter().map(|&p| flat(p)).collect::<Vec<_>>()))
        .collect();
    // The most two pavements side by side differ by in height, short of
    // `LEVEL`: past that one passes over the other.
    let laid = |&(_, s): &(usize, &Segment)| laid(s);
    for (i, a) in graph.segments.iter().enumerate().filter(laid) {
        for (j, b) in graph.segments.iter().enumerate().filter(laid) {
            if i <= j || !overlap(boxes[i], boxes[j]) {
                continue;
            }
            let touch = f64::from(a.width + b.width) / 2.0;
            let steps = a.centerline.iter().flat_map(|&p| {
                b.centerline.windows(2).filter_map(move |w| {
                    let d = flat(w[1] - w[0]);
                    let t = flat(p - w[0]).dot(d) / d.length_squared();
                    let q = w[0].lerp(w[1], t);
                    ((0.0..=1.0).contains(&t) && run(p, q) < touch)
                        .then_some((p, (p.y - q.y).abs()))
                })
            });
            let worst = steps
                .filter(|s| s.1 < LEVEL)
                .max_by(|a, b| a.1.total_cmp(&b.1));
            if let Some((p, step)) = worst.filter(|s| s.1 > 0.25) {
                found.push(format!(
                    "ways {} and {} lie {step:.2} m apart in height at {:.0}",
                    a.way_id,
                    b.way_id,
                    flat(p)
                ));
            }
        }
    }
    for (over, a) in graph.segments.iter().enumerate().filter(|(_, s)| s.bridge) {
        for (under, b) in graph.segments.iter().enumerate() {
            if (b.bridge && under <= over) || !overlap(boxes[over], boxes[under]) {
                continue;
            }
            for p in lines[over].windows(2) {
                for q in lines[under].windows(2) {
                    let ends = [p[0], p[1], q[0], q[1]].map(flat);
                    let Some((s, t)) = intersect(ends[0], ends[1], ends[2], ends[3]) else {
                        continue;
                    };
                    let (up, low) = (p[0].lerp(p[1], s), q[0].lerp(q[1], t));
                    let (at, free) = (flat(up), (up.y - low.y).abs() - DECK);
                    if free < HEADROOM && !beside_joint(graph, over, under, at) {
                        found.push(format!(
                            "{free:.2} m free between ways {} and {} at {at:.0}",
                            a.way_id, b.way_id
                        ));
                    }
                }
            }
        }
    }
    found
}
