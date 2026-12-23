//! Where freeways and ramps join, part and gain or lose lanes.
//!
//! OpenStreetMap draws a ramp's line to the middle of the freeway it joins.
//! Here the ramp comes alongside instead, its lanes next to the freeway's at
//! the joint, and the road past a merge or before an exit is as wide as all
//! the lanes that meet there, so every lane runs straight on through a joint
//! and lanes open and close over a taper of their own, away from it.

use std::collections::{BTreeMap, HashMap};

use glam::DVec2;
use pitstop_map::graph::{LaneKind, RoadClass};

use super::apart;
use super::geom::{self, right};
use super::lanes::{Layout, Slot};
use super::shoulders::{freeway, squeezed};
use super::topology::{is_clip, Edge};
use super::ways::Way;

/// Meters between the points of a freeway's line.
const STEP: f64 = 10.0;
/// How long the lanes a ramp adds run beside a freeway, and beside a ramp.
const BESIDE: [f64; 2] = [150.0, 80.0];
/// How far apart the lanes of a freeway that narrows end, and of a ramp.
const DROP: [f64; 2] = [200.0, 100.0];
/// What splitting off such a stretch leaves of a road at least, and the
/// shortest road that is split at its middle instead.
const REST: f64 = 60.0;
/// A road moves sideways into line with the next over this many meters.
const EASE: f64 = 100.0;
/// A ramp comes alongside over at least and at most this many meters...
const ALONGSIDE: [f64; 2] = [60.0, 180.0];
/// ...starting where its lanes are this far from the freeway's.
const APART: f64 = 4.0;
/// Meters a lane opens or closes over on a freeway, and on a ramp, and a
/// change of the shoulders alone.
const TAPERS: [f64; 3] = [60.0, 30.0, 10.0];
/// Ramps shorter than this between splits lie inside a junction.
const INSIDE: f64 = 20.0;
/// How far each road is cut back where three or more meet.
const CUT: f64 = 1.0;

/// How the roads at a joint line up, by node.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Joint {
    /// Two pieces of one road, with lanes added or dropped on the right, or
    /// on the left when `true`.
    Change(bool),
    /// Three roads or more, each lane running into the one it lies behind.
    Meet,
}

#[derive(Default)]
pub struct Joints {
    /// The middle of the pavement of each edge laid here.
    pub lines: Vec<Option<Vec<DVec2>>>,
    pub at: HashMap<i64, Joint>,
    /// The edges into and out of each joint that run straight through it.
    pub main: HashMap<i64, [usize; 2]>,
}

/// The edges into and out of a joint, each side from left to right, and
/// which of each runs straight through.
#[derive(Clone, Default)]
struct Arms {
    ins: Vec<usize>,
    outs: Vec<usize>,
    main: [usize; 2],
}

impl Arms {
    fn sides(&self) -> [&Vec<usize>; 2] {
        [&self.ins, &self.outs]
    }

    /// Whether the roads beside the main one lie on its left.
    fn on_left(&self) -> bool {
        let main_last = |k: usize| {
            let side = self.sides()[k];
            side.len() > 1 && side.last() == Some(&self.main[k])
        };
        main_last(0) || main_last(1)
    }
}

/// One freeway edge's lanes against its line on the map.
struct Road<'a> {
    edges: &'a mut Vec<Edge>,
    layouts: &'a mut Vec<Layout>,
    /// Meters from the line to the left edge of the drive lanes, right positive.
    left: Vec<f64>,
}

impl Road<'_> {
    fn lanes(&self, e: usize) -> usize {
        let drive = |s: &&Slot| s.kind == Some(LaneKind::Drive);
        self.layouts[e].0.iter().filter(drive).count()
    }

    /// The width of the drive lanes, and of the shoulder left of them.
    fn width(&self, e: usize) -> (f64, f64) {
        let slots = &self.layouts[e].0;
        let drive = |s: &Slot| s.kind == Some(LaneKind::Drive);
        let first = slots.iter().position(drive).unwrap_or(0);
        let last = slots.iter().rposition(drive).unwrap_or(0);
        let sum = |s: &[Slot]| s.iter().map(|s| f64::from(s.width)).sum();
        (sum(&slots[first..=last]), sum(&slots[..first]))
    }

    fn widen(&mut self, e: usize, by: usize, on_left: bool) {
        let slots = &mut self.layouts[e].0;
        let drive = |s: &Slot| s.kind == Some(LaneKind::Drive);
        let Some(i) = (if on_left {
            slots.iter().position(drive)
        } else {
            slots.iter().rposition(drive)
        }) else {
            return;
        };
        let lane = slots[i];
        for _ in 0..by {
            slots.insert(i, lane);
        }
        if on_left {
            self.left[e] -= by as f64 * f64::from(lane.width);
        }
    }

    /// Cuts edge `e` in two at `s` meters along it, at a new node `key`; the
    /// second piece becomes a new edge, whose number this returns.
    fn split(&mut self, e: usize, s: f64, key: i64) -> usize {
        let edge = &mut self.edges[e];
        let p = geom::at(&edge.points, s).0;
        let (mut k, mut along) = (1, 0.0);
        while k < edge.points.len() - 1 {
            along += edge.points[k - 1].distance(edge.points[k]);
            if along >= s {
                break;
            }
            k += 1;
        }
        let (mut points, mut osm) = (edge.points.split_off(k), edge.osm.split_off(k));
        edge.points.push(p);
        edge.osm.push(key);
        points.insert(0, p);
        osm.insert(0, key);
        let rest = Edge {
            way: edge.way,
            points,
            osm,
            end_ways: [edge.end_ways[1]; 2],
        };
        self.edges.push(rest);
        self.layouts.push(self.layouts[e].clone());
        self.left.push(self.left[e]);
        self.edges.len() - 1
    }
}

/// Where the end of `edge` at a joint comes from or goes to, `reach` meters
/// out from it.
fn out(edge: &Edge, at_to: bool, reach: f64) -> DVec2 {
    let len = geom::length(&edge.points);
    let s = reach.min(len);
    geom::at(&edge.points, if at_to { len - s } else { s }).0
}

/// The joints among `edges`: nodes where only one-way freeways and ramps
/// meet, all running about the same way. Ramps that split and cross within a
/// few meters are the inside of a junction on a street, not joints.
fn find(edges: &[Edge], ways: &[Way], road: &Road) -> BTreeMap<i64, Arms> {
    let mut at: BTreeMap<i64, Arms> = BTreeMap::new();
    let mut other = std::collections::HashSet::new();
    for (e, edge) in edges.iter().enumerate() {
        let way = &ways[edge.way];
        if !freeway(way.class) || !way.oneway || edge.from() == edge.to() {
            other.extend([edge.from(), edge.to()]);
            continue;
        }
        at.entry(edge.to()).or_default().ins.push(e);
        at.entry(edge.from()).or_default().outs.push(e);
    }
    at.retain(|n, arms| {
        if is_clip(*n) || other.contains(n) || arms.ins.is_empty() || arms.outs.is_empty() {
            return false;
        }
        let node = edges[arms.outs[0]].points[0];
        let heading = |e: usize, at_to: bool| {
            let d = (out(&edges[e], at_to, 2.0 * STEP) - node).normalize_or_zero();
            if at_to {
                -d
            } else {
                d
            }
        };
        let dirs: Vec<DVec2> = (arms.ins.iter().map(|&e| heading(e, true)))
            .chain(arms.outs.iter().map(|&e| heading(e, false)))
            .collect();
        let ahead = dirs.iter().sum::<DVec2>().normalize_or_zero();
        if dirs.iter().any(|d| d.dot(ahead) < 0.75) {
            return false;
        }
        let mut all = arms.ins.iter().chain(&arms.outs);
        if dirs.len() > 2
            && all
                .clone()
                .all(|&e| ways[edges[e].way].class == RoadClass::Ramp)
            && all.any(|&e| geom::length(&edges[e].points) < INSIDE)
        {
            return false;
        }
        // Straight through runs the freeway, then the most lanes, then the
        // straightest way.
        let mut best = (f64::MIN, [0, 0]);
        for &i in &arms.ins {
            for &o in &arms.outs {
                let both = [i, o]
                    .iter()
                    .all(|&e| ways[edges[e].way].class == RoadClass::Motorway);
                let score = 10.0 * f64::from(both)
                    + road.lanes(i).min(road.lanes(o)) as f64
                    + 4.0 * heading(i, true).dot(heading(o, false));
                if score > best.0 {
                    best = (score, [i, o]);
                }
            }
        }
        arms.main = best.1;
        for (side, at_to) in [(&mut arms.ins, true), (&mut arms.outs, false)] {
            let reach = side
                .iter()
                .map(|&e| geom::length(&edges[e].points))
                .fold(60.0, f64::min);
            let across = |e: usize| (out(&edges[e], at_to, reach) - node).dot(right(ahead));
            side.sort_by(|&a, &b| across(a).total_cmp(&across(b)));
        }
        true
    });
    at
}

/// Lays the freeways and ramps among `edges` so they line up at their
/// joints, splitting some where lanes a ramp adds begin or end. `placed`
/// grows with `edges`; `moved` is how far right of its line each one lies.
pub fn lay(
    edges: &mut Vec<Edge>,
    layouts: &mut Vec<Layout>,
    placed: &mut Vec<Option<f64>>,
    moved: &[f64],
    ways: &[Way],
) -> Joints {
    let mut road = Road {
        edges,
        layouts,
        left: Vec::new(),
    };
    // OpenStreetMap draws a road down the middle of its lanes.
    road.left = (0..road.layouts.len())
        .map(|e| moved[e] - road.width(e).0 / 2.0)
        .collect();
    let mut at = find(road.edges, ways, &road);
    let mut added: BTreeMap<i64, bool> = BTreeMap::new();
    even_out(&mut road, &mut at, &mut added, ways);
    placed.resize(road.edges.len(), None);

    // Where the left edge of each road's lanes lies at each of its ends, and
    // the way the joint there heads.
    let mut ends: Vec<[Option<(f64, DVec2)>; 2]> = vec![[None; 2]; road.edges.len()];
    let mut joints = Joints {
        lines: vec![None; road.edges.len()],
        at: HashMap::new(),
        main: at.iter().map(|(&n, arms)| (n, arms.main)).collect(),
    };
    for (&n, arms) in &at {
        let [i, o] = arms.main;
        let last = |e: usize| {
            let p = &road.edges[e].points;
            p[p.len() - 1] - out(&road.edges[e], true, STEP)
        };
        let first = out(&road.edges[o], false, STEP) - road.edges[o].points[0];
        let ahead = (last(i).normalize_or_zero() + first.normalize_or_zero()).normalize_or_zero();
        let meet = arms.ins.len() + arms.outs.len() > 2;
        // Lanes line up from the side no ramp is on.
        let from_right = if meet {
            arms.on_left()
        } else {
            added.get(&n).copied().unwrap_or(false)
        };
        joints.at.insert(
            n,
            if meet {
                Joint::Meet
            } else {
                Joint::Change(from_right)
            },
        );
        // The outer edge of all lanes on each side, by where its main road
        // would lie on its own; both meet in the middle.
        let widths =
            |side: &[usize]| -> Vec<f64> { side.iter().map(|&e| road.width(e).0).collect() };
        let edge = |k: usize| {
            let (side, main) = (arms.sides()[k], arms.main[k]);
            let w = widths(side);
            let m = side.iter().position(|&e| e == main).unwrap_or(0);
            let start = road.left[main] - w[..m].iter().sum::<f64>();
            if from_right {
                start + w.iter().sum::<f64>()
            } else {
                start
            }
        };
        let line = (edge(0) + edge(1)) / 2.0;
        for (k, side) in arms.sides().into_iter().enumerate() {
            let w = widths(side);
            let mut x = if from_right {
                line - w.iter().sum::<f64>()
            } else {
                line
            };
            for (&e, w) in side.iter().zip(w) {
                ends[e][1 - k] = Some((x, ahead));
                x += w;
            }
        }
    }

    // The left edge of each road's lanes: along its own line, easing into
    // place at the joints it runs through.
    let through = |e: usize, to: bool| {
        let n = if to {
            road.edges[e].to()
        } else {
            road.edges[e].from()
        };
        at.get(&n).is_some_and(|a| a.main[usize::from(!to)] == e)
    };
    let mut lines: Vec<Vec<DVec2>> = vec![Vec::new(); road.edges.len()];
    for e in 0..road.edges.len() {
        let way = &ways[road.edges[e].way];
        if !freeway(way.class) || !way.oneway {
            continue;
        }
        let points = smooth(geom::resample(&road.edges[e].points, STEP));
        let len = geom::length(&points);
        let ease = EASE.min(len).max(1e-9);
        let own = road.left[e];
        let start = ends[e][0].filter(|_| through(e, false));
        let end = ends[e][1].filter(|_| through(e, true));
        let mut s = 0.0;
        lines[e] = (0..points.len())
            .map(|k| {
                if k > 0 {
                    s += points[k].distance(points[k - 1]);
                }
                let mut off = own;
                for (end, far) in [(start, s), (end, len - s)] {
                    off += end.map_or(0.0, |(x, _)| (x - own) * (1.0 - step(far / ease)));
                }
                let dir = match (k, start, end) {
                    (0, Some((_, d)), _) => d,
                    (k, _, Some((_, d))) if k == points.len() - 1 => d,
                    _ => {
                        let (a, b) = (k.saturating_sub(1), (k + 1).min(points.len() - 1));
                        (points[b] - points[a]).normalize_or_zero()
                    }
                };
                points[k] + right(dir) * off
            })
            .collect();
    }
    // Ramps come alongside, those joining a freeway first, as ramps joining
    // one another follow where those went.
    let (freeways, ramps): (Vec<&Arms>, Vec<&Arms>) = at
        .values()
        .filter(|a| a.ins.len() + a.outs.len() > 2)
        .partition(|a| ways[road.edges[a.main[0]].way].class == RoadClass::Motorway);
    let join = |lines: &mut Vec<Vec<DVec2>>, arms: &Arms| {
        for (k, side) in arms.sides().into_iter().enumerate() {
            for &e in side.iter().filter(|&&e| e != arms.main[k]) {
                let (ramp, main) = (ends[e][1 - k], ends[arms.main[k]][1 - k]);
                if let (Some((x, _)), Some((x0, _))) = (ramp, main) {
                    let beside = run(&at, road.edges, arms.main[k], k == 0, true);
                    let ramp = run(&at, road.edges, e, k == 0, false);
                    alongside(lines, &ramp, &beside, k == 0, x - x0);
                }
            }
        }
    };
    freeways.iter().for_each(|arms| join(&mut lines, arms));
    keep_off(&mut lines, &road, &at, ways);
    ramps.iter().for_each(|arms| join(&mut lines, arms));
    // The middle of the pavement, from the left edge of the lanes.
    for (e, line) in lines.iter().enumerate().filter(|(_, l)| l.len() > 1) {
        let (_, shoulder) = road.width(e);
        let off = f64::from(road.layouts[e].width()) / 2.0 - shoulder;
        let mut middle = geom::offset(line, off);
        let last = middle.len() - 1;
        for (k, end) in [(0, ends[e][0]), (last, ends[e][1])] {
            if let Some((_, d)) = end {
                middle[k] = line[k] + right(d) * off;
            }
        }
        joints.lines[e] = Some(middle);
        placed[e] = Some(0.0);
    }
    joints
}

/// Gives the narrower side of every joint of three roads or more the lanes
/// it lacks, on a stretch of its own where the road is long enough, and takes
/// on past a joint of two all but one of the lanes that would end there. A
/// road that gets them whole may leave its next joint uneven, so it goes
/// round until none is.
fn even_out(
    road: &mut Road,
    at: &mut BTreeMap<i64, Arms>,
    added: &mut BTreeMap<i64, bool>,
    ways: &[Way],
) {
    let mut key = i64::MAX;
    for _ in 0..20 {
        let mut even = true;
        let nodes: Vec<i64> = at.keys().copied().collect();
        for n in &nodes {
            let arms = at[n].clone();
            let meet = arms.ins.len() + arms.outs.len() > 2;
            let count = |side: &[usize]| side.iter().map(|&e| road.lanes(e)).sum::<usize>();
            let (ins, outs) = (count(&arms.ins), count(&arms.outs));
            let by = if meet {
                ins.abs_diff(outs)
            } else {
                ins.saturating_sub(outs + 1)
            };
            if by == 0 {
                continue;
            }
            even = false;
            let into = ins < outs;
            let e = arms.main[usize::from(!into)];
            let len = geom::length(&road.edges[e].points);
            let ramp = usize::from(ways[road.edges[e].way].class == RoadClass::Ramp);
            let mut beside = if meet { BESIDE[ramp] } else { DROP[ramp] };
            if len < beside + REST {
                beside = if meet { len / 2.0 } else { 0.0 };
            }
            let on_left = if meet {
                arms.on_left()
            } else {
                added.get(n).copied().unwrap_or(false)
            };
            if beside < REST {
                road.widen(e, by, on_left);
                continue;
            }
            let rest = road.split(e, if into { len - beside } else { beside }, key);
            // The second piece takes over the first's far end.
            if let Some(far) = at.get_mut(&road.edges[rest].to()) {
                for i in far.ins.iter_mut().chain([&mut far.main[0]]) {
                    if *i == e {
                        *i = rest;
                    }
                }
            }
            at.insert(
                key,
                Arms {
                    ins: vec![e],
                    outs: vec![rest],
                    main: [e, rest],
                },
            );
            added.insert(key, on_left);
            key -= 1;
            road.widen(if into { rest } else { e }, by, on_left);
        }
        if even {
            break;
        }
    }
}

/// From 0 to 1 as `t` does, level at both ends.
fn step(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Rounds off the corners of a line drawn from point to point, without
/// cutting its bends short, and keeps its ends.
fn smooth(mut p: Vec<DVec2>) -> Vec<DVec2> {
    for by in [0.5, -0.53].repeat(8) {
        let q = p.clone();
        for k in 1..p.len().saturating_sub(1) {
            p[k] += ((q[k - 1] + q[k + 1]) / 2.0 - q[k]) * by;
        }
    }
    p
}

/// Moves the ramps in `lines` off the lanes of freeways they run beside.
fn keep_off(lines: &mut [Vec<DVec2>], road: &Road, at: &BTreeMap<i64, Arms>, ways: &[Way]) {
    let way = |e: usize| &ways[road.edges[e].way];
    let on: Vec<(usize, usize)> = (at.values())
        .map(|arms| (arms.main[0], arms.main[1]))
        .filter(|&(i, o)| [i, o].iter().all(|&e| way(e).class == RoadClass::Ramp))
        .collect();
    let moves = apart::moves(lines, &on, false, |ramp, main, along, x| {
        let (w, all) = (road.width(ramp).0, road.width(main).0);
        // How far the ramp's lanes reach over the freeway's from either side.
        let (left, right) = (w - x, all + x);
        let over = left.min(right);
        // Where they meet, one was laid beside the other already.
        let ends = |e: usize| [road.edges[e].from(), road.edges[e].to()];
        let meet = ends(ramp).iter().any(|n| ends(main).contains(n));
        let beside = way(ramp).class == RoadClass::Ramp && along > 0.9 && !meet;
        let room = squeezed(way(ramp), way(main), -over).filter(|_| beside);
        // A hand closer, so their pavement meets and lies level.
        let aside = room.map_or(0.0, |r| over + r - 0.1);
        aside.max(0.0) * if right < left { 1.0 } else { -1.0 }
    });
    for (line, by) in lines.iter_mut().zip(&moves) {
        line.iter_mut().zip(by).for_each(|(p, by)| *p += *by);
    }
}

/// The edges from a joint out along `e`, against the traffic when
/// `upstream`: on through joints of two pieces, and through any joint `e`
/// runs straight through when `main`.
fn run(
    at: &BTreeMap<i64, Arms>,
    edges: &[Edge],
    mut e: usize,
    upstream: bool,
    main: bool,
) -> Vec<usize> {
    let (mut found, mut len) = (vec![e], geom::length(&edges[e].points));
    while len < 2.0 * ALONGSIDE[1] {
        let n = if upstream {
            edges[e].from()
        } else {
            edges[e].to()
        };
        let Some(arms) = at.get(&n) else { break };
        let (here, next) = if upstream { (1, 0) } else { (0, 1) };
        let on = arms.main[here] == e && (main || arms.ins.len() + arms.outs.len() == 2);
        if !on || found.contains(&arms.main[next]) {
            break;
        }
        e = arms.main[next];
        found.push(e);
        len += geom::length(&edges[e].points);
    }
    found
}

/// Moves the end of a ramp, whose pieces from the joint out are `ramp`, to
/// come alongside the road made of the pieces `main`, its lanes `beside`
/// meters right of that road's at the joint.
fn alongside(
    lines: &mut [Vec<DVec2>],
    ramp: &[usize],
    main: &[usize],
    upstream: bool,
    beside: f64,
) {
    let mut base: Vec<DVec2> = Vec::new();
    for &e in main {
        let mut l = lines[e].clone();
        if upstream {
            l.reverse();
        }
        base.extend(&l[usize::from(!base.is_empty())..]);
    }
    let reach = geom::length(&base) - 5.0;
    // Right of the traffic, which runs against `base` upstream of a joint.
    let sign = if upstream { -1.0 } else { 1.0 };
    let place = |q: DVec2| {
        let (s, _) = geom::project(&base, q);
        let (p, d) = geom::at(&base, s);
        (s, (q - p).dot(right(d)) * sign)
    };
    let ids: Vec<(usize, usize)> = ramp
        .iter()
        .flat_map(|&e| {
            let n = lines[e].len();
            (0..n).map(move |k| (e, if upstream { n - 1 - k } else { k }))
        })
        .collect();
    let mut spots: Vec<(f64, f64)> = ids.iter().map(|&(e, k)| place(lines[e][k])).collect();
    let side = beside.signum();
    // As long as the map draws it on the road's lanes it stays beside them.
    let on = |&&(s, x): &&(f64, f64)| s < reach && side * (x - beside) < 0.0;
    let held = spots.iter().take_while(on).count();
    spots[..held].iter_mut().for_each(|p| p.1 = beside);
    let far = spots.iter().map(|s| s.0).fold(0.0, f64::max);
    let most = ALONGSIDE[1].min(reach).min(0.9 * far);
    let past = |&(s, x): &(f64, f64)| s >= ALONGSIDE[0].min(most) && side * (x - beside) >= APART;
    let Some(last) = spots
        .iter()
        .position(|p| past(p) || p.0 >= most)
        .filter(|&k| k > 0)
    else {
        return;
    };
    let ((s0, x0), (s1, x1)) = (spots[last - 1], spots[last]);
    // Leaves the ramp's own line at its slant there, but never swings out
    // past it.
    let steepest = 3.0 * (x1 - beside) / s1.max(1e-9);
    let slant = (x1 - x0) / (s1 - s0).max(1.0);
    let slant = slant.clamp(steepest.min(0.0), steepest.max(0.0));
    for (i, (&(e, k), &(s, own))) in ids.iter().zip(&spots).enumerate().take(last.max(held)) {
        let t = (s / s1.max(1e-9)).clamp(0.0, 1.0);
        let x = if i < last {
            beside + (x1 - beside) * step(t) + slant * s1 * t * t * (t - 1.0)
        } else {
            own
        };
        let (p, d) = geom::at(&base, s);
        lines[e][k] = p + right(d) * x * sign;
    }
}

/// One road's end at a joint: its middle line and half width, from the
/// joint out against the traffic when `into`.
pub struct End<'a> {
    pub line: &'a [DVec2],
    pub half: f64,
    pub into: bool,
}

/// Meters over which the road changes where two pieces with these `drive`
/// widths and `whole` widths meet.
pub fn taper(class: RoadClass, drive: [f64; 2], whole: [f64; 2]) -> f64 {
    if (drive[0] - drive[1]).abs() > 1.0 {
        TAPERS[usize::from(class == RoadClass::Ramp)]
    } else if (whole[0] - whole[1]).abs() > 0.05 {
        TAPERS[2]
    } else {
        0.0
    }
}

/// How far back to cut each road at a joint, at least `least` where given,
/// and the pavement between the cuts: its left edge, then its right edge
/// back, or where more than two roads meet all that lies between them.
pub fn shape(ends: &[End], least: &[f64]) -> (Vec<f64>, Vec<DVec2>) {
    let cut = |i: usize| {
        let least = least.get(i).copied().unwrap_or(0.0);
        let own = if ends.len() == 2 { CUT / 2.0 } else { CUT };
        own.max(least).min(geom::length(ends[i].line) * 0.45)
    };
    let cuts: Vec<f64> = (0..ends.len()).map(cut).collect();
    // The two edges of a road's pavement `s` meters out, left first.
    let across = |end: &End, s: f64| {
        let (p, d) = geom::at(end.line, s);
        let r = right(if end.into { -d } else { d }) * end.half;
        [p - r, p + r]
    };
    let (mut left, mut back) = (Vec::new(), Vec::new());
    let pair: Vec<usize> = [true, false]
        .iter()
        .filter_map(|&into| ends.iter().position(|e| e.into == into))
        .collect();
    if let (2, [i, o]) = (ends.len(), &pair[..]) {
        // Each side eases from one road's edge to the other's.
        let (a, b) = (&ends[*i], &ends[*o]);
        let (ta, tb) = (cuts[*i], cuts[*o]);
        let (ea, eb) = (across(a, 0.0), across(b, 0.0));
        let n = ((ta + tb) / STEP).ceil().max(1.0) as usize;
        for k in 0..=n {
            let t = k as f64 / n as f64;
            let s = t * (ta + tb) - ta;
            let (p, share) = if s < 0.0 {
                (across(a, -s), step(t))
            } else {
                (across(b, s), step(t) - 1.0)
            };
            left.push(p[0] + (eb[0] - ea[0]) * share);
            back.push(p[1] + (eb[1] - ea[1]) * share);
        }
    } else {
        let corners = ends.iter().zip(&cuts).flat_map(|(e, &t)| across(e, t));
        left = pitstop_map::ground::hull(corners.collect());
    }
    back.reverse();
    left.extend(back);
    (cuts, left)
}
