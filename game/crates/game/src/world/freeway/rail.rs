//! Guard rails: from the end of a bridge's wall that faces traffic back
//! along the edge of the road, so a car that leaves the road before the
//! bridge does not get behind the wall. One function, `rails`, says where
//! they stand, for drawing them and for the car to meet.

use crate::ground::{DeckEdge, PAST_EDGE};
use crate::world::shape::right_of;
use crate::world::{ground, roads, Geometry, TileId};
use bevy::math::{DVec2, DVec3, Vec2};
use bevy::prelude::Color;
use ground::Surface;
use pitstop_map::{
    graph::{NodeId, RoadClass, RoadGraph, SegId},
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
struct Corner {
    bridge: SegId,
    at: DVec3,
    /// Off the deck to its side, and off its end along the road.
    out: DVec2,
    back: DVec2,
    /// Whether traffic comes to the bridge along this side of the road.
    facing: bool,
    /// How far the rail from here runs back.
    length: f64,
}

fn flat(p: DVec3) -> DVec2 {
    DVec2::new(p.x, p.z)
}

fn corners(graph: &RoadGraph) -> impl Iterator<Item = Corner> + '_ {
    let bridges = (0..graph.segments.len()).filter(|&s| graph.segments[s].bridge);
    bridges.flat_map(|id| {
        let segment = &graph.segments[id];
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
                        bridge: id as SegId,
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
struct Under {
    y: f64,
    /// On a bridge.
    raised: bool,
    /// In an intersection of streets.
    street: bool,
}

/// The pavement between roads.
struct Joint {
    /// The box it fills.
    lo: DVec2,
    hi: DVec2,
    outline: Vec<DVec2>,
    patch: Patch,
    /// Whether streets meet there.
    street: bool,
}

/// The pavement and the bridges near a tile, or near one corner of a bridge.
struct Around<'a> {
    /// Each piece of road from one point to the next, half its width, and
    /// whether it is on a bridge.
    pieces: Vec<(DVec3, DVec3, f64, bool)>,
    /// The middle of each lane and each way through a joint, point to point.
    ways: Vec<(DVec3, DVec3)>,
    joints: Vec<&'a Joint>,
    corners: Vec<Corner>,
}

/// Whether the line from `a` to `b` may come into the box from `lo` to `hi`.
fn boxed(lo: DVec2, hi: DVec2, a: DVec3, b: DVec3) -> bool {
    let (a, b) = (flat(a), flat(b));
    a.min(b).cmplt(hi).all() && a.max(b).cmpgt(lo).all()
}

/// The joints and intersections in the box from `lo` to `hi`.
fn joints(graph: &RoadGraph, lo: DVec2, hi: DVec2) -> Vec<Joint> {
    let fast = |s: &SegId| {
        let class = graph.segments[*s as usize].class;
        matches!(class, RoadClass::Motorway | RoadClass::Ramp)
    };
    let nodes = graph.nodes.iter().enumerate();
    let nodes = nodes.filter(|(_, node)| boxed(lo, hi, node.pos, node.pos));
    nodes
        .map(|(n, node)| {
            let outline = roads::outline(graph, n as NodeId);
            let at = flat(node.pos);
            Joint {
                lo: outline.iter().fold(at, |lo, &p| lo.min(p)),
                hi: outline.iter().fold(at, |hi, &p| hi.max(p)),
                outline,
                patch: Patch::new(graph, n as NodeId),
                street: node.segments.len() > 2 && !node.segments.iter().all(fast),
            }
        })
        .collect()
}

impl<'a> Around<'a> {
    fn new(graph: &RoadGraph, joints: &'a [Joint], lo: DVec2, hi: DVec2) -> Self {
        let pieces = graph.segments.iter().flat_map(|s| {
            let half = f64::from(s.width) / 2.0;
            let pieces = s.centerline.windows(2);
            pieces.map(move |w| (w[0], w[1], half, s.bridge))
        });
        let lanes = graph.lanes.iter().map(|l| &l.path);
        let ways = lanes.chain(graph.connections.iter().map(|c| &c.path));
        let ways = ways.flat_map(|path| path.windows(2).map(|w| (w[0], w[1])));
        let corners = corners(graph).filter(|c| boxed(lo, hi, c.at, c.at));
        Self {
            pieces: pieces.filter(|&(a, b, ..)| boxed(lo, hi, a, b)).collect(),
            ways: ways.filter(|&(a, b)| boxed(lo, hi, a, b)).collect(),
            joints: joints.iter().collect(),
            corners: corners.collect(),
        }
    }

    /// What of it lies within `reach` of `p`.
    fn near(&self, p: DVec2, reach: f64) -> Self {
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
    fn under(&self, p: DVec2, y: f64) -> Option<Under> {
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
                raised: j.patch.elevated,
                street: j.street,
            })
        });
        let off = |u: &Under| (u.y - y).abs();
        let found = roads.chain(between).filter(|u| off(u) < LEVEL);
        found.min_by(|a, b| off(a).total_cmp(&off(b)))
    }

    /// Whether no car's way passes over `p`, or too close to it.
    fn clear(&self, p: DVec2, y: f64) -> bool {
        self.ways.iter().all(|&(a, b)| {
            let d = flat(b) - flat(a);
            let t = ((p - flat(a)).dot(d) / d.length_squared().max(1e-9)).clamp(0.0, 1.0);
            let off = p.distance_squared(flat(a) + d * t);
            off > PASS * PASS || (a.y + (b.y - a.y) * t - y).abs() > LEVEL
        })
    }

    /// Whether a wall starts at `corner`, as `deck_edges` has it: not where
    /// other pavement lies just past it.
    fn walled(&self, corner: &Corner) -> bool {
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
}

/// The rails in tile `tile`: the pieces whose middle lies in it.
pub fn rails(graph: &RoadGraph, (tx, tz): TileId) -> Vec<Rail> {
    let lo = DVec2::new(f64::from(tx), f64::from(tz)) * TILE_SIZE;
    let hi = lo + TILE_SIZE;
    // Those whose rails may reach the tile.
    let far = LENGTH + 5.0;
    let walls = corners(graph).filter(|c| c.facing);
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
    for corner in &walls {
        let around = tile.near(flat(corner.at), REACH);
        if !around.walled(corner) {
            continue;
        }
        let rail = around.rail(corner);
        found.extend(
            rail.into_iter()
                .filter(|r| r.edge.a.distance(r.edge.b) > 0.01),
        );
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
