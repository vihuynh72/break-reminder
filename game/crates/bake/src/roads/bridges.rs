//! Where bridges start, and where they cross the roads below.

use std::collections::BTreeMap;

use glam::DVec2;
use pitstop_map::graph::RoadGraph;

use super::heights::Plan;
use super::lanes::Layout;
use super::topology::Edge;
use super::ways::{self, Way};
use super::{ends_at, geom};

/// The least height free under a deck: California's 16 feet over a freeway.
pub const HEADROOM: f64 = 4.9;
/// How far back along the road up to a bridge the top of its embankment is
/// looked for, as a mapped bridge may end on the slope.
const APPROACH: f64 = 30.0;
/// Roads may run over one another this close to a node they share.
const JOINT: f64 = 60.0;

/// How far a deck goes on past the road below: over its walk and the slope up
/// to the deck, m.
const PAST: f64 = 10.0;
/// The most a bridge is lengthened at one end, and the least that is left of
/// the road it leads onto, m.
const LONGER: f64 = 24.0;
const LEFT: f64 = 10.0;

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

/// Moves the ends of bridges out along the roads they lead onto where they stop
/// close beside a road below, so the slope up to the deck stays off that road.
pub fn lengthen(edges: &mut [Edge], ways: &[Way], layouts: &[Layout]) {
    let level: Vec<i32> = (edges.iter())
        .map(|e| ways::level(ways[e.way].tags()))
        .collect();
    let half = |e: usize| f64::from(layouts[e].width()) / 2.0;
    let boxes: Vec<_> = edges.iter().map(|e| bounds(&e.points)).collect();
    let mut at: BTreeMap<i64, Vec<(usize, bool)>> = BTreeMap::new();
    for (e, edge) in edges.iter().enumerate() {
        at.entry(edge.from()).or_default().push((e, false));
        at.entry(edge.to()).or_default().push((e, true));
    }
    let mut id = *at.keys().next().unwrap_or(&0);
    for (key, ends) in at {
        let [(deck, deck_to), (on, on_to)] = match ends[..] {
            [a, b] if level[a.0] > 0 && level[b.0] == 0 => [a, b],
            [a, b] if level[b.0] > 0 && level[a.0] == 0 => [b, a],
            _ => continue,
        };
        let toward = |e: usize, flip: bool| {
            let mut line = edges[e].points.clone();
            if flip {
                line.reverse();
            }
            line
        };
        let (mut line, out) = (toward(deck, !deck_to), toward(on, on_to));
        let len = geom::length(&line);
        line.extend(&geom::cut(&out, 0.0, LONGER)[1..]);
        let [lo, hi] = bounds(&line);
        let near = [lo - LONGER, hi + LONGER];
        let mut more = 0.0f64;
        for (o, under) in edges.iter().enumerate() {
            if level[o] >= level[deck] || [deck, on].contains(&o) || !overlap(near, boxes[o]) {
                continue;
            }
            let Some((_, u, v)) = geom::first_crossing(&line, &under.points) else {
                continue;
            };
            if u > len || [under.from(), under.to()].contains(&key) {
                continue;
            }
            let (a, b) = (geom::at(&line, u).1, geom::at(&under.points, v).1);
            let across = half(o) + PAST + half(deck) * a.dot(b).abs();
            more = more.max(u + across / a.perp_dot(b).abs().max(0.3) - len);
        }
        let room = geom::length(&out) - LEFT;
        let more = more.min(LONGER).min(room);
        if more < 1.0 {
            continue;
        }

        // The node moves out with the end; the point it was at stays a bend.
        let mut keys = edges[on].osm.clone();
        if on_to {
            keys.reverse();
        }
        id -= 1;
        keys[0] = id;
        let mut gone = 0;
        let mut far = 0.0;
        while far < more {
            far += out[gone].distance(out[gone + 1]);
            gone += 1;
        }
        let end = geom::at(&out, more).0;
        let mut given: Vec<(DVec2, i64)> =
            (out[..gone].iter().copied().zip(keys.clone())).collect();
        given.push((end, key));
        let mut left: Vec<(DVec2, i64)> = vec![(end, key)];
        left.extend(
            out[gone..]
                .iter()
                .copied()
                .zip(keys[gone..].iter().copied()),
        );
        if on_to {
            left.reverse();
        }
        (edges[on].points, edges[on].osm) = left.into_iter().unzip();
        let edge = &mut edges[deck];
        if deck_to {
            edge.points.truncate(edge.points.len() - 1);
            edge.osm.truncate(edge.osm.len() - 1);
        } else {
            given.reverse();
        }
        let (points, osm): (Vec<DVec2>, Vec<i64>) = given.into_iter().unzip();
        if deck_to {
            edge.points.extend(points);
            edge.osm.extend(osm);
        } else {
            edge.points.splice(..1, points);
            edge.osm.splice(..1, osm);
        }
    }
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

/// Where each bridge crosses roads at lower levels, and the pavement of the
/// junctions they lead into.
pub fn crossings(graph: &RoadGraph, plan: &Plan) -> Vec<Crossing> {
    let lines = plan.lines;

    let boxes: Vec<_> = lines.iter().map(|l| bounds(l)).collect();

    let mut found = Vec::new();
    for over in (0..lines.len()).filter(|&s| plan.levels[s] > 0) {
        for under in 0..lines.len() {
            if plan.levels[under] >= plan.levels[over] || !overlap(boxes[over], boxes[under]) {
                continue;
            }
            let mut u = 0.0;
            for p in lines[over].windows(2) {
                let mut v = 0.0;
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
