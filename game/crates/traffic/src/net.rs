//! The road graph with the lookups drivers need: lengths along paths,
//! points on them, speed limits, and where a car's box sits.

use crate::freeway::{bend, is_freeway, Freeway};
use crate::rush::Rush;
use crate::vehicle::{Blinker, Driver, Edge, Vehicle};
use glam::{DVec2, DVec3};
use pitstop_map::graph::{
    path_length, ConnId, Lane, LaneId, LaneKind, RoadClass, RoadGraph, SegId, Turn,
};
use std::sync::Arc;

/// Roads further apart in height than this pass over one another, m.
pub(crate) const LEVEL: f64 = 3.5;
/// How long a freeway must run on for cars to take it off the map, m.
const FAR_END: f64 = 800.0;
/// Two lanes closer than this have no room for two cars side by side, m, and
/// lie on one another if they are so for this long, m.
const ABREAST: f64 = 1.9;
const MEETING: f64 = 5.0;
/// Where two roads fork or merge their lanes lie side by side this long, m.
const FORKING: f64 = 60.0;
/// More road than this is not emptied for it, m.
const LOST: f32 = 1200.0;
/// Sideways acceleration drivers accept in a turn, m/s².
pub(crate) const TURN_ACCEL: f64 = 3.0;

/// The road graph with the lookups the drivers need.
pub(crate) struct Net {
    pub g: Arc<RoadGraph>,
    /// Running length along each edge's path, by `key`.
    cum: Vec<Vec<f64>>,
    /// Comfortable speed through each connection.
    pub v_turn: Vec<f64>,
    /// The lanes that end at each node.
    pub node_in: Vec<Vec<LaneId>>,
    /// The connections that lead into each lane.
    pub into: Vec<Vec<ConnId>>,
    /// Lanes from which every way on ends in a dead end, such as a one-way
    /// road leaving the map.
    pub doomed: Vec<bool>,
    /// Connections whose line has no room to wait before it (see
    /// `signals::inner`).
    pub inner: Vec<bool>,
    /// Connections at the same node whose cars could touch.
    pub conflicts: Vec<Vec<ConnId>>,
    /// How far along each of those a car's rear must be before it is clear of
    /// this one.
    pub cleared: Vec<Vec<f64>>,
    /// How far along a connection a car's rear is out of the way of everyone.
    pub leave: Vec<f64>,
    /// Connections from the same lane, with how far along them a car's rear
    /// must be before it is clear of this one.
    pub siblings: Vec<Vec<(ConnId, f64)>>,
    /// Lanes whose waiting cars each connection's path passes too close to
    /// (see `signals::Brushes`), and the same by lane.
    pub brushes: Vec<Vec<(LaneId, f64, f64)>>,
    pub brushed_by: Vec<Vec<(ConnId, f64, f64)>>,
    /// How far before its end a car waits on each lane: clear of every path
    /// that brushes it and of a lane merging alongside, as far as the lane
    /// leaves room.
    pub back: Vec<f64>,
    pub freeway: Freeway,
    /// Connections cars must take turns on: something crosses them or has
    /// priority over them.
    pub busy: Vec<bool>,
    pub rush: Rush,
    /// Lanes that stay empty (see `close`).
    pub closed: Vec<bool>,
    /// Connections shut for now (see `TrafficSim::shut`).
    pub shut: Vec<bool>,
    /// Lanes whose only ways on are U-turns, such as one side of a dead-end
    /// street, which drivers do not choose to enter.
    pub pocket: Vec<bool>,
}

impl Net {
    pub fn new(g: Arc<RoadGraph>) -> Self {
        let paths = g.lanes.iter().map(|l| &l.path);
        let cum = paths
            .chain(g.connections.iter().map(|c| &c.path))
            .map(|path| {
                let mut total = 0.0;
                let steps = path.windows(2).map(|w| {
                    total += w[0].distance(w[1]);
                    total
                });
                std::iter::once(0.0).chain(steps).collect()
            })
            .collect();
        let mut freeway = Freeway::new(&g);
        let closed = close(&g, &mut freeway.barred);
        let rush = Rush::new(&g, &freeway.barred, &freeway.ends);
        let v_turn = g
            .connections
            .iter()
            .enumerate()
            .map(|(k, c)| match freeway.open[k] {
                true => bend(&g, k as ConnId),
                false => curvature(&c.path),
            })
            .map(|k| (TURN_ACCEL / k.max(1e-6)).sqrt())
            .collect();
        let (conflicts, cleared, siblings, brushes) =
            crate::signals::conflicts(&g, &freeway.barred);
        let mut leave: Vec<f64> = (g.connections.iter())
            .map(|c| f64::from(path_length(&c.path)) + 0.5)
            .collect();
        for (&k, &past) in conflicts.iter().flatten().zip(cleared.iter().flatten()) {
            leave[k as usize] = leave[k as usize].max(past);
        }
        let mut brushed_by = vec![Vec::new(); g.lanes.len()];
        for (k, near) in brushes.iter().enumerate() {
            for &(lane, depth, past) in near {
                brushed_by[lane as usize].push((k as ConnId, depth, past));
            }
        }
        let mut node_in = vec![Vec::new(); g.nodes.len()];
        for (id, lane) in g.lanes.iter().enumerate() {
            let seg = &g.segments[lane.segment as usize];
            let end = if lane.forward { seg.to } else { seg.from };
            node_in[end as usize].push(id as LaneId);
        }
        let into = into(&g, &freeway.barred);
        let doomed = doomed(&g, &freeway.barred, &into);
        let shut = vec![false; g.connections.len()];
        let busy: Vec<bool> = (0..g.connections.len())
            .map(|c| {
                !freeway.open[c]
                    && (!conflicts[c].is_empty()
                        || !brushes[c].is_empty()
                        || !g.connections[c].yields_to.is_empty())
            })
            .collect();
        let inner = crate::signals::inner(&g, &busy, &into);
        let zones = crate::signals::zones(&g, &node_in);
        let back = (0..g.lanes.len())
            .map(|l: usize| {
                let brushed = brushed_by[l].iter().map(|&(_, d, _)| d).fold(0.0, f64::max);
                // A short lane must still hold a waiting car.
                let room = (f64::from(g.lanes[l].length) - crate::signals::STAND).max(0.0);
                brushed.max(zones[l]).min(room)
            })
            .collect::<Vec<f64>>();
        freeway.meet(&g, &conflicts, &into, &back);
        let pocket = g
            .lanes
            .iter()
            .map(|l| {
                let turns = l.outgoing.iter().map(|&c| g.connections[c as usize].turn);
                !l.outgoing.is_empty() && turns.into_iter().all(|t| t == Turn::UTurn)
            })
            .collect();
        Self {
            g,
            cum,
            v_turn,
            node_in,
            into,
            doomed,
            inner,
            conflicts,
            cleared,
            leave,
            siblings,
            brushes,
            brushed_by,
            back,
            freeway,
            busy,
            rush,
            closed,
            shut,
            pocket,
        }
    }

    pub fn key(&self, e: Edge) -> u32 {
        match e {
            Edge::Lane(l) => l,
            Edge::Conn(c) => self.g.lanes.len() as u32 + c,
        }
    }

    pub fn len(&self, e: Edge) -> f64 {
        self.cum[self.key(e) as usize]
            .last()
            .copied()
            .unwrap_or(0.0)
    }

    fn path(&self, e: Edge) -> &[DVec3] {
        match e {
            Edge::Lane(l) => &self.g.lanes[l as usize].path,
            Edge::Conn(c) => &self.g.connections[c as usize].path,
        }
    }

    /// The point `s` meters along an edge and the direction of travel there,
    /// carried straight on past either end.
    pub fn at(&self, e: Edge, s: f64) -> (DVec3, DVec3) {
        let (path, cum) = (self.path(e), &self.cum[self.key(e) as usize]);
        if path.len() < 2 {
            return (path.first().copied().unwrap_or_default(), DVec3::NEG_Z);
        }
        let i = cum.partition_point(|&c| c <= s).clamp(1, path.len() - 1);
        let dir = (path[i] - path[i - 1]).normalize_or(DVec3::NEG_Z);
        (path[i - 1] + dir * (s - cum[i - 1]), dir)
    }

    /// The speed limit `s` meters along an edge; a connection takes the lower
    /// of its lanes' where it joins them.
    pub fn limit(&self, e: Edge, s: f64) -> f64 {
        let g = &self.g;
        let len = |l: LaneId| self.len(Edge::Lane(l));
        let lane = |l: LaneId, s: f64| {
            let segment = &g.segments[g.lanes[l as usize].segment as usize];
            let limit = f64::from(segment.speed_limit);
            self.freeway.limit(l, s, len(l), limit)
        };
        match e {
            Edge::Lane(l) => lane(l, s),
            Edge::Conn(c) => {
                let c = &g.connections[c as usize];
                lane(c.from, len(c.from)).min(lane(c.to, 0.0))
            }
        }
    }

    pub fn class(&self, l: LaneId) -> RoadClass {
        self.g.segments[self.g.lanes[l as usize].segment as usize].class
    }

    /// Whether a lane of a motorway leaves the map at its end.
    pub fn leaves(&self, l: LaneId) -> bool {
        self.class(l) == RoadClass::Motorway && self.g.lanes[l as usize].outgoing.is_empty()
    }

    /// Whether a lane is all of a ramp.
    pub fn lone_ramp(&self, l: LaneId) -> bool {
        self.class(l) == RoadClass::Ramp && self.across(l).1 == 1
    }

    /// Whether cars may have to wait at the end of a lane.
    pub fn busy_after(&self, l: LaneId) -> bool {
        let ways = &self.g.lanes[l as usize].outgoing;
        ways.iter().any(|&c| self.busy[c as usize])
    }

    pub fn to(&self, c: ConnId) -> LaneId {
        self.g.connections[c as usize].to
    }

    /// The edges after a car's current one along its route.
    pub fn upcoming<'a>(&'a self, d: &'a Driver) -> impl Iterator<Item = Edge> + 'a {
        let first = match d.edge {
            Edge::Conn(c) => Some(Edge::Lane(self.to(c))),
            Edge::Lane(_) => None,
        };
        let rest = d.route.iter();
        first
            .into_iter()
            .chain(rest.flat_map(|&c| [Edge::Conn(c), Edge::Lane(self.to(c))]))
    }

    /// Places a car's box from its spot on the graph: the front on the path
    /// at `s`, the rear on the path a car's length behind.
    pub fn pose(&self, v: &mut Vehicle) {
        let d = &v.d;
        let (front, _) = self.at(d.edge, d.s);
        let (mut edge, mut rear_s) = (d.edge, d.s - f64::from(v.length));
        for &past in d.trail.iter().map_while(|e| e.as_ref()) {
            if rear_s >= 0.0 {
                break;
            }
            edge = past;
            rear_s += self.len(past);
        }
        let rear = self.at(edge, rear_s).0;
        v.pos = (front + rear) / 2.0 + d.offset;
        v.yaw = yaw_of(front - rear) + d.askew;
        v.pitch = (front.y - rear.y).atan2(flat(front - rear).length());
        v.braking = d.acc < -0.5 || v.speed < 0.2;
        // Signal the first turn within 40 m.
        let mut turn = match d.edge {
            Edge::Conn(c) => self.g.connections[c as usize].turn,
            Edge::Lane(_) => Turn::Straight,
        };
        let mut dist = self.len(d.edge) - d.s;
        for e in self.upcoming(d) {
            if turn != Turn::Straight || dist > 40.0 {
                break;
            }
            if let Edge::Conn(c) = e {
                turn = self.g.connections[c as usize].turn;
            }
            dist += self.len(e);
        }
        v.signal = match turn {
            Turn::Left | Turn::UTurn => Blinker::Left,
            Turn::Right => Blinker::Right,
            Turn::Straight => Blinker::Off,
        };
        if d.from_lane.is_some() {
            let right = DVec3::new(rear.z - front.z, 0.0, front.x - rear.x);
            v.signal = if d.offset.dot(right) < 0.0 {
                Blinker::Right
            } else {
                Blinker::Left
            };
        }
    }

    /// How far along an edge the point of its path nearest `p` is.
    pub fn project(&self, e: Edge, p: DVec3) -> f64 {
        let (path, cum) = (self.path(e), &self.cum[self.key(e) as usize]);
        let mut best = (f64::INFINITY, 0.0);
        for (k, w) in path.windows(2).enumerate() {
            let ab = w[1] - w[0];
            let f = ((p - w[0]).dot(ab) / ab.length_squared().max(1e-12)).clamp(0.0, 1.0);
            let dist = p.distance(w[0] + ab * f);
            if dist < best.0 {
                best = (dist, cum[k] + f * (cum[k + 1] - cum[k]));
            }
        }
        best.1
    }
}

/// How big a road is, for drivers who keep to big roads.
fn rank(class: RoadClass) -> i32 {
    match class {
        RoadClass::Motorway | RoadClass::Ramp => 4,
        RoadClass::Arterial => 3,
        RoadClass::Collector => 2,
        RoadClass::Residential => 1,
        RoadClass::Service => 0,
    }
}

/// Picks the connection to take at the end of a lane: mostly straight on,
/// seldom from a main road, and hardly ever from a ramp, down to a side
/// street, seldom into a lane of a ramp that is `full`, almost never into a
/// street it could only turn round in, nor, in a truck, off the motorway, and
/// never into a dead end, nor a way that is shut, while there is another.
pub(crate) fn pick_next(
    net: &Net,
    rng: &mut fastrand::Rng,
    lane: LaneId,
    truck: bool,
    full: &dyn Fn(LaneId) -> bool,
) -> Option<ConnId> {
    let g = &net.g;
    let here = g.segments[g.lanes[lane as usize].segment as usize].class;
    let weight = |c: ConnId| {
        let conn = &g.connections[c as usize];
        let w = match conn.turn {
            Turn::Straight => 3.0,
            Turn::Right => 1.0,
            // Fewer lefts: short left phases downtown pass only a car or two.
            Turn::Left => 0.6,
            Turn::UTurn => 0.1,
        };
        // Where a main road bends, the way straight on is often a side
        // street that could not carry its traffic.
        let there = g.segments[g.lanes[conn.to as usize].segment as usize].class;
        let w = if here == RoadClass::Ramp && rank(there) < 2 {
            w * 0.002
        } else if rank(there) <= rank(here) - 2 {
            w * 0.4
        } else if (here, there) == (RoadClass::Motorway, RoadClass::Ramp) {
            w * if truck { 0.002 } else { 0.25 }
        } else {
            w
        };
        let queued = there == RoadClass::Ramp && full(conn.to);
        let w = if queued { w * 0.1 } else { w };
        if net.pocket[conn.to as usize] {
            w * 0.01
        } else {
            w
        }
    };
    let out = g.lanes[lane as usize].outgoing.iter().copied();
    let out = out.filter(|&c| !net.freeway.barred[c as usize]);
    let dead = |c: ConnId| net.doomed[net.to(c) as usize];
    let on = out.clone().any(|c| !dead(c));
    let out = out.filter(|&c| !on || !dead(c));
    let shut = |c: ConnId| net.shut[c as usize];
    let on = out.clone().any(|c| !shut(c));
    let out = out.filter(|&c| !on || !shut(c));
    let mut r = rng.f64() * out.clone().map(weight).sum::<f64>();
    out.clone()
        .find(|&c| {
            r -= weight(c);
            r <= 0.0
        })
        .or(out.last())
}

/// The connections that lead into each lane, but for those `barred`.
fn into(g: &RoadGraph, barred: &[bool]) -> Vec<Vec<ConnId>> {
    let mut into = vec![Vec::new(); g.lanes.len()];
    for (id, c) in g.connections.iter().enumerate() {
        if !barred[id] {
            into[c.to as usize].push(id as ConnId);
        }
    }
    into
}

/// Marks the lanes of `g` from which every way on ends in a dead end, for a
/// driver who may take ways barred to traffic.
pub fn dead_ends(g: &RoadGraph) -> Vec<bool> {
    let barred = vec![false; g.connections.len()];
    doomed(g, &barred, &into(g, &barred))
}

/// The same for a driver who cannot turn back where a road ends, as down a
/// court.
pub fn no_way_out(g: &RoadGraph) -> Vec<bool> {
    let turns: Vec<bool> = (g.connections.iter())
        .map(|c| c.turn == Turn::UTurn)
        .collect();
    doomed(g, &turns, &into(g, &turns))
}

/// Marks the lanes from which every way on ends in a dead end: those with no
/// way out, then those whose ways out all lead to such lanes. A freeway that
/// runs on for `FAR_END` meters before it leaves the map is no dead end yet.
fn doomed(g: &RoadGraph, barred: &[bool], into: &[Vec<ConnId>]) -> Vec<bool> {
    let ways = |l: &Lane| l.outgoing.iter().filter(|&&c| !barred[c as usize]).count();
    let mut open: Vec<usize> = g.lanes.iter().map(ways).collect();
    let mut doomed: Vec<bool> = open.iter().map(|&n| n == 0).collect();
    let mut todo: Vec<usize> = (0..g.lanes.len()).filter(|&l| doomed[l]).collect();
    // How far each lane is from its dead end at most.
    let mut left: Vec<f64> = g.lanes.iter().map(|l| f64::from(l.length)).collect();
    while let Some(lane) = todo.pop() {
        let class = g.segments[g.lanes[lane].segment as usize].class;
        if is_freeway(class) && left[lane] > FAR_END {
            doomed[lane] = false;
            continue;
        }
        for &k in &into[lane] {
            let from = g.connections[k as usize].from as usize;
            open[from] -= 1;
            let on = f64::from(g.lanes[from].length) + left[lane];
            left[from] = left[from].max(on);
            if open[from] == 0 && !doomed[from] {
                doomed[from] = true;
                todo.push(from);
            }
        }
    }
    doomed
}

/// Lanes no car drives on, so that none runs into another where the map has
/// two roads on top of each other: of two such lanes the one whose loss empties
/// less road, with those that lead only to it. Bars the ways into and out of
/// them.
fn close(g: &RoadGraph, barred: &mut [bool]) -> Vec<bool> {
    let into = into(g, barred);
    let mut closed = vec![false; g.lanes.len()];
    for (a, b) in stacked(g) {
        if closed[a as usize] || closed[b as usize] {
            continue;
        }
        let [a, b] = [a, b].map(|l| {
            let mut with = vec![l];
            let mut k = 0;
            while let Some(&l) = with.get(k) {
                for &c in &into[l as usize] {
                    let from = g.connections[c as usize].from;
                    let ways = &g.lanes[from as usize].outgoing;
                    let mut on = ways.iter().filter(|&&c| !barred[c as usize]);
                    let gone = |to: LaneId| closed[to as usize] || with.contains(&to);
                    if !with.contains(&from) && on.all(|&c| gone(g.connections[c as usize].to)) {
                        with.push(from);
                    }
                }
                k += 1;
            }
            let long = with.iter().map(|&l| g.lanes[l as usize].length);
            (long.sum::<f32>(), with)
        });
        let (long, with) = if a.0 <= b.0 { a } else { b };
        for l in with.into_iter().filter(|_| long < LOST) {
            closed[l as usize] = true;
        }
    }
    for (c, barred) in g.connections.iter().zip(barred) {
        *barred |= closed[c.from as usize] || closed[c.to as usize];
    }
    closed
}

/// The pairs of drive lanes that lie on one another for `MEETING` meters or
/// more, or for `FORKING` where they fork or merge.
pub(crate) fn stacked(g: &RoadGraph) -> Vec<(LaneId, LaneId)> {
    let lanes = |s: SegId| {
        let s = &g.segments[s as usize];
        let all = s.lanes_fwd.iter().chain(&s.lanes_back).copied();
        all.filter(|&l| g.lanes[l as usize].kind == LaneKind::Drive)
    };
    // The pieces of a road, as boxes as wide as it is, and their directions.
    let pieces: Vec<Vec<(DVec2, DVec2, DVec2)>> = g
        .segments
        .iter()
        .map(|s| {
            let half = f64::from(s.width) / 2.0;
            let piece = |w: &[DVec3]| {
                let (p, q) = (flat(w[0]), flat(w[1]));
                let way = (q - p).normalize_or_zero();
                (p.min(q) - half, p.max(q) + half, way)
            };
            s.centerline.windows(2).map(piece).collect()
        })
        .collect();
    let mut found = Vec::new();
    for (a, s) in g.segments.iter().enumerate() {
        let mut near: Vec<SegId> = Vec::new();
        for some in pieces[a].chunks(8) {
            let lo = some.iter().fold(DVec2::INFINITY, |lo, p| lo.min(p.0));
            let hi = some.iter().fold(DVec2::NEG_INFINITY, |hi, p| hi.max(p.1));
            let beside = |x: &(DVec2, DVec2, DVec2)| {
                let on = |p: &(DVec2, DVec2, DVec2)| {
                    p.0.max(x.0).cmple(p.1.min(x.1)).all() && p.2.dot(x.2).abs() > 0.5
                };
                some.iter().any(on)
            };
            for b in g.segments_near(lo, hi) {
                let new = b as usize > a && !near.contains(&b);
                if new && pieces[b as usize].iter().any(beside) {
                    near.push(b);
                }
            }
        }
        for b in near {
            let other = &g.segments[b as usize];
            let joined = [s.from, s.to]
                .iter()
                .any(|n| [other.from, other.to].contains(n));
            let beside = if joined { FORKING } else { MEETING };
            for a in lanes(a as SegId) {
                for b in lanes(b) {
                    let (with, against) = shared(g, a, b);
                    if with >= beside || against >= MEETING {
                        found.push((a, b));
                    }
                }
            }
        }
    }
    found
}

/// For how many meters lane `a` lies on lane `b` that runs its way, and for
/// how many on one that runs against it.
fn shared(g: &RoadGraph, a: LaneId, b: LaneId) -> (f64, f64) {
    let (mut with, mut against) = (0.0, 0.0);
    for w in g.lanes[a as usize].path.windows(2) {
        let (from, to) = (flat(w[0]), flat(w[1]));
        let (lo, hi) = (from.min(to) - ABREAST, from.max(to) + ABREAST);
        let far = w[0].distance(w[1]);
        let n = (far / 2.0).ceil().max(1.0);
        for x in g.lanes[b as usize].path.windows(2) {
            let (p, q) = (flat(x[0]), flat(x[1]));
            if p.max(q).cmplt(lo).any() || p.min(q).cmpgt(hi).any() {
                continue;
            }
            let ab = x[1] - x[0];
            let on = |k: &u32| {
                let p = w[0].lerp(w[1], f64::from(*k) / n);
                let f = (p - x[0]).dot(ab) / ab.length_squared().max(1e-9);
                (0.0..1.0).contains(&f) && apart(p, x[0] + ab * f) < ABREAST
            };
            let long = (0..n as u32).filter(on).count() as f64 * far / n;
            let turn = (q - p)
                .normalize_or_zero()
                .dot((to - from).normalize_or_zero());
            if turn > 0.5 {
                with += long;
            } else if turn < -0.5 {
                against += long;
            }
        }
    }
    (with, against)
}

/// How sharply a path turns: the angle between its ends over its length.
pub(crate) fn curvature(path: &[DVec3]) -> f64 {
    if path.len() < 3 {
        return 0.0;
    }
    let (a, b) = (
        path[1] - path[0],
        path[path.len() - 1] - path[path.len() - 2],
    );
    let angle = (a.x * b.z - a.z * b.x).atan2(a.x * b.x + a.z * b.z).abs();
    angle / f64::from(path_length(path)).max(1.0)
}

/// Turns a direction into a yaw: 0 faces −Z and positive turns left.
pub(crate) fn yaw_of(dir: DVec3) -> f64 {
    (-dir.x).atan2(-dir.z)
}

/// A point on the ground plane, as `(x, z)`.
pub(crate) fn flat(p: DVec3) -> DVec2 {
    DVec2::new(p.x, p.z)
}

pub(crate) fn flat_dist(a: DVec3, b: DVec3) -> f64 {
    flat(a).distance(flat(b))
}

/// How far apart two points are on the ground plane, or infinitely far when
/// they are on different levels, as on a freeway and the street under it.
pub(crate) fn apart(a: DVec3, b: DVec3) -> f64 {
    if (a.y - b.y).abs() > LEVEL {
        return f64::INFINITY;
    }
    flat_dist(a, b)
}

#[cfg(test)]
mod tests {
    use super::*;
    use pitstop_map::fixtures::grid_city;

    #[test]
    fn points_follow_the_path() {
        let net = Net::new(Arc::new(grid_city(1)));
        // The first street's forward lane runs east.
        let lane = Edge::Lane(net.g.segments[0].lanes_fwd[0]);
        let start = net.at(lane, 0.0).0;
        let (p, dir) = net.at(lane, 10.0);
        assert!((p - start - DVec3::X * 10.0).length() < 1e-9);
        assert!((yaw_of(dir) + std::f64::consts::FRAC_PI_2).abs() < 1e-9);
        assert!((net.at(lane, -3.0).0 - start + DVec3::X * 3.0).length() < 1e-9);
        assert!((net.len(lane) - 104.0).abs() < 1e-9);
    }

    #[test]
    fn turns_are_taken_slowly() {
        let net = Net::new(Arc::new(grid_city(1)));
        for (c, conn) in net.g.connections.iter().enumerate() {
            let fast = net.v_turn[c] > net.limit(Edge::Conn(c as ConnId), 0.0);
            assert_eq!(fast, conn.turn == Turn::Straight, "{:?}", conn.turn);
        }
    }
}
