//! Checks on a built graph, shared by the fixture tests and the real-data run.

use std::collections::VecDeque;

use glam::{DVec2, DVec3};
use pitstop_map::graph::{Control, LaneKind, RoadGraph, Turn};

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

/// Drive lanes shorter than `min` meters.
pub fn short_drive_lanes(g: &RoadGraph, min: f32) -> usize {
    g.lanes
        .iter()
        .filter(|l| l.kind == LaneKind::Drive && l.length < min)
        .count()
}

/// Pairs of nodes less than `max` meters apart with a drive lane between them.
pub fn close_joined_nodes(g: &RoadGraph, max: f64) -> usize {
    let mut pairs: Vec<(u32, u32)> = g
        .segments
        .iter()
        .filter(|s| s.from != s.to)
        .filter(|s| {
            s.lanes_fwd
                .iter()
                .chain(&s.lanes_back)
                .any(|&l| g.lanes[l as usize].kind == LaneKind::Drive)
        })
        .filter(|s| {
            let (a, b) = (g.nodes[s.from as usize].pos, g.nodes[s.to as usize].pos);
            flat(a).distance(flat(b)) < max
        })
        .map(|s| (s.from.min(s.to), s.from.max(s.to)))
        .collect();
    pairs.sort_unstable();
    pairs.dedup();
    pairs.len()
}

/// Signed angle from `a` to `b`, positive turning right.
fn angle(a: DVec2, b: DVec2) -> f64 {
    a.perp_dot(b).atan2(a.dot(b))
}

/// Direction at the end of the lane a connection leaves, and at the start of
/// the lane it joins, over their last and first 3 m.
fn ends(g: &RoadGraph, c: u32) -> (DVec2, DVec2) {
    let conn = &g.connections[c as usize];
    let step = |p: &[DVec3]| {
        let p: Vec<DVec2> = p.iter().map(|&q| flat(q)).collect();
        (geom::at(&p, 3.0).0 - p[0]).normalize_or_zero()
    };
    let p: Vec<DVec3> = g.lanes[conn.from as usize]
        .path
        .iter()
        .rev()
        .map(|&p| -p)
        .collect();
    (step(&p), step(&g.lanes[conn.to as usize].path))
}

/// Connections whose path at some point heads back against both the lane
/// it leaves and the lane it joins.
pub fn hooks(g: &RoadGraph) -> Vec<u32> {
    (0..g.connections.len() as u32)
        .filter(|&c| {
            let (din, dout) = ends(g, c);
            g.connections[c as usize].path.windows(2).any(|w| {
                let d = flat(w[1] - w[0]).normalize_or_zero();
                d.dot(din) < -0.1 && d.dot(dout) < -0.1
            })
        })
        .collect()
}

/// `Straight` connections whose lanes differ in direction by more than `max` degrees.
pub fn bent_straights(g: &RoadGraph, max: f64) -> Vec<u32> {
    (0..g.connections.len() as u32)
        .filter(|&c| g.connections[c as usize].turn == pitstop_map::graph::Turn::Straight)
        .filter(|&c| {
            let (din, dout) = ends(g, c);
            angle(din, dout).abs() > max.to_radians()
        })
        .collect()
}

/// `Straight` connections at nodes where only two segment ends meet that move
/// sideways more than half a meter, faster than a 3.6 m lane over 20 m: a
/// lane jump rather than a taper.
pub fn lane_jumps(g: &RoadGraph) -> Vec<u32> {
    (0..g.connections.len() as u32)
        .filter(|&c| {
            let conn = &g.connections[c as usize];
            let node = conn.node;
            let ends = super::ends_at(&g.segments, node, &g.nodes[node as usize].segments);
            // Measured across the mean direction, so a lane following a bend does not count.
            let (din, dout) = self::ends(g, c);
            let side = (din + dout)
                .normalize_or_zero()
                .perp_dot(flat(conn.path[conn.path.len() - 1] - conn.path[0]));
            ends.len() == 2
                && conn.turn == pitstop_map::graph::Turn::Straight
                && side.abs() > 0.5
                && side.abs() > f64::from(conn.length) * 0.18
        })
        .collect()
}

/// Connections with a stop on a lane shorter than `min` meters.
pub fn cramped_stops(g: &RoadGraph, min: f32) -> Vec<u32> {
    (0..g.connections.len() as u32)
        .filter(|&c| {
            let conn = &g.connections[c as usize];
            conn.stop && g.lanes[conn.from as usize].length < min
        })
        .collect()
}

/// Points standing inside a drive lane, and inside a parking lane, of the
/// segments `keep` picks.
pub fn inside_lanes(
    g: &RoadGraph,
    points: &[DVec2],
    keep: impl Fn(&pitstop_map::graph::Segment) -> bool,
) -> (Vec<usize>, Vec<usize>) {
    const CELL: f64 = 20.0;
    let cell = |p: DVec2| ((p.x / CELL).floor() as i32, (p.y / CELL).floor() as i32);
    let mut grid: std::collections::HashMap<(i32, i32), Vec<usize>> = Default::default();
    for (i, &p) in points.iter().enumerate() {
        grid.entry(cell(p)).or_default().push(i);
    }
    let mut kind: Vec<Option<LaneKind>> = vec![None; points.len()];
    for lane in g
        .lanes
        .iter()
        .filter(|l| keep(&g.segments[l.segment as usize]))
    {
        let half = f64::from(lane.width) / 2.0;
        for w in lane.path.windows(2) {
            let (a, b) = (flat(w[0]), flat(w[1]));
            let (lo, hi) = (cell(a.min(b) - half), cell(a.max(b) + half));
            for cx in lo.0..=hi.0 {
                for cy in lo.1..=hi.1 {
                    for &i in grid.get(&(cx, cy)).into_iter().flatten() {
                        let d = b - a;
                        let t = (points[i] - a).dot(d) / d.length_squared().max(1e-12);
                        if (0.0..=1.0).contains(&t) && points[i].distance(a + d * t) < half {
                            // Drive lanes win over parking.
                            if kind[i] != Some(LaneKind::Drive) {
                                kind[i] = Some(lane.kind);
                            }
                        }
                    }
                }
            }
        }
    }
    let of = |k: LaneKind| (0..points.len()).filter(|&i| kind[i] == Some(k)).collect();
    (of(LaneKind::Drive), of(LaneKind::Parking))
}

/// Bridge segments with a piece of centerline steeper than `max`, and the steepest.
pub fn steep_bridges(g: &RoadGraph, max: f64) -> (usize, f64) {
    let grades: Vec<f64> = g
        .segments
        .iter()
        .filter(|s| s.bridge)
        .map(|s| {
            s.centerline
                .windows(2)
                .filter_map(|w| {
                    let run = flat(w[1] - w[0]).length();
                    (run > 1.0).then(|| (w[1].y - w[0].y).abs() / run)
                })
                .fold(0.0, f64::max)
        })
        .collect();
    (
        grades.iter().filter(|&&x| x > max).count(),
        grades.iter().copied().fold(0.0, f64::max),
    )
}

/// Pairs of different nodes with connections whose paths cross.
pub fn crossing_node_pairs(g: &RoadGraph) -> usize {
    const CELL: f64 = 20.0;
    let paths: Vec<Vec<DVec2>> = g
        .connections
        .iter()
        .map(|c| c.path.iter().map(|&p| flat(p)).collect())
        .collect();
    let mut grid: std::collections::HashMap<(i32, i32), Vec<usize>> = Default::default();
    for (i, p) in paths.iter().enumerate() {
        let (lo, hi) = p
            .iter()
            .fold((p[0], p[0]), |(lo, hi), &q| (lo.min(q), hi.max(q)));
        for cx in (lo.x / CELL).floor() as i32..=(hi.x / CELL).floor() as i32 {
            for cy in (lo.y / CELL).floor() as i32..=(hi.y / CELL).floor() as i32 {
                grid.entry((cx, cy)).or_default().push(i);
            }
        }
    }
    let mut pairs = std::collections::HashSet::new();
    for list in grid.values() {
        for (k, &a) in list.iter().enumerate() {
            for &b in &list[k + 1..] {
                let (na, nb) = (g.connections[a].node, g.connections[b].node);
                if na == nb || pairs.contains(&(na.min(nb), na.max(nb))) {
                    continue;
                }
                let inner = |p: &[DVec2]| {
                    let l = geom::length(p);
                    geom::cut(p, 0.1f64.min(l / 4.0), l - 0.1f64.min(l / 4.0))
                };
                if geom::first_crossing(&inner(&paths[a]), &inner(&paths[b])).is_some() {
                    pairs.insert((na.min(nb), na.max(nb)));
                }
            }
        }
    }
    pairs.len()
}

/// Drive lanes that stop at a signal or stop sign, by where they end: at
/// least `back` meters before their road meets the intersection, closer,
/// or right at it.
pub fn stop_lines(g: &RoadGraph, back: f64) -> [usize; 3] {
    let mut out = [0; 3];
    for lane in g.lanes.iter().filter(|l| l.kind == LaneKind::Drive) {
        let segment = &g.segments[lane.segment as usize];
        let (node, end) = match lane.forward {
            true => (segment.to, segment.centerline[segment.centerline.len() - 1]),
            false => (segment.from, segment.centerline[0]),
        };
        let signal = matches!(g.nodes[node as usize].control, Control::Signal(_));
        if !signal
            && !lane
                .outgoing
                .iter()
                .any(|&c| g.connections[c as usize].stop)
        {
            continue;
        }
        let p = &lane.path;
        let into = flat(p[p.len() - 1] - p[p.len() - 2]).normalize_or_zero();
        let short = flat(end - p[p.len() - 1]).dot(into);
        out[if short > back - 0.1 {
            0
        } else if short > 0.5 {
            1
        } else {
            2
        }] += 1;
    }
    out
}

/// Signal phases whose yellow is shorter than a car at its road's limit
/// needs to stop, whose all red is shorter than it needs to clear a path
/// straight across, or whose green is under 8 s, as (signal, phase).
pub fn unsafe_timing(g: &RoadGraph) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    for (s, signal) in g.signals.iter().enumerate() {
        for (k, phase) in signal.phases.iter().enumerate() {
            let ok = phase.connections.iter().all(|&c| {
                let conn = &g.connections[c as usize];
                let lane = &g.lanes[conn.from as usize];
                let v = g.segments[lane.segment as usize].speed_limit;
                let across = (conn.length + 6.0) / v;
                phase.yellow >= (1.0 + v / 6.1).max(3.0) - 1e-3
                    && phase.all_red >= 1.0
                    && (conn.turn != Turn::Straight || phase.all_red >= across.min(3.0) - 1e-3)
            });
            if !ok || phase.green < 8.0 {
                out.push((s, k));
            }
        }
    }
    out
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
