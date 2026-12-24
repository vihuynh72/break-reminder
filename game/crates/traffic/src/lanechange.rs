//! Lane changes: a driver moves to the next lane over when that lets it go
//! faster, the gaps there are safe, and the car it pulls in front of need not
//! brake hard. Polite drivers weigh that car's braking more.

use crate::idm::S0;
use crate::net::{apart, pick_next};
use crate::react::{covers, ROOM};
use crate::sim::TrafficSim;
use crate::soon::Soon;
use crate::vehicle::{Edge, Vehicle};
use glam::DVec3;
use pitstop_map::graph::{LaneId, LaneKind, RoadClass};
use std::iter::empty;

/// The hardest a lane change, or the player's car put on the road, may make
/// the car behind brake, m/s².
pub(crate) const B_SAFE: f64 = 3.0;
/// Braking harder than this for the player's car is being held up by it, m/s².
const HELD_UP: f64 = 0.5;
/// Nobody moves over in front of the player when it comes from behind and would
/// be there within so many seconds.
const MIRROR: f64 = 5.0;
/// How far past the ends of a lane a driver looks for other cars, m.
const NEXT: f64 = 100.0;
/// How much more acceleration the next lane must offer, m/s².
const GAIN: f64 = 0.3;
/// Drivers lean toward the right lane by this much, m/s².
const KEEP_RIGHT: f64 = 0.1;
/// On a motorway they lean this much toward the lane for their speed, enough
/// to go there for its own sake, and this much toward staying once there.
const OWN_LANE: f64 = 0.35;
const STAY: f64 = 0.3;
/// And this much out of a lane that ends or takes them off at an exit, m/s².
const GO_ON: f64 = 1.5;

impl TrafficSim {
    /// The drive lanes beside `lane` going the same way: left, then right.
    fn beside(&self, lane: LaneId) -> [Option<LaneId>; 2] {
        let g = &self.net.g;
        let l = &g.lanes[lane as usize];
        let seg = &g.segments[l.segment as usize];
        let lanes = if l.forward {
            &seg.lanes_fwd
        } else {
            &seg.lanes_back
        };
        let k = lanes.iter().position(|&x| x == lane).unwrap_or(0);
        let drive = |x: Option<&LaneId>| {
            x.copied()
                .filter(|&x| g.lanes[x as usize].kind == LaneKind::Drive)
        };
        [
            drive(k.checked_sub(1).and_then(|k| lanes.get(k))),
            drive(lanes.get(k + 1)),
        ]
    }

    /// The first car on the road after `lane`, by any way on, and how far past
    /// the lane's end its rear is.
    fn beyond(&self, lane: LaneId) -> Option<(f64, &Vehicle)> {
        let mut found: Option<(f64, &Vehicle)> = None;
        let mut todo = vec![(lane, 0.0)];
        while let Some((lane, far)) = todo.pop() {
            let ways = self.net.g.lanes[lane as usize].outgoing.iter();
            for &c in ways.filter(|&&c| !self.net.freeway.barred[c as usize]) {
                let mut far = far;
                for edge in [Edge::Conn(c), Edge::Lane(self.net.to(c))] {
                    if let Some(car) = self.range(edge).last().map(|e| self.car(e)) {
                        let rear = far + car.d.s - f64::from(car.length);
                        if found.is_none_or(|f| rear < f.0) {
                            found = Some((rear, car));
                        }
                    }
                    far += self.net.len(edge);
                }
                if far < NEXT {
                    todo.push((self.net.to(c), far));
                }
            }
        }
        found
    }

    /// The first car on its way to `lane` from the road before it, and how far
    /// from the lane's start it is.
    fn coming(&self, lane: LaneId) -> Option<(f64, &Vehicle)> {
        let mut found: Option<(f64, &Vehicle)> = None;
        let mut todo = vec![(lane, 0.0)];
        while let Some((lane, far)) = todo.pop() {
            for &c in &self.net.into[lane as usize] {
                let from = self.net.g.connections[c as usize].from;
                let mut far = far;
                for edge in [Edge::Conn(c), Edge::Lane(from)] {
                    far += self.net.len(edge);
                    let mut cars = self.range(edge).iter().map(|e| self.car(e));
                    let here = |v: &&Vehicle| v.d.edge == Edge::Conn(c) || v.d.route.contains(&c);
                    if let Some(car) = cars.find(here) {
                        if found.is_none_or(|f| far - car.d.s < f.0) {
                            found = Some((far - car.d.s, car));
                        }
                    }
                }
                if far < NEXT {
                    todo.push((from, far));
                }
            }
        }
        found
    }

    /// Moves car `i` to the next lane over when that pays, given its
    /// acceleration behind what is ahead in its own lane, or whenever it can
    /// when `blocked` by the player's car. Returns its acceleration and room in
    /// the new lane.
    pub(crate) fn change_lane(
        &mut self,
        i: usize,
        follow_acc: f64,
        blocked: bool,
    ) -> Option<(f64, f64)> {
        let v = &self.vehicles[i];
        let Edge::Lane(lane) = v.d.edge else {
            return None;
        };
        let (speed, s, len, me) = (v.speed, v.d.s, f64::from(v.length), v.d.me);
        let lane_len = self.net.len(v.d.edge);
        let settled = v.d.offset.length() < 0.3 && v.d.held.is_empty() && v.d.knock.is_none();
        // Ramps are short, and their lanes fill unevenly.
        let left = match self.net.class(lane) {
            RoadClass::Ramp => 20.0,
            _ => 50.0,
        };
        let left = if blocked { 15.0 } else { left };
        let slow = speed < 4.0 && !blocked;
        if !settled || slow || lane_len - s < left || s < len + 10.0 {
            return None;
        }
        // The car behind must have room while this one still straddles the lanes.
        let k = self.slot[i];
        let behind = self.index.get(k + 1).filter(|e| e.key == self.index[k].key);
        if behind.is_some_and(|e| s - len - e.s < 5.0) {
            return None;
        }
        let (v0, follow) = (self.desired(v), self.net.follow(v.d.edge));
        let on = !v.exits();
        let freeway = &self.net.freeway;
        let leaving = |l: LaneId| freeway.ending(l) || on && freeway.leaving(l);
        let mut best: Option<(f64, LaneId, f64, f64, f64)> = None;
        for (side, target) in self.beside(lane).into_iter().enumerate() {
            // Nor into a dead end from a lane that leads on.
            let dead = |l: LaneId| self.net.doomed[l as usize];
            let closed = |l: LaneId| self.net.closed[l as usize] || dead(l) && !dead(lane);
            let shut = |l: LaneId| leaving(l) || closed(l);
            let Some(target) = target.filter(|&l| !shut(l)) else {
                continue;
            };
            // Trucks keep to the two right lanes.
            let (across, lanes) = self.net.across(target);
            if v.kind.is_truck() && side == 0 && across + 2 < lanes {
                continue;
            }
            let s_t = s * self.net.len(Edge::Lane(target)) / lane_len;
            // Not where it could end up standing on a track.
            if self.tracks.under(target, s_t, len, ROOM) {
                continue;
            }
            let cars = self.range(Edge::Lane(target));
            let n = cars.partition_point(|e| e.s > s_t);
            let (mut gap, mut v_lead) = (f64::INFINITY, 0.0);
            if let Some(e) = n.checked_sub(1).map(|n| &cars[n]) {
                gap = e.s - f64::from(self.car(e).length) - s_t;
                v_lead = self.car(e).speed;
            } else if let Some((room, car)) = self.beyond(target) {
                gap = self.net.len(Edge::Lane(target)) - s_t + room;
                v_lead = car.speed;
            }
            let mut braked = 0.0;
            let next = cars.get(n).map(|e| (-e.s, self.car(e)));
            if let Some((off, f)) = next.or_else(|| self.coming(target)) {
                let back = s_t - len + off;
                braked = follow(f.speed, self.desired(f), f.d.me.time_gap, back, speed);
                if back < S0 + 1.0 {
                    continue;
                }
            }
            let at = |s| self.net.at(Edge::Lane(target), s).0;
            // Going round the player's car takes a lane it leaves free.
            let near_player = self.things.iter().any(|p| match blocked {
                true => (0..12).any(|k| covers(p, p.pos, at(s_t + 2.0 * f64::from(k)), 1.2)),
                false => [0.0, 0.5, 1.0]
                    .iter()
                    .any(|k| apart(at(s_t - k * len), p.pos) < 12.0),
            });
            // Nor does it start one that would not take its front, and its rear
            // after it, clear of the player's car.
            let off = self.net.at(v.d.edge, s).0 - at(s_t);
            let met = self.things.iter().flat_map(|p| {
                [0.0, len].map(|back| {
                    let from = (Edge::Lane(target), s_t - back);
                    self.meets(v, from, empty(), off, p)
                })
            });
            let mut held_up = false;
            for (room, v_p) in met.flatten() {
                let closing = (speed - v_p).max(0.0);
                held_up |= closing * closing > 2.0 * HELD_UP * room;
                if room < gap {
                    (gap, v_lead) = (room, v_p);
                }
            }
            let overtaken = |x: &Soon<LaneId>| {
                let behind = x.far + s_t;
                let soon = 0.0..(x.speed - speed).max(0.0) * MIRROR;
                x.on == target && soon.contains(&behind)
            };
            let near_player = near_player || self.soon.iter().any(overtaken);
            if gap < S0 + 1.0 || braked < -B_SAFE || near_player || held_up {
                continue;
            }
            let acc = follow(speed, v0, me.time_gap, gap, v_lead);
            let right = if side == 1 { 1.0 } else { -1.0 };
            let lean = match self.net.own_lane(lane, me.rank()) {
                Some(_) if leaving(lane) => GO_ON,
                Some(0) => -STAY,
                Some(way) => OWN_LANE * f64::from(way) * right,
                None => KEEP_RIGHT * right,
            };
            let gain = acc - follow_acc - me.politeness * (-braked).max(0.0) + lean;
            let gain = if blocked { gain + B_SAFE } else { gain };
            if gain > GAIN && best.is_none_or(|b| gain > b.0) {
                best = Some((gain, target, s_t, acc, gap));
            }
        }
        let (_, target, s_t, acc, gap) = best?;
        let Self {
            vehicles, net, rng, ..
        } = self;
        let v = &mut vehicles[i];
        let truck = v.kind.is_truck();
        let was = v.pos;
        let d = &mut v.d;
        d.edge = Edge::Lane(target);
        d.s = s_t;
        d.trail = [None; 4];
        d.from_lane = Some(lane);
        d.stopped_at = None;
        d.route.clear();
        d.route
            .extend(pick_next(net, rng, target, truck, &|_| false));
        d.offset = DVec3::ZERO;
        net.pose(v);
        // Start where the car was and ease over.
        v.d.offset = was - v.pos;
        v.pos = was;
        Some((acc, gap))
    }
}
