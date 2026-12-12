//! Where people appear and leave: walkers on their way out of a door or
//! in from out of sight.

use crate::sim::{frame, middle, yaw_of, Crowd, Person, DOOR};
use crate::Car;
use glam::DVec2;

impl Crowd {
    /// Brings people in until the ways near the car have as many as they
    /// should: all at once when there are few, as on arriving, and after
    /// that one a step, out of sight or at a door.
    pub(crate) fn arrive(&mut self, car: &Car) {
        let fill = self.people.len() * 3 < self.wanted;
        let mut tries = if fill { self.wanted } else { 1 };
        while tries > 0 && self.people.len() < self.wanted {
            tries -= 1;
            self.walk(car, fill);
        }
    }

    fn person(&mut self, pos: DVec2, yaw: f64) -> Person {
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
            route: Vec::new(),
            next: 0,
            from: pos,
            width: 2.0,
            keep: 0.0,
            pace,
            leader: None,
            slot: DVec2::ZERO,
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
        if pos.distance(c) < 4.0 {
            return;
        }
        let Some(route) = self.way_out(a, pos) else {
            return;
        };
        let mut lead = self.person(pos, 0.0);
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
            let mut friend = self.person(pos + frame(yaw, slot), yaw);
            (friend.leader, friend.slot, friend.pace, friend.vel) = (Some(id), slot, pace, vel);
            self.people.push(friend);
        }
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
        let l = pick(&mut self.rng, links.map(|l| (l, l.len * weight(l))))?;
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
            (d >= DOOR && d < self.cfg.radius).then_some(((n, link.width), link.busy + 0.15))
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
