//! The concrete barrier between the two sides of a freeway, wherever they
//! run close together. One function, `barriers`, says where it stands, for
//! drawing it and for the car to meet.

use super::rail::{boxed, flat, joints, Around, Corner};
use crate::ground::{BARRIER, PAST_EDGE};
use crate::world::shape::{length, right_of};
use crate::world::{ground, roads, Geometry, TileId};
use bevy::math::{DVec2, DVec3, Vec2};
use ground::Surface;
use pitstop_map::{
    graph::{NodeId, RoadClass, RoadGraph, Segment},
    street::LIFT,
    tile::{tile_of, TILE_SIZE},
};
use pitstop_vehicle::collide::Wall;

/// Meters between its points, at most.
const STEP: f64 = 6.0;
/// The widest gap between two pavements that has one in it, how far the two
/// may overlap, and how far apart in height they may be, m.
const CLOSE: f64 = 10.0;
const OVER: f64 = 3.0;
const LEVEL: f64 = 4.0;
/// Before a bridge it parts in two, one arm to the wall of each deck. An arm
/// is this many times as long as it goes to the side, within these, m.
const FLARE: f64 = 10.0;
const ARM: (f64, f64) = (6.0, 50.0);
/// How far around a tile what matters to its pieces lies.
const REACH: f64 = ARM.1 + 40.0;
/// How far from one of its points.
const BY: f64 = 6.0;
/// The longest break in it that it goes on over, m.
const BREAK: f64 = 30.0;
/// Its foot goes this far below the lower of the two roads, and where it
/// ends its last piece goes this far down.
const FOOT: f64 = 1.0;
/// Two sides this far apart in height have it at the edge of the higher one,
/// this far off its pavement, m.
const RETAINED: f64 = 0.4;
const AT_EDGE: f64 = 0.2;
const DOWN: f64 = 1.3;
/// Its outline above the foot, up one face: how far from its middle and how
/// high over the road, m.
const FACE: [(f64, f64); 3] = [(0.3, 0.08), (0.18, 0.33), (0.1, BARRIER)];

/// One piece of it, between two points level with the higher road.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Piece {
    pub a: DVec3,
    pub b: DVec3,
    /// How far below them its foot is.
    foot: f64,
    /// Whether it goes down into the ground, where it holds no car.
    pub end: bool,
}

impl Piece {
    /// What the car meets.
    pub fn wall(&self) -> Wall {
        Wall {
            a: flat(self.a),
            b: flat(self.b),
            base: self.a.y.min(self.b.y) - self.foot,
            top: self.a.y.max(self.b.y) + BARRIER,
        }
    }

    /// How far `p` is from it on the level.
    fn off(&self, p: DVec3) -> f64 {
        let (a, d) = (flat(self.a), flat(self.b) - flat(self.a));
        let t = (flat(p) - a).dot(d) / d.length_squared().max(1e-9);
        flat(p).distance(a + d * t.clamp(0.0, 1.0))
    }
}

/// A stretch of the left edge of one side of a freeway, from point to point.
struct Edge {
    a: DVec3,
    b: DVec3,
    /// The way to the left at each.
    left: [DVec3; 2],
    bridge: bool,
}

impl Edge {
    fn at(&self, t: f64) -> (DVec3, DVec3) {
        let left = self.left[0].lerp(self.left[1], t).normalize_or_zero();
        (self.a.lerp(self.b, t), left)
    }
}

/// Where the two sides of a freeway run past each other.
struct Gap {
    /// The middle of it, level with the higher road.
    middle: DVec3,
    /// How far below that the foot of a barrier goes.
    foot: f64,
    /// The edge of this side's pavement, and of the other's.
    edge: DVec3,
    across: DVec3,
    wide: f64,
    /// Whether each has a bridge's wall there.
    walls: [bool; 2],
    /// Of the two sides, the one that builds what they share.
    mine: bool,
}

/// The left edges of the freeways near a tile, or near a corner of a bridge.
pub struct Sides(Vec<Edge>);

/// The freeway that goes on from `node`, or comes to it: of several, the
/// one on the left.
fn freeway(graph: &RoadGraph, node: NodeId, on: bool) -> Option<&Segment> {
    let arms = graph.nodes[node as usize].segments.iter();
    let arms = arms.map(|&s| &graph.segments[s as usize]).filter(|s| {
        let end = if on { s.from } else { s.to };
        s.class == RoadClass::Motorway && s.oneway && end == node
    });
    // How far to the left of the way it goes the edge of it is.
    let left = |s: &Segment| {
        let line = &s.centerline;
        let n = line.len();
        let (p, q) = if on {
            (line[0], line[1])
        } else {
            (line[n - 1], line[n - 2])
        };
        let way = if on { q - p } else { p - q };
        let left = right_of(DVec3::ZERO, way) * -1.0;
        (p - graph.nodes[node as usize].pos).dot(left) + f64::from(s.width) / 2.0
    };
    arms.max_by(|a, b| left(a).total_cmp(&left(b)))
}

impl Sides {
    /// Those in the box from `lo` to `hi`.
    pub fn new(graph: &RoadGraph, lo: DVec2, hi: DVec2) -> Self {
        let mut edges = Vec::new();
        for id in graph.segments_near(lo, hi) {
            let segment = &graph.segments[id as usize];
            let line = &segment.centerline;
            let near = line.windows(2).any(|w| boxed(lo, hi, w[0], w[1]));
            if segment.class != RoadClass::Motorway || !segment.oneway || !near {
                continue;
            }
            // On over the joint to the next, with the points before and
            // after for the way it turns there.
            let before = freeway(graph, segment.from, false).map(|s| *s.centerline.last().unwrap());
            let next = freeway(graph, segment.to, true);
            let half = f64::from(segment.width) / 2.0;
            let mut points: Vec<(DVec3, f64)> = line.iter().map(|&p| (p, half)).collect();
            points.extend(next.map(|s| (s.centerline[0], f64::from(s.width) / 2.0)));
            let ways = before.into_iter().chain(points.iter().map(|p| p.0));
            let ways: Vec<DVec3> = ways.chain(next.map(|s| s.centerline[1])).collect();
            let ways: Vec<DVec3> = ways.windows(2).map(|w| -right_of(w[0], w[1])).collect();
            let skip = usize::from(before.is_some());
            let left = |k: usize| {
                let k = k + skip;
                let (last, next) = (ways.get(k.wrapping_sub(1)), ways.get(k));
                (last.copied().unwrap_or_default() + next.copied().unwrap_or_default())
                    .normalize_or_zero()
            };
            let edge = |k: usize| {
                let (p, half) = points[k];
                p + left(k) * half + DVec3::Y * LIFT
            };
            let arms = &graph.nodes[segment.to as usize].segments;
            let joint = arms.iter().all(|&s| graph.segments[s as usize].bridge);
            edges.extend((1..points.len()).map(|k| Edge {
                a: edge(k - 1),
                b: edge(k),
                left: [left(k - 1), left(k)],
                bridge: if k < line.len() {
                    segment.bridge
                } else {
                    joint
                },
            }));
        }
        edges.retain(|e| boxed(lo, hi, e.a, e.b) && e.a.distance(e.b) > 0.1);
        Self(edges)
    }

    /// The gap between the two sides at `t` of the way along `edge`.
    fn gap(&self, around: &Around, edge: &Edge, t: f64) -> Option<Gap> {
        let (e, left) = edge.at(t);
        let walled = |edge: &Edge, e: DVec3, left: DVec3| {
            let past = flat(e) + flat(left) * PAST_EDGE;
            edge.bridge && around.under(past, e.y).is_none()
        };
        let other = self.0.iter().filter_map(|other| {
            if other.left[0].dot(left) > -0.8 {
                return None;
            }
            // Where the line to the left from `e` meets it.
            let (d, to) = (flat(other.b - other.a), flat(other.a - e));
            let cross = flat(left).perp_dot(d);
            let (x, u) = (to.perp_dot(d) / cross, to.perp_dot(flat(left)) / cross);
            let q = other.at(u);
            let fits = (0.0..=1.0).contains(&u) && (-OVER..CLOSE).contains(&x);
            (fits && (q.0.y - e.y).abs() < LEVEL).then_some((x, q, other))
        });
        let (wide, (q, back), other) = other.min_by(|a, b| a.0.total_cmp(&b.0))?;
        let high = e.y.max(q.y);
        let way = left - back;
        // Where one side lies higher, at its edge, as on a retaining wall: a
        // car that leans on it there has its wheels on the pavement.
        let apart = ((e.y - q.y).abs() / RETAINED).min(1.0);
        let half = wide / 2.0;
        let by = (half - AT_EDGE).max(0.0) * apart * if e.y > q.y { -1.0 } else { 1.0 };
        let middle = (e + left * half).with_y(high);
        let edge_of_higher = middle + left * by;
        let near = around.near(flat(edge_of_higher), BY);
        let free = by != 0.0
            && near.clear(flat(edge_of_higher), high)
            && near.under(flat(edge_of_higher), high).is_none();
        Some(Gap {
            middle: if free { edge_of_higher } else { middle },
            foot: high - e.y.min(q.y) + FOOT,
            edge: e,
            across: q,
            wide,
            walls: [walled(edge, e, left), walled(other, q, back)],
            mine: way.x + way.z > 0.0,
        })
    }

    /// The gap at `p`, a point on the left edge of a freeway that has `out`
    /// to its left there, and the way along that edge that is most like `back`.
    fn beside(&self, around: &Around, p: DVec2, out: DVec2, back: DVec2) -> Option<(Gap, DVec2)> {
        let near = self.0.iter().filter(|e| flat(e.left[0]).dot(out) > 0.8);
        let near = near.map(|e| {
            let (a, d) = (flat(e.a), flat(e.b - e.a));
            let t = ((p - a).dot(d) / d.length_squared()).clamp(0.0, 1.0);
            (e, t, p.distance(a + d * t))
        });
        let (edge, t, off) = near.min_by(|a, b| a.2.total_cmp(&b.2))?;
        let gap = self.gap(around, edge, t).filter(|_| off < 1.0)?;
        let way = flat(edge.a - edge.b).normalize_or_zero();
        Some((gap, way * way.dot(back).signum()))
    }

    /// The arm to `corner`, where a bridge's wall starts beside the other
    /// side of the freeway: its points from there on, each with how far down
    /// its foot is, and whether it ends at the wall of the other side. It
    /// takes the place of a guard rail.
    pub fn arm(&self, around: &Around, corner: &Corner) -> Option<(Vec<(DVec3, f64)>, bool)> {
        let from = flat(corner.at) + corner.back;
        let (first, _) = self.beside(around, from, corner.out, corner.back)?;
        if first.walls[0] || !around.walled(corner) {
            return None;
        }
        let long = (first.wide / 2.0 * FLARE).clamp(ARM.0, ARM.1);
        let steps = (long / STEP).ceil();
        let mut points = vec![(corner.at, first.foot)];
        let (mut p, mut back, mut walled) = (flat(corner.at), corner.back, false);
        for k in 1..=steps as u32 {
            let (gap, way) = self.beside(around, p + back * long / steps, corner.out, back)?;
            (p, back, walled) = (flat(gap.edge), way, gap.walls[1]);
            // Where the other side has its wall already, up to that.
            let to = if walled { gap.across } else { gap.middle };
            let edge = gap.edge.with_y(to.y);
            points.push((edge.lerp(to, f64::from(k) / steps), gap.foot));
        }
        let clear = |p: DVec3| around.near(flat(p), BY).clear(flat(p), p.y);
        let clear = points.iter().all(|p| clear(p.0));
        clear.then_some((points, walled))
    }

    /// Whether a barrier stands in the middle of `gap`: it has no wall yet,
    /// and nothing drives or is paved there.
    fn stands(&self, around: &Around, gap: &Gap) -> bool {
        let p = flat(gap.middle);
        let near = around.near(p, BY);
        !gap.walls[0]
            && !gap.walls[1]
            && near.clear(p, gap.edge.y)
            && near.clear(p, gap.across.y)
            && (gap.wide < PAST_EDGE || near.under(p, gap.middle.y).is_none())
    }
}

/// The barrier in tile `tile`: the pieces whose middle lies in it.
pub fn barriers(graph: &RoadGraph, (tx, tz): TileId) -> Vec<Piece> {
    let lo = DVec2::new(f64::from(tx), f64::from(tz)) * TILE_SIZE;
    let hi = lo + TILE_SIZE;
    let sides = Sides::new(graph, lo - REACH, hi + REACH);
    if !sides
        .0
        .iter()
        .any(|e| boxed(lo - CLOSE, hi + CLOSE, e.a, e.b))
    {
        return Vec::new();
    }
    let joints = joints(graph, lo - REACH, hi + REACH);
    let around = Around::new(graph, &joints, lo - REACH, hi + REACH);
    let (lo, hi) = (lo - BREAK - 2.0 * STEP, hi + BREAK + 2.0 * STEP);
    let mut found = Vec::new();
    let piece = |a: (DVec3, f64), b: (DVec3, f64)| Piece {
        a: a.0,
        b: b.0,
        foot: a.1.max(b.1),
        end: false,
    };

    // The arms to the walls of bridges, with how far back each goes and its
    // last point, and where they meet the walls.
    let (mut arms, mut met) = (Vec::new(), Vec::new());
    let near = around.corners.iter();
    for corner in near.filter(|c| boxed(lo - ARM.1, hi + ARM.1, c.at, c.at)) {
        if let Some((points, walled)) = sides.arm(&around.near(flat(corner.at), REACH), corner) {
            let last = points[points.len() - 1];
            let long = (flat(last.0) - flat(corner.at)).dot(corner.back);
            arms.push((corner, long, last));
            met.push(corner.at);
            met.extend(walled.then_some(last.0));
            found.extend(points.windows(2).map(|w| piece(w[0], w[1])));
        }
    }
    // Between two arms, or beside the only one there is, the last point of
    // the nearest: the middle ends there.
    let parted = |gap: &Gap| {
        let p = gap.middle;
        let beside = arms.iter().filter_map(|&(c, long, last)| {
            let to = flat(p - c.at);
            let back = to.dot(c.back);
            let near = to.dot(c.out).abs() < CLOSE && (p.y - c.at.y).abs() < LEVEL;
            let side = flat(gap.across - gap.edge).dot(c.out) > 0.0;
            (near && (0.0..ARM.1).contains(&back)).then_some((side, back < long, last))
        });
        let beside: Vec<_> = beside.collect();
        let between = [true, false].into_iter().all(|side| {
            let mut of_it = beside.iter().filter(|arm| arm.0 == side).peekable();
            of_it.peek().is_none() || of_it.any(|arm| arm.1)
        });
        let ends = beside.iter().map(|arm| arm.2).filter(|_| between);
        ends.min_by(|a, b| a.0.distance(p).total_cmp(&b.0.distance(p)))
    };

    for edge in sides.0.iter().filter(|e| boxed(lo, hi, e.a, e.b)) {
        let steps = (flat(edge.b - edge.a).length() / STEP).ceil();
        let point = |k: u32| {
            let gap = sides.gap(&around, edge, f64::from(k) / steps)?;
            sides.stands(&around, &gap).then_some(gap)
        };
        let points: Vec<Option<Gap>> = (0..=steps as u32).map(point).collect();
        for w in points.windows(2) {
            let [Some(a), Some(b)] = w else { continue };
            let middle = (a.middle + b.middle) / 2.0;
            let clear = around.near(flat(middle), BY).clear(flat(middle), middle.y);
            let ends = [a, b].map(|gap| (parted(gap), (gap.middle, gap.foot)));
            let ends = match ends {
                [(Some(_), _), (Some(_), _)] => continue,
                [(a_part, a), (b_part, b)] => [a_part.unwrap_or(a), b_part.unwrap_or(b)],
            };
            if (a.mine || b.mine) && clear {
                found.push(piece(ends[0], ends[1]));
            }
        }
    }

    // The ends of pieces that nothing goes on from.
    let loose = |k: usize, p: DVec3| {
        let mut others = found.iter().enumerate().filter(|&(j, _)| j != k);
        !others.any(|(_, other)| other.off(p) < 1.0) && !met.contains(&p)
    };
    let ends = found.iter().enumerate();
    let ends = ends.flat_map(|(k, piece)| [piece.a, piece.b].map(|p| (k, p)));
    let mut ends: Vec<(usize, DVec3)> = ends.filter(|&(k, p)| loose(k, p)).collect();
    // It goes on over a short break, if nothing drives or is paved there.
    while let Some((k, from)) = ends.pop() {
        let next = ends.iter().enumerate().filter(|(_, end)| {
            let clear = |t: u32| {
                let p = from.lerp(end.1, f64::from(t) / 6.0);
                let near = around.near(flat(p), BY);
                near.clear(flat(p), p.y) && near.under(flat(p), p.y).is_none()
            };
            end.0 != k && from.distance(end.1) < BREAK && (1..6).all(clear)
        });
        let next = next.min_by(|a, b| from.distance(a.1 .1).total_cmp(&from.distance(b.1 .1)));
        if let Some((j, _)) = next {
            let (other, to) = ends.swap_remove(j);
            let foot = found[k].foot.max(found[other].foot);
            found.push(piece((from, foot), (to, foot)));
            continue;
        }
        // Else the piece goes down into the ground there.
        let piece = &mut found[k];
        piece.end = true;
        if piece.a == from {
            piece.a.y -= DOWN;
        } else {
            piece.b.y -= DOWN;
        }
    }
    found.retain(|piece| {
        let middle = (piece.a + piece.b) / 2.0;
        tile_of(middle.x, middle.z) == (tx, tz)
    });
    found
}

/// Draws `pieces`, in the concrete of the bridges' walls.
pub fn build(geometry: &mut Geometry, pieces: &[Piece]) {
    let color = ground::road(Surface::Deck, 0, 0.5, 0.0, 0.0);
    for piece in pieces {
        let (a, b) = (piece.a, piece.b);
        let right = right_of(a, b);
        let along = length(&[a, b]) as f32;
        let up = [(FACE[0].0, -piece.foot)].into_iter().chain(FACE);
        let down = up.clone().map(|(x, y)| (-x, y));
        let outline: Vec<_> = up.chain(down.rev()).collect();
        for w in outline.windows(2) {
            let [p, q] = [w[0], w[1]].map(|(x, y)| right * x + DVec3::Y * y);
            let out = (p + q).with_y(0.0) + DVec3::Y * f64::from(w[0].1 == w[1].1);
            let corners = [a + p, b + p, b + q, a + q];
            let uvs = [0.0, along, along, 0.0];
            let corner = |k: usize| (corners[k], Vec2::new(0.0, uvs[k]), color);
            roads::face(geometry, [0, 1, 2, 3].map(corner), out);
        }
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::ground::deck_edges;
    use crate::world::freeway::rail::tests::bridges;
    use std::collections::BTreeSet;
    use std::time::{Duration, Instant};

    fn all(graph: &RoadGraph) -> Vec<Piece> {
        let tiles = (-2..=1).flat_map(|x| (-2..=1).map(move |z| (x, z)));
        tiles.flat_map(|tile| barriers(graph, tile)).collect()
    }

    /// Whether the line from `p` to `q` crosses the one from `a` to `b`.
    fn crosses([p, q]: [DVec2; 2], [a, b]: [DVec2; 2]) -> bool {
        let side = |a: DVec2, b: DVec2, p: DVec2| (b - a).perp_dot(p - a) > 0.0;
        side(a, b, p) != side(a, b, q) && side(p, q, a) != side(p, q, b)
    }

    /// Places along the left edges of a map's freeways, where the other side
    /// is close.
    pub struct Place {
        /// The edge of this side's pavement, and of the other's.
        pub edge: DVec3,
        pub across: DVec3,
        /// The way traffic goes.
        pub ahead: DVec3,
        wide: f64,
        walled: bool,
        /// The left edge of the other side for as far as a car gets, along
        /// the way of its own traffic.
        other: Vec<[DVec3; 2]>,
    }

    impl Place {
        /// Whether `p` is on the other side of the freeway.
        pub fn crossed(&self, p: DVec3) -> bool {
            let beside = self.other.iter().filter_map(|&[a, b]| {
                let (d, to) = (flat(b - a), flat(p - a));
                let t = to.dot(d) / d.length_squared();
                let off = flat(p - a.lerp(b, t)).dot(flat(right_of(a, b)));
                ((0.0..=1.0).contains(&t) && (p.y - a.y).abs() < LEVEL).then_some(off)
            });
            let nearest = beside.min_by(|a, b| a.abs().total_cmp(&b.abs()));
            nearest.is_some_and(|off| off > 0.5)
        }
    }

    pub fn places(graph: &RoadGraph, every: f64) -> Vec<Place> {
        let (lo, hi) = (DVec2::NEG_INFINITY, DVec2::INFINITY);
        let joints = joints(graph, lo, hi);
        let map = Around::new(graph, &joints, lo, hi);
        let sides = Sides::new(graph, lo, hi);
        let mut places = Vec::new();
        let mut to = 0.0;
        for edge in &sides.0 {
            let long = flat(edge.b - edge.a).length();
            while to < long {
                let near = map.near(flat(edge.at(to / long).0), 40.0);
                if let Some(gap) = sides.gap(&near, edge, to / long) {
                    let other = sides.0.iter().filter(|e| {
                        e.left[0].dot(edge.left[0]) < 0.0 && e.a.distance(gap.edge) < 120.0
                    });
                    places.push(Place {
                        other: other.map(|e| [e.a, e.b]).collect(),
                        edge: gap.edge,
                        across: gap.across,
                        ahead: (edge.b - edge.a).with_y(0.0).normalize(),
                        wide: gap.wide,
                        walled: gap.walls[0] || gap.walls[1],
                    });
                }
                to += every;
            }
            to -= long;
        }
        places
    }

    #[test]
    fn it_runs_between_the_sides_and_parts_before_a_bridge() {
        let graph = bridges(4.0);
        let pieces = all(&graph);
        let solid: Vec<&Piece> = pieces.iter().filter(|p| !p.end).collect();
        // The two sides run past each other from 100 m to 380 m, on bridges
        // from 210 m to 270 m.
        for z in (107..210).chain(271..374) {
            let z = -f64::from(z) - 0.03;
            let line = [-2.01, 2.01].map(|x| DVec2::new(x, z));
            let shut = solid.iter().any(|p| crosses(line, [flat(p.a), flat(p.b)]));
            assert!(shut, "open at {z}");
        }
        for p in &pieces {
            let (a, b) = (p.a, p.b);
            assert!(a.x.abs() < 2.01 && b.x.abs() < 2.01, "on a road at {a}");
            let middle = (a.z + b.z) / 2.0;
            assert!(!(-269.9..-210.1).contains(&middle), "on a bridge at {a}");
            // Only the two ends of the freeway go down.
            assert_eq!(p.end, !(-374.0..-106.0).contains(&middle), "{a} to {b}");
        }
        // An arm to each corner of the two decks.
        for (x, z) in [(2.0, -210.0), (-2.0, -210.0), (2.0, -270.0), (-2.0, -270.0)] {
            let corner = DVec3::new(x, LIFT, z);
            let to = pieces.iter().filter(|p| p.a.distance(corner) < 1e-6);
            assert_eq!(to.count(), 1, "to {corner}");
        }
        assert!(all(&bridges(12.0)).is_empty(), "too far apart");
    }

    #[test]
    fn it_leaves_a_way_across_open() {
        let mut graph = bridges(4.0);
        let mut lane = pitstop_map::fixtures::grid_city(1).lanes[0].clone();
        lane.path = [-20.0, 20.0].map(|x| DVec3::new(x, 0.0, -150.0)).to_vec();
        graph.lanes.push(lane);
        let pieces = all(&graph);
        let near = pieces
            .iter()
            .map(|p| (p.a.z + 150.0).abs().min((p.b.z + 150.0).abs()));
        let near = near.fold(f64::INFINITY, f64::min);
        assert!((1.2..8.0).contains(&near), "{near} m from it");
        let down = pieces
            .iter()
            .filter(|p| p.end && (p.a.z + 150.0).abs() < 20.0);
        assert_eq!(down.count(), 2, "one end to each side of it");
    }

    /// On the map pack at `PITSTOP_PACK`: how much of the freeways whose
    /// sides run close together is open between them, without the barrier and
    /// with it, and that it stands in no car's way. Run with
    /// `PITSTOP_PACK=<pack> cargo test -p pitstop-game medians_on_the_map
    /// -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn medians_on_the_map() {
        let pack = std::env::var("PITSTOP_PACK").unwrap();
        let graph = pitstop_map::pack::Pack::open(pack).unwrap().graph();
        let places = places(&graph, 10.0);
        let near = |p: &Place| {
            let (x, z) = tile_of(p.edge.x, p.edge.z);
            (-1..=1).flat_map(move |i| (-1..=1).map(move |k| (x + i, z + k)))
        };
        let tiles: BTreeSet<TileId> = places.iter().flat_map(near).collect();
        let (mut pieces, mut walls, mut slowest) = (Vec::new(), Vec::new(), Duration::ZERO);
        for &tile in &tiles {
            let start = Instant::now();
            pieces.extend(barriers(&graph, tile));
            slowest = slowest.max(start.elapsed());
            walls.extend(
                deck_edges(&graph, tile)
                    .iter()
                    .map(|e| [flat(e.a), flat(e.b)]),
            );
        }
        let km = pieces.iter().map(|p| length(&[p.a, p.b])).sum::<f64>() / 1000.0;
        println!(
            "{} pieces, {km:.1} km; the slowest tile {slowest:?}",
            pieces.len()
        );

        let solid = pieces.iter().filter(|p| !p.end);
        let solid: Vec<_> = solid.map(|p| [flat(p.a), flat(p.b)]).collect();
        let shut = |by: &[[DVec2; 2]], place: &Place| {
            let left = flat(DVec3::Y.cross(place.ahead));
            // A little past the edges, where a wall may stand on them.
            let line = [
                flat(place.edge) - left * 1.6,
                flat(place.across) + left * 1.6,
            ];
            by.iter().any(|&wall| crosses(line, wall))
        };
        let [mut before, mut after] = [0, 0];
        for place in &places {
            let wall = shut(&walls, place);
            before += usize::from(!wall);
            if !wall && !shut(&solid, place) {
                after += 1;
                let Place {
                    edge, wide, walled, ..
                } = place;
                println!("open at {edge:.0}, {wide:.1} m wide, a bridge: {walled}");
            }
        }
        println!(
            "of {} places, open before {before}, after {after}",
            places.len()
        );

        let joints = joints(&graph, DVec2::NEG_INFINITY, DVec2::INFINITY);
        let map = Around::new(&graph, &joints, DVec2::NEG_INFINITY, DVec2::INFINITY);
        for piece in pieces.iter().filter(|p| !p.end) {
            for t in [0.0, 0.5, 1.0] {
                let p = piece.a.lerp(piece.b, t);
                let near = map.near(flat(p), BY);
                assert!(near.clear(flat(p), p.y), "in a car's way at {p}");
            }
        }
    }
}
