//! Tall lamps along the freeways. The map has none, so they stand by rule,
//! as they really do: round the places where ramps join and leave, between
//! the two sides, on the barrier or the wall of a bridge, or beside the road
//! where they run apart, and up the first part of each ramp. The road between
//! is dark.

use super::median;
use super::signs::{tube, Roads, Sign};
use crate::ground::BARRIER;
use crate::world::lamps::Lamp;
use crate::world::shape::{length, right_of, station};
use crate::world::{Geometry, TileId};
use bevy::math::{DVec2, DVec3, Vec3Swizzles};
use pitstop_map::{
    graph::{NodeId, RoadClass, RoadGraph, Segment},
    street::LIFT,
    tile::{tile_of, TILE_SIZE},
};
use pitstop_vehicle::collide::Post;
use std::collections::HashMap;

/// How high one hangs, how far over the road, and how thick its post is, m.
const HEIGHT: f64 = 11.0;
const ARM: f64 = 3.6;
const POST: f64 = 0.13;
/// Meters from one to the next, and how far from the nearest ramp's end the
/// last one stands.
const EVERY: f64 = 55.0;
const LIT: f64 = 280.0;
/// Where along a ramp from its end at the freeway they stand, m.
const RAMP: [f64; 3] = [20.0, 75.0, 130.0];
/// From the edge of the pavement to a post, behind the rail, and to one on
/// the wall of a bridge, m.
const BESIDE: f64 = 1.5;
const ON_WALL: f64 = -0.15;
/// Room round one: to a sign's posts and to another lamp, m.
const SIGN: f64 = 9.0;
const APART: f64 = 30.0;
/// The widest gap between the two sides that the lamps of one side light the
/// other across, m, and how far apart in height they may be.
const CLOSE: f64 = 10.0;
const LEVEL: f64 = 4.0;

/// One post with its lamp, or two.
#[derive(Clone, Debug)]
pub struct Mast {
    /// The road's height where it stands.
    foot: DVec3,
    /// How far over that the post itself starts.
    base: f64,
    /// The way its arm reaches, over the road.
    over: DVec3,
    /// Whether it has another arm over the other side.
    twin: bool,
}

impl Mast {
    /// What it lights, for a tile whose corner is `corner`.
    pub fn lamps(&self, corner: DVec3) -> impl Iterator<Item = Lamp> {
        let arms = [Some(self.over), self.twin.then_some(-self.over)];
        let foot = (self.foot - corner).as_vec3();
        arms.into_iter().flatten().map(move |over| Lamp {
            foot,
            height: HEIGHT as f32,
            arm: Some((over * ARM).as_vec3().xz()),
        })
    }

    /// What the car meets: nothing where a wall or the barrier holds it.
    pub fn post(&self) -> Option<Post> {
        (self.base == 0.0).then(|| Post::standing(self.foot, POST, HEIGHT))
    }
}

/// The lamps beside the freeways, by the tile they stand in, and where the
/// ramps end.
#[derive(Default)]
pub struct Masts {
    beside: HashMap<TileId, Vec<Mast>>,
    ends: Vec<DVec2>,
}

/// The ends of `segment` at which it meets a freeway: its start, its end.
fn meets(graph: &RoadGraph, segment: &Segment) -> [bool; 2] {
    let freeway = |node: NodeId| {
        let mut arms = graph.nodes[node as usize].segments.iter();
        arms.any(|&s| graph.segments[s as usize].class == RoadClass::Motorway)
    };
    [segment.from, segment.to].map(freeway)
}

/// Whether what stands between the two sides of a freeway is this one's, by
/// the right of its drivers.
fn ours(right: DVec3) -> bool {
    right.x + right.z < 0.0
}

/// The places every `EVERY` meters along a segment, with the right of its
/// drivers there.
fn places(segment: &Segment) -> impl Iterator<Item = (DVec3, DVec3)> + '_ {
    let n = (length(&segment.centerline) / EVERY).round() as u32;
    let step = length(&segment.centerline) / f64::from(n.max(1));
    (0..n).map(move |k| station(&segment.centerline, (f64::from(k) + 0.5) * step))
}

impl Masts {
    /// `signs`: those along the freeways, which keep their places.
    pub fn new(graph: &RoadGraph, signs: &HashMap<TileId, Vec<Sign>>) -> Self {
        let ramps = || {
            let all = graph.segments.iter().filter(|s| s.class == RoadClass::Ramp);
            all.map(|s| (s, meets(graph, s)))
        };
        let ends = ramps().flat_map(|(s, [from, to])| {
            let line = &s.centerline;
            let ends = [from.then(|| line[0]), to.then(|| line[line.len() - 1])];
            ends.into_iter().flatten().map(|p| p.xz())
        });
        let mut masts = Self {
            ends: ends.collect(),
            ..Default::default()
        };
        // Up each ramp first, then along the freeways where no barrier is.
        let mut spots: Vec<(&Segment, DVec3, DVec3, bool)> = Vec::new();
        for (ramp, [from, to]) in ramps() {
            let long = length(&ramp.centerline);
            let places = RAMP.iter().filter(|&&s| s < long - 5.0);
            let mut add = |s| {
                let (p, right) = station(&ramp.centerline, s);
                spots.push((ramp, p, right, false));
            };
            places.clone().filter(|_| from).for_each(|&s| add(s));
            places.filter(|_| to).for_each(|&s| add(long - s));
        }
        let freeways = || {
            graph
                .segments
                .iter()
                .filter(|s| s.class == RoadClass::Motorway)
        };
        let other = |segment: &Segment, p: DVec3, right: DVec3| {
            let round = f64::from(segment.width) / 2.0 + CLOSE;
            let near = graph.segments_near(p.xz() - round, p.xz() + round);
            let mut near = near.iter().map(|&s| &graph.segments[s as usize]);
            near.any(|other| {
                let reach = f64::from(segment.width + other.width) / 2.0 + CLOSE;
                let mut pieces = other.centerline.windows(2);
                other.class == RoadClass::Motorway
                    && pieces.any(|w| {
                        let d = (w[1] - w[0]).with_y(0.0);
                        let t = (p - w[0]).with_y(0.0).dot(d) / d.length_squared().max(1e-9);
                        let to = w[0] + (w[1] - w[0]) * t.clamp(0.0, 1.0) - p;
                        right_of(w[0], w[1]).dot(right) < -0.8
                            && to.dot(right) < 0.0
                            && to.with_y(0.0).length() < reach
                            && to.y.abs() < LEVEL
                    })
            })
        };
        for segment in freeways() {
            for (p, right) in places(segment).filter(|&(p, _)| masts.lit(p)) {
                if !segment.oneway || !other(segment, p, right) {
                    spots.push((segment, p, right, false));
                } else if segment.bridge && ours(right) {
                    spots.push((segment, p, -right, true));
                }
            }
        }
        let roads = Roads::new(graph);
        let legs: Vec<DVec2> = signs
            .values()
            .flatten()
            .flat_map(Sign::posts)
            .map(|p| p.at)
            .collect();
        let mut stand: Vec<DVec3> = Vec::new();
        for (segment, p, right, twin) in spots {
            let off = if segment.bridge { ON_WALL } else { BESIDE };
            let foot = p + right * (f64::from(segment.width) / 2.0 + off);
            let over = -right;
            let clear = if segment.bridge {
                roads.edge(foot + right * 0.8)
            } else {
                roads.clear(foot)
            };
            let bridged = roads.bridged(foot) || roads.bridged(foot + over * ARM);
            let crowded = legs.iter().any(|leg| leg.distance(foot.xz()) < SIGN)
                || stand.iter().any(|other| other.distance(foot) < APART);
            if clear && !bridged && !crowded {
                stand.push(foot);
                let tile = tile_of(foot.x, foot.z);
                masts.beside.entry(tile).or_default().push(Mast {
                    foot: foot + DVec3::Y * LIFT,
                    base: if segment.bridge { BARRIER } else { 0.0 },
                    over,
                    twin,
                });
            }
        }
        masts
    }

    /// Whether `p` is by the end of a ramp.
    fn lit(&self, p: DVec3) -> bool {
        self.ends.iter().any(|end| end.distance(p.xz()) < LIT)
    }

    /// The lamps beside the freeways in tile `tile`.
    pub fn beside(&self, tile: TileId) -> &[Mast] {
        self.beside.get(&tile).map_or(&[], Vec::as_slice)
    }

    /// Those on `barrier`, the barrier between the two sides in that tile,
    /// clear of the posts of `signs`.
    pub fn between(
        &self,
        graph: &RoadGraph,
        tile: TileId,
        barrier: &[median::Piece],
        signs: &[Sign],
    ) -> Vec<Mast> {
        let lo = DVec2::new(f64::from(tile.0), f64::from(tile.1)) * TILE_SIZE;
        let near = |p: DVec3| {
            let p = p.xz();
            p.cmpge(lo - 30.0).all() && p.cmple(lo + TILE_SIZE + 30.0).all()
        };
        let legs: Vec<DVec2> = signs.iter().flat_map(Sign::posts).map(|p| p.at).collect();
        let freeways = graph
            .segments
            .iter()
            .filter(|s| s.class == RoadClass::Motorway);
        let mut masts = Vec::new();
        for segment in freeways {
            for (p, right) in places(segment) {
                if !ours(right) || !near(p) || !self.lit(p) {
                    continue;
                }
                let reach = f64::from(segment.width) / 2.0 + CLOSE;
                let foot = barrier.iter().filter(|b| !b.end).find_map(|b| {
                    // Where the line to the left from `p` meets it.
                    let (d, to) = ((b.b - b.a).xz(), (b.a - p).xz());
                    let cross = (-right).xz().perp_dot(d);
                    let (x, u) = (to.perp_dot(d) / cross, to.perp_dot((-right).xz()) / cross);
                    let q = b.a.lerp(b.b, u);
                    let meets = (0.0..1.0).contains(&u) && (0.0..reach).contains(&x);
                    (meets && (q.y - p.y).abs() < LEVEL).then_some(q)
                });
                let free = |q: &DVec3| legs.iter().all(|leg| leg.distance(q.xz()) > SIGN);
                masts.extend(foot.filter(free).map(|foot| Mast {
                    foot,
                    base: BARRIER,
                    over: right,
                    twin: true,
                }));
            }
        }
        masts
    }
}

/// Draws `masts`. `ground` is how high the land lies at a place.
pub fn build(geometry: &mut Geometry, masts: &[Mast], ground: impl Fn(f64, f64) -> f64) {
    for mast in masts {
        let foot = mast.foot;
        let low = if mast.base > 0.0 {
            foot.y + mast.base - 0.1
        } else {
            ground(foot.x, foot.z).min(foot.y) - 0.5
        };
        let top = foot + DVec3::Y * (HEIGHT - 0.6);
        tube(geometry, foot.with_y(low), top, POST, 8);
        let arms = [Some(mast.over), mast.twin.then_some(-mast.over)];
        for over in arms.into_iter().flatten() {
            let end = foot + over * ARM + DVec3::Y * HEIGHT;
            tube(geometry, top, end, 0.06, 5);
            tube(geometry, end - over * 0.5, end + over * 0.25, 0.13, 6);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::freeway::{rail::tests::bridges, signs::signs};
    use crate::world::markings::freeway::tests::exit;
    use std::time::Instant;

    fn all(graph: &RoadGraph, tiles: std::ops::Range<i32>) -> Vec<Mast> {
        let signs = signs(graph);
        let masts = Masts::new(graph, &signs);
        let tiles = tiles
            .clone()
            .flat_map(|x| tiles.clone().map(move |z| (x, z)));
        let found = tiles.flat_map(|tile| {
            let barrier = median::barriers(graph, tile);
            let signs = signs.get(&tile).map_or(&[][..], Vec::as_slice);
            let mut found = masts.between(graph, tile, &barrier, signs);
            found.extend(masts.beside(tile).iter().cloned());
            found
        });
        found.collect()
    }

    /// How far `p` is past the pavement of the nearest road at its height.
    fn past(graph: &RoadGraph, p: DVec3) -> f64 {
        let off = graph.segments.iter().flat_map(|s| {
            let half = f64::from(s.width) / 2.0;
            s.centerline.windows(2).filter_map(move |w| {
                let d = (w[1] - w[0]).with_y(0.0);
                let t = (p - w[0]).with_y(0.0).dot(d) / d.length_squared().max(1e-9);
                let q = w[0] + (w[1] - w[0]) * t.clamp(0.0, 1.0);
                ((q.y - p.y).abs() < 3.0).then(|| (p - q).with_y(0.0).length() - half)
            })
        });
        off.fold(f64::INFINITY, f64::min)
    }

    #[test]
    fn an_exit_is_lit_and_the_road_far_from_it_is_dark() {
        let graph = exit();
        let masts = all(&graph, -3..3);
        assert!(masts.len() > 5, "{masts:?}");
        for mast in &masts {
            // The ramp leaves at z = -510.
            assert!((mast.foot.z + 510.0).abs() < LIT + 10.0, "{mast:?}");
            assert!((0.5..2.5).contains(&past(&graph, mast.foot)), "{mast:?}");
            let post = mast.post().expect("it stands beside the road");
            assert!(post.top - mast.foot.y > 10.0);
            // It hangs over the road it stands beside.
            assert!(past(&graph, mast.foot + mast.over * ARM) < 0.0, "{mast:?}");
        }
        let ramp = masts.iter().filter(|m| m.foot.z < -520.0 && m.foot.x > 6.0);
        assert!(ramp.count() >= 2, "{masts:?}");
    }

    #[test]
    fn between_two_sides_they_stand_on_the_barrier_and_light_both() {
        let mut graph = bridges(4.0);
        assert!(all(&graph, -2..2).is_empty(), "no ramp is near");
        // A ramp off the end of the first side.
        let end = *graph.segments[0].centerline.last().unwrap();
        let ramp = Segment {
            class: RoadClass::Ramp,
            centerline: vec![end, end + DVec3::new(60.0, 0.0, -150.0)],
            ..graph.segments[0].clone()
        };
        graph.segments.push(ramp);
        let masts = all(&graph, -2..2);
        let twins: Vec<&Mast> = masts.iter().filter(|m| m.twin).collect();
        assert!(twins.len() >= 3, "{masts:?}");
        for mast in twins {
            // On the wall of one of the two bridges, whose decks end 2 m from
            // the middle, and on the barrier elsewhere.
            let bridge = (-270.0..-210.0).contains(&mast.foot.z);
            let off = if bridge { 2.15 } else { 0.0 };
            assert!((mast.foot.x.abs() - off).abs() < 0.1, "{mast:?}");
            assert!(mast.post().is_none(), "{mast:?}");
            assert_eq!(mast.lamps(DVec3::ZERO).count(), 2);
        }
    }

    /// On the map pack at `PITSTOP_PACK`: no post stands on a road at its
    /// height or by a sign's, and how many there are. Run with
    /// `PITSTOP_PACK=<pack> cargo test -p pitstop-game freeway_lamps_on_the_map
    /// -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn freeway_lamps_on_the_map() {
        let pack = std::env::var("PITSTOP_PACK").unwrap();
        let graph = pitstop_map::pack::Pack::open(pack).unwrap().graph();
        let signs = signs(&graph);
        let start = Instant::now();
        let masts = Masts::new(&graph, &signs);
        let beside: usize = masts.beside.values().map(Vec::len).sum();
        println!("{beside} beside the roads in {:?}", start.elapsed());
        let mut tiles: Vec<TileId> = graph
            .segments
            .iter()
            .filter(|s| s.class == RoadClass::Motorway)
            .flat_map(|s| s.centerline.iter().map(|p| tile_of(p.x, p.z)))
            .collect();
        tiles.sort_unstable();
        tiles.dedup();
        let (mut between, mut took) = (0, std::time::Duration::ZERO);
        let mut most = 0;
        for &tile in &tiles {
            let barrier = median::barriers(&graph, tile);
            let signs = signs.get(&tile).map_or(&[][..], Vec::as_slice);
            let start = Instant::now();
            let on = masts.between(&graph, tile, &barrier, signs);
            took += start.elapsed();
            between += on.len();
            most = most.max(on.len() + masts.beside(tile).len());
            for mast in on.iter().chain(masts.beside(tile)) {
                let foot = mast.foot;
                let past = past(&graph, foot);
                assert!(past > -0.3, "one {past:.1} m into a road at {foot:.0}");
                let sign = signs.iter().flat_map(Sign::posts);
                let sign = sign.map(|p| p.at.distance(foot.xz()));
                assert!(sign.fold(f64::INFINITY, f64::min) > SIGN - 0.1, "{foot:.0}");
            }
        }
        println!(
            "{between} on barriers in {} tiles in {took:?}, at most {most} in one",
            tiles.len()
        );
        assert!(beside > 100 && between > 100);
    }
}
