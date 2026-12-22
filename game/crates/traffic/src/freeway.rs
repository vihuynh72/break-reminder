//! Freeways, where nothing stops the traffic: which lane leads on to which
//! at forks and merges so that no car cuts across another lane, and cars
//! merging in turn at speed.

use crate::idm::{self, B_COMF, DECEL_MAX, S0};
use crate::net::{curvature, flat, Net};
use crate::sim::TrafficSim;
use crate::vehicle::Edge;
use glam::{DVec2, DVec3};
use pitstop_map::graph::{ConnId, Control, LaneId, RoadClass, RoadGraph, SegId};
use std::collections::BTreeMap;

/// How far from a node roads are compared to tell which lies on the left, m.
const APART: f64 = 40.0;
/// Drivers look this far up the roads that merge with theirs, m.
const MERGE: f64 = 250.0;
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
}

fn class(g: &RoadGraph, l: LaneId) -> RoadClass {
    g.segments[g.lanes[l as usize].segment as usize].class
}

fn is_freeway(class: RoadClass) -> bool {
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

impl TrafficSim {
    /// How car `i`, `dist` meters before open connection `c`, makes room for
    /// the car that will reach the merge just before it: an acceleration no
    /// harder than there is time for.
    pub(crate) fn merge(&self, i: usize, c: ConnId, dist: f64, v0: f64) -> f64 {
        let v = &self.vehicles[i];
        let mine = dist + self.net.len(Edge::Conn(c));
        let eta = |d: f64, speed: f64| d / speed.max(3.0);
        let me = (eta(mine, v.speed), v.id);
        let mut ahead: Option<((f64, u32), f64, usize, f64)> = None;
        for rival in &self.net.freeway.rivals[c as usize] {
            for &(edge, end) in &rival.road {
                let len = self.net.len(edge);
                for e in self.range(edge).iter().filter(|e| !e.ghost()) {
                    let (car, d) = (self.car(e), end + len - e.s);
                    let its = (eta(d, car.speed), car.id);
                    if d > MERGE || its >= me {
                        continue;
                    }
                    let heads = edge == Edge::Conn(rival.conn)
                        || car.d.route.iter().take(8).any(|&r| r == rival.conn);
                    if heads && ahead.is_none_or(|a| its > a.0) {
                        ahead = Some((its, d, e.car(), rival.close));
                    }
                }
            }
        }
        let Some((_, d, k, close)) = ahead else {
            return f64::INFINITY;
        };
        let car = &self.vehicles[k];
        // Where this car will be when the other, if it is faster, gets there.
        let gap = mine - d * (v.speed / car.speed.max(0.1)).min(1.0) - f64::from(car.length);
        // The braking that opens the gap by the time the lanes close in.
        let left = eta((d - close).max(0.0), car.speed).max(0.5);
        let needed = 2.0 * (2.0 * S0 - gap).max(0.0) / (left * left);
        let hardest = needed.clamp(B_COMF, DECEL_MAX);
        idm::cruise(v.speed, v0, v.d.me.time_gap, gap, car.speed).max(-hardest)
    }
}

impl Net {
    /// How a car on edge `e` follows the one ahead: `idm::accel`, or its form
    /// for freeways there.
    pub fn follow(&self, e: Edge) -> fn(f64, f64, f64, f64, f64) -> f64 {
        let lane = match e {
            Edge::Lane(l) => l,
            Edge::Conn(c) => self.to(c),
        };
        match is_freeway(class(&self.g, lane)) {
            true => idm::cruise,
            false => idm::accel,
        }
    }

    /// Whether car paths through `c` run on without a line to stop at.
    pub fn open(&self, c: ConnId) -> bool {
        self.freeway.open[c as usize]
    }
}
