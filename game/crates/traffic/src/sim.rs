//! The simulation: who is on which edge, car following, and moving every
//! car one step.

use crate::idm::{self, B_COMF, S0};
use crate::lights::Lights;
use crate::net::{flat_dist, pick_next, Net};
use crate::personality::Personality;
use crate::react::{PATIENCE, ROOM};
use crate::rush::busy;
use crate::soon::Soon;
use crate::spawn::Spawner;
use crate::tracks::Tracks;
use crate::vehicle::{Blinker, Cause, Driver, Edge, Kind, Vehicle};
use crate::{Event, PlayerObs, Racer, TrafficConfig};
use glam::DVec3;
use pitstop_core::ipc::TrafficLevel;
use pitstop_map::graph::{ConnId, LaneId, RoadClass, RoadGraph};
use std::collections::VecDeque;
use std::sync::Arc;

/// How far ahead a car at `v` m/s must see: twice its comfortable stopping
/// distance and then some.
pub(crate) fn horizon(v: f64) -> f64 {
    50.0 + v * v / B_COMF
}

/// How fast a car at `v` m/s eases back onto its path sideways, m/s.
pub(crate) fn ease(v: f64) -> f64 {
    (0.3 * v).min(1.5)
}

/// What a driver sees ahead.
pub(crate) struct Sight {
    /// The gap to the nearest car or closed stop line, its speed, and what it is.
    gap: f64,
    speed: f64,
    cause: Cause,
    /// The highest speed from which the turns and limits ahead can still be met.
    cap: f64,
    /// The acceleration that makes room for others merging ahead.
    merge: f64,
}

/// Cars on a motorway further than this from the player look around only
/// every so many steps, m.
const CLOSE: f64 = 150.0;
const SELDOM: u64 = 4;

/// Every so many steps the racers' next seconds are worked out anew: in that
/// time one at 170 mph goes 8 m.
const AHEAD: u64 = 6;

/// A car knocked askew has turned most of the way back after so far, m.
const STRAIGHTEN: f64 = 3.0;

/// A ramp whose last car is slower than this is full, m/s.
const CREEP: f64 = 5.0;

const NO_CLAIM: (f64, u32) = (f64::INFINITY, u32::MAX);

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

    /// Whether this stands for a car on its way out of the edge.
    pub fn ghost(&self) -> bool {
        self.idx & GHOST != 0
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
    /// The oldest claim on each connection, as when and by which car.
    pub(crate) claimed: Vec<(f64, u32)>,
    claims: Vec<ConnId>,
    /// Connections held as a red light holds them, and which they are.
    pub(crate) held: Vec<bool>,
    holding: Vec<ConnId>,
    shutting: Vec<ConnId>,
    pub(crate) tracks: Tracks,
    pub(crate) lights: Lights,
    pub(crate) spawn: Spawner,
    /// The player's car as of this step, the time and how much of a rush
    /// there is.
    pub(crate) player: PlayerObs,
    /// It and the other racers.
    pub(crate) racers: Vec<Racer>,
    /// What is on the road besides the cars in their lanes: the racers' cars,
    /// then those knocked out of theirs.
    pub(crate) things: Vec<PlayerObs>,
    /// The lanes the racers' cars will be on soon.
    pub(crate) soon: Vec<Soon<LaneId>>,
    /// The connections they will rush through soon, much too fast.
    pub(crate) rush: Vec<Soon<ConnId>>,
    now: f64,
    pub(crate) busy: f64,
    steps: u64,
}

impl TrafficSim {
    /// The graph's signals show from now on what this simulation has them
    /// show: two that run at once need a graph each.
    pub fn new(graph: Arc<RoadGraph>, cfg: TrafficConfig) -> Self {
        let net = Net::new(graph.clone());
        Self {
            lights: Lights::new(&net),
            net,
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
            claimed: vec![NO_CLAIM; graph.connections.len()],
            claims: Vec::new(),
            held: vec![false; graph.connections.len()],
            holding: Vec::new(),
            shutting: Vec::new(),
            tracks: Tracks::new(graph.lanes.len()),
            spawn: Spawner::default(),
            player: PlayerObs::default(),
            racers: Vec::new(),
            things: Vec::new(),
            soon: Vec::new(),
            rush: Vec::new(),
            steps: 0,
            now: 0.0,
            busy: 0.0,
        }
    }

    /// Holds `conns` at their stop lines as a red light would, such as
    /// the turns across a crosswalk people are on, until the next call.
    pub fn hold(&mut self, conns: &[ConnId]) {
        for &c in &self.holding {
            self.held[c as usize] = false;
        }
        self.holding.clear();
        self.holding.extend(conns);
        for &c in conns {
            self.held[c as usize] = true;
        }
    }

    /// The ways to shut for a course along `lanes`: those that lead onto it
    /// from elsewhere, but for a freeway's ramps, and those that cross it.
    pub fn across(&self, lanes: &[LaneId]) -> Vec<ConnId> {
        let conns = &self.net.g.connections;
        let mut course = vec![false; self.net.g.lanes.len()];
        lanes.iter().for_each(|&l| course[l as usize] = true);
        let on = |l: LaneId| course[l as usize];
        let mut ways = Vec::new();
        for (k, c) in conns.iter().enumerate().filter(|(_, c)| on(c.to)) {
            match on(c.from) {
                true => ways.extend(&self.net.conflicts[k]),
                false => ways.push(k as ConnId),
            }
        }
        ways.retain(|&c| !on(conns[c as usize].from) && !self.net.open(c));
        ways.sort_unstable();
        ways.dedup();
        ways
    }

    /// Shuts `conns` to the traffic until the next call, such as the side
    /// streets' ways onto a course (see `across`), whatever `hold` holds.
    /// Drivers take another way where there is one and stop at the line where
    /// there is none. Those already on a crossing or past it drive on: `refill`
    /// leaves none.
    pub fn shut(&mut self, conns: &[ConnId]) {
        let shut = &mut self.net.shut;
        for &c in &self.shutting {
            shut[c as usize] = false;
        }
        self.shutting.clear();
        self.shutting.extend(conns);
        for &c in conns {
            shut[c as usize] = true;
        }
        // Those who meant to go there choose again (see `plan`).
        for d in self.vehicles.iter_mut().map(|v| &mut v.d) {
            let bars = |c: &ConnId| shut[*c as usize] && !d.holds(*c);
            let k = d.route.iter().position(bars);
            d.route.truncate(k.unwrap_or(d.route.len()));
        }
    }

    pub fn vehicles(&self) -> &[Vehicle] {
        &self.vehicles
    }

    /// Moves the traffic `dt` seconds on around the player alone.
    pub fn step(&mut self, dt: f64, t: f64, real_hour: f32, player: &PlayerObs) -> &[Event] {
        let player = Racer {
            who: 0,
            car: *player,
        };
        self.step_for(dt, t, real_hour, &[player])
    }

    /// Moves the traffic `dt` seconds on. `t` is the world time that drives the
    /// signals. `real_hour` is the time of day on the city's clocks, whatever
    /// hour the light shows: it says how busy real traffic is. Drivers look out
    /// for all the `racers`, in any order. Cars come and go around the player,
    /// who must be one of them, and out of its sight.
    pub fn step_for(&mut self, dt: f64, t: f64, real_hour: f32, racers: &[Racer]) -> &[Event] {
        self.events.clear();
        let put = self.take_in(racers);
        let player = self.player;
        self.steps += 1;
        // The evening's queues are a part of real traffic alone.
        let real = self.cfg.level == TrafficLevel::Real && self.spawn.density.is_none();
        (self.now, self.busy) = (t, if real { busy(real_hour) } else { 0.0 });
        self.maintain(&player, real_hour);
        self.plan();
        for p in put {
            self.clear_way(&p);
        }
        self.things.clear();
        self.things.extend(self.racers.iter().map(|r| r.car));
        let astray = self.vehicles.iter().filter_map(Vehicle::astray);
        self.things.extend(astray);
        if self.steps % AHEAD == 1 {
            self.look_ahead();
        }
        self.build_index();
        self.run_lights(t, real_hour, &player, self.steps);
        for i in 0..self.vehicles.len() {
            if self.due(i) {
                self.decide(i, t);
            }
        }
        for i in 0..self.vehicles.len() {
            self.advance(i, dt);
        }
        &self.events
    }

    /// Whether car `i` looks around in this step: each step near a racer
    /// or where there are lines to stop at, and every `SELDOM` steps further
    /// off on a motorway, where nobody can tell.
    fn due(&self, i: usize) -> bool {
        let v = &self.vehicles[i];
        let turn = (self.steps + u64::from(v.id)).is_multiple_of(SELDOM);
        let motorway =
            matches!(v.d.edge, Edge::Lane(l) if self.net.class(l) == RoadClass::Motorway);
        let close = |r: &Racer| flat_dist(v.pos, r.car.pos) < CLOSE;
        turn || !motorway || v.d.odo == 0.0 || self.racers.iter().any(close)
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
        let truck = kind.is_truck();
        route.extend(pick_next(&self.net, &mut self.rng, lane, truck, &|_| false));
        let id = self.next_id;
        self.next_id += 1;
        let d = Driver {
            me,
            edge: Edge::Lane(lane),
            s,
            odo: 0.0,
            trail: [None; 4],
            route,
            held: Vec::with_capacity(2),
            stopped_at: None,
            claim: None,
            acc: 0.0,
            cause: Cause::Nothing,
            room: 0.0,
            honked: f64::NEG_INFINITY,
            yielding: false,
            blocked: None,
            back: 0.0,
            offset: DVec3::ZERO,
            askew: 0.0,
            from_lane: None,
            knock: None,
        };
        let mut v = Vehicle {
            id,
            pos: DVec3::ZERO,
            yaw: 0.0,
            pitch: 0.0,
            speed,
            kind,
            length,
            width,
            braking: false,
            signal: Blinker::Off,
            hazards: false,
            d,
        };
        self.net.pose(&mut v);
        self.vehicles.push(v);
        id
    }

    /// Takes a car out of the traffic, as when somebody else drives it on.
    pub fn take(&mut self, id: u32) -> Option<Vehicle> {
        let i = self.vehicles.iter().position(|v| v.id == id)?;
        let car = self.vehicles[i].clone();
        self.remove(i);
        Some(car)
    }

    pub(crate) fn remove(&mut self, i: usize) {
        for h in &self.vehicles[i].d.held {
            self.holders[h.conn as usize] -= 1;
        }
        self.vehicles.swap_remove(i);
    }

    fn build_index(&mut self) {
        self.index.clear();
        for (i, v) in self.vehicles.iter().enumerate() {
            if v.d.knock.is_some_and(|k| k.astray) {
                continue;
            }
            let (key, idx) = (self.net.key(v.d.edge), i as u32);
            self.index.push(Entry { key, s: v.d.s, idx });
            // The rear may still be on the edges just driven.
            let mut beyond = v.d.s;
            for &past in v.d.trail.iter().map_while(|e| e.as_ref()) {
                if beyond >= f64::from(v.length) {
                    break;
                }
                let s = self.net.len(past) + beyond;
                self.index.push(Entry {
                    key: self.net.key(past),
                    s,
                    idx: idx | GHOST,
                });
                beyond = s;
            }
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
            if !e.ghost() {
                self.slot[e.car()] = k;
            }
        }
        for &c in &self.claims {
            self.claimed[c as usize] = NO_CLAIM;
        }
        self.claims.clear();
        for v in &self.vehicles {
            if let Some((c, since)) = v.d.claim {
                let oldest = &mut self.claimed[c as usize];
                if (since, v.id) < *oldest {
                    *oldest = (since, v.id);
                }
                self.claims.push(c);
            }
        }
        for &l in &self.touched {
            self.committed[l as usize] = 0.0;
        }
        self.touched.clear();
        for v in &self.vehicles {
            for h in &v.d.held {
                // Until the front is on the lane after it.
                if v.d.odo < h.enter + self.net.len(Edge::Conn(h.conn)) {
                    let to = self.net.to(h.conn);
                    self.committed[to as usize] += f64::from(v.length) + S0;
                    self.touched.push(to);
                }
            }
        }
    }

    /// Picks connections ahead until every car's route reaches past all it
    /// must see.
    fn plan(&mut self) {
        let Self {
            vehicles,
            net,
            rng,
            index,
            ..
        } = self;
        // The cars on a lane are as of the last step, some since removed.
        let speeds: Vec<f64> = vehicles.iter().map(|v| v.speed).collect();
        let full = |lane: LaneId| {
            let n = index.partition_point(|e| e.key <= net.key(Edge::Lane(lane)));
            let last = n.checked_sub(1).map(|k| index[k]);
            let on = last.filter(|e| e.key == net.key(Edge::Lane(lane)));
            on.is_some_and(|e| speeds.get(e.car()).is_some_and(|&v| v < CREEP))
        };
        for v in vehicles.iter_mut() {
            let want = horizon(v.speed) + 30.0;
            let truck = v.kind.is_truck();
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
                let Some(c) = pick_next(net, rng, last, truck, &full) else {
                    break;
                };
                d.route.push_back(c);
                last = net.to(c);
                dist += net.len(Edge::Conn(c)) + net.len(Edge::Lane(last));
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

    /// The car just ahead on this car's own edge, a car on a connection from
    /// the same lane still in its way, or the car ahead in the lane it is
    /// leaving: the gap to the nearest one's rear and its speed.
    fn nearby(&self, i: usize) -> Near {
        let d = &self.vehicles[i].d;
        let mut best = (f64::INFINITY, 0.0, Cause::Nothing);
        let k = self.slot[i];
        if k > 0 && self.index[k - 1].key == self.index[k].key {
            let e = &self.index[k - 1];
            let car = self.car(e);
            nearer(&mut best, e.s - f64::from(car.length) - d.s, car);
        }
        // Just through a connection, cars that took one beside it still count.
        match (d.edge, d.trail[0]) {
            (Edge::Conn(c), _) => self.blockers(c, -d.s, d.s, &mut best),
            (Edge::Lane(_), Some(Edge::Conn(c))) => {
                let along = self.net.len(Edge::Conn(c)) + d.s;
                self.blockers(c, -along, along, &mut best);
            }
            _ => {}
        }
        // While still straddling its old lane, the car ahead there counts too.
        if let (Some(old), Edge::Lane(now)) = (d.from_lane, d.edge) {
            let s = d.s * self.net.len(Edge::Lane(old)) / self.net.len(Edge::Lane(now));
            let cars = self.range(Edge::Lane(old)).iter().rev();
            if let Some(e) = cars.filter(|e| e.car() != i).find(|e| e.s > s) {
                let car = self.car(e);
                nearer(&mut best, e.s - f64::from(car.length) - s, car);
            }
        }
        best
    }

    /// Looks along car `i`'s route as far as it needs to, across any number
    /// of lanes and connections, for the nearest car or closed stop line, and
    /// for the turns and lower limits it must slow for.
    fn look(&mut self, i: usize, t: f64) -> Sight {
        let (mut gap, mut speed, mut cause) = self.nearby(i);
        let v = &self.vehicles[i];
        let (far, taste) = (horizon(v.speed), v.d.me.speed);
        let (mut edge, mut dist) = (v.d.edge, self.net.len(v.d.edge) - v.d.s);
        let (mut cap, mut merge, mut k) = (f64::INFINITY, f64::INFINITY, 0);
        let v0 = self.desired(v);
        if let Edge::Conn(c) = edge {
            if self.net.open(c) {
                merge = self.merge(i, c, -v.d.s, v0);
            }
        }
        // Slowing at 1.5 m/s² from this speed reaches `v` within `dist` meters.
        let slow_for = |v: f64, dist: f64| (v * v + 3.0 * dist.max(0.0)).sqrt();
        if let Edge::Lane(l) = edge {
            let left = self.wait(i, l, -self.vehicles[i].d.s, 0);
            if let Some(left) = left.filter(|&left| left < gap) {
                (gap, speed, cause) = (left, 0.0, Cause::End);
            }
        }
        loop {
            // A car ahead may be past the line at the end of the lane and not
            // past the end.
            let line = match edge {
                Edge::Lane(l) => dist - self.net.back[l as usize],
                Edge::Conn(_) => dist,
            };
            if line >= gap || dist >= far {
                break;
            }
            let next = match edge {
                Edge::Conn(c) => Edge::Lane(self.net.to(c)),
                Edge::Lane(l) => {
                    // Stay clear of a crossing path that passes close to the line.
                    let me = &self.vehicles[i].d;
                    let used = |&&(k, _, past): &&(ConnId, f64, f64)| {
                        !me.holds(k) && self.in_use(k, past, i)
                    };
                    let near = self.net.brushed_by[l as usize].iter().filter(used);
                    let keep = near.map(|&(_, depth, _)| depth).fold(0.0, f64::max);
                    let next = self.vehicles[i].d.route.get(k).copied();
                    if next.is_none() && self.net.leaves(l) {
                        break;
                    }
                    let Some(c) = next else {
                        (gap, speed, cause) = (dist - keep, 0.0, Cause::End);
                        break;
                    };
                    if self.net.open(c) && !self.net.shut[c as usize] {
                        merge = merge.min(self.merge(i, c, dist, v0));
                    } else if !self.line(i, c, k, dist, keep, t) {
                        let back = self.net.back[l as usize];
                        (gap, speed, cause) = ((dist - back).max(0.0), 0.0, Cause::Line(c));
                        break;
                    }
                    k += 1;
                    cap = cap.min(slow_for(self.net.v_turn[c as usize], dist));
                    Edge::Conn(c)
                }
            };
            if let Edge::Lane(_) = next {
                cap = cap.min(slow_for(self.limit(next, 0.0) * taste, dist));
            }
            let mut best = (gap, speed, cause);
            if let Some(e) = self.range(next).last() {
                let car = self.car(e);
                nearer(&mut best, dist + e.s - f64::from(car.length), car);
            }
            match next {
                Edge::Conn(c) => self.blockers(c, dist, f64::NEG_INFINITY, &mut best),
                Edge::Lane(l) => {
                    let left = self.wait(i, l, dist, k);
                    if let Some(left) = left.filter(|&left| left < best.0) {
                        best = (left, 0.0, Cause::End);
                    }
                }
            }
            (gap, speed, cause) = best;
            dist += self.net.len(next);
            edge = next;
        }
        Sight {
            gap,
            speed,
            cause,
            cap,
            merge,
        }
    }

    /// How far car `i` may go before a track across lane `l` that is not clear,
    /// `before` meters ahead. Waiting there it leaves the way at the end of the
    /// lane, the `k`th on its route, to others.
    fn wait(&mut self, i: usize, l: LaneId, before: f64, k: usize) -> Option<f64> {
        let left = self.track_ahead(i, l, before)?;
        let next = self.vehicles[i].d.route.get(k).copied();
        if let Some(c) = next.filter(|&c| self.vehicles[i].d.holds(c)) {
            self.unreserve(i, c);
        }
        Some(left)
    }

    /// Cars that took a connection from the same lane as `c`, on it or just
    /// past it, whose rears still block `c`: `base` meters on from the start
    /// of `c`, with fronts beyond `past`.
    fn blockers(&self, c: ConnId, base: f64, past: f64, best: &mut Near) {
        for &(sib, shared) in &self.net.siblings[c as usize] {
            let len = self.net.len(Edge::Conn(sib));
            let after = Edge::Lane(self.net.to(sib));
            let on = self.range(Edge::Conn(sib)).last().map(|e| (e.s, e));
            // A car that came another way is not on this one.
            let took = |e: &&Entry| self.car(e).d.trail.contains(&Some(Edge::Conn(sib)));
            let last = self.range(after).iter().rev().find(took);
            let beyond = last.map(|e| (len + e.s, e));
            for (front, e) in on.into_iter().chain(beyond) {
                let car = self.car(e);
                let rear = front - f64::from(car.length);
                if rear < shared && front > past {
                    nearer(best, base + rear, car);
                }
            }
        }
    }

    /// The speed limit `s` meters along an edge, or the pace of the evening
    /// rush there.
    pub(crate) fn limit(&self, e: Edge, s: f64) -> f64 {
        let (lane, along) = match e {
            Edge::Lane(l) => (l, s),
            Edge::Conn(c) => (self.net.to(c), s - self.net.len(e)),
        };
        let pace = self.net.rush.pace(lane, along, self.now, self.busy);
        self.net.limit(e, s).min(pace)
    }

    /// The speed this driver wants on its edge: the limit to taste, and slow
    /// enough for the turn it is in.
    pub(crate) fn desired(&self, v: &Vehicle) -> f64 {
        let d = &v.d;
        let v0 = self.limit(d.edge, d.s) * d.me.speed;
        match d.edge {
            Edge::Conn(c) => v0.min(self.net.v_turn[c as usize]),
            Edge::Lane(_) => v0,
        }
    }

    /// Works out the car's acceleration for this step from the scene at its start.
    fn decide(&mut self, i: usize, t: f64) {
        if self.vehicles[i].d.knock.is_some() {
            let d = &mut self.vehicles[i].d;
            (d.acc, d.room, d.back) = (0.0, 0.0, 0.0);
            return;
        }
        let sight = self.look(i, t);
        let merging = self.player_merging(i, &self.player);
        let v = &self.vehicles[i];
        let (speed, me) = (v.speed, v.d.me);
        let v0 = self.desired(v).min(sight.cap);
        // An aggressive driver speeds up and closes in on a player who wants in.
        let pushy = merging.is_some() && me.politeness < 0.4;
        let (v0, time_gap) = if pushy {
            (v0 * 1.1, me.time_gap * 0.5)
        } else {
            (v0, me.time_gap)
        };
        let follow = self.net.follow(v.d.edge);
        let mut acc = follow(speed, v0, time_gap, sight.gap, sight.speed);
        if self.net.on_freeway(v.d.edge) {
            acc = idm::soften(acc, speed, sight.gap, sight.speed);
        }
        acc = acc.min(sight.merge);
        let mut room = sight.gap;
        let ahead = self.thing_ahead(i);
        // About every half second, see whether the next lane over is better.
        let car_ahead = matches!(sight.cause, Cause::Car(_) | Cause::Nothing);
        // Going round the player's car takes some room before it.
        let blocked = v.d.blocked.is_some_and(|since| t - since > PATIENCE)
            && v.d.back == 0.0
            && v.d.room > ROOM - 0.5;
        if (car_ahead || blocked) && (self.steps + u64::from(v.id)).is_multiple_of(30) {
            let held_up = ahead.map_or(acc, |(_, (gap, v_p))| {
                acc.min(follow(speed, v0, time_gap, gap, v_p))
            });
            if let Some((acc, room)) = self.change_lane(i, held_up, blocked) {
                let d = &mut self.vehicles[i].d;
                (d.acc, d.room, d.blocked, d.back) = (acc, room.max(0.0), None, 0.0);
                return;
            }
        }
        let merging = merging.filter(|_| !pushy);
        let first = self.react(
            i,
            t,
            ahead.map(|a| a.1),
            (v0, time_gap),
            merging,
            &mut acc,
            &mut room,
        );
        let by = ahead.map_or(0, |a| a.0);
        let (blocked, back) = self.make_way(i, t, by, first, (sight.gap, sight.cause));
        let d = &mut self.vehicles[i].d;
        (d.blocked, d.back) = (blocked, back);
        d.acc = acc;
        d.room = room.max(0.0);
        d.cause = if first.is_some() {
            Cause::Player
        } else {
            sight.cause
        };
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
        if v.d.knock.is_some() {
            crate::crash::slide(net, holders, v, dt);
            return;
        }
        let d = &mut v.d;
        if d.back > 0.0 {
            let ds = (d.back * dt).min(d.s);
            (d.s, d.odo) = (d.s - ds, d.odo - ds);
            net.pose(v);
            return;
        }
        let mut speed = (v.speed + d.acc * dt).max(0.0);
        let mut ds = 0.5 * (v.speed + speed) * dt;
        if ds > d.room {
            ds = d.room;
            speed = speed.min(ds / dt);
        }
        v.speed = speed;
        d.room -= ds;
        d.s += ds;
        d.odo += ds;
        while d.s > net.len(d.edge) {
            let over = d.s - net.len(d.edge);
            let next = match d.edge {
                Edge::Lane(_) => match d.route.pop_front() {
                    Some(c) => {
                        (d.stopped_at, d.claim) = (None, None);
                        Edge::Conn(c)
                    }
                    None => {
                        d.s = net.len(d.edge);
                        break;
                    }
                },
                Edge::Conn(c) => Edge::Lane(net.to(c)),
            };
            d.trail.rotate_right(1);
            d.trail[0] = Some(d.edge);
            d.edge = next;
            d.s = over;
        }
        // Straighten out and ease back onto the path after a lane change or a
        // knock.
        if d.askew != 0.0 {
            d.askew *= (-ds / STRAIGHTEN).exp();
            d.askew = if d.askew.abs() < 0.01 { 0.0 } else { d.askew };
        }
        let off = d.offset.length();
        if off > 0.0 {
            let left = (off - ease(speed) * dt).max(0.0);
            d.offset *= left / off;
            if left <= 0.8 {
                d.from_lane = None;
            }
        }
        // A reservation ends once the rear is out of the connection.
        let odo = d.odo;
        d.held.retain(|h| {
            let through = odo >= h.leave;
            if through {
                holders[h.conn as usize] -= 1;
            }
            !through
        });
        net.pose(v);
    }
}

/// The gap to the nearest thing ahead, its speed, and what it is.
type Near = (f64, f64, Cause);

fn nearer(best: &mut Near, gap: f64, car: &Vehicle) {
    if gap < best.0 {
        *best = (gap, car.speed, Cause::Car(car.id));
    }
}
