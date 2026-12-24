//! The player as an obstacle and a road user: braking for the player's car,
//! honking when cut off, making room, or not, when the player signals, and
//! recovering after being hit.

use crate::idm::{self, B_COMF, S0};
use crate::lanechange::B_SAFE;
use crate::net::{apart, flat, flat_dist, Net, LEVEL};
use crate::sim::{ease, TrafficSim};
use crate::vehicle::{Cause, Edge, Vehicle};
use crate::{Event, PlayerObs};
use glam::{DVec2, DVec3};

/// Cars further than this from the player do not make room for its signal.
const NEAR: f64 = 70.0;
/// How far ahead along its route a car looks for the player, and further when
/// it needs more to stop comfortably.
const LOOK: f64 = 40.0;
/// Braking at least this hard is a hard stop, m/s².
const HARD: f64 = 4.0;
/// How fast a pushed car slides to a stop, m/s².
const SLIDE: f64 = 6.0;
/// How long a pushed car waits before driving on, s, and the least a push
/// must change its speed by for that, m/s: a player who leans on it at the
/// throttle does not keep it there.
const WAIT: f64 = 5.0;
const NUDGE: f64 = 0.5;
/// How long a driver stands behind the player's car, stopped for nothing
/// ahead of it, before making way, s.
pub(crate) const PATIENCE: f64 = 4.0;
/// The room drivers leave behind the player's car to turn or back up in, m,
/// and how much further off they stop on a ramp with one lane.
pub(crate) const ROOM: f64 = 8.0;
const RAMP_ROOM: f64 = 5.0;
/// How fast they back away, m/s.
const BACKING: f64 = 1.5;

/// The player's forward and right directions on the ground plane.
fn axes(yaw: f64) -> (DVec2, DVec2) {
    let fwd = DVec2::new(-yaw.sin(), -yaw.cos());
    (fwd, DVec2::new(-fwd.y, fwd.x))
}

/// Whether the player's car, were it at `at`, covers `q` or comes within
/// `pad` meters of it.
pub(crate) fn covers(p: &PlayerObs, at: DVec3, q: DVec3, pad: f64) -> bool {
    let (fwd, right) = axes(p.yaw);
    let r = flat(q - at);
    (q.y - at.y).abs() < LEVEL
        && r.dot(fwd).abs() <= p.half_extents.z + pad
        && r.dot(right).abs() <= p.half_extents.x + pad
}

impl TrafficSim {
    /// Pushes a car the player hit, with `impulse` in newton-seconds. It
    /// slides off its path, stops, waits, and then drives back onto its lane.
    /// One merely leaned on drives as it would, or waits no longer for it.
    pub fn bump(&mut self, id: u32, impulse: DVec3) {
        let Some(v) = self.vehicles.iter_mut().find(|v| v.id == id) else {
            return;
        };
        let push = DVec3::new(impulse.x, 0.0, impulse.z) / v.kind.mass();
        let leans = push.length() < NUDGE;
        let (moving, wait) = match v.d.bumped {
            Some((vel, wait)) => (vel, if leans { wait } else { WAIT }),
            None if leans => return,
            None => (DVec3::new(-v.yaw.sin(), 0.0, -v.yaw.cos()) * v.speed, WAIT),
        };
        let vel = moving + push;
        v.d.bumped = Some((vel, wait));
        (v.d.from_lane, v.d.claim) = (None, None);
        v.speed = vel.length();
        v.braking = true;
    }

    /// Adjusts car `i`'s acceleration and room for the player and raises the
    /// events its driver makes. `merging` is the player signalling into this
    /// car's lane, when the driver is willing to make room. Returns the gap to
    /// the player and its speed along the lane when it is the nearest thing
    /// ahead. `ahead` is the player on this car's way (see `player_ahead`).
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn react(
        &mut self,
        i: usize,
        t: f64,
        p: &PlayerObs,
        ahead: Option<(f64, f64)>,
        (v0, time_gap): (f64, f64),
        merging: Option<(f64, f64)>,
        acc: &mut f64,
        room: &mut f64,
    ) -> Option<(f64, f64)> {
        let (speed, me, id) = (
            self.vehicles[i].speed,
            self.vehicles[i].d.me,
            self.vehicles[i].id,
        );
        let (mut honk, mut first) = (false, None);
        if let Some((gap, v_p)) = ahead {
            first = (gap < *room).then_some((gap, v_p));
            // On a ramp with one lane, leave the player room to back up.
            let kept = match self.vehicles[i].d.edge {
                Edge::Lane(l) if self.net.lone_ramp(l) => (gap - RAMP_ROOM).max(gap / 4.0),
                _ => gap,
            };
            *acc = acc.min(idm::accel(speed, v0, time_gap, kept, v_p));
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

    /// Whether car `i` stands behind the player's car or a car making way for
    /// it, and backs up: since when the player is in its way, and how fast it
    /// goes back. `first` is the player as the nearest thing ahead, and
    /// `ahead` the next thing beyond.
    pub(crate) fn make_way(
        &self,
        i: usize,
        t: f64,
        p: &PlayerObs,
        first: Option<(f64, f64)>,
        (beyond, cause): (f64, Cause),
    ) -> (Option<f64>, f64) {
        let v = &self.vehicles[i];
        if v.speed > 0.3 {
            return (None, 0.0);
        }
        let Some((gap, v_p)) = first else {
            // The car ahead comes back toward this one.
            let backing = |id| self.vehicles.iter().any(|o| o.id == id && o.d.back > 0.0);
            let pushed = beyond < 0.8 * S0 && matches!(cause, Cause::Car(id) if backing(id));
            let back = if pushed && self.clear_behind(i, p) {
                BACKING
            } else {
                0.0
            };
            return (None, back);
        };
        let lane = flat(self.net.at(v.d.edge, v.d.s).1).normalize_or_zero();
        let sideways = axes(p.yaw).0.dot(lane) < 0.8;
        // Waiting for something itself, such as a light, the player needs no
        // room.
        let waiting = beyond - gap < 2.0 * p.half_extents.z + 15.0;
        let reversing = v_p < -0.3;
        if !reversing && !sideways && (waiting || v_p > 0.5) {
            return (None, 0.0);
        }
        let since = v.d.blocked.unwrap_or(t);
        let asked = reversing || t - since > PATIENCE;
        let back = if asked && gap < ROOM && self.clear_behind(i, p) {
            BACKING.max(0.5 - v_p)
        } else {
            0.0
        };
        (Some(since), back)
    }

    /// Whether car `i` has room to back up on the edge it is on, with no car
    /// there and not the player's.
    fn clear_behind(&self, i: usize, p: &PlayerObs) -> bool {
        let v = &self.vehicles[i];
        // From where the car really is: a bump may have put it off its path.
        let back = DVec3::new(v.yaw.sin(), 0.0, v.yaw.cos());
        let past = v.pos + back * (f64::from(v.length) / 2.0 + 1.0);
        if covers(p, p.pos, past, f64::from(v.width) / 2.0 + 0.3) {
            return false;
        }
        let (d, k) = (&v.d, self.slot[i]);
        let rear = d.s - f64::from(v.length);
        let behind = self.index.get(k + 1).filter(|e| e.key == self.index[k].key);
        let room = match (behind, d.trail[0]) {
            (Some(e), _) => rear - e.s,
            (None, Some(past)) => {
                let cars = self.range(past).iter().filter(|e| e.car() != i);
                let front = cars.map(|e| e.s).fold(f64::NEG_INFINITY, f64::max);
                rear + self.net.len(past) - front
            }
            (None, None) => rear,
        };
        d.s > 0.5 && room > 1.0
    }

    /// The player's car on this car's way, now or in a second: the gap to it
    /// and its speed along the way.
    pub(crate) fn player_ahead(&self, i: usize, p: &PlayerObs) -> Option<(f64, f64)> {
        let v = &self.vehicles[i];
        let on = self.net.upcoming(&v.d);
        self.meets(v, (v.d.edge, v.d.s), on, v.d.offset, p)
    }

    /// Where car `v` would meet the player's car, were its front `s` meters
    /// along `edge` and `offset` off that path, with the edges `on` to come:
    /// the gap to it and its speed along the path.
    pub(crate) fn meets(
        &self,
        v: &Vehicle,
        (edge, s): (Edge, f64),
        on: impl Iterator<Item = Edge>,
        offset: DVec3,
        p: &PlayerObs,
    ) -> Option<(f64, f64)> {
        let far = LOOK.max(v.speed * v.speed / (2.0 * B_COMF));
        let pad = f64::from(v.width) / 2.0 + 0.3;
        let size = p.half_extents.x.hypot(p.half_extents.z) + pad;
        if flat_dist(v.pos, p.pos) > far + p.vel.length() + size + f64::from(v.length) {
            return None;
        }
        let (front, dir) = self.net.at(edge, s);
        // Where the player will be is worth a look only if it is not behind.
        let ahead = flat(p.pos - front).dot(flat(dir)) > -f64::from(v.length);
        let later = ahead.then(|| p.pos + p.vel);
        // Off its path it still comes past where it is now (see `advance`).
        let (off, ease) = (offset.length(), ease(v.speed) / v.speed.max(0.1));
        let mut hit = None;
        self.walk((edge, s), on, far, |dist, q, dir| {
            let left = (1.0 - ease * dist / off.max(1e-9)).max(0.0);
            let q = q + offset * left;
            let spots = [Some(p.pos), later].into_iter().flatten();
            if spots.clone().any(|at| covers(p, at, q, pad)) {
                hit = Some(((dist - 0.5).max(0.0), p.vel.dot(dir)));
                return None;
            }
            // No nearer than this can it meet the car.
            let clear = spots.map(|at| flat_dist(at, q) - size);
            Some((0.9 * clear.fold(f64::INFINITY, f64::min)).max(0.5))
        });
        hit
    }

    /// Makes room for the player's car if it was put where it is since the last
    /// step. `step` does so too: this is for looking for contact before it.
    pub fn make_room(&mut self, player: &PlayerObs) {
        if self.was_put(player) {
            self.clear_way(player);
        }
    }

    /// Takes away the cars that the player's car, just put where it is, stands
    /// on, and those too close and too fast to stop for it.
    pub(crate) fn clear_way(&mut self, p: &PlayerObs) {
        let mut i = 0;
        while i < self.vehicles.len() {
            let v = &self.vehicles[i];
            let half = f64::from(v.length) / 2.0;
            let fwd = DVec3::new(-v.yaw.sin(), 0.0, -v.yaw.cos());
            let pad = f64::from(v.width) / 2.0 + 0.3;
            let under = |k: i32| covers(p, p.pos, v.pos + fwd * half * f64::from(k) / 8.0, pad);
            let late = |(gap, v_p): (f64, f64)| {
                let closing = (v.speed - v_p).max(0.0);
                closing * closing > 2.0 * B_SAFE * (gap - S0)
            };
            // One moving over beside it may be moving onto it.
            let beside = v.d.from_lane.is_some() && apart(v.pos, p.pos) < half + 12.0;
            if beside || (-8..=8).any(under) || self.player_ahead(i, p).is_some_and(late) {
                self.remove(i);
            } else {
                i += 1;
            }
        }
    }

    /// The player signalling to move into this car's lane from the next lane
    /// over, beside or ahead of it: the gap to the player's rear and its speed.
    pub(crate) fn player_merging(&self, i: usize, p: &PlayerObs) -> Option<(f64, f64)> {
        let v = &self.vehicles[i];
        if !(p.signal_left || p.signal_right) || apart(v.pos, p.pos) > NEAR {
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
        let at = self.vehicles[i].pos;
        let rel = flat(at - p.pos);
        let level = (at.y - p.pos.y).abs() < LEVEL;
        level && (0.0..25.0).contains(&rel.dot(fwd)) && rel.dot(right).abs() < 2.0
    }

    /// Calls `f` with the distance, point and direction along a way that
    /// starts `s` meters along `edge` and goes on over `on`. `f` says how far
    /// further on to look next, if at all.
    fn walk(
        &self,
        (mut edge, mut s): (Edge, f64),
        mut on: impl Iterator<Item = Edge>,
        max: f64,
        mut f: impl FnMut(f64, DVec3, DVec3) -> Option<f64>,
    ) {
        let mut dist = 0.0;
        while dist <= max {
            let len = self.net.len(edge);
            if s > len {
                s -= len;
                match on.next() {
                    Some(next) => edge = next,
                    None => return,
                }
                continue;
            }
            let (q, dir) = self.net.at(edge, s);
            let Some(further) = f(dist, q, dir) else {
                return;
            };
            s += further;
            dist += further;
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
    let wait = if slower < NUDGE { wait - dt } else { wait };
    v.d.bumped = (slower > 0.0 || wait > 0.0).then_some((vel * scale, wait));
    if v.d.bumped.is_none() {
        let rest = v.pos;
        (v.d.offset, v.d.acc) = (DVec3::ZERO, 0.0);
        net.pose(v);
        v.d.offset = rest - v.pos;
        v.pos = rest;
    }
}
