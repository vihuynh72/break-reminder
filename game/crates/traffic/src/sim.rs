//! The simulation: who is on which edge, car following, and moving every
//! car one step.

use crate::idm::{self, B_COMF, S0};
use crate::net::{pick_next, Net};
use crate::personality::Personality;
use crate::spawn::Spawner;
use crate::vehicle::{Blinker, Driver, Edge, Kind, Vehicle};
use crate::{Event, PlayerObs, TrafficConfig};
use glam::DVec3;
use pitstop_map::graph::{ConnId, LaneId, RoadGraph};
use std::collections::VecDeque;
use std::sync::Arc;

/// How far ahead a driver looks for other cars, in meters.
const LOOK: f64 = 150.0;

/// How far ahead a car at `v` m/s must see: twice its comfortable stopping
/// distance and then some.
pub(crate) fn horizon(v: f64) -> f64 {
    50.0 + v * v / B_COMF
}

/// Marks an index entry that stands for a car still leaving its old lane.
const GHOST: u32 = 1 << 31;

/// A car's place in the step's index: the edge's key, how far along, and the car.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Entry {
    pub key: u32,
    pub s: f64,
    pub idx: u32,
}

impl Entry {
    /// The car's index in `vehicles`.
    pub fn car(&self) -> usize {
        (self.idx & !GHOST) as usize
    }
}

pub struct TrafficSim {
    pub(crate) net: Net,
    pub(crate) cfg: TrafficConfig,
    pub(crate) rng: fastrand::Rng,
    pub(crate) vehicles: Vec<Vehicle>,
    pub(crate) events: Vec<Event>,
    next_id: u32,
    /// Every car by edge, front first, built at the start of each step.
    pub(crate) index: Vec<Entry>,
    /// Where each car's entry sits in `index`.
    pub(crate) slot: Vec<usize>,
    /// How many cars hold each connection.
    pub(crate) holders: Vec<u16>,
    /// Length promised to each lane by cars that hold a connection into it.
    pub(crate) committed: Vec<f64>,
    /// Lanes with a nonzero `committed`.
    pub(crate) touched: Vec<LaneId>,
    pub(crate) spawn: Spawner,
    steps: u64,
}

impl TrafficSim {
    pub fn new(graph: Arc<RoadGraph>, cfg: TrafficConfig) -> Self {
        Self {
            net: Net::new(graph.clone()),
            rng: fastrand::Rng::with_seed(cfg.seed),
            cfg,
            vehicles: Vec::new(),
            events: Vec::new(),
            next_id: 0,
            index: Vec::new(),
            slot: Vec::new(),
            holders: vec![0; graph.connections.len()],
            committed: vec![0.0; graph.lanes.len()],
            touched: Vec::new(),
            spawn: Spawner::default(),
            steps: 0,
        }
    }

    pub fn vehicles(&self) -> &[Vehicle] {
        &self.vehicles
    }

    /// Moves the traffic `dt` seconds on. `t` is the world time that drives the
    /// signals and `hour` the time of day that sets how busy the roads are.
    pub fn step(&mut self, dt: f64, t: f64, hour: f32, player: &PlayerObs) -> &[Event] {
        self.events.clear();
        self.steps += 1;
        self.maintain(player, hour);
        self.plan();
        self.build_index();
        for i in 0..self.vehicles.len() {
            self.decide(i, t, player);
        }
        for i in 0..self.vehicles.len() {
            self.advance(i, dt);
        }
        &self.events
    }

    /// Puts a new car on a lane with its front `s` meters along it.
    pub(crate) fn add(
        &mut self,
        lane: LaneId,
        s: f64,
        speed: f64,
        kind: Kind,
        me: Personality,
    ) -> u32 {
        let (length, width) = kind.size();
        let mut route = VecDeque::with_capacity(8);
        route.extend(pick_next(&self.net, &mut self.rng, lane));
        let id = self.next_id;
        self.next_id += 1;
        let d = Driver {
            me,
            edge: Edge::Lane(lane),
            s,
            trail: [None; 4],
            route,
            held: None,
            stopped_at: None,
            acc: 0.0,
            room: 0.0,
            honked: f64::NEG_INFINITY,
            yielding: false,
            offset: DVec3::ZERO,
            from_lane: None,
            bumped: None,
        };
        let mut v = Vehicle {
            id,
            pos: DVec3::ZERO,
            yaw: 0.0,
            speed,
            kind,
            length,
            width,
            braking: false,
            signal: Blinker::Off,
            d,
        };
        self.net.pose(&mut v);
        self.vehicles.push(v);
        id
    }

    pub(crate) fn remove(&mut self, i: usize) {
        if let Some(c) = self.vehicles[i].d.held {
            self.holders[c as usize] -= 1;
        }
        self.vehicles.swap_remove(i);
    }

    /// Picks connections ahead until every car's route reaches past all it
    /// must see.
    fn plan(&mut self) {
        let Self {
            vehicles, net, rng, ..
        } = self;
        for v in vehicles.iter_mut() {
            let want = horizon(v.speed) + 30.0;
            let d = &mut v.d;
            let (mut dist, mut last) = match d.edge {
                Edge::Lane(l) => (net.len(d.edge) - d.s, l),
                Edge::Conn(c) => (
                    net.len(d.edge) - d.s + net.len(Edge::Lane(net.to(c))),
                    net.to(c),
                ),
            };
            for &c in &d.route {
                last = net.to(c);
                dist += net.len(Edge::Conn(c)) + net.len(Edge::Lane(last));
            }
            while dist < want && d.route.len() < 64 {
                let Some(c) = pick_next(net, rng, last) else {
                    break;
                };
                d.route.push_back(c);
                last = net.to(c);
                dist += net.len(Edge::Conn(c)) + net.len(Edge::Lane(last));
            }
        }
    }

    fn build_index(&mut self) {
        self.index.clear();
        for (i, v) in self.vehicles.iter().enumerate() {
            let (key, idx) = (self.net.key(v.d.edge), i as u32);
            self.index.push(Entry { key, s: v.d.s, idx });
            // A car moving over still blocks its old lane until it is clear of it.
            if let (Some(old), Edge::Lane(now)) = (v.d.from_lane, v.d.edge) {
                let ratio = self.net.len(Edge::Lane(old)) / self.net.len(Edge::Lane(now));
                let (key, s) = (self.net.key(Edge::Lane(old)), v.d.s * ratio);
                self.index.push(Entry {
                    key,
                    s,
                    idx: idx | GHOST,
                });
            }
        }
        self.index.sort_unstable_by(|a, b| {
            a.key
                .cmp(&b.key)
                .then(b.s.total_cmp(&a.s))
                .then(a.idx.cmp(&b.idx))
        });
        self.slot.resize(self.vehicles.len(), 0);
        for (k, e) in self.index.iter().enumerate() {
            if e.idx & GHOST == 0 {
                self.slot[e.car()] = k;
            }
        }
        for &l in &self.touched {
            self.committed[l as usize] = 0.0;
        }
        self.touched.clear();
        for v in &self.vehicles {
            let Some(c) = v.d.held else { continue };
            let to = self.net.g.connections[c as usize].to;
            if v.d.edge != Edge::Lane(to) {
                self.committed[to as usize] += f64::from(v.length) + S0;
                self.touched.push(to);
            }
        }
    }

    /// The cars on an edge, front first.
    pub(crate) fn range(&self, e: Edge) -> &[Entry] {
        let key = self.net.key(e);
        let lo = self.index.partition_point(|x| x.key < key);
        let hi = self.index.partition_point(|x| x.key <= key);
        &self.index[lo..hi]
    }

    pub(crate) fn car(&self, e: &Entry) -> &Vehicle {
        &self.vehicles[e.car()]
    }

    /// The nearest car ahead along this car's route: the gap to its rear and its speed.
    pub(crate) fn ahead(&self, i: usize) -> (f64, f64) {
        let d = &self.vehicles[i].d;
        let mut best = (f64::INFINITY, 0.0);
        let k = self.slot[i];
        if k > 0 && self.index[k - 1].key == self.index[k].key {
            let e = &self.index[k - 1];
            let car = self.car(e);
            nearer(&mut best, e.s - f64::from(car.length) - d.s, car.speed);
        }
        if let Edge::Conn(c) = d.edge {
            self.blockers(c, -d.s, d.s, &mut best);
        }
        // While still straddling its old lane, the car ahead there counts too.
        if let (Some(old), Edge::Lane(now)) = (d.from_lane, d.edge) {
            let s = d.s * self.net.len(Edge::Lane(old)) / self.net.len(Edge::Lane(now));
            let cars = self.range(Edge::Lane(old)).iter().rev();
            if let Some(e) = cars.filter(|e| e.car() != i).find(|e| e.s > s) {
                let car = self.car(e);
                nearer(&mut best, e.s - f64::from(car.length) - s, car.speed);
            }
        }
        let (mut edge, mut base) = (d.edge, self.net.len(d.edge) - d.s);
        for _ in 0..2 {
            if best.0 < base || base > LOOK {
                break;
            }
            edge = match edge {
                Edge::Lane(_) => match d.next() {
                    Some(c) => Edge::Conn(c),
                    None => break,
                },
                Edge::Conn(c) => Edge::Lane(self.net.g.connections[c as usize].to),
            };
            if let Some(e) = self.range(edge).last() {
                let car = self.car(e);
                nearer(&mut best, base + e.s - f64::from(car.length), car.speed);
            }
            if let Edge::Conn(c) = edge {
                self.blockers(c, base, f64::NEG_INFINITY, &mut best);
            }
            base += self.net.len(edge);
        }
        best
    }

    /// Cars on connections from the same lane as `c` whose rears still block
    /// it, `base` meters on from the start of `c`, with fronts beyond `past`.
    fn blockers(&self, c: ConnId, base: f64, past: f64, best: &mut (f64, f64)) {
        for &(sib, shared) in &self.net.siblings[c as usize] {
            if let Some(e) = self.range(Edge::Conn(sib)).last() {
                let car = self.car(e);
                let rear = e.s - f64::from(car.length);
                if rear < shared && e.s > past {
                    nearer(best, base + rear, car.speed);
                }
            }
        }
    }

    /// The speed this driver wants here: the limit to taste, and slow enough
    /// for the turn ahead.
    pub(crate) fn desired(&self, v: &Vehicle) -> f64 {
        let d = &v.d;
        let v0 = self.net.limit(d.edge) * d.me.speed;
        match (d.edge, d.next()) {
            (Edge::Conn(c), _) => v0.min(self.net.v_turn[c as usize]),
            (Edge::Lane(_), Some(c)) => {
                let to_end = (self.net.len(d.edge) - d.s).max(0.0);
                v0.min((self.net.v_turn[c as usize].powi(2) + 3.0 * to_end).sqrt())
            }
            _ => v0,
        }
    }

    /// Works out the car's acceleration for this step from the scene at its start.
    fn decide(&mut self, i: usize, t: f64, player: &PlayerObs) {
        if self.vehicles[i].d.bumped.is_some() {
            let d = &mut self.vehicles[i].d;
            (d.acc, d.room) = (0.0, 0.0);
            return;
        }
        let (gap, v_lead) = self.ahead(i);
        let merging = self.player_merging(i, player);
        let v = &self.vehicles[i];
        let (speed, me, edge, s) = (v.speed, v.d.me, v.d.edge, v.d.s);
        // An aggressive driver speeds up and closes in on a player who wants in.
        let pushy = merging.is_some() && me.politeness < 0.4;
        let (v0, time_gap) = if pushy {
            (self.desired(v) * 1.1, me.time_gap * 0.5)
        } else {
            (self.desired(v), me.time_gap)
        };
        let mut acc = idm::accel(speed, v0, time_gap, gap, v_lead);
        let mut room = gap;
        // About every half second, see whether the next lane over is better.
        if (self.steps + u64::from(v.id)).is_multiple_of(30) {
            if let Some((acc, room)) = self.change_lane(i, acc, player) {
                let d = &mut self.vehicles[i].d;
                (d.acc, d.room) = (acc, room.max(0.0));
                return;
            }
        }
        // shortcut: a car sees a stop line only once on its lane, so a lane
        // shorter than its stopping distance ends in a hard stop; look one lane
        // further ahead if baked maps have such lanes.
        if let Edge::Lane(_) = edge {
            let to_end = self.net.len(edge) - s;
            if !self.gate(i, t) {
                acc = acc.min(idm::accel(speed, v0, time_gap, to_end, 0.0));
                room = room.min(to_end);
            }
            if to_end < S0 + 1.5 && speed < me.stop_speed {
                self.vehicles[i].d.stopped_at.get_or_insert(t);
            }
        }
        let merging = merging.filter(|_| !pushy);
        self.react(i, t, player, (v0, time_gap), merging, &mut acc, &mut room);
        let d = &mut self.vehicles[i].d;
        d.acc = acc;
        d.room = room.max(0.0);
    }

    /// Moves a car along its route, never further than its room.
    fn advance(&mut self, i: usize, dt: f64) {
        let Self {
            vehicles,
            net,
            holders,
            ..
        } = self;
        let v = &mut vehicles[i];
        if v.d.bumped.is_some() {
            crate::react::slide(net, v, dt);
            return;
        }
        let d = &mut v.d;
        let mut speed = (v.speed + d.acc * dt).max(0.0);
        let mut ds = 0.5 * (v.speed + speed) * dt;
        if ds > d.room {
            ds = d.room;
            speed = speed.min(ds / dt);
        }
        v.speed = speed;
        d.s += ds;
        while d.s > net.len(d.edge) {
            let over = d.s - net.len(d.edge);
            let next = match d.edge {
                Edge::Lane(_) => match d.route.pop_front() {
                    Some(c) => Edge::Conn(c),
                    None => {
                        d.s = net.len(d.edge);
                        break;
                    }
                },
                Edge::Conn(c) => Edge::Lane(net.to(c)),
            };
            if let Edge::Conn(_) = next {
                d.stopped_at = None;
            }
            d.trail.rotate_right(1);
            d.trail[0] = Some(d.edge);
            d.edge = next;
            d.s = over;
        }
        // Ease back onto the path after a lane change or a bump.
        let off = d.offset.length();
        if off > 0.0 {
            let left = (off - (0.3 * speed).min(1.5) * dt).max(0.0);
            d.offset *= left / off;
            if left <= 0.8 {
                d.from_lane = None;
            }
        }
        // The reservation ends once the rear is out of the connection.
        if let Some(c) = d.held {
            let to = net.g.connections[c as usize].to;
            let inside = d.edge == Edge::Conn(c)
                || (d.edge == Edge::Lane(to) && d.s < f64::from(v.length) + 0.5);
            if !inside && d.edge != Edge::Lane(net.g.connections[c as usize].from) {
                holders[c as usize] -= 1;
                d.held = None;
            }
        }
        net.pose(v);
    }
}

fn nearer(best: &mut (f64, f64), gap: f64, speed: f64) {
    if gap < best.0 {
        *best = (gap, speed);
    }
}
