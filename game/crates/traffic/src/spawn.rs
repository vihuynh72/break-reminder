//! Keeping the right number of cars around the player. Cars are removed only
//! where the player cannot see them and added only where no racer can.

use crate::freeway::{is_freeway, EXITS};
use crate::idm::{self, B_COMF, S0};
use crate::net::{apart, flat, flat_dist};
use crate::personality::Personality;
use crate::rush::PACKED;
use crate::sim::TrafficSim;
use crate::vehicle::{Driver, Edge, Kind, Vehicle};
use crate::{PlayerObs, Racer};
use glam::DVec3;
use pitstop_core::ipc::TrafficLevel;
use pitstop_map::graph::{ConnId, LaneId, LaneKind, RoadClass};

/// Traffic through the day, hour by hour, as a share of the usual daytime level.
const RHYTHM: [f64; 24] = [
    0.15, 0.1, 0.08, 0.08, 0.12, 0.3, 0.6, 1.0, 1.2, 0.95, 0.85, 0.9, 0.95, 0.9, 0.9, 1.0, 1.15,
    1.25, 1.0, 0.75, 0.6, 0.5, 0.4, 0.25,
];

/// Cars per lane-kilometer on a usual day.
fn usual(class: RoadClass) -> f64 {
    match class {
        RoadClass::Motorway => 20.0,
        RoadClass::Ramp => 8.0,
        RoadClass::Arterial => 15.0,
        RoadClass::Collector => 10.0,
        RoadClass::Residential => 5.0,
        RoadClass::Service => 1.0,
    }
}

/// How many times as many there are at a level. Real traffic comes and goes
/// with the hour; the other levels mean the same by day and by night.
pub(crate) fn times(level: TrafficLevel, hour: f32) -> f64 {
    match level {
        TrafficLevel::None => 0.0,
        TrafficLevel::Light => 0.4,
        TrafficLevel::Real => share(hour),
        TrafficLevel::Heavy => 1.8,
    }
}

/// How much traffic there is at `hour`, as a share of the usual daytime level.
pub(crate) fn share(hour: f32) -> f64 {
    let h = f64::from(hour).rem_euclid(24.0);
    let (i, f) = (h as usize % 24, h.fract());
    RHYTHM[i] * (1.0 - f) + RHYTHM[(i + 1) % 24] * f
}

/// On a freeway cars are kept this far around a point this far ahead of the
/// player, m, on it and its ramps, and on the streets below only this near.
pub(crate) const FREEWAY_RADIUS: f64 = 675.0;
pub(crate) const FREEWAY_AHEAD: f64 = 225.0;
const STREETS_BELOW: f64 = 250.0;
/// What share of a motorway's traffic is trucks, in its two right lanes.
const TRUCKS: f64 = 0.07;
/// There may be this many times as many cars there.
const FREEWAY_MORE: f64 = 1.5;

/// A long lane is filled by stretches about this long, m, as only a part of it
/// may be near the player.
const STRETCH: f64 = 200.0;
/// Where one does not fit, a spot this much further along is tried, m.
const FURTHER: f64 = 15.0;

/// A lane's middle this near the player's car is under it, m.
const UNDER: f64 = 6.0;
/// A racer's car this far from where it was a step ago was put there, m: it
/// cannot drive so far, nor be knocked.
const PUT: f64 = 2.0;

/// Whether a racer could see a point: anything close, or ahead within a
/// few blocks; from a freeway, with nothing in the way and mirrors that show
/// the road behind, twice as far.
pub(crate) fn visible(player: &PlayerObs, p: DVec3, freeway: bool) -> bool {
    let rel = flat(p - player.pos);
    let dist = rel.length();
    let ahead = -rel.x * player.yaw.sin() - rel.y * player.yaw.cos();
    let (near, far) = if freeway {
        (160.0, 600.0)
    } else {
        (80.0, 300.0)
    };
    dist < near || (dist < far && ahead > 0.3 * dist)
}

/// How far the front of a car is from `at` at least, by any road, m.
pub(crate) fn beeline(v: &Vehicle, at: DVec3) -> f64 {
    flat_dist(v.pos, at) - f64::from(v.length) / 2.0 - v.d.offset.length()
}

/// Stretches of the lanes near the player, from and to so far along them, with
/// running totals of the cars they should hold, how many that makes in all, and
/// how many are there.
#[derive(Default)]
pub(crate) struct Pool {
    lanes: Vec<(LaneId, [f64; 2], f64)>,
    pub target: f64,
    pub cars: usize,
}

#[derive(Default)]
pub(crate) struct Spawner {
    /// Cars are only added and removed by hand (tests).
    pub manual: bool,
    /// The motorway's lanes near the player and the other roads', kept apart
    /// so that neither fills up with the other's cars.
    pub pools: [Pool; 2],
    /// The player is on a freeway or a ramp.
    pub freeway: bool,
    /// How many times the usual number of cars there are, if neither the level
    /// nor the hour says.
    pub density: Option<f64>,
    /// Where the player was, and the hour, when `lanes` was built.
    built: Option<(DVec3, f32)>,
    /// Where each racer was a step ago.
    last: Vec<(u32, DVec3)>,
}

impl Spawner {
    fn last_of(&self, who: u32) -> Option<DVec3> {
        self.last.iter().find(|l| l.0 == who).map(|l| l.1)
    }
}

impl TrafficSim {
    /// Changes how busy the roads are. Cars are added and removed to match
    /// only where the player cannot see them.
    pub fn set_level(&mut self, level: TrafficLevel) {
        self.cfg.level = level;
        self.spawn.built = None;
    }

    /// Has so many times the usual number of cars on the road, whatever the
    /// level and the hour, and no evening queues. `None` leaves it to those
    /// again. Cars come and go for it where the player cannot see them.
    pub fn set_density(&mut self, times: Option<f64>) {
        if self.spawn.density != times {
            self.spawn.density = times;
            self.spawn.built = None;
        }
    }

    /// Takes every car away and fills the roads anew in the next step, with
    /// `density` as for `set_density` and `shut` as for `shut`, so that nobody
    /// is left on a way that is shut now. The same seed puts the same cars in
    /// the same places when the player and the hour are the same. The lights go
    /// back to their plan, and so to what it shows at the time.
    pub fn refill(&mut self, seed: u64, density: Option<f64>, shut: &[ConnId]) {
        (0..self.vehicles.len()).for_each(|_| self.remove(0));
        self.rng = fastrand::Rng::with_seed(seed);
        self.spawn.last.clear();
        self.lights.restart(&self.net.g.signals);
        self.set_density(density);
        self.shut(shut);
    }

    /// Whether the player could see `p` in the last step: anything close, or
    /// ahead within a few blocks. Cars come and go only where it could not.
    pub fn visible(&self, p: DVec3) -> bool {
        visible(&self.player, p, self.spawn.freeway)
    }

    /// Whether a racer's car was put where it is since the last step.
    pub(crate) fn was_put(&self, racer: &Racer) -> bool {
        let last = self.spawn.last_of(racer.who);
        !self.spawn.manual && last.is_none_or(|p| p.distance(racer.car.pos) > PUT)
    }

    /// Removes cars that are too far or too many and adds cars where there are too few.
    pub(crate) fn maintain(&mut self, player: &PlayerObs, hour: f32) {
        if self.spawn.manual {
            return;
        }
        // On the first step, or after the player is moved far, fill the area at once.
        let fill = self
            .spawn
            .last_of(0)
            .is_none_or(|p| p.distance(player.pos) > 100.0);
        self.spawn.last.clear();
        let now = self.racers.iter().map(|r| (r.who, r.car.pos));
        self.spawn.last.extend(now);
        let stale = self
            .spawn
            .built
            .is_none_or(|(p, h)| p.distance(player.pos) > 50.0 || (h - hour).abs() > 0.05);
        if stale {
            self.survey(player, hour);
        }
        self.cull(player);
        for pool in 0..2 {
            let target = self.spawn.pools[pool].target as usize;
            let mut tries = if fill { 4 * target } else { 3 };
            while self.spawn.pools[pool].cars < target && tries > 0 {
                tries -= 1;
                self.try_spawn(player, pool, fill);
            }
        }
    }

    fn survey(&mut self, player: &PlayerObs, hour: f32) {
        self.spawn.freeway = self.on_freeway(player);
        let g = &self.net.g;
        let mut pools = [Pool::default(), Pool::default()];
        let own = self.spawn.density;
        let times = own.unwrap_or_else(|| times(self.cfg.level, hour));
        // As far as cars are kept from the player anywhere.
        let reach = self.cfg.radius_m.max(FREEWAY_AHEAD + FREEWAY_RADIUS);
        let at = flat(player.pos);
        for id in g.lanes_near(at - reach, at + reach) {
            let (lane, id) = (&g.lanes[id as usize], id as usize);
            let net = &self.net;
            let avoided = net.doomed[id] || net.pocket[id] || net.closed[id];
            if lane.kind != LaneKind::Drive || lane.path.len() < 2 || avoided {
                continue;
            }
            let class = g.segments[lane.segment as usize].class;
            let pool = &mut pools[usize::from(class != RoadClass::Motorway)];
            let freeway = &self.net.freeway;
            let leaving = freeway.leaving(id as LaneId) || freeway.ending(id as LaneId);
            let share = if leaving { EXITS } else { 1.0 };
            let full = usual(class) * times * share;
            let edge = Edge::Lane(id as LaneId);
            let n = (self.net.len(edge) / STRETCH).ceil().max(1.0);
            let long = self.net.len(edge) / n;
            for from in (0..n as u32).map(|k| f64::from(k) * long) {
                let middle = self.net.at(edge, from + long / 2.0).0;
                if self.within(player, middle, class, 0.0) {
                    let slow = net.rush.slow(id as LaneId, from + long / 2.0, self.busy);
                    let full = if slow { full * PACKED } else { full };
                    pool.target += full * long / 1000.0;
                    let stretch = [from, from + long];
                    pool.lanes.push((id as LaneId, stretch, pool.target));
                }
            }
        }
        let more = if self.spawn.freeway {
            FREEWAY_MORE
        } else {
            1.0
        };
        let total: f64 = pools.iter().map(|p| p.target).sum();
        let fits = (self.cfg.max_vehicles as f64 * more / total.max(1.0)).min(1.0);
        for p in &mut pools {
            p.target *= fits;
        }
        let sp = &mut self.spawn;
        sp.pools = pools;
        sp.built = Some((player.pos, hour));
    }

    /// Whether the player's car is on a motorway or a ramp.
    fn on_freeway(&self, player: &PlayerObs) -> bool {
        let g = &self.net.g;
        let under = |a: DVec3, b: DVec3| {
            let ab = b - a;
            let k = ((player.pos - a).dot(ab) / ab.length_squared().max(1e-9)).clamp(0.0, 1.0);
            apart(player.pos, a + ab * k) < UNDER
        };
        let at = flat(player.pos);
        g.lanes_near(at - UNDER, at + UNDER).into_iter().any(|l| {
            let l = &g.lanes[l as usize];
            is_freeway(g.segments[l.segment as usize].class)
                && l.path.windows(2).any(|w| under(w[0], w[1]))
        })
    }

    /// Whether cars are kept at `p` on a road of `class`, or `over` meters
    /// past where they are.
    fn within(&self, player: &PlayerObs, p: DVec3, class: RoadClass, over: f64) -> bool {
        if !self.spawn.freeway {
            return flat_dist(p, player.pos) < self.cfg.radius_m + over;
        }
        if !is_freeway(class) {
            return flat_dist(p, player.pos) < STREETS_BELOW + over;
        }
        let ahead = DVec3::new(-player.yaw.sin(), 0.0, -player.yaw.cos()) * FREEWAY_AHEAD;
        flat_dist(p, player.pos + ahead) < FREEWAY_RADIUS + over
    }

    fn cull(&mut self, player: &PlayerObs) {
        let mut count = [0; 2];
        for v in &self.vehicles {
            count[self.pool(&v.d)] += 1;
        }
        let mut extra = [0, 1].map(|k| count[k] as f64 > self.spawn.pools[k].target + 5.0);
        let mut i = 0;
        while i < self.vehicles.len() {
            let (p, d) = (self.vehicles[i].pos, &self.vehicles[i].d);
            let pool = self.pool(d);
            let lane = match d.edge {
                Edge::Lane(l) => l,
                Edge::Conn(c) => self.net.to(c),
            };
            let far = !self.within(player, p, self.net.class(lane), 30.0);
            // A car at a dead end, or queued on its last lane, has nowhere to go.
            let stuck = match d.edge {
                Edge::Lane(l) => {
                    let end = self.net.g.lanes[l as usize].outgoing.is_empty();
                    end && (self.net.len(d.edge) - d.s < 30.0 || self.vehicles[i].speed < 0.5)
                }
                Edge::Conn(_) => false,
            };
            // Where the freeway leaves the map a car drives out of it, watched
            // or not: the road is gone there too.
            let gone = match d.edge {
                Edge::Lane(l) => self.net.leaves(l) && d.s >= self.net.len(d.edge),
                Edge::Conn(_) => false,
            };
            let lost = pool == 1 && self.vehicles[i].kind.is_truck();
            let wreck = self.vehicles[i].wrecked();
            let unseen = !self.visible(p);
            if gone || (far || extra[pool] || stuck || lost || wreck) && unseen {
                extra[pool] = false;
                count[pool] -= 1;
                self.remove(i);
            } else {
                i += 1;
            }
        }
        for (pool, cars) in self.spawn.pools.iter_mut().zip(count) {
            pool.cars = cars;
        }
    }

    /// Which of the spawner's pools a car counts toward.
    fn pool(&self, d: &Driver) -> usize {
        let lane = match d.edge {
            Edge::Lane(l) => l,
            Edge::Conn(c) => self.net.to(c),
        };
        usize::from(self.net.class(lane) != RoadClass::Motorway)
    }

    /// Tries one random spot of a pool, weighted by how many cars each lane
    /// should hold.
    fn try_spawn(&mut self, player: &PlayerObs, pool: usize, fill: bool) {
        let lanes = &self.spawn.pools[pool].lanes;
        let Some(&(.., total)) = lanes.last() else {
            return;
        };
        let r = self.rng.f64() * total;
        let k = lanes.partition_point(|&(.., c)| c < r);
        let (lane, [from, to], _) = lanes[k.min(lanes.len() - 1)];
        let freeway = pool == 0;
        let (k, n) = self.net.across(lane);
        // By how many there are, since a truck finds room less often than a
        // car, and only half the time, so that one that does not lets cars by.
        let trucks = || self.vehicles.iter().filter(|v| v.kind.is_truck()).count() as f64;
        let few = || trucks() < TRUCKS * self.spawn.pools[0].cars as f64;
        let truck = freeway && k + 2 >= n && self.rng.bool() && few();
        let kind = match self.rng.u32(0..100) {
            0..60 if truck => Kind::BoxTruck,
            _ if truck => Kind::Semi,
            0..35 => Kind::Sedan,
            35..50 => Kind::Hatchback,
            50..80 => Kind::Suv,
            80..92 => Kind::Pickup,
            _ => Kind::Van,
        };
        let length = f64::from(kind.size().0);
        let lane_len = self.net.len(Edge::Lane(lane));
        // Clear of the junctions on a street, and never inside the stretch
        // where the lane merges with another.
        let (clear, before) = if freeway { (0.0, 0.0) } else { (15.0, 10.0) };
        let start = from.max(length + clear);
        let end = to.min(lane_len - self.net.back[lane as usize].max(before));
        if start > end {
            return;
        }
        let mut s = start + self.rng.f64() * (end - start);
        // On a motorway a driver starts in the lane for its speed.
        let me = if freeway {
            let rank = 1.0 - (k as f64 + self.rng.f64()) / n as f64;
            Personality::ranked(rank, &mut self.rng)
        } else {
            Personality::draw(&mut self.rng)
        };
        let me = if truck { me.in_truck() } else { me };
        // On a freeway, look further along the lane for a gap.
        while s <= end {
            if self.tracks.under(lane, s, length, S0) {
                return;
            }
            let p = self.net.at(Edge::Lane(lane), s).0;
            let hidden = self.racers.iter().all(|r| match fill {
                true => flat_dist(p, r.car.pos) > if freeway { 80.0 } else { 40.0 },
                false => !visible(&r.car, p, self.spawn.freeway),
            });
            // Where it would not be kept it would go again at once.
            if hidden && self.within(player, p, self.net.class(lane), 0.0) {
                if let Some(speed) = self.fits(lane, s, length, &me) {
                    self.add(lane, s, speed, kind, me);
                    self.spawn.pools[pool].cars += 1;
                    return;
                }
            }
            if !freeway {
                return;
            }
            s += FURTHER;
        }
    }

    /// The speed at which a car can appear at `s` on `lane` without it or
    /// another having to brake hard, if there is room.
    fn fits(&self, lane: LaneId, s: f64, length: f64, me: &Personality) -> Option<f64> {
        let freeway = self.net.class(lane) == RoadClass::Motorway;
        let lane_len = self.net.len(Edge::Lane(lane));
        let wanted = self.limit(Edge::Lane(lane), s) * me.speed;
        // The room to what is ahead and its speed: on a freeway nothing
        // stops at a lane's end, but cars may stand past it.
        let mut ahead = match freeway {
            true => (f64::INFINITY, wanted),
            false => (lane_len - s, 0.0),
        };
        let near = |v: &&Vehicle| v.d.edge == Edge::Lane(lane) || v.d.from_lane == Some(lane);
        for v in self.vehicles.iter().filter(near).filter(|v| v.d.s > s) {
            let room = v.d.s - f64::from(v.length) - s;
            if room < ahead.0 {
                ahead = (room, if freeway { v.speed } else { 0.0 });
            }
        }
        if freeway {
            let stopping = S0 + wanted * wanted / (2.0 * B_COMF);
            // Its rear may be a truck's length back from its front.
            let far = stopping + f64::from(Kind::Semi.size().0);
            self.past(lane, lane_len - s, far, &mut ahead);
        }
        let (room, lead) = ahead;
        let speed = wanted.min((lead * lead + 2.0 * B_COMF * (room - S0).max(0.0)).sqrt());
        // On a freeway a car may appear closer to others than drivers keep, or
        // there would be no room for the evening's, if nobody has to brake for
        // it harder than is comfortable. On a street all have their full room.
        let easy = |v: f64, me: &Personality, gap: f64, lead: f64| {
            idm::cruise(v, f64::INFINITY, me.time_gap, gap, lead) > -B_COMF
        };
        let clear = match freeway {
            true => easy(speed, me, room, lead),
            false => room >= S0 + 3.0 + lead * me.time_gap,
        };
        // The same for a car behind, here or on its way here, by any way no
        // shorter than the straight one.
        let safe = |v: &Vehicle, gap: f64| {
            if freeway {
                return easy(v.speed, &v.d.me, gap, speed);
            }
            let slowing = (v.speed.powi(2) - speed * speed).max(0.0) / 6.0;
            gap >= S0 + 2.0 + v.speed + slowing
        };
        let at = self.net.at(Edge::Lane(lane), s).0;
        let spared = |v: &Vehicle| {
            if near(&v) {
                return v.d.s > s || safe(v, s - length - v.d.s);
            }
            let gap = || self.until(v, lane).map(|d| s - length + d);
            safe(v, beeline(v, at) - length) || gap().is_none_or(|gap| safe(v, gap))
        };
        (clear && self.vehicles.iter().all(spared)).then_some(speed)
    }

    /// Finds the nearest car within `far` meters on the lanes after `lane`,
    /// which ends `to_go` meters ahead, or a lane that ends with no way on: the
    /// room before it and its speed.
    fn past(&self, lane: LaneId, to_go: f64, far: f64, best: &mut (f64, f64)) {
        if to_go > far.min(best.0) {
            return;
        }
        let open = |c: &&ConnId| !self.net.freeway.barred[**c as usize];
        let mut ways = self.net.g.lanes[lane as usize]
            .outgoing
            .iter()
            .filter(open)
            .peekable();
        if ways.peek().is_none() && !self.net.leaves(lane) {
            *best = (to_go, 0.0);
        }
        for &c in ways {
            let (next, len) = (self.net.to(c), self.net.len(Edge::Conn(c)));
            for v in &self.vehicles {
                let front = match v.d.edge {
                    Edge::Conn(on) if on == c => v.d.s,
                    Edge::Lane(on) if on == next || v.d.from_lane == Some(next) => len + v.d.s,
                    _ => continue,
                };
                let room = to_go + front - f64::from(v.length);
                if room < best.0 {
                    *best = (room, v.speed);
                }
            }
            let to_go = to_go + len + self.net.len(Edge::Lane(next));
            self.past(next, to_go, far, best);
        }
    }

    /// How far car `v` still has to go to the start of `lane`, if its route
    /// leads there.
    pub(crate) fn until(&self, v: &Vehicle, lane: LaneId) -> Option<f64> {
        let mut dist = self.net.len(v.d.edge) - v.d.s;
        for e in self.net.upcoming(&v.d) {
            if e == Edge::Lane(lane) {
                return Some(dist);
            }
            dist += self.net.len(e);
        }
        None
    }
}
