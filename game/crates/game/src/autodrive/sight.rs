//! What the self-driving car keeps clear of: the cars ahead on its path and
//! those it merges with, lights, stop signs and the traffic it has to let by,
//! what stands in the road, and the cars beside it when it changes lanes.

use super::track::{before, open, right_at, Dodge, Step, Track, NOSE};
use super::{BRAKING, HEADWAY};
use crate::ground::WorldGround;
use crate::route::{self, Line};
use bevy::math::DVec3;
use pitstop_core::ground::{Ground, Surface};
use pitstop_map::graph::{ConnId, Control, Light, RoadGraph, Turn};
use pitstop_traffic::{Blinker, Vehicle};

/// What a car on the path is told as.
pub(super) const CAR: &str = "a car";
/// Roads further apart in height than this pass over one another, m.
const LEVEL: f64 = 3.0;
/// Room left behind a car stopped ahead, before a closed line and before
/// what stands in the road, m.
const STANDING: f64 = 3.0;
const SHORT_OF_LINE: f64 = 1.0;
const SHORT_OF_WALL: f64 = 1.2;
/// Half the car's width and a little, m: anything nearer the path is in the
/// way.
const HALF: f64 = 1.05;
/// More room is left to cars, m, as the car's corners reach out when it turns.
const CORNERS: f64 = 0.15;
/// Steps of 0.4 m to either side tried to go round something.
const DODGES: u32 = 8;
/// The seconds until another car comes for which it is let by, and the least
/// taken after a wait.
const LET_BY: f64 = 4.5;
const PUSHY: f64 = 1.5;
/// The cars it lets by are looked for this far up their road, and those it
/// merges with, m.
const UP: f64 = 70.0;
const MERGE: f64 = 200.0;

/// Something to stop behind, or keep behind: where along the path, how fast
/// it goes that way, how far behind it to keep, and what it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Block {
    pub s: f64,
    pub speed: f64,
    pub back: f64,
    pub what: &'static str,
}

impl Block {
    /// The speed that keeps a car behind it whose bumper is `nose` meters
    /// along.
    pub fn keeps(&self, nose: f64) -> f64 {
        let room = self.s - self.back - nose - HEADWAY * self.speed;
        (self.speed * self.speed + 2.0 * BRAKING * room)
            .max(0.0)
            .sqrt()
    }
}

/// A road other cars come down: the road, and how far along it they meet the
/// path.
struct Road {
    conn: ConnId,
    line: Line,
    meets: f64,
}

/// A place on the path where others may have to go first: a line to stop at
/// before a junction, or where a freeway's lanes merge.
pub(super) struct Rule {
    conn: ConnId,
    /// The line, or the end of the merge, in meters along the path.
    pub s: f64,
    merge: bool,
    others: Vec<Road>,
    /// The car has stood at the line, and for how long, s, and how long its
    /// light has been green.
    stood: f64,
    green: f64,
}

fn flat(p: DVec3) -> DVec3 {
    p.with_y(0.0)
}

/// The line through `points`.
fn line<'a>(points: impl IntoIterator<Item = &'a DVec3>) -> Line {
    let mut line = Line::default();
    for &p in points {
        let far = line.points.last().map_or(0.0, |q: &DVec3| q.distance(p));
        if line.points.is_empty() || far > 0.05 {
            line.s.push(line.length() + far);
            line.points.push(p);
        }
    }
    line
}

/// The road through connection `c`, from `up` meters before it.
fn road(graph: &RoadGraph, c: ConnId, up: f64) -> Road {
    let conn = &graph.connections[c as usize];
    let (mut pieces, mut length) = (vec![&conn.path], 0.0);
    let mut lane = conn.from;
    loop {
        pieces.push(&graph.lanes[lane as usize].path);
        length += f64::from(graph.lanes[lane as usize].length);
        let on = before(graph, lane).filter(|_| length < up && pieces.len() < 40);
        let Some(on) = on else {
            break;
        };
        pieces.push(&on.path);
        length += f64::from(on.length);
        lane = on.from;
    }
    let line = line(pieces.into_iter().rev().flatten());
    Road {
        conn: c,
        meets: line.length() - f64::from(conn.length),
        line,
    }
}

/// Whether two paths cross or run into one another.
fn meet(a: &[DVec3], b: &[DVec3]) -> bool {
    let near = |p: DVec3, w: &[DVec3]| {
        let ab = flat(w[1] - w[0]);
        let t = (flat(p - w[0]).dot(ab) / ab.length_squared().max(1e-9)).clamp(0.0, 1.0);
        flat(p - w[0]).distance(ab * t) < 1.8
    };
    let crosses = |v: &[DVec3], w: &[DVec3]| {
        let side = |p: DVec3, w: &[DVec3]| {
            let (d, to) = (w[1] - w[0], p - w[0]);
            d.x * to.z - d.z * to.x > 0.0
        };
        side(v[0], w) != side(v[1], w) && side(w[0], v) != side(w[1], v)
    };
    a.windows(2).any(|v| {
        let mut over = b.windows(2);
        over.any(|w| near(v[1], w) || crosses(v, w))
    })
}

impl Rule {
    /// What to mind on the way into step `k` of the path, if anything.
    pub fn of(graph: &RoadGraph, track: &Track, k: usize) -> Option<Rule> {
        let c = track.steps[k].via?;
        let conn = &graph.connections[c as usize];
        let node = &graph.nodes[conn.node as usize];
        let merge = open(graph, c);
        // Every other way through the junction, but those from the same lane.
        let ways = node.segments.iter().flat_map(|&s| {
            let segment = &graph.segments[s as usize];
            segment.lanes_fwd.iter().chain(&segment.lanes_back)
        });
        let ways = ways.flat_map(|&l| graph.lanes[l as usize].outgoing.iter().copied());
        let at = |c: ConnId| &graph.connections[c as usize];
        let mut ways: Vec<ConnId> = ways
            .filter(|&o| at(o).node == conn.node && at(o).from != conn.from)
            .collect();
        ways.sort_unstable();
        ways.dedup();
        let all_way = node.control == Control::AllWayStop;
        ways.retain(|&o| {
            let first = if merge {
                // Lanes side by side that run on into one.
                at(o).to == conn.to
            } else if matches!(node.control, Control::Signal(_)) {
                conn.yields_to.contains(&o)
            } else {
                let first = conn.stop || node.control == Control::Yield;
                conn.yields_to.contains(&o) || first && (all_way || !at(o).stop)
            };
            first && (merge || meet(&at(o).path, &conn.path))
        });
        let signal = matches!(node.control, Control::Signal(_));
        if ways.is_empty() && !signal && !conn.stop {
            return None;
        }
        let up = if merge { MERGE } else { UP };
        let (_, end) = track.line.legs[k - 1];
        Some(Rule {
            conn: c,
            s: if merge { track.line.legs[k].0 } else { end },
            merge,
            others: ways.into_iter().map(|o| road(graph, o, up)).collect(),
            stood: 0.0,
            green: 0.0,
        })
    }
}

/// The car as it looks round: where along the path its rear axle is, how far
/// ahead of that its bumper is, its speed, and the world's time.
#[derive(Clone, Copy)]
pub(super) struct Me {
    pub s: f64,
    pub nose: f64,
    pub length: f64,
    pub speed: f64,
    /// Whether it goes on past cars that are not going its way.
    pub bold: bool,
    pub t: f64,
}

impl Me {
    /// How far ahead it has to see to stop.
    pub fn look(&self) -> f64 {
        60.0 + self.speed * self.speed / BRAKING
    }
}

fn velocity(v: &Vehicle) -> DVec3 {
    DVec3::new(-v.yaw.sin(), 0.0, -v.yaw.cos()) * v.speed
}

/// The cars on the path ahead, each as what to stop behind. One is on it
/// where its rear, its middle or its front is.
pub(super) fn cars_ahead(track: &Track, me: &Me, cars: &[&Vehicle], blocks: &mut Vec<Block>) {
    let (from, to) = (me.s + 1.0, me.s + me.nose + me.look());
    let middle = me.s + me.nose - me.length / 2.0;
    let here = track.line.at(middle);
    let ahead = flat(track.line.at(middle + 1.0) - here).normalize_or_zero();
    for v in cars {
        let far = v.pos.distance(here);
        // One beside it that is further back waits for it.
        let behind = far < 12.0 && (v.pos - here).dot(ahead) < 0.0;
        if far > me.look() + 20.0 || behind {
            continue;
        }
        let (length, wide) = (
            f64::from(v.length),
            f64::from(v.width) / 2.0 + HALF + CORNERS,
        );
        let fwd = DVec3::new(-v.yaw.sin(), 0.0, -v.yaw.cos());
        let half = (length / 2.0 - 1.0).max(0.0);
        // In the way of the car's rear or of its nose.
        let paths = [(&track.line, 0.0), (&track.front, NOSE)];
        let points = [-half, 0.0, half].map(|by| v.pos + fwd * by);
        let on = points.iter().flat_map(|&p| {
            paths.iter().filter_map(move |&(line, nose)| {
                let (s, off) = line.locate(p, from - nose, to - nose)?;
                let level = (line.at(s).y - p.y).abs() < LEVEL;
                let s = s + nose;
                let past = s >= to - 0.1 || s <= from + 0.1;
                (off < wide - 0.1 && !past && level).then_some(s)
            })
        });
        let Some(s) = on.reduce(f64::min) else {
            continue;
        };
        let dir = flat(track.line.at(s + 1.0) - track.line.at(s - 1.0)).normalize_or_zero();
        if me.bold && dir.dot(fwd) < 0.8 {
            continue;
        }
        blocks.push(Block {
            s,
            speed: velocity(v).dot(dir).max(0.0),
            back: 1.0 + STANDING,
            what: CAR,
        });
    }
}

/// How far from the place it meets the path a car's front is on `road`, less
/// than nothing once past, if it is on it.
fn comes(road: &Road, v: &Vehicle) -> Option<f64> {
    let (from, to) = (0.0, road.line.length());
    let (s, off) = road.line.locate(v.pos, from, to)?;
    let level = (road.line.at(s).y - v.pos.y).abs() < LEVEL;
    let way = flat(road.line.at(s + 1.0) - road.line.at(s - 1.0));
    let along = way.dot(velocity(v)) >= 0.0 && s > 0.0 && s < to;
    let on = off < 1.7 && level && along;
    on.then(|| road.meets - s - f64::from(v.length) / 2.0)
}

impl Rule {
    /// What it asks of the car now. `cars` are those near.
    pub fn asks(
        &mut self,
        graph: &RoadGraph,
        track: &Track,
        me: &Me,
        cars: &[&Vehicle],
        dt: f64,
    ) -> Option<Block> {
        let ahead = self.s - me.s - me.nose;
        if ahead > me.look() {
            return None;
        }
        if self.merge {
            return self.merges(me, ahead, cars);
        }
        // Over the line already.
        if ahead < -0.5 {
            return None;
        }
        let conn = &graph.connections[self.conn as usize];
        let waits = me.speed < 0.3 && ahead < 5.0;
        self.stood += if waits { dt } else { 0.0 };
        let line = |what| Block {
            s: self.s,
            speed: 0.0,
            back: SHORT_OF_LINE,
            what,
        };
        // Too close to stop, it carries on through.
        let late = ahead < me.speed * me.speed / (4.0 * BRAKING);
        let light = |c: ConnId, t: f64| match graph.nodes[conn.node as usize].control {
            Control::Signal(s) => Some(graph.signals[s as usize].light(c, t)),
            _ => None,
        };
        let own = light(self.conn, me.t);
        self.green = if own == Some(Light::Green) {
            self.green + dt
        } else {
            0.0
        };
        // One that has waited to turn does so before the others' green.
        let turns = own == Some(Light::Yellow) && self.stood > 3.0 && !self.others.is_empty();
        if own.is_some_and(|l| l != Light::Green) && !turns {
            return (!late).then_some(line("a light"));
        }
        if conn.stop && self.stood < 0.7 {
            return Some(line("a stop sign"));
        }
        if late && !conn.stop {
            return None;
        }
        // Not out into a junction with no room beyond it.
        let beyond = self.s + f64::from(conn.length);
        let mut full = Vec::new();
        cars_ahead(track, me, cars, &mut full);
        let full = full.iter().any(|b| {
            let within = b.s > self.s && b.s - 1.0 < beyond + me.length + 2.0;
            within && b.speed < 1.0
        });
        if full && self.stood < 20.0 {
            return Some(line("a full junction"));
        }
        let gap = (LET_BY - self.stood / 6.0).max(PUSHY);
        let taken = self.others.iter().any(|road| {
            let turn = graph.connections[road.conn as usize].turn;
            let light = light(road.conn, me.t);
            cars.iter().any(|v| {
                let Some(far) = comes(road, v) else {
                    return false;
                };
                let through = f64::from(graph.connections[road.conn as usize].length);
                // Its blinker tells that it goes another way.
                let signal = match v.signal {
                    Blinker::Off => turn == Turn::Straight,
                    Blinker::Left => matches!(turn, Turn::Left | Turn::UTurn),
                    Blinker::Right => turn == Turn::Right,
                };
                if far < -through - f64::from(v.length) {
                    return false;
                }
                if far <= 0.0 {
                    // On its way through.
                    return v.speed > 0.5 && signal;
                }
                let red = light.is_some_and(|l| l == Light::Red);
                // Standing at its line, it may be about to start.
                let starts = light == Some(Light::Green) && far < 12.0 && self.green < 4.0;
                let moves = v.speed > 0.5 || starts;
                signal && !red && moves && far / v.speed.max(3.0) < gap
            })
        });
        taken.then_some(line("others first"))
    }

    /// Behind the car that is first at the merge, if one is.
    fn merges(&self, me: &Me, ahead: f64, cars: &[&Vehicle]) -> Option<Block> {
        if ahead < 0.0 {
            return None;
        }
        let soon = |far: f64, speed: f64| far.max(0.0) / speed.max(3.0);
        let first = self.others.iter().flat_map(|road| {
            let ends = road.line.length() - road.meets;
            cars.iter().filter_map(move |v| {
                let far = comes(road, v)? + ends;
                (soon(far, v.speed) < soon(ahead, me.speed)).then(|| (far, v))
            })
        });
        // The last of those before it.
        let (far, v) = first.max_by(|a, b| a.0.total_cmp(&b.0))?;
        let block = Block {
            s: self.s - far - f64::from(v.length),
            speed: v.speed,
            back: 1.0,
            what: "a merge",
        };
        // Opened over the way there, not at once.
        let least = 0.6 * v.speed;
        let nose = me.s + me.nose;
        Some(match block.keeps(nose) {
            keeps if keeps < least && ahead > 15.0 => Block {
                s: nose + 1.0 + HEADWAY * least,
                speed: least,
                ..block
            },
            _ => block,
        })
    }
}

/// How far along the path, past `from` and up to `to`, it is clear of walls
/// and posts for a car with its `outline` that far either side; and where
/// something stands in it, if it does.
pub(super) fn clear(
    world: &WorldGround,
    track: &Track,
    (from, to): (f64, f64),
) -> (f64, Option<f64>) {
    let to = to.min(track.length());
    let mut s = from;
    while s < to {
        if let Some(at) = blocked(world, track, s, DVec3::ZERO) {
            return (s, Some(at));
        }
        s += 1.0;
    }
    (s.min(to), None)
}

/// How far along the path a wall or a post stands where the car would be with
/// its rear axle `s` meters along it, moved `aside`.
fn blocked(world: &WorldGround, track: &Track, s: f64, aside: DVec3) -> Option<f64> {
    let hit = |p: DVec3| {
        let walls = world.walls_near(p.x, p.z, HALF - 0.1);
        let posts = world.posts_near(p.x, p.z, HALF - 0.1);
        walls.iter().any(|w| w.meets(p.y)) || posts.iter().any(|q| q.meets(p.y))
    };
    let (rear, front) = (track.line.at(s) + aside, track.front.at(s) + aside);
    let body = [
        (0.0, rear),
        (NOSE / 2.0, rear.midpoint(front)),
        (NOSE, front),
    ];
    body.into_iter().find(|b| hit(b.1)).map(|b| s + b.0)
}

/// The way round what stands in the path from `at` on: the least to the side
/// there is, if there is any, with paved ground under the car all along, or
/// over a curb where `any` ground will do.
pub(super) fn round(world: &WorldGround, track: &Track, at: f64, any: bool) -> Option<Dodge> {
    let free = |s: f64| blocked(world, track, s, DVec3::ZERO).is_none();
    let from = at - 2.0 * NOSE;
    let mut on = (0..40).map(|k| at + f64::from(k));
    let to = on.find(|&s| (0..6).all(|k| free(s + f64::from(k))))?;
    let paved = |p: DVec3| {
        let under = world.ground.contact(p.x, p.z, p.y);
        under.is_some_and(|c| any || c.surface == Surface::Asphalt)
    };
    let fits = |by: &f64| {
        let mut along = (0..=(to - from) as u32).map(|k| from + f64::from(k));
        along.all(|s| {
            let right = right_at(&track.line, s);
            let p = track.line.at(s) + right * *by;
            let side = right * (HALF - 0.1) * by.signum();
            blocked(world, track, s, right * *by).is_none() && paved(p) && paved(p + side)
        })
    };
    let ways = (1..=DODGES).flat_map(|k| [-f64::from(k), f64::from(k)]);
    let by = ways.map(|k| k * 0.4).find(fits)?;
    Some(Dodge { from, to, by })
}

pub(super) fn wall(s: f64) -> Block {
    Block {
        s,
        speed: 0.0,
        back: SHORT_OF_WALL,
        what: "a wall",
    }
}

/// The path in the lane of `step`, beside the car at `at`, `s` meters along its
/// own path, with the road behind it for as far as a car there matters.
pub(super) fn beside(graph: &RoadGraph, step: Step, at: DVec3, s: f64) -> Option<Track> {
    let (mut all, mut up, mut first) = (vec![step], 0.0, step.lane);
    while up < 90.0 && all.len() < 30 {
        let Some(conn) = before(graph, first) else {
            break;
        };
        // The way into the lane it was the first of.
        all[0].via = graph.lanes[conn.from as usize]
            .outgoing
            .iter()
            .copied()
            .find(|&c| std::ptr::eq(&graph.connections[c as usize], conn));
        first = conn.from;
        all.insert(
            0,
            Step {
                lane: first,
                leg: None,
                via: None,
            },
        );
        up += f64::from(conn.length) + f64::from(graph.lanes[first as usize].length);
    }
    let path = &graph.lanes[step.lane as usize].path;
    let (along, off) = line(path).locate(at, 0.0, f64::INFINITY)?;
    // One that only begins ahead goes on back from there.
    let (first, dir) = route::at(path, 0.0);
    let short = flat(at - first).dot(flat(dir));
    let (along, off) = if along < 0.5 && short < 0.0 {
        (short, (flat(at - first) - flat(dir) * short).length())
    } else {
        (along, off)
    };
    // Far to the side it is not the next lane over.
    if off > 7.0 {
        return None;
    }
    let from = if up > 0.0 { s - 40.0 } else { s - 8.0 };
    Some(Track::new(graph, all, s - along - up, from))
}

/// Whether there is room beside the car to change over to `track`, for one
/// who takes a gap `share` as wide as is polite; else how fast the car in the
/// way goes.
pub(super) fn gap(track: &Track, me: &Me, cars: &[&Vehicle], share: f64) -> Result<(), f64> {
    let middle = me.s + me.nose - me.length / 2.0;
    let mut worst: Option<(f64, f64)> = None;
    for v in cars {
        let here = track.line.at(middle);
        if v.pos.distance(here) > 110.0 {
            continue;
        }
        let near = track.line.locate(v.pos, middle - 100.0, middle + 100.0);
        let Some((s, off)) = near else {
            continue;
        };
        if off > 1.8 || (track.line.at(s).y - v.pos.y).abs() > LEVEL {
            continue;
        }
        let far = s - middle;
        let free = far.abs() - (f64::from(v.length) + me.length) / 2.0;
        // The one behind sets the gap, and how fast it closes.
        let (follows, closing) = if far >= 0.0 {
            (me.speed, me.speed - v.speed)
        } else {
            (v.speed, v.speed - me.speed)
        };
        let need = 1.5 + share * (0.3 * follows + 2.0 * closing.max(0.0));
        if free < need && worst.is_none_or(|w| free < w.0) {
            worst = Some((free, v.speed));
        }
    }
    worst.map_or(Ok(()), |(_, speed)| Err(speed))
}
