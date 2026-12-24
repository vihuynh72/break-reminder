//! Who goes first: arrival order among cars at stop signs, and gaps in
//! traffic that has priority.

use crate::net::{flat, LEVEL};
use crate::signals::{room_for, seg_dist};
use crate::sim::TrafficSim;
use crate::soon::Soon;
use crate::vehicle::{Cause, Edge, Vehicle};
use crate::{PlayerObs, Racer};
use glam::{DVec2, DVec3};
use pitstop_map::graph::{ConnId, Control, LaneId, Light};

/// Cars further than this from their line are not about to cross it.
const NEAR: f64 = 80.0;
/// A driver about to cross the player's way looks this far ahead, s, and
/// waits while the player's car will pass this close to its path, m, past
/// the car's half length.
const LOOK_AHEAD: f64 = 8.0;
const REACH: f64 = 2.0;
/// Drivers keep off a crossing that somebody much too fast comes through until
/// there is time to get across, at this acceleration, m/s², and so much to
/// spare, s.
const PICK_UP: f64 = 1.5;
const SPARE: f64 = 1.0;

impl TrafficSim {
    /// Whether other drivers' right of way lets car `i` take connection `c`
    /// now. From a stop sign, a car takes turns with the others that stopped
    /// and needs a gap in all crossing traffic that does not stop.
    pub(crate) fn may_go(&self, i: usize, c: ConnId, t: f64) -> bool {
        let g = &self.net.g;
        let conn = &g.connections[c as usize];
        let control = g.nodes[conn.node as usize].control;
        // The longer a driver waits, the shorter the gap it will take.
        let d = &self.vehicles[i].d;
        let waited = d
            .stopped_at
            .filter(|&(k, _)| k == c)
            .map_or(0.0, |(_, since)| t - since);
        let accept = (d.me.gap_accept - waited / 15.0).max(2.0);
        // Traffic that must stop itself waits its turn instead.
        let gap = |&p: &ConnId| {
            g.connections[p as usize].stop || self.gap_in(p, c, i, control, t, accept)
        };
        let racer = |r: &Racer| self.racer_coming(i, c, &r.car, accept);
        if !conn.yields_to.iter().all(gap) || self.racers.iter().any(racer) {
            return false;
        }
        !conn.stop || (self.first_to_stop(i, c) && self.net.conflicts[c as usize].iter().all(gap))
    }

    /// Whether racer `p`'s car, holding its course and speed, comes within
    /// reach of connection `c` in the next `within` seconds, unless it is
    /// following car `i` in. A driver leaves it the same gap as a car.
    fn racer_coming(&self, i: usize, c: ConnId, p: &PlayerObs, within: f64) -> bool {
        let (at, vel) = (flat(p.pos), flat(p.vel));
        let speed = vel.length();
        if speed < 1.0 {
            return false;
        }
        let v = &self.vehicles[i];
        let fwd = DVec2::new(-v.yaw.sin(), -v.yaw.cos());
        let rel = flat(p.pos - v.pos);
        if rel.dot(fwd) < 0.0 && rel.perp_dot(fwd).abs() < 2.5 && vel.dot(fwd) > 0.85 * speed {
            return false;
        }
        let path = &self.net.g.connections[c as usize].path;
        let there = at + vel * within.min(LOOK_AHEAD);
        let reach = p.half_extents.z + REACH;
        // How high it will be where it passes.
        let t = (flat(path[0]) - at).dot(vel) / (speed * speed);
        let level = p.pos.y + p.vel.y * t.clamp(0.0, LOOK_AHEAD) - path[0].y;
        let near = |w: &[DVec3]| seg_dist(at, there, flat(w[0]), flat(w[1])) < reach;
        level.abs() < LEVEL && path.windows(2).any(near)
    }

    /// Whether a racer comes through the `k`th connection on car `i`'s
    /// route, `dist` meters ahead, much too fast, before the car can be across
    /// it and those after it where it has no room to stop.
    pub(crate) fn cut_off(&self, i: usize, k: usize, dist: f64) -> bool {
        let v = &self.vehicles[i];
        let mut far = dist;
        for (n, &c) in v.d.route.iter().skip(k).enumerate() {
            if self.rush.is_empty() || n > 0 && !self.net.inner[c as usize] {
                break;
            }
            let across = far + self.net.leave[c as usize] + f64::from(v.length);
            let gained = (v.speed * v.speed + 2.0 * PICK_UP * across).sqrt() - v.speed;
            let time = gained / PICK_UP + SPARE;
            let touches = |p| self.net.conflicts[c as usize].binary_search(&p).is_ok();
            let comes = |x: &Soon<ConnId>| x.far < x.speed * time && touches(x.on);
            if self.rush.iter().any(comes) {
                return true;
            }
            far += self.net.len(Edge::Conn(c)) + self.net.len(Edge::Lane(self.net.to(c)));
        }
        false
    }

    /// Among cars stopped at a node, one that stopped earlier and is free to
    /// go goes first when its path crosses this one.
    pub(crate) fn first_to_stop(&self, i: usize, c: ConnId) -> bool {
        let me = &self.vehicles[i];
        let Some((_, mine)) = me.d.stopped_at else {
            return false;
        };
        let node = self.net.g.connections[c as usize].node;
        self.net.node_in[node as usize].iter().all(|&lane| {
            let Some(e) = self.range(Edge::Lane(lane)).first() else {
                return true;
            };
            let other = self.car(e);
            // Only cars at stop signs take turns.
            let Some((k, theirs)) = other
                .d
                .stopped_at
                .filter(|&(k, _)| self.net.g.connections[k as usize].stop)
            else {
                return true;
            };
            let earlier = (theirs, other.id) < (mine, me.id);
            // One whose path a waiting car stands in, perhaps this one, cannot go first.
            let stuck = self.jammed(e.car()) || self.brushed(k);
            !earlier || !self.net.conflicts[c as usize].contains(&k) || stuck
        })
    }

    /// Whether a stopped car blocks the way just past the line car `i` is
    /// waiting at, so it cannot go any time soon.
    fn jammed(&self, i: usize) -> bool {
        let v = &self.vehicles[i];
        let mut room = 0.0;
        for e in self.net.upcoming(&v.d).skip(1) {
            if let Some(x) = self.range(e).last() {
                let car = self.car(x);
                return car.speed < 1.0 && room + x.s - f64::from(car.length) < room_for(v.length);
            }
            room += self.net.len(e);
            if room >= room_for(v.length) {
                return false;
            }
        }
        false
    }

    /// Whether no car will come through priority connection `p` within
    /// `accept` seconds, in the way of car `i` taking `c`.
    pub(crate) fn gap_in(
        &self,
        p: ConnId,
        c: ConnId,
        i: usize,
        control: Control,
        t: f64,
        accept: f64,
    ) -> bool {
        // One wholly past the crossing is not coming, though its tail is near.
        if self.taken(p, c, i) && self.in_use(p, self.net.len(Edge::Conn(p)), i) {
            return false;
        }
        let signal = match control {
            Control::Signal(id) => Some(&self.net.g.signals[id as usize]),
            _ => None,
        };
        let from = self.net.g.connections[p as usize].from;
        self.none_coming(p, from, 0.0, 0, &|dist, car| {
            let eta = dist / car.speed.max(2.0);
            let red = signal.is_some_and(|s| s.light(p, t + eta) == Light::Red);
            // Away from signals a car standing still is not about to come, nor
            // is one held at its line, as with no room beyond; should it be
            // let go, the reservation taken here makes it wait.
            let held = matches!(car.d.cause, Cause::Line(_));
            let standing = car.speed < 0.5 && (signal.is_none() || held);
            red || standing || eta > accept
        })
    }

    /// Whether `ok` holds for every car heading for `p` on `lane`, which ends
    /// `beyond` meters before `p`, and on the lanes and connections before it
    /// within reach, given its distance to `p`. `depth` lanes are behind.
    fn none_coming(
        &self,
        p: ConnId,
        lane: LaneId,
        beyond: f64,
        depth: u32,
        ok: &dyn Fn(f64, &Vehicle) -> bool,
    ) -> bool {
        let end = beyond + self.net.len(Edge::Lane(lane));
        let heading = |car: &Vehicle| car.d.route.iter().take(16).any(|&c| c == p);
        let cars = self
            .range(Edge::Lane(lane))
            .iter()
            .map(|e| (end - e.s, self.car(e)));
        if !cars
            .take_while(|&(d, _)| d < NEAR)
            .all(|(d, car)| !heading(car) || ok(d, car))
        {
            return false;
        }
        self.net.into[lane as usize].iter().all(|&k| {
            let before = end + self.net.len(Edge::Conn(k));
            let on = self
                .range(Edge::Conn(k))
                .iter()
                .map(|e| (before - e.s, self.car(e)));
            let far = before >= NEAR || depth >= 16;
            on.take_while(|&(d, _)| d < NEAR)
                .all(|(d, car)| !heading(car) || ok(d, car))
                && (far
                    || self.none_coming(
                        p,
                        self.net.g.connections[k as usize].from,
                        before,
                        depth + 1,
                        ok,
                    ))
        })
    }
}
