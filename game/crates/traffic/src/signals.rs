//! Stop lines: signals, stop signs and closures, and the reservations that
//! keep cars on paths that touch out of an intersection at the same time.

use crate::idm::{B_COMF, S0};
use crate::net::{curvature, flat};
use crate::sim::{Entry, TrafficSim};
use crate::vehicle::{Cause, Edge, Hold};
use glam::{DVec2, DVec3};
use pitstop_map::graph::{ConnId, Connection, Control, LaneId, LaneKind, Light, RoadGraph};

/// What other cars leave a car about to take a connection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Way {
    Free,
    /// A car on a crossing path, or one waiting longer for such a path.
    Crossed,
    /// A car with right of way, or one waiting too close to the path.
    Yield,
}

/// Room a car needs to wait between two lines, clear of the first
/// intersection: its length, the gap kept when stopped, and a margin.
pub(crate) fn room_for(length: f32) -> f64 {
    f64::from(length) + S0 + 1.0
}

/// Braking a driver will use to stop short of a crossing path, m/s², and to
/// keep out of the way of somebody much too fast.
const B_HARD: f64 = 3.0;
const B_SCARED: f64 = 6.0;

/// A driver who has stood at a line this long, s, takes another way on from
/// its lane if that is open, and after this long squeezes past a tail that
/// stands beyond the crossing. Without that a ring of cars could stand for good.
const ANOTHER: f64 = 40.0;
const SQUEEZE: f64 = 60.0;

/// Room to wait before a stop line for the longest car.
pub(crate) const STAND: f64 = 8.6;

/// For each connection, whether there is no room to wait before its line
/// without blocking the busy connection before it, as on the median of a
/// divided road. `busy` marks connections others must take turns with.
pub(crate) fn inner(g: &RoadGraph, busy: &[bool], into: &[Vec<ConnId>]) -> Vec<bool> {
    // How much of `lane` and the quiet lanes before it a car can wait on.
    fn stand(g: &RoadGraph, busy: &[bool], into: &[Vec<ConnId>], lane: LaneId, depth: u32) -> f64 {
        let len = f64::from(g.lanes[lane as usize].length);
        let before = &into[lane as usize];
        if before.is_empty() {
            // Where the map begins there is room enough.
            return STAND;
        }
        if len >= STAND || depth > 8 {
            return len;
        }
        let back = before.iter().map(|&k| {
            let c = &g.connections[k as usize];
            if busy[k as usize] {
                0.0
            } else {
                f64::from(c.length) + stand(g, busy, into, c.from, depth + 1)
            }
        });
        len + back.fold(f64::INFINITY, f64::min)
    }
    let quiet = |c: &Connection| stand(g, busy, into, c.from, 0) < STAND;
    g.connections.iter().map(quiet).collect()
}

/// The widest car's width plus a margin: paths closer than this conflict.
const WIDTHS: f64 = 2.3;
/// The longest car plus a margin.
const LONGEST: f64 = 6.0;
/// How far inside its curve a car's middle may sit before two cars
/// following each other through the turn would touch, m.
const TIGHT: f64 = 1.0;
/// How far back from their ends merging lanes are looked at, m.
const MERGE: f64 = 30.0;

/// For each drive lane, how far back from its end it runs within a car's
/// width of another lane ending at the same node, as where a road joins
/// another at a shallow angle: two cars must not be in that stretch at once.
pub(crate) fn zones(g: &RoadGraph, node_in: &[Vec<LaneId>]) -> Vec<f64> {
    let mut zone = vec![0.0; g.lanes.len()];
    let drive = |l: LaneId| g.lanes[l as usize].kind == LaneKind::Drive;
    for lanes in node_in {
        for &a in lanes.iter().filter(|&&a| drive(a)) {
            for &b in lanes.iter().filter(|&&b| b != a && drive(b)) {
                let other = tail(&g.lanes[b as usize].path, MERGE + WIDTHS);
                let close = |p: DVec2| other.windows(2).any(|o| pt_seg(p, o[0], o[1]) < WIDTHS);
                let mut back = 0.0;
                for w in g.lanes[a as usize].path.windows(2).rev() {
                    let seg = w[0].distance(w[1]);
                    let n = (seg / 0.5).ceil().max(1.0);
                    for k in 0..=n as u32 {
                        let d = back + seg * f64::from(k) / n;
                        if d <= MERGE && close(flat(w[1].lerp(w[0], f64::from(k) / n))) {
                            zone[a as usize] = f64::max(zone[a as usize], d);
                        }
                    }
                    back += seg;
                    if back > MERGE {
                        break;
                    }
                }
            }
        }
    }
    zone
}

/// Connections from the same lane as one connection, each with how far along
/// it a car's rear must be before it is clear of that one.
pub(crate) type Siblings = Vec<(ConnId, f64)>;

/// Lanes ending at a connection's node whose waiting cars its path passes too
/// close to, each with how far back from its line that reaches, and how far
/// along the connection a car's rear must be before it is clear of them.
pub(crate) type Brushes = Vec<(LaneId, f64, f64)>;

/// How far along each connection that touches another a car's rear must be
/// before it is clear of it, in the order of those.
pub(crate) type Cleared = Vec<f64>;

/// For each connection, the connections at its node whose cars could touch
/// its cars, and the connections from the same lane, both with how far along
/// them a car's rear must be before it is clear of this one. Nothing touches
/// the connections in `barred`, as no car takes them.
pub(crate) fn conflicts(
    g: &RoadGraph,
    barred: &[bool],
) -> (Vec<Vec<ConnId>>, Vec<Cleared>, Vec<Siblings>, Vec<Brushes>) {
    // A car leaving a connection still covers the start of the next lane.
    let shape = |(k, c): (usize, &Connection)| {
        if barred[k] {
            return Vec::new();
        }
        let mut pts: Vec<DVec2> = c.path.iter().map(|&p| flat(p)).collect();
        let mut left = LONGEST;
        for w in g.lanes[c.to as usize].path.windows(2) {
            let seg = w[0].distance(w[1]);
            if seg >= left {
                pts.push(flat(w[0].lerp(w[1], left / seg)));
                break;
            }
            pts.push(flat(w[1]));
            left -= seg;
        }
        pts
    };
    let shapes: Vec<Vec<DVec2>> = g.connections.iter().enumerate().map(shape).collect();
    // How far the middle of a car's box sits inside a curve.
    let sag: Vec<f64> = g
        .connections
        .iter()
        .map(|c| LONGEST * LONGEST * curvature(&c.path) / 8.0)
        .collect();
    let n = g.connections.len();
    let mut siblings = vec![Vec::new(); n];
    for lane in &g.lanes {
        for &a in &lane.outgoing {
            for &b in lane.outgoing.iter().filter(|&&b| b != a) {
                let clear = WIDTHS + sag[a as usize] + sag[b as usize];
                let shared = shared(&shapes[a as usize], &shapes[b as usize], clear);
                siblings[b as usize].push((a, shared));
            }
        }
    }
    // Anything close enough to touch, at any node, on the same level and
    // not just further along the same way.
    let height = |path: &[DVec3]| path.iter().map(|p| p.y).sum::<f64>() / path.len().max(1) as f64;
    let level: Vec<f64> = g.connections.iter().map(|c| height(&c.path)).collect();
    let grid = Grid::new(
        shapes
            .iter()
            .enumerate()
            .map(|(c, s)| (s.as_slice(), WIDTHS + sag[c])),
    );
    let none = (DVec2::INFINITY, DVec2::NEG_INFINITY);
    let around = |s: &Vec<DVec2>| s.iter().fold(none, |(lo, hi), &p| (lo.min(p), hi.max(p)));
    let boxes: Vec<(DVec2, DVec2)> = shapes.iter().map(around).collect();
    // A turn so tight that a car's box cuts well inside it, such as a U-turn
    // at a dead end, holds one car at a time.
    let mut conflicts: Vec<Vec<ConnId>> = (0..n)
        .map(|c| {
            (sag[c] > TIGHT)
                .then_some(c as ConnId)
                .into_iter()
                .collect()
        })
        .collect();
    for a in 0..n {
        for b in grid.near(&shapes[a], WIDTHS + sag[a]) {
            let (ca, cb) = (&g.connections[a], &g.connections[b]);
            if b <= a || ca.from == cb.from || (level[a] - level[b]).abs() > 4.0 {
                continue;
            }
            let clear = WIDTHS + sag[a] + sag[b];
            // Boxes further apart than that hold no two points nearer.
            let gap = (boxes[a].0 - boxes[b].1).max(boxes[b].0 - boxes[a].1);
            if gap.max_element() >= clear {
                continue;
            }
            if touch(&shapes[a], &shapes[b], clear) && !in_line(g, a, b) {
                conflicts[a].push(b as ConnId);
                conflicts[b].push(a as ConnId);
            }
        }
    }
    // The ends of drive lanes, where cars wait at their lines.
    let ends: Vec<Vec<DVec2>> = g
        .lanes
        .iter()
        .map(|l| match l.kind {
            LaneKind::Drive => tail(&l.path, STAND),
            _ => Vec::new(),
        })
        .collect();
    let waits = Grid::new(ends.iter().map(|e| (e.as_slice(), 0.0)));
    let mut brushes = vec![Vec::new(); n];
    for (k, conn) in g.connections.iter().enumerate() {
        for lane in waits.near(&shapes[k], WIDTHS + sag[k]) {
            let path = &g.lanes[lane].path;
            let mine = lane as LaneId == conn.from || lane as LaneId == conn.to;
            if mine || (height(path) - level[k]).abs() > 4.0 || on_way(g, lane as LaneId, k) {
                continue;
            }
            let depth = reach(path, &shapes[k], WIDTHS + sag[k]);
            if depth > 0.0 {
                let past = shared(&shapes[k], &ends[lane], WIDTHS + sag[k]);
                brushes[k].push((lane as LaneId, depth, past));
            }
        }
    }
    for list in &mut conflicts {
        list.sort_unstable();
    }
    let cleared = |(c, list): (usize, &Vec<ConnId>)| {
        let past = |&k: &ConnId| {
            let clear = WIDTHS + sag[c] + sag[k as usize];
            shared(&shapes[k as usize], &shapes[c], clear)
        };
        list.iter().map(past).collect()
    };
    let cleared = conflicts.iter().enumerate().map(cleared).collect();
    (conflicts, cleared, siblings, brushes)
}

/// How far along the graph one connection may follow another and still
/// count as the same way.
const IN_LINE: f64 = 25.0;

/// Whether connection `b` comes soon after `a` along the graph, or `a` after `b`.
fn in_line(g: &RoadGraph, a: usize, b: usize) -> bool {
    let after = |x: usize, y: usize| leads(g, g.connections[x].to, 0.0, 0, &|c, _| c as usize == y);
    after(a, b) || after(b, a)
}

/// Whether lane `lane` soon leads to connection `k`, or `k` soon onto it.
fn on_way(g: &RoadGraph, lane: LaneId, k: usize) -> bool {
    let to = g.connections[k].to;
    leads(g, lane, 0.0, 0, &|c, _| c as usize == k) || leads(g, to, 0.0, 0, &|_, l| l == lane)
}

/// Whether some connection reached from the end of `lane` within `IN_LINE`
/// meters (`gone` already driven, `depth` lanes deep), or the lane after it,
/// passes `hit`.
fn leads(
    g: &RoadGraph,
    lane: LaneId,
    gone: f64,
    depth: u32,
    hit: &dyn Fn(ConnId, LaneId) -> bool,
) -> bool {
    let lane = &g.lanes[lane as usize];
    let gone = gone + f64::from(lane.length);
    lane.outgoing.iter().any(|&c| {
        let conn = &g.connections[c as usize];
        let further = gone + f64::from(conn.length);
        hit(c, conn.to)
            || (further < IN_LINE && depth < 6 && leads(g, conn.to, further, depth + 1, hit))
    })
}

/// The last `len` meters of a path, on the ground plane.
fn tail(path: &[DVec3], len: f64) -> Vec<DVec2> {
    let mut out = Vec::new();
    let mut left = len;
    for w in path.windows(2).rev() {
        out.push(flat(w[1]));
        let seg = w[0].distance(w[1]);
        if seg >= left {
            out.push(flat(w[1].lerp(w[0], left / seg)));
            return out;
        }
        left -= seg;
    }
    out.extend(path.first().map(|&p| flat(p)));
    out
}

/// Shapes on the ground plane, bucketed into square cells for finding which
/// lie near each other.
struct Grid {
    cells: std::collections::HashMap<(i32, i32), Vec<usize>>,
}

const CELL: f64 = 16.0;

impl Grid {
    /// Each shape with the margin around it that still counts as near.
    fn new<'a>(shapes: impl Iterator<Item = (&'a [DVec2], f64)>) -> Self {
        let mut cells = std::collections::HashMap::new();
        for (id, (shape, margin)) in shapes.enumerate() {
            for cell in Self::cells(shape, margin) {
                cells.entry(cell).or_insert_with(Vec::new).push(id);
            }
        }
        Self { cells }
    }

    fn cells(shape: &[DVec2], margin: f64) -> impl Iterator<Item = (i32, i32)> {
        let lo = shape.iter().fold(DVec2::INFINITY, |a, &p| a.min(p)) - margin;
        let hi = shape.iter().fold(DVec2::NEG_INFINITY, |a, &p| a.max(p)) + margin;
        let (x0, z0, x1, z1) = if shape.is_empty() {
            (0, 0, -1, -1)
        } else {
            let c = |v: f64| (v / CELL).floor() as i32;
            (c(lo.x), c(lo.y), c(hi.x), c(hi.y))
        };
        (x0..=x1).flat_map(move |x| (z0..=z1).map(move |z| (x, z)))
    }

    /// The shapes sharing a cell with `shape`, each once, in order.
    fn near(&self, shape: &[DVec2], margin: f64) -> Vec<usize> {
        let mut found: Vec<usize> = Self::cells(shape, margin)
            .filter_map(|cell| self.cells.get(&cell))
            .flatten()
            .copied()
            .collect();
        found.sort_unstable();
        found.dedup();
        found
    }
}

/// How far back from the end of `path` a car waiting there could touch a car
/// on `other`, or 0.
fn reach(path: &[DVec3], other: &[DVec2], clear: f64) -> f64 {
    let (mut depth, mut back) = (0.0, 0.0);
    for w in path.windows(2).rev() {
        let seg = w[0].distance(w[1]);
        let n = (seg / 0.5).ceil().max(1.0);
        for k in 0..=n as u32 {
            let d = back + seg * f64::from(k) / n;
            let p = flat(w[1].lerp(w[0], f64::from(k) / n));
            // A waiting car keeps the gap behind its line, so only the stretch
            // from there back counts.
            let waits_here = (S0 - 0.5..=STAND).contains(&d);
            if waits_here && other.windows(2).any(|o| pt_seg(p, o[0], o[1]) < clear) {
                // A small margin: a car stopped at its gap just short of
                // the path leaves a turn the room it needs.
                depth = d + 0.2;
            }
        }
        back += seg;
        if back > STAND {
            break;
        }
    }
    depth
}

/// How far along `path`, a connection and the start of the lane after it, a
/// car's rear must be before it is clear of `other`.
fn shared(path: &[DVec2], other: &[DVec2], clear: f64) -> f64 {
    let mut before: f64 = path.windows(2).map(|w| w[0].distance(w[1])).sum();
    // Back from the end, by no more than the other way is still off.
    let mut skip = 0.0;
    for w in path.windows(2).rev() {
        let seg = w[0].distance(w[1]);
        before -= seg;
        let mut at = seg - skip;
        while at >= 0.0 {
            let p = w[0].lerp(w[1], at / seg.max(1e-9));
            let off = other.windows(2).map(|o| pt_seg(p, o[0], o[1]));
            let off = off.fold(f64::INFINITY, f64::min);
            if off < clear {
                return before + at + 0.5;
            }
            at -= (off - clear).max(0.5);
        }
        skip = -at;
    }
    0.5
}

pub(crate) fn pt_seg(p: DVec2, a: DVec2, b: DVec2) -> f64 {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_squared().max(1e-12)).clamp(0.0, 1.0);
    p.distance(a + ab * t)
}

pub(crate) fn seg_dist(a0: DVec2, a1: DVec2, b0: DVec2, b1: DVec2) -> f64 {
    let (da, db) = (a1 - a0, b1 - b0);
    let crosses = da.perp_dot(b0 - a0) * da.perp_dot(b1 - a0) < 0.0
        && db.perp_dot(a0 - b0) * db.perp_dot(a1 - b0) < 0.0;
    if crosses {
        return 0.0;
    }
    pt_seg(a0, b0, b1)
        .min(pt_seg(a1, b0, b1))
        .min(pt_seg(b0, a0, a1))
        .min(pt_seg(b1, a0, a1))
}

/// Whether two lines come within `clear` of each other.
fn touch(a: &[DVec2], b: &[DVec2], clear: f64) -> bool {
    let mut pairs = a.windows(2).flat_map(|x| b.windows(2).map(move |y| (x, y)));
    pairs.any(|(x, y)| {
        // Pieces whose middles are too far apart need no closer look.
        let long = x[0].distance(x[1]) + y[0].distance(y[1]);
        (x[0] + x[1]).distance(y[0] + y[1]) < long + 2.0 * clear
            && seg_dist(x[0], x[1], y[0], y[1]) < clear
    })
}

impl TrafficSim {
    /// Whether car `i` may go past the stop line before `c`, the `k`th
    /// connection on its route and `dist` meters ahead. Close enough to
    /// commit, it reserves `c` when others must take turns with it, which
    /// holds cars on conflicting paths at their lines.
    pub(crate) fn line(
        &mut self,
        i: usize,
        c: ConnId,
        k: usize,
        dist: f64,
        keep: f64,
        t: f64,
    ) -> bool {
        // `keep` meters before the line, a crossing path in use passes close.
        // Cars wait `back` meters before it, clear of every such path and of
        // a lane merging alongside.
        let back = self.net.back[self.net.g.connections[c as usize].from as usize];
        let near = dist - back;
        let v = &self.vehicles[i];
        let stops = |hard: f64| near >= v.speed * v.speed / (2.0 * hard) + 0.5;
        let danger = stops(B_SCARED) && self.cut_off(i, k, dist);
        // Holding its way and too close to stop short of the line, as when
        // the light turns red under its nose, a car keeps going.
        if v.d.holds(c) && !stops(B_HARD) && !danger {
            return true;
        }
        let v = &mut self.vehicles[i];
        let at_line = near < S0 + 1.5 && v.speed < v.d.me.stop_speed;
        if at_line && v.d.stopped_at.is_none_or(|(s, _)| s != c) {
            v.d.stopped_at = Some((c, t));
        }
        let (held, speed, stopped) = (v.d.holds(c), v.speed, at_line && v.speed < 0.5);
        let busy = self.net.busy[c as usize];
        // The busy connections after `c` the car cannot stop short of.
        let (mut chain, mut n) = ([(0, 0.0); 8], 0);
        let mut also = |next, at| {
            if n < chain.len() {
                chain[n] = (next, at);
                n += 1;
            }
        };
        let allowed = !danger && self.allowed(i, c, near, t);
        let clear = allowed && (!busy || self.clear_beyond(i, c, k, dist, t, &mut also));
        let way = match (held || !busy, clear) {
            (true, _) => Way::Free,
            (false, true) => self.free(i, c, t),
            (false, false) => Way::Yield,
        };
        let free = way == Way::Free && keep <= 0.0;
        // Waiting at its line, free to go but for others crossing, a car
        // claims its turn so that no new car on a crossing path cuts in. Not
        // so while one passes close to its line: that may be waiting for it.
        let since = self.vehicles[i]
            .d
            .claim
            .filter(|&(x, _)| x == c)
            .map_or(t, |(_, s)| s);
        let claim = stopped && clear && way == Way::Crossed;
        self.vehicles[i].d.claim = claim.then_some((c, since));
        if !(clear && free) {
            if held {
                self.unreserve(i, c);
            } else if stopped && k == 0 && self.stood(i, c, t) > ANOTHER {
                self.go_another_way(i, c, near, t);
            }
            return false;
        }
        if busy && !held && near <= speed * speed / 5.0 + 4.0 {
            self.reserve(i, c, dist);
            for &(next, at) in &chain[..n] {
                if !self.vehicles[i].d.holds(next) {
                    self.reserve(i, next, at);
                }
            }
        }
        true
    }

    /// How long car `i` has stood at the line before `c`, s.
    fn stood(&self, i: usize, c: ConnId, t: f64) -> f64 {
        let at = self.vehicles[i].d.stopped_at;
        at.filter(|a| a.0 == c).map_or(0.0, |a| t - a.1)
    }

    /// Gives car `i`, waiting for `c`, another way on from its lane that is
    /// open now, if there is one.
    fn go_another_way(&mut self, i: usize, c: ConnId, near: f64, t: f64) {
        let net = &self.net;
        let ways = &net.g.lanes[net.g.connections[c as usize].from as usize].outgoing;
        let open = |&&x: &&ConnId| {
            let to = net.to(x) as usize;
            let bad = net.freeway.barred[x as usize] || net.doomed[to] || net.pocket[to];
            let go = || self.free(i, x, t) == Way::Free;
            let room = || self.clear_beyond(i, x, 0, near, t, &mut |_, _| {});
            x != c && !bad && self.allowed(i, x, near, t) && go() && room()
        };
        if let Some(&x) = ways.iter().find(open) {
            let d = &mut self.vehicles[i].d;
            d.route.clear();
            d.route.push_back(x);
            d.stopped_at = d.stopped_at.map(|(_, since)| (x, since));
        }
    }

    /// Whether the line before `c`, `dist` meters ahead of car `i`, lets it
    /// through as far as lights, stop signs and other drivers go.
    pub(crate) fn passable(&self, i: usize, c: ConnId, dist: f64, t: f64) -> bool {
        let held = self.vehicles[i].d.holds(c);
        let free = || self.free(i, c, t) == Way::Free;
        self.allowed(i, c, dist, t) && (held || !self.net.busy[c as usize] || free())
    }

    /// Whether lights, stop signs and closures let car `i` past the line
    /// before `c`, `dist` meters ahead.
    pub(crate) fn allowed(&self, i: usize, c: ConnId, dist: f64, t: f64) -> bool {
        let v = &self.vehicles[i];
        let g = &self.net.g;
        let conn = &g.connections[c as usize];
        // A line with no room to wait before it is part of the crossing
        // before it, whose own line holds the car.
        let inner = self.net.inner[c as usize];
        let control = match g.nodes[conn.node as usize].control {
            Control::Closure => false,
            _ if inner => true,
            Control::Signal(id) => {
                let signal = &g.signals[id as usize];
                match signal.light(c, t) {
                    Light::Green => true,
                    // Go on yellow only when stopping would be too hard and
                    // the light is still yellow at the line.
                    Light::Yellow => {
                        let eta = dist / v.speed.max(1.0);
                        // A turn that waited at the line for a gap through
                        // the green takes it as oncoming traffic stops.
                        let waited = !conn.yields_to.is_empty()
                            && v.d.stopped_at.is_some_and(|(s, _)| s == c);
                        waited
                            || dist - 1.0 < v.speed * v.speed / 7.0
                                && signal.light(c, t + eta) != Light::Red
                    }
                    Light::Red => false,
                }
            }
            _ => true,
        };
        // A held line holds as a red does; a line inside the crossing never
        // is, so no car waits in the middle of it.
        let held = !inner && self.held[c as usize];
        let shut = self.net.shut[c as usize] && !v.d.holds(c);
        control
            && !held
            && !shut
            && (inner || !conn.stop || v.d.stopped_at.is_some_and(|(s, _)| s == c))
    }

    /// Whether a car stands where `c`'s path passes too close to its lane's
    /// line, or comes too fast to stop short of it.
    pub(crate) fn brushed(&self, c: ConnId) -> bool {
        self.net.brushes[c as usize].iter().any(|&(l, depth, _)| {
            let first = self.range(Edge::Lane(l)).first();
            let reach = |e: &Entry| e.s + self.car(e).speed.powi(2) / (2.0 * B_HARD);
            first.is_some_and(|e| reach(e) > self.net.len(Edge::Lane(l)) - depth)
        })
    }

    /// Whether a car that holds `k` is still to come or not yet past where its
    /// way touches that of `c`, which car `i` is to take.
    pub(crate) fn taken(&self, k: ConnId, c: ConnId, i: usize) -> bool {
        let at = self.net.conflicts[c as usize].binary_search(&k);
        let past = at.map_or(f64::INFINITY, |at| self.net.cleared[c as usize][at]);
        self.in_use(k, past, i)
    }

    /// Whether a car that holds `k` has not got its rear `past` meters along
    /// it, unless it stands waiting for car `i` itself.
    pub(crate) fn in_use(&self, k: ConnId, past: f64, i: usize) -> bool {
        let holders = usize::from(self.holders[k as usize]);
        if holders == 0 {
            return false;
        }
        // Its cars are on it or on the lane after it.
        let gone = |e: &Entry, before: f64| {
            let v = self.car(e);
            let steady = v.d.back == 0.0 && v.d.knock.is_none() && !e.ghost();
            let waits = v.speed < 0.1 && v.d.cause == Cause::Car(self.vehicles[i].id);
            let past = before + e.s - f64::from(v.length) > past;
            (past || waits) && steady && v.d.holds(k)
        };
        let len = self.net.len(Edge::Conn(k));
        let on = self.range(Edge::Conn(k)).iter();
        let after = self.range(Edge::Lane(self.net.to(k))).iter().rev();
        let after = after.take_while(|e| e.s < 3.0 * LONGEST);
        let gone = on.filter(|e| gone(e, 0.0)).count() + after.filter(|e| gone(e, len)).count();
        gone < holders
    }

    /// Whether other cars leave `c` free for car `i`: none with right of way
    /// about to come, none waiting too close to its path, and none on a
    /// crossing path or waiting longer for one.
    pub(crate) fn free(&self, i: usize, c: ConnId, t: f64) -> Way {
        let v = &self.vehicles[i];
        let g = &self.net.g;
        let conn = &g.connections[c as usize];
        let since =
            v.d.claim
                .filter(|&(x, _)| x == c)
                .map_or(f64::INFINITY, |(_, s)| s);
        let mine = (since, v.id);
        let patient = self.stood(i, c, t) < SQUEEZE;
        let taken = |k: ConnId| match patient {
            true => self.taken(k, c, i),
            // Cars wholly past the crossing no longer count.
            false => self.taken(k, c, i) && self.in_use(k, self.net.len(Edge::Conn(k)), i),
        };
        let open = |&k: &ConnId| !taken(k) && self.claimed[k as usize] >= mine;
        // Nor may it cut in front of a car waiting its turn close to its path.
        let lanes = &self.net.g.lanes;
        let claims = |&(l, ..): &(LaneId, f64, f64)| {
            lanes[l as usize]
                .outgoing
                .iter()
                .any(|&o| self.claimed[o as usize] < mine)
        };
        // Inside a signalled crossing the first light protects the turn.
        let inner = self.net.inner[c as usize];
        let protected = inner && matches!(g.nodes[conn.node as usize].control, Control::Signal(_));
        if self.brushed(c) || !(protected || self.may_go(i, c, t)) {
            Way::Yield
        } else if self.net.conflicts[c as usize].iter().all(open)
            && !self.net.brushes[c as usize].iter().any(claims)
        {
            Way::Free
        } else {
            Way::Crossed
        }
    }

    /// Whether car `i` has room to stop after `c`, the `k`th connection on
    /// its route and `start` meters ahead, so it never waits inside an
    /// intersection: a car's length clear of cars before the next closed
    /// line. Busy lines it cannot stop short of must let it through too, and
    /// are passed to `also` with their distance. A moving car counts as far
    /// on as it would be once stopped.
    pub(crate) fn clear_beyond(
        &self,
        i: usize,
        c: ConnId,
        k: usize,
        start: f64,
        t: f64,
        also: &mut dyn FnMut(ConnId, f64),
    ) -> bool {
        let v = &self.vehicles[i];
        // Its rear out of the way of every path that touches this one.
        let own = |c: ConnId| {
            let past = self.net.leave[c as usize] - self.net.len(Edge::Conn(c));
            room_for(v.length) + past
        };
        let to = self.net.to(c);
        let mine = if v.d.holds(c) {
            room_for(v.length)
        } else {
            0.0
        };
        let mut need = own(c) + self.committed[to as usize] - mine;
        let (mut edge, mut room, mut at, mut j) = (
            Edge::Lane(to),
            0.0,
            start + self.net.len(Edge::Conn(c)),
            k + 1,
        );
        loop {
            // Where a track crosses, the room is before it or past it.
            let track = match edge {
                Edge::Lane(l) => self.tracks.over(l).first().copied(),
                Edge::Conn(_) => None,
            };
            let before = track.is_some_and(|[from, _]| room + from >= need);
            if let Some(e) = self.range(edge).last() {
                let car = self.car(e);
                let stops_in = car.speed * car.speed / (2.0 * B_COMF);
                // No further than its own line, unless that lets it through.
                let through = car.d.route.front().is_none_or(|&c| car.d.holds(c));
                let line = match edge {
                    Edge::Lane(l) if !through && self.net.busy_after(l) => {
                        self.net.len(edge) - self.net.back[l as usize] - S0
                    }
                    _ => f64::INFINITY,
                };
                let front = (e.s + stops_in).min(line.max(e.s));
                let rear = front - f64::from(car.length);
                return match track {
                    Some([from, to]) if !before && rear > from => rear - to >= need,
                    _ => room + rear >= need,
                };
            }
            if let (Edge::Lane(l), Some([from, to]), false) = (edge, track, before) {
                let len = self.net.len(edge);
                return !self.tracks.shut(l, 0.0, from + 1.0) && len - to >= need;
            }
            room += self.net.len(edge);
            at += self.net.len(edge);
            if room >= need {
                return true;
            }
            let l = match edge {
                Edge::Conn(c2) => {
                    edge = Edge::Lane(self.net.to(c2));
                    continue;
                }
                Edge::Lane(l) => l,
            };
            let Some(&next) = self.vehicles[i].d.route.get(j) else {
                return !self.net.g.lanes[l as usize].outgoing.is_empty();
            };
            j += 1;
            if !self.passable(i, next, at, t) {
                return false;
            }
            edge = Edge::Conn(next);
            if self.net.busy[next as usize] {
                // It cannot stop in this one either: go on past it.
                let stuck = self.range(edge).iter().any(|e| self.car(e).speed < 1.0);
                if stuck {
                    return false;
                }
                also(next, at);
                (room, need) = (0.0, own(next));
                at += self.net.len(edge);
                edge = Edge::Lane(self.net.to(next));
            }
        }
    }

    fn reserve(&mut self, i: usize, c: ConnId, dist: f64) {
        let v = &mut self.vehicles[i];
        let enter = v.d.odo + dist;
        let leave = enter + self.net.leave[c as usize] + f64::from(v.length);
        v.d.held.push(Hold {
            conn: c,
            enter,
            leave,
        });
        self.holders[c as usize] += 1;
        let to = self.net.to(c);
        self.committed[to as usize] += f64::from(v.length) + S0;
        self.touched.push(to);
    }

    /// Gives up the reservation of `c`, which the car has not reached, and of
    /// every connection after it.
    pub(crate) fn unreserve(&mut self, i: usize, c: ConnId) {
        let Self {
            vehicles,
            net,
            holders,
            committed,
            ..
        } = self;
        let v = &mut vehicles[i];
        let from =
            v.d.held
                .iter()
                .find(|h| h.conn == c)
                .map_or(f64::INFINITY, |h| h.enter);
        let length = f64::from(v.length);
        v.d.held.retain(|h| {
            let drop = h.enter >= from;
            if drop {
                holders[h.conn as usize] -= 1;
                committed[net.to(h.conn) as usize] -= length + S0;
            }
            !drop
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pitstop_map::fixtures::grid_city;
    use pitstop_map::graph::Turn;

    #[test]
    fn crossing_paths_conflict_and_parallel_ones_do_not() {
        let g = grid_city(2);
        let (conflicts, ..) = conflicts(&g, &vec![false; g.connections.len()]);
        let center = 4;
        let conns: Vec<usize> = (0..g.connections.len())
            .filter(|&c| g.connections[c].node == center)
            .collect();
        for &a in &conns {
            for &b in &conns {
                let (ca, cb) = (&g.connections[a], &g.connections[b]);
                let dir = |c: &Connection| flat(c.path[c.path.len() - 1] - c.path[0]).normalize();
                let straight = ca.turn == Turn::Straight && cb.turn == Turn::Straight;
                if straight && dir(ca).dot(dir(cb)) < -0.9 {
                    assert!(!conflicts[a].contains(&(b as ConnId)));
                }
                if ca.to == cb.to && ca.from != cb.from {
                    assert!(conflicts[a].contains(&(b as ConnId)));
                }
            }
            for &k in &conflicts[a] {
                assert!(conflicts[k as usize].contains(&(a as ConnId)));
            }
        }
    }
}
