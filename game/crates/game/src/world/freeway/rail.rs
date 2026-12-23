//! Guard rails: from the end of a bridge's wall that faces traffic back
//! along the edge of the road, so a car that leaves the road before the
//! bridge does not get behind the wall. One function, `rails`, says where
//! they stand, for drawing them and for the car to meet.

use super::median::Sides;
use crate::ground::{raised, DeckEdge, PAST_EDGE};
use crate::world::shape::right_of;
use crate::world::{ground, roads, Geometry, TileId};
use bevy::math::{DVec2, DVec3, Vec2};
use bevy::prelude::Color;
use ground::Surface;
use pitstop_map::{
    graph::{RoadClass, RoadGraph, SegId},
    ground::{inside, Patch},
    street::LIFT,
    tile::{tile_of, TILE_SIZE},
};

/// Meters between a rail's points; a post stands at each.
const STEP: f64 = 2.0;
/// How far one runs back on freeways and ramps, and on other roads: a car
/// that leaves a freeway before it, 5 degrees off its way, is 9 m to the side
/// by the time it is at the wall.
const LENGTH: f64 = 100.0;
const SHORT: f64 = 60.0;
/// How far from a wall's start what matters to its rail lies.
const REACH: f64 = LENGTH + 30.0;
/// And how far from one of its points.
const BY: f64 = 6.0;
/// How far it stands off the pavement.
const BESIDE: f64 = 0.3;
/// Over its last steps it turns this far away from the road, and over the
/// very last it goes down into the ground.
const TURN: usize = 5;
const AWAY: f64 = 1.5;
const SINK: usize = 2;
/// How many times each point is brought into line with the ones beside it.
const EASE: usize = 12;
const DOWN: f64 = 0.8;
/// How far to the side the pavement's edge may move from one point to the
/// next, and how far to a side another bridge's wall may start for a rail to
/// run into it. Further off is a mouth.
const SHIFT: f64 = 1.5;
/// A rail stops where two roads come this close, as at the nose of a ramp,
/// but one that starts between two sides of a freeway needs only so much.
const ROOM: f64 = 2.0;
const TIGHT: f64 = 2.0 * BESIDE;
/// The least from the middle of a lane, or of the way through a joint, to a
/// rail: half a car and some room.
const PASS: f64 = 1.2;
/// The widest slot between two bridges side by side, and how far one may
/// start before the other, m.
const SLOT: f64 = 14.0;
const STAGGER: f64 = 15.0;
/// Roads further apart in height than this do not meet, m.
const LEVEL: f64 = 2.0;

/// One piece of a rail, from post to post.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rail {
    pub edge: DeckEdge,
    /// Whether it goes down into the ground, where it holds no car.
    pub end: bool,
}

/// A corner of a bridge's deck, where a wall may start or end.
#[derive(Clone, Copy)]
pub struct Corner {
    bridge: SegId,
    pub at: DVec3,
    /// Off the deck to its side, and off its end along the road.
    pub out: DVec2,
    pub back: DVec2,
    /// Whether traffic comes to the bridge along this side of the road.
    facing: bool,
    /// How far the rail from here runs back.
    length: f64,
}

pub fn flat(p: DVec3) -> DVec2 {
    DVec2::new(p.x, p.z)
}

fn corners(graph: &RoadGraph, lo: DVec2, hi: DVec2) -> impl Iterator<Item = Corner> + '_ {
    let near = graph.segments_near(lo, hi).into_iter();
    let bridges = near.filter(|&s| graph.segments[s as usize].bridge);
    bridges.flat_map(|id| {
        let segment = &graph.segments[id as usize];
        let line = &segment.centerline;
        let n = line.len();
        let half = f64::from(segment.width) / 2.0;
        [(line[0], line[1], true), (line[n - 1], line[n - 2], false)]
            .into_iter()
            .flat_map(move |(end, next, first)| {
                let back = (flat(end) - flat(next)).normalize_or_zero();
                [-1.0, 1.0].map(|side| {
                    // `perp` is to the right, as z runs south: of one coming
                    // off the bridge, so to the left of one coming to it.
                    let out = back.perp() * side;
                    Corner {
                        bridge: id,
                        at: end + DVec3::new(out.x, 0.0, out.y) * half + DVec3::Y * LIFT,
                        out,
                        back,
                        facing: match segment.oneway {
                            true => first,
                            false => side < 0.0,
                        },
                        length: match segment.class {
                            RoadClass::Motorway | RoadClass::Ramp => LENGTH,
                            _ => SHORT,
                        },
                    }
                })
            })
    })
}

/// The pavement under a point.
#[derive(Clone, Copy)]
pub struct Under {
    y: f64,
    /// On a bridge.
    raised: bool,
    /// In an intersection of streets.
    street: bool,
}

/// The pavement between roads.
pub struct Joint {
    /// The box it fills.
    lo: DVec2,
    hi: DVec2,
    outline: Vec<DVec2>,
    patch: Patch,
    /// Whether it has walls of its own, as a deck does.
    raised: bool,
    /// Whether streets meet there.
    street: bool,
}

/// The pavement and the bridges near a tile, or near one corner of a bridge.
pub struct Around<'a> {
    /// Each piece of road from one point to the next, half its width, and
    /// whether it is on a bridge.
    pieces: Vec<(DVec3, DVec3, f64, bool)>,
    /// The middle of each lane and each way through a joint, point to point.
    ways: Vec<(DVec3, DVec3)>,
    joints: Vec<&'a Joint>,
    pub corners: Vec<Corner>,
}

/// Whether the line from `a` to `b` may come into the box from `lo` to `hi`.
pub fn boxed(lo: DVec2, hi: DVec2, a: DVec3, b: DVec3) -> bool {
    let (a, b) = (flat(a), flat(b));
    a.min(b).cmplt(hi).all() && a.max(b).cmpgt(lo).all()
}

/// The joints and intersections in the box from `lo` to `hi`.
pub fn joints(graph: &RoadGraph, lo: DVec2, hi: DVec2) -> Vec<Joint> {
    let fast = |s: &SegId| {
        let class = graph.segments[*s as usize].class;
        matches!(class, RoadClass::Motorway | RoadClass::Ramp)
    };
    let near = graph.nodes_near(lo, hi).into_iter();
    let nodes = near.map(|n| (n, &graph.nodes[n as usize]));
    let nodes = nodes.filter(|(_, node)| boxed(lo, hi, node.pos, node.pos));
    nodes
        .map(|(n, node)| {
            let outline = roads::outline(graph, n);
            let at = flat(node.pos);
            let patch = Patch::new(graph, n);
            Joint {
                lo: outline.iter().fold(at, |lo, &p| lo.min(p)),
                hi: outline.iter().fold(at, |hi, &p| hi.max(p)),
                outline,
                raised: raised(graph, n, &patch),
                patch,
                street: node.segments.len() > 2 && !node.segments.iter().all(fast),
            }
        })
        .collect()
}

impl<'a> Around<'a> {
    pub fn new(graph: &RoadGraph, joints: &'a [Joint], lo: DVec2, hi: DVec2) -> Self {
        let segments = graph.segments_near(lo, hi).into_iter();
        let segments = segments.map(|s| &graph.segments[s as usize]);
        let pieces = segments.flat_map(|s| {
            let half = f64::from(s.width) / 2.0;
            let pieces = s.centerline.windows(2);
            pieces.map(move |w| (w[0], w[1], half, s.bridge))
        });
        let lanes = graph.lanes_near(lo, hi).into_iter();
        let lanes = lanes.map(|l| &graph.lanes[l as usize].path);
        let turns = graph.connections_near(lo, hi).into_iter();
        let turns = turns.map(|c| &graph.connections[c as usize].path);
        let ways = lanes.chain(turns);
        let ways = ways.flat_map(|path| path.windows(2).map(|w| (w[0], w[1])));
        let corners = corners(graph, lo, hi).filter(|c| boxed(lo, hi, c.at, c.at));
        Self {
            pieces: pieces.filter(|&(a, b, ..)| boxed(lo, hi, a, b)).collect(),
            ways: ways.filter(|&(a, b)| boxed(lo, hi, a, b)).collect(),
            joints: joints.iter().collect(),
            corners: corners.collect(),
        }
    }

    /// What of it lies within `reach` of `p`.
    pub fn near(&self, p: DVec2, reach: f64) -> Self {
        let (lo, hi) = (p - reach, p + reach);
        let pieces = self.pieces.iter().copied();
        let ways = self.ways.iter().copied();
        let joints = self.joints.iter().copied();
        let corners = self.corners.iter().copied();
        Self {
            pieces: pieces
                .filter(|&(a, b, half, _)| boxed(lo - half, hi + half, a, b))
                .collect(),
            ways: ways.filter(|&(a, b)| boxed(lo, hi, a, b)).collect(),
            joints: joints
                .filter(|j| j.lo.cmplt(hi).all() && j.hi.cmpgt(lo).all())
                .collect(),
            corners: corners.filter(|c| boxed(lo, hi, c.at, c.at)).collect(),
        }
    }

    /// The pavement at `p` on the level of `y`.
    pub fn under(&self, p: DVec2, y: f64) -> Option<Under> {
        let roads = self.pieces.iter().filter_map(|&(a, b, half, raised)| {
            let d = flat(b) - flat(a);
            let t = ((p - flat(a)).dot(d) / d.length_squared().max(1e-9)).clamp(0.0, 1.0);
            let on = p.distance_squared(flat(a) + d * t) < half * half;
            let y = a.y + (b.y - a.y) * t + LIFT;
            on.then_some(Under {
                y,
                raised,
                street: false,
            })
        });
        let between = self.joints.iter().filter_map(|j| {
            inside(&j.outline, p).then(|| Under {
                y: j.patch.height(p) + LIFT,
                raised: j.raised,
                street: j.street,
            })
        });
        let off = |u: &Under| (u.y - y).abs();
        let found = roads.chain(between).filter(|u| off(u) < LEVEL);
        found.min_by(|a, b| off(a).total_cmp(&off(b)))
    }

    /// Whether no car's way passes over `p`, or too close to it.
    pub fn clear(&self, p: DVec2, y: f64) -> bool {
        self.ways.iter().all(|&(a, b)| {
            let d = flat(b) - flat(a);
            let t = ((p - flat(a)).dot(d) / d.length_squared().max(1e-9)).clamp(0.0, 1.0);
            let off = p.distance_squared(flat(a) + d * t);
            off > PASS * PASS || (a.y + (b.y - a.y) * t - y).abs() > LEVEL
        })
    }

    /// Whether a wall starts at `corner`, as `deck_edges` has it: not where
    /// other pavement lies just past it.
    pub fn walled(&self, corner: &Corner) -> bool {
        [0.1, STEP].into_iter().all(|on| {
            let past = flat(corner.at) - corner.back * on + corner.out * PAST_EDGE;
            self.under(past, corner.at.y).is_none()
        })
    }

    /// The edge of the pavement near `p`, toward `out`, and what is paved
    /// just inside it.
    fn edge(&self, p: DVec2, out: DVec2, y: f64) -> Option<(DVec2, Under)> {
        let at = |x: f64| self.under(p + out * x, y);
        let mut last = (-SHIFT, at(-SHIFT)?);
        for k in 1..=12 {
            let x = SHIFT * (f64::from(k) / 6.0 - 1.0);
            let Some(under) = at(x) else {
                // Between the two: halve it, to a centimeter or two.
                let mut past = x;
                for _ in 0..4 {
                    let x = (last.0 + past) / 2.0;
                    match at(x) {
                        Some(under) => last = (x, under),
                        None => past = x,
                    }
                }
                return Some((p + out * last.0, last.1));
            };
            last = (x, under);
        }
        None
    }

    /// The points of the rail that runs back from `corner`: where it stands,
    /// the way off the road there, and whether that is on a bridge. Also
    /// whether it ends at another bridge's wall.
    fn run(&self, corner: &Corner) -> (Vec<(DVec3, DVec2, bool)>, bool) {
        let mut points = vec![(corner.at, corner.out, true)];
        let side = corner.back.perp().dot(corner.out).signum();
        let (mut edge, mut y, mut back) = (flat(corner.at), corner.at.y, corner.back);
        let mut need = ROOM;
        for k in 1..=(corner.length / STEP) as u32 {
            let (next, out) = (edge + back * STEP, back.perp() * side);
            let here = self.near(next, BY);
            // Neither the piece from the last point to `p` nor `p` in a way.
            let last = flat(points[points.len() - 1].0);
            let clear = |p: DVec2, y: f64| here.clear(p, y) && here.clear((last + p) / 2.0, y);
            let wall = here.corners.iter().find(|c| {
                c.bridge != corner.bridge
                    && c.back.dot(back) < -0.5
                    && c.out.dot(out) > 0.5
                    && (c.at.y - y).abs() < LEVEL
                    && (flat(c.at) - edge).dot(back) < STEP * 1.5
                    && flat(c.at).distance(next) < SHIFT + STEP
                    && here.walled(c)
            });
            if let Some(wall) = wall {
                if !clear(flat(wall.at), y) {
                    break;
                }
                points.push((wall.at, out, true));
                return (points, true);
            }
            let Some((found, under)) = here.edge(next, out, y) else {
                break;
            };
            let room = |x: f64| {
                (1..=4).all(|k| {
                    here.under(found + out * x * f64::from(k) / 4.0, y)
                        .is_none()
                })
            };
            if k == 1 && !room(ROOM) {
                need = TIGHT;
            }
            // From the wall itself out to its place beside the pavement.
            let p = found + out * BESIDE * (f64::from(k) / 4.0).min(1.0);
            if under.street || !room(need) || !clear(p, under.y) {
                break;
            }
            back = (back * 3.0 + (found - edge).normalize_or_zero()).normalize();
            (edge, y) = (found, under.y);
            points.push((DVec3::new(p.x, y, p.y), out, under.raised));
        }
        (points, false)
    }

    /// The rail that runs back from `corner`.
    fn rail(&self, corner: &Corner) -> Vec<Rail> {
        let (mut points, joined) = self.run(corner);
        let n = points.len();
        // Where the pavement steps out, come out to it little by little.
        let here: Vec<Self> = points.iter().map(|p| self.near(flat(p.0), BY)).collect();
        for k in (0..EASE).flat_map(|_| 1..n - 1) {
            let (p, out, _) = points[k];
            let line = (flat(points[k - 1].0) + flat(points[k + 1].0)) / 2.0;
            let by = (line - flat(p)).dot(out);
            let to = flat(p) + out * by;
            let free = |p: DVec2, y: f64| {
                here[k].under(p + out * BESIDE, y).is_none() && here[k].clear(p, y)
            };
            if by > 0.0 && free(to, p.y) {
                points[k].0 = DVec3::new(to.x, p.y, to.y);
            }
        }
        let turn = if joined { 0 } else { TURN.min(n / 2) };
        for k in 0..turn {
            let (p, out, _) = &mut points[n - turn + k];
            let away = *out * AWAY * ((k + 1) as f64 / TURN as f64).powi(2);
            // A road beside it may leave less room.
            let to = flat(*p) + away;
            if self.under(to + *out, p.y).is_none() && self.clear(to, p.y) {
                *p += DVec3::new(away.x, 0.0, away.y);
            }
            if k + SINK >= turn {
                p.y -= DOWN * (k + SINK + 1 - turn) as f64 / SINK as f64;
            }
        }
        // A joint between bridges has a wall of its own.
        let pieces = points.windows(2).enumerate();
        let pieces = pieces.filter(|(_, w)| !(w[0].2 && w[1].2));
        pieces
            .map(|(k, w)| Rail {
                edge: DeckEdge {
                    a: w[0].0,
                    b: w[1].0,
                    inward: -DVec3::new(w[1].1.x, 0.0, w[1].1.y),
                },
                end: turn > 0 && k + 1 + SINK >= n,
            })
            .collect()
    }

    /// Where the bridge beside `corner` starts, if there is a slot between
    /// the two: the corner of its deck across from this one.
    fn across(&self, corner: &Corner) -> Option<DVec3> {
        let from = flat(corner.at);
        let slots = self.corners.iter().filter(|c| {
            let to = flat(c.at) - from;
            c.bridge != corner.bridge
                && c.out.dot(corner.out) < -0.9
                && (0.5..SLOT).contains(&to.dot(corner.out))
                && to.dot(corner.back).abs() < STAGGER
                && (c.at.y - corner.at.y).abs() < LEVEL
                // One rail for a slot between two that traffic comes to.
                && !(c.facing && c.bridge < corner.bridge)
                && self.walled(c)
                && (1..8).all(|k| {
                    let p = corner.at.lerp(c.at, f64::from(k) / 8.0);
                    self.under(flat(p), p.y).is_none() && self.clear(flat(p), p.y)
                })
        });
        // Level with this road, unless traffic comes to the other too.
        let slots = slots.map(|c| match c.facing {
            true => c.at,
            false => c.at.with_y(corner.at.y),
        });
        slots.min_by(|a, b| a.distance(corner.at).total_cmp(&b.distance(corner.at)))
    }
}

/// The rails in tile `tile`: the pieces whose middle lies in it.
pub fn rails(graph: &RoadGraph, (tx, tz): TileId) -> Vec<Rail> {
    let lo = DVec2::new(f64::from(tx), f64::from(tz)) * TILE_SIZE;
    let hi = lo + TILE_SIZE;
    // Those whose rails may reach the tile.
    let far = LENGTH + 5.0;
    let walls = corners(graph, lo - far, hi + far).filter(|c| c.facing);
    let walls: Vec<Corner> = walls
        .filter(|c| boxed(lo - far, hi + far, c.at, c.at))
        .collect();
    let mut found = Vec::new();
    if walls.is_empty() {
        return found;
    }
    let (lo, hi) = (lo - far - REACH, hi + far + REACH);
    let joints = joints(graph, lo, hi);
    let tile = Around::new(graph, &joints, lo, hi);
    let sides = Sides::new(graph, lo, hi);
    for corner in &walls {
        let around = tile.near(flat(corner.at), REACH);
        if !around.walled(corner) || sides.arm(&around, corner).is_some() {
            continue;
        }
        let rail = around.rail(corner);
        // One that starts in an intersection has none.
        if rail.is_empty() {
            continue;
        }
        found.extend(
            rail.into_iter()
                .filter(|r| r.edge.a.distance(r.edge.b) > 0.01),
        );
        if let Some(to) = around.across(corner) {
            let n = (corner.at.distance(to) / STEP).ceil();
            let at = |k: f64| corner.at.lerp(to, k / n);
            found.extend((0..n as usize).map(|k| Rail {
                edge: DeckEdge {
                    a: at(k as f64),
                    b: at(k as f64 + 1.0),
                    inward: DVec3::new(corner.back.x, 0.0, corner.back.y),
                },
                end: false,
            }));
        }
    }
    found.retain(|r| {
        let middle = (r.edge.a + r.edge.b) / 2.0;
        tile_of(middle.x, middle.z) == (tx, tz)
    });
    found
}

/// The two ridges of a rail's steel, from its lower edge up: how high over
/// the road and how far out of its middle, m.
const STEEL: [(f64, f64); 5] = [
    (0.42, 0.0),
    (0.5, 0.08),
    (0.59, 0.0),
    (0.68, 0.08),
    (0.76, 0.0),
];
/// How far from the rail's middle its steel hangs, on each side of the posts.
const HANG: f64 = 0.05;
/// Half a post's width across the rail and along it, how high it stands, and
/// how far it goes down: the ground beside a road lies lower.
const POST: [f64; 2] = [0.04, 0.07];
const TOP: f64 = 0.72;
const FOOT: f64 = 1.6;
/// Draws `rails`.
pub fn build(geometry: &mut Geometry, rails: &[Rail]) {
    let steel = ground::road(Surface::Rail, 0, 0.5, 0.0, 0.0);
    for &Rail { edge, .. } in rails {
        let (a, b) = (edge.a, edge.b);
        let right = right_of(a, b);
        let length = (b - a).length();
        // A strip from `a` to `b`, from one edge of it to the other.
        let mut strip = |[p, q]: [(f64, f64); 2], toward: DVec3| {
            let at = |o: DVec3, (y, x): (f64, f64)| o + right * x + DVec3::Y * y;
            let corners = [at(a, p), at(b, p), at(b, q), at(a, q)];
            let along = [0.0, length, length, 0.0];
            let corner = |k: usize| (corners[k], Vec2::new(0.0, along[k] as f32), steel);
            roads::face(geometry, [0, 1, 2, 3].map(corner), toward);
        };
        for side in [-1.0, 1.0] {
            for w in STEEL.windows(2) {
                let ridge = [w[0], w[1]].map(|(y, x)| (y, side * (x + HANG)));
                let up = (w[0].1 - w[1].1) / (w[1].0 - w[0].0);
                strip(ridge, right * side + DVec3::Y * up);
            }
        }
        post(geometry, a, right, steel);
    }
}

fn post(geometry: &mut Geometry, at: DVec3, right: DVec3, color: Color) {
    let ahead = DVec3::Y.cross(right);
    let [across, along] = POST;
    for (out, side) in [
        (right * across, ahead * along),
        (-right * across, ahead * along),
        (ahead * along, right * across),
        (-ahead * along, right * across),
    ] {
        let corner = |x: f64, y: f64| at + out + side * x + DVec3::Y * y;
        let corners = [(-1.0, -FOOT), (1.0, -FOOT), (1.0, TOP), (-1.0, TOP)];
        let corners = corners.map(|(x, y)| (corner(x, y), Vec2::ZERO, color));
        roads::face(geometry, corners, out);
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use pitstop_map::graph::*;
    use std::collections::{BTreeMap, BTreeSet};
    use std::time::{Duration, Instant};

    /// Two sides of a freeway on level ground, each 200 m of road, 60 m of
    /// bridge and 100 m of road with joints of 10 m between, their pavements
    /// 10 m wide and `gap` apart. The first runs north, right of x = 0.
    pub fn bridges(gap: f64) -> RoadGraph {
        let city = pitstop_map::fixtures::grid_city(1);
        let mut graph = RoadGraph::default();
        for side in [1.0, -1.0] {
            let x = side * (5.0 + gap / 2.0);
            // Along the way of its traffic.
            let at = |s: f64| DVec3::new(x, 0.0, if side > 0.0 { -s } else { s - 480.0 });
            for (from, to) in [(0.0, 200.0), (210.0, 270.0), (280.0, 380.0)] {
                // It ends at the node of its own number, and the first of a
                // side starts at one of the last two.
                let id = graph.segments.len() as u32;
                graph.segments.push(Segment {
                    from: if from == 0.0 { 6 + id / 3 } else { id - 1 },
                    to: id,
                    class: RoadClass::Motorway,
                    oneway: true,
                    centerline: vec![at(from), at(to)],
                    width: 10.0,
                    lanes_fwd: Vec::new(),
                    lanes_back: Vec::new(),
                    bridge: to == 270.0,
                    ..city.segments[0].clone()
                });
                let end = to == 380.0;
                let corners = [(-5.0, to), (5.0, to), (5.0, to + 10.0), (-5.0, to + 10.0)];
                let corners = corners.map(|(w, s)| flat(at(s)) + DVec2::X * w);
                graph.nodes.push(Node {
                    pos: at(to + 5.0),
                    outline: corners.into_iter().filter(|_| !end).collect(),
                    segments: if end { vec![id] } else { vec![id, id + 1] },
                    ..city.nodes[0].clone()
                });
            }
        }
        for id in [0, 3] {
            graph.nodes.push(Node {
                pos: graph.segments[id as usize].centerline[0],
                outline: Vec::new(),
                segments: vec![id],
                ..city.nodes[0].clone()
            });
        }
        graph
    }

    /// The start of a bridge's wall that faces traffic, and how cars leave
    /// the road before it.
    pub struct Wall {
        pub at: DVec3,
        /// From 20 places, 5 m apart, a car 1.4 m from the edge of the road
        /// and the way it goes: 10 degrees off the road's, toward the edge.
        pub cars: Vec<(DVec3, DVec3)>,
        bridge: Vec<DVec2>,
        half: f64,
        side: f64,
    }

    impl Wall {
        /// Whether `p` is beside the bridge, past the wall.
        pub fn behind(&self, p: DVec3) -> bool {
            let mut on = 0.0;
            let mut nearest = (f64::INFINITY, false);
            for w in self.bridge.windows(2) {
                let (d, to) = (w[1] - w[0], flat(p) - w[0]);
                let t = to.dot(d) / d.length_squared();
                let near = w[0] + d * t.clamp(0.0, 1.0);
                let off = flat(p).distance(near);
                if off < nearest.0 {
                    let past = (0.0..=1.0).contains(&t) && on + t * d.length() < 30.0;
                    let out = d.perp().dot(to) * self.side > 0.0;
                    nearest = (off, past && out && off > self.half + 0.3);
                }
                on += d.length();
            }
            nearest.1
        }
    }

    /// Whether traffic comes to the wall at `c` over pavement on the ground.
    /// A joint between bridges has walls of its own, that go on from it.
    fn starts(around: &Around, c: &Corner) -> bool {
        let before = flat(c.at) + c.back * 0.5 - c.out * 0.5;
        let ground = |j: &&Joint| {
            let level = (j.patch.height(before) + LIFT - c.at.y).abs() < LEVEL;
            level && !j.raised && inside(&j.outline, before)
        };
        c.facing && around.walled(c) && around.joints.iter().any(|j| ground(j))
    }

    /// The starts of walls of freeways' and ramps' bridges, but for those
    /// that another bridge's rail runs to.
    pub fn walls(graph: &RoadGraph) -> Vec<Wall> {
        let (lo, hi) = (DVec2::NEG_INFINITY, DVec2::INFINITY);
        let joints = joints(graph, lo, hi);
        let map = Around::new(graph, &joints, lo, hi);
        let mut walls = Vec::new();
        for c in &map.corners {
            let bridge = &graph.segments[c.bridge as usize];
            let around = map.near(flat(c.at), REACH);
            let fast = matches!(bridge.class, RoadClass::Motorway | RoadClass::Ramp);
            if !fast || !starts(&around, c) || around.run(c).1 {
                continue;
            }
            // Back along the edge of the road.
            let turn = c.back.perp().dot(c.out).signum();
            let (mut edge, mut y, mut back) = (flat(c.at), c.at.y, c.back);
            let cars = (0..20).map(|_| {
                let out = back.perp() * turn;
                let (sin, cos) = 10.0_f64.to_radians().sin_cos();
                let way = out * sin - back * cos;
                let from = edge - way * 8.0;
                let car = (DVec3::new(from.x, y, from.y), DVec3::new(way.x, 0.0, way.y));
                let next = edge + back * 5.0;
                let (found, on) = around
                    .edge(next, out, y)
                    .map_or((next, y), |(p, u)| (p, u.y));
                back = (back + (found - edge).normalize()).normalize();
                (edge, y) = (found, on);
                car
            });
            let cars = cars.collect();
            let mut line: Vec<DVec2> = bridge.centerline.iter().map(|&p| flat(p)).collect();
            if line[0].distance(flat(c.at)) > line[line.len() - 1].distance(flat(c.at)) {
                line.reverse();
            }
            walls.push(Wall {
                at: c.at,
                cars,
                side: (line[1] - line[0]).perp().dot(c.out).signum(),
                bridge: line,
                half: f64::from(bridge.width) / 2.0,
            });
        }
        walls
    }

    pub fn all(graph: &RoadGraph) -> Vec<Rail> {
        let tiles = (-2..=1).flat_map(|x| (-2..=1).map(move |z| (x, z)));
        tiles.flat_map(|tile| rails(graph, tile)).collect()
    }

    #[test]
    fn a_rail_runs_back_along_the_road_from_each_wall_that_faces_traffic() {
        let rails = all(&bridges(30.0));
        // Too far apart for a slot: two rails before each bridge.
        for (x, z) in [(20.0, -210.0), (-20.0, -270.0)] {
            for side in [-5.0, 5.0] {
                let wall = DVec3::new(x + side, LIFT, z);
                let starts = rails.iter().filter(|r| r.edge.a.distance(wall) < 1e-6);
                assert_eq!(starts.count(), 1, "from {wall}");
            }
        }
        let length: f64 = rails.iter().map(|r| r.edge.a.distance(r.edge.b)).sum();
        assert!((length - 4.0 * LENGTH).abs() < 4.0, "{length} m");
        for r in &rails {
            // None on the pavement, and none past the bridges.
            let off = (r.edge.b.x.abs() - 20.0).abs();
            assert!(
                (5.0..=5.0 + BESIDE + AWAY).contains(&off),
                "at {}",
                r.edge.b
            );
            let before = if r.edge.b.x > 0.0 {
                r.edge.b.z + 210.0
            } else {
                -270.0 - r.edge.b.z
            };
            assert!((-0.1..LENGTH + 0.1).contains(&before), "at {}", r.edge.b);
            // Its last pieces turn away and go down.
            let last = before > LENGTH - STEP * SINK as f64 + 0.1;
            assert_eq!(r.end, last, "at {}", r.edge.b);
            assert_eq!(r.edge.b.y < 0.0, last, "at {}", r.edge.b);
        }
    }

    #[test]
    fn a_rail_closes_the_slot_between_two_bridges() {
        let rails = all(&bridges(12.0));
        let across = rails
            .iter()
            .filter(|r| (r.edge.a.z - r.edge.b.z).abs() < 1e-6);
        let mut ends: Vec<(f64, f64, f64)> = across
            .map(|r| (r.edge.a.z, r.edge.a.x, r.edge.b.x))
            .collect();
        ends.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let widths = |z: f64| -> f64 {
            let at = ends.iter().filter(|e| (e.0 - z).abs() < 1e-6);
            at.map(|e| (e.1 - e.2).abs()).sum()
        };
        assert!((widths(-210.0) - 12.0).abs() < 1e-6, "{ends:?}");
        assert!((widths(-270.0) - 12.0).abs() < 1e-6, "{ends:?}");
    }

    #[test]
    fn a_rail_stops_before_the_mouth_of_a_ramp() {
        let mut graph = bridges(30.0);
        // A ramp from the right joins 30 m before the bridge.
        let mut ramp = graph.segments[0].clone();
        ramp.class = RoadClass::Ramp;
        ramp.centerline = [80.0, 24.0].map(|x| DVec3::new(x, 0.0, -180.0)).to_vec();
        ramp.width = 6.0;
        graph.segments.push(ramp);
        let rails = all(&graph);
        let right = rails.iter().filter(|r| r.edge.b.x > 20.0);
        let back = right.map(|r| r.edge.b.z).fold(f64::NEG_INFINITY, f64::max);
        assert!((-206.0..-183.0).contains(&back), "to {back}");
        let left = rails.iter().filter(|r| (0.0..20.0).contains(&r.edge.b.x));
        let back = left.map(|r| r.edge.b.z).fold(f64::NEG_INFINITY, f64::max);
        assert!((back + 210.0 - LENGTH).abs() < 0.1, "to {back}");
    }

    /// On the map pack at `PITSTOP_PACK`: how many walls start bare in the
    /// face of traffic and how many slots between bridges are open, without
    /// the rails and with them, and that no rail stands in a car's way. Run
    /// with `PITSTOP_PACK=<pack> cargo test -p pitstop-game rails_on_the_map
    /// -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn rails_on_the_map() {
        let pack = std::env::var("PITSTOP_PACK").unwrap();
        let graph = pitstop_map::pack::Pack::open(pack).unwrap().graph();
        let joints = joints(&graph, DVec2::NEG_INFINITY, DVec2::INFINITY);
        let map = Around::new(&graph, &joints, DVec2::NEG_INFINITY, DVec2::INFINITY);
        let near = |c: &Corner| {
            let (x, z) = tile_of(c.at.x, c.at.z);
            (-1..=1).flat_map(move |i| (-1..=1).map(move |k| (x + i, z + k)))
        };
        let tiles: BTreeSet<TileId> = map.corners.iter().flat_map(near).collect();
        let (mut all, mut slowest) = (Vec::new(), Duration::ZERO);
        for &tile in &tiles {
            let start = Instant::now();
            all.extend(rails(&graph, tile));
            slowest = slowest.max(start.elapsed());
        }
        let km: f64 = all.iter().map(|r| r.edge.a.distance(r.edge.b)).sum::<f64>() / 1000.0;
        println!(
            "{} pieces, {km:.1} km; the slowest tile {slowest:?}",
            all.len()
        );

        let mut table: BTreeMap<String, [usize; 4]> = BTreeMap::new();
        for c in &map.corners {
            let around = map.near(flat(c.at), REACH);
            let (points, joined) = around.run(c);
            if !starts(&around, c) {
                continue;
            }
            // A slot: 6 m along the bridge, another's deck a little way out.
            let deck = |x: f64| around.under(flat(c.at) - c.back * 6.0 + c.out * x, c.at.y);
            let next = (2..28).find_map(|k| deck(f64::from(k) / 2.0));
            let slot = deck(0.7).is_none() && next.is_some_and(|u| u.raised);
            let mut from_it = all.iter().filter(|r| r.edge.a.distance(c.at) < 1e-6);
            let bare = !joined && points.len() < 6;
            let open = slot && bare && from_it.all(|r| r.end);
            let class = format!("{:?}", graph.segments[c.bridge as usize].class);
            let row = table.entry(class).or_default();
            for (n, is) in row.iter_mut().zip([true, bare, slot, open]) {
                *n += usize::from(is);
            }
        }
        println!("bare walls before and after, open slots before and after: {table:#?}");

        for r in all.iter().filter(|r| !r.end) {
            let p = (r.edge.a + r.edge.b) / 2.0;
            let near = map.near(flat(p), BY);
            assert!(near.clear(flat(p), p.y), "in a car's way at {p}");
        }
    }
}
