//! Who goes when at each node: signals, stop signs and closures.

use std::collections::{HashMap, HashSet};

use glam::DVec2;
use pitstop_map::graph::{
    ConnId, Control, NodeId, Phase, RoadClass, RoadGraph, SegId, Signal, Turn,
};

use super::connections::{approaches, Approach};
use super::{geom, ways, Context};
use crate::sources::Osm;

/// A sign or signal on a road this close to a node applies to that node.
const REACH: f64 = 40.0;
/// Signals closer than this share one timing, like the halves of a divided road.
const GROUP: f64 = 60.0;
const YELLOW: f32 = 4.0;
/// Paths of connections closer than this touch: about a car's width.
const CLEAR: f64 = 2.3;
/// No phase is greener for less, however many a merged junction has.
const MIN_GREEN: f32 = 7.0;
const ALL_RED: f32 = 2.0;

/// The nodes and approaches an OpenStreetMap node with a sign applies to:
/// the node itself, or the end of the road it stands on that traffic reaches.
fn targets(
    graph: &RoadGraph,
    ctx: &Context,
    osm: &Osm,
    id: i64,
    direction_key: &str,
) -> Vec<(NodeId, Option<(SegId, bool)>)> {
    if let Some(&n) = ctx.node_of.get(&id) {
        return vec![(n, None)];
    }
    let tags = &osm.nodes[&id].tags;
    let mut out = Vec::new();
    for &(s, at) in ctx.along.get(&id).into_iter().flatten() {
        let seg = &graph.segments[s as usize];
        let len = ctx.lengths[s as usize];
        let reversed = ctx.ways.get(&seg.way_id).is_some_and(|w| w.reversed);
        let at_to = match tags.get(direction_key).map(String::as_str) {
            Some("forward") => !reversed,
            Some("backward") => reversed,
            _ => len - at < at,
        };
        let dist = if at_to { len - at } else { at };
        if dist <= REACH {
            out.push((if at_to { seg.to } else { seg.from }, Some((s, at_to))));
        }
    }
    out
}

pub fn assign(graph: &mut RoadGraph, ctx: &Context, osm: &Osm) {
    let mut signalized = HashSet::new();
    let mut stops: HashSet<(SegId, bool)> = HashSet::new();
    let mut all_way = HashSet::new();
    for (&id, node) in &osm.nodes {
        match node.tags.get("highway").map(String::as_str) {
            Some("traffic_signals") => {
                for (n, _) in targets(graph, ctx, osm, id, "traffic_signals:direction") {
                    signalized.insert(n);
                }
            }
            Some("stop") => {
                let all = node.tags.get("stop").is_some_and(|v| v == "all");
                for (n, approach) in targets(graph, ctx, osm, id, "direction") {
                    match approach {
                        Some(a) if !all => {
                            stops.insert(a);
                        }
                        _ => {
                            all_way.insert((n, all));
                        }
                    }
                }
            }
            _ => {}
        }
    }

    let mut by_node: Vec<Vec<ConnId>> = vec![Vec::new(); graph.nodes.len()];
    for (c, conn) in graph.connections.iter().enumerate() {
        by_node[conn.node as usize].push(c as ConnId);
    }
    let mut signals_at = Vec::new();
    for n in 0..graph.nodes.len() as NodeId {
        let apps = approaches(graph, ctx, n);
        if signalized.contains(&n) && apps.len() > 1 {
            signals_at.push(n);
            continue;
        }
        let entering: Vec<&Approach> = apps.iter().filter(|a| !a.lanes_in.is_empty()).collect();
        let rank = |a: &Approach| ways::rank(graph.segments[a.seg as usize].class);
        let top = apps.iter().map(rank).max().unwrap_or(0);
        let alike = apps.iter().all(|a| rank(a) == top);
        let mut stopped: Vec<(SegId, bool)> = entering
            .iter()
            .map(|a| (a.seg, a.at_to))
            .filter(|a| stops.contains(a))
            .collect();
        // A sign on the node itself: all-way when tagged so or when the roads are
        // alike, else it stops the smaller roads.
        if all_way.contains(&(n, true)) || all_way.contains(&(n, false)) && alike {
            stopped = entering.iter().map(|a| (a.seg, a.at_to)).collect();
        } else if all_way.contains(&(n, false)) {
            stopped.extend(
                entering
                    .iter()
                    .filter(|a| rank(a) < top)
                    .map(|a| (a.seg, a.at_to)),
            );
        }
        let stuck = entering
            .iter()
            .flat_map(|a| &a.lanes_in)
            .any(|&l| graph.lanes[l as usize].outgoing.is_empty());
        let control = if graph.nodes[n as usize].control == Control::Closure
            || stuck && apps.iter().all(|a| a.lanes_out.is_empty())
        {
            // The map edge, or one-way roads that end where a dropped road went on.
            Control::Closure
        } else if !stopped.is_empty() && stopped.len() >= entering.len() && entering.len() > 1 {
            Control::AllWayStop
        } else if !stopped.is_empty() {
            Control::Stop
        } else {
            Control::None
        };
        graph.nodes[n as usize].control = control;
        for &c in &by_node[n as usize] {
            let lane = &graph.lanes[graph.connections[c as usize].from as usize];
            // Forward lanes arrive at the segment's `to` end.
            if stopped.contains(&(lane.segment, lane.forward)) {
                graph.connections[c as usize].stop = true;
            }
        }
    }
    signals(graph, ctx, &by_node, signals_at);
}

/// Fixed-time signals. Nodes close together share cycle, axes and offset.
fn signals(graph: &mut RoadGraph, ctx: &Context, by_node: &[Vec<ConnId>], mut nodes: Vec<NodeId>) {
    nodes.sort_unstable();
    let positions: Vec<DVec2> = graph
        .nodes
        .iter()
        .map(|n| DVec2::new(n.pos.x, n.pos.z))
        .collect();
    let pos = |n: NodeId| positions[n as usize];
    // Groups by single linkage.
    let mut group: Vec<usize> = (0..nodes.len()).collect();
    fn root(g: &mut [usize], i: usize) -> usize {
        if g[i] != i {
            g[i] = root(g, g[i]);
        }
        g[i]
    }
    for i in 0..nodes.len() {
        for j in i + 1..nodes.len() {
            if pos(nodes[i]).distance(pos(nodes[j])) < GROUP {
                let (a, b) = (root(&mut group, i), root(&mut group, j));
                group[a] = b;
            }
        }
    }
    let mut groups: HashMap<usize, Vec<NodeId>> = HashMap::new();
    for i in 0..nodes.len() {
        let r = root(&mut group, i);
        groups.entry(r).or_default().push(nodes[i]);
    }
    let mut groups: Vec<Vec<NodeId>> = groups.into_values().collect();
    groups.sort();

    for members in groups {
        let apps: Vec<(NodeId, Approach)> = members
            .iter()
            .flat_map(|&n| approaches(graph, ctx, n).into_iter().map(move |a| (n, a)))
            .filter(|(_, a)| !a.lanes_in.is_empty())
            .collect();
        let class = |a: &Approach| graph.segments[a.seg as usize].class;
        let minor = apps
            .iter()
            .all(|(_, a)| matches!(class(a), RoadClass::Residential | RoadClass::Collector));
        // The main axis follows the biggest road.
        let main = apps
            .iter()
            .max_by_key(|(_, a)| (ways::rank(class(a)), a.lanes_in.len()))
            .map(|(_, a)| a.dir_in)
            .unwrap_or(DVec2::X);
        let on_main = |a: &Approach| a.dir_in.dot(main).abs() >= std::f64::consts::FRAC_1_SQRT_2;
        let wide = |axis: bool| {
            apps.iter()
                .any(|(_, a)| on_main(a) == axis && a.lanes_in.len() >= 2)
        };
        let protected = wide(true) && wide(false);
        let cycle = if minor { 60.0 } else { 90.0 };

        // Units that get green together: each approach, or with protected
        // lefts each approach's lefts and the rest apart.
        let mut units: Vec<(bool, bool, NodeId, Vec<ConnId>)> = Vec::new();
        for (n, a) in &apps {
            let from_here: Vec<ConnId> = by_node[*n as usize]
                .iter()
                .copied()
                .filter(|&c| a.lanes_in.contains(&graph.connections[c as usize].from))
                .collect();
            let left = |c: &ConnId| {
                matches!(
                    graph.connections[*c as usize].turn,
                    Turn::Left | Turn::UTurn
                )
            };
            // A one-lane approach turns left with the rest, or a car waiting
            // to turn would hold up those behind it through their green.
            if protected && a.lanes_in.len() > 1 {
                units.push((
                    on_main(a),
                    true,
                    *n,
                    from_here.iter().copied().filter(left).collect(),
                ));
                units.push((
                    on_main(a),
                    false,
                    *n,
                    from_here.iter().copied().filter(|c| !left(c)).collect(),
                ));
            } else {
                units.push((on_main(a), false, *n, from_here));
            }
        }
        units.retain(|u| !u.3.is_empty());
        // Main axis first, lefts before the rest; each unit joins the first
        // phase of its kind it crosses nothing in, else starts a new one.
        units.sort_by_key(|u| (!u.0, !u.1));
        let mut phases: Vec<(bool, bool, Vec<usize>)> = Vec::new();
        for (i, u) in units.iter().enumerate() {
            let fits = |members: &[usize]| {
                members.iter().all(|&m| {
                    units[m].2 != u.2
                        || !units[m]
                            .3
                            .iter()
                            .any(|&a| u.3.iter().any(|&b| conflict(graph, a, b)))
                })
            };
            match phases
                .iter_mut()
                .find(|p| p.0 == u.0 && p.1 == u.1 && fits(&p.2))
            {
                Some(p) => p.2.push(i),
                None => phases.push((u.0, u.1, vec![i])),
            }
        }
        let share = |lefts: bool| if lefts { 1.0 } else { 2.0 };
        let total: f32 = phases.iter().map(|p| share(p.1)).sum();
        let centre = members.iter().map(|&n| pos(n)).sum::<DVec2>() / members.len() as f64;
        let offset = (((centre.x * 12.9898 + centre.y * 78.233).sin() * 43758.5453).rem_euclid(1.0)
            * cycle as f64) as f32;
        for &n in &members {
            let phases = phases
                .iter()
                .map(|(_, lefts, members)| {
                    let span = (cycle * share(*lefts) / total).max(MIN_GREEN + YELLOW + ALL_RED);
                    let connections = members
                        .iter()
                        .filter(|&&m| units[m].2 == n)
                        .flat_map(|&m| units[m].3.iter().copied())
                        .collect();
                    Phase {
                        green: span - YELLOW - ALL_RED,
                        yellow: YELLOW,
                        all_red: ALL_RED,
                        connections,
                    }
                })
                .collect();
            graph.signals.push(Signal {
                node: n,
                phases,
                offset,
            });
            graph.nodes[n as usize].control = Control::Signal((graph.signals.len() - 1) as u32);
        }
    }
}

/// Two connections at one node cross or end in the same lane, and neither
/// gives way to the other; lanes of one approach merging at a lane drop take
/// turns instead.
pub(crate) fn conflict(g: &RoadGraph, a: ConnId, b: ConnId) -> bool {
    let (ca, cb) = (&g.connections[a as usize], &g.connections[b as usize]);
    let (la, lb) = (&g.lanes[ca.from as usize], &g.lanes[cb.from as usize]);
    if la.segment == lb.segment && la.forward == lb.forward
        || ca.yields_to.contains(&b)
        || cb.yields_to.contains(&a)
    {
        return false;
    }
    let inner = |c: &pitstop_map::graph::Connection| -> Vec<DVec2> {
        let p: Vec<DVec2> = c.path.iter().map(|q| DVec2::new(q.x, q.z)).collect();
        let l = geom::length(&p);
        let e = 0.5f64.min(l / 4.0);
        geom::cut(&p, e, l - e)
    };
    let (pa, pb) = (inner(ca), inner(cb));
    // Paths that pass closer than a car's width touch even where they do not cross.
    let near = geom::resample(&pa, 0.5)
        .into_iter()
        .any(|p| geom::project(&pb, p).1 < CLEAR);
    ca.to == cb.to || near || geom::first_crossing(&pa, &pb).is_some()
}
