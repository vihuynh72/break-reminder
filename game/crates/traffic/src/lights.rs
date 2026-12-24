//! Lights that notice who comes. Near the player each junction ends a green
//! nobody uses when somebody waits elsewhere, skips the phases nobody waits
//! for, and goes back to its main street; the others keep to their plan. At
//! busy hours the big streets are green whenever their plan says so, so a
//! car at the speed limit still meets green after green. What a junction
//! shows is told to its signals (see `Signal::show`), where everyone reads it.

use crate::net::{flat, flat_dist, Net, LEVEL};
use crate::sim::TrafficSim;
use crate::spawn::{share, FREEWAY_AHEAD, FREEWAY_RADIUS};
use crate::vehicle::{Edge, Vehicle};
use crate::PlayerObs;
use glam::DVec2;
use pitstop_map::graph::{
    ConnId, Connection, Control, LaneId, Now, RoadClass, RoadGraph, Signal, SignalId, Turn,
};
use std::collections::BTreeMap;

/// A car is noticed this far before its line, m.
pub(crate) const NOTICED: f64 = 40.0;
/// The player's car is known to queue for a light this far before it, m, and
/// once it has stood for so long, s, that light goes to it next, until it is
/// through or somebody else has waited as long as anybody may.
pub(crate) const QUEUE: f64 = 150.0;
const PATIENCE: f64 = 40.0;
/// A green unused for this long ends when somebody waits elsewhere, and no
/// green is shorter than that, s.
const UNUSED: f64 = 3.0;
pub(crate) const LEAST: f64 = 6.0;
/// A car that has stood at its line through so much of its green, s, waits for
/// a gap that may never come, and goes only once the light turns yellow: with
/// nobody waiting elsewhere the green ends for it.
const GAPLESS: f64 = 20.0;
/// The longest anybody waits for a green, s, where this many lanes or fewer
/// arrive, and this many or more.
const WAIT: [f64; 2] = [60.0, 90.0];
const LANES: [f64; 2] = [8.0, 20.0];
/// Seconds more than they need that people who pressed the button get, as
/// they set off only once the cars have stopped.
const SET_OFF: f64 = 3.0;
/// The plan gives signals along one street cycles no longer than this, s; one
/// that takes longer is timed alone.
const LINKED: f32 = 80.0;
/// Signals this near each other with one plan are one junction, m.
const TOGETHER: f64 = 60.0;
/// Lamps are drawn no further than this, m: up to there, and as far as there
/// are cars, the lights notice who comes.
const SEEN: f64 = 600.0;
/// The lights look around every so many steps.
const EVERY: u64 = 6;
/// The player's car is in a lane when no further than this from its middle, m.
const IN_LANE: f64 = 2.5;

/// Where cars stop between two signals of one junction, on a stretch shorter
/// than this, m, its first line stays green while the second opens, for so
/// long at most, s: hardly a car fits in there at a time.
const SHORT: f64 = 40.0;
const THROUGH: f64 = 12.0;

/// A set of stages, one bit each.
type Set = u32;

/// People at a crosswalk, as the lights take note of them.
pub struct Crossing<'a> {
    pub signal: SignalId,
    /// The connections that must be red for them.
    pub along: &'a [ConnId],
    /// Seconds they need to get across.
    pub secs: f64,
    /// Someone is out on it; else they wait at the button.
    pub out: bool,
}

struct Walk {
    junction: usize,
    /// The phases that let cars drive over it.
    shut: Set,
    secs: f64,
    out: bool,
}

/// What the signals of a junction show together: the plan's phases, and those
/// put in for cars that stop between two signals.
struct Stage {
    /// The phase of each signal.
    shows: Vec<usize>,
    /// The longest its green lasts while somebody waits, s.
    green: f64,
    /// Yellow and all red after it, s.
    clear: f64,
    /// Where its green starts and ends in the plan's cycle, s, if it is there.
    planned: Option<[f64; 2]>,
    /// It lets a big street straight on.
    wave: bool,
}

/// Signals that change together.
struct Junction {
    at: DVec2,
    signals: Vec<SignalId>,
    stages: Vec<Stage>,
    /// The phase it goes back to when nobody waits.
    main: usize,
    /// The plan's cycle and how far it runs ahead of world time, s.
    cycle: f64,
    offset: f64,
    /// The longest anybody waits here, s.
    wait: f64,
    /// Lanes on which the player queues here: how far each one's end is from
    /// the line, m, and the phases that let it on from there.
    lanes: Vec<(LaneId, f64, Set)>,
    run: Option<Run>,
}

/// Where a junction that notices who comes is.
struct Run {
    /// By stage.
    now: Now,
    /// Its green has ended: `now.next` is settled.
    ending: bool,
    /// When its green began and when a car last used it.
    since: f64,
    used: f64,
    /// The least this green lasts, s.
    least: f64,
    /// The phases somebody waits for, and since when.
    calls: Set,
    waits: Vec<f64>,
    /// The stages in which cars have waited too long for a gap.
    gapless: Set,
    /// The stages that would let the player on who has stood for long.
    owed: Set,
}

pub(crate) struct Lights {
    junctions: Vec<Junction>,
    /// The junction of each signal, and the stages that let each connection go.
    of: Vec<usize>,
    stages: Vec<Set>,
    walks: Vec<Walk>,
    /// The junction whose light the player stands at, and since when.
    stood: Option<(usize, f64)>,
    /// Every light keeps to its plan (tests).
    pub fixed: bool,
    /// The car that stands in for the player's (tests).
    pub stand_in: Option<u32>,
}

impl Lights {
    pub fn new(net: &Net) -> Self {
        let g = &net.g;
        for s in &g.signals {
            // A graph used before starts from its plan again.
            s.show(None);
        }
        let together = together(g);
        let mut of = vec![usize::MAX; g.signals.len()];
        let mut lit = vec![0; g.connections.len()];
        let mut junctions = Vec::new();
        for (j, signals) in together.into_iter().enumerate() {
            let stages = stages(net, &signals);
            for (k, stage) in stages.iter().enumerate() {
                for (&s, &phase) in signals.iter().zip(&stage.shows) {
                    of[s as usize] = j;
                    for &c in &g.signals[s as usize].phases[phase].connections {
                        lit[c as usize] |= 1 << k;
                    }
                }
            }
            junctions.push(Junction::new(net, &lit, signals, stages));
        }
        Self {
            junctions,
            of,
            stages: lit,
            walks: Vec::new(),
            stood: None,
            fixed: false,
            stand_in: None,
        }
    }

    /// Has every light go back to its plan.
    pub(crate) fn restart(&mut self, signals: &[Signal]) {
        for j in &mut self.junctions {
            j.run = None;
            j.show(signals);
        }
        self.stood = None;
    }

    /// The junction `c` is lit at and the stages that let it go, unless it has
    /// no line of its own there.
    pub(crate) fn lit(&self, net: &Net, c: ConnId) -> Option<(usize, Set)> {
        let set = self.stages[c as usize];
        let node = net.g.connections[c as usize].node;
        match net.g.nodes[node as usize].control {
            Control::Signal(s) if set != 0 && !net.inner[c as usize] => {
                Some((self.of[s as usize], set))
            }
            _ => None,
        }
    }

    /// The line a car comes to within `far` meters: its junction and the phases
    /// that let it on, and how far it is. Before a way that is shut it waits for
    /// no light.
    fn line(&self, net: &Net, v: &Vehicle, far: f64) -> Option<((usize, Set), f64)> {
        let mut left = net.len(v.d.edge) - v.d.s;
        if let Edge::Conn(c) = v.d.edge {
            left += net.len(Edge::Lane(net.to(c)));
        }
        for &c in &v.d.route {
            if left > far || net.shut[c as usize] && !v.d.holds(c) {
                return None;
            }
            if let Some(lit) = self.lit(net, c) {
                return Some((lit, left));
            }
            left += net.len(Edge::Conn(c)) + net.len(Edge::Lane(net.to(c)));
        }
        None
    }

    /// The line the player's car queues for, in the lane it is in, and how far
    /// it is.
    fn players(&self, net: &Net, p: &PlayerObs) -> Option<((usize, Set), f64)> {
        let (at, fwd) = (flat(p.pos), DVec2::new(-p.yaw.sin(), -p.yaw.cos()));
        let mut best = ((IN_LANE, 0.0), None);
        for (id, j) in self.junctions.iter().enumerate() {
            if j.at.distance(at) > QUEUE + 2.0 * TOGETHER {
                continue;
            }
            for &(lane, beyond, set) in &j.lanes {
                let edge = Edge::Lane(lane);
                // No lane is shorter than the straight line to its end.
                let end = net.at(edge, net.len(edge)).0;
                if flat_dist(end, p.pos) > QUEUE - beyond + p.half_extents.z + IN_LANE {
                    continue;
                }
                let s = net.project(edge, p.pos);
                let (q, dir) = net.at(edge, s);
                let left = beyond + net.len(edge) - s - p.half_extents.z;
                let along = fwd.dot(flat(dir).normalize_or_zero()) > 0.7;
                let aside = flat_dist(q, p.pos);
                let level = (q.y - p.pos.y).abs() < LEVEL;
                if left < QUEUE && along && level && (aside, left) < best.0 {
                    best = ((aside, left), Some(((id, set), left)));
                }
            }
        }
        best.1
    }
}

/// The signals by junction: near each other and with one plan.
fn together(g: &RoadGraph) -> Vec<Vec<SignalId>> {
    let mut alike: BTreeMap<Vec<u32>, Vec<Vec<SignalId>>> = BTreeMap::new();
    let at = |s: SignalId| flat(g.nodes[g.signals[s as usize].node as usize].pos);
    for (id, s) in g.signals.iter().enumerate() {
        if s.phases.is_empty() {
            continue;
        }
        let times = s.phases.iter().flat_map(|p| [p.green, p.yellow, p.all_red]);
        let plan = times.chain([s.offset]).map(f32::to_bits).collect();
        let id = id as SignalId;
        let groups = alike.entry(plan).or_default();
        // It may join groups that were apart.
        let near = |group: &Vec<SignalId>| group.iter().any(|&o| at(o).distance(at(id)) < TOGETHER);
        let (mut mine, others): (Vec<_>, Vec<_>) = groups.drain(..).partition(near);
        *groups = others;
        mine.push(vec![id]);
        groups.push(mine.concat());
    }
    alike.into_values().flatten().collect()
}

/// The plan's phases of the signals of one junction, in turn, each followed by
/// those that let cars out which it leaves standing between two signals.
fn stages(net: &Net, signals: &[SignalId]) -> Vec<Stage> {
    let g = &net.g;
    let plan = &g.signals[signals[0] as usize];
    let phase = |m: usize, k: usize| &g.signals[signals[m] as usize].phases[k];
    let linked = plan.cycle() <= LINKED;
    let mut at = 0.0;
    let mut stages: Vec<Stage> = Vec::new();
    for (k, p) in plan.phases.iter().enumerate() {
        let (from, green) = (at, f64::from(p.green));
        at += f64::from(p.duration());
        let shows = vec![k; signals.len()];
        let clear = f64::from(p.yellow + p.all_red);
        let big = straight(g, signals, k, |c| c == RoadClass::Arterial) > 0;
        stages.push(Stage {
            shows: shows.clone(),
            green,
            clear,
            planned: Some([from, from + green]),
            wave: linked && big,
        });
        for m in 0..signals.len() {
            for &c in &phase(m, k).connections {
                let lane = g.connections[c as usize].to;
                if net.len(Edge::Lane(lane)) > SHORT {
                    continue;
                }
                for &on in &g.lanes[lane as usize].outgoing {
                    let lets = |&(n, j): &(usize, usize)| phase(n, j).connections.contains(&on);
                    let all = (0..signals.len()).filter(|&n| n != m);
                    let all = all.flat_map(|n| (0..plan.phases.len()).map(move |j| (n, j)));
                    let ways: Vec<(usize, usize)> = all.filter(lets).collect();
                    let stops = !net.inner[on as usize] && ways.iter().all(|w| w.1 != k);
                    let Some(&(n, j)) = ways.first().filter(|_| stops) else {
                        continue;
                    };
                    let mut shows = shows.clone();
                    shows[n] = j;
                    let new = stages.iter().all(|s| s.shows != shows);
                    if new && stages.len() < Set::BITS as usize && apart(net, signals, &shows) {
                        let q = &plan.phases[j];
                        stages.push(Stage {
                            shows,
                            green: THROUGH,
                            clear: clear.max(f64::from(q.yellow + q.all_red)),
                            planned: None,
                            wave: false,
                        });
                    }
                }
            }
        }
    }
    stages
}

/// Whether no two of the signals let cars go that touch, but for those the
/// plan lets go together.
fn apart(net: &Net, signals: &[SignalId], shows: &[usize]) -> bool {
    let phases = |m: usize| &net.g.signals[signals[m] as usize].phases;
    (0..signals.len()).all(|m| {
        phases(m)[shows[m]].connections.iter().all(|c| {
            (0..m).all(|n| {
                phases(n)[shows[n]].connections.iter().all(|d| {
                    let both = phases(m).iter().zip(phases(n).iter());
                    let mut both = both.map(|(p, q)| (&p.connections, &q.connections));
                    !net.conflicts[*c as usize].contains(d)
                        || both.any(|(p, q)| p.contains(c) && q.contains(d))
                })
            })
        })
    })
}

/// How many ways straight on phase `k` lets go from roads of the classes asked for.
fn straight(
    g: &RoadGraph,
    signals: &[SignalId],
    k: usize,
    of: impl Fn(RoadClass) -> bool,
) -> usize {
    let phases = signals.iter().map(|&s| &g.signals[s as usize].phases[k]);
    let conns = phases.flat_map(|p| &p.connections);
    let conns = conns.map(|&c| &g.connections[c as usize]);
    let class = |l: LaneId| g.segments[g.lanes[l as usize].segment as usize].class;
    let on = |c: &&Connection| c.turn == Turn::Straight && of(class(c.from));
    conns.filter(on).count()
}

impl Junction {
    fn new(net: &Net, lit: &[Set], signals: Vec<SignalId>, mut stages: Vec<Stage>) -> Self {
        let g = &net.g;
        let plan = &g.signals[signals[0] as usize];
        let main = (0..stages.len())
            .filter(|&k| stages[k].planned.is_some())
            .max_by_key(|&k| {
                let big = [RoadClass::Arterial, RoadClass::Collector];
                let phase = stages[k].shows[0];
                let [a, c] = big.map(|b| straight(g, &signals, phase, |c| c == b));
                let all = straight(g, &signals, phase, |_| true);
                (a, c, all, std::cmp::Reverse(k))
            })
            .unwrap_or(0);

        // The lanes that end at a light here. Traffic waits for none of them on
        // a stretch too short for that, but the player does.
        let all = signals
            .iter()
            .flat_map(|&s| &g.signals[s as usize].phases)
            .flat_map(|p| &p.connections);
        let from = |&c: &ConnId| (g.connections[c as usize].from, net.inner[c as usize]);
        let mut lines: Vec<(LaneId, bool)> = all.map(from).collect();
        lines.sort_unstable();
        lines.dedup();

        // Back from each line to where a queue for it may end.
        let on = |&(lane, _): &(LaneId, bool)| {
            let ways = g.lanes[lane as usize].outgoing.iter();
            let set = ways.fold(0, |set, &c| set | lit[c as usize]);
            (lane, 0.0, set)
        };
        let mut todo: Vec<(LaneId, f64, Set)> = lines.iter().map(on).collect();
        let dark = |c: ConnId| {
            let node = g.connections[c as usize].node as usize;
            !matches!(g.nodes[node].control, Control::Signal(_))
        };
        let mut lanes = Vec::new();
        while let Some((lane, beyond, set)) = todo.pop() {
            lanes.push((lane, beyond, set));
            for &c in &net.into[lane as usize] {
                let before = beyond + net.len(Edge::Lane(lane)) + net.len(Edge::Conn(c));
                if before < QUEUE && dark(c) {
                    todo.push((g.connections[c as usize].from, before, set));
                }
            }
        }

        // The most a green may last so that nobody waits too long for the
        // others, all shorter by one share of what they have to spare.
        let own = lines.iter().filter(|l| !l.1).count() as f64;
        let big = (own - LANES[0]) / (LANES[1] - LANES[0]);
        let wait = WAIT[0] + (WAIT[1] - WAIT[0]) * big.clamp(0.0, 1.0);
        let own = |s: &&Stage| s.planned.is_some();
        let clear: f64 = stages.iter().filter(own).map(|s| s.clear).sum();
        let green = |s: &Stage, share: f64| LEAST + (s.green - LEAST).max(0.0) * share;
        let longest = |share: f64| {
            let greens = stages.iter().filter(own).map(|s| green(s, share));
            let least = greens.clone().fold(f64::INFINITY, f64::min);
            clear + greens.sum::<f64>() - least
        };
        let share = (0..=20).rev().map(|k| f64::from(k) / 20.0);
        let share = share.clone().find(|&x| longest(x) <= wait).unwrap_or(0.0);
        for s in stages.iter_mut().filter(|s| s.planned.is_some()) {
            s.green = LEAST + (s.green - LEAST).max(0.0) * share;
        }
        let spots = signals
            .iter()
            .map(|&s| flat(g.nodes[g.signals[s as usize].node as usize].pos));
        Self {
            at: spots.sum::<DVec2>() / signals.len() as f64,
            main,
            cycle: f64::from(plan.cycle()),
            offset: f64::from(plan.offset),
            wait,
            lanes,
            run: None,
            stages,
            signals,
        }
    }

    /// The big street that has the green in the plan at `t` or has it next, and
    /// from when to when.
    fn wave(&self, t: f64) -> Option<(usize, f64, f64)> {
        let at = (t + self.offset).rem_euclid(self.cycle);
        let waves = self.stages.iter().enumerate().filter(|(_, s)| s.wave);
        waves
            .filter_map(|(k, s)| {
                let planned = s.planned?;
                let later = if at < planned[1] { 0.0 } else { self.cycle };
                let [from, to] = planned.map(|x| t + x - at + later);
                Some((k, from, to))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
    }

    /// Starts to notice who comes, from where the plan has it at `t`.
    fn start(&mut self, plan: Now, t: f64) {
        let of = |phase: usize| {
            let its = |s: &Stage| s.planned.is_some() && s.shows[0] == phase;
            self.stages.iter().position(its).unwrap_or(0)
        };
        let now = Now {
            phase: of(plan.phase),
            next: of(plan.next),
            ..plan
        };
        let [from, to] = self.stages[now.phase].planned.unwrap_or_default();
        self.run = Some(Run {
            ending: now.until <= t,
            since: now.until - (to - from),
            used: t,
            least: LEAST,
            calls: 0,
            waits: vec![f64::INFINITY; self.stages.len()],
            gapless: 0,
            owed: 0,
            now,
        });
    }

    /// Has the signals show where it is, or go back to their plan.
    fn show(&self, signals: &[Signal]) {
        for (m, &s) in self.signals.iter().enumerate() {
            let now = self.run.as_ref().map(|r| Now {
                phase: self.stages[r.now.phase].shows[m],
                next: self.stages[r.now.next].shows[m],
                ..r.now
            });
            signals[s as usize].show(now);
        }
    }

    /// Goes on from where the lights are to where they are at `t`, and settles
    /// what they show from there. `busy`: the big streets keep to their plan.
    fn go(&mut self, t: f64, busy: bool, walks: &[&Walk]) {
        let Some(mut run) = self.run.take() else {
            return;
        };
        let k = run.now.phase;
        if run.ending && t >= run.now.until + self.stages[k].clear {
            let (k, since) = (run.now.next, run.now.until + self.stages[k].clear);
            // People who wait for this green get the time they need.
            let waiting = walks.iter().filter(|w| !w.out && w.shut & 1 << k == 0);
            let need = waiting.map(|w| w.secs + SET_OFF - self.stages[k].clear);
            run.now.phase = k;
            (run.ending, run.since, run.used) = (false, since, since);
            run.least = need.fold(LEAST, f64::max);
        }
        let (k, mine) = (run.now.phase, 1 << run.now.phase);
        let all: Set = (1 << self.stages.len()) - 1;
        for w in walks.iter().filter(|w| !w.out) {
            let left = run.now.until + self.stages[k].clear - t;
            if w.shut & mine != 0 || left < w.secs {
                run.calls |= all & !w.shut;
            }
        }
        run.calls &= !mine;
        for (j, wait) in run.waits.iter_mut().enumerate() {
            *wait = match run.calls & 1 << j {
                0 => f64::INFINITY,
                _ => wait.min(t),
            };
        }
        if !run.ending {
            let (next, until) = self.choose(&run, t, busy);
            // The next phase drives over nobody who is still out.
            let over = |n: usize| walks.iter().any(|w| w.out && w.shut & 1 << n != 0);
            let until = until.max(run.since + run.least);
            run.ending = t >= until && next.is_some_and(|n| !over(n));
            run.now = Now {
                phase: k,
                until: if run.ending { t } else { until.max(t + 0.3) },
                next: next.unwrap_or((k + 1) % self.stages.len()),
            };
        }
        self.run = Some(run);
    }

    /// The phase to go on to, if any, and when this green ends for it.
    fn choose(&self, run: &Run, t: f64, busy: bool) -> (Option<usize>, f64) {
        let (k, n) = (run.now.phase, self.stages.len());
        let (here, unused) = (&self.stages[k], run.used + UNUSED);
        let called = |j: &usize| run.calls & 1 << j != 0;
        let mut called = (1..n).map(|d| (k + d) % n).filter(called);
        let latest = run.since + here.green;
        // Whoever has waited as long as anybody may goes first.
        let limit = |j: usize| run.waits[j] + self.wait - here.clear;
        if let Some(j) = called.clone().find(|&j| limit(j) <= t) {
            return (Some(j), t);
        }
        // Then the player who has stood for long.
        let theirs = |j: &usize| run.owed & 1 << j != 0;
        if theirs(&k) {
            let until = called.clone().map(limit).fold(f64::INFINITY, f64::min);
            return (called.next(), until);
        }
        if let Some(j) = (0..n).find(theirs) {
            return (Some(j), t);
        }
        // A stage whose coming shows yellow to those who found no gap.
        let mut others = (1..n).map(|d| (k + d) % n);
        let yellow = others.find(|j| run.gapless != 0 && run.gapless & 1 << j == 0);
        let Some((w, from, to)) = self.wave(t).filter(|_| busy) else {
            return match called.next() {
                Some(j) => (Some(j), if unused <= t { t } else { latest }),
                None if k != self.main && unused <= t => (Some(self.main), t),
                None if yellow.is_some() => (yellow, t),
                None => (None, f64::INFINITY),
            };
        };
        if t >= from {
            // The end of its green goes to cars left standing between two
            // signals, while one of these keeps it.
            let half = |j: &usize| {
                let stage = &self.stages[*j];
                stage.planned.is_none() && stage.shows.contains(&self.stages[w].shows[0])
            };
            let late = |j: &usize| t + here.clear + THROUGH + self.stages[*j].clear >= to;
            return match k == w {
                true => match called.find(|j| half(j) && late(j)) {
                    Some(j) => (Some(j), t),
                    None => (None, to),
                },
                false if half(&k) && unused > t => (Some(w), to),
                false => (Some(w), t),
            };
        }
        // Before the big street's green there is time for those who wait, as
        // far as they are through by then.
        let fits = |j: &usize| t + here.clear + LEAST + self.stages[*j].clear <= from;
        let other = called.find(|j| *j != w && fits(j));
        if here.wave && other.is_some() {
            return (other, t);
        }
        if k == w {
            return match yellow.filter(fits) {
                Some(j) => (Some(j), t),
                None => (None, f64::INFINITY),
            };
        }
        let until = latest.min(from - here.clear);
        (other.or(Some(w)), if unused <= t { t } else { until })
    }
}

impl TrafficSim {
    /// Who is at the crosswalks with lights: those out on one are not driven
    /// over before they are across, and those who wait get a green long enough
    /// to cross in. It holds until the next call.
    pub fn people<'a>(&mut self, crossings: impl IntoIterator<Item = Crossing<'a>>) {
        let lights = &mut self.lights;
        lights.walks.clear();
        for x in crossings {
            let conns = x.along.iter();
            let shut = conns.fold(0, |set, &c| set | lights.stages[c as usize]);
            lights.walks.push(Walk {
                junction: lights.of[x.signal as usize],
                shut,
                secs: x.secs,
                out: x.out,
            });
        }
    }

    /// Lets the lights near the player see who is there, and changes them.
    pub(crate) fn run_lights(&mut self, t: f64, hour: f32, player: &PlayerObs, step: u64) {
        if self.lights.fixed || !step.is_multiple_of(EVERY) {
            return;
        }
        let cars = match self.spawn.freeway {
            true => FREEWAY_AHEAD + FREEWAY_RADIUS,
            false => self.cfg.radius_m,
        };
        let reach = cars.max(SEEN);
        let at = flat(player.pos);
        let (net, signals) = (&self.net, &self.net.g.signals);
        let car = |id: u32| self.vehicles.iter().find(|v| v.id == id);
        let queued = match self.lights.stand_in.and_then(car) {
            Some(v) => self.lights.line(net, v, QUEUE),
            None => self.lights.players(net, player),
        };
        let stands = match self.lights.stand_in.and_then(car) {
            Some(v) => v.speed < 0.5,
            None => player.vel.length() < 0.5,
        };
        let here = |s: &(usize, f64)| queued.is_some_and(|((j, _), _)| j == s.0);
        let stood = self.lights.stood.filter(here);
        let stood = stood.or(queued.filter(|_| stands).map(|((j, _), _)| (j, t)));
        let mut lights = std::mem::take(&mut self.lights.junctions);
        for j in &mut lights {
            let near = j.at.distance_squared(at) < reach * reach;
            if near && j.run.is_none() {
                j.start(signals[j.signals[0] as usize].planned(t), t);
            } else if !near && j.run.is_some() {
                j.run = None;
                j.show(signals);
            }
            if let Some(run) = &mut j.run {
                (run.calls, run.owed, run.gapless) = (0, 0, 0);
            }
        }
        // Everyone within sight of a line uses its green or waits for one.
        let mut notice = |(j, set): (usize, Set), goes: bool| {
            let Some(run) = lights[j].run.as_mut() else {
                return;
            };
            let green = set & 1 << run.now.phase != 0;
            if green && (!run.ending || set & 1 << run.now.next != 0) {
                run.used = if goes { t } else { run.used };
            } else {
                run.calls |= set;
            }
        };
        for v in self.vehicles.iter().filter(|v| v.d.knock.is_none()) {
            if let Some((line, _)) = self.lights.line(net, v, NOTICED) {
                notice(line, v.speed > 0.5);
            }
        }
        if let Some((line, _)) = queued.filter(|q| q.1 < NOTICED) {
            notice(line, true);
        }
        for v in self.vehicles.iter().filter(|v| v.speed < 0.5) {
            let line = v.d.stopped_at.filter(|a| !net.shut[a.0 as usize]);
            let line = line.and_then(|(c, at)| Some((self.lights.lit(net, c)?, at)));
            let Some(((j, set), at)) = line else { continue };
            if let Some(run) = &mut lights[j].run {
                let green = !run.ending && set & 1 << run.now.phase != 0;
                if green && t - at.max(run.since) > GAPLESS {
                    run.gapless |= set;
                }
            }
        }
        if let (Some((j, since)), Some(((_, set), _))) = (stood, queued) {
            if let Some(run) = lights[j].run.as_mut().filter(|_| t - since > PATIENCE) {
                run.owed = set;
            }
        }
        self.lights.stood = stood;
        let busy = share(hour) >= 1.0;
        for (id, j) in lights.iter_mut().enumerate().filter(|j| j.1.run.is_some()) {
            let walks = self.lights.walks.iter().filter(|w| w.junction == id);
            j.go(t, busy, &walks.collect::<Vec<_>>());
            j.show(signals);
        }
        self.lights.junctions = lights;
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use pitstop_map::fixtures::grid_city;
    use pitstop_map::graph::{Light, Phase};
    use std::sync::Arc;

    const TICK: f64 = 0.1;
    /// The phases of `one`: a street straight on, its left turns, and the
    /// street across it.
    const MAIN: usize = 0;
    const LEFTS: usize = 1;
    const SIDE: usize = 2;

    /// One crossing of two streets, the main one of `class`, with so much
    /// green in each phase.
    fn one(class: RoadClass, greens: [f32; 3]) -> (Net, Junction) {
        let mut g = grid_city(2);
        let eastward = |line: &[glam::DVec3]| (line[1] - line[0]).x.abs() > 1.0;
        for s in &mut g.segments {
            if eastward(&s.centerline) {
                s.class = class;
            }
        }
        let node = g.signals[0].node;
        let phase = |(k, &green): (usize, &f32)| Phase {
            green,
            yellow: 3.0,
            all_red: 2.0,
            connections: (0..g.connections.len() as ConnId)
                .filter(|&c| {
                    let c = &g.connections[c as usize];
                    let main = eastward(&g.lanes[c.from as usize].path);
                    let its = match (main, c.turn) {
                        (true, Turn::Left) => LEFTS,
                        (true, _) => MAIN,
                        (false, _) => SIDE,
                    };
                    c.node == node && its == k
                })
                .collect(),
        };
        g.signals[0].phases = greens.iter().enumerate().map(phase).collect();
        let net = Net::new(Arc::new(g));
        let junction = Lights::new(&net).junctions.remove(0);
        (net, junction)
    }

    /// Runs `j` alone for `secs` from 0 s. `who` says who waits for a phase and
    /// whether the green is used, `see` is told what it shows.
    fn run(
        net: &Net,
        j: &mut Junction,
        (secs, busy): (f64, bool),
        mut who: impl FnMut(&Run) -> (Set, bool),
        mut see: impl FnMut(f64, &Run),
    ) {
        let signals = &net.g.signals;
        j.start(signals[j.signals[0] as usize].planned(0.0), 0.0);
        for k in 0..(secs / TICK) as u32 {
            let t = f64::from(k) * TICK;
            let run = j.run.as_mut().unwrap();
            let (calls, used) = who(run);
            run.calls = calls & ((1 << j.stages.len()) - 1);
            run.used = if used { t } else { run.used };
            j.go(t, busy, &[]);
            j.show(signals);
            see(t, j.run.as_ref().unwrap());
        }
    }

    /// The phases in turn and when each began, for a minute off the busy hours.
    fn turns(who: impl FnMut(&Run) -> (Set, bool)) -> Vec<(usize, f64)> {
        let (net, mut j) = one(RoadClass::Collector, [20.0; 3]);
        let mut seen: Vec<(usize, f64)> = Vec::new();
        run(&net, &mut j, (60.0, false), who, |t, r| {
            if seen.last().is_none_or(|l| l.0 != r.now.phase) {
                seen.push((r.now.phase, t));
            }
        });
        seen
    }

    #[test]
    fn a_green_nobody_uses_ends_and_phases_nobody_waits_for_are_skipped() {
        let mut served = false;
        let seen = turns(|r| {
            served |= r.now.phase == SIDE;
            (if served { 0 } else { 1 << SIDE }, false)
        });
        // To the side street after the least green, and back once it is empty.
        let phases: Vec<usize> = seen.iter().map(|s| s.0).collect();
        assert_eq!(phases, [MAIN, SIDE, MAIN], "{seen:?}");
        assert!((seen[1].1 - LEAST - 5.0).abs() < 0.3, "{seen:?}");
        assert!((seen[2].1 - seen[1].1 - LEAST - 5.0).abs() < 0.3);
    }

    #[test]
    fn a_green_in_use_lasts_as_long_as_planned() {
        let seen = turns(|_| (1 << SIDE, true));
        assert_eq!(seen[1].0, SIDE);
        assert!((seen[1].1 - 25.0).abs() < 0.3, "{seen:?}");
    }

    #[test]
    fn nobody_waits_longer_than_the_junction_allows() {
        let (net, mut j) = one(RoadClass::Arterial, [70.0, 30.0, 40.0]);
        assert_eq!(j.wait, WAIT[0]);
        // When each phase last let anybody go.
        let mut green = [0.0f64; 3];
        let mut longest = 0.0f64;
        run(
            &net,
            &mut j,
            (900.0, false),
            |_| (7, true),
            |t, r| {
                if !r.ending {
                    longest = longest.max(t - green[r.now.phase]);
                    green[r.now.phase] = t;
                }
            },
        );
        assert!((50.0..WAIT[0] + 0.3).contains(&longest), "{longest:.1} s");
    }

    #[test]
    fn a_player_who_stood_long_goes_next_for_as_long_as_the_others_can_wait() {
        let (net, mut j) = one(RoadClass::Collector, [20.0; 3]);
        j.start(net.g.signals[0].planned(0.0), 0.0);
        let mut side = Vec::new();
        for k in 0..1000 {
            let t = f64::from(k) * TICK;
            let run = j.run.as_mut().unwrap();
            // Every phase is asked for and used all the time.
            (run.calls, run.used, run.owed) = (7, t, 1 << SIDE);
            j.go(t, k % 2 == 0, &[]);
            let run = j.run.as_ref().unwrap();
            if run.now.phase == SIDE && !run.ending {
                side.push(t);
            }
        }
        // The left turns are passed over, and wait since the start.
        assert!((side[0] - LEAST - 5.0).abs() < 0.3, "from {:.1} s", side[0]);
        let gap = side.windows(2).position(|w| w[1] - w[0] > 1.0).unwrap();
        let until = WAIT[0] - 5.0;
        assert!((side[gap] - until).abs() < 0.3, "to {:.1} s", side[gap]);
    }

    #[test]
    fn a_green_ends_for_a_turn_that_finds_no_gap() {
        let (net, mut j) = one(RoadClass::Collector, [20.0; 3]);
        j.start(net.g.signals[0].planned(0.0), 0.0);
        let mut yellow = 0;
        for k in 0..600 {
            let t = f64::from(k) * TICK;
            let run = j.run.as_mut().unwrap();
            // Nobody waits elsewhere, and the main street is always in use.
            let stuck = run.now.phase == MAIN && t - run.since > GAPLESS;
            (run.used, run.gapless) = (t, if stuck { 1 << MAIN } else { 0 });
            j.go(t, false, &[]);
            let run = j.run.as_ref().unwrap();
            yellow += u32::from(run.ending && run.now.phase == MAIN && run.now.until == t);
        }
        assert!(yellow >= 1, "the green never ended");
    }

    #[test]
    fn at_busy_hours_a_big_street_is_green_whenever_its_plan_says_so() {
        let (net, mut j) = one(RoadClass::Arterial, [25.0, 8.0, 12.0]);
        let mut rng = fastrand::Rng::with_seed(3);
        let straight = net.g.signals[0].phases[MAIN].connections[0];
        // A copy keeps to the plan.
        let plan = net.g.signals[0].clone();
        let (mut calls, mut others) = (0, 0);
        let who = |r: &Run| {
            if rng.u32(0..40) == 0 {
                calls = rng.u32(0..8);
            }
            calls &= !(1 << r.now.phase);
            (calls, rng.bool())
        };
        run(&net, &mut j, (1200.0, true), who, |t, r| {
            if plan.light(straight, t) == Light::Green {
                assert_eq!(net.g.signals[0].light(straight, t), Light::Green, "{t:.1}");
            }
            others += u32::from(r.now.phase != MAIN);
        });
        assert!(others > 1000, "the others hardly had a turn: {others}");
    }

    /// Two signals of one plan, `between` meters of road between them: cars come east through the first in
    /// phase 0, stop before the second, where a street crosses in that phase,
    /// and go on in phase 1.
    fn two_in_a_row(between: f64) -> Net {
        let mut g = RoadGraph::default();
        let mut lane = |from: [f64; 2], to: [f64; 2]| {
            let path = [from, to]
                .map(|[x, z]| glam::DVec3::new(x, 0.0, z))
                .to_vec();
            let id = g.lanes.len() as LaneId;
            let mut road = grid_city(1).segments[0].clone();
            (road.lanes_fwd, road.lanes_back) = (vec![id], Vec::new());
            (road.from, road.to) = (2, 2);
            road.centerline = path.clone();
            g.segments.push(road);
            g.lanes.push(pitstop_map::graph::Lane {
                segment: id,
                forward: true,
                index: 0,
                kind: pitstop_map::graph::LaneKind::Drive,
                width: 3.3,
                length: pitstop_map::graph::path_length(&path),
                path,
                outgoing: Vec::new(),
            });
            id
        };
        let into = lane([-60.0, 0.0], [-10.0, 0.0]);
        let x = between + 5.0;
        let between = lane([0.0, 0.0], [between, 0.0]);
        let away = lane([x + 5.0, 0.0], [90.0, 0.0]);
        let mut across = |x: f64| (lane([x, 60.0], [x, 5.0]), lane([x, -5.0], [x, -60.0]));
        let (north, south) = across(x);
        let (north_0, south_0) = across(-5.0);
        for (from, to, node) in [
            (into, between, 0),
            (between, away, 1),
            (north, south, 1),
            (north_0, south_0, 0),
        ] {
            let id = g.connections.len() as ConnId;
            let path = vec![g.lanes[from as usize].path[1], g.lanes[to as usize].path[0]];
            g.lanes[from as usize].outgoing.push(id);
            g.connections.push(Connection {
                from,
                to,
                node,
                turn: Turn::Straight,
                length: pitstop_map::graph::path_length(&path),
                path,
                yields_to: Vec::new(),
                stop: false,
            });
        }
        for (x, control) in [
            (-5.0, Control::Signal(0)),
            (x, Control::Signal(1)),
            (0.0, Control::None),
        ] {
            g.nodes.push(pitstop_map::graph::Node {
                pos: glam::DVec3::new(x, 0.0, 0.0),
                control,
                outline: Vec::new(),
                segments: Vec::new(),
            });
        }
        for (node, phases) in [(0, [vec![0], vec![3]]), (1, [vec![2], vec![1]])] {
            let phase = |connections| Phase {
                green: 30.0,
                yellow: 3.0,
                all_red: 2.0,
                connections,
            };
            g.signals.push(Signal {
                node,
                phases: phases.into_iter().map(phase).collect(),
                offset: 0.0,
            });
        }
        Net::new(Arc::new(g))
    }

    #[test]
    fn cars_that_stop_between_two_signals_are_let_through_both() {
        let net = two_in_a_row(15.0);
        let mut lights = Lights::new(&net);
        let onward = lights.stages[1];
        assert_eq!(lights.junctions.len(), 1);
        let light = |s: usize, c, t| net.g.signals[s].light(c, t) == Light::Green;
        let mut both = 0;
        // Somebody always waits between the two.
        let who = |_: &Run| (onward, true);
        run(
            &net,
            &mut lights.junctions[0],
            (120.0, false),
            who,
            |t, _| {
                assert!(!(light(1, 1, t) && light(1, 2, t)), "both ways at {t:.1} s");
                both += u32::from(light(0, 0, t) && light(1, 1, t));
            },
        );
        assert!(both > 100, "both lines open for {both} looks");
        assert_eq!(clashes(&net), []);
    }

    /// Traffic does not wait on a stretch shorter than a car, and nothing lets
    /// it out, but the player's car stops there at a red light.
    #[test]
    fn the_player_is_let_out_of_the_shortest_stretch() {
        let net = two_in_a_row(7.0);
        assert!(net.inner[1], "traffic waits there");
        let lights = Lights::new(&net);
        let player = PlayerObs {
            pos: glam::DVec3::new(4.0, 0.0, 0.0),
            yaw: -std::f64::consts::FRAC_PI_2,
            half_extents: glam::DVec3::new(0.9, 0.7, 2.3),
            ..PlayerObs::default()
        };
        let line = lights.players(&net, &player);
        assert_eq!(line.map(|l| l.0), Some((0, lights.stages[1])));
    }

    #[test]
    fn people_get_all_the_time_they_need() {
        let (net, mut j) = one(RoadClass::Collector, [20.0, 8.0, 8.0]);
        let signal = &net.g.signals[0];
        let along = signal.phases[MAIN].connections[0];
        j.start(signal.planned(0.0), 0.0);
        let (secs, mut off, mut crossed) = (22.0, f64::NEG_INFINITY, 0);
        for k in 0..3000 {
            let t = f64::from(k) * TICK;
            let walk = Walk {
                junction: 0,
                shut: 1 << MAIN | 1 << LEFTS,
                secs,
                out: t < off,
            };
            // Somebody always waits on the main street, and nobody else comes.
            j.run.as_mut().unwrap().calls = 1 << MAIN;
            j.go(t, false, &[&walk]);
            signal.show(j.run.as_ref().map(|r| r.now));
            let red = |t: f64| signal.light(along, t) == Light::Red;
            if walk.out {
                assert!(red(t), "driven over at {t:.1} s");
            } else if red(t) && red(t + secs) {
                (off, crossed) = (t + secs, crossed + 1);
            }
        }
        assert!(crossed > 4, "{crossed} crossed in five minutes");
    }

    /// Pairs of connections of one junction that touch and share no phase in
    /// the plan, yet were green at once or too soon after each other while
    /// anybody came at any time for ten minutes, and when.
    pub(crate) fn clashes(net: &Net) -> Vec<(ConnId, ConnId, f64)> {
        let mut found = Vec::new();
        let mut lights = Lights::new(net);
        for (id, j) in lights.junctions.iter_mut().enumerate() {
            let mut rng = fastrand::Rng::with_seed(id as u64);
            let mut lit: Vec<(ConnId, SignalId)> = Vec::new();
            for &s in &j.signals {
                let phases = net.g.signals[s as usize].phases.iter();
                lit.extend(phases.flat_map(|p| &p.connections).map(|&c| (c, s)));
            }
            lit.sort_unstable();
            lit.dedup();
            // The phases of the plan each is in.
            let plan = |(c, s): (ConnId, SignalId)| -> Set {
                let phases = net.g.signals[s as usize].phases.iter().enumerate();
                let its = phases.filter(|(_, p)| p.connections.contains(&c));
                its.fold(0, |set, (k, _)| set | 1 << k)
            };
            let apart = |a: (ConnId, SignalId), b: (ConnId, SignalId)| {
                plan(a) & plan(b) == 0 && net.conflicts[a.0 as usize].contains(&b.0)
            };
            let foes = |a: &(ConnId, SignalId)| -> Vec<usize> {
                (0..lit.len()).filter(|&b| apart(*a, lit[b])).collect()
            };
            let foes: Vec<Vec<usize>> = lit.iter().map(foes).collect();
            let mut green = vec![f64::NEG_INFINITY; lit.len()];
            let mut calls = 0;
            let who = |_: &Run| {
                if rng.u32(0..20) == 0 {
                    calls = rng.u32(..);
                }
                (calls, rng.u32(0..3) > 0)
            };
            run(net, j, (600.0, id % 2 == 0), who, |t, _| {
                for (k, &(c, s)) in lit.iter().enumerate() {
                    if net.g.signals[s as usize].light(c, t) != Light::Green {
                        continue;
                    }
                    let new = green[k] < t - 1.5 * TICK;
                    green[k] = t;
                    // At least 3 s of yellow and 1 s of all red.
                    let soon = foes[k].iter().find(|&&f| green[f] > t - 3.8);
                    if let Some(&f) = soon.filter(|_| new) {
                        found.push((c, lit[f].0, t));
                    }
                }
            });
        }
        found
    }

    #[test]
    fn crossing_streets_are_never_green_at_once() {
        let (net, _) = one(RoadClass::Arterial, [25.0, 8.0, 12.0]);
        assert_eq!(clashes(&net), []);
        assert_eq!(clashes(&Net::new(Arc::new(grid_city(4)))), []);
    }
}
