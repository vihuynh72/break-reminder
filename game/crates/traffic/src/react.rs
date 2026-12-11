//! The player as an obstacle and a road user: braking for the player's car,
//! honking when cut off, making room, or not, when the player signals, and
//! recovering after being hit.

use crate::idm::{self, B_COMF};
use crate::net::{flat, flat_dist, Net};
use crate::sim::TrafficSim;
use crate::vehicle::{Edge, Vehicle};
use crate::{Event, PlayerObs};
use glam::{DVec2, DVec3};

/// Cars further than this from the player pay it no attention.
const NEAR: f64 = 70.0;
/// How far ahead along its route a car looks for the player.
const LOOK: f64 = 40.0;
/// Braking at least this hard is a hard stop, m/s².
const HARD: f64 = 4.0;
/// The mass that turns a push into a change of speed, kg.
const MASS: f64 = 1500.0;
/// How fast a pushed car slides to a stop, m/s².
const SLIDE: f64 = 6.0;
/// How long a pushed car waits before driving on, s.
const WAIT: f64 = 5.0;

/// The player's forward and right directions on the ground plane.
fn axes(yaw: f64) -> (DVec2, DVec2) {
    let fwd = DVec2::new(-yaw.sin(), -yaw.cos());
    (fwd, DVec2::new(-fwd.y, fwd.x))
}

impl TrafficSim {
    /// Pushes a car the player hit, with `impulse` in newton-seconds. It
    /// slides off its path, stops, waits, and then drives back onto its lane.
    pub fn bump(&mut self, id: u32, impulse: DVec3) {
        let Some(v) = self.vehicles.iter_mut().find(|v| v.id == id) else {
            return;
        };
        let moving = match v.d.bumped {
            Some((vel, _)) => vel,
            None => DVec3::new(-v.yaw.sin(), 0.0, -v.yaw.cos()) * v.speed,
        };
        let vel = moving + DVec3::new(impulse.x, 0.0, impulse.z) / MASS;
        v.d.bumped = Some((vel, WAIT));
        (v.d.from_lane, v.d.claim) = (None, None);
        v.speed = vel.length();
        v.braking = true;
    }

    /// Adjusts car `i`'s acceleration and room for the player and raises the
    /// events its driver makes. `merging` is the player signalling into this
    /// car's lane, when the driver is willing to make room. True when the
    /// player is the nearest thing ahead.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn react(
        &mut self,
        i: usize,
        t: f64,
        p: &PlayerObs,
        (v0, time_gap): (f64, f64),
        merging: Option<(f64, f64)>,
        acc: &mut f64,
        room: &mut f64,
    ) -> bool {
        let (speed, me, id) = (
            self.vehicles[i].speed,
            self.vehicles[i].d.me,
            self.vehicles[i].id,
        );
        let (mut honk, mut first) = (false, false);
        if let Some((gap, v_p)) = self.player_ahead(i, p) {
            first = gap < *room;
            *acc = acc.min(idm::accel(speed, v0, time_gap, gap, v_p));
            *room = room.min(gap);
            // Cut off: this close, or braking this hard to miss the player.
            let closing = (speed - v_p).max(0.0);
            honk |= speed > 2.0 && (gap < 1.5 || closing * closing / (2.0 * gap.max(0.1)) > HARD);
        }
        if let Some((gap, v_p)) = merging {
            *acc = acc.min(idm::accel(speed, v0, time_gap, gap, v_p).max(-B_COMF));
        }
        // An aggressive driver honks back at a player honking from behind.
        honk |= p.horn && me.politeness < 0.4 && self.player_behind(i, p);
        let d = &mut self.vehicles[i].d;
        if honk && t - d.honked > 4.0 {
            self.events.push(Event::Honk(id));
            d.honked = t;
        }
        if merging.is_some() && !d.yielding {
            self.events.push(Event::Flash(id));
        }
        d.yielding = merging.is_some();
        if *acc <= -HARD && d.acc > -HARD {
            self.events.push(Event::HardBrake(id));
        }
        first
    }

    /// The player's car on this car's route ahead, now or in a second: the gap
    /// to it and its speed along the route.
    fn player_ahead(&self, i: usize, p: &PlayerObs) -> Option<(f64, f64)> {
        let v = &self.vehicles[i];
        if flat_dist(v.pos, p.pos) > NEAR {
            return None;
        }
        let (fwd, right) = axes(p.yaw);
        let pad = f64::from(v.width) / 2.0 + 0.3;
        let inside = |q: DVec2, c: DVec2| {
            let r = q - c;
            r.dot(fwd).abs() <= p.half_extents.z + pad
                && r.dot(right).abs() <= p.half_extents.x + pad
        };
        let (front, dir) = self.net.at(v.d.edge, v.d.s);
        let now = flat(p.pos);
        // Where the player will be is worth a look only if it is not behind.
        let ahead = flat(p.pos - front).dot(flat(dir)) > -f64::from(v.length);
        let later = ahead.then(|| flat(p.pos + p.vel));
        let mut hit = None;
        self.walk(i, LOOK, |dist, q, dir| {
            let q = flat(q);
            let found = inside(q, now) || later.is_some_and(|c| inside(q, c));
            if found {
                hit = Some(((dist - 0.5).max(0.0), p.vel.dot(dir)));
            }
            found
        });
        hit
    }

    /// The player signalling to move into this car's lane from the next lane
    /// over, beside or ahead of it: the gap to the player's rear and its speed.
    pub(crate) fn player_merging(&self, i: usize, p: &PlayerObs) -> Option<(f64, f64)> {
        let v = &self.vehicles[i];
        if !(p.signal_left || p.signal_right) || flat_dist(v.pos, p.pos) > NEAR {
            return None;
        }
        let (front, dir) = self.net.at(v.d.edge, v.d.s);
        let fwd = flat(dir).normalize_or_zero();
        let rel = flat(p.pos - front);
        let (along, side) = (rel.dot(fwd), rel.dot(DVec2::new(-fwd.y, fwd.x)));
        let width = match v.d.edge {
            Edge::Lane(l) => f64::from(self.net.g.lanes[l as usize].width),
            Edge::Conn(_) => 3.3,
        };
        let toward = (p.signal_right && side < 0.0) || (p.signal_left && side > 0.0);
        let beside = (0.5 * width..1.6 * width).contains(&side.abs());
        let same_way = axes(p.yaw).0.dot(fwd) > 0.7;
        let rear = along - p.half_extents.z;
        let wants_in = toward && beside && same_way && rear > -f64::from(v.length) && along < LOOK;
        wants_in.then(|| (rear.max(0.1), p.vel.dot(dir)))
    }

    /// Whether the player is close behind car `i` and facing it.
    fn player_behind(&self, i: usize, p: &PlayerObs) -> bool {
        let (fwd, right) = axes(p.yaw);
        let rel = flat(self.vehicles[i].pos - p.pos);
        (0.0..25.0).contains(&rel.dot(fwd)) && rel.dot(right).abs() < 2.0
    }

    /// Calls `f` with the distance, point and direction every half meter
    /// along car `i`'s route ahead, until it returns true.
    fn walk(&self, i: usize, max: f64, mut f: impl FnMut(f64, DVec3, DVec3) -> bool) {
        let d = &self.vehicles[i].d;
        let (mut edge, mut s, mut dist) = (d.edge, d.s, 0.0);
        let mut ahead = self.net.upcoming(d);
        while dist <= max {
            let len = self.net.len(edge);
            if s > len {
                s -= len;
                match ahead.next() {
                    Some(next) => edge = next,
                    None => return,
                }
                continue;
            }
            let (q, dir) = self.net.at(edge, s);
            if f(dist, q, dir) {
                return;
            }
            s += 0.5;
            dist += 0.5;
        }
    }
}

/// Moves a pushed car: it slides to a stop and waits, then takes up its lane
/// again from where it came to rest.
pub(crate) fn slide(net: &Net, v: &mut Vehicle, dt: f64) {
    let Some((vel, wait)) = v.d.bumped else {
        return;
    };
    let speed = vel.length();
    let slower = (speed - SLIDE * dt).max(0.0);
    let scale = if speed > 0.0 { slower / speed } else { 0.0 };
    v.pos += vel * (0.5 * (1.0 + scale) * dt);
    v.speed = slower;
    // Cars behind stop for it where it now is along the edge.
    let fwd = DVec3::new(-v.yaw.sin(), 0.0, -v.yaw.cos());
    let s = net.project(v.d.edge, v.pos + fwd * (f64::from(v.length) / 2.0));
    v.d.odo += s - v.d.s;
    v.d.s = s;
    v.d.bumped = if slower > 0.0 {
        Some((vel * scale, wait))
    } else if wait > dt {
        Some((DVec3::ZERO, wait - dt))
    } else {
        None
    };
    if v.d.bumped.is_none() {
        let rest = v.pos;
        (v.d.offset, v.d.acc) = (DVec3::ZERO, 0.0);
        net.pose(v);
        v.d.offset = rest - v.pos;
        v.pos = rest;
    }
}
