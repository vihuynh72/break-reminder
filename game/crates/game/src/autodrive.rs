//! A driver for the car, on with `--autodrive` and toggled with P: it steers
//! toward a point ahead on its path, holds the speed limit, slows for bends,
//! and shifts at moderate revs, through the same controls as the keyboard.
//! It follows the route lane by lane (see `track`): over to a lane that goes
//! its way in time, with its blinker on and when there is a gap, or on past
//! where it could not get over, for the route to be planned again. It keeps
//! its distance behind traffic, merges, waits at lights and stop signs, lets
//! by those who go first, and stops for what stands in the road (see
//! `sight`). With no route it drives about, not down a road that only ends
//! while there is another; where one ends it turns round (see `turning`), or
//! hands the car over. At its route's end it stops, clear of every crossing,
//! and hands it over there.

mod sight;
mod track;
#[cfg(test)]
mod trips;
mod turning;

use crate::car::Player;
use crate::ground::WorldGround;
use crate::input::{takes_over, Switches};
use crate::race::Racing;
use crate::route;
use crate::world::parked;
use bevy::{math::DVec3, prelude::*};
use pitstop_map::{
    graph::{ConnId, LaneId, LaneKind, RoadClass, RoadGraph, Turn},
    index::LaneIndex,
};
use pitstop_traffic::Vehicle;
use pitstop_vehicle::{gearbox::Gearbox, input, CarSpec, Controls};
use sight::{Block, Me, Rule, CAR};
use std::collections::HashSet;
use std::f64::consts::TAU;
use track::{class, freeway, Dodge, End, Goes, Guide, Step, Track, SIDEWAYS};
use turning::Turning;

/// Meters of path kept ahead of the car, and seconds of it at speed.
const PLAN: (f64, f64) = (120.0, 8.0);
/// Further than this from its path, the driver starts again from the nearest lane, m.
const LOST: f64 = 8.0;
/// Comfortable braking, m/s².
const BRAKING: f64 = 2.5;
/// Revs to shift up at with a light foot, and to shift down below, rpm.
const UP_RPM: f64 = 1900.0;
const DOWN_RPM: f64 = 1100.0;
/// Seconds of gap kept behind a moving car.
const HEADWAY: f64 = 1.5;
/// Steering past this share of the lock, the driver does not speed up,
const NEAR_LOCK: f64 = 0.6;
/// except up to this crawl, m/s, so a car standing off its path, as one
/// left at the curb does, sets off.
const CRAWL: f64 = 2.0;
/// Meant to stand and slower than this, m/s, it is held on the brake.
const CREEPS: f64 = 1.0;
/// Slower than this for a second, m/s, and than half the speed it should have,
/// something holds the car.
const HELD: f64 = 1.0;
/// Seconds held before it backs up, and for how long it does.
const GIVES_UP: f64 = 6.0;
const BACKING: f64 = 2.0;
/// Seconds between steps.
const DT: f64 = 1.0 / 60.0;
/// Seconds to allow for each lane to change and to spare before the car has
/// to be over (as the route's band does), and the seconds and least meters a
/// change is drawn out over.
const CHANGE: f64 = 5.0;
const DRAWN: (f64, f64) = (3.5, 12.0);
/// Where there is less room it is done in no less than this, m.
const SQUEEZED: f64 = 8.0;
/// A lane that leaves the route is driven to this far before its end, m, so
/// there is room left to get over.
const TO_CHANGE: f64 = 17.0;
/// Seconds from the end of its lane, at least, it drops to a slower lane's pace.
const ENDS: f64 = 8.0;
/// Standing this long before a wall or a post, s, it looks for a way round over
/// a curb, and backs up for so long to have room for it.
const STUCK: f64 = 3.0;
const FOR_ROOM: f64 = 5.0;
/// Its rear axle this near the end of a road, m, the car has come to it; or
/// this near, if something stands in the way there.
const AT_END: f64 = 7.0;
const NEAR_END: f64 = 30.0;
/// It slows down this gently for the end of its route, m/s², and stops no
/// further before it or past it than this, m, if there it stands in nobody's
/// way. It has stopped there within `STOPPED`.
const GENTLY: f64 = 1.5;
const BY_IT: (f64, f64) = (15.0, 60.0);
const STOPPED: f64 = 0.8;
/// Seconds two cars may stand before each other until this one goes on, and
/// for how long it then does.
const STANDOFF: f64 = 8.0;
const BOLD: f64 = 4.0;
/// Standing this long before the end of such a lane, s, it drives on in it.
const PATIENCE: f64 = 25.0;
/// What it minds at the end of a lane that leaves the route, and how long it
/// stands there, s, where it never comes to look for a gap.
const LANES_END: &str = "the lane's end";
const STANDS: f64 = 10.0;

#[derive(Resource, Default)]
pub struct Autodrive {
    pub on: bool,
    track: Option<Track>,
    /// How far along its path the rear axle is.
    s: f64,
    /// The lanes of the route, and whether they are news to the driver.
    guide: Guide,
    led: bool,
    /// Junctions with a choice planned off the route, to vary the turns taken.
    turns: usize,
    /// The lanes from which there is no way on but back.
    no_way_out: Vec<bool>,
    /// Where it stops for the end of its route, once it slows down for it.
    stops: Option<f64>,
    /// Turning round where the road ends.
    turning: Option<Turning>,
    /// It has handed the car over where the road ends, until its driver takes
    /// it.
    pub gave_up: bool,
    /// Where others go first, on the path.
    rules: Vec<Rule>,
    /// What to stop behind, as seen at the last traffic step.
    blocks: Vec<Block>,
    /// The path is clear of walls this far along, and what stands there.
    clear: f64,
    wall: Option<f64>,
    /// Seconds it has stood before that.
    stuck: f64,
    /// The pace for a gap in the next lane, m/s, and seconds waited for one.
    pace: Option<f64>,
    waited: f64,
    /// Seconds stood before the end of a lane that leaves the route.
    ended: f64,
    /// Seconds stood before a car, and seconds left to go on past it.
    stood: f64,
    bold: f64,
    /// The blinker on: whether the right one; and whether it has the car's
    /// blinkers to itself.
    blinker: Option<bool>,
    signals: bool,
    /// Whether the last step asked for a shift.
    shifted: bool,
    /// Seconds something has held the car, and seconds left to back up.
    held: f64,
    back: f64,
    steps: u64,
    /// What sets its speed.
    minds: &'static str,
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

    /// The driver for `graph`, whose dead ends it knows.
    pub fn for_map(on: bool, graph: &RoadGraph) -> Self {
        Self {
            no_way_out: pitstop_traffic::no_way_out(graph),
            ..Self::new(on)
        }
    }

    /// Gives it a route to follow: the lanes of each leg from left to right,
    /// to stop `goal` meters along the last; or none to drive about.
    pub fn follow(&mut self, legs: Vec<Vec<LaneId>>, goal: Option<f64>) {
        (self.guide, self.led) = (Guide { legs, goal }, true);
    }

    /// The lanes of the route it follows; none where it drives about.
    pub fn route(&self) -> HashSet<LaneId> {
        self.guide.legs.iter().flatten().copied().collect()
    }

    /// The lane the driver has the car in and meters along it, once it has a
    /// path and is not between two lanes nor backing up: where a new route is
    /// to begin.
    pub fn place(&self) -> Option<(LaneId, f32)> {
        let drives = self.on && self.back <= 0.0;
        let track = self.track.as_ref().filter(|_| drives)?;
        let k = track.step(self.s);
        let along = self.s - track.line.legs[k].0;
        (along >= 0.0).then_some((track.steps[k].lane, along as f32))
    }

    /// Sets the car's blinkers, and puts them out once it has handed over.
    pub fn signal(&mut self, switches: &mut Switches) {
        if std::mem::replace(&mut self.signals, self.on) || self.on {
            let on = |right| self.on && self.blinker == Some(right);
            (switches.signal_left, switches.signal_right) = (on(false), on(true));
        }
    }

    /// Looks round: at the traffic, the lights and what stands in the road,
    /// for the next step to keep clear of, and for a gap to change lanes in.
    /// `t` is world time, which signals run on.
    pub fn see(
        &mut self,
        player: &Player,
        cars: &[Vehicle],
        world: &WorldGround,
        graph: &RoadGraph,
        t: f64,
    ) {
        self.blocks.clear();
        (self.pace, self.blinker) = (None, None);
        if !self.on {
            return;
        }
        if let Some(turning) = &mut self.turning {
            self.blinker = Some(false);
            if let Some(round) = turning.look(player, cars, world) {
                (self.turning, self.track) = (None, None);
                self.on = round;
                self.gave_up = !round;
            }
            return;
        }
        let Some(track) = &self.track else {
            return;
        };
        let me = Me {
            s: self.s,
            nose: nose(&player.spec),
            length: 2.0 * player.spec.half_extents.y,
            speed: player.now.vel.length(),
            bold: self.bold > 0.0,
            t,
        };
        let at = rear(player);
        // Long enough before a car that is not going its way, it goes on past.
        let stands = me.speed < 0.3 && self.minds == CAR;
        self.stood = if stands { self.stood + DT } else { 0.0 };
        self.bold = if self.stood > STANDOFF {
            BOLD
        } else {
            self.bold - DT
        };
        let far = me.look().max(220.0);
        let cars: Vec<&Vehicle> = cars.iter().filter(|v| v.pos.distance(at) < far).collect();
        sight::cars_ahead(track, &me, &cars, &mut self.blocks);
        self.rules.retain(|r| r.s > me.s - 1.0);
        let rules = self.rules.iter_mut();
        self.blocks
            .extend(rules.filter_map(|r| r.asks(graph, track, &me, &cars, DT)));
        if self.wall.is_none() {
            let from = self.clear.max(me.s + me.nose - 1.0);
            let far = me.s + me.nose + 20.0 + me.speed.powi(2) / BRAKING;
            (self.clear, self.wall) = sight::clear(world, track, (from, far.min(from + 8.0)));
            let round = self.wall.and_then(|s| sight::round(world, track, s, false));
            self.go_round(graph, round.filter(|d| !track.swings(d)));
        } else if self.stuck > STUCK {
            // As at a corner its nose swings over: back a little for room, and
            // a wheel over the curb.
            self.stuck = 0.0;
            let round = self.wall.and_then(|s| sight::round(world, track, s, true));
            self.back = round.map_or(0.0, |_| FOR_ROOM);
            self.go_round(graph, round);
        }
        let Some(track) = &self.track else {
            return;
        };
        let stands = self.wall.is_some() && me.speed < 0.3;
        self.stuck = if stands { self.stuck + DT } else { 0.0 };
        self.blocks.extend(self.wall.map(sight::wall));
        self.stops = self.stops.or_else(|| self.arrives(graph, track, &me));
        let here = |s: &f64| track.step(*s) == track.step(me.s);
        if let Some(s) = self.stops.filter(here) {
            self.blinker = Some(true);
            let there = s - me.s < STOPPED && me.speed < 0.1;
            if there || stands {
                (self.on, self.gave_up) = (false, !there);
                (self.stops, self.guide) = (None, Guide::default());
            }
            return;
        }
        let end = track.length() - me.s;
        let ends = track.end == End::Dead && (end < AT_END || stands && end < NEAR_END);
        if ends && me.speed < 0.3 {
            // With no lane back there is nothing to turn round for.
            let back = track.steps.last().is_some_and(|s| lane_back(graph, s.lane));
            self.turning = back.then(|| Turning::new(player.yaw()));
            (self.on, self.gave_up) = (back, !back);
            return;
        }
        // Whatever keeps it from the lane it needs, it does not stand there if
        // its own leads on.
        let own = track.steps[track.steps.len() - 1].lane;
        let leaves = track.end == End::Leaves && !graph.lanes[own as usize].outgoing.is_empty();
        let ended = leaves && self.minds == LANES_END && me.speed < HELD;
        self.ended = if ended { self.ended + DT } else { 0.0 };
        if self.ended > STANDS {
            return self.leave_route();
        }
        self.blinker = turning(graph, track, &me);
        // Out from the curb, its blinker has the traffic let it in.
        let (off, right) = (at - track.line.at(me.s), track::right_at(&track.line, me.s));
        if self.blinker.is_none() && me.speed < 3.0 && off.dot(right).abs() > 1.2 {
            self.blinker = Some(off.dot(right) < 0.0);
        }
        self.change_lane(graph, &me, at, &cars);
    }

    /// Where to stop for the end of the route, once it is time to slow down for
    /// it: at the place nearest to it that keeps junctions, crosswalks and
    /// driveways clear, or right there if none does.
    fn arrives(&self, graph: &RoadGraph, track: &Track, me: &Me) -> Option<f64> {
        let last = Some(self.guide.legs.len().checked_sub(1)?);
        let k = track.steps.iter().position(|step| step.leg == last)?;
        // It is the middle of the car that comes to stand there.
        let middle = me.nose - me.length / 2.0;
        let goal = track.line.legs[k].0 + self.guide.goal? - middle;
        let from = me.s + me.speed * me.speed / (2.0 * GENTLY);
        if goal - BY_IT.0 > from || track.changing(me.s) {
            return None;
        }
        let ends = if track.end == End::On { 0.0 } else { AT_END };
        let to = track.length() - ends;
        let clear = |s: &f64| {
            let s = s + middle;
            let k = track.step(s);
            let (lane, along) = (track.steps[k].lane, s - track.line.legs[k].0);
            along > 0.0 && !parked::kept_clear(graph, &graph.lanes[lane as usize], along)
        };
        let near = (0..=BY_IT.1 as u32).map(f64::from);
        let mut near = near.flat_map(|d| [goal - d, goal + d]);
        let within = from.max(goal - BY_IT.0)..to;
        let place = near.find(|s| within.contains(s) && clear(s));
        place.or(Some(goal.max(from).min(to)))
    }

    /// Swings the path out round something, and has it looked over again.
    fn go_round(&mut self, graph: &RoadGraph, dodge: Option<Dodge>) {
        if let (Some(dodge), Some(track)) = (dodge, &mut self.track) {
            track.go_round(graph, dodge, self.s);
            (self.clear, self.wall) = (self.s, None);
        }
    }

    /// Changes over to the next lane when the one the car is in soon leaves
    /// the route and there is a gap; without one it signals, and keeps a pace
    /// to find one.
    fn change_lane(&mut self, graph: &RoadGraph, me: &Me, at: DVec3, cars: &[&Vehicle]) {
        let Some(track) = &self.track else {
            return;
        };
        let k = track.step(me.s);
        if track.changing(me.s) {
            self.blinker = self.blinker.or(right_of(graph, track.steps[k].lane, at));
            return;
        }
        let beside = |k: usize| {
            let step = track.steps.get(k)?;
            let leg = step.leg?;
            let lanes = &self.guide.legs[leg];
            let i = lanes.iter().position(|&l| l == step.lane)?;
            let goes = self.guide.goes(graph, leg);
            let better = |m: &usize| goes.get(*m).is_some_and(|g| g.cost < goes[i].cost);
            let m = [i.wrapping_sub(1), i + 1].into_iter().find(better)?;
            Some((k, leg, lanes[m], m > i, goes[i]))
        };
        // In a pocket just ahead that is too short to change lanes in, it does
        // so on the way into it.
        let pocket = |&(k, .., goes): &(usize, usize, LaneId, bool, Goes)| {
            let (start, end) = track.line.legs[k];
            let begins = end - goes.now as f64 * DRAWN.1;
            let runs_on = |c| track::runs_on(graph, c);
            goes.run < end - start + 0.1
                && (begins..start).contains(&(me.s + 2.0))
                && track.steps[k].via.is_some_and(runs_on)
        };
        let here = beside(k).filter(|b| track.reaches(k, me.s) || pocket(b));
        let beside = here.or_else(|| beside(k + 1).filter(pocket));
        let (start, end) = track.line.legs[beside.map_or(k, |b| b.0)];
        // In time, though not before there is a need.
        let soon = beside.filter(|(.., goes)| {
            let need = 1.2 * (goes.now as f64 + 1.0) * CHANGE * me.speed.max(5.0);
            start + goes.run - me.s < need + TO_CHANGE
        });
        let Some((k, leg, lane, right, goes)) = soon else {
            self.waited = 0.0;
            return;
        };
        self.blinker = Some(right);
        self.waited += DT;
        let left = start + goes.run - me.s;
        // Lanes may run on beside each other over a road's joints.
        let on = track.steps.iter().zip(&track.line.legs).skip(k + 1);
        let on = on.take_while(|(step, _)| step.via.is_some_and(|c| track::runs_on(graph, c)));
        let room = on.last().map_or(end, |(_, leg)| leg.1) - me.s;
        // Whether it is here or never.
        let (last, own) = (left < room + 0.1, track.steps[k].lane);
        let leaves = track.end == End::Leaves;
        let room = room.min(left) / goes.now.max(1) as f64;
        let long = (DRAWN.0 * me.speed).max(DRAWN.1).min(room);
        if long < SQUEEZED || long < 1.8 * me.speed {
            // Slow enough to be over before the end.
            self.pace = last.then_some((room / 2.5).max(CRAWL));
        } else {
            let limit = track.cap(me.s, 0.0, BRAKING);
            let first = Step {
                lane,
                leg: Some(leg),
                via: None,
            };
            if let Some(mut next) = sight::beside(graph, first, at, me.s) {
                self.extend(graph, &mut next, me.s + 60.0);
                let share = (1.0 - self.waited / PATIENCE).max(0.25);
                match sight::gap(&next, me, cars, share) {
                    Ok(()) => return self.go_over(graph, next, (me.s, me.s + long)),
                    Err(other) => {
                        // No slower than it takes to be at the end in a while,
                        // nor on a freeway than lets others go by.
                        let least = CRAWL.max((left - TO_CHANGE) / ENDS);
                        let least = least.max(if limit > 20.0 { 0.6 * limit } else { 0.0 });
                        self.pace = Some((0.9 * other).max(least));
                    }
                }
            }
        }
        // One that is only not beside the curb leads there all the same.
        let on = last && leaves && !graph.lanes[own as usize].outgoing.is_empty();
        let late = freeway(graph, own) && left < 1.5 * me.speed + TO_CHANGE;
        let stands = me.speed < HELD && (self.waited > PATIENCE || long < SQUEEZED);
        if on && (late || stands) {
            self.leave_route();
        }
    }

    /// Goes on the way its own lane goes, for the route to be planned again.
    fn leave_route(&mut self) {
        (self.guide, self.waited, self.ended) = (Guide::default(), 0.0, 0.0);
        if let Some(track) = &mut self.track {
            track.steps.iter_mut().for_each(|step| step.leg = None);
            track.end = End::On;
        }
    }

    /// Takes the path in the next lane, over to it between two places along
    /// both.
    fn go_over(&mut self, graph: &RoadGraph, mut next: Track, over: (f64, f64)) {
        if let Some(old) = self.track.take() {
            next.over_from(graph, old, over);
        }
        let first = next.step(over.0) + 1;
        let rules = (first..next.steps.len()).filter_map(|k| Rule::of(graph, &next, k));
        self.rules = rules.collect();
        (self.clear, self.wall, self.waited) = (over.0, None, 0.0);
        (self.track, self.stops) = (Some(next), None);
    }

    /// The controls for this step.
    pub fn drive(&mut self, player: &Player, graph: &RoadGraph, lanes: &LaneIndex) -> Controls {
        let (t, spec) = (&player.now, &player.spec);
        let fwd = (t.rot * DVec3::NEG_Z)
            .with_y(0.0)
            .normalize_or(DVec3::NEG_Z);
        let speed = t.vel.dot(fwd);
        if let Some(turning) = &mut self.turning {
            self.minds = "turning round";
            return turning.controls(speed, t.gear);
        }
        // Pure pursuit steers the rear axle along the path.
        let rear = rear(player);
        self.plan(rear, player.yaw(), speed, graph, lanes);
        let Some(track) = &self.track else {
            return Controls {
                brake: 1.0,
                ..default()
            };
        };

        let reach = (1.0 + 0.6 * speed).clamp(4.0, 20.0);
        let aim = track.line.at(self.s + reach);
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
        if self.back > 0.0 {
            self.back -= DT;
            return Controls {
                // Slowly: it is on its way all the same.
                throttle: if t.gear < 0 && speed > -1.5 { 0.4 } else { 0.0 },
                steer: -steer,
                gear: Some(-1),
                ..default()
            };
        }

        // No faster while the wheel is near the lock, which narrows with
        // speed: accelerating out of a bend would run the car wide.
        let (mut target, what) = self.safe_speed(track, nose(spec), reach);
        if steer.abs() > NEAR_LOCK {
            target = target.min(speed.max(CRAWL));
        }
        // Past the lock it runs wide of the bend until it is slow enough for
        // the wheel to turn that far.
        if wheel.abs() > lock {
            let bend = wheel.abs().tan() / spec.steering.wheelbase;
            target = target.min((SIDEWAYS / bend).sqrt().max(CRAWL));
        }
        let off = rear.with_y(0.0).distance(track.line.at(self.s).with_y(0.0));
        self.minds = what;
        let error = target - speed;
        // Held back, as on a bank beside a wall, it presses harder and harder,
        // then backs up for another go.
        let held = target > 0.5 && speed < (target / 2.0).min(HELD);
        self.held = (self.held + if held { DT } else { -DT }).max(0.0);
        if self.held > GIVES_UP {
            (self.held, self.back) = (0.0, BACKING);
        }
        let push = if error > 0.0 { self.held - 1.0 } else { 0.0 };
        let throttle = if target < 0.5 {
            0.0
        } else {
            ((0.1 + 0.3 * error).clamp(0.0, 0.7) + 0.5 * push.max(0.0)).min(1.0)
        };
        // A car in gear creeps on against a light foot.
        let brake = if target < 0.5 && speed < CREEPS {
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
                "autodrive {:>3} s  {:5.1} mph of {:4.1} for {what}  {:4.0} rpm  gear {}  at {:7.1} {:5.1} {:7.1}  off {off:.2} m",
                self.steps / 60,
                speed / 0.44704,
                target / 0.44704,
                t.rpm,
                t.gear,
                t.pos.x,
                t.pos.y,
                t.pos.z,
            );
        }
        c
    }

    /// Finds the car on its path, starts again from the nearest lane when it
    /// is lost, takes up a new route from the lane it is in, and works the
    /// path out further ahead.
    fn plan(&mut self, at: DVec3, yaw: f64, speed: f64, graph: &RoadGraph, lanes: &LaneIndex) {
        let facing = DVec3::new(-yaw.sin(), 0.0, -yaw.cos());
        let on = self.track.take().filter(|track| {
            let near = track.line.locate(at, self.s - 5.0, self.s + 20.0);
            let Some((s, _)) = near.filter(|n| n.1 < LOST) else {
                return false;
            };
            self.s = s;
            (track.line.at(s + 2.0) - track.line.at(s - 2.0)).dot(facing) > 0.0
        });
        let on = match on {
            Some(track) if self.led => self.lead(graph, track),
            on => on,
        };
        if self.led || on.is_none() {
            self.stops = None;
        }
        self.led = false;
        let mut track = match on {
            Some(track) => track,
            None => {
                let Some((lane, along)) = lanes.nearest(at, yaw) else {
                    return;
                };
                let first = Step {
                    lane,
                    leg: self.guide.find(lane),
                    via: None,
                };
                self.s = along.into();
                self.rules.clear();
                self.blocks.clear();
                (self.clear, self.wall) = (self.s, None);
                Track::new(graph, vec![first], 0.0, self.s)
            }
        };
        let (known, to) = (track.steps.len(), self.s + PLAN.0 + PLAN.1 * speed.max(0.0));
        let dropped = self.extend(graph, &mut track, to);
        let new = known - dropped..track.steps.len();
        self.rules
            .extend(new.filter_map(|k| Rule::of(graph, &track, k)));
        self.track = Some(track);
    }

    /// `track` as far as the lane the car is in, to go on from there by a new
    /// route; none if that lane is not on it.
    fn lead(&mut self, graph: &RoadGraph, mut track: Track) -> Option<Track> {
        let k = track.step(self.s);
        let leg = self.guide.find(track.steps[k].lane);
        if leg.is_none() && !self.guide.legs.is_empty() {
            return None;
        }
        let start = track.line.legs[k].0;
        self.rules.retain(|r| r.s < start + 0.1);
        track.stop_at(graph, k, leg, self.s);
        self.clear = self.clear.min(track.length());
        self.wall.take_if(|w| *w > track.length());
        Some(track)
    }

    /// Works `track` out to `to` meters along. Returns how many of its steps
    /// were dropped behind the car.
    fn extend(&mut self, graph: &RoadGraph, track: &mut Track, to: f64) -> usize {
        let mut dropped = 0;
        while track.end == End::On && track.length() < to {
            let last = track.steps[track.steps.len() - 1];
            match self.next(graph, last) {
                Ok(step) => dropped += track.go_on(graph, step, self.s),
                Err(end) => track.end = end,
            }
        }
        dropped
    }

    /// The way on after `last`, or why there is none.
    fn next(&mut self, graph: &RoadGraph, last: Step) -> Result<Step, End> {
        let legs = &self.guide.legs;
        if let Some(leg) = last.leg.filter(|k| k + 1 < legs.len()) {
            let lane = legs[leg].iter().position(|&l| l == last.lane);
            let on = lane.and_then(|i| self.guide.goes(graph, leg)[i].on);
            let c = on.ok_or(End::Leaves)?;
            if turns_back(graph, c) {
                return Err(End::Dead);
            }
            return Ok(Step {
                lane: graph.connections[c as usize].to,
                leg: Some(leg + 1),
                via: Some(c),
            });
        }
        let c = self.about(graph, last.lane).ok_or(End::Dead)?;
        Ok(Step {
            lane: graph.connections[c as usize].to,
            leg: None,
            via: Some(c),
        })
    }

    /// The connection to take at the end of `lane` with no route: the way due,
    /// of those that do not lead only to a road's end, if there are any.
    fn about(&mut self, graph: &RoadGraph, lane: LaneId) -> Option<ConnId> {
        let outgoing = &graph.lanes[lane as usize].outgoing;
        let on = outgoing.iter().copied().filter(|&c| !turns_back(graph, c));
        let to = |c: ConnId| graph.connections[c as usize].to as usize;
        let leads_on = |&c: &ConnId| !self.no_way_out.get(to(c)).is_some_and(|&n| n);
        let mut ways: Vec<ConnId> = on.clone().filter(leads_on).collect();
        if ways.is_empty() {
            ways = on.collect();
        }
        // Straight on, right and left in turn, where each is to be had.
        let turn = |c: ConnId| graph.connections[c as usize].turn;
        let due: Vec<ConnId> = [Turn::Straight, Turn::Right, Turn::Left]
            .into_iter()
            .filter_map(|t| ways.iter().copied().find(|&c| turn(c) == t))
            .collect();
        let n = due.len();
        let way = due.get(self.turns % n.max(1)).or(ways.first()).copied();
        // Only junctions with a choice of direction count, so the turns stay
        // varied where the map splits a road without one.
        self.turns += usize::from(n > 1);
        way
    }

    /// The speed to drive at now, and what sets it: the limit, less what lets
    /// the car slow in time for each bend ahead, which it steers into `reach`
    /// meters before, for the end of its path, and to stop behind what is in
    /// the way, its bumper `nose` meters ahead of the rear axle.
    fn safe_speed(&self, track: &Track, nose: f64, reach: f64) -> (f64, &'static str) {
        let end = track.stop(TO_CHANGE, DRAWN.1).map(|s| {
            let room = (s - self.s).max(0.0);
            ((2.0 * BRAKING * room).sqrt(), LANES_END)
        });
        let stop = self.stops.map(|s| {
            let room = (s - self.s).max(0.0);
            ((2.0 * GENTLY * room).sqrt(), "the route's end")
        });
        let keeps = self.blocks.iter();
        let keeps = keeps.map(|b| (b.keeps(self.s + nose), b.what));
        let pace = self.pace.map(|v| (v, "a gap"));
        let road = (track.cap(self.s, reach, BRAKING), "the road");
        let least = |a: (f64, _), b: (f64, _)| if b.0 < a.0 { b } else { a };
        keeps.chain(pace).chain(end).chain(stop).fold(road, least)
    }
}

/// Whether a connection turns a car round on the spot where a road ends, for
/// which there is no room.
fn turns_back(graph: &RoadGraph, c: ConnId) -> bool {
    let conn = &graph.connections[c as usize];
    let node = &graph.nodes[conn.node as usize];
    conn.turn == Turn::UTurn && node.segments.len() == 1
}

/// Whether a lane of the same road runs back the other way.
fn lane_back(graph: &RoadGraph, lane: LaneId) -> bool {
    let lane = &graph.lanes[lane as usize];
    let segment = &graph.segments[lane.segment as usize];
    let back = if lane.forward {
        &segment.lanes_back
    } else {
        &segment.lanes_fwd
    };
    let drive = |&l: &LaneId| graph.lanes[l as usize].kind == LaneKind::Drive;
    back.iter().any(drive)
}

/// The blinker for the next turn, or for the way into the traffic at a merge:
/// whether the right one.
fn turning(graph: &RoadGraph, track: &Track, me: &Me) -> Option<bool> {
    let near = me.s + me.nose + (3.5 * me.speed).max(30.0);
    let ways = track.steps.iter().zip(&track.line.legs);
    // One it is still on its way through counts, too.
    let ways = ways.filter_map(|(step, leg)| Some((leg.0, step.via?)));
    let ways = ways.map(|(s, c)| (s, &graph.connections[c as usize]));
    ways.filter(|w| w.0 > me.s)
        .take_while(|(s, conn)| s - f64::from(conn.length) < near)
        .find_map(|(_, conn)| match conn.turn {
            Turn::Left | Turn::UTurn => Some(false),
            Turn::Right => Some(true),
            Turn::Straight => {
                let joins = class(graph, conn.from) == RoadClass::Ramp
                    && class(graph, conn.to) == RoadClass::Motorway;
                let others = route::into(graph, conn.to);
                let mut others = others.map(|o| graph.connections[o as usize].from);
                let other = others.find(|&l| joins && l != conn.from)?;
                let (at, _) = route::at(&graph.lanes[conn.from as usize].path, f64::INFINITY);
                right_of(graph, other, at)
            }
        })
}

/// Whether `lane` passes `at` on the right.
fn right_of(graph: &RoadGraph, lane: LaneId, at: DVec3) -> Option<bool> {
    let far = |w: &&[DVec3]| at.distance(w[0].midpoint(w[1]));
    let path = &graph.lanes[lane as usize].path;
    let near = path.windows(2).min_by(|v, w| far(v).total_cmp(&far(w)))?;
    let dir = near[1] - near[0];
    Some((near[0] - at).dot(DVec3::new(-dir.z, 0.0, dir.x)) > 0.0)
}

/// P lets the car drive itself and takes over again, as does any key that
/// drives, but for those that work the menu while the drive is paused.
pub fn toggle(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time<Virtual>>,
    racing: Res<Racing>,
    mut auto: ResMut<Autodrive>,
) {
    if !racing.rules().roam {
        // Races and chases are the player's to drive.
        if auto.on {
            (auto.on, auto.gave_up, auto.turning) = (false, false, None);
        }
    } else if keys.just_pressed(KeyCode::KeyP) {
        auto.on = !auto.on;
        (auto.gave_up, auto.turning) = (false, None);
    } else if !time.is_paused() && takes_over(&keys) {
        (auto.on, auto.gave_up, auto.turning) = (false, false, None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pitstop_map::graph::Connection;

    #[test]
    fn a_key_that_drives_takes_over_but_one_held_or_in_the_menu_does_not() {
        let mut app = App::new();
        app.init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Time<Virtual>>()
            .init_resource::<Racing>()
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

    /// A road of two lanes east, 3.6 m apart, in three stretches of 200 m,
    /// from which only the right one, further south, leads on at the end.
    fn fork() -> RoadGraph {
        let mut graph = pitstop_map::fixtures::grid_city(1);
        let (lane, segment) = (graph.lanes[0].clone(), graph.segments[0].clone());
        (graph.lanes, graph.segments, graph.connections) = (vec![], vec![], vec![]);
        graph.nodes.truncate(1);
        let mut node = graph.nodes[0].clone();
        node.control = pitstop_map::graph::Control::None;
        node.segments = vec![];
        graph.nodes = vec![node; 4];
        for k in 0..3u32 {
            let x = f64::from(k) * 200.0 - 300.0;
            for (index, z) in [0.0, 3.6].into_iter().enumerate() {
                let id = graph.lanes.len() as LaneId;
                // The left one ends with the second stretch.
                let on = k < 2 && (k == 0 || index == 1);
                let mut own = lane.clone();
                own.path = vec![DVec3::new(x, 0.0, z), DVec3::new(x + 200.0, 0.0, z)];
                (own.segment, own.length, own.outgoing) = (k, 200.0, vec![]);
                if on {
                    own.outgoing.push(graph.connections.len() as ConnId);
                    let end = own.path[1];
                    graph.connections.push(Connection {
                        from: id,
                        to: id + 2,
                        node: k + 1,
                        turn: Turn::Straight,
                        path: vec![end, end + DVec3::X * 0.01],
                        length: 0.01,
                        yields_to: vec![],
                        stop: false,
                    });
                }
                graph.lanes.push(own);
            }
            let mut own = segment.clone();
            (own.from, own.to, own.class) = (k, k + 1, RoadClass::Motorway);
            (own.lanes_fwd, own.lanes_back) = (vec![2 * k, 2 * k + 1], vec![]);
            (own.speed_limit, own.width, own.oneway) = (20.0, 12.0, true);
            own.centerline = vec![DVec3::new(x, 0.0, 1.8), DVec3::new(x + 200.0, 0.0, 1.8)];
            graph.segments.push(own);
            graph.nodes[k as usize].segments.push(k);
            graph.nodes[k as usize + 1].segments.push(k);
        }
        graph
    }

    fn legs() -> Vec<Vec<LaneId>> {
        vec![vec![0, 1], vec![2, 3], vec![4, 5]]
    }

    #[test]
    fn a_lane_is_worth_as_much_as_it_goes_the_routes_way() {
        let graph = fork();
        let guide = |goal| Guide { legs: legs(), goal };
        let goes = guide(None).goes(&graph, 0);
        assert_eq!((goes[0].cost, goes[1].cost), (1, 0));
        // The left one leads on, but only to the end of the second stretch.
        assert!(goes[0].on.is_some() && (goes[0].run - 400.0).abs() < 0.1);
        assert!(goes[1].run > 1e6);
        let goes = guide(None).goes(&graph, 1);
        assert!(goes[0].on.is_none() && goes[1].on.is_some());
        // To stop, the one beside the curb is the better one.
        let goes = guide(Some(80.0)).goes(&graph, 2);
        assert_eq!((goes[0].cost, goes[1].cost), (1, 0));
    }

    /// Drives down `fork` from its left lane with `cars` about, each at its
    /// speed east, for `seconds`: where the car was and its blinkers, step by
    /// step.
    fn down_the_fork(cars: impl Fn(f64) -> Vec<Vehicle>, seconds: f64) -> Vec<(DVec3, Switches)> {
        let graph = std::sync::Arc::new(fork());
        let lanes = LaneIndex::new(&graph);
        let world = WorldGround::level(graph.clone());
        let mut player = Player::new(DVec3::X * -290.0, route::yaw_of(DVec3::X));
        player.arrived = true;
        player.assists.auto_shift = true;
        let mut auto = Autodrive::new(true);
        auto.follow(legs(), None);
        let (mut run, mut switches) = (Vec::new(), Switches::default());
        for k in 0..(seconds / DT) as usize {
            let mut controls = auto.drive(&player, &graph, &lanes);
            (controls.shift_up, controls.shift_down) = (false, false);
            player.step(DT, controls, &world, &lanes, &graph);
            auto.see(&player, &cars(k as f64 * DT), &world, &graph, k as f64 * DT);
            auto.signal(&mut switches);
            run.push((player.now.pos, switches));
        }
        run
    }

    /// Cars as the traffic has them, one at each place, all at `speed`.
    fn cars_at(places: &[DVec3], speed: f64) -> Vec<Vehicle> {
        use pitstop_traffic::{PlayerObs, TrafficConfig, TrafficSim};
        // One of the simulation's own to copy, as only it makes them.
        thread_local!(static CAR: Vehicle = {
            let graph = std::sync::Arc::new(pitstop_map::fixtures::grid_city(3));
            let mut sim = TrafficSim::new(graph, TrafficConfig::default());
            let me = PlayerObs::default();
            (0..600).for_each(|k| _ = sim.step(DT, f64::from(k) * DT, 14.0, &me));
            sim.vehicles()[0].clone()
        });
        let at = |&pos: &DVec3| {
            let mut car = CAR.with(Clone::clone);
            (car.pos, car.yaw, car.speed) = (pos, route::yaw_of(DVec3::X), speed);
            car
        };
        places.iter().map(at).collect()
    }

    #[test]
    fn changes_lanes_in_time_with_its_blinker_on() {
        let run = down_the_fork(|_| Vec::new(), 45.0);
        let over = run.iter().position(|r| r.0.z > 1.8).expect("it is over");
        assert!(run[over].0.x < 60.0, "over at {}", run[over].0);
        assert!(run[over].1.signal_right && !run[over].1.signal_left);
        // Signalled for a second at least before it moves, and not after.
        let on = run.iter().position(|r| r.1.signal_right).unwrap();
        assert!(run[on].0.z < 0.3, "{}", run[on].0);
        let (end, after) = run[run.len() - 1];
        assert!(end.x > 150.0 && (end.z - 3.6).abs() < 0.3, "at {end}");
        assert!(!after.signal_right);
        // Never sharply.
        let step = |w: &[(DVec3, Switches)]| (w[1].0.z - w[0].0.z).abs() / DT;
        assert!(run.windows(2).map(step).fold(0.0, f64::max) < 2.5);
    }

    #[test]
    fn waits_for_a_gap_before_the_end_of_its_lane() {
        // The next lane is full of cars standing, until they drive on.
        let line: Vec<DVec3> = (0..60)
            .map(|k| DVec3::new(-300.0 + 7.0 * f64::from(k), 0.0, 3.6))
            .collect();
        let queue = cars_at(&line, 0.0);
        let cars = |t: f64| {
            let mut queue = queue.clone();
            // They go in a minute.
            queue.retain(|_| t < 60.0);
            queue
        };
        let run = down_the_fork(cars, 62.0);
        let at = |t: f64| run[(t / DT) as usize].0;
        assert!(at(59.0).z < 0.4 && at(59.0).x < 95.0, "{}", at(59.0));
        assert!((at(58.0).x - at(59.0).x).abs() < 0.3, "it stands");
        assert!(run[(59.0 / DT) as usize].1.signal_right);
    }

    #[test]
    fn drives_on_in_its_lane_when_it_cannot_get_over() {
        // The middle stretch is a pocket of 7 m behind a junction, come to in
        // its left lane. The route goes on from the right one.
        let mut graph = fork();
        let on = graph.connections[1].clone();
        graph.connections.push(Connection {
            from: 2,
            to: 4,
            node: 2,
            ..on
        });
        graph.lanes[2].outgoing = vec![graph.connections.len() as ConnId - 1];
        for lane in 2..6 {
            let own = &mut graph.lanes[lane];
            let (from, to) = if lane < 4 {
                (-100.0, -93.0)
            } else {
                (-93.0, 107.0)
            };
            (own.path[0].x, own.path[1].x, own.length) = (from, to, (to - from) as f32);
        }
        for c in &mut graph.connections {
            let end = graph.lanes[c.from as usize].path[1];
            c.path = vec![end, end + DVec3::X * 0.01];
        }
        // A freeway's lanes would run on through it.
        graph
            .segments
            .iter_mut()
            .for_each(|s| s.class = RoadClass::Arterial);
        graph.nodes[1].segments.push(2);
        let graph = std::sync::Arc::new(graph);
        let lanes = LaneIndex::new(&graph);
        let world = WorldGround::level(graph.clone());
        let mut player = Player::new(DVec3::X * -290.0, route::yaw_of(DVec3::X));
        (player.arrived, player.assists.auto_shift) = (true, true);
        let mut auto = Autodrive::new(true);
        auto.follow(vec![vec![0], vec![2, 3], vec![5]], None);
        let mut stood = 0.0;
        for k in 0..60 * 60 {
            let mut controls = auto.drive(&player, &graph, &lanes);
            (controls.shift_up, controls.shift_down) = (false, false);
            player.step(DT, controls, &world, &lanes, &graph);
            auto.see(&player, &[], &world, &graph, f64::from(k) * DT);
            let stands = player.now.speed < 0.3 && player.now.pos.x > -200.0;
            stood += if stands { DT } else { 0.0 };
            if player.now.pos.x > 0.0 {
                break;
            }
        }
        assert!(player.now.pos.x > 0.0, "it stands at {}", player.now.pos);
        // Not at once, which is for the lane changes it does come to look at.
        assert!((STANDS - 1.0..STANDS + 3.0).contains(&stood), "{stood} s");
    }

    /// Drives down `graph`, a `fork`, from its left lane to stop `goal` meters
    /// along the second stretch: where the car is when it is handed over.
    fn stops_down(graph: RoadGraph, goal: f64) -> DVec3 {
        let graph = std::sync::Arc::new(graph);
        let lanes = LaneIndex::new(&graph);
        let world = WorldGround::level(graph.clone());
        let mut player = Player::new(DVec3::X * -290.0, route::yaw_of(DVec3::X));
        (player.arrived, player.assists.auto_shift) = (true, true);
        let mut auto = Autodrive::new(true);
        auto.follow(vec![vec![0, 1], vec![2, 3]], Some(goal));
        let (mut switches, mut signalled) = (Switches::default(), false);
        for k in 0..60 * 90 {
            if !auto.on {
                break;
            }
            let mut controls = auto.drive(&player, &graph, &lanes);
            (controls.shift_up, controls.shift_down) = (false, false);
            player.step(DT, controls, &world, &lanes, &graph);
            auto.see(&player, &[], &world, &graph, f64::from(k) * DT);
            // As they were until it was handed over.
            signalled = switches.signal_right;
            auto.signal(&mut switches);
        }
        let at = player.now.pos;
        assert!(!auto.on && !auto.gave_up, "it goes on at {at}");
        assert!(player.now.speed < 0.1 && signalled && !switches.signal_right);
        at
    }

    #[test]
    fn stops_by_the_curb_where_its_route_ends_and_hands_over() {
        let at = stops_down(fork(), 150.0);
        assert!(
            (at.x - 50.0).abs() < 1.5 && (at.z - 3.6).abs() < 0.3,
            "{at}"
        );
    }

    #[test]
    fn stops_clear_of_junctions_and_driveways() {
        // The route ends in the junction after the stretch, at 100 m.
        let at = stops_down(fork(), 200.0);
        assert!((90.0..94.5).contains(&at.x), "{at}");
        // And before a driveway.
        let mut graph = fork();
        graph.driveways.push(pitstop_map::graph::Driveway {
            from: DVec3::new(50.0, 0.0, 6.0),
            to: DVec3::new(50.0, 0.0, 12.0),
            width: 6.0,
        });
        let at = stops_down(graph, 150.0);
        assert!(
            (at.x - 50.0).abs() > 5.0 && (at.x - 50.0).abs() < 15.0,
            "{at}"
        );
    }

    #[test]
    fn slows_to_keep_its_distance_and_stops_behind_what_stands() {
        // The bumper 4 m ahead of the rear axle.
        let block = |s, speed| Block {
            s,
            speed,
            back: 4.0,
            what: "a car",
        };
        // One at 10 m/s 60 m ahead lets it close up; at 20 m it drops back.
        assert!(block(60.0, 10.0).keeps(4.0) > 13.0);
        assert!(block(20.0, 10.0).keeps(4.0) < 10.0);
        // It stops behind a car standing right ahead.
        assert_eq!(block(8.0, 0.0).keeps(4.0), 0.0);
    }

    #[test]
    fn drives_about_but_not_into_a_road_that_only_ends() {
        // Every way out of the first junction but the one to the right comes to
        // where the road ends, and there is nothing for it but to turn back.
        let mut graph = pitstop_map::fixtures::grid_city(3);
        let lanes = 0..graph.lanes.len() as LaneId;
        let turns = |graph: &RoadGraph, l: LaneId, turn: Turn| {
            let mut ways = graph.lanes[l as usize].outgoing.iter().copied();
            ways.find(|&c| graph.connections[c as usize].turn == turn)
        };
        let all = |&l: &LaneId| {
            let ways = [Turn::Straight, Turn::Right, Turn::Left];
            ways.iter().all(|&t| turns(&graph, l, t).is_some())
        };
        let lane = { lanes }.find(all).expect("a junction with every way open");
        let ends = [Turn::Straight, Turn::Left].map(|t| {
            let way = turns(&graph, lane, t).unwrap();
            graph.connections[way as usize].to
        });
        for l in ends {
            let first = graph.lanes[l as usize].outgoing[0];
            graph.connections[first as usize].turn = Turn::UTurn;
            graph.lanes[l as usize].outgoing = vec![first];
        }
        let mut auto = Autodrive::for_map(true, &graph);
        assert!(ends.iter().all(|&l| auto.no_way_out[l as usize]));
        assert!(!pitstop_traffic::dead_ends(&graph)[ends[0] as usize]);
        let right = turns(&graph, lane, Turn::Right);
        assert!((0..6).all(|_| auto.about(&graph, lane) == right));
        // Where every way only ends, one of them has to do.
        auto.no_way_out.fill(true);
        assert!(auto.about(&graph, lane).is_some());
    }

    /// Drives down `fork`, its road `wide`, from its left lane with a house in
    /// the road, 90 m on and as far to the right as `side`: where its front and
    /// its middle end up after `seconds`, and whether it touched the house.
    fn past_a_house(side: f64, wide: f32, seconds: f64) -> (f64, DVec3, bool) {
        use bevy::math::DVec2;
        use pitstop_map::tile::{Building, HeightGrid, Tile};
        let mut graph = fork();
        graph.segments.iter_mut().for_each(|s| s.width = wide);
        let graph = std::sync::Arc::new(graph);
        let lanes = LaneIndex::new(&graph);
        let mut world = WorldGround::level(graph.clone());
        for tz in [-1, 0] {
            let corners = [
                (-200.0, -8.0),
                (-190.0, -8.0),
                (-190.0, side),
                (-200.0, side),
            ];
            world.add(&Tile {
                tx: -1,
                tz,
                terrain: HeightGrid {
                    n: 2,
                    cell: 512.0,
                    heights: vec![0.0; 4],
                },
                buildings: vec![Building {
                    footprint: corners.map(|(x, z)| DVec2::new(x, z)).to_vec(),
                    base_y: 0.0,
                    height: 5.0,
                    kind: Default::default(),
                    name: None,
                }],
                trees: vec![],
                lights: vec![],
                areas: vec![],
                rails: vec![],
            });
        }
        let mut player = Player::new(DVec3::X * -290.0, route::yaw_of(DVec3::X));
        player.arrived = true;
        player.assists.auto_shift = true;
        let (mut auto, mut touched) = (Autodrive::new(true), false);
        for k in 0..(seconds / DT) as u32 {
            let mut controls = auto.drive(&player, &graph, &lanes);
            (controls.shift_up, controls.shift_down) = (false, false);
            let mut free = player.car.clone();
            free.step(DT, &controls, &player.assists, &world.ground);
            player.step(DT, controls, &world, &lanes, &graph);
            touched |= free.telemetry().pos.distance(player.now.pos) > 1e-6;
            auto.see(&player, &[], &world, &graph, f64::from(k) * DT);
        }
        let front = rear(&player).x + nose(&player.spec);
        (front, player.now.pos, touched)
    }

    #[test]
    fn stops_before_what_stands_across_the_road_and_goes_round_what_leaves_room() {
        let (front, _, touched) = past_a_house(12.0, 12.0, 30.0);
        assert!((-206.0..-200.5).contains(&front), "its front at {front}");
        assert!(!touched);
        // Room for the car between the house and the far side of the road.
        let (_, at, touched) = past_a_house(0.5, 12.0, 14.0);
        assert!(at.x > -170.0 && !touched, "at {at}, touched {touched}");
        assert!(at.z.abs() < 0.2, "back in its lane: {at}");
        // Past one that leaves none on the paving it goes over the side, slowly.
        let (_, at, touched) = past_a_house(1.8, 3.0, 40.0);
        assert!(at.x > -170.0 && !touched, "at {at}, touched {touched}");
    }
}
