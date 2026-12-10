//! The simulation: who is on which edge, car following, and moving every
//! car one step.

use crate::idm;
use crate::net::{pick_next, Net};
use crate::personality::Personality;
use crate::spawn::Spawner;
use crate::vehicle::{Blinker, Driver, Edge, Kind, Vehicle};
use crate::{Event, PlayerObs, TrafficConfig};
use glam::DVec3;
use pitstop_map::graph::{LaneId, RoadGraph};
use std::sync::Arc;

/// How far ahead a driver looks for other cars, in meters.
const LOOK: f64 = 150.0;

/// A car's place in the step's index: the edge's key, how far along, and the car.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Entry {
    pub key: u32,
    pub s: f64,
    pub idx: u32,
}

pub struct TrafficSim {
    pub(crate) net: Net,
    pub(crate) cfg: TrafficConfig,
    pub(crate) rng: fastrand::Rng,
    pub(crate) vehicles: Vec<Vehicle>,
    events: Vec<Event>,
    next_id: u32,
    /// Every car by edge, front first, built at the start of each step.
    index: Vec<Entry>,
    /// Where each car's entry sits in `index`.
    slot: Vec<usize>,
    pub(crate) spawn: Spawner,
}

impl TrafficSim {
    pub fn new(graph: Arc<RoadGraph>, cfg: TrafficConfig) -> Self {
        Self {
            net: Net::new(graph),
            rng: fastrand::Rng::with_seed(cfg.seed),
            cfg,
            vehicles: Vec::new(),
            events: Vec::new(),
            next_id: 0,
            index: Vec::new(),
            slot: Vec::new(),
            spawn: Spawner::default(),
        }
    }

    pub fn vehicles(&self) -> &[Vehicle] {
        &self.vehicles
    }

    /// Moves the traffic `dt` seconds on. `t` is the world time that drives the
    /// signals and `hour` the time of day that sets how busy the roads are.
    pub fn step(&mut self, dt: f64, t: f64, hour: f32, player: &PlayerObs) -> &[Event] {
        self.events.clear();
        self.maintain(player, hour);
        self.build_index();
        for i in 0..self.vehicles.len() {
            self.decide(i, t);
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
        let next = pick_next(&self.net, &mut self.rng, lane);
        let id = self.next_id;
        self.next_id += 1;
        let d = Driver {
            me,
            edge: Edge::Lane(lane),
            s,
            prev: None,
            next,
            held: None,
            stopped_at: None,
            acc: 0.0,
            room: 0.0,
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
        self.vehicles.swap_remove(i);
    }

    fn build_index(&mut self) {
        self.index.clear();
        for (i, v) in self.vehicles.iter().enumerate() {
            let key = self.net.key(v.d.edge);
            self.index.push(Entry {
                key,
                s: v.d.s,
                idx: i as u32,
            });
        }
        self.index.sort_unstable_by(|a, b| {
            a.key
                .cmp(&b.key)
                .then(b.s.total_cmp(&a.s))
                .then(a.idx.cmp(&b.idx))
        });
        self.slot.resize(self.vehicles.len(), 0);
        for (k, e) in self.index.iter().enumerate() {
            self.slot[e.idx as usize] = k;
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
        &self.vehicles[e.idx as usize]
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
        let (mut edge, mut base) = (d.edge, self.net.len(d.edge) - d.s);
        for _ in 0..2 {
            if best.0 < base || base > LOOK {
                break;
            }
            edge = match edge {
                Edge::Lane(_) => match d.next {
                    Some(c) => Edge::Conn(c),
                    None => break,
                },
                Edge::Conn(c) => Edge::Lane(self.net.g.connections[c as usize].to),
            };
            if let Some(e) = self.range(edge).last() {
                let car = self.car(e);
                nearer(&mut best, base + e.s - f64::from(car.length), car.speed);
            }
            base += self.net.len(edge);
        }
        best
    }

    /// The speed this driver wants here: the limit to taste, and slow enough
    /// for the turn ahead.
    fn desired(&self, v: &Vehicle) -> f64 {
        let d = &v.d;
        let v0 = self.net.limit(d.edge) * d.me.speed;
        match (d.edge, d.next) {
            (Edge::Conn(c), _) => v0.min(self.net.v_turn[c as usize]),
            (Edge::Lane(_), Some(c)) => {
                let to_end = (self.net.len(d.edge) - d.s).max(0.0);
                v0.min((self.net.v_turn[c as usize].powi(2) + 3.0 * to_end).sqrt())
            }
            _ => v0,
        }
    }

    /// Works out the car's acceleration for this step from the scene at its start.
    fn decide(&mut self, i: usize, _t: f64) {
        let (gap, v_lead) = self.ahead(i);
        let v = &self.vehicles[i];
        let (speed, me, edge, s) = (v.speed, v.d.me, v.d.edge, v.d.s);
        let v0 = self.desired(v);
        let mut acc = idm::accel(speed, v0, me.time_gap, gap, v_lead);
        let mut room = gap;
        if let (Edge::Lane(_), None) = (edge, v.d.next) {
            let to_end = self.net.len(edge) - s;
            acc = acc.min(idm::accel(speed, v0, me.time_gap, to_end, 0.0));
            room = room.min(to_end);
        }
        let d = &mut self.vehicles[i].d;
        d.acc = acc;
        d.room = room.max(0.0);
    }

    /// Moves a car along its route, never further than its room.
    fn advance(&mut self, i: usize, dt: f64) {
        let Self {
            vehicles, net, rng, ..
        } = self;
        let v = &mut vehicles[i];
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
            match d.edge {
                Edge::Lane(_) => {
                    let Some(c) = d.next.take() else {
                        d.s = net.len(d.edge);
                        break;
                    };
                    d.prev = Some(d.edge);
                    d.edge = Edge::Conn(c);
                    d.stopped_at = None;
                }
                Edge::Conn(c) => {
                    let to = net.g.connections[c as usize].to;
                    d.prev = Some(d.edge);
                    d.edge = Edge::Lane(to);
                    d.next = pick_next(net, rng, to);
                }
            }
            d.s = over;
        }
        net.pose(v);
    }
}

fn nearer(best: &mut (f64, f64), gap: f64, speed: f64) {
    if gap < best.0 {
        *best = (gap, speed);
    }
}
