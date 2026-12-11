//! A minimal driver, on with `--autodrive` and toggled with P: it steers
//! toward a point ahead on its lane, holds the speed limit, slows for bends,
//! and shifts at moderate revs, through the same controls as the keyboard.
//! It ignores signals and other cars. Later it becomes the ride-along.

use crate::car::Player;
use crate::route;
use bevy::{math::DVec3, prelude::*};
use pitstop_map::{
    graph::{LaneId, RoadGraph},
    index::LaneIndex,
};
use pitstop_vehicle::{gearbox::Gearbox, input, Controls};
use std::collections::VecDeque;
use std::f64::consts::TAU;

/// Meters of path kept ahead of the car.
const PLAN: f64 = 150.0;
/// Further than this from its path, the driver starts again from the nearest lane, m.
const LOST: f64 = 8.0;
/// Comfortable sideways and braking accelerations, m/s².
const SIDEWAYS: f64 = 2.5;
const BRAKING: f64 = 2.5;
/// Revs to shift up at with a light foot, and to shift down below, rpm.
const UP_RPM: f64 = 1900.0;
const DOWN_RPM: f64 = 1100.0;

#[derive(Resource, Default)]
pub struct Autodrive {
    pub on: bool,
    /// Points ahead along lanes and connections, each with its speed limit.
    path: VecDeque<(DVec3, f64)>,
    /// The lane the path ends on, and whether it ends there for good.
    lane: LaneId,
    dead_end: bool,
    /// Junctions with a choice planned, to vary the turns taken.
    turns: usize,
    /// Whether the last step asked for a shift.
    shifted: bool,
    steps: u64,
}

impl Autodrive {
    pub fn new(on: bool) -> Self {
        Self { on, ..default() }
    }

    /// The controls for this step.
    pub fn drive(&mut self, player: &Player, graph: &RoadGraph, lanes: &LaneIndex) -> Controls {
        let (t, spec) = (&player.now, &player.spec);
        let fwd = (t.rot * DVec3::NEG_Z)
            .with_y(0.0)
            .normalize_or(DVec3::NEG_Z);
        let speed = t.vel.dot(fwd);
        // Pure pursuit steers the rear axle along the path.
        let rear = t.pos + t.rot * DVec3::new(0.0, 0.0, spec.rear.z);
        self.plan(rear, player.yaw(), graph, lanes);
        if self.path.len() < 2 {
            return Controls {
                brake: 1.0,
                ..default()
            };
        }

        let (on_path, aim) = self.ahead(rear, (2.0 + 0.6 * speed).clamp(4.0, 15.0));
        let to = (aim - rear).with_y(0.0);
        let right = DVec3::new(-fwd.z, 0.0, fwd.x);
        let alpha = (-to.dot(right)).atan2(to.dot(fwd));
        let wheel = (2.0 * spec.steering.wheelbase * alpha.sin() / to.length().max(1.0)).atan();
        // With the steering helper on, the car takes `steer` as a share of a
        // lock that narrows with speed.
        let lock = if player.assists.steering {
            input::lock(spec, speed)
        } else {
            spec.steering.max_angle
        };
        let steer = (wheel / lock).clamp(-1.0, 1.0);

        let target = self.safe_speed(on_path);
        let error = target - speed;
        let throttle = if target < 0.5 {
            0.0
        } else {
            (0.1 + 0.3 * error).clamp(0.0, 0.7)
        };
        let brake = if target < 0.5 && speed < 0.5 {
            1.0
        } else {
            (-0.4 * error - 0.2).clamp(0.0, 1.0)
        };

        let mut c = Controls {
            throttle,
            brake,
            steer,
            ..default()
        };
        if t.gear < 1 {
            c.gear = Some(1);
        } else if t.shift_progress == 0.0 && !self.shifted {
            // Up early when cruising and later under power, as long as the
            // next gear keeps the engine pulling; down when the revs sag.
            // Revs from the wheels, as the automatic clutch may be slipping.
            let ratios = &spec.gearbox.ratios;
            let g = t.gear as usize;
            let wheels = (t.wheels[2].omega + t.wheels[3].omega) / 2.0;
            let rpm = Gearbox::ratio_of(&spec.gearbox, t.gear) * wheels * 60.0 / TAU;
            let next_rpm = ratios.get(g).map_or(0.0, |r| rpm * r / ratios[g - 1]);
            c.shift_up = rpm > UP_RPM + 3000.0 * throttle * throttle && next_rpm > DOWN_RPM + 300.0;
            c.shift_down = g > 1 && rpm < DOWN_RPM + 1000.0 * throttle;
        }
        self.shifted = c.shift_up || c.shift_down;

        self.steps += 1;
        if self.steps % 60 == 0 {
            eprintln!(
                "autodrive {:>3} s  {:5.1} mph  {:4.0} rpm  gear {}  at {:7.1} {:5.1} {:7.1}  off {:.2} m",
                self.steps / 60,
                speed / 0.44704,
                t.rpm,
                t.gear,
                t.pos.x,
                t.pos.y,
                t.pos.z,
                rear.with_y(0.0).distance(on_path.with_y(0.0)),
            );
        }
        c
    }

    /// Drops the points behind `at`, starts again from the nearest lane when
    /// lost, and extends the path to `PLAN` meters ahead.
    fn plan(&mut self, at: DVec3, yaw: f64, graph: &RoadGraph, lanes: &LaneIndex) {
        while self.path.len() >= 2
            && (at - self.path[1].0).dot(self.path[1].0 - self.path[0].0) > 0.0
        {
            self.path.pop_front();
        }
        let lost = self.path.len() < 2 || self.ahead(at, 0.0).0.distance(at) > LOST;
        if lost {
            self.path.clear();
            let Some((lane, along)) = lanes.nearest(at, yaw) else {
                return;
            };
            let path = &graph.lanes[lane as usize].path;
            self.push(route::at(path, f64::from(along)).0, limit(graph, lane));
            let mut s = 0.0;
            for w in path.windows(2) {
                s += w[0].distance(w[1]);
                if s > f64::from(along) {
                    self.push(w[1], limit(graph, lane));
                }
            }
            (self.lane, self.dead_end) = (lane, false);
        }
        while !self.dead_end && self.length() < PLAN {
            let Some(conn) = route::next(graph, self.lane, self.turns) else {
                self.dead_end = true;
                break;
            };
            // Only junctions with a choice of direction count, so the turns
            // stay varied where the map splits a road without one.
            if route::next(graph, self.lane, 1) != Some(conn) {
                self.turns += 1;
            }
            let lane = conn.to;
            let points = conn.path.iter().chain(&graph.lanes[lane as usize].path);
            for &p in points {
                self.push(p, limit(graph, lane));
            }
            self.lane = lane;
        }
    }

    /// Adds a point unless it is next to the last one.
    fn push(&mut self, p: DVec3, limit: f64) {
        if self.path.back().is_none_or(|(q, _)| q.distance(p) > 0.5) {
            self.path.push_back((p, limit));
        }
    }

    fn length(&self) -> f64 {
        let p = &self.path;
        (1..p.len()).map(|k| p[k - 1].0.distance(p[k].0)).sum()
    }

    /// The point on the first piece of the path nearest `from`, and the
    /// point `dist` meters further along.
    fn ahead(&self, from: DVec3, dist: f64) -> (DVec3, DVec3) {
        let (a, b) = (self.path[0].0, self.path[1].0);
        let t = ((from - a).dot(b - a) / a.distance_squared(b).max(1e-9)).clamp(0.0, 1.0);
        let start = a.lerp(b, t);
        let (mut p, mut left) = (start, dist);
        for &(q, _) in self.path.iter().skip(1) {
            let piece = p.distance(q);
            if piece >= left {
                return (start, p.lerp(q, left / piece.max(1e-9)));
            }
            (p, left) = (q, left - piece);
        }
        (start, p)
    }

    /// The speed to drive at now: the limit, less what lets the car slow in
    /// time for each bend ahead and for the end of a dead end.
    fn safe_speed(&self, from: DVec3) -> f64 {
        let p = &self.path;
        let mut target = p[1].1;
        let mut dist = from.distance(p[1].0);
        for k in 1..p.len() - 1 {
            let (u, v) = (
                (p[k].0 - p[k - 1].0).with_y(0.0),
                (p[k + 1].0 - p[k].0).with_y(0.0),
            );
            let bend = u.angle_between(v) / ((u.length() + v.length()) / 2.0).max(2.0);
            let safe = (SIDEWAYS / bend.max(1e-6)).sqrt().min(p[k].1);
            target = target.min((safe * safe + 2.0 * BRAKING * dist).sqrt());
            dist += v.length();
            if dist > 100.0 {
                return target;
            }
        }
        if self.dead_end {
            target = target.min((2.0 * BRAKING * (dist - 5.0).max(0.0)).sqrt());
        }
        target
    }
}

fn limit(graph: &RoadGraph, lane: LaneId) -> f64 {
    let segment = graph.lanes[lane as usize].segment;
    f64::from(graph.segments[segment as usize].speed_limit)
}

pub fn toggle(keys: Res<ButtonInput<KeyCode>>, mut auto: ResMut<Autodrive>) {
    auto.on ^= keys.just_pressed(KeyCode::KeyP);
}
