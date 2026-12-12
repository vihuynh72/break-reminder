//! The people: how they walk their routes, and keep clear of each other.

use crate::net::Walkways;
use glam::DVec2;
use std::f64::consts::{PI, TAU};

/// Meters of a main mall to each person on it; quieter ways have fewer.
const SPACING: f64 = 9.0;
/// How far along the way ahead a walker aims, m.
const LOOK: f64 = 1.6;
/// How far people keep from strangers, m, and from friends.
const ROOM: f64 = 0.75;
const FRIENDS: f64 = 0.55;
/// Seconds to take up a new pace or direction.
const EASE: f64 = 0.35;
/// Nobody comes out of a door nearer the car than this, m.
pub(crate) const DOOR: f64 = 15.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Config {
    /// The most people at once.
    pub most: usize,
    /// People exist within this many meters of the car.
    pub radius: f64,
    pub seed: u64,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            most: 100,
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
    pub(crate) done: bool,
}

impl Person {
    pub(crate) fn lane(&self) -> f64 {
        self.keep * (self.width / 2.0 - 0.35).max(0.15)
    }
}

pub struct Crowd {
    pub(crate) net: Walkways,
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
}

impl Crowd {
    pub fn new(net: Walkways, cfg: Config) -> Self {
        Self {
            net,
            rng: fastrand::Rng::with_seed(cfg.seed),
            cfg,
            people: Vec::new(),
            next_id: 0,
            t: 0.0,
            steps: 0,
            wanted: 0,
            grid: Vec::new(),
        }
    }

    /// Everyone near the car, ordered by id.
    pub fn people(&self) -> &[Person] {
        &self.people
    }

    /// Takes a new cap and radius; people come and go to meet them.
    pub fn resize(&mut self, most: usize, radius: f64) {
        self.cfg.most = most;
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
        let plans: Vec<DVec2> = (0..self.people.len()).map(|i| self.decide(i)).collect();
        for (i, plan) in plans.into_iter().enumerate() {
            self.advance(i, plan, dt);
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
        let mut kept = keep.into_iter();
        self.people.retain(|_| kept.next().unwrap_or(false));
    }

    /// The point a walker aims for: `LOOK` meters on along the route, at
    /// their place across the way.
    pub(crate) fn aim(&self, p: &Person) -> DVec2 {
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

    /// The velocity person `i` wants: on along their route, or beside the
    /// friend they walk with, and out of others' way.
    fn decide(&self, i: usize) -> DVec2 {
        let p = &self.people[i];
        let want = match p.leader.and_then(|id| self.find(id)) {
            Some(k) => {
                let lead = &self.people[k];
                let at = lead.pos + frame(lead.yaw, p.slot);
                (lead.vel + (at - p.pos) * 1.5).clamp_length_max(p.pace * 1.4)
            }
            None => (self.aim(p) - p.pos).normalize_or_zero() * p.pace,
        };
        want + self.room(i)
    }

    /// A push away from anyone too near, and aside from anyone coming the
    /// other way.
    fn room(&self, i: usize) -> DVec2 {
        let p = &self.people[i];
        let ahead = p.vel.normalize_or_zero();
        let mut push = DVec2::ZERO;
        for j in self.near(p.pos) {
            let q = &self.people[j];
            let d = p.pos - q.pos;
            let dist = d.length();
            if j == i || dist < 1e-6 {
                continue;
            }
            let friends = p.leader == Some(q.id)
                || q.leader == Some(p.id)
                || (p.leader.is_some() && p.leader == q.leader);
            let room = if friends { FRIENDS } else { ROOM };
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

    /// Everyone in the squares around `p`.
    fn near(&self, p: DVec2) -> impl Iterator<Item = usize> + '_ {
        (-1..=1).flat_map(move |dx| {
            let (lo, hi) = (square(p, dx, -1), square(p, dx, 1));
            let from = self.grid.partition_point(|e| e.0 < lo);
            let to = self.grid.partition_point(|e| e.0 <= hi);
            self.grid[from..to].iter().map(|e| e.1 as usize)
        })
    }

    fn advance(&mut self, i: usize, want: DVec2, dt: f64) {
        let net = &self.net;
        let p = &mut self.people[i];
        p.vel += (want - p.vel) * (dt / EASE).min(1.0);
        p.pos += p.vel * dt;
        let speed = p.vel.length();
        if speed > 0.3 {
            let turn = (yaw_of(p.vel) - p.yaw + PI).rem_euclid(TAU) - PI;
            p.yaw += turn.clamp(-5.0 * dt, 5.0 * dt);
        }
        p.stride += (crate::stride(p.height, speed) - p.stride) * (dt / 0.6).min(1.0);
        p.phase += speed * dt / p.stride;
        if p.leader.is_some() {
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
