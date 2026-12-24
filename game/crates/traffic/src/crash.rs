//! Cars that were hit. Knocked out of its lane a car slides, turning with the
//! blow, until it stands or meets a wall. One merely knocked aside drives on
//! after a while; one hit hard, or left across the road, stays there with its
//! hazard lights on until nobody can see it.

use crate::net::{flat, yaw_of, Net};
use crate::sim::TrafficSim;
use crate::vehicle::{Knock, Vehicle};
use crate::PlayerObs;
use glam::{DVec2, DVec3};
use std::f64::consts::{PI, TAU};

/// How fast a struck car slides to a stop, m/s², and stops turning, rad/s².
const SLIDE: f64 = 6.0;
const STEADY: f64 = 4.0;
/// The fastest a blow turns a car, rad/s.
const SPIN: f64 = 8.0;
/// How long a struck car waits before driving on, s, and the least a push must
/// change its speed by for that, m/s: a player who leans on it at the throttle
/// does not keep it there.
const WAIT: f64 = 5.0;
const NUDGE: f64 = 0.5;
/// A push that changes a car's speed by this much, m/s, wrecks it, and so does
/// one that leaves it this far beside its lane, m, or this askew, rad.
const HARD: f64 = 6.0;
const ASIDE: f64 = 3.5;
const ASKEW: f64 = 0.4;
/// A car this far beside its lane, m, is no longer in it.
const ASTRAY: f64 = 1.0;
/// Corners of a box within this of the foremost, m, meet a thing together.
const FACE: f64 = 0.15;
/// A racer this near a struck car, m, is the one that struck it.
const NEAR: f64 = 12.0;
/// How much of its speed into a wall a car keeps, off it again, and how much
/// of that speed the wall takes from the one along it.
const BOUNCE: f64 = 0.2;
const RUB: f64 = 0.4;
/// A wall further than this into a car, m, was not in its way.
const THROUGH: f64 = 2.0;

/// The corners of a box on the ground plane, half `half.x` wide and `half.y`
/// long.
fn corners(at: DVec2, yaw: f64, half: DVec2) -> [DVec2; 4] {
    let fwd = DVec2::new(-yaw.sin(), -yaw.cos());
    let right = DVec2::new(-fwd.y, fwd.x);
    [(1.0, 1.0), (1.0, -1.0), (-1.0, -1.0), (-1.0, 1.0)]
        .map(|(l, w)| at + fwd * (half.y * l) + right * (half.x * w))
}

/// The side of a box that looks along `way`: how far that way it is, and from
/// where to where it reaches along `across`.
fn side(corners: [DVec2; 4], way: DVec2, across: DVec2) -> (f64, [f64; 2]) {
    let far = corners
        .map(|c| c.dot(way))
        .into_iter()
        .fold(f64::MIN, f64::max);
    let on = corners.iter().filter(|c| c.dot(way) > far - FACE);
    let ends = on.fold([f64::MAX, f64::MIN], |[lo, hi], c| {
        let x = c.dot(across);
        [lo.min(x), hi.max(x)]
    });
    (far, ends)
}

/// The inertia of a box about its middle over its mass, m².
fn inertia(half: DVec2) -> f64 {
    half.length_squared() / 3.0
}

/// How fast a push that changes a box's speed by `push`, `arm` from its middle,
/// turns it, rad/s to the left.
fn turn(half: DVec2, arm: DVec2, push: DVec2) -> f64 {
    -arm.perp_dot(push) / inertia(half)
}

/// Where a push acts that was worked out as if the box could not turn: nearer
/// its middle than at `arm`, as one that turns gives way and takes less.
fn giving(half: DVec2, arm: DVec2, push: DVec2) -> DVec2 {
    let lever = arm.perp_dot(push.normalize_or_zero());
    arm * (inertia(half) / (inertia(half) + lever * lever))
}

/// The middle of where two sides overlap, or between them if they do not.
fn shared([a, b]: [f64; 2], [c, d]: [f64; 2]) -> f64 {
    (a.max(c) + b.min(d)) / 2.0
}

impl Vehicle {
    fn half(&self) -> DVec2 {
        DVec2::new(f64::from(self.width), f64::from(self.length)) / 2.0
    }

    /// Whether it was hit so hard that it stays where it stands.
    pub(crate) fn wrecked(&self) -> bool {
        self.d.knock.is_some_and(|k| k.wait.is_infinite())
    }

    /// It as the others see it when it is out of its lane.
    pub(crate) fn astray(&self) -> Option<PlayerObs> {
        let half = self.half();
        self.d.knock.filter(|k| k.astray).map(|k| PlayerObs {
            pos: self.pos,
            vel: k.vel,
            yaw: self.yaw,
            half_extents: DVec3::new(half.x, 0.7, half.y),
            ..PlayerObs::default()
        })
    }
}

impl TrafficSim {
    /// Pushes a car the player hit, with `impulse` in newton-seconds, where
    /// the two cars touch. The impulse is what a car takes that cannot turn.
    pub fn bump(&mut self, id: u32, impulse: DVec3) {
        if let Some(i) = self.vehicles.iter().position(|v| v.id == id) {
            let (at, half) = (self.vehicles[i].pos, self.vehicles[i].half());
            let arm = self.struck_at(i, flat(impulse)) - flat(at);
            let arm = giving(half, arm, flat(impulse));
            self.bump_at(id, impulse, at + DVec3::new(arm.x, 0.0, arm.y));
        }
    }

    /// Pushes a car that was hit at the point `at`, with `impulse` in
    /// newton-seconds. It slides off its path, turning if it was hit off its
    /// middle, and stands. Then it waits and drives back into its lane, or stays
    /// there when it was hit hard. One merely leaned on drives as it would, or
    /// waits no longer for it.
    pub fn bump_at(&mut self, id: u32, impulse: DVec3, at: DVec3) {
        let Some(v) = self.vehicles.iter_mut().find(|v| v.id == id) else {
            return;
        };
        let arm = flat(at - v.pos);
        let push = impulse.with_y(0.0) / v.kind.mass();
        let leans = push.length() < NUDGE;
        let was = match v.d.knock {
            None if leans => return,
            None => Knock {
                vel: v.velocity(),
                spin: 0.0,
                wait: WAIT,
                astray: false,
            },
            Some(k) if leans => k,
            Some(k) => Knock {
                wait: k.wait.max(WAIT),
                ..k
            },
        };
        let turn = turn(v.half(), arm, flat(push));
        let hard = push.length() >= HARD;
        let knock = Knock {
            vel: was.vel + push,
            spin: (was.spin + turn).clamp(-SPIN, SPIN),
            wait: if hard { f64::INFINITY } else { was.wait },
            astray: hard || was.astray,
        };
        v.d.knock = Some(knock);
        (v.d.from_lane, v.d.claim) = (None, None);
        (v.speed, v.braking, v.hazards) = (knock.vel.length(), true, hard || v.hazards);
    }

    /// Where a push along `way` struck car `i`: on the side of it that took the
    /// push, in the middle of what the nearest racer's car covers of that side.
    fn struck_at(&self, i: usize, way: DVec2) -> DVec2 {
        let (v, way) = (&self.vehicles[i], way.normalize_or_zero());
        let across = way.perp();
        let (far, took) = side(corners(flat(v.pos), v.yaw, v.half()), -way, across);
        let off = |p: &&PlayerObs| flat(p.pos).distance(flat(v.pos));
        let near = self.racers.iter().map(|r| &r.car).filter(|p| off(p) < NEAR);
        let by = near.min_by(|a, b| off(a).total_cmp(&off(b)));
        let by = by.map_or(took, |p| {
            let half = DVec2::new(p.half_extents.x, p.half_extents.z);
            side(corners(flat(p.pos), p.yaw, half), way, across).1
        });
        -way * far + across * shared(took, by)
    }

    /// Stops the cars that were hit at walls. `walls` gives the walls within so
    /// many meters of a point, at its height. Call it after each step.
    pub fn stop_at_walls(&mut self, walls: impl Fn(DVec3, f64) -> Vec<[DVec2; 2]>) {
        let sliding = |v: &&mut Vehicle| v.d.knock.is_some() && v.speed > 0.0;
        for v in self.vehicles.iter_mut().filter(sliding) {
            for wall in walls(v.pos, v.half().length()) {
                stop_at(v, wall);
            }
        }
    }
}

/// Pushes a sliding car back off the wall from `a` to `b`, toward the side it
/// came from, and takes away its speed into it.
fn stop_at(v: &mut Vehicle, [a, b]: [DVec2; 2]) {
    let Some(k) = &mut v.d.knock else { return };
    let along = (b - a).normalize_or_zero();
    let (at, vel) = (flat(v.pos), flat(k.vel));
    let came = (at - vel * 0.05 - a).dot(along.perp());
    let out = along.perp() * if came < 0.0 { -1.0 } else { 1.0 };
    let half = DVec2::new(f64::from(v.width), f64::from(v.length)) / 2.0;
    let corners = corners(at, v.yaw, half);
    let ends = corners.map(|c| (c - a).dot(along));
    let past = ends.iter().all(|&e| e <= 0.0) || ends.iter().all(|&e| e >= a.distance(b));
    let (far, met) = side(corners, -out, along);
    let depth = far + a.dot(out);
    if past || !(0.0..THROUGH).contains(&depth) {
        return;
    }
    let point = along * shared(met, [a.dot(along), b.dot(along)]) - out * far;
    v.pos += DVec3::new(out.x, 0.0, out.y) * depth;
    let into = -vel.dot(out);
    if into <= 0.0 {
        return;
    }
    let slide = vel + out * into;
    let slower = (slide.length() - RUB * into).max(0.0);
    let after = slide.normalize_or_zero() * slower + out * (BOUNCE * into);
    k.vel = DVec3::new(after.x, 0.0, after.y);
    let arm = giving(half, point - at, after - vel);
    k.spin = (k.spin + turn(half, arm, after - vel)).clamp(-SPIN, SPIN);
    v.speed = after.length();
}

/// Moves a struck car: it slides and turns to a stop and waits, then takes up
/// its lane again from where it came to rest. A wreck stays and holds no
/// crossing any more: others see it where it is.
pub(crate) fn slide(net: &Net, holders: &mut [u16], v: &mut Vehicle, dt: f64) {
    let Some(mut k) = v.d.knock else {
        return;
    };
    let speed = k.vel.length();
    let slower = (speed - SLIDE * dt).max(0.0);
    let scale = if speed > 0.0 { slower / speed } else { 0.0 };
    let spin = k.spin - k.spin.clamp(-STEADY * dt, STEADY * dt);
    v.pos += k.vel * (0.5 * (1.0 + scale) * dt);
    v.yaw += 0.5 * (k.spin + spin) * dt;
    (k.vel, k.spin, v.speed) = (k.vel * scale, spin, slower);
    // Where it now is along its edge, at the height of the road there.
    let middle = net.project(v.d.edge, v.pos);
    let (path, dir) = net.at(v.d.edge, middle);
    v.pos.y = path.y;
    let s = (middle + f64::from(v.length) / 2.0).min(net.len(v.d.edge));
    v.d.odo += s - v.d.s;
    v.d.s = s;
    let aside = flat(v.pos - path).length();
    let stands = slower == 0.0 && spin == 0.0;
    let askew = turned(v.yaw - yaw_of(dir)).abs();
    if stands && (aside > ASIDE || askew > ASKEW) {
        (k.wait, v.hazards) = (f64::INFINITY, true);
    }
    if slower < NUDGE {
        k.wait -= dt;
    }
    k.astray = aside > ASTRAY || k.wait.is_infinite();
    v.d.knock = (!stands || k.wait > 0.0).then_some(k);
    if v.wrecked() {
        for h in v.d.held.drain(..) {
            holders[h.conn as usize] -= 1;
        }
    }
    if v.d.knock.is_none() {
        let (rest, yaw) = (v.pos, v.yaw);
        (v.d.offset, v.d.askew, v.d.acc) = (DVec3::ZERO, 0.0, 0.0);
        net.pose(v);
        (v.d.offset, v.d.askew) = (rest - v.pos, turned(yaw - v.yaw));
        (v.pos, v.yaw) = (rest, yaw);
    }
}

/// An angle between half a turn to the right and half a turn to the left.
fn turned(angle: f64) -> f64 {
    (angle + PI).rem_euclid(TAU) - PI
}
