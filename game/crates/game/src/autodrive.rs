//! A minimal driver, on with `--autodrive` and toggled with P: it steers
//! toward a point ahead on its lane, holds the speed limit, slows for bends,
//! keeps its distance behind traffic, stops for red lights, and shifts at
//! moderate revs, through the same controls as the keyboard. It turns the
//! way the route goes where its lane can, and never changes lanes. It does not
//! yield at stop signs or to crossing traffic it has not reached. Later it
//! becomes the ride-along.

#[allow(dead_code)]
mod sight;
#[allow(dead_code)]
mod track;

use crate::car::Player;
use crate::route;
use bevy::{math::DVec3, prelude::*};
use pitstop_map::{
    graph::{ConnId, Connection, Control, LaneId, Light, RoadGraph, Turn},
    index::LaneIndex,
};
use pitstop_traffic::Vehicle;
use pitstop_vehicle::{gearbox::Gearbox, input, CarSpec, Controls};
use std::collections::{HashSet, VecDeque};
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
/// Room left behind a car stopped ahead, and before a closed line, m.
const STANDING: f64 = 3.0;
const SHORT_OF_LINE: f64 = 1.0;
/// Seconds of gap kept behind a moving car.
const HEADWAY: f64 = 1.5;
/// Anything nearer the path than this to either side is in the way, m.
const IN_LANE: f64 = 1.6;
/// How far ahead the driver looks for cars and lines, m.
const LOOK: f64 = 100.0;
/// Steering past this share of the lock, the driver does not speed up,
const NEAR_LOCK: f64 = 0.6;
/// except up to this crawl, m/s, so a car standing off its path, as one
/// left at the curb does, sets off.
const CRAWL: f64 = 2.0;
/// Slower than this for a second, m/s, and than half the speed it should have,
/// something holds the car.
const HELD: f64 = 1.0;
/// Seconds between steps.
const DT: f64 = 1.0 / 60.0;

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
    /// The lanes of the route, if there is one: at a junction the driver
    /// takes a way onto them when its lane has one.
    pub route: HashSet<LaneId>,
    /// Signal lines on the path, by the connection they open.
    lines: VecDeque<(DVec3, ConnId)>,
    /// What to stop behind, as seen at the last traffic step: a point, its
    /// velocity, and how far behind that point to stop.
    blocks: Vec<(DVec3, DVec3, f64)>,
    /// Whether the last step asked for a shift.
    shifted: bool,
    /// Seconds something has held the car.
    held: f64,
    steps: u64,
}

/// The middle of the rear axle, which the driver steers along its path.
fn rear(player: &Player) -> DVec3 {
    let t = &player.now;
    t.pos + t.rot * DVec3::new(0.0, 0.0, player.spec.rear.z)
}

/// From the rear axle forward to the front bumper, m.
fn nose(spec: &CarSpec) -> f64 {
    spec.rear.z - (spec.box_offset - spec.half_extents.y)
}

impl Autodrive {
    pub fn new(on: bool) -> Self {
        Self { on, ..default() }
    }

    /// Notes the traffic cars and the closed signal lines ahead, for the
    /// next step to keep clear of. `t` is world time, which signals run on.
    pub fn see(&mut self, player: &Player, cars: &[Vehicle], graph: &RoadGraph, t: f64) {
        self.blocks.clear();
        if !self.on || self.path.len() < 2 {
            return;
        }
        let rear = rear(player);
        for v in cars.iter().filter(|v| v.pos.distance(rear) < LOOK) {
            let vel = DVec3::new(-v.yaw.sin(), 0.0, -v.yaw.cos()) * v.speed;
            let back = f64::from(v.length) / 2.0 + STANDING;
            self.blocks.push((v.pos, vel, back));
        }
        let (speed, nose) = (player.now.vel.length(), nose(&player.spec));
        let lines = std::mem::take(&mut self.lines);
        for (at, c) in lines {
            // Passed with the rear axle.
            let Some((dist, _)) = self.along(rear, at) else {
                continue;
            };
            self.lines.push_back((at, c));
            let conn = &graph.connections[c as usize];
            let Control::Signal(s) = graph.nodes[conn.node as usize].control else {
                continue;
            };
            // Too close to stop, it carries on through.
            let closed = graph.signals[s as usize].light(c, t) != Light::Green;
            if closed && dist - nose > speed * speed / (4.0 * BRAKING) {
                self.blocks.push((at, DVec3::ZERO, SHORT_OF_LINE));
            }
        }
    }

    /// The controls for this step.
    pub fn drive(&mut self, player: &Player, graph: &RoadGraph, lanes: &LaneIndex) -> Controls {
        let (t, spec) = (&player.now, &player.spec);
        let fwd = (t.rot * DVec3::NEG_Z)
            .with_y(0.0)
            .normalize_or(DVec3::NEG_Z);
        let speed = t.vel.dot(fwd);
        // Pure pursuit steers the rear axle along the path.
        let rear = rear(player);
        self.plan(rear, player.yaw(), graph, lanes);
        if self.path.len() < 2 {
            return Controls {
                brake: 1.0,
                ..default()
            };
        }

        let reach = (1.0 + 0.6 * speed).clamp(4.0, 15.0);
        let (on_path, aim) = self.ahead(rear, reach);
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

        // No faster while the wheel is near the lock, which narrows with
        // speed: accelerating out of a bend would run the car wide.
        let mut target = self.safe_speed(on_path, nose(spec), reach);
        if steer.abs() > NEAR_LOCK {
            target = target.min(speed.max(CRAWL));
        }
        // Past the lock it runs wide of the bend until it is slow enough for
        // the wheel to turn that far.
        if wheel.abs() > lock {
            let bend = wheel.abs().tan() / spec.steering.wheelbase;
            target = target.min((SIDEWAYS / bend).sqrt().max(CRAWL));
        }
        let error = target - speed;
        // Held back, as on a bank beside a wall, it presses harder and harder.
        let held = target > 0.5 && speed < (target / 2.0).min(HELD);
        self.held = (self.held + if held { DT } else { -DT }).clamp(0.0, 3.0);
        let push = if error > 0.0 { self.held - 1.0 } else { 0.0 };
        let throttle = if target < 0.5 {
            0.0
        } else {
            ((0.1 + 0.3 * error).clamp(0.0, 0.7) + 0.5 * push.max(0.0)).min(1.0)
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
            self.lines.clear();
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
            let outgoing = &graph.lanes[self.lane as usize].outgoing;
            let on_route = outgoing
                .iter()
                .map(|&c| &graph.connections[c as usize])
                .find(|c| self.route.contains(&c.to));
            // Where a road ends the car has no room to turn round.
            let ends = |c: &&Connection| {
                let node = &graph.nodes[c.node as usize];
                c.turn == Turn::UTurn && node.segments.len() == 1
            };
            let on = on_route.or_else(|| route::next(graph, self.lane, self.turns));
            let Some(conn) = on.filter(|c| !ends(c)) else {
                self.dead_end = true;
                break;
            };
            // Only junctions with a choice of direction count, so the turns
            // stay varied where the map splits a road without one.
            if route::next(graph, self.lane, 1) != Some(conn) {
                self.turns += 1;
            }
            if matches!(graph.nodes[conn.node as usize].control, Control::Signal(_)) {
                let outgoing = &graph.lanes[self.lane as usize].outgoing;
                let id = outgoing
                    .iter()
                    .copied()
                    .find(|&c| std::ptr::eq(&graph.connections[c as usize], conn));
                self.lines.extend(id.map(|c| (conn.path[0], c)));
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

    /// How far along the path from `from` it first passes within `IN_LANE`
    /// of `p`, looking `LOOK` meters ahead, and which way it runs there.
    fn along(&self, from: DVec3, p: DVec3) -> Option<(f64, DVec3)> {
        let flat = |v: DVec3| v.with_y(0.0);
        let (mut a, mut s) = (self.ahead(from, 0.0).0, 0.0);
        for &(b, _) in self.path.iter().skip(1) {
            let ab = flat(b - a);
            let len = ab.length();
            if len > 1e-6 {
                let k = (flat(p - a).dot(ab) / (len * len)).clamp(0.0, 1.0);
                if flat(p - a).distance(ab * k) < IN_LANE {
                    return Some((s + k * len, ab / len));
                }
            }
            s += len;
            if s > LOOK {
                break;
            }
            a = b;
        }
        None
    }

    /// The speed to drive at now: the limit, less what lets the car slow in
    /// time for each bend ahead, which it steers into `reach` meters before,
    /// for the end of a dead end, and to stop behind what is in the way, its
    /// bumper `nose` meters ahead of `from`.
    fn safe_speed(&self, from: DVec3, nose: f64, reach: f64) -> f64 {
        let p = &self.path;
        let mut target = p[1].1;
        for &(at, vel, back) in &self.blocks {
            if let Some((dist, dir)) = self.along(from, at) {
                let ahead = vel.dot(dir).max(0.0);
                let room = dist - back - nose - HEADWAY * ahead;
                target = target.min((ahead * ahead + 2.0 * BRAKING * room).max(0.0).sqrt());
            }
        }
        let mut dist = from.distance(p[1].0);
        for k in 1..p.len() - 1 {
            let (u, v) = (
                (p[k].0 - p[k - 1].0).with_y(0.0),
                (p[k + 1].0 - p[k].0).with_y(0.0),
            );
            let bend = u.angle_between(v) / ((u.length() + v.length()) / 2.0).max(2.0);
            let safe = (SIDEWAYS / bend.max(1e-6)).sqrt().min(p[k].1);
            let room = (dist - reach).max(0.0);
            target = target.min((safe * safe + 2.0 * BRAKING * room).sqrt());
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

/// P lets the car drive itself and takes over again, as does any key that
/// drives, but for those that work the menu while the drive is paused.
pub fn toggle(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time<Virtual>>,
    mut auto: ResMut<Autodrive>,
) {
    if keys.just_pressed(KeyCode::KeyP) {
        auto.on = !auto.on;
    } else if !time.is_paused() && crate::input::takes_over(&keys) {
        auto.on = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_that_drives_takes_over_but_one_held_or_in_the_menu_does_not() {
        let mut app = App::new();
        app.init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Time<Virtual>>()
            .insert_resource(Autodrive::new(false))
            .add_systems(Update, toggle);
        let mut press = |key: KeyCode, paused: bool| {
            let mut time = app.world_mut().resource_mut::<Time<Virtual>>();
            if paused {
                time.pause();
            } else {
                time.unpause();
            }
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.release(key);
            keys.clear();
            keys.press(key);
            app.update();
            app.world().resource::<Autodrive>().on
        };
        // With W held on from before.
        assert!(!press(KeyCode::KeyW, false) && press(KeyCode::KeyP, false));
        assert!(press(KeyCode::KeyV, false) && press(KeyCode::ArrowDown, true));
        assert!(!press(KeyCode::KeyS, false));
        for key in [KeyCode::Space, KeyCode::ArrowLeft] {
            assert!(press(KeyCode::KeyP, false) && !press(key, false));
        }
    }

    #[test]
    fn presses_harder_on_the_throttle_when_something_holds_the_car() {
        let graph = pitstop_map::fixtures::grid_city(3);
        let lanes = LaneIndex::new(&graph);
        let lane = &graph.lanes[graph.segments[0].lanes_fwd[0] as usize];
        let (pos, dir) = route::at(&lane.path, 10.0);
        // It never moves.
        let player = Player::new(pos, route::yaw_of(dir));
        let mut auto = Autodrive::new(true);
        let mut pressed = || auto.drive(&player, &graph, &lanes).throttle;
        let throttle: Vec<f64> = (0..240).map(|_| pressed()).collect();
        assert!(throttle[..60].iter().all(|&t| t < 0.71), "{throttle:.2?}");
        assert!(throttle[239] > 0.95, "{throttle:.2?}");
    }

    #[test]
    fn stays_on_a_bend_as_tight_as_it_can_turn_and_stops_where_the_road_ends() {
        // Along the first street, right round a corner of 5 m, and on for 40 m
        // to the end of the road, where a way turns back.
        let mut graph = pitstop_map::fixtures::grid_city(1);
        let corner = (0..=9).map(|k| f64::from(k) * std::f64::consts::FRAC_PI_2 / 9.0);
        let corner = corner.map(|a| DVec3::new(5.0 * a.sin(), 0.0, 5.0 - 5.0 * a.cos()));
        let ends = [DVec3::new(-60.0, 0.0, 0.0), DVec3::new(5.0, 0.0, 45.0)];
        let path: Vec<DVec3> = [ends[0]]
            .into_iter()
            .chain(corner)
            .chain([ends[1]])
            .collect();
        let mut lane = graph.lanes[0].clone();
        (lane.path, lane.length, lane.outgoing) = (path.clone(), 107.9, vec![0]);
        graph.lanes = vec![lane];
        graph.nodes.truncate(1);
        graph.nodes[0].segments = vec![0];
        graph.connections = vec![Connection {
            from: 0,
            to: 0,
            node: 0,
            turn: Turn::UTurn,
            path: vec![ends[1], ends[0]],
            ..graph.connections[0].clone()
        }];
        let (lanes, graph) = (LaneIndex::new(&graph), std::sync::Arc::new(graph));
        let world = crate::ground::WorldGround::level(graph.clone());
        let mut player = Player::new(DVec3::X * -55.0, route::yaw_of(DVec3::X));
        player.arrived = true;
        let mut auto = Autodrive::new(true);
        for _ in 0..60 * 40 {
            let controls = auto.drive(&player, &graph, &lanes);
            player.step(1.0 / 60.0, controls, &world, &lanes, &graph);
            let at = rear(&player);
            let off = path.windows(2).map(|w| {
                let (d, to) = (w[1] - w[0], at.with_y(0.0) - w[0]);
                to.distance(d * (to.dot(d) / d.length_squared()).clamp(0.0, 1.0))
            });
            let off = off.fold(f64::INFINITY, f64::min);
            assert!(off < 0.8, "{off:.2} m off at {at:.1}");
        }
        assert!(player.now.speed < 0.1, "at {}", player.now.pos);
        assert!(
            (30.0..45.0).contains(&player.now.pos.z),
            "{}",
            player.now.pos
        );
    }

    #[test]
    fn slows_to_keep_its_distance_and_stops_behind_what_stands() {
        // Straight north at 13 m/s, the bumper 4 m ahead of the rear axle.
        let mut auto = Autodrive::new(true);
        for k in 0..20 {
            auto.push(DVec3::new(0.0, 0.0, -10.0 * f64::from(k)), 13.0);
        }
        let speed = |auto: &Autodrive| auto.safe_speed(DVec3::ZERO, 4.0, 5.0);
        // A car standing in the next lane is no matter.
        auto.blocks = vec![(DVec3::new(3.3, 0.0, -20.0), DVec3::ZERO, 5.0)];
        assert_eq!(speed(&auto), 13.0);
        // One at 10 m/s 60 m ahead lets it close up; at 20 m it drops back.
        let north = DVec3::new(0.0, 0.0, -10.0);
        auto.blocks = vec![(DVec3::new(0.5, 0.0, -60.0), north, 5.0)];
        assert_eq!(speed(&auto), 13.0);
        auto.blocks = vec![(DVec3::new(0.5, 0.0, -20.0), north, 5.0)];
        assert!(speed(&auto) < 10.0);
        // It stops behind a car standing 9 m ahead, or a closed line 5 m ahead.
        auto.blocks = vec![(DVec3::new(0.0, 0.0, -9.0), DVec3::ZERO, 5.0)];
        assert_eq!(speed(&auto), 0.0);
        auto.blocks = vec![(DVec3::new(0.0, 0.0, -5.0), DVec3::ZERO, SHORT_OF_LINE)];
        assert_eq!(speed(&auto), 0.0);
    }
}
