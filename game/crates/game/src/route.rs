//! Places on lanes: where to put the car, where to park, which way to go on,
//! and the quickest way somewhere.

use bevy::math::DVec3;
use pitstop_map::graph::{
    ConnId, Connection, Control, Lane, LaneId, LaneKind, RoadGraph, SegId, Turn,
};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};
use std::sync::Arc;

/// Parking keeps this far from either end of a lane, m.
const CLEAR: f64 = 10.0;
/// A parked car's side stays this far from the curb, m.
const CURB_GAP: f64 = 0.3;

/// The point `s` meters along `path` and the direction of travel there,
/// clamped to the ends.
pub fn at(path: &[DVec3], s: f64) -> (DVec3, DVec3) {
    let mut left = s.max(0.0);
    let mut end = (path[0], DVec3::NEG_Z);
    for w in path.windows(2) {
        let piece = w[0].distance(w[1]);
        if piece == 0.0 {
            continue;
        }
        let dir = (w[1] - w[0]) / piece;
        if left <= piece {
            return (w[0] + dir * left, dir);
        }
        left -= piece;
        end = (w[1], dir);
    }
    end
}

/// Yaw of a direction: 0 faces −Z, positive turns left.
pub fn yaw_of(dir: DVec3) -> f64 {
    (-dir.x).atan2(-dir.z)
}

/// The way on at the end of `lane`, by direction: `pick` 0 is straight on,
/// then right, then left, round again. A U-turn only when nothing else goes.
pub fn next(graph: &RoadGraph, lane: LaneId, pick: usize) -> Option<&Connection> {
    let conns = || {
        let outgoing = &graph.lanes[lane as usize].outgoing;
        outgoing.iter().map(|&c| &graph.connections[c as usize])
    };
    let ways: Vec<&Connection> = [Turn::Straight, Turn::Right, Turn::Left]
        .into_iter()
        .filter_map(|turn| conns().find(|c| c.turn == turn))
        .collect();
    match ways.len() {
        0 => conns().next(),
        n => Some(ways[pick % n]),
    }
}

/// The connections into `lane`.
pub fn into(graph: &RoadGraph, lane: LaneId) -> impl Iterator<Item = ConnId> + '_ {
    let l = &graph.lanes[lane as usize];
    let segment = &graph.segments[l.segment as usize];
    let node = if l.forward { segment.from } else { segment.to };
    let meet = graph.nodes[node as usize].segments.iter();
    meet.map(|&s| &graph.segments[s as usize])
        .flat_map(|s| s.lanes_fwd.iter().chain(&s.lanes_back))
        .flat_map(|&k| &graph.lanes[k as usize].outgoing)
        .copied()
        .filter(move |&c| graph.connections[c as usize].to == lane)
}

/// A place to park about `ahead` meters down the road from `along` on `lane`,
/// going straight on at junctions: the ground point and yaw for a car
/// `half_width` wide at the right-hand curb, clear of the intersections,
/// and of the mouths, crosswalks and bus stops where no car parks: at the
/// nearest place beside the lane that is not kept clear, else along the
/// street at the first that is not, or back the way it came from a dead end.
pub fn curb_spot(
    graph: &RoadGraph,
    mut lane: LaneId,
    along: f64,
    ahead: f64,
    half_width: f64,
) -> (DVec3, f64) {
    let mut s = along + ahead;
    for _ in 0..20 {
        let length = f64::from(graph.lanes[lane as usize].length);
        match next(graph, lane, 0) {
            Some(conn) if s > length - CLEAR => {
                s = (s - length).max(CLEAR);
                lane = conn.to;
            }
            _ => break,
        }
    }
    // On along the street, or failing that, back the way it came,
    // preferring straight on.
    let way = |lane: LaneId, back: bool| match back {
        false => next(graph, lane, 0).map(|c| c.to),
        true => into(graph, lane)
            .map(|c| (graph.connections[c as usize].turn != Turn::Straight, c))
            .min()
            .map(|(_, c)| graph.connections[c as usize].from),
    };
    let mut kept = None;
    for back in [false, true] {
        let (mut lane, mut s) = (lane, s);
        for _ in 0..20 {
            match beside(graph, lane, s, half_width) {
                Ok(spot) => return spot,
                Err(spot) => _ = kept.get_or_insert(spot),
            }
            let Some(on) = way(lane, back) else {
                break;
            };
            (lane, s) = (on, if back { f64::INFINITY } else { CLEAR });
        }
    }
    kept.expect("a lane was looked at")
}

/// The spot at the right-hand curb beside `s` m along `lane`, clear of the
/// intersections, for a car `half_width` wide: in the free bay nearest it
/// in a parking lane, else at the nearest place whose curb is not kept
/// clear; or, as an error, the spot beside `s` when the whole curb is.
fn beside(
    graph: &RoadGraph,
    lane: LaneId,
    s: f64,
    half_width: f64,
) -> Result<(DVec3, f64), (DVec3, f64)> {
    use crate::world::parked;
    let l = &graph.lanes[lane as usize];
    let segment = &graph.segments[l.segment as usize];
    let side = if l.forward {
        &segment.lanes_fwd
    } else {
        &segment.lanes_back
    };
    let length = f64::from(l.length);
    let (lo, hi) = (CLEAR.min(length / 2.0), (length - CLEAR).max(length / 2.0));
    let s = s.clamp(lo, hi);
    // The rightmost lane going this way. One-way streets have lanes, such
    // as parking, on both sides of the centerline, so the order says nothing.
    let along = |o: &Lane| at(&o.path, s * f64::from(o.length) / length.max(1e-9));
    let (here, ahead) = at(&l.path, s);
    let right_of_here = |o: &&Lane| (along(o).0 - here).dot(DVec3::new(-ahead.z, 0.0, ahead.x));
    let outer = side
        .iter()
        .map(|&k| &graph.lanes[k as usize])
        .max_by(|a, b| right_of_here(a).total_cmp(&right_of_here(b)))
        .unwrap_or(l);
    let scale = f64::from(outer.length) / length.max(1e-9);
    let (s, lo, hi) = (s * scale, lo * scale, hi * scale);
    // Every half meter out from `s` either way, the nearest not kept clear.
    let open = || {
        (0..)
            .map(|k| 0.5 * f64::from(k))
            .take_while(|d| s - d >= lo || s + d <= hi)
            .flat_map(|d| [s + d, s - d])
            .filter(|t| (lo..=hi).contains(t))
            .find(|&t| !parked::kept_clear(graph, outer, t))
    };
    let found = match outer.kind {
        // In a bay the parked cars leave free.
        LaneKind::Parking => parked::room(graph, outer, s).or_else(open),
        _ => open(),
    };
    let (p, dir) = at(&outer.path, found.unwrap_or(s));
    let right = DVec3::new(-dir.z, 0.0, dir.x);
    let shift = match outer.kind {
        LaneKind::Parking => 0.0,
        _ => (f64::from(outer.width) / 2.0 - half_width - CURB_GAP).max(0.0),
    };
    let spot = (p + right * shift, yaw_of(dir));
    found.map(|_| spot).ok_or(spot)
}

pub type WayId = u32;

/// A segment driven one way: its drive lanes side by side, between which a
/// driver changes lanes freely.
#[derive(Debug, Clone)]
pub struct Way {
    pub segment: SegId,
    pub forward: bool,
    pub lanes: Vec<LaneId>,
    pub length: f64,
    /// The speed limit, m/s.
    pub speed: f64,
}

/// The ways of a road graph and the turns between them. Only connections
/// join ways, so a route never runs against a one-way street nor makes a
/// turn the map does not allow. A clone shares the lists, for a thread that
/// plans.
#[derive(Clone)]
pub struct Ways {
    pub list: Arc<Vec<Way>>,
    pub of_lane: Arc<Vec<Option<WayId>>>,
    /// From each way: each way it leads to, and a connection into it.
    pub out: Arc<Vec<Vec<(WayId, ConnId)>>>,
    /// No drive gets ahead faster than this, m/s: the highest speed of any,
    /// and a little for the lanes changed at no cost where two ways meet.
    fastest: f64,
}

impl Ways {
    pub fn new(graph: &RoadGraph) -> Self {
        let mut list = Vec::new();
        let mut of_lane = vec![None; graph.lanes.len()];
        for (s, segment) in graph.segments.iter().enumerate() {
            for (forward, lanes) in [(true, &segment.lanes_fwd), (false, &segment.lanes_back)] {
                let drive: Vec<LaneId> = lanes
                    .iter()
                    .copied()
                    .filter(|&l| graph.lanes[l as usize].kind == LaneKind::Drive)
                    .collect();
                let Some(&first) = drive.first() else {
                    continue;
                };
                for &l in &drive {
                    of_lane[l as usize] = Some(list.len() as WayId);
                }
                list.push(Way {
                    segment: s as SegId,
                    forward,
                    lanes: drive,
                    length: f64::from(graph.lanes[first as usize].length),
                    speed: f64::from(segment.speed_limit).max(SLOWEST),
                });
            }
        }
        let out = list
            .iter()
            .map(|way: &Way| {
                let mut next: Vec<(WayId, ConnId)> = Vec::new();
                for &l in &way.lanes {
                    for &c in &graph.lanes[l as usize].outgoing {
                        let to = of_lane[graph.connections[c as usize].to as usize];
                        if let Some(w) = to.filter(|w| !next.iter().any(|n| n.0 == *w)) {
                            next.push((w, c));
                        }
                    }
                }
                next
            })
            .collect();
        Ways {
            fastest: 1.05 * list.iter().map(|w| w.speed).fold(TURN_SPEED, f64::max),
            list: Arc::new(list),
            of_lane: Arc::new(of_lane),
            out: Arc::new(out),
        }
    }
}

impl Ways {
    /// The same without turning back where a road ends, for which a car that
    /// drives itself has no room.
    pub fn onward(&self, graph: &RoadGraph) -> Self {
        let on = |o: &&(WayId, ConnId)| graph.connections[o.1 as usize].turn != Turn::UTurn;
        let out = self.out.iter();
        let out = out.map(|ways| ways.iter().filter(on).copied().collect());
        Ways {
            out: Arc::new(out.collect()),
            ..self.clone()
        }
    }
}

/// Routes count no road slower than this, m/s.
const SLOWEST: f64 = 5.0;
/// Speed through intersections, m/s.
const TURN_SPEED: f64 = 7.0;

/// Seconds to take a connection: its length at turning speed, plus time to
/// slow for a turn or wait for a gap, a light or a stop sign. The extra for
/// turns also makes routes with fewer turns win when times are close.
fn turn_cost(graph: &RoadGraph, c: ConnId) -> f64 {
    let conn = &graph.connections[c as usize];
    let turn = match conn.turn {
        Turn::Straight => 0.0,
        Turn::Right => 5.0,
        Turn::Left => 10.0,
        Turn::UTurn => 30.0,
    };
    let wait = match graph.nodes[conn.node as usize].control {
        Control::Signal(_) => 8.0,
        Control::Stop | Control::AllWayStop if conn.stop => 5.0,
        _ => 0.0,
    };
    f64::from(conn.length) / TURN_SPEED + turn + wait
}

/// One way of a route and the lane to be in along it.
#[derive(Debug, Clone, PartialEq)]
pub struct Leg {
    pub way: WayId,
    /// The connection into it; `None` for the first.
    pub via: Option<ConnId>,
    pub lane: LaneId,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Route {
    pub legs: Vec<Leg>,
    /// Meters along the first way where it starts, and along the last where
    /// it ends.
    pub from: f64,
    pub to: f64,
    /// Seconds it takes.
    pub time: f64,
}

/// The quickest route from `along` meters into `lane` to any of `goals`,
/// each a way and meters along it.
pub fn plan(
    graph: &RoadGraph,
    ways: &Ways,
    start: (LaneId, f64),
    goals: &[(WayId, f64)],
) -> Option<Route> {
    search(graph, ways, start, goals, ways.fastest)
}

/// Looks first where a drive on at `fastest` m/s straight to the goals would
/// get there soonest, so a route across a whole map does not look at all of
/// it.
fn search(
    graph: &RoadGraph,
    ways: &Ways,
    (lane, along): (LaneId, f64),
    goals: &[(WayId, f64)],
    fastest: f64,
) -> Option<Route> {
    #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
    enum State {
        /// On the starting way, the goal ahead.
        Ahead,
        Enter(WayId),
        Arrive(WayId),
    }
    let first = ways.of_lane[lane as usize]?;
    let mut on: HashMap<WayId, Vec<f64>> = HashMap::new();
    let (mut lo, mut hi) = (DVec3::INFINITY, DVec3::NEG_INFINITY);
    let path = |w: WayId| &graph.lanes[ways.list[w as usize].lanes[0] as usize].path;
    if goals.is_empty() {
        return None;
    }
    for &(w, a) in goals {
        on.entry(w).or_default().push(a);
        let (p, _) = at(path(w), a);
        (lo, hi) = (lo.min(p), hi.max(p));
    }
    let goal = |w: WayId, from: f64| {
        let ahead = on.get(&w)?.iter().copied().filter(|&a| a >= from);
        ahead.reduce(f64::min)
    };
    // No drive from the start of a way to a goal takes less.
    let least = |w: WayId| {
        let p = path(w)[0];
        p.distance(p.clamp(lo, hi)) / fastest
    };
    let n = ways.list.len();
    // Seconds to enter each way, and the way and connection it came from;
    // no way means the end of the starting way.
    let mut best = vec![f64::INFINITY; n];
    let mut came: Vec<Option<(Option<WayId>, ConnId)>> = vec![None; n];
    let mut heap = BinaryHeap::new();
    // Times are never negative, so their bits sort as they do.
    let push = |heap: &mut BinaryHeap<_>, t: f64, s: State| heap.push(Reverse((t.to_bits(), s)));
    let way = &ways.list[first as usize];
    if let Some(a) = goal(first, along) {
        push(&mut heap, (a - along) / way.speed, State::Ahead);
    }
    let mut leave =
        |heap: &mut BinaryHeap<_>, best: &mut Vec<f64>, from: Option<WayId>, w: WayId, t: f64| {
            for &(next, c) in &ways.out[w as usize] {
                let t = t + turn_cost(graph, c);
                if t < best[next as usize] {
                    best[next as usize] = t;
                    came[next as usize] = Some((from, c));
                    push(heap, t + least(next), State::Enter(next));
                }
            }
        };
    leave(
        &mut heap,
        &mut best,
        None,
        first,
        (way.length - along).max(0.0) / way.speed,
    );
    while let Some(Reverse((bits, state))) = heap.pop() {
        let t = f64::from_bits(bits);
        let last = match state {
            State::Ahead => first,
            State::Arrive(w) => w,
            State::Enter(w) => {
                let entered = best[w as usize];
                // Entered sooner another way since.
                if t > entered + least(w) {
                    continue;
                }
                let way = &ways.list[w as usize];
                if let Some(a) = goal(w, 0.0) {
                    push(&mut heap, entered + a / way.speed, State::Arrive(w));
                }
                let end = entered + way.length / way.speed;
                leave(&mut heap, &mut best, Some(w), w, end);
                continue;
            }
        };
        let mut chain = vec![(last, None)];
        let mut w = last;
        while state != State::Ahead {
            let (from, c) = came[w as usize].expect("an entered way came from somewhere");
            chain.last_mut().unwrap().1 = Some(c);
            w = from.unwrap_or(first);
            chain.push((w, None));
            if from.is_none() {
                break;
            }
        }
        chain.reverse();
        let lane_of = |k: usize| match (chain.get(k + 1), chain[k].1) {
            (Some(&(_, Some(c))), _) => graph.connections[c as usize].from,
            (None, Some(c)) => graph.connections[c as usize].to,
            _ => lane,
        };
        let legs = (0..chain.len())
            .map(|k| Leg {
                way: chain[k].0,
                via: chain[k].1,
                lane: lane_of(k),
            })
            .collect();
        let to = goal(last, if state == State::Ahead { along } else { 0.0 });
        return Some(Route {
            legs,
            from: along,
            to: to.expect("arrived at a goal"),
            time: t,
        });
    }
    None
}

/// Seconds to drive from `along` meters into `lane` to the start of each way,
/// infinite where no road leads.
pub fn reach(graph: &RoadGraph, ways: &Ways, (lane, along): (LaneId, f64)) -> Vec<f64> {
    let mut best = vec![f64::INFINITY; ways.list.len()];
    let mut heap = BinaryHeap::new();
    let leave = |heap: &mut BinaryHeap<_>, best: &mut Vec<f64>, w: WayId, t: f64| {
        for &(next, c) in &ways.out[w as usize] {
            let t = t + turn_cost(graph, c);
            if t < best[next as usize] {
                best[next as usize] = t;
                heap.push(Reverse((t.to_bits(), next)));
            }
        }
    };
    if let Some(first) = ways.of_lane[lane as usize] {
        let way = &ways.list[first as usize];
        let t = (way.length - along).max(0.0) / way.speed;
        leave(&mut heap, &mut best, first, t);
    }
    while let Some(Reverse((bits, w))) = heap.pop() {
        let (t, way) = (f64::from_bits(bits), &ways.list[w as usize]);
        if t == best[w as usize] {
            leave(&mut heap, &mut best, w, t + way.length / way.speed);
        }
    }
    best
}

/// A route drawn out: points along its lanes and connections, each with
/// meters from the start, and where each leg's lane starts and ends.
#[derive(Debug, Clone, Default)]
pub struct Line {
    pub points: Vec<DVec3>,
    pub s: Vec<f64>,
    pub legs: Vec<(f64, f64)>,
}

impl Line {
    pub fn new(graph: &RoadGraph, route: &Route) -> Self {
        let mut line = Line::default();
        let last = route.legs.len() - 1;
        for (k, leg) in route.legs.iter().enumerate() {
            if let Some(c) = leg.via {
                line.extend(&graph.connections[c as usize].path);
            }
            let path = &graph.lanes[leg.lane as usize].path;
            let from = if k == 0 { route.from } else { 0.0 };
            let to = if k == last {
                route.to
            } else {
                f64::from(graph.lanes[leg.lane as usize].length)
            };
            let start = line.length();
            line.extend(&slice(path, from, to.max(from)));
            line.legs.push((start, line.length()));
        }
        line
    }

    fn extend(&mut self, points: &[DVec3]) {
        for &p in points {
            match self.points.last() {
                Some(q) if q.distance(p) < 0.05 => {}
                Some(&q) => {
                    let s = self.length() + q.distance(p);
                    self.points.push(p);
                    self.s.push(s);
                }
                None => {
                    self.points.push(p);
                    self.s.push(0.0);
                }
            }
        }
    }

    pub fn length(&self) -> f64 {
        self.s.last().copied().unwrap_or(0.0)
    }

    /// The point `s` meters along.
    pub fn at(&self, s: f64) -> DVec3 {
        let k = self
            .s
            .partition_point(|&x| x < s)
            .clamp(1, self.s.len().max(2) - 1);
        let Some(&b) = self.points.get(k) else {
            return self.points.first().copied().unwrap_or_default();
        };
        let (a, sa, sb) = (self.points[k - 1], self.s[k - 1], self.s[k]);
        a.lerp(b, ((s - sa) / (sb - sa).max(1e-9)).clamp(0.0, 1.0))
    }

    /// The point of the line between `from` and `to` meters nearest `p` on
    /// the ground plane: meters along, and meters away.
    pub fn locate(&self, p: DVec3, from: f64, to: f64) -> Option<(f64, f64)> {
        let flat = |v: DVec3| v.with_y(0.0);
        (1..self.points.len())
            .filter(|&k| self.s[k] >= from && self.s[k - 1] <= to)
            .map(|k| {
                let (a, b) = (flat(self.points[k - 1]), flat(self.points[k]));
                let ab = b - a;
                let t = ((flat(p) - a).dot(ab) / ab.length_squared().max(1e-9)).clamp(0.0, 1.0);
                let s = self.s[k - 1] + t * (self.s[k] - self.s[k - 1]);
                (s, flat(p).distance(a + ab * t))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
    }
}

/// Seconds a driver takes over changing one lane, and to spare in the lane
/// wanted before the way ends.
const CHANGE: f64 = 5.0;
/// The middles of lanes side by side lie about this far apart, m.
const LANE: f64 = 3.6;
/// A joint of two stretches that shifts a car by fewer lanes than this is
/// driven through in its lane.
const SLIP: f64 = 1.5;

/// The lanes to drive a stretch of a route in: on in the car's own for as
/// long as it goes the route's way, then over in time to the nearest that
/// does.
pub struct Course {
    /// The first of the route's legs in the stretch.
    first: usize,
    legs: Vec<Stay>,
}

/// The lane a leg is driven in and the one to change to beside it, the same
/// where there is no change; the connections out of the two; and from where
/// to where along the route's line the change goes, which may begin some
/// legs before and end some after.
struct Stay {
    from: LaneId,
    to: LaneId,
    on: Option<[ConnId; 2]>,
    change: (f64, f64),
}

impl Course {
    /// From `lane`, one of leg `first`'s, and `done` meters along the
    /// route's `line`, to `until` meters along it.
    pub fn new(
        graph: &RoadGraph,
        ways: &Ways,
        (route, line): (&Route, &Line),
        (first, lane): (usize, LaneId),
        (done, until): (f64, f64),
    ) -> Self {
        let way = |k: usize| &ways.list[route.legs[first + k].way as usize];
        let end = |l: LaneId| *graph.lanes[l as usize].path.last().unwrap();
        // Lanes to change by from one to another.
        let over = |a: LaneId, b: LaneId| (end(a).distance(end(b)) / LANE).round();
        let onto = |c: ConnId| graph.connections[c as usize].to;
        let straight = |c: ConnId| graph.connections[c as usize].turn == Turn::Straight;
        // How many lanes a connection slips sideways, where lanes fork or merge,
        // against the way the road itself bends there.
        let slip = |c: ConnId| {
            let conn = &graph.connections[c as usize];
            let (a, from) = at(&graph.lanes[conn.from as usize].path, f64::INFINITY);
            let (b, to) = at(&graph.lanes[conn.to as usize].path, 0.0);
            let dir = (from + to).normalize_or_zero();
            let by = (b - a).dot(DVec3::new(-dir.z, 0.0, dir.x)).abs() / LANE;
            if straight(c) {
                by
            } else {
                0.0
            }
        };
        let legs = line.legs.iter().skip(first + 1);
        let last = legs.take_while(|l| l.0 < until).count();
        // The ways out of each leg onto the next, the straightest first: the
        // lane, the connection and its slip.
        let outs: Vec<Vec<(LaneId, ConnId, f64)>> = (0..last)
            .map(|k| {
                let next = Some(route.legs[first + k + 1].way);
                let lanes = way(k).lanes.iter();
                let conns = lanes.flat_map(|&l| graph.lanes[l as usize].outgoing.iter());
                let on = conns.filter(|&&c| ways.of_lane[onto(c) as usize] == next);
                let from = |c: ConnId| graph.connections[c as usize].from;
                let mut outs: Vec<_> = on.map(|&c| (from(c), c, slip(c))).collect();
                outs.sort_by(|a, b| a.2.total_cmp(&b.2));
                outs
            })
            .collect();
        // The lanes of each leg that go the route's way with no change from
        // there on, and how. Where none does, those that lead onto the next
        // leg at all, and there the nearest to one that does.
        let mut good: Vec<HashMap<LaneId, ConnId>> = vec![HashMap::new(); last];
        for k in (0..last).rev() {
            let next = good.get(k + 1);
            let leads = |c: ConnId| next.is_none_or(|g| g.contains_key(&onto(c)));
            let mut on: Vec<_> = outs[k]
                .iter()
                .filter(|o| o.2 < SLIP && leads(o.1))
                .collect();
            if on.is_empty() {
                let far = |c: ConnId| {
                    let to = next.into_iter().flat_map(|g| g.keys());
                    to.map(|&g| over(onto(c), g)).fold(f64::INFINITY, f64::min)
                };
                on = outs[k].iter().collect();
                on.sort_by(|a, b| far(a.1).total_cmp(&far(b.1)));
            }
            let mut here = HashMap::new();
            for &&(l, c, _) in &on {
                here.entry(l).or_insert(c);
            }
            good[k] = here;
        }
        let mut legs: Vec<Stay> = Vec::new();
        let mut own = lane;
        while legs.len() < last {
            let k = legs.len();
            if let Some(&c) = good[k].get(&own) {
                legs.push(Stay {
                    from: own,
                    to: own,
                    on: Some([c; 2]),
                    change: (0.0, 1.0),
                });
                own = onto(c);
                continue;
            }
            // On in it to where it leaves the route,
            let mut kept: Vec<(LaneId, ConnId)> = Vec::new();
            let on = |j: usize, own: LaneId| outs[j].iter().find(|o| o.0 == own && o.2 < SLIP);
            while let Some(&(_, c, _)) = on(k + kept.len(), own) {
                kept.push((own, c));
                own = onto(c);
            }
            let j = k + kept.len();
            // and by then over to the nearest that goes on from there,
            let near = |a: &LaneId, b: &LaneId| {
                let far = over(own, *a).total_cmp(&over(own, *b));
                far.then(a.cmp(b))
            };
            let to = *good[j]
                .keys()
                .min_by(|a, b| near(a, b))
                .expect("a leg leads on");
            let (by, till) = (over(own, to), line.legs[first + j].1);
            let wanted = till - (by + 1.0) * CHANGE * way(j).speed;
            // from as far back as that one runs beside.
            let mut beside = vec![(to, good[j][&to])];
            let mut b = j;
            while b > k && wanted < line.legs[first + b].0 && straight(kept[b - 1 - k].1) {
                let next = beside[beside.len() - 1].0;
                let into = outs[b - 1].iter().find(|o| onto(o.1) == next && o.2 < SLIP);
                let Some(&(l, c, _)) = into.filter(|o| o.0 != kept[b - 1 - k].0) else {
                    break;
                };
                beside.push((l, c));
                b -= 1;
            }
            let start = wanted.max(line.legs[first + b].0).max(done);
            let change = (start, start + (till - start) * by / (by + 1.0));
            for i in k..=j {
                let (from, on) = kept.get(i - k).copied().unwrap_or((own, beside[0].1));
                let (to, aside) = if i < b { (from, on) } else { beside[j - i] };
                legs.push(Stay {
                    from,
                    to,
                    on: Some([on, aside]),
                    change,
                });
            }
            own = onto(beside[0].1);
        }
        legs.push(Stay {
            from: own,
            to: own,
            on: None,
            change: (0.0, 1.0),
        });
        Course { first, legs }
    }

    /// The lane it starts in.
    pub fn lane(&self) -> LaneId {
        self.legs[0].from
    }

    /// The point in the lanes to drive in, `s` meters along the route's line.
    pub fn at(&self, graph: &RoadGraph, (route, line): (&Route, &Line), s: f64) -> DVec3 {
        let k = line.legs.iter().position(|l| l.1 >= s);
        let k = k.unwrap_or(line.legs.len() - 1);
        let from = line.legs[k].0;
        let leg = |k: usize| self.legs.get(k.checked_sub(self.first)?);
        let (stay, points) = if s < from {
            // Between two legs.
            let before = k.checked_sub(1).and_then(leg);
            let Some((stay, on)) = before.and_then(|l| Some((l, l.on?))) else {
                return line.at(s);
            };
            let start = line.legs[k - 1].1;
            let share = (s - start) / (from - start);
            let along = |c: ConnId| {
                let conn = &graph.connections[c as usize];
                at(&conn.path, share * f64::from(conn.length)).0
            };
            (stay, on.map(along))
        } else {
            let Some(stay) = leg(k) else {
                return line.at(s);
            };
            // As far along either lane as along the route's own.
            let own = f64::from(graph.lanes[route.legs[k].lane as usize].length);
            let start = if k == 0 { route.from } else { 0.0 };
            let share = (start + s - from) / own.max(1e-9);
            let along = |l: LaneId| {
                let lane = &graph.lanes[l as usize];
                at(&lane.path, share * f64::from(lane.length)).0
            };
            (stay, [stay.from, stay.to].map(along))
        };
        let (a, b) = stay.change;
        let t = ((s - a) / (b - a).max(1e-9)).clamp(0.0, 1.0);
        points[0].lerp(points[1], t * t * (3.0 - 2.0 * t))
    }
}

/// The part of `path` from `a` to `b` meters along.
fn slice(path: &[DVec3], a: f64, b: f64) -> Vec<DVec3> {
    let mut out = vec![at(path, a).0];
    let mut s = 0.0;
    for w in path.windows(2) {
        s += w[0].distance(w[1]);
        if s > a && s < b {
            out.push(w[1]);
        }
    }
    out.push(at(path, b).0);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use pitstop_map::fixtures::grid_city;
    use pitstop_map::graph::{Node, RoadClass, Segment};
    use std::f64::consts::FRAC_PI_2;

    #[test]
    fn looking_toward_the_goal_first_finds_as_quick_a_route() {
        let mut graph = grid_city(9);
        // Some streets quick and some slow, so the shortest is not always it.
        for (id, s) in graph.segments.iter_mut().enumerate() {
            s.speed_limit = [29.0, 11.0, 6.0, 16.0, 11.0][id % 5];
        }
        let ways = Ways::new(&graph);
        let last = ways.list.len() as WayId - 1;
        for (from, to) in (0..=last).step_by(7).zip((0..=last).rev().step_by(5)) {
            let start = (ways.list[from as usize].lanes[0], 20.0);
            let goals = [(to, 30.0), (to / 2, 50.0)];
            let time = |fastest| search(&graph, &ways, start, &goals, fastest).map(|r| r.time);
            let (quick, all) = (time(ways.fastest), time(f64::INFINITY));
            assert!(
                (quick.unwrap() - all.unwrap()).abs() < 1e-6,
                "{quick:?} {all:?}"
            );
        }
    }

    #[test]
    fn walks_paths_and_finds_curbs() {
        let path = [
            DVec3::ZERO,
            DVec3::new(0.0, 0.0, -10.0),
            DVec3::new(-5.0, 0.0, -10.0),
        ];
        assert_eq!(at(&path, 4.0), (DVec3::new(0.0, 0.0, -4.0), DVec3::NEG_Z));
        assert_eq!(
            at(&path, 12.0),
            (DVec3::new(-2.0, 0.0, -10.0), DVec3::NEG_X)
        );
        assert_eq!(at(&path, 99.0).0, path[2]);
        assert_eq!(yaw_of(DVec3::NEG_Z), 0.0);
        assert!((yaw_of(DVec3::NEG_X) - FRAC_PI_2).abs() < 1e-12);

        // The first street runs east with one 3.3 m lane each way, 104 m long.
        let graph = grid_city(3);
        let lane = graph.segments[0].lanes_fwd[0];
        let path = &graph.lanes[lane as usize].path;
        let (spot, yaw) = curb_spot(&graph, lane, 10.0, 60.0, 0.9);
        assert!((yaw + FRAC_PI_2).abs() < 1e-9, "{yaw}");
        assert!((spot.x - (path[0].x + 70.0)).abs() < 1e-9, "{spot}");
        // Half a meter right of the lane's middle: 0.3 m from the curb.
        assert!((spot.z - (path[0].z + 0.45)).abs() < 1e-6, "{spot}");

        // Past the end it carries on along the next street, clear of the junction.
        let (spot, _) = curb_spot(&graph, lane, 90.0, 60.0, 0.9);
        let after = &graph.lanes[next(&graph, lane, 0).unwrap().to as usize].path;
        assert!(spot.x > after[0].x + 9.0 && (spot.z - after[0].z - 0.45).abs() < 1e-6);

        // Ways on vary by direction: east into node 5, where four streets meet.
        let into = graph.segments.iter().find(|s| (s.from, s.to) == (4, 5));
        let east = into.unwrap().lanes_fwd[0];
        let turn = |pick| next(&graph, east, pick).unwrap().turn;
        assert_eq!(
            [turn(0), turn(1), turn(2), turn(3)],
            [Turn::Straight, Turn::Right, Turn::Left, Turn::Straight]
        );

        // A parking lane listed last but lying left of the drive lane, as on
        // one-way streets, is not the curb.
        let mut graph = grid_city(1);
        let mut left = graph.lanes[lane as usize].clone();
        left.kind = LaneKind::Parking;
        left.path.iter_mut().for_each(|p| p.z -= 2.85);
        graph.lanes.push(left);
        let id = graph.lanes.len() as LaneId - 1;
        graph.segments[0].lanes_fwd.push(id);
        let (spot, _) = curb_spot(&graph, lane, 10.0, 60.0, 0.9);
        let path = &graph.lanes[lane as usize].path;
        assert!((spot.z - (path[0].z + 0.45)).abs() < 1e-6, "{spot}");
    }

    /// A mall's mouth across the curb where the car would pull over, on a
    /// street with no parking lane: it pulls over on the same curb just
    /// clear of the mouth and its flared curb, as a parked car would; and
    /// past a curb kept clear its whole length, on along the street.
    #[test]
    fn pulls_over_clear_of_a_mouth() {
        use crate::world::parked;
        use pitstop_map::graph::Driveway;
        let mut graph = grid_city(3);
        let lane = graph.segments[0].lanes_fwd[0];
        let start = graph.lanes[lane as usize].path[0];
        let (spot, yaw) = curb_spot(&graph, lane, 10.0, 60.0, 0.9);
        // 4 m wide, leaving the street south from its curb.
        let mouth = |x: f64, width: f64| Driveway {
            from: DVec3::new(x, 0.0, start.z + 1.65),
            to: DVec3::new(x, 0.0, start.z + 11.65),
            width,
        };
        graph.driveways.push(mouth(spot.x, 4.0));
        let (moved, turned) = curb_spot(&graph, lane, 10.0, 60.0, 0.9);
        assert!((moved.z - spot.z).abs() < 1e-9 && turned == yaw, "{moved}");
        // Half a bay, half the mouth and its flare away, to the half meter.
        let off = (moved.x - spot.x).abs();
        assert!((5.7..=6.7).contains(&off), "{off}");
        let l = &graph.lanes[lane as usize];
        assert!(!parked::kept_clear(&graph, l, moved.x - start.x));
        for along in (0..38).map(|k| f64::from(k) * 2.5) {
            let (p, _) = curb_spot(&graph, lane, along, 0.0, 0.9);
            assert!((p.x - spot.x).abs() > 5.7, "{along}: {p}");
        }
        // The whole street's curb kept clear: on past the junction.
        graph.driveways[0] = mouth(start.x + 52.0, 104.0);
        let (on, _) = curb_spot(&graph, lane, 10.0, 60.0, 0.9);
        let after = &graph.lanes[next(&graph, lane, 0).unwrap().to as usize].path;
        assert!((on.x - after[0].x - CLEAR).abs() < 1e-6, "{on}");
    }

    /// On the map pack at `PITSTOP_PACK`, with the campus's driveways:
    /// from every 5 m along each lane of the streets downtown and round the
    /// campus, neither the spot the car pulls over to there nor the bay
    /// marked down the road puts any of the car's length in a mouth, on a
    /// crosswalk or in a bus stop. Run with `PITSTOP_PACK=<pack> cargo test
    /// -p pitstop-game pull_overs_on_the_map -- --ignored --nocapture`.
    #[test]
    #[ignore = "needs the downtown pack"]
    fn pull_overs_on_the_map_keep_out_of_mouths_crosswalks_and_stops() {
        use crate::world::{parked, WorldSource};
        use bevy::math::DVec2;
        use pitstop_map::index::LaneIndex;
        let pack = pitstop_map::pack::Pack::open(std::env::var("PITSTOP_PACK").unwrap()).unwrap();
        let graph = crate::world::campus::Grounds::new(pack).graph();
        let index = LaneIndex::new(&graph);
        let flat = |p: DVec3| DVec2::new(p.x, p.z);
        // What a car 4.5 m long standing at `p` facing `yaw` is in.
        let blocked = |(p, yaw): (DVec3, f64)| -> Option<String> {
            let (lane, _) = index.nearest(p, yaw)?;
            let segment = &graph.segments[graph.lanes[lane as usize].segment as usize];
            let ahead = DVec2::new(-yaw.sin(), -yaw.cos());
            let body: Vec<DVec2> = (0..=9)
                .map(|k| flat(p) + ahead * (-2.25 + 0.5 * f64::from(k)))
                .collect();
            // The parking lane on the mouth's own side of the street.
            let mouth = |q: &DVec2| {
                graph
                    .driveways
                    .iter()
                    .any(|d| parked::in_mouth(d, *q, 4.5, 0.0))
            };
            // Over the last meters of its street, or in the junction past them.
            let crossing = |q: &DVec2| parked::on_crosswalk(segment, *q, 0.0);
            let mut lanes = segment.lanes_fwd.iter().chain(&segment.lanes_back);
            let stop = lanes.any(|&l| {
                let l = &graph.lanes[l as usize];
                l.kind == LaneKind::Parking
                    && parked::bays(l, &graph).iter().any(|&(s, bay)| {
                        let (q, dir) = at(&l.path, s);
                        let off = flat(p) - flat(q);
                        matches!(bay, parked::Bay::Bus | parked::Bay::Clear)
                            && off.dot(flat(dir)).abs() < 3.1
                            && off.perp_dot(flat(dir)).abs() < f64::from(l.width) / 2.0
                    })
            });
            let on = &segment.name;
            if body.iter().any(mouth) {
                Some(format!("a mouth, on {on}"))
            } else if body.iter().any(crossing) {
                Some(format!("a crosswalk on {on}"))
            } else {
                stop.then(|| format!("a bus stop or kept-clear bay on {on}"))
            }
        };
        let near = |p: &DVec3| (-300.0..1300.0).contains(&p.x) && (-700.0..600.0).contains(&p.z);
        let (mut spots, mut bad) = (0, Vec::new());
        for (lane, l) in graph.lanes.iter().enumerate() {
            if l.kind != LaneKind::Drive || !l.path.iter().any(near) {
                continue;
            }
            for along in (0..)
                .map(|k| 5.0 * f64::from(k))
                .take_while(|&s| s < f64::from(l.length))
            {
                for ahead in [0.0, 60.0] {
                    let spot = curb_spot(&graph, lane as LaneId, along, ahead, 0.9);
                    if let Some(what) = blocked(spot) {
                        bad.push(format!(
                            "{:.1} from {along} m along lane {lane}: {what}",
                            spot.0
                        ));
                    }
                    spots += 1;
                }
            }
        }
        println!("{spots} spots, {} kept clear", bad.len());
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }

    /// The way along `segment` running from node `a` to node `b`.
    fn way(graph: &RoadGraph, ways: &Ways, a: u32, b: u32) -> WayId {
        let (s, segment) = graph
            .segments
            .iter()
            .enumerate()
            .find(|(_, s)| (s.from, s.to) == (a, b) || (s.from, s.to) == (b, a))
            .unwrap();
        let forward = segment.from == a;
        ways.list
            .iter()
            .position(|w| w.segment as usize == s && w.forward == forward)
            .unwrap() as WayId
    }

    /// Every leg follows from the last through a connection the map has,
    /// out of a lane of the one and into a lane of the next.
    fn legal(graph: &RoadGraph, ways: &Ways, route: &Route) {
        for pair in route.legs.windows(2) {
            let c = &graph.connections[pair[1].via.unwrap() as usize];
            assert!(ways.list[pair[0].way as usize].lanes.contains(&c.from));
            assert!(ways.list[pair[1].way as usize].lanes.contains(&c.to));
            assert!(graph.lanes[c.from as usize]
                .outgoing
                .contains(&pair[1].via.unwrap()));
        }
    }

    fn turns(graph: &RoadGraph, route: &Route) -> usize {
        let turn = |l: &Leg| l.via.map(|c| graph.connections[c as usize].turn);
        route
            .legs
            .iter()
            .filter(|l| !matches!(turn(l), None | Some(Turn::Straight)))
            .count()
    }

    #[test]
    fn plans_the_quickest_legal_route() {
        // Nodes run 0 to 15, west to east and north to south, 120 m apart.
        let graph = grid_city(3);
        let ways = Ways::new(&graph);
        let start = ways.list[way(&graph, &ways, 0, 1) as usize].lanes[0];
        // Ahead on the same street: no turns.
        let goal = (way(&graph, &ways, 2, 3), 50.0);
        let route = plan(&graph, &ways, (start, 10.0), &[goal]).unwrap();
        legal(&graph, &ways, &route);
        assert_eq!(route.legs.len(), 3);
        assert_eq!((route.from, route.to), (10.0, 50.0));
        assert_eq!(turns(&graph, &route), 0);
        let line = Line::new(&graph, &route);
        assert!((line.length() - (94.0 + 16.0 * 2.0 + 104.0 + 50.0)).abs() < 3.0);
        assert!(
            line.at(0.0)
                .distance(at(&graph.lanes[start as usize].path, 10.0).0)
                < 1e-6
        );

        // To the far corner: every way there is as long, so one turn wins.
        let goal = (way(&graph, &ways, 11, 15), 50.0);
        let route = plan(&graph, &ways, (start, 10.0), &[goal]).unwrap();
        legal(&graph, &ways, &route);
        assert_eq!(turns(&graph, &route), 1);

        // A goal behind on the same way: round the block.
        let route = plan(
            &graph,
            &ways,
            (start, 60.0),
            &[(ways.of_lane[start as usize].unwrap(), 20.0)],
        );
        let route = route.unwrap();
        legal(&graph, &ways, &route);
        assert!(route.legs.len() >= 4 && turns(&graph, &route) >= 3);
        assert_eq!(
            route.legs.first().unwrap().way,
            route.legs.last().unwrap().way
        );
    }

    #[test]
    fn never_against_a_one_way_or_through_a_banned_turn() {
        let mut graph = grid_city(3);
        let ways = Ways::new(&graph);
        let start = ways.list[way(&graph, &ways, 4, 5) as usize].lanes[0];
        let goal = [(way(&graph, &ways, 5, 1), 50.0)];
        // Left from 4-5 onto 5-1 is the way at first.
        let route = plan(&graph, &ways, (start, 10.0), &goal).unwrap();
        assert_eq!(route.legs.len(), 2);

        // Ban that left: the route goes round instead, never through it.
        let left = route.legs[1].via.unwrap();
        graph.lanes[start as usize].outgoing.retain(|&c| c != left);
        let ways = Ways::new(&graph);
        let route = plan(&graph, &ways, (start, 10.0), &goal).unwrap();
        legal(&graph, &ways, &route);
        assert!(route.legs.iter().all(|l| l.via != Some(left)));

        // North from 9 to 1 runs straight up through 5; make 5-1 one way
        // southbound and the route goes round, never up it.
        let mut graph = grid_city(3);
        let s = ways.list[goal[0].0 as usize].segment as usize;
        assert_eq!((graph.segments[s].from, graph.segments[s].to), (1, 5));
        let north = graph.segments[s].lanes_back.clone();
        let ways = Ways::new(&graph);
        let start = ways.list[way(&graph, &ways, 9, 5) as usize].lanes[0];
        let goal = [(way(&graph, &ways, 1, 0), 50.0)];
        let straight = plan(&graph, &ways, (start, 10.0), &goal).unwrap();
        assert!(straight.legs.iter().any(|l| north.contains(&l.lane)));
        graph.segments[s].lanes_back.clear();
        let ways = Ways::new(&graph);
        let route = plan(&graph, &ways, (start, 10.0), &goal).unwrap();
        legal(&graph, &ways, &route);
        assert!(route.legs.iter().all(|l| !north.contains(&l.lane)));
        assert!(route.time > straight.time);
    }

    /// A freeway north, three lanes wide: a kilometer, then 100 m to where
    /// the right lane also leads off onto a ramp, and on. Where the two meet
    /// the left lane also leads right across the road.
    fn freeway() -> RoadGraph {
        let mut graph = RoadGraph::default();
        for z in [0.0, -1_000.0, -1_120.0, -2_000.0, -2_001.0] {
            graph.nodes.push(Node {
                pos: DVec3::new(0.0, 0.0, z),
                control: Control::None,
                outline: Vec::new(),
                segments: Vec::new(),
            });
        }
        for (from, to, x, z, lanes) in [
            (0, 1, 0.0, (0.0, -1_000.0), 3),
            (1, 2, 0.0, (-1_010.0, -1_110.0), 3),
            (2, 3, 0.0, (-1_130.0, -2_000.0), 3),
            (2, 4, 9.0, (-1_130.0, -1_500.0), 1),
        ] {
            let segment = graph.segments.len() as SegId;
            let first = graph.lanes.len() as LaneId;
            graph.lanes.extend((0..lanes).map(|k| {
                let x = x + LANE * f64::from(k);
                Lane {
                    segment,
                    forward: true,
                    index: k,
                    kind: LaneKind::Drive,
                    width: LANE as f32,
                    path: vec![DVec3::new(x, 0.0, z.0), DVec3::new(x, 0.0, z.1)],
                    length: (z.0 - z.1) as f32,
                    outgoing: Vec::new(),
                }
            }));
            graph.segments.push(Segment {
                from,
                to,
                name: String::new(),
                class: RoadClass::Motorway,
                speed_limit: 29.0,
                oneway: true,
                centerline: Vec::new(),
                width: 3.0 * LANE as f32,
                lanes_fwd: (first..graph.lanes.len() as LaneId).collect(),
                lanes_back: Vec::new(),
                bridge: false,
                way_id: 0,
                route: String::new(),
                exit: String::new(),
                toward: Vec::new(),
                places: Vec::new(),
            });
        }
        let on = (0..6).map(|k| (k, k + 3));
        for (from, to) in on.chain([(5, 9), (0, 5)]) {
            let path = vec![
                graph.lanes[from as usize].path[1],
                graph.lanes[to as usize].path[0],
            ];
            let c = graph.connections.len() as ConnId;
            graph.lanes[from as usize].outgoing.push(c);
            graph.connections.push(Connection {
                from,
                to,
                node: graph.segments[graph.lanes[to as usize].segment as usize].from,
                turn: Turn::Straight,
                length: path[0].distance(path[1]) as f32,
                path,
                yields_to: Vec::new(),
                stop: false,
            });
        }
        graph
    }

    #[test]
    fn keeps_to_the_cars_lane_and_leads_over_in_time() {
        let graph = freeway();
        let ways = Ways::new(&graph);
        // How far across the road to be at some points, from the lane the car
        // is in and `done` meters on, bound for a way.
        let across = |lane: LaneId, done: f64, to: WayId, s: &[f64]| -> Vec<f64> {
            let route = plan(&graph, &ways, (0, 0.0), &[(to, 300.0)]).unwrap();
            let line = Line::new(&graph, &route);
            let whole = (&route, &line);
            let course = Course::new(&graph, &ways, whole, (0, lane), (done, done + 1_200.0));
            let x = s.iter().map(|&s| course.at(&graph, whole, s).x / LANE);
            x.map(|x| (x * 100.0).round() / 100.0).collect()
        };
        // On along the freeway from any lane: no change.
        for lane in 0..3 {
            let x = f64::from(lane);
            assert_eq!(
                across(lane, 0.0, 2, &[0.0, 500.0, 1_060.0, 1_300.0]),
                [x; 4]
            );
        }
        // For the ramp: in the left lane while the exit is far, then over,
        // two lanes at 5 s each, and in the right one 5 s before the exit,
        // begun on the long way before the short one it is on.
        let x = across(
            0,
            0.0,
            3,
            &[0.0, 500.0, 675.0, 820.0, 965.0, 1_000.0, 1_100.0],
        );
        assert_eq!([x[0], x[1], x[2]], [0.0; 3]);
        assert!((x[3] - 1.0).abs() < 0.1, "{x:?}");
        assert_eq!([x[4], x[5], x[6]], [2.0; 3]);
        // Already there, it stays; late, it is over before the exit still.
        assert_eq!(across(2, 0.0, 3, &[0.0, 500.0, 1_000.0]), [2.0; 3]);
        assert_eq!(across(1, 940.0, 3, &[940.0, 1_100.0]), [1.0, 2.0]);
        // Two lanes late it leads over at once, not across in the 10 m between
        // the two ways.
        let x = across(0, 900.0, 3, &[900.0, 950.0, 1_000.0, 1_100.0]);
        assert!(
            x[0] == 0.0 && x[1] > 0.3 && x[2] > 1.2 && x[3] == 2.0,
            "{x:?}"
        );
    }

    #[test]
    fn reaches_each_way_when_a_route_does() {
        let graph = grid_city(5);
        let ways = Ways::new(&graph);
        let start = (ways.list[7].lanes[0], 30.0);
        for (k, t) in reach(&graph, &ways, start).into_iter().enumerate() {
            let route = plan(&graph, &ways, start, &[(k as WayId, 0.001)]).unwrap();
            assert!((route.time - t).abs() < 0.01, "{k}: {t} {}", route.time);
        }
    }
}
