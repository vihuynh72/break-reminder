//! Freeways, where nothing stops the traffic: which lane leads on to which
//! at forks and merges so that no car cuts across another lane, cars
//! merging in turn at speed, and the pace of the ramps.

use crate::idm::{self, B_COMF, DECEL_MAX, S0};
use crate::net::{curvature, flat, Net, TURN_ACCEL};
use crate::sim::TrafficSim;
use crate::vehicle::Edge;
use glam::{DVec2, DVec3};
use pitstop_map::graph::{ConnId, Control, LaneId, LaneKind, RoadClass, RoadGraph, SegId};
use std::collections::BTreeMap;

/// How far from a node roads are compared to tell which lies on the left, m.
const APART: f64 = 40.0;
/// Drivers look this far up the roads that merge with theirs, m.
const MERGE: f64 = 250.0;
/// Over this much of a ramp after an exit cars slow to its limit, and over
/// this much before a merge they gain speed, m.
const SLOWING: f64 = 120.0;
const GAINING: f64 = 200.0;
/// Drivers going on leave a lane that ends or turns into an exit within
/// this, m.
const LEAVING: f64 = 700.0;
/// The share of drivers in such a lane who take the exit.
pub(crate) const EXITS: f64 = 0.15;
/// How hard they slow or gain speed there, m/s².
const EASE: f64 = 1.5;

/// The road one group of cars that must merge with another comes down: each
/// edge, and how far its end is from the end of the merging connection.
type Stretch = Vec<(Edge, f64)>;

/// Cars on another connection to merge with: which one, how far from its end
/// the two lanes are already too close for two cars side by side, and the
/// road they come down.
#[derive(Clone)]
struct Rival {
    conn: ConnId,
    close: f64,
    road: Stretch,
}

/// What `Net` knows of the freeways, by connection or by lane.
pub(crate) struct Freeway {
    /// Connections between motorways and ramps only, with no line to stop at.
    pub open: Vec<bool>,
    /// Those no driver takes, as they cut across the lanes beside them.
    pub barred: Vec<bool>,
    /// The cars that merge with this connection's.
    rivals: Vec<Vec<Rival>>,
    pace: Vec<Pace>,
    /// How far from its end a motorway lane, followed as long as it goes,
    /// turns into an exit, and how far until it is gone, joined to the next
    /// lane, m.
    exits: Vec<f64>,
    pub ends: Vec<f64>,
}

/// How far a ramp's start is from the exit before it and its end from the
/// merge after it, m, and the speeds of the freeway there and of its curve.
#[derive(Clone, Copy)]
struct Pace {
    from_exit: f64,
    to_merge: f64,
    most: f64,
}

fn class(g: &RoadGraph, l: LaneId) -> RoadClass {
    g.segments[g.lanes[l as usize].segment as usize].class
}

pub(crate) fn is_freeway(class: RoadClass) -> bool {
    matches!(class, RoadClass::Motorway | RoadClass::Ramp)
}

impl Freeway {
    pub fn new(g: &RoadGraph) -> Self {
        let node_open: Vec<bool> = g
            .nodes
            .iter()
            .map(|n| {
                let mut segs = n.segments.iter().map(|&s| &g.segments[s as usize]);
                n.control == Control::None && segs.all(|s| is_freeway(s.class))
            })
            .collect();
        let open: Vec<bool> = g
            .connections
            .iter()
            .map(|c| node_open[c.node as usize] && !c.stop)
            .collect();
        let mut at_node: BTreeMap<u32, Vec<ConnId>> = BTreeMap::new();
        for (k, c) in g.connections.iter().enumerate().filter(|&(k, _)| open[k]) {
            at_node.entry(c.node).or_default().push(k as ConnId);
        }
        let mut barred = vec![false; open.len()];
        for conns in at_node.values() {
            let kept = uncrossed(g, conns);
            for &k in conns {
                barred[k as usize] = !kept.contains(&k);
            }
        }
        Self {
            pace: paces(g, &open),
            exits: until(g, &barred, &|l| exit(g, &barred, l)),
            ends: until(g, &barred, &|l| squeezed(g, &barred, l)),
            rivals: vec![Vec::new(); open.len()],
            open,
            barred,
        }
    }

    /// Notes which cars each connection's cars must merge with: those on the
    /// open connections that touch it.
    /// `back` is how far before its end each lane is too close to another.
    pub fn meet(
        &mut self,
        g: &RoadGraph,
        conflicts: &[Vec<ConnId>],
        into: &[Vec<ConnId>],
        back: &[f64],
    ) {
        for (k, met) in conflicts.iter().enumerate().filter(|&(k, _)| self.open[k]) {
            let others = met.iter().filter(|&&o| self.open[o as usize]);
            self.rivals[k] = others
                .map(|&o| {
                    let mut road = Vec::new();
                    self.upstream(g, into, o, 0.0, &mut road);
                    let conn = &g.connections[o as usize];
                    Rival {
                        conn: o,
                        close: f64::from(conn.length) + back[conn.from as usize],
                        road,
                    }
                })
                .collect();
        }
    }

    fn upstream(
        &self,
        g: &RoadGraph,
        into: &[Vec<ConnId>],
        c: ConnId,
        end: f64,
        out: &mut Stretch,
    ) {
        let conn = &g.connections[c as usize];
        out.push((Edge::Conn(c), end));
        let end = end + f64::from(conn.length);
        out.push((Edge::Lane(conn.from), end));
        let end = end + f64::from(g.lanes[conn.from as usize].length);
        if end < MERGE {
            for &k in &into[conn.from as usize] {
                if self.open[k as usize] {
                    self.upstream(g, into, k, end, out);
                }
            }
        }
    }

    /// Whether staying in a motorway lane soon takes a car off at an exit.
    pub fn leaving(&self, lane: LaneId) -> bool {
        self.exits[lane as usize] < LEAVING
    }

    /// Whether a motorway lane is soon gone.
    pub fn ending(&self, lane: LaneId) -> bool {
        self.ends[lane as usize] < LEAVING
    }

    /// The speed limit `s` meters along a lane of limit `limit`: a ramp's
    /// gives way to the freeway's near where they join.
    pub fn limit(&self, lane: LaneId, s: f64, len: f64, limit: f64) -> f64 {
        let p = self.pace[lane as usize];
        let near = (SLOWING - p.from_exit - s).max(GAINING - p.to_merge - (len - s));
        if near <= 0.0 {
            return limit;
        }
        (limit * limit + 2.0 * EASE * near)
            .sqrt()
            .min(p.most)
            .max(limit)
    }
}

/// Which of the connections at one open node drivers take: the roads in and
/// out are laid side by side from left to right, the widest ones lined up,
/// and each lane leads to the nearest across.
fn uncrossed(g: &RoadGraph, conns: &[ConnId]) -> Vec<ConnId> {
    let conn = |k: ConnId| &g.connections[k as usize];
    let (mut ins, mut outs) = (BTreeMap::new(), BTreeMap::new());
    for &k in conns {
        for (side, l) in [(&mut ins, conn(k).from), (&mut outs, conn(k).to)] {
            let lanes: &mut Vec<LaneId> = side.entry(g.lanes[l as usize].segment).or_default();
            if !lanes.contains(&l) {
                lanes.push(l);
            }
        }
    }
    let widest = |side: &BTreeMap<SegId, Vec<LaneId>>| {
        let size = |s: &SegId| {
            (
                g.segments[*s as usize].class == RoadClass::Motorway,
                side[s].len(),
            )
        };
        *side.keys().max_by_key(|s| size(s)).unwrap()
    };
    let (main_in, main_out) = (widest(&ins), widest(&outs));
    let path = &g.lanes[ins[&main_in][0] as usize].path;
    let (from, heading) = (
        path[path.len() - 1],
        path[path.len() - 1] - path[path.len() - 2],
    );
    let right = DVec2::new(-heading.z, heading.x).normalize_or_zero();
    // The segments of one side from left to right, compared a little way off.
    let ordered = |side: &BTreeMap<SegId, Vec<LaneId>>, back: bool| {
        let offset = |s: &SegId| {
            let of = |&l: &LaneId| flat(off(&g.lanes[l as usize].path, back) - from).dot(right);
            side[s].iter().map(of).sum::<f64>() / side[s].len() as f64
        };
        let mut segs: Vec<(f64, SegId)> = side.keys().map(|s| (offset(s), *s)).collect();
        segs.sort_by(|a, b| a.0.total_cmp(&b.0));
        segs.into_iter().map(|(_, s)| s).collect::<Vec<_>>()
    };
    let (order_in, order_out) = (ordered(&ins, true), ordered(&outs, false));
    let lanes_left = |order: &[SegId], side: &BTreeMap<SegId, Vec<LaneId>>, main: SegId| {
        let before = order.iter().take_while(|&&s| s != main);
        before.map(|s| side[s].len() as i32).sum::<i32>()
    };
    let (left_in, left_out) = (
        lanes_left(&order_in, &ins, main_in),
        lanes_left(&order_out, &outs, main_out),
    );
    // Lanes the main road loses or gains go to the side other roads are on.
    let fewer = ins[&main_in].len() as i32 - outs[&main_out].len() as i32;
    let shift = fewer.clamp(-left_in, left_out);
    let mut place: BTreeMap<LaneId, i32> = BTreeMap::new();
    for (order, side, first) in [
        (&order_in, &ins, -left_in),
        (&order_out, &outs, shift - left_out),
    ] {
        let mut lanes: Vec<LaneId> = Vec::new();
        for s in order {
            let mut own = side[s].clone();
            own.sort_by_key(|&l| g.lanes[l as usize].index);
            lanes.extend(own);
        }
        place.extend(lanes.iter().zip(first..).map(|(&l, k)| (l, k)));
    }
    let moved = |k: ConnId| (place[&conn(k).to] - place[&conn(k).from]).abs();
    let best = |key: &dyn Fn(ConnId) -> (u32, u32)| {
        let mut best: BTreeMap<(u32, u32), ConnId> = BTreeMap::new();
        for &k in conns {
            let e = best.entry(key(k)).or_insert(k);
            if moved(k) < moved(*e) {
                *e = k;
            }
        }
        best
    };
    let seg = |l: LaneId| g.lanes[l as usize].segment;
    let mut kept: Vec<ConnId> = best(&|k| (0, conn(k).from)).into_values().collect();
    kept.extend(best(&|k| (1, conn(k).to)).values());
    // A road stays reachable from every road that led to it.
    let ways = |k: ConnId| (seg(conn(k).from), seg(conn(k).to));
    for (way, k) in best(&ways) {
        if !kept.iter().any(|&x| ways(x) == way) {
            kept.push(k);
        }
    }
    kept
}

/// How sharply the road bends through an open connection. Its own path may
/// be a step sideways too short to steer by, so this looks `APART` meters
/// either way.
pub(crate) fn bend(g: &RoadGraph, c: ConnId) -> f64 {
    let c = &g.connections[c as usize];
    let (from, to) = (&g.lanes[c.from as usize].path, &g.lanes[c.to as usize].path);
    curvature(&[off(from, true), from[from.len() - 1], to[0], off(to, false)]) * 2.0
}

/// The point `APART` meters from the start of a path, or from its end.
fn off(path: &[DVec3], back: bool) -> DVec3 {
    let mut left = APART;
    let step = |a: DVec3, b: DVec3, left: &mut f64| {
        let d = a.distance(b);
        if d >= *left {
            return Some(a.lerp(b, *left / d));
        }
        *left -= d;
        None
    };
    let n = path.len();
    let found = (1..n).find_map(|k| match back {
        true => step(path[n - k], path[n - k - 1], &mut left),
        false => step(path[k - 1], path[k], &mut left),
    });
    found.unwrap_or(path[if back { 0 } else { n - 1 }])
}

/// The lanes a lane leads on to.
fn next<'a>(g: &'a RoadGraph, barred: &'a [bool], l: LaneId) -> impl Iterator<Item = LaneId> + 'a {
    let ways = g.lanes[l as usize].outgoing.iter();
    let ways = ways.filter(|&&c| !barred[c as usize]);
    ways.map(|&c| g.connections[c as usize].to)
}

/// Whether every way on from a lane leaves the motorway.
fn exit(g: &RoadGraph, barred: &[bool], l: LaneId) -> bool {
    let mut ways = next(g, barred, l).peekable();
    ways.peek().is_some() && ways.all(|to| class(g, to) == RoadClass::Ramp)
}

/// Whether a lane's way on is that of the lane beside it on the left too, so
/// the two become one; on the far left it is the leftmost that goes.
fn squeezed(g: &RoadGraph, barred: &[bool], l: LaneId) -> bool {
    let lane = &g.lanes[l as usize];
    let seg = &g.segments[lane.segment as usize];
    let side = if lane.forward {
        &seg.lanes_fwd
    } else {
        &seg.lanes_back
    };
    let k = side.iter().position(|&x| x == l).unwrap_or(0);
    let shares =
        |a: LaneId, b: LaneId| next(g, barred, a).any(|x| next(g, barred, b).any(|y| x == y));
    let pair = |k: usize| k > 0 && k < side.len() && shares(side[k - 1], side[k]);
    let left_half = k < side.len() / 2;
    if left_half {
        pair(k + 1)
    } else {
        pair(k)
    }
}

/// How far each motorway lane, followed as long as it goes, runs on past its
/// end to one that `stops` is true of.
fn until(g: &RoadGraph, barred: &[bool], stops: &dyn Fn(LaneId) -> bool) -> Vec<f64> {
    let motorway = |&l: &LaneId| class(g, l) == RoadClass::Motorway;
    let lanes: Vec<LaneId> = (0..g.lanes.len() as LaneId).filter(motorway).collect();
    let mut left = vec![f64::INFINITY; g.lanes.len()];
    for &l in lanes.iter().filter(|&&l| stops(l)) {
        left[l as usize] = 0.0;
    }
    // As many rounds as a motorway has pieces within `LEAVING`.
    for _ in 0..12 {
        for &l in lanes.iter().filter(|&&l| !stops(l)) {
            let on = next(g, barred, l).filter(motorway);
            let on = on.map(|n| f64::from(g.lanes[n as usize].length) + left[n as usize]);
            left[l as usize] = on.reduce(f64::max).unwrap_or(f64::INFINITY);
        }
    }
    left
}

/// How far each ramp is from the exit before it and the merge after it.
fn paces(g: &RoadGraph, open: &[bool]) -> Vec<Pace> {
    let far = Pace {
        from_exit: f64::INFINITY,
        to_merge: f64::INFINITY,
        most: 0.0,
    };
    let mut pace = vec![far; g.lanes.len()];
    let limit = |l: LaneId| f64::from(g.segments[g.lanes[l as usize].segment as usize].speed_limit);
    // Distances settle within as many rounds as ramps have pieces in reach.
    for _ in 0..8 {
        for (_, c) in g.connections.iter().enumerate().filter(|&(k, _)| open[k]) {
            let (a, b) = (c.from as usize, c.to as usize);
            let (from, to) = (class(g, c.from), class(g, c.to));
            if to == RoadClass::Ramp {
                let (d, most) = match from {
                    RoadClass::Motorway => (0.0, limit(c.from)),
                    _ => (
                        pace[a].from_exit + f64::from(g.lanes[a].length),
                        pace[a].most,
                    ),
                };
                if d < pace[b].from_exit {
                    (pace[b].from_exit, pace[b].most) = (d, pace[b].most.max(most));
                }
            }
            if from == RoadClass::Ramp {
                let (d, most) = match to {
                    RoadClass::Motorway => (0.0, limit(c.to)),
                    _ => (
                        pace[b].to_merge + f64::from(g.lanes[b].length),
                        pace[b].most,
                    ),
                };
                if d < pace[a].to_merge {
                    (pace[a].to_merge, pace[a].most) = (d, pace[a].most.max(most));
                }
            }
        }
    }
    for (p, lane) in pace.iter_mut().zip(&g.lanes) {
        p.most = p
            .most
            .min((TURN_ACCEL / curvature(&lane.path).max(1e-6)).sqrt());
    }
    pace
}

impl TrafficSim {
    /// How car `i`, `dist` meters before open connection `c`, or on it if
    /// `dist` is negative, makes room for the cars that go through the merge
    /// before it: an acceleration no harder than there is time for.
    pub(crate) fn merge(&self, i: usize, c: ConnId, dist: f64, v0: f64) -> f64 {
        let v = &self.vehicles[i];
        let len = self.net.len(Edge::Conn(c));
        let from = self.net.g.connections[c as usize].from;
        // How far a car has to go to the merge, and to where the lanes
        // before it close in.
        let mine = (dist + len, (dist - self.net.back[from as usize]).max(0.0));
        let eta = |run: f64, speed: f64| run / speed.max(3.0);
        let mut acc = f64::INFINITY;
        for rival in &self.net.freeway.rivals[c as usize] {
            for &(edge, end) in &rival.road {
                let len = self.net.len(edge);
                for e in self.range(edge).iter().filter(|e| !e.ghost()) {
                    let (car, d) = (self.car(e), end + len - e.s);
                    let run = (d - rival.close).max(0.0);
                    // The first to get there goes first, and once one has,
                    // the one that is further along.
                    let closed = mine.1.min(run) == 0.0;
                    let first = match closed {
                        true => (d, car.id) < (mine.0, v.id),
                        false => (eta(run, car.speed), car.id) < (eta(mine.1, v.speed), v.id),
                    };
                    let heads = edge == Edge::Conn(rival.conn)
                        || car.d.route.iter().take(8).any(|&r| r == rival.conn);
                    if d > MERGE || !first || !heads {
                        continue;
                    }
                    // The gap there will be once the other gets there, given
                    // that this car, if it is slower, comes less far by then.
                    let less = (v.speed / car.speed.max(0.1)).min(1.0);
                    let gap = (mine.0 - run * less) - (d - run) - f64::from(car.length);
                    // The braking that opens it in time.
                    let left = eta(run, car.speed).max(0.5);
                    let needed = 2.0 * (2.0 * S0 - gap).max(0.0) / (left * left);
                    let hardest = match closed {
                        true => DECEL_MAX,
                        false => needed.clamp(B_COMF, DECEL_MAX),
                    };
                    let behind = idm::cruise(v.speed, v0, v.d.me.time_gap, gap, car.speed);
                    let behind = idm::soften(behind, v.speed, gap, car.speed);
                    acc = acc.min(behind.max(-hardest));
                }
            }
        }
        acc
    }
}

impl Net {
    pub fn on_freeway(&self, e: Edge) -> bool {
        is_freeway(self.class(match e {
            Edge::Lane(l) => l,
            Edge::Conn(c) => self.to(c),
        }))
    }

    /// How a car on edge `e` follows the one ahead: `idm::accel`, or its form
    /// for freeways there.
    pub fn follow(&self, e: Edge) -> fn(f64, f64, f64, f64, f64) -> f64 {
        match self.on_freeway(e) {
            true => idm::cruise,
            false => idm::accel,
        }
    }

    /// Whether car paths through `c` run on without a line to stop at.
    pub fn open(&self, c: ConnId) -> bool {
        self.freeway.open[c as usize]
    }

    /// On a motorway, which way from `lane` the lane of a driver calmer than
    /// a share `rank` of the others lies: -1 left, 1 right. Calm drivers keep
    /// right and fast ones left.
    pub fn own_lane(&self, lane: LaneId, rank: f64) -> Option<i32> {
        if self.class(lane) != RoadClass::Motorway {
            return None;
        }
        let (k, n) = self.across(lane);
        Some((((1.0 - rank) * n as f64) as usize).min(n - 1).cmp(&k) as i32)
    }

    /// A lane's place from the left among the drive lanes beside it going
    /// the same way, and how many they are.
    pub fn across(&self, lane: LaneId) -> (usize, usize) {
        let l = &self.g.lanes[lane as usize];
        let seg = &self.g.segments[l.segment as usize];
        let side = if l.forward {
            &seg.lanes_fwd
        } else {
            &seg.lanes_back
        };
        let drive = |&&x: &&LaneId| self.g.lanes[x as usize].kind == LaneKind::Drive;
        let k = side.iter().filter(drive).position(|&x| x == lane);
        (k.unwrap_or(0), side.iter().filter(drive).count().max(1))
    }
}
