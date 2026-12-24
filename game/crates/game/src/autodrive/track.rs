//! The path the self-driving car steers along: lane after lane down its
//! route, and across to the next lane where it changes over; and which lanes
//! go the route's way for how long.

use crate::route::{self, Line};
use bevy::math::DVec3;
use pitstop_map::graph::{ConnId, Connection, Control, LaneId, RoadClass, RoadGraph, SegId, Turn};

/// Points of the path lie no further apart than this, m.
const SPACING: f64 = 4.0;
/// Lanes that run on with a step to the side are eased into one another over
/// this long either way, m, on a freeway and on a street.
const EASE: (f64, f64) = (40.0, 15.0);
/// The middle of the car's nose is this far ahead of its rear axle, m.
pub(super) const NOSE: f64 = 3.2;
/// The path swings out to go round something, and back, over this long, m.
const SWING: f64 = 12.0;
/// The path is kept this far behind the car, m.
const KEPT: f64 = 60.0;
/// A joint that shifts a car by this many lanes is a lane change, and is
/// taken only where no other leads on.
const SLIP: f64 = 1.5;
const LANE: f64 = 3.6;
/// Lane changes are looked for this far down the route, m.
const FAR: f64 = 1_500.0;
/// The road each lane change takes at least, m; where there is less, it
/// counts as this many more.
const CHANGING: f64 = 10.0;
const HARD: usize = 10;
/// The sideways acceleration that is comfortable in a bend, m/s².
pub(super) const SIDEWAYS: f64 = 2.5;
/// Over this much of a ramp after an exit a car slows to its limit, and over
/// this much before a merge it gains speed, m, this hard, m/s².
const SLOWING: f64 = 120.0;
const GAINING: f64 = 200.0;
const PACE: f64 = 1.5;

/// From 0 to 1 as `t` goes from 0 to 1, level at both ends.
fn smooth(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub(super) fn class(graph: &RoadGraph, lane: LaneId) -> RoadClass {
    graph.segments[graph.lanes[lane as usize].segment as usize].class
}

pub(super) fn freeway(graph: &RoadGraph, lane: LaneId) -> bool {
    matches!(class(graph, lane), RoadClass::Motorway | RoadClass::Ramp)
}

/// Whether cars run on through a connection from freeway to freeway, with no
/// line to stop at.
pub(super) fn open(graph: &RoadGraph, c: ConnId) -> bool {
    let conn = &graph.connections[c as usize];
    let node = &graph.nodes[conn.node as usize];
    let fast = |&s: &SegId| {
        let class = graph.segments[s as usize].class;
        matches!(class, RoadClass::Motorway | RoadClass::Ramp)
    };
    node.control == Control::None && !conn.stop && node.segments.iter().all(fast)
}

/// Whether a road's lanes only run on through a connection, with no crossing
/// there and no line to stop at.
pub(super) fn runs_on(graph: &RoadGraph, c: ConnId) -> bool {
    let conn = &graph.connections[c as usize];
    let node = &graph.nodes[conn.node as usize];
    let split = node.control == Control::None && !conn.stop && node.segments.len() == 2;
    open(graph, c) || split && conn.turn == Turn::Straight
}

/// How far to the side a connection moves a car, against the way the road
/// itself bends there.
fn aside(graph: &RoadGraph, c: ConnId) -> DVec3 {
    let conn = &graph.connections[c as usize];
    let (a, from) = route::at(&graph.lanes[conn.from as usize].path, f64::INFINITY);
    let (b, to) = route::at(&graph.lanes[conn.to as usize].path, 0.0);
    let dir = (from + to).with_y(0.0).normalize_or_zero();
    let by = (b - a).with_y(0.0);
    by - dir * by.dot(dir)
}

/// The lanes of a route, leg by leg, each leg's from left to right, and how
/// far along the last it ends, m, if the car is to stop there.
#[derive(Default)]
pub(super) struct Guide {
    pub legs: Vec<Vec<LaneId>>,
    pub goal: Option<f64>,
}

/// Where a lane of the route leads without leaving it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Goes {
    /// The connection to take at its end; none where it leaves the route.
    pub on: Option<ConnId>,
    /// Lane changes still to make from it, those there is hardly room for
    /// counting as more, and how many to make before it leaves the route.
    pub cost: usize,
    pub now: usize,
    /// Meters from its start to where the car must have left it by, driven on
    /// in as long as it goes.
    pub run: f64,
}

impl Guide {
    /// The leg `lane` is in, of the first few, as a route may come back to the
    /// road it starts on.
    pub fn find(&self, lane: LaneId) -> Option<usize> {
        self.legs.iter().take(4).position(|l| l.contains(&lane))
    }

    /// Where each lane of leg `k` leads.
    pub fn goes(&self, graph: &RoadGraph, k: usize) -> Vec<Goes> {
        let legs = &self.legs;
        let length = |l: LaneId| f64::from(graph.lanes[l as usize].length);
        let (mut last, mut far) = (k, 0.0);
        while last + 1 < legs.len() && far < FAR {
            far += length(legs[last][0]);
            last += 1;
        }
        let end = Goes {
            on: None,
            cost: 0,
            now: 0,
            run: f64::INFINITY,
        };
        let mut next = vec![end; legs[last].len()];
        // To stop, it is to be in the lane beside the curb by then.
        if let Some(goal) = self.goal.filter(|_| last + 1 == legs.len()) {
            for (goes, over) in next.iter_mut().rev().zip(0..).skip(1) {
                (goes.cost, goes.now, goes.run) = (over, over, goal);
            }
        }
        for k in (k..last).rev() {
            let lanes = &legs[k];
            let ways = self.ways(graph, k);
            // On in each lane, by the way from which there is the least to do.
            let through: Vec<Option<Goes>> = (0..lanes.len())
                .map(|i| {
                    let ways = ways.iter().filter(|w| w.from == i);
                    let best = ways.min_by(|a, b| {
                        let (x, y) = (&next[a.to], &next[b.to]);
                        let far = y.run.total_cmp(&x.run);
                        x.cost
                            .cmp(&y.cost)
                            .then(far)
                            .then(a.slip.total_cmp(&b.slip))
                    })?;
                    let on = f64::from(graph.connections[best.by as usize].length);
                    Some(Goes {
                        on: Some(best.by),
                        run: length(lanes[i]) + on + next[best.to].run,
                        ..next[best.to]
                    })
                })
                .collect();
            next = (0..lanes.len())
                .map(|i| {
                    let over = |m: usize| {
                        let (goes, by) = (through[m]?, m.abs_diff(i));
                        let room = by as f64 * CHANGING < length(lanes[i]);
                        let hard = if room { 0 } else { HARD };
                        Some((goes.cost + by + hard, by))
                    };
                    let least = (0..lanes.len()).filter_map(over).min();
                    let (cost, by) = least.unwrap_or_default();
                    let on = through[i];
                    Goes {
                        on: on.and_then(|t| t.on),
                        cost,
                        now: on.map_or(by, |t| t.now),
                        run: on.map_or(length(lanes[i]), |t| t.run),
                    }
                })
                .collect();
        }
        next
    }

    /// The ways from the lanes of leg `k` onto the next, but for those that cut
    /// across other lanes where some do not.
    fn ways(&self, graph: &RoadGraph, k: usize) -> Vec<Way> {
        let (lanes, next) = (&self.legs[k], &self.legs[k + 1]);
        let mut ways = Vec::new();
        for (from, &l) in lanes.iter().enumerate() {
            for &by in &graph.lanes[l as usize].outgoing {
                let conn = &graph.connections[by as usize];
                let slip = match conn.turn {
                    Turn::Straight => aside(graph, by).length() / LANE,
                    _ => 0.0,
                };
                let to = next.iter().position(|&x| x == conn.to);
                ways.extend(to.map(|to| Way { from, by, to, slip }));
            }
        }
        if ways.iter().any(|w: &Way| w.slip < SLIP) {
            ways.retain(|w| w.slip < SLIP);
        }
        ways
    }
}

/// A way from a lane of one leg to a lane of the next, by their places among
/// the leg's, and how many lanes it moves a car to the side.
struct Way {
    from: usize,
    by: ConnId,
    to: usize,
    slip: f64,
}

/// A lane of the path, the leg of the route it is in, and the way into it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Step {
    pub lane: LaneId,
    pub leg: Option<usize>,
    pub via: Option<ConnId>,
}

/// What the end of the path is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(super) enum End {
    /// Only as far as it is worked out.
    #[default]
    On,
    /// The road ends there.
    Dead,
    /// The lane leaves the route there: it has to be left before.
    Leaves,
}

/// The path, over from `old` to its own lanes between two places along it.
struct Over {
    old: Line,
    from: f64,
    to: f64,
}

/// Out of the way of something between two places along the path, this far to
/// the right.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Dodge {
    pub from: f64,
    pub to: f64,
    pub by: f64,
}

/// The path along `steps`. Its legs are where each one's lane starts and
/// ends, in meters along it.
#[derive(Default)]
pub(super) struct Track {
    pub steps: Vec<Step>,
    pub line: Line,
    /// Where the car's nose goes, `NOSE` ahead of the rear axle on the path at
    /// as many meters along: wide of it in a turn.
    pub front: Line,
    /// Its first lane is drawn from this far before it starts, m.
    lead: f64,
    /// The highest speed at each point, for the limit and for the bend there.
    caps: Vec<f64>,
    over: Option<Over>,
    dodges: Vec<Dodge>,
    pub end: End,
}

impl Track {
    /// Along `steps`, the first of whose lanes starts `start` meters along, or
    /// goes on straight back from there to `at`. Nothing of it further back
    /// than `KEPT` from `at` is drawn.
    pub fn new(graph: &RoadGraph, steps: Vec<Step>, start: f64, at: f64) -> Self {
        let mut track = Track {
            steps,
            lead: (start - at).max(0.0),
            ..Self::default()
        };
        track.draw(graph, start, at);
        track
    }

    /// Goes on along `step`, too. Returns how many steps it dropped behind `at`.
    pub fn go_on(&mut self, graph: &RoadGraph, step: Step, at: f64) -> usize {
        self.steps.push(step);
        let steps = self.steps.len();
        self.redraw(graph, at);
        steps - self.steps.len()
    }

    /// Goes only as far as step `k`, which is in `leg` of the route now.
    pub fn stop_at(&mut self, graph: &RoadGraph, k: usize, leg: Option<usize>, at: f64) {
        self.steps.drain(k + 1..);
        self.steps.iter_mut().for_each(|step| step.leg = None);
        (self.steps[k].leg, self.end) = (leg, End::On);
        self.redraw(graph, at);
    }

    /// Draws it again after its steps have changed, dropping those left behind
    /// `at`.
    fn redraw(&mut self, graph: &RoadGraph, at: f64) {
        let past = (self.line.legs.iter())
            .take(self.steps.len().min(self.line.legs.len()) - 1)
            .take_while(|l| l.1 < at - KEPT)
            .count();
        let start = self.line.legs[past].0;
        self.steps.drain(..past);
        self.lead = if past > 0 { 0.0 } else { self.lead };
        self.over.take_if(|o| o.to < at);
        self.draw(graph, start, at);
    }

    fn draw(&mut self, graph: &RoadGraph, start: f64, at: f64) {
        self.line = Line::default();
        let (mut limits, steps) = (Vec::new(), self.steps.clone());
        // How a joint is eased: how far to the side, and over how long.
        let eased = |k: usize| {
            let step = steps.get(k)?;
            let (c, before) = (step.via?, steps.get(k.checked_sub(1)?)?);
            let by = aside(graph, c);
            let conn = &graph.connections[c as usize];
            let short = f64::from(conn.length) < 2.0 * by.length() + 5.0;
            let len = |l: LaneId| f64::from(graph.lanes[l as usize].length);
            let ease = if open(graph, c) { EASE.0 } else { EASE.1 };
            let reach = ease.min(len(before.lane) / 2.0).min(len(step.lane) / 2.0);
            (runs_on(graph, c) && short).then_some((by, reach))
        };
        let mut s = start;
        for (k, &Step { lane, via, .. }) in steps.iter().enumerate() {
            let l = &graph.lanes[lane as usize];
            let limit = f64::from(graph.segments[l.segment as usize].speed_limit);
            let (into, out) = (eased(k), eased(k + 1));
            if let Some(c) = via.filter(|_| k > 0) {
                let conn = &graph.connections[c as usize];
                let length = f64::from(conn.length);
                if into.is_none() {
                    let n = (length / 1.5).ceil().max(1.0) as usize;
                    for i in 0..=n {
                        let x = length * i as f64 / n as f64;
                        self.push(route::at(&conn.path, x).0, s + x, at, limit, &mut limits);
                    }
                }
                s += length;
            }
            let length = f64::from(l.length);
            let shift = |x: f64| {
                let mut by = DVec3::ZERO;
                if let Some((d, reach)) = into {
                    by += d * (smooth((x + reach) / (2.0 * reach)) - 1.0);
                }
                if let Some((d, reach)) = out {
                    by += d * smooth((x - length + reach) / (2.0 * reach));
                }
                by
            };
            let (first, dir) = route::at(&l.path, 0.0);
            for k in (1..=(self.lead / SPACING).ceil() as u32)
                .rev()
                .filter(|_| k == 0)
            {
                let x = -SPACING * f64::from(k);
                self.push(first + dir * x, s + x, at, limit, &mut limits);
            }
            // Its own points, and more between where they are far apart.
            let (mut x, mut last) = (0.0, l.path[0]);
            self.push(last + shift(0.0), s, at, limit, &mut limits);
            for &p in &l.path[1..] {
                let piece = last.distance(p);
                let n = (piece / SPACING).ceil().max(1.0);
                for i in 1..=n as usize {
                    let share = i as f64 / n;
                    let x = x + piece * share;
                    self.push(
                        last.lerp(p, share) + shift(x),
                        s + x,
                        at,
                        limit,
                        &mut limits,
                    );
                }
                (x, last) = (x + piece, p);
            }
            self.line.legs.push((s, s + length));
            s += length;
        }
        if let Some(over) = &self.over {
            for (p, &s) in self.line.points.iter_mut().zip(&self.line.s) {
                if s >= over.to {
                    break;
                }
                if let Some((beside, _)) = over.old.locate(*p, s - 25.0, s + 25.0) {
                    let share = smooth((s - over.from) / (over.to - over.from).max(1e-9));
                    *p = over.old.at(beside).lerp(*p, share);
                }
            }
        }
        for dodge in &self.dodges {
            let line = self.line.clone();
            for (p, &s) in self.line.points.iter_mut().zip(&line.s) {
                let out = smooth((s - dodge.from + SWING) / SWING);
                let share = out * (1.0 - smooth((s - dodge.to) / SWING));
                if share > 0.0 {
                    *p += right_at(&line, s) * dodge.by * share;
                }
            }
        }
        self.front = self.line.clone();
        for (p, &s) in self.front.points.iter_mut().zip(&self.line.s) {
            let dir = self.line.at(s + 1.0) - self.line.at(s - 1.0);
            *p += dir.with_y(0.0).normalize_or_zero() * NOSE;
        }
        self.pace(graph, &mut limits);
        self.caps = (0..limits.len())
            .map(|k| {
                let s = self.line.s[k];
                // Looked at over longer pieces the faster the road.
                let w = if limits[k] > 18.0 { 12.0 } else { 4.0 };
                let [a, b, c] = [s - w, s, s + w].map(|s| self.line.at(s).with_y(0.0));
                let (u, v) = (b - a, c - b);
                if u.length() < 1.0 || v.length() < 1.0 {
                    return limits[k];
                }
                let bend = u.angle_between(v) / ((u.length() + v.length()) / 2.0);
                (SIDEWAYS / bend.max(1e-6)).sqrt().min(limits[k])
            })
            .collect();
    }

    fn push(&mut self, p: DVec3, s: f64, at: f64, limit: f64, limits: &mut Vec<f64>) {
        let near = |&last: &f64| s - last < 0.3;
        if s < at - KEPT || self.line.s.last().is_some_and(near) {
            return;
        }
        self.line.points.push(p);
        self.line.s.push(s);
        limits.push(limit);
    }

    /// Takes the ramps on the path at a pace that gives way to the freeway's
    /// near where they leave and join it.
    fn pace(&self, graph: &RoadGraph, limits: &mut [f64]) {
        let of = |k: usize| class(graph, self.steps[k].lane);
        let limit = |k: usize| {
            let segment = graph.lanes[self.steps[k].lane as usize].segment;
            f64::from(graph.segments[segment as usize].speed_limit)
        };
        for (k, &(start, end)) in self.line.legs.iter().enumerate() {
            if of(k) != RoadClass::Ramp {
                continue;
            }
            let motorway = |&j: &usize| of(j) == RoadClass::Motorway;
            let ramp = |j: &usize| matches!(of(*j), RoadClass::Ramp | RoadClass::Motorway);
            let before = (0..k).rev().take_while(ramp).find(motorway);
            let after = (k + 1..self.steps.len()).take_while(ramp).find(motorway);
            for (s, cap) in self.line.s.iter().zip(limits.iter_mut()) {
                if !(start..=end).contains(s) {
                    continue;
                }
                for (j, near) in [
                    (before, before.map(|j| SLOWING - (s - self.line.legs[j].1))),
                    (after, after.map(|j| GAINING - (self.line.legs[j].0 - s))),
                ] {
                    if let (Some(j), Some(near)) = (j, near.filter(|n| *n > 0.0)) {
                        let own = limit(k);
                        let pace = (own * own + 2.0 * PACE * near).sqrt();
                        *cap = cap.max(pace.min(limit(j)));
                    }
                }
            }
        }
    }

    /// Leads over from `old` to this path between two places along both.
    pub fn over_from(&mut self, graph: &RoadGraph, old: Track, (from, to): (f64, f64)) {
        let old = old.line;
        self.over = Some(Over { old, from, to });
        self.redraw(graph, from);
    }

    /// Whether it already swings out round something by there.
    pub fn swings(&self, dodge: &Dodge) -> bool {
        let by = |d: &Dodge| d.from < dodge.to + SWING && dodge.from < d.to + SWING;
        self.dodges.iter().any(by)
    }

    /// Swings out round something, further than it may already.
    pub fn go_round(&mut self, graph: &RoadGraph, dodge: Dodge, at: f64) {
        self.dodges.push(dodge);
        self.redraw(graph, at);
    }

    /// Whether the car can be in its lane `k`, or on the way into it, `s` meters
    /// along.
    pub fn reaches(&self, k: usize, s: f64) -> bool {
        s > self.line.legs[k].0 - 2.0 || k == 0 && self.lead > 0.0
    }

    /// Whether it leads over to another lane `s` meters along.
    pub fn changing(&self, s: f64) -> bool {
        self.over.as_ref().is_some_and(|o| s < o.to)
    }

    pub fn length(&self) -> f64 {
        self.line.length()
    }

    /// Where a car stops for the end of the path, if it is one: `short` of
    /// where its lane leaves the route, so there is room left to get over, but
    /// in that lane, or `least` before its end, and not halfway to it.
    pub fn stop(&self, short: f64, least: f64) -> Option<f64> {
        match self.end {
            End::On => None,
            End::Dead => Some(self.length() - 5.0),
            End::Leaves => {
                let into = self.line.legs[self.line.legs.len() - 1].0 + 1.0;
                let into = into.min(self.length() - least);
                let over = self.over.as_ref().map_or(into, |o| o.to + 0.5);
                Some((self.length() - short).max(into).max(over))
            }
        }
    }

    /// The step whose lane, or whose way in, is `s` meters along.
    pub fn step(&self, s: f64) -> usize {
        let k = self.line.legs.iter().position(|l| l.1 >= s);
        k.unwrap_or(self.steps.len() - 1)
    }

    /// The highest speed `s` meters along from which a car that brakes at
    /// `braking` m/s² keeps to every cap ahead, each from `reach` m before it.
    pub fn cap(&self, s: f64, reach: f64, braking: f64) -> f64 {
        let first = self.line.s.partition_point(|&x| x < s).saturating_sub(1);
        let far = s + 60.0 + 35.0 * 35.0 / (2.0 * braking);
        let points = self.line.s[first..].iter().zip(&self.caps[first..]);
        let within = points.take_while(|(&x, _)| x < far);
        let cap =
            |(&x, cap): (&f64, &f64)| (cap * cap + 2.0 * braking * (x - s - reach).max(0.0)).sqrt();
        within.map(cap).fold(f64::INFINITY, f64::min)
    }
}

/// The way to the right of `line` there, `s` meters along it.
pub(super) fn right_at(line: &Line, s: f64) -> DVec3 {
    let dir = line.at(s + 1.0) - line.at(s - 1.0);
    DVec3::new(-dir.z, 0.0, dir.x).normalize_or_zero()
}

/// The way straight on into `lane`, if any: the one that moves a car the
/// least to the side.
pub(super) fn before(graph: &RoadGraph, lane: LaneId) -> Option<&Connection> {
    let ways = route::into(graph, lane);
    let straight = ways.filter(|&c| graph.connections[c as usize].turn == Turn::Straight);
    let near = |&a: &ConnId, &b: &ConnId| {
        let slip = |c| aside(graph, c).length();
        slip(a).total_cmp(&slip(b))
    };
    straight
        .min_by(near)
        .map(|c| &graph.connections[c as usize])
}
