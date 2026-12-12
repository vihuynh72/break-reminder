//! The people: where they appear and leave, how they walk, stand and sit,
//! and how they keep clear of the car and of each other.

use crate::net::Walkways;
use crate::zone::Zone;
use glam::DVec2;
use std::f64::consts::{PI, TAU};

/// Meters of a main mall to each person on it; quieter ways have fewer.
const SPACING: f64 = 9.0;
/// How far along the way ahead a walker aims, m.
const LOOK: f64 = 1.6;
/// People look at the car within this of its box, m.
const NOTICE: f64 = 9.0;
/// How far people keep from strangers, m, and from friends.
const ROOM: f64 = 0.75;
const FRIENDS: f64 = 0.55;
/// Within this share of the radius people are in sight of the car: nobody
/// comes or goes there but at a door.
pub(crate) const SIGHT: f64 = 0.6;
/// How far along a crosswalk from each end its curbs are, m.
const CURB: f64 = 1.6;
/// Seconds each in a group speaks before another does.
const TURN: f64 = 4.0;
/// How far riders keep from anyone, m, and from the car's box.
const BERTH: f64 = 1.3;
const CAR_BERTH: f64 = 0.9;
/// Nearer than this a rider would touch someone, m.
const BODY: f64 = 0.5;
/// Seconds to take up a new pace or direction.
const EASE: f64 = 0.35;
/// Nobody comes out of a door nearer the car than this, m.
pub(crate) const DOOR: f64 = 15.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Config {
    /// The most people at once.
    pub most: usize,
    /// The most of them riding bikes, boards and scooters.
    pub riders: usize,
    /// People exist within this many meters of the car.
    pub radius: f64,
    pub seed: u64,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            most: 100,
            riders: 5,
            radius: 160.0,
            seed: 1,
        }
    }
}

/// The player's car, as people see it.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Car {
    /// The middle of its box.
    pub pos: DVec2,
    pub yaw: f64,
    /// Along its nose, m/s; negative backing.
    pub speed: f64,
    /// Half its width and half its length, m.
    pub half: DVec2,
}

/// A place to sit: a bench, a table's chair, or a spot on a lawn.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Seat {
    pub at: DVec2,
    /// The way a person sitting there faces.
    pub yaw: f64,
    /// Over the ground, m; 0 on the grass.
    pub height: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Doing {
    /// Walking, or stepping aside or waiting for the car to pass.
    Walk,
    /// Standing with friends, talking.
    Stand,
    /// Seated this high over the ground, m.
    Sit(f64),
}

/// What someone rides.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ride {
    Bike,
    /// A skateboard.
    Board,
    /// A kick scooter.
    Scooter,
}

impl Ride {
    /// Meters ridden in a cycle: a turn of a bike's cranks, or a push and
    /// glide.
    pub fn cycle(self) -> f64 {
        match self {
            Ride::Bike => 4.2,
            Ride::Board => 5.0,
            Ride::Scooter => 4.0,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Person {
    pub id: u32,
    pub pos: DVec2,
    /// m/s.
    pub vel: DVec2,
    pub yaw: f64,
    pub height: f64,
    /// Walk cycles of two steps each, moved on by the distance walked over
    /// `stride`, so the feet keep pace with the ground.
    pub phase: f64,
    /// Meters walked in a cycle now.
    pub stride: f64,
    pub doing: Doing,
    /// What the person turns their head to, if anything.
    pub look: Option<DVec2>,
    /// What they ride, if anything; then `phase` counts its cycles.
    pub ride: Option<Ride>,
    /// The nodes to walk through, the one walked to now, and where the walk
    /// to it began.
    pub(crate) route: Vec<u32>,
    pub(crate) next: usize,
    pub(crate) from: DVec2,
    /// How wide the way walked now is, m, and how far across it the person
    /// keeps: -1 its left edge, 1 its right, as they walk.
    pub(crate) width: f64,
    pub(crate) keep: f64,
    /// The pace they walk at, m/s.
    pub(crate) pace: f64,
    /// The friend they walk with, and their place beside them: right and
    /// ahead, m.
    pub(crate) leader: Option<u32>,
    pub(crate) slot: DVec2,
    /// Where they stand or sit, the way they face there, and until when, s.
    pub(crate) home: DVec2,
    pub(crate) face: f64,
    pub(crate) until: f64,
    pub(crate) seat: Option<usize>,
    /// The way they step when it is a toss-up: 1 right, -1 left.
    pub(crate) side: f64,
    /// Walking off along a street's walk: from where, and which way.
    pub(crate) away: Option<(DVec2, DVec2)>,
    pub(crate) done: bool,
}

impl Person {
    pub(crate) fn lane(&self) -> f64 {
        self.keep * (self.width / 2.0 - 0.35).max(0.15)
    }
}

pub struct Crowd {
    pub(crate) net: Walkways,
    pub(crate) seats: Vec<Seat>,
    pub(crate) taken: Vec<bool>,
    pub(crate) cfg: Config,
    pub(crate) rng: fastrand::Rng,
    pub(crate) people: Vec<Person>,
    pub(crate) next_id: u32,
    pub(crate) t: f64,
    pub(crate) steps: u64,
    /// How many people the ways near the car should have.
    pub(crate) wanted: usize,
    /// Each person by the 3 m square they stand in, sorted.
    pub(crate) grid: Vec<(i64, u32)>,
    /// Which crosswalks are open to step onto, by number.
    pub(crate) open: Vec<bool>,
}

/// What a person means to do this step.
#[derive(Clone, Copy)]
pub(crate) struct Plan {
    vel: DVec2,
    face: Option<f64>,
    look: Option<DVec2>,
}

impl Crowd {
    pub fn new(net: Walkways, seats: Vec<Seat>, cfg: Config) -> Self {
        Self {
            net,
            taken: vec![false; seats.len()],
            seats,
            rng: fastrand::Rng::with_seed(cfg.seed),
            cfg,
            people: Vec::new(),
            next_id: 0,
            t: 0.0,
            steps: 0,
            wanted: 0,
            grid: Vec::new(),
            open: Vec::new(),
        }
    }

    /// Opens crosswalk `crossing` to people about to step onto it, or
    /// closes it; those already on it go on across.
    pub fn open(&mut self, crossing: u32, open: bool) {
        let k = crossing as usize;
        if self.open.len() <= k {
            self.open.resize(k + 1, false);
        }
        self.open[k] = open;
    }

    /// The crosswalks someone is out on now, past the curb, or about to
    /// step onto while they are open.
    pub fn crossings_in_use(&self) -> Vec<u32> {
        let net = &self.net;
        let out = net.links.iter().filter_map(|l| {
            let id = l.crossing?;
            let (a, b) = (net.nodes[l.a as usize], net.nodes[l.b as usize]);
            let on = |p: DVec2| {
                let along = (p - a).dot((b - a) / l.len);
                along > CURB && along < l.len - CURB && apart(p, a, b) < 1.6
            };
            self.people.iter().any(|p| on(p.pos)).then_some(id)
        });
        let open = |id: u32| self.open.get(id as usize).copied().unwrap_or(false);
        let going = self
            .people
            .iter()
            .filter_map(|p| match self.crossing_ahead(p) {
                Some((id, _, true)) if open(id) => Some(id),
                _ => None,
            });
        let mut used: Vec<u32> = out.chain(going).collect();
        used.sort_unstable();
        used.dedup();
        used
    }

    /// The crosswalk a walker is about to step onto, where it starts, and
    /// whether they are already on its leg of their route; none once they
    /// are out on it.
    fn crossing_ahead(&self, p: &Person) -> Option<(u32, DVec2, bool)> {
        let node = |k: usize| p.route.get(k).copied();
        let here = p.next.checked_sub(1).and_then(node);
        let legs = [(here, node(p.next)), (node(p.next), node(p.next + 1))];
        legs.into_iter().find_map(|(a, b)| {
            let (a, b) = (a?, b?);
            let id = self.net.link(a, b)?.crossing?;
            let start = self.net.nodes[a as usize];
            let across = (self.net.nodes[b as usize] - start).normalize_or_zero();
            let on = here == Some(a);
            let out = on && (p.pos - start).dot(across) > CURB;
            (!out).then_some((id, start, on))
        })
    }

    /// Everyone near the car, ordered by id.
    pub fn people(&self) -> &[Person] {
        &self.people
    }

    /// Takes new caps and a radius; people come and go to meet them.
    pub fn resize(&mut self, most: usize, riders: usize, radius: f64) {
        self.cfg.most = most;
        self.cfg.riders = riders;
        self.cfg.radius = radius;
        self.steps = 0;
    }

    /// Moves everyone `dt` seconds on around the car.
    pub fn step(&mut self, dt: f64, car: &Car) {
        if self.steps.is_multiple_of(15) {
            self.wanted = self.wanted_near(car.pos);
        }
        self.steps += 1;
        self.t += dt;
        self.leave(car.pos);
        self.arrive(car);
        self.file();
        let plans: Vec<Plan> = (0..self.people.len())
            .map(|i| self.decide(i, car))
            .collect();
        let was: Vec<(DVec2, f64)> = self.people.iter().map(|p| (p.pos, p.phase)).collect();
        for (i, plan) in plans.into_iter().enumerate() {
            self.advance(i, plan, dt);
        }
        self.hold_riders(&was, car);
        let due: Vec<usize> = (0..self.people.len())
            .filter(|&i| {
                let p = &self.people[i];
                p.leader.is_none() && p.doing != Doing::Walk && self.t > p.until
            })
            .collect();
        for i in due {
            self.depart(i);
        }
        self.see_off(car.pos);
    }

    /// Someone at a street in sight of the car goes on along its walk until
    /// out of sight, rather than vanishing there; at a door they go in.
    fn see_off(&mut self, car: DVec2) {
        let sight = SIGHT * self.cfg.radius;
        for p in self.people.iter_mut().filter(|p| p.leader.is_none()) {
            if let Some((from, along)) = p.away {
                p.done = p.pos.distance(car) > sight || (p.pos - from).dot(along) > 2.0 * sight;
                continue;
            }
            let (Some(&end), Some(&before)) = (p.route.last(), p.route.iter().rev().nth(1)) else {
                continue;
            };
            let at = self.net.nodes[end as usize];
            let Some(along) = self.net.streets[end as usize] else {
                continue;
            };
            if p.done && at.distance(car) < sight {
                let out = (at - self.net.nodes[before as usize]).normalize_or_zero();
                let along = if (at - car).dot(along) < 0.0 {
                    -along
                } else {
                    along
                };
                (p.away, p.done) = (Some((at + out * 2.5, along)), false);
            }
        }
    }

    /// Takes back the step of any rider it brought within `BODY` of someone
    /// or of the car, and stops them: they wait rather than ride into anyone.
    fn hold_riders(&mut self, was: &[(DVec2, f64)], car: &Car) {
        let zone = Zone::of(car);
        let held: Vec<usize> = (0..self.people.len())
            .filter(|&i| {
                let p = &self.people[i];
                let crowded = || {
                    self.near(p.pos, 1)
                        .any(|j| j != i && self.people[j].pos.distance(p.pos) < BODY)
                };
                p.ride.is_some() && (zone.gap(p.pos) < BODY || crowded())
            })
            .collect();
        for i in held {
            let p = &mut self.people[i];
            (p.pos, p.phase) = was[i];
            p.vel = DVec2::ZERO;
        }
    }

    fn find(&self, id: u32) -> Option<usize> {
        self.people.binary_search_by_key(&id, |p| p.id).ok()
    }

    fn wanted_near(&self, c: DVec2) -> usize {
        let busy: f64 = self
            .net
            .links
            .iter()
            .filter(|l| middle(&self.net, l).distance(c) < self.cfg.radius)
            .map(|l| l.len * l.busy)
            .sum();
        ((busy / SPACING) as usize).min(self.cfg.most)
    }

    /// Sends off those who reached a way out or are far from the car; a
    /// group goes as one.
    fn leave(&mut self, car: DVec2) {
        let far = self.cfg.radius + 20.0;
        let mut keep: Vec<bool> = self
            .people
            .iter()
            .map(|p| !p.done && p.pos.distance(car) < far)
            .collect();
        for i in 0..self.people.len() {
            if let Some(id) = self.people[i].leader {
                keep[i] &= self.find(id).is_some_and(|k| keep[k]);
            }
        }
        for (p, _) in self.people.iter().zip(&keep).filter(|(_, &k)| !k) {
            if let Some(s) = p.seat {
                self.taken[s] = false;
            }
        }
        let mut kept = keep.into_iter();
        self.people.retain(|_| kept.next().unwrap_or(false));
    }

    /// The point a walker aims for: `LOOK` meters on along the route, at
    /// their place across the way.
    pub(crate) fn aim(&self, p: &Person) -> DVec2 {
        if let Some((from, along)) = p.away {
            return from + along * ((p.pos - from).dot(along).max(0.0) + LOOK);
        }
        let Some(&n) = p.route.get(p.next) else {
            return p.pos;
        };
        let end = self.net.nodes[n as usize];
        let leg = end - p.from;
        let len = leg.length();
        let along = if len > 1e-6 {
            leg / len
        } else {
            (end - p.pos).normalize_or_zero()
        };
        let ahead = (p.pos - p.from).dot(along) + LOOK;
        let (q, along) = match p.route.get(p.next + 1) {
            Some(&m) if ahead > len => {
                let after = self.net.nodes[m as usize];
                let on = (after - end).normalize_or_zero();
                (end + on * (ahead - len).min(end.distance(after)), on)
            }
            _ => (p.from + along * ahead.min(len), along),
        };
        q + along.perp() * p.lane()
    }

    fn decide(&self, i: usize, car: &Car) -> Plan {
        let p = &self.people[i];
        let zone = Zone::of(car);
        let near = (zone.gap(p.pos) < NOTICE).then_some(car.pos);
        let look = near.or_else(|| self.speaker(i));
        let mut face = None;
        let mut want = match p.doing {
            Doing::Sit(_) => {
                return Plan {
                    vel: DVec2::ZERO,
                    face,
                    look,
                }
            }
            Doing::Stand => {
                face = Some(p.face);
                if zone.gap(p.home) < 1.0 {
                    // The car stands where they stood: they stay beside it.
                    DVec2::ZERO
                } else {
                    ((p.home - p.pos) * 1.5).clamp_length_max(1.0)
                }
            }
            Doing::Walk => match p.leader.and_then(|id| self.find(id)) {
                Some(k) => {
                    let lead = &self.people[k];
                    let at = lead.pos + frame(lead.yaw, p.slot);
                    (lead.vel + (at - p.pos) * 1.5).clamp_length_max(p.pace * 1.4)
                }
                None => (self.aim(p) - p.pos).normalize_or_zero() * p.pace,
            },
        };
        if p.ride.is_some() {
            want = self.ride_by(i, want);
        }
        // At a closed crosswalk, wait at the curb.
        if let Some((id, start, on)) = self.crossing_ahead(p) {
            let open = self.open.get(id as usize).copied().unwrap_or(false);
            if !open && (on || p.pos.distance(start) < 1.5) {
                want = DVec2::ZERO;
            }
        }
        // A rider looks further ahead for the car, and keeps further off.
        let (probe, berth) = match p.ride {
            Some(_) => (LOOK + 1.2 * p.vel.length(), CAR_BERTH),
            None => (LOOK, 0.35),
        };
        if let Some(side) = zone.in_way(p.pos) {
            // In the car's way: step aside.
            let away = if side.abs() > 0.15 {
                side.signum()
            } else {
                p.side
            };
            want = zone.right * away * 1.5;
        } else if zone
            .in_way(p.pos + want.normalize_or_zero() * probe)
            .is_some()
        {
            // About to be: wait for it to pass.
            want = DVec2::ZERO;
        }
        want = zone.round(p.pos, want, p.side, berth);
        Plan {
            vel: want + self.room(i),
            face,
            look,
        }
    }

    /// Where someone standing with friends looks: at whoever is speaking,
    /// or, speaking, at one of the others.
    fn speaker(&self, i: usize) -> Option<DVec2> {
        let p = &self.people[i];
        if p.doing != Doing::Stand {
            return None;
        }
        let group = p.leader.unwrap_or(p.id);
        let first = self.find(group)?;
        let n = self.people[first..]
            .iter()
            .take_while(|q| q.id == group || q.leader == Some(group))
            .count();
        let turn = (self.t / TURN) as usize + group as usize;
        let mut k = first + turn % n;
        if k == i {
            k = first + (turn + 1) % n;
        }
        (k != i).then(|| self.people[k].pos)
    }

    /// A rider's `want` with a way round anyone in their path: aside, to
    /// pass with room, and no faster than lets them keep it.
    fn ride_by(&self, i: usize, want: DVec2) -> DVec2 {
        let p = &self.people[i];
        let ahead = want.normalize_or_zero();
        let reach = 2.0 + 1.5 * p.vel.length().max(1.0);
        let (mut pace, mut aside) = (want.length(), DVec2::ZERO);
        for j in self.near(p.pos, 2) {
            let q = &self.people[j];
            let to = q.pos - p.pos;
            let (front, across) = (to.dot(ahead), to.dot(ahead.perp()));
            if j == i || front <= 0.0 || front > reach || across.abs() > BERTH {
                continue;
            }
            let way = if across.abs() > 0.1 {
                -across.signum()
            } else {
                p.side
            };
            aside += ahead.perp() * way * (BERTH - across.abs()) * 1.5;
            pace = pace.min(q.vel.dot(ahead).max(0.0) + 0.6 * (front - BERTH).max(0.0));
        }
        ahead * pace + aside
    }

    /// A push away from anyone too near, and aside from anyone coming the
    /// other way.
    fn room(&self, i: usize) -> DVec2 {
        let p = &self.people[i];
        let ahead = p.vel.normalize_or_zero();
        let mut push = DVec2::ZERO;
        for j in self.near(p.pos, 1) {
            let q = &self.people[j];
            let d = p.pos - q.pos;
            let dist = d.length();
            if j == i || dist < 1e-6 {
                continue;
            }
            let friends = p.leader == Some(q.id)
                || q.leader == Some(p.id)
                || (p.leader.is_some() && p.leader == q.leader);
            let room = match (friends, p.ride.is_some() || q.ride.is_some()) {
                (true, _) => FRIENDS,
                (false, true) => BERTH,
                (false, false) => ROOM,
            };
            if dist < room {
                push += d / dist * (room - dist) * 3.0;
            }
            let (front, across) = (-d.dot(ahead), -d.dot(ahead.perp()));
            let oncoming = q.vel.dot(ahead) < 0.2;
            if !friends && oncoming && front > 0.0 && front < 3.0 && across.abs() < 0.8 {
                push -= ahead.perp() * across.signum() * 0.5;
            }
        }
        push
    }

    /// Files everyone by the 3 m square they are in.
    fn file(&mut self) {
        self.grid.clear();
        let grid = self.people.iter().enumerate();
        self.grid
            .extend(grid.map(|(i, p)| (square(p.pos, 0, 0), i as u32)));
        self.grid.sort_unstable();
    }

    /// Everyone in the squares within `n` of `p`'s.
    fn near(&self, p: DVec2, n: i64) -> impl Iterator<Item = usize> + '_ {
        (-n..=n).flat_map(move |dx| {
            let (lo, hi) = (square(p, dx, -n), square(p, dx, n));
            let from = self.grid.partition_point(|e| e.0 < lo);
            let to = self.grid.partition_point(|e| e.0 <= hi);
            self.grid[from..to].iter().map(|e| e.1 as usize)
        })
    }

    fn advance(&mut self, i: usize, plan: Plan, dt: f64) {
        let net = &self.net;
        let p = &mut self.people[i];
        p.look = plan.look;
        if let Doing::Sit(_) = p.doing {
            return;
        }
        p.vel += (plan.vel - p.vel) * (dt / EASE).min(1.0);
        p.pos += p.vel * dt;
        let speed = p.vel.length();
        let (want, rate) = if speed > 0.3 {
            (yaw_of(p.vel), 5.0)
        } else {
            (plan.face.unwrap_or(p.yaw), 2.0)
        };
        let turn = (want - p.yaw + PI).rem_euclid(TAU) - PI;
        p.yaw += turn.clamp(-rate * dt, rate * dt);
        let cycle = p
            .ride
            .map_or_else(|| crate::stride(p.height, speed), Ride::cycle);
        p.stride += (cycle - p.stride) * (dt / 0.6).min(1.0);
        p.phase += speed * dt / p.stride;
        if p.leader.is_some() || p.doing != Doing::Walk {
            return;
        }
        while let Some(&n) = p.route.get(p.next) {
            let end = net.nodes[n as usize];
            let leg = end - p.from;
            let len = leg.length();
            let s = if len > 1e-6 {
                (p.pos - p.from).dot(leg / len)
            } else {
                len
            };
            if s < len - 0.4 && p.pos.distance(end) > 0.6 + p.lane().abs() {
                break;
            }
            p.from = end;
            p.next += 1;
            if let Some(&m) = p.route.get(p.next) {
                p.width = net.link(n, m).map_or(2.0, |l| l.width);
            }
        }
        p.done = p.next >= p.route.len();
    }
}

/// How far `p` is from the piece from `a` to `b`.
fn apart(p: DVec2, a: DVec2, b: DVec2) -> f64 {
    let d = b - a;
    p.distance(a + d * ((p - a).dot(d) / d.length_squared().max(1e-9)).clamp(0.0, 1.0))
}

pub(crate) fn middle(net: &Walkways, l: &crate::net::Link) -> DVec2 {
    net.nodes[l.a as usize].lerp(net.nodes[l.b as usize], 0.5)
}

/// The yaw of a direction: 0 north (-z), positive turning left.
pub(crate) fn yaw_of(d: DVec2) -> f64 {
    (-d.x).atan2(-d.y)
}

/// `slot`, right and ahead of someone facing `yaw`, as a world offset.
pub(crate) fn frame(yaw: f64, slot: DVec2) -> DVec2 {
    let ahead = DVec2::new(-yaw.sin(), -yaw.cos());
    ahead.perp() * slot.x + ahead * slot.y
}

/// The key of the 3 m square `dx`, `dz` squares from `p`'s; the squares of
/// a column sort together.
fn square(p: DVec2, dx: i64, dz: i64) -> i64 {
    let at = |v: f64| (v / 3.0).floor() as i64;
    ((at(p.x) + dx) << 32) | (at(p.y) + dz + (1 << 31))
}

#[cfg(test)]
mod tests;
