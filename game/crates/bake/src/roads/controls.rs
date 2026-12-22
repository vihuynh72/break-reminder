//! Who goes when at each node: signals, stop signs and closures.

use std::collections::{HashMap, HashSet};

use glam::DVec2;
use pitstop_map::graph::{
    path_length, ConnId, Control, LaneId, NodeId, RoadClass, RoadGraph, SegId, Turn,
};
use pitstop_map::street;

use super::connections::{approaches, Approach};
use super::{ends_at, geom, timing, ways, Context};
use crate::sources::Osm;

/// A sign or signal on a road this close to a node applies to that node.
const REACH: f64 = 40.0;
/// Signals closer than this share one timing, like the halves of a divided road.
const GROUP: f64 = 60.0;
/// Paths of connections closer than this touch: about a car's width.
const CLEAR: f64 = 2.3;

/// Movements that get green together: on the main axis, left turns alone,
/// at which node, which connections, and from which approach.
type Unit = (bool, bool, NodeId, Vec<ConnId>, usize);

/// Whether only freeways and ramps meet at node `n`, so nothing there stops.
fn freeway(graph: &RoadGraph, n: NodeId) -> bool {
    graph.nodes[n as usize].segments.iter().all(|&s| {
        matches!(
            graph.segments[s as usize].class,
            RoadClass::Motorway | RoadClass::Ramp
        )
    })
}

/// The nodes and approaches an OpenStreetMap node with a sign applies to:
/// the node itself, or the end of the road it stands on that traffic reaches.
/// One on a ramp or a freeway applies only to the street the ramp ends at.
fn targets(
    graph: &RoadGraph,
    ctx: &Context,
    osm: &Osm,
    id: i64,
    direction_key: &str,
) -> Vec<(NodeId, Option<(SegId, bool)>)> {
    if let Some(&n) = ctx.node_of.get(&id) {
        if !freeway(graph, n) {
            return vec![(n, None)];
        }
        return ends_at(&graph.segments, n, &graph.nodes[n as usize].segments)
            .into_iter()
            .filter(|&(s, at_to)| {
                let ahead = &graph.segments[s as usize];
                !at_to
                    && ahead.oneway
                    && ctx.lengths[s as usize] <= REACH
                    && !freeway(graph, ahead.to)
            })
            .map(|(s, _)| (graph.segments[s as usize].to, Some((s, true))))
            .collect();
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
        let n = if at_to { seg.to } else { seg.from };
        if dist <= REACH && !freeway(graph, n) {
            out.push((n, Some((s, at_to))));
        }
    }
    out
}

/// The map's signals, by the nodes they control, and its stop signs, by the
/// approaches they stop or by their node and whether they stop every way.
struct Signs {
    signalized: HashSet<NodeId>,
    stops: HashSet<(SegId, bool)>,
    all_way: HashSet<(NodeId, bool)>,
}

fn signs(graph: &RoadGraph, ctx: &Context, osm: &Osm) -> Signs {
    let mut signs = Signs {
        signalized: HashSet::new(),
        stops: HashSet::new(),
        all_way: HashSet::new(),
    };
    for (&id, node) in &osm.nodes {
        match node.tags.get("highway").map(String::as_str) {
            // A ramp meter paces the ramp's cars; it is no junction's signal.
            Some("traffic_signals")
                if !node
                    .tags
                    .get("traffic_signals")
                    .is_some_and(|v| v.starts_with("ramp")) =>
            {
                for (n, _) in targets(graph, ctx, osm, id, "traffic_signals:direction") {
                    signs.signalized.insert(n);
                }
            }
            Some("stop") => {
                let all = node.tags.get("stop").is_some_and(|v| v == "all");
                for (n, approach) in targets(graph, ctx, osm, id, "direction") {
                    match approach {
                        Some(a) if !all => {
                            signs.stops.insert(a);
                        }
                        _ => {
                            signs.all_way.insert((n, all));
                        }
                    }
                }
            }
            _ => {}
        }
    }
    signs
}

/// The approaches into node `n` that stop at a line: all of them at a
/// signal, else those with a stop sign. The flag says it has a signal.
fn stopped(
    graph: &RoadGraph,
    signs: &Signs,
    n: NodeId,
    apps: &[Approach],
) -> (bool, Vec<(SegId, bool)>) {
    let entering: Vec<&Approach> = apps.iter().filter(|a| !a.lanes_in.is_empty()).collect();
    let every = || entering.iter().map(|a| (a.seg, a.at_to)).collect();
    if signs.signalized.contains(&n) && apps.len() > 1 {
        return (true, every());
    }
    let rank = |a: &Approach| ways::rank(graph.segments[a.seg as usize].class);
    let top = apps.iter().map(rank).max().unwrap_or(0);
    let alike = apps.iter().all(|a| rank(a) == top);
    let all_way = &signs.all_way;
    // A sign on the node itself: all-way when tagged so or when the roads are
    // alike, else it stops the smaller roads.
    if all_way.contains(&(n, true)) || all_way.contains(&(n, false)) && alike {
        return (false, every());
    }
    let mut stopped: Vec<(SegId, bool)> = entering
        .iter()
        .map(|a| (a.seg, a.at_to))
        .filter(|a| signs.stops.contains(a))
        .collect();
    if all_way.contains(&(n, false)) {
        stopped.extend(
            entering
                .iter()
                .filter(|a| rank(a) < top)
                .map(|a| (a.seg, a.at_to)),
        );
    }
    (false, stopped)
}

/// Meters a stop line stands back from where a road meets its intersection.
const STOP_BACK: f64 = street::CROSSWALK + street::STOP_GAP;
/// Lane a stop line leaves at least, for a car to wait on.
const STOP_KEEP: f64 = 6.0;

/// Ends the lanes into signals and stop signs at their stop line, short of
/// the crosswalk, where they are long enough.
pub fn stop_lines(graph: &mut RoadGraph, ctx: &Context, osm: &Osm) {
    let signs = signs(graph, ctx, osm);
    for n in 0..graph.nodes.len() as NodeId {
        if graph.nodes[n as usize].control == Control::Closure {
            continue;
        }
        let apps = approaches(graph, ctx, n);
        for (s, at_to) in stopped(graph, &signs, n, &apps).1 {
            let segment = &graph.segments[s as usize];
            let side = if at_to {
                segment.lanes_fwd.clone()
            } else {
                segment.lanes_back.clone()
            };
            for l in side {
                let lane = &mut graph.lanes[l as usize];
                let back = STOP_BACK.min(f64::from(lane.length) - STOP_KEEP);
                if back > 0.0 {
                    lane.path = geom::shorten(&lane.path, back);
                    lane.length = path_length(&lane.path);
                }
            }
        }
    }
}

pub fn assign(graph: &mut RoadGraph, ctx: &Context, osm: &Osm) {
    let signs = signs(graph, ctx, osm);
    let mut by_node: Vec<Vec<ConnId>> = vec![Vec::new(); graph.nodes.len()];
    for (c, conn) in graph.connections.iter().enumerate() {
        by_node[conn.node as usize].push(c as ConnId);
    }
    let mut signals_at = Vec::new();
    for n in 0..graph.nodes.len() as NodeId {
        let apps = approaches(graph, ctx, n);
        let (signal, stopped) = stopped(graph, &signs, n, &apps);
        if signal {
            signals_at.push(n);
            continue;
        }
        let entering: Vec<&Approach> = apps.iter().filter(|a| !a.lanes_in.is_empty()).collect();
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

    let mut plans = Vec::new();
    for members in groups {
        let apps: Vec<(NodeId, Approach)> = members
            .iter()
            .flat_map(|&n| approaches(graph, ctx, n).into_iter().map(move |a| (n, a)))
            .filter(|(_, a)| !a.lanes_in.is_empty())
            .collect();
        let seg = |a: &Approach| &graph.segments[a.seg as usize];
        // The main axis follows the biggest road.
        let main = apps
            .iter()
            .max_by_key(|(_, a)| (ways::rank(seg(a).class), a.lanes_in.len()))
            .map(|(_, a)| a.dir_in)
            .unwrap_or(DVec2::X);
        let on_main = |a: &Approach| a.dir_in.dot(main).abs() >= std::f64::consts::FRAC_1_SQRT_2;
        let left = |c: &ConnId| {
            matches!(
                graph.connections[*c as usize].turn,
                Turn::Left | Turn::UTurn
            )
        };
        let from = |n: NodeId, a: &Approach| -> Vec<ConnId> {
            by_node[n as usize]
                .iter()
                .copied()
                .filter(|&c| a.lanes_in.contains(&graph.connections[c as usize].from))
                .collect()
        };
        let outgoing = |l: &LaneId| &graph.lanes[*l as usize].outgoing;
        // Lanes that only turn left, and lanes going straight on.
        let turning = |a: &Approach| {
            let only = |l: &&LaneId| !outgoing(l).is_empty() && outgoing(l).iter().all(left);
            a.lanes_in.iter().filter(only).count()
        };
        let through = |a: &Approach| {
            let straight = |c: &ConnId| graph.connections[*c as usize].turn == Turn::Straight;
            let any = |l: &&LaneId| outgoing(l).iter().any(straight);
            a.lanes_in.iter().filter(any).count()
        };
        // A left turn gets its own phase only from its own lanes, and where
        // gaps in the oncoming traffic are scarce: two turn lanes, three
        // oncoming lanes, or oncoming traffic at 45 mph.
        let protect = |n: NodeId, a: &Approach| {
            let turn = turning(a);
            apps.iter()
                .filter(|(m, b)| *m == n && b.dir_in.dot(a.dir_in) < -0.7 && through(b) > 0)
                .any(|(_, b)| {
                    turn >= 2
                        || turn == 1 && (through(b) >= 3 || seg(b).speed_limit >= timing::FAST)
                })
        };

        // Units that get green together: each approach, or with protected
        // lefts each approach's lefts and the rest apart.
        let mut units: Vec<Unit> = Vec::new();
        for (i, (n, a)) in apps.iter().enumerate() {
            let all = from(*n, a);
            if protect(*n, a) {
                let (lefts, rest) = all.into_iter().partition(left);
                units.push((on_main(a), true, *n, lefts, i));
                units.push((on_main(a), false, *n, rest, i));
            } else {
                units.push((on_main(a), false, *n, all, i));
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
        // What each phase needs: yellow for its fastest approach, all red
        // to clear its paths straight across (any path where none goes
        // straight), and green for the queue in its longest lane to clear.
        let mut drafts = Vec::new();
        for (_, _, ids) in &phases {
            let conns: Vec<ConnId> = ids.iter().flat_map(|&m| units[m].3.clone()).collect();
            let at = |c: &ConnId| &graph.connections[*c as usize];
            let lane = |c: &ConnId| &graph.lanes[at(c).from as usize];
            let speed = |c: &ConnId| graph.segments[lane(c).segment as usize].speed_limit;
            let yellow = conns.iter().map(|c| timing::yellow(speed(c)));
            let straight = conns.iter().any(|c| at(c).turn == Turn::Straight);
            let all_red = conns
                .iter()
                .filter(|c| !straight || at(c).turn == Turn::Straight)
                .map(|c| timing::all_red(at(c).length, speed(c)));
            let (yellow, all_red) = (yellow.fold(0.0, f32::max), all_red.fold(0.0, f32::max));
            let storage = conns.iter().map(|c| lane(c).length).fold(0.0, f32::max);
            let min_green = timing::queue_clears(storage);
            // Traffic going straight on loads a lane as its road does; a
            // lane that only turns carries a share of that.
            let load = ids
                .iter()
                .map(
                    |&m| match units[m].3.iter().any(|c| at(c).turn == Turn::Straight) {
                        true => timing::load(seg(&apps[units[m].4].1).class),
                        false => timing::TURN_LOAD,
                    },
                )
                .fold(0.0, f32::max);
            drafts.push(timing::Draft {
                connections: conns,
                yellow,
                all_red,
                min_green,
                load,
            });
        }
        // A left that gives way in its phase goes on into the phase after,
        // or starts in the one before, where it crosses nothing, so a turn
        // that found no gap in the oncoming traffic still gets its turn.
        let n = drafts.len();
        let at = |c: &ConnId| &graph.connections[*c as usize];
        let waiting: Vec<(usize, ConnId)> = drafts
            .iter()
            .enumerate()
            .flat_map(|(k, d)| d.connections.iter().map(move |&c| (k, c)))
            .filter(|(_, c)| at(c).turn == Turn::Left && !at(c).yields_to.is_empty())
            .collect();
        for (k, c) in waiting {
            let free = |j: &usize| {
                *j != k
                    && !drafts[*j].connections.contains(&c)
                    && drafts[*j]
                        .connections
                        .iter()
                        .all(|&o| !conflict(graph, c, o))
            };
            if let Some(j) = [(k + 1) % n, (k + n - 1) % n].into_iter().find(free) {
                let lane = &graph.lanes[at(&c).from as usize];
                let speed = graph.segments[lane.segment as usize].speed_limit;
                // It ends with that phase, so that phase's yellow suits it.
                drafts[j].yellow = drafts[j].yellow.max(timing::yellow(speed));
                drafts[j].connections.push(c);
            }
        }
        // The crosswalk beside an axis stays lit through its phases going
        // straight on, one after another; the first adds what they lack.
        for axis in [true, false] {
            let ours: Vec<usize> = (0..phases.len())
                .filter(|&k| phases[k].0 == axis && !phases[k].1)
                .collect();
            let Some((&last, before)) = ours.split_last() else {
                continue;
            };
            let crossing = apps
                .iter()
                .filter(|(_, b)| on_main(b) != axis)
                .map(|(_, b)| seg(b).width)
                .fold(0.0, f32::max);
            let lit = drafts[last].min_green
                + before
                    .iter()
                    .map(|&k| drafts[k].min_green + drafts[k].yellow + drafts[k].all_red)
                    .sum::<f32>();
            drafts[ours[0]].min_green += (timing::walk(crossing) - lit).max(0.0);
        }
        let centre = members.iter().map(|&n| pos(n)).sum::<DVec2>() / members.len() as f64;
        plans.push(timing::Plan {
            members,
            phases: drafts,
            centre,
        });
    }
    timing::time(graph, plans);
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
