//! Where people appear and leave: walkers on their way out of a door or
//! in from out of sight, friends standing talking, and people on seats.

use crate::sim::{frame, middle, yaw_of, Crowd, Doing, Person, DOOR, SIGHT};
use crate::zone::Zone;
use crate::{Car, Ride};
use glam::DVec2;
use std::f64::consts::TAU;

impl Crowd {
    /// Brings people in until the ways near the car have as many as they
    /// should: all at once when there are few, as on arriving, and after
    /// that one a step, out of sight or at a door.
    pub(crate) fn arrive(&mut self, car: &Car) {
        let fill = self.people.len() * 3 < self.wanted;
        let mut tries = if fill { self.wanted } else { 1 };
        while tries > 0 && self.people.len() < self.wanted {
            tries -= 1;
            // Out of sight, but for the first.
            let near = if fill { 4.0 } else { 0.75 * self.cfg.radius };
            let roll = self.rng.f64();
            let riders = self.people.iter().filter(|p| p.ride.is_some()).count();
            if roll < 0.12 {
                self.sit(car, near);
            } else if roll < 0.2 {
                self.stand(car, near);
            } else if roll > 0.94 && riders < self.cfg.riders {
                self.ride(car, fill);
            } else {
                self.walk(car, fill);
            }
        }
    }

    fn person(&mut self, pos: DVec2, yaw: f64, doing: Doing) -> Person {
        let id = self.next_id;
        self.next_id += 1;
        let r = &mut self.rng;
        let spread = |r: &mut fastrand::Rng| r.f64() + r.f64() + r.f64() - 1.5;
        let height = (1.7 + 0.18 * spread(r)).clamp(1.52, 1.95);
        let pace = (1.35 + 0.3 * spread(r)).clamp(0.95, 1.85);
        Person {
            id,
            pos,
            vel: DVec2::ZERO,
            yaw,
            height,
            phase: r.f64(),
            stride: crate::stride(height, pace),
            doing,
            look: None,
            ride: None,
            route: Vec::new(),
            next: 0,
            from: pos,
            width: 2.0,
            keep: 0.0,
            pace,
            leader: None,
            slot: DVec2::ZERO,
            home: pos,
            face: yaw,
            until: f64::INFINITY,
            seat: None,
            side: if r.bool() { 1.0 } else { -1.0 },
            away: None,
            done: false,
        }
    }

    /// A walker, alone or with friends, starting on their way out.
    fn walk(&mut self, car: &Car, fill: bool) {
        let c = car.pos;
        let r = self.cfg.radius;
        let start = if fill || self.rng.bool() {
            let lo = if fill { 0.0 } else { 0.75 * r };
            self.on_way(c, lo, r, |l| l.busy)
        } else {
            self.at_door(c)
        };
        let Some((pos, a, width)) = start else {
            return;
        };
        if Zone::of(car).gap(pos) < 3.0 || self.crowded(pos, 1.0) {
            return;
        }
        let Some(route) = self.way_out(a, pos) else {
            return;
        };
        let mut lead = self.person(pos, 0.0, Doing::Walk);
        lead.width = width;
        // Most keep to the right.
        let side = if self.rng.f64() < 0.7 { 1.0 } else { -1.0 };
        lead.keep = side * self.rng.f64();
        let size = match self.rng.f64() {
            x if x < 0.62 => 1,
            x if x < 0.9 => 2,
            _ => 3,
        };
        if size > 1 {
            lead.pace *= 0.9;
        }
        lead.route = route;
        let aim = self.aim(&lead);
        let dir = (aim - pos).normalize_or_zero();
        (lead.yaw, lead.vel) = (yaw_of(dir), dir * if fill { lead.pace } else { 0.0 });
        let (id, yaw, pace, vel) = (lead.id, lead.yaw, lead.pace, lead.vel);
        self.people.push(lead);
        for k in 1..size {
            let slot = if width >= 3.5 {
                DVec2::new(if k == 1 { -0.7 } else { 0.7 }, 0.3 * self.rng.f64() - 0.15)
            } else {
                DVec2::new(0.1, -(k as f64))
            };
            let mut friend = self.person(pos + frame(yaw, slot), yaw, Doing::Walk);
            (friend.leader, friend.slot, friend.pace, friend.vel) = (Some(id), slot, pace, vel);
            self.people.push(friend);
        }
    }

    /// Whether anyone is within `room` of `pos`.
    fn crowded(&self, pos: DVec2, room: f64) -> bool {
        self.people.iter().any(|q| q.pos.distance(pos) < room)
    }

    /// Someone riding a bike, a board or a scooter, alone along a wide way.
    fn ride(&mut self, car: &Car, fill: bool) {
        let r = self.cfg.radius;
        let lo = if fill { 0.0 } else { 0.75 * r };
        let wide = |l: &crate::net::Link| if l.width >= 4.5 { l.busy } else { 0.0 };
        let Some((pos, a, width)) = self.on_way(car.pos, lo, r, wide) else {
            return;
        };
        if Zone::of(car).gap(pos) < 6.0 || self.crowded(pos, 2.0) {
            return;
        }
        let Some(route) = self.way_out(a, pos) else {
            return;
        };
        let ride = [Ride::Bike, Ride::Board, Ride::Scooter][self.rng.usize(0..3)];
        let mut p = self.person(pos, 0.0, Doing::Walk);
        let fast = self.rng.f64();
        (p.ride, p.route, p.width) = (Some(ride), route, width);
        p.pace = match ride {
            Ride::Bike => 3.2 + 1.2 * fast,
            Ride::Board => 3.0 + fast,
            Ride::Scooter => 3.5 + 1.3 * fast,
        };
        p.stride = ride.cycle();
        // Riders keep to the right, nearer the middle than walkers.
        p.keep = 0.2 + 0.3 * fast;
        let dir = (self.aim(&p) - pos).normalize_or_zero();
        (p.yaw, p.vel) = (yaw_of(dir), dir * if fill { p.pace } else { 0.0 });
        self.people.push(p);
    }

    /// A few friends standing talking at the edge of a wide way.
    fn stand(&mut self, car: &Car, near: f64) {
        let wide = |l: &crate::net::Link| if l.width >= 4.5 { l.busy } else { 0.0 };
        let Some((at, a, width)) = self.on_way(car.pos, near, self.cfg.radius, wide) else {
            return;
        };
        let b = self.net.nodes[a as usize];
        let along = (at - b).normalize_or_zero();
        let side = if self.rng.bool() { 1.0 } else { -1.0 };
        let middle = at + along.perp() * side * (width / 2.0 - 0.6);
        if Zone::of(car).gap(middle) < 3.0 {
            return;
        }
        // A loose ring, each turned roughly to its middle, as people stand
        // to talk.
        let n = 2 + self.rng.usize(0..3);
        let (turn, round) = (self.rng.f64() * TAU, 0.35 + 0.12 * n as f64);
        let until = self.t + 30.0 + 90.0 * self.rng.f64();
        let mut lead = None;
        for k in 0..n {
            let r = &mut self.rng;
            let angle = turn + TAU * k as f64 / n as f64 + 0.5 * (r.f64() - 0.5);
            let out = DVec2::new(angle.cos(), angle.sin());
            let at = middle + out * round * (0.9 + 0.2 * r.f64());
            let face = yaw_of(-out) + 0.4 * (r.f64() - 0.5);
            let mut p = self.person(at, face, Doing::Stand);
            (p.leader, p.until) = (lead, until);
            lead = lead.or(Some(p.id));
            self.people.push(p);
        }
    }

    /// Someone on a seat, and perhaps a friend on the next.
    fn sit(&mut self, car: &Car, near: f64) {
        let c = car.pos;
        let free: Vec<usize> = (0..self.seats.len())
            .filter(|&s| {
                let d = self.seats[s].at.distance(c);
                !self.taken[s] && d >= near && d < self.cfg.radius
            })
            .collect();
        if free.is_empty() {
            return;
        }
        let s = free[self.rng.usize(..free.len())];
        let until = self.t + 60.0 + 240.0 * self.rng.f64();
        let mut lead = None;
        for s in [Some(s), self.beside(s)].into_iter().flatten() {
            if lead.is_some() && self.rng.f64() > 0.6 {
                break;
            }
            let seat = self.seats[s];
            let mut p = self.person(seat.at, seat.yaw, Doing::Sit(seat.height));
            (p.leader, p.until, p.seat) = (lead, until, Some(s));
            self.taken[s] = true;
            lead = lead.or(Some(p.id));
            self.people.push(p);
        }
    }

    /// A free seat within reach of seat `s`.
    fn beside(&self, s: usize) -> Option<usize> {
        let at = self.seats[s].at;
        (0..self.seats.len())
            .find(|&k| k != s && !self.taken[k] && self.seats[k].at.distance(at) < 1.6)
    }

    /// A point on a way between `lo` and `hi` meters from `c`, more likely
    /// on ways that weigh more, with the node it lies nearer and how wide
    /// the way is.
    fn on_way(
        &mut self,
        c: DVec2,
        lo: f64,
        hi: f64,
        weight: impl Fn(&crate::net::Link) -> f64,
    ) -> Option<(DVec2, u32, f64)> {
        let net = &self.net;
        let links = net.links.iter().filter(|l| {
            let d = middle(net, l).distance(c);
            d >= lo && d < hi
        });
        // Nobody appears out in a street, on a crosswalk.
        let on_foot = links.filter(|l| l.crossing.is_none());
        let l = pick(&mut self.rng, on_foot.map(|l| (l, l.len * weight(l))))?;
        let (a, b) = (net.nodes[l.a as usize], net.nodes[l.b as usize]);
        // A long way may reach out of the ring its middle is in.
        (0..4).find_map(|_| {
            let t = self.rng.f64();
            let d = a.lerp(b, t).distance(c);
            (d >= lo && d < hi).then(|| (a.lerp(b, t), if t < 0.5 { l.a } else { l.b }, l.width))
        })
    }

    /// A door or gate within the radius but not too near the car.
    fn at_door(&mut self, c: DVec2) -> Option<(DVec2, u32, f64)> {
        let ends = self.net.ends.iter().filter_map(|&n| {
            let d = self.net.nodes[n as usize].distance(c);
            let (l, _) = self.net.next[n as usize][0];
            let link = &self.net.links[l as usize];
            // Out of a door in sight of the car, but in from a street only
            // out of it.
            let street = self.net.streets[n as usize].is_some();
            let seen = d < DOOR || (street && d < SIGHT * self.cfg.radius);
            (!seen && d < self.cfg.radius).then_some(((n, link.width), link.busy + 0.15))
        });
        let (n, width) = pick(&mut self.rng, ends)?;
        Some((self.net.nodes[n as usize], n, width))
    }

    /// A route from node `a` near `pos` to a way out at least 30 m off.
    fn way_out(&mut self, a: u32, pos: DVec2) -> Option<Vec<u32>> {
        for _ in 0..4 {
            let ends = self.net.ends.iter().map(|&n| {
                let (l, _) = self.net.next[n as usize][0];
                (n, self.net.links[l as usize].busy + 0.15)
            });
            let to = pick(&mut self.rng, ends)?;
            if self.net.nodes[to as usize].distance(pos) < 30.0 {
                continue;
            }
            if let Some(route) = self.net.route(a, to) {
                return Some(route);
            }
        }
        None
    }

    /// Ends a stand or a sit: the group walks off together.
    pub(crate) fn depart(&mut self, i: usize) {
        let pos = self.people[i].pos;
        let route = self.net.nearest(pos).and_then(|a| self.way_out(a, pos));
        let t = self.t;
        let p = &mut self.people[i];
        let Some(route) = route else {
            p.until = t + 30.0;
            return;
        };
        let id = p.id;
        (p.route, p.next, p.from, p.doing) = (route, 0, pos, Doing::Walk);
        p.keep = 0.5 * p.side;
        for p in self.people.iter_mut() {
            if p.id == id || p.leader == Some(id) {
                if let Some(s) = p.seat.take() {
                    self.taken[s] = false;
                }
                p.doing = Doing::Walk;
                p.slot = DVec2::new(if p.side > 0.0 { 0.7 } else { -0.7 }, 0.0);
            }
        }
    }
}

/// One of `items`, more likely the heavier.
fn pick<T>(rng: &mut fastrand::Rng, items: impl Iterator<Item = (T, f64)>) -> Option<T> {
    let items: Vec<(T, f64)> = items.filter(|i| i.1 > 0.0).collect();
    let total: f64 = items.iter().map(|i| i.1).sum();
    let mut roll = rng.f64() * total;
    let last = items.len().checked_sub(1)?;
    for (k, (item, w)) in items.into_iter().enumerate() {
        if roll < w || k == last {
            return Some(item);
        }
        roll -= w;
    }
    None
}
