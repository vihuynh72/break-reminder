//! What the car drives on: the paved ground of the tiles streaming has
//! loaded, the walls of their buildings or of the landmarks standing in for
//! them, the barriers along the open edges of bridge decks, and the posts
//! standing along the streets: trees and light poles from the tiles, signal
//! poles and the posts of street signs from the road graph, and landmarks'
//! columns.

use crate::street_names::signs;
use crate::world::{
    campus,
    freeway::{median, rail},
    landmarks, props, signals, Roads, TileId,
};
use bevy::{
    math::{DVec2, DVec3},
    prelude::*,
};
use pitstop_core::ground::Ground;
use pitstop_map::{
    graph::{NodeId, RoadGraph, SegId},
    ground::{inside, MapGround, Patch, TilePart},
    street::LIFT,
    tile::{self, tile_of, Area, AreaKind, Building, Tile, TILE_SIZE},
};
use pitstop_vehicle::collide::{Post, Wall};
use std::collections::HashMap;
use std::sync::Arc;

/// Side of the squares walls and posts are filed by, m.
const CELL: f64 = 8.0;
/// Radius and height of a signal pole and of a street sign's post, as
/// drawn, m.
pub const SIGNAL_POLE: (f64, f64) = (0.125, 6.5);
pub const SIGN_POST: (f64, f64) = (0.05, 3.3);
/// A building's walls are met this far below the ground at its foot, and
/// what has no roof, as a garden wall or a porch's column, is taken to be
/// this tall, m: less than any deck stands over the ground.
const FOUNDATION: f64 = 3.0;
const ROOFLESS: f64 = 3.0;
/// Height of the barrier along an open deck edge, m, and how far below the
/// deck the car meets it.
pub const BARRIER: f64 = 1.0;
const BARRIER_FOOT: f64 = 0.5;
/// Posts thinner than this break off, and so do those no taller than this from
/// their footing up, unless they are as wide as this, as a car is, m. The push
/// that takes, N·s: a knock one hears.
const THIN: f64 = 0.08;
const LOW: f64 = 3.6;
const WIDE: f64 = 0.5;
const BREAKS: [f64; 2] = [1000.0, 1500.0];
/// A pole this close to a barrier's line stands at it, m.
const AT_BARRIER: f64 = 0.4;
/// Meters between the points a deck edge is tested at.
const EDGE_STEP: f64 = 2.0;
/// Just past a deck's edge, another road this close in height carries the
/// deck on, as where a ramp joins it, m.
const SAME_DECK: f64 = 1.5;
pub const PAST_EDGE: f64 = 0.6;
/// A road this far below a joint passes under it, m.
const UNDER: f64 = 3.0;

/// Add after the world plugin, which brings the road graph.
pub struct GroundPlugin;

impl Plugin for GroundPlugin {
    fn build(&self, app: &mut App) {
        let graph = app.world().resource::<Roads>().0.clone();
        app.insert_resource(WorldGround::new(graph));
    }
}

#[derive(Resource)]
pub struct WorldGround {
    pub ground: MapGround,
    tiles: HashMap<TileId, Solids>,
}

/// One tile's ground: its share of the paved ground and its walls and
/// posts, all worked out on the tile's loader thread, as the main thread
/// would take tens of milliseconds over it, and only filed there.
pub struct TileGround {
    id: TileId,
    map: TilePart,
    solids: Solids,
}

impl TileGround {
    /// `tile`'s ground, from its part of the paved ground and the posts of
    /// its parked cars, street furniture, signals and signs. `beside`: the
    /// walls and fences beside its freeways.
    pub fn build(
        map: TilePart,
        graph: &RoadGraph,
        tile: &Tile,
        posts: Vec<Post>,
        beside: Vec<Wall>,
    ) -> Self {
        // Buildings' outlines, but landmarks' own where they declare them.
        let (mut outlines, mut columns) = landmarks::solids(tile);
        let (walls, more) = campus::solids(tile);
        outlines.extend(walls);
        columns.extend(more);
        let mut barriers = barriers(graph, (tile.tx, tile.tz));
        barriers.extend(beside);
        // A pole, a tree or a sign's post at a barrier is part of it, or it
        // would catch a car that slides along.
        let part = |p: &Post| {
            let level = |w: &&Wall| (w.base - p.base).abs() < 1.5;
            let mut near = barriers.iter().filter(level);
            near.any(|w| w.nearest(p.at).distance(p.at) < AT_BARRIER)
        };
        let columns = columns.into_iter().map(|(at, r)| column(tile, at, r));
        let own = props::posts(tile).into_iter().filter(|p| !part(p));
        let posts = posts.into_iter().filter(|p| !part(p));
        let posts = own.chain(columns).chain(posts).map(|p| Post {
            gives: gives(&p),
            ..p
        });
        let posts = posts.collect();
        let walls = outlines.iter().flat_map(|f| walled(tile, f));
        let walls = walls.chain(barriers).collect();
        let mut solids = Solids::new(walls, posts);
        let paved = |a: &&Area| matches!(a.kind, AreaKind::Parking | AreaKind::Plaza);
        let paving = tile.areas.iter().filter(paved);
        solids.paving = paving.map(|a| a.outline.clone()).collect();
        TileGround {
            id: (tile.tx, tile.tz),
            map,
            solids,
        }
    }
}

/// The push, N·s, it costs a car at speed to break off what stands at `post`,
/// told by its size: what is thin, as the posts of signs and parking meters and
/// young trees, and what is low and no car, as hydrants, bins and benches.
/// Grown trees, parked cars, columns and the masts of lamps, signals and wires
/// hold.
fn gives(post: &Post) -> Option<f64> {
    let tall = post.top - post.base;
    if post.radius < THIN {
        Some(BREAKS[0])
    } else if tall < LOW && post.radius < WIDE {
        Some(BREAKS[1])
    } else {
        None
    }
}

/// The signal poles of `heads` and the posts of street signs at `feet`, both
/// from their tile's `corner`.
pub fn street_posts<'a>(
    corner: DVec3,
    heads: &'a [signals::Head],
    feet: &'a [signs::Post],
) -> impl Iterator<Item = Post> + 'a {
    let poles = heads
        .iter()
        .map(|head| (head.base, (SIGNAL_POLE.0, head.height)));
    let posts = feet.iter().map(|&signs::Post(foot)| (foot, SIGN_POST));
    let all = poles.chain(posts);
    all.map(move |(foot, (r, high))| Post::standing(corner + foot.as_dvec3(), r, high))
}

/// Those of `tile`'s junctions, worked out here.
#[cfg(test)]
pub fn street_posts_of(graph: &RoadGraph, tile: TileId) -> Vec<Post> {
    let corner = crate::world::corner(tile);
    let heads = signals::heads(graph, &signs::junctions(graph, tile), corner);
    let feet = signs::of_tile(graph, tile).1;
    street_posts(corner, &heads, &feet).collect()
}

/// The walls along the closed `outline` of something standing in `tile`.
fn walled(tile: &Tile, outline: &[DVec2]) -> Vec<Wall> {
    let (base, top) = rise(tile, outline);
    (0..outline.len())
        .map(|i| Wall {
            a: outline[i],
            b: outline[(i + 1) % outline.len()],
            base,
            top,
        })
        .collect()
}

fn column(tile: &Tile, at: DVec2, radius: f64) -> Post {
    let (base, top) = rise(tile, &[at]);
    Post {
        at,
        radius,
        base,
        top,
        gives: None,
    }
}

/// The heights between which what stands along `outline` in `tile` stops the
/// car: from below the lowest ground under it to the roof of the building it
/// is, or is a part of.
fn rise(tile: &Tile, outline: &[DVec2]) -> (f64, f64) {
    let corner = DVec2::new(f64::from(tile.tx), f64::from(tile.tz)) * TILE_SIZE;
    let (mut low, mut high) = (f64::INFINITY, f64::NEG_INFINITY);
    for p in outline {
        let y = tile.terrain.sample(p.x - corner.x, p.y - corner.y);
        (low, high) = (low.min(y), high.max(y));
    }
    let middle = outline.iter().sum::<DVec2>() / outline.len().max(1) as f64;
    let roof = |b: &Building| f64::from(b.base_y + b.height);
    let own = tile.buildings.iter().find(|b| b.footprint == outline);
    let top = own.map(roof).or_else(|| {
        let over = tile.buildings.iter().filter(|b| {
            let ring = std::slice::from_ref(&b.footprint);
            tile::inside(ring, middle)
        });
        over.map(roof).reduce(f64::max)
    });
    let top = top.unwrap_or(high + ROOFLESS);
    (low - FOUNDATION, top.max(high + ROOFLESS))
}

/// Walls and posts, filed by the squares of side `CELL` they reach into, and
/// the outlines of a tile's car parks and squares.
#[derive(Default, Debug, PartialEq)]
struct Solids {
    walls: Vec<Wall>,
    posts: Vec<Post>,
    cells: HashMap<(i32, i32), (Vec<u32>, Vec<u32>)>,
    paving: Vec<Vec<DVec2>>,
}

impl Solids {
    fn new(walls: Vec<Wall>, posts: Vec<Post>) -> Self {
        let mut cells: HashMap<(i32, i32), (Vec<u32>, Vec<u32>)> = HashMap::new();
        for (i, w) in walls.iter().enumerate() {
            for key in keys(w.a.min(w.b), w.a.max(w.b)) {
                cells.entry(key).or_default().0.push(i as u32);
            }
        }
        for (i, p) in posts.iter().enumerate() {
            for key in keys(p.at - p.radius, p.at + p.radius) {
                cells.entry(key).or_default().1.push(i as u32);
            }
        }
        Self {
            walls,
            posts,
            cells,
            paving: Vec::new(),
        }
    }

    /// The walls and posts filed in squares that reach within `reach` of `p`.
    fn near(&self, p: DVec2, reach: f64) -> (Vec<u32>, Vec<u32>) {
        let (mut walls, mut posts) = (Vec::new(), Vec::new());
        for key in keys(p - reach, p + reach) {
            if let Some((w, q)) = self.cells.get(&key) {
                walls.extend(w);
                posts.extend(q);
            }
        }
        for list in [&mut walls, &mut posts] {
            list.sort_unstable();
            list.dedup();
        }
        (walls, posts)
    }
}

/// The squares of side `CELL` a box from `lo` to `hi` reaches into.
fn keys(lo: DVec2, hi: DVec2) -> impl Iterator<Item = (i32, i32)> {
    let key = |v: f64| (v / CELL).floor() as i32;
    let (x0, x1, z0, z1) = (key(lo.x), key(hi.x), key(lo.y), key(hi.y));
    (x0..=x1).flat_map(move |x| (z0..=z1).map(move |z| (x, z)))
}

impl WorldGround {
    pub fn new(graph: Arc<RoadGraph>) -> Self {
        Self {
            ground: MapGround::paved(graph),
            tiles: HashMap::new(),
        }
    }

    /// The roads of `graph` on level land at 0 m, for tests.
    #[cfg(test)]
    pub fn level(graph: Arc<RoadGraph>) -> Self {
        let mut world = Self::new(graph);
        for (tx, tz) in (-2..2).flat_map(|x| (-2..2).map(move |z| (x, z))) {
            world.add(&Tile {
                tx,
                tz,
                terrain: tile::HeightGrid {
                    n: 2,
                    cell: TILE_SIZE as f32,
                    heights: vec![0.0; 4],
                },
                buildings: Vec::new(),
                trees: Vec::new(),
                lights: Vec::new(),
                areas: Vec::new(),
                rails: Vec::new(),
            });
        }
        world
    }

    /// Adds `tile` on this thread, with no parked cars or street furniture,
    /// for tests.
    #[cfg(test)]
    pub fn add(&mut self, tile: &Tile) {
        let part = TileGround::build(
            self.ground.tile_part(tile),
            self.ground.graph(),
            tile,
            street_posts_of(self.ground.graph(), (tile.tx, tile.tz)),
            Vec::new(),
        );
        self.file(part);
    }

    /// Files a tile's ground worked out on its loader thread.
    pub fn file(&mut self, part: TileGround) {
        self.ground.insert_tile(part.map);
        self.tiles.insert(part.id, part.solids);
    }

    pub fn remove(&mut self, (tx, tz): TileId) {
        self.ground.remove_tile(tx, tz);
        self.tiles.remove(&(tx, tz));
    }

    /// `p` moved onto the ground level nearest it, where there is ground.
    pub fn settle(&self, p: DVec3) -> DVec3 {
        p.with_y(self.ground.contact(p.x, p.z, p.y).map_or(p.y, |c| c.height))
    }

    /// Whether `(x, z)` is off the streets but on paving to drive on: in a car
    /// park, on a square or on the campus.
    pub fn on_paving(&self, x: f64, z: f64) -> bool {
        let p = DVec2::new(x, z);
        let tile = self.tiles.get(&tile_of(x, z));
        tile.is_some_and(|t| t.paving.iter().any(|ring| inside(ring, p))) || campus::on_grounds(p)
    }

    /// The tiles up to `far` tiles from the one `(x, z)` is in.
    fn around(&self, x: f64, z: f64, far: i32) -> impl Iterator<Item = &Solids> {
        let (cx, cz) = tile_of(x, z);
        let side = move |c: i32| c - far..=c + far;
        let near = side(cx).flat_map(move |tx| side(cz).map(move |tz| (tx, tz)));
        near.filter_map(|id| self.tiles.get(&id))
    }

    /// The walls within `reach` meters of `(x, z)`.
    pub fn walls_near(&self, x: f64, z: f64, reach: f64) -> Vec<Wall> {
        let p = DVec2::new(x, z);
        let near = |w: &Wall| w.nearest(p).distance(p) < reach;
        let mut found = Vec::new();
        // A building belongs to the tile holding its middle.
        for solids in self.around(x, z, 1) {
            let (walls, _) = solids.near(p, reach);
            found.extend(walls.iter().map(|&i| solids.walls[i as usize]).filter(near));
        }
        found
    }

    /// The posts whose edge lies within `reach` meters of `(x, z)`.
    pub fn posts_near(&self, x: f64, z: f64, reach: f64) -> Vec<Post> {
        let p = DVec2::new(x, z);
        let mut found = Vec::new();
        // The cars parked along a street and its poles belong to the tile
        // holding the street's middle, which may be over 1 km away.
        for solids in self.around(x, z, 3) {
            let (_, posts) = solids.near(p, reach);
            let posts = posts.iter().map(|&i| solids.posts[i as usize]);
            found.extend(posts.filter(|q| q.at.distance(p) - q.radius < reach));
        }
        found
    }
}

/// The open edge of a bridge deck, between two points on its surface.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DeckEdge {
    pub a: DVec3,
    pub b: DVec3,
    /// The level way from it onto the deck.
    pub inward: DVec3,
}

impl DeckEdge {
    /// The barrier the car meets along it: `BARRIER` high over the deck.
    pub fn wall(&self) -> Wall {
        let (a, b) = (self.a, self.b);
        Wall {
            a: DVec2::new(a.x, a.z),
            b: DVec2::new(b.x, b.z),
            base: a.y.min(b.y) - BARRIER_FOOT,
            top: a.y.max(b.y) + BARRIER,
        }
    }
}

/// Whether the joint of node `id` is part of a deck: one between bridges, or
/// one at the end of a bridge that reaches back over a road below.
pub fn raised(graph: &RoadGraph, id: NodeId, patch: &Patch) -> bool {
    let flat = |p: DVec3| DVec2::new(p.x, p.z);
    let node = &graph.nodes[id as usize];
    let bridge = |&s: &SegId| graph.segments[s as usize].bridge;
    if patch.elevated || !node.segments.iter().any(bridge) {
        return patch.elevated;
    }
    let o = &node.outline;
    let sides = (0..o.len()).map(|k| (o[k], o[(k + 1) % o.len()]));
    let edge: Vec<DVec2> = sides
        .flat_map(|(a, b)| {
            let steps = (a.distance(b) / EDGE_STEP).ceil().max(1.0);
            (0..steps as u32).map(move |k| a.lerp(b, f64::from(k) / steps))
        })
        .collect();
    let lo = edge.iter().fold(DVec2::INFINITY, |lo, &p| lo.min(p));
    let hi = edge.iter().fold(DVec2::NEG_INFINITY, |hi, &p| hi.max(p));
    let roads = graph.segments_near(lo, hi).into_iter();
    roads.map(|s| &graph.segments[s as usize]).any(|s| {
        let half = f64::from(s.width) / 2.0;
        s.centerline.windows(2).any(|w| {
            let (a, b) = (flat(w[0]), flat(w[1]));
            let near = a.min(b).cmplt(hi + half).all() && a.max(b).cmpgt(lo - half).all();
            let t = |p: DVec2| ((p - a).dot(b - a) / a.distance_squared(b)).clamp(0.0, 1.0);
            near && w[0].y.max(w[1].y) < node.pos.y - UNDER
                && edge.iter().any(|&p| p.distance(a.lerp(b, t(p))) < half)
        })
    })
}

/// The open edges of the bridge decks in tile `tile`, that is of the bridge
/// pieces and the raised joints between them whose edges' middles lie in it,
/// wherever no other road at the deck's height lies just past them. The car
/// meets a barrier along each (see `DeckEdge::wall`), and the same edges are
/// for drawing it.
pub fn deck_edges(graph: &RoadGraph, tile: TileId) -> Vec<DeckEdge> {
    let flat = |p: DVec3| DVec2::new(p.x, p.z);
    let corner = DVec2::new(f64::from(tile.0), f64::from(tile.1)) * TILE_SIZE;
    let (lo, hi) = (corner - 60.0, corner + TILE_SIZE + 60.0);
    let near = |a: DVec2, b: DVec2| a.min(b).cmplt(hi).all() && a.max(b).cmpgt(lo).all();
    // Every road piece near the tile, with its half width, and every joint.
    let around = graph.segments_near(lo, hi);
    let segments = || around.iter().map(|&s| &graph.segments[s as usize]);
    let pieces: Vec<(DVec3, DVec3, f64)> = segments()
        .flat_map(|s| {
            let half = f64::from(s.width) / 2.0;
            s.centerline.windows(2).map(move |w| (w[0], w[1], half))
        })
        .filter(|(a, b, _)| near(flat(*a), flat(*b)))
        .collect();
    let joints: Vec<(NodeId, Patch, &[DVec2])> = (graph.nodes_near(lo, hi).into_iter())
        .map(|n| (n, &graph.nodes[n as usize]))
        .filter(|(_, n)| near(flat(n.pos), flat(n.pos)))
        .map(|(id, n)| (id, Patch::new(graph, id), &n.outline[..]))
        .collect();
    let paved = |p: DVec2, y: f64| {
        let level = |height: f64| (height + LIFT - y).abs() < SAME_DECK;
        pieces.iter().any(|&(a, b, half)| {
            let (a2, d) = (flat(a), flat(b - a));
            let t = ((p - a2).dot(d) / d.length_squared().max(1e-9)).clamp(0.0, 1.0);
            p.distance(a2 + d * t) < half && level(a.y + (b.y - a.y) * t)
        }) || (joints.iter()).any(|(_, patch, o)| inside(o, p) && level(patch.height(p)))
    };

    let mut edges = Vec::new();
    // Adds the open parts of a side from `a` to `b`, which faces `out`.
    let mut side = |a: DVec2, b: DVec2, out: DVec2, height: &dyn Fn(DVec2, f64) -> f64| {
        let middle = (a + b) / 2.0;
        if tile_of(middle.x, middle.y) != tile || a.distance(b) < 1e-6 {
            return;
        }
        let steps = (a.distance(b) / EDGE_STEP).ceil();
        let edge = |k: u32| {
            let t = f64::from(k) / steps;
            let e = a.lerp(b, t);
            let y = height(e, t) + LIFT;
            // Tested just short of the ends, where another road may start.
            let inset = 0.1 / a.distance(b).max(0.2);
            let past = a.lerp(b, t.clamp(inset, 1.0 - inset)) + out * PAST_EDGE;
            (DVec3::new(e.x, y, e.y), !paved(past, y))
        };
        let mut last = edge(0);
        for k in 1..=steps as u32 {
            let next = edge(k);
            if last.1 && next.1 {
                edges.push(DeckEdge {
                    a: last.0,
                    b: next.0,
                    inward: -DVec3::new(out.x, 0.0, out.y),
                });
            }
            last = next;
        }
    };
    for segment in segments().filter(|s| s.bridge) {
        let half = f64::from(segment.width) / 2.0;
        let line = &segment.centerline;
        let right = |w: &[DVec3]| flat(w[1] - w[0]).normalize_or_zero().perp();
        let rights: Vec<DVec2> = line.windows(2).map(right).collect();
        for (k, w) in line.windows(2).enumerate() {
            let (a, b) = (flat(w[0]), flat(w[1]));
            if !near(a, b) {
                continue;
            }
            // At a bend the sides of the two pieces meet.
            let right = rights[k];
            let bend = |k: usize| match rights.get(k) {
                Some(&next) => (right + next) / (1.0 + right.dot(next)).max(1.0),
                _ => right,
            };
            let (from, to) = (bend(k.wrapping_sub(1)) * half, bend(k + 1) * half);
            for way in [-1.0, 1.0] {
                side(a + from * way, b + to * way, right * way, &|_, t| {
                    w[0].y + (w[1].y - w[0].y) * t
                });
            }
        }
    }
    let decks = joints
        .iter()
        .filter(|(id, patch, _)| raised(graph, *id, patch));
    for (_, patch, outline) in decks {
        let next = |k: usize| outline[(k + 1) % outline.len()];
        let area: f64 = (0..outline.len())
            .map(|k| outline[k].perp_dot(next(k)))
            .sum();
        for (k, &a) in outline.iter().enumerate() {
            let out = -(next(k) - a).normalize_or_zero().perp() * area.signum();
            side(a, next(k), out, &|p, _| patch.height(p));
        }
    }
    edges
}

/// All that the car meets along the roads of tile `tile`: the walls of its
/// bridges, the guard rails before them and the barriers between the sides
/// of its freeways.
fn barriers(graph: &RoadGraph, tile: TileId) -> Vec<Wall> {
    let edges = deck_edges(graph, tile).into_iter();
    let rails = rail::rails(graph, tile).into_iter();
    let rails = rails.filter(|r| !r.end).map(|r| r.edge);
    let medians = median::barriers(graph, tile).into_iter();
    let medians = medians.filter(|m| !m.end).map(|m| m.wall());
    edges
        .chain(rails)
        .map(|e| e.wall())
        .chain(medians)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::car::Player;
    use crate::route;
    use pitstop_core::ground::Surface;
    use pitstop_map::{
        fixtures::grid_city,
        graph::LaneKind,
        index::LaneIndex,
        tile::{HeightGrid, LightPole},
    };
    use pitstop_vehicle::Controls;

    const DT: f64 = 1.0 / 60.0;

    type City = (Arc<RoadGraph>, LaneIndex, WorldGround);

    /// The grid city on flat ground at 0, its street along z = -180 from
    /// x = -172 to -68 raised 7 m onto a bridge with nothing under it.
    fn bridged() -> City {
        bridged_over(Vec::new(), Vec::new(), Vec::new())
    }

    /// The same with `buildings` and `lights` in the bridge's tile, and
    /// `posts` standing there.
    fn bridged_over(buildings: Vec<Building>, lights: Vec<LightPole>, posts: Vec<Post>) -> City {
        let mut graph = grid_city(3);
        graph.segments[0].bridge = true;
        for p in &mut graph.segments[0].centerline {
            p.y += 7.0;
        }
        let deck = [&graph.segments[0].lanes_fwd, &graph.segments[0].lanes_back].map(|l| l.clone());
        for lane in deck.concat() {
            for p in &mut graph.lanes[lane as usize].path {
                p.y += 7.0;
            }
        }
        let graph = Arc::new(graph);
        let mut world = WorldGround::new(graph.clone());
        for (tx, tz) in [(-1, -1), (-1, 0), (0, -1), (0, 0)] {
            let mut tile = Tile {
                tx,
                tz,
                terrain: HeightGrid {
                    n: 2,
                    cell: 512.0,
                    heights: vec![0.0; 4],
                },
                buildings: Vec::new(),
                trees: Vec::new(),
                lights: Vec::new(),
                areas: Vec::new(),
                rails: Vec::new(),
            };
            let mut own = Vec::new();
            if (tx, tz) == tile_of(-120.0, -180.0) {
                (tile.buildings, tile.lights) = (buildings.clone(), lights.clone());
                own = posts.clone();
            }
            let part = world.ground.tile_part(&tile);
            world.file(TileGround::build(part, &graph, &tile, own, Vec::new()));
        }
        (graph.clone(), LaneIndex::new(&graph), world)
    }

    fn block(x: f64, z: f64, side: f64, height: f32) -> Building {
        Building {
            footprint: [(0.0, 0.0), (side, 0.0), (side, side), (0.0, side)]
                .map(|(a, b)| DVec2::new(x + a, z + b))
                .to_vec(),
            base_y: 0.0,
            height,
            kind: Default::default(),
            name: None,
        }
    }

    /// Drives on straight from `from` toward `dir` at `speed` for `seconds`.
    fn drive(city: &City, from: DVec3, dir: DVec3, speed: f64, seconds: f64) -> Player {
        drive_past(city, from, dir, speed, seconds, |_| {})
    }

    /// The same, showing `see` where the car is after each step.
    fn drive_past(
        city: &City,
        from: DVec3,
        dir: DVec3,
        speed: f64,
        seconds: f64,
        mut see: impl FnMut(DVec3),
    ) -> Player {
        let (graph, lanes, world) = city;
        let mut player = Player::new(world.settle(from), route::yaw_of(dir));
        // From `from` as given, even off a lane.
        player.arrived = true;
        player.step(DT, Controls::default(), world, lanes, graph);
        let cg = player.now.pos + DVec3::Y * player.spec.cg_height;
        let mass = player.spec.mass;
        player.car.apply_impulse(dir * speed * mass, cg);
        for _ in 0..(seconds / DT) as usize {
            player.step(DT, Controls::default(), world, lanes, graph);
            see(player.now.pos);
        }
        player
    }

    /// `tile`'s ground the way it was filed before its loader thread worked
    /// it out: all on this thread, the parked cars' posts added after by
    /// filing the walls and posts again.
    fn the_old_way(world: &mut WorldGround, tile: &Tile, parked: &[Post]) {
        world.ground.add_tile(tile);
        let (mut outlines, mut columns) = landmarks::solids(tile);
        let (walls, posts) = campus::solids(tile);
        outlines.extend(walls);
        columns.extend(posts);
        let walls = outlines
            .iter()
            .flat_map(|f| walled(tile, f))
            .chain(barriers(world.ground.graph(), (tile.tx, tile.tz)));
        let columns = columns.into_iter().map(|(at, r)| column(tile, at, r));
        let posts = props::posts(tile).into_iter().chain(columns);
        let Solids { walls, posts, .. } = Solids::new(walls.collect(), posts.collect());
        let parked = parked.iter().copied();
        let solids = Solids::new(walls, posts.into_iter().chain(parked).collect());
        world.tiles.insert((tile.tx, tile.tz), solids);
    }

    #[test]
    fn a_tile_worked_out_on_its_loader_thread_is_the_ground_it_was() {
        use pitstop_map::{
            ground::TilePlanner,
            tile::{Tree, TreeKind},
        };
        let graph = bridged().0;
        let tile = Tile {
            tx: -1,
            tz: -1,
            terrain: HeightGrid {
                n: 2,
                cell: 512.0,
                heights: vec![0.0; 4],
            },
            buildings: vec![block(-160.0, -160.0, 20.0, 12.0)],
            trees: (0..6)
                .map(|k| Tree {
                    pos: DVec3::new(-200.0 + 9.0 * f64::from(k), 0.0, -170.0),
                    height: 9.0,
                    crown: 6.0,
                    kind: TreeKind::Broadleaf,
                })
                .collect(),
            lights: (0..4)
                .map(|k| LightPole {
                    pos: DVec3::new(-150.0 + 25.0 * f64::from(k), 0.0, -170.5),
                    height: 9.0,
                })
                .collect(),
            areas: Vec::new(),
            rails: Vec::new(),
        };
        let parked = [-120.0, -110.0].map(|x| Post::standing(DVec3::new(x, 0.0, -186.0), 0.9, 1.6));
        let (mut old, mut new) = (
            WorldGround::new(graph.clone()),
            WorldGround::new(graph.clone()),
        );
        the_old_way(&mut old, &tile, &parked);
        let planner = TilePlanner::new(graph.clone());
        new.file(TileGround::build(
            planner.part(&tile),
            &graph,
            &tile,
            parked.to_vec(),
            Vec::new(),
        ));
        let id = (tile.tx, tile.tz);
        // The same walls, posts and squares they are filed by.
        assert_eq!(old.tiles[&id], new.tiles[&id]);
        assert!(!old.tiles[&id].walls.is_empty() && old.tiles[&id].posts.len() > 10);
        // The same heights and walks.
        assert_eq!(old.ground.tile_part(&tile), planner.part(&tile));
        // And so the same ground, walls and posts wherever the car may be.
        for x in (-260..-40).step_by(3) {
            for z in (-260..-40).step_by(3) {
                let (x, z) = (f64::from(x), f64::from(z));
                assert_eq!(old.ground.contact(x, z, 0.0), new.ground.contact(x, z, 0.0));
                assert_eq!(old.walls_near(x, z, 4.0), new.walls_near(x, z, 4.0));
                assert_eq!(old.posts_near(x, z, 4.0), new.posts_near(x, z, 4.0));
            }
        }
    }

    /// Prints what gives way and what that leaves of a car's speed.
    #[test]
    fn thin_and_low_things_break_off_and_masts_and_trees_hold() {
        use crate::world::{demo, posts, TileIndex, WorldSource};
        use pitstop_core::ground::FlatGround;
        use pitstop_vehicle::collide::{resolve_post, SNAPS};
        use pitstop_vehicle::{coupe90, Assists, Car};
        const MPH: f64 = 0.44704;
        // By radius and height, m.
        let stands = [
            ("street sign", SIGN_POST.0, SIGN_POST.1, true),
            ("exit sign", 0.05, 3.6, true),
            ("parking meter", 0.07, 2.5, true),
            ("young tree", 0.07, 5.5, true),
            ("hydrant", 0.18, 2.5, true),
            ("bench", 0.25, 2.5, true),
            ("bin, news rack, bus shelter", 0.3, 2.5, true),
            ("signal cabinet", 0.38, 2.5, true),
            ("street lamp", props::POLE.into(), 8.0, false),
            ("signal", SIGNAL_POLE.0, SIGNAL_POLE.1, false),
            ("freeway lamp", 0.13, 11.0, false),
            ("utility pole", 0.15, 10.6, false),
            ("sign over a freeway", 0.28, 7.0, false),
            ("street tree", 0.12, 9.0, false),
            ("parked car", 0.9, 1.6, false),
        ];
        println!(
            "gives way from {:.1} mph on; speeds kept, mph:",
            SNAPS / MPH
        );
        for (name, radius, height, breaks) in stands {
            let post = Post::standing(DVec3::ZERO, radius, height);
            let gives = gives(&post);
            assert_eq!(gives.is_some(), breaks, "{name}");
            let kept = [14.0, 16.0, 30.0, 60.0, 100.0, 150.0].map(|mph| {
                let from = DVec3::Z * (2.4 + radius);
                let mut car = Car::new(coupe90(), from, 0.0);
                let middle = from + DVec3::Y * coupe90().cg_height;
                car.apply_impulse(DVec3::NEG_Z * mph * MPH * coupe90().mass, middle);
                let post = Post { gives, ..post };
                while resolve_post(&mut car, &post).is_none() {
                    let coast = Controls::default();
                    car.step(DT, &coast, &Assists::default(), &FlatGround(0.0));
                }
                let kept = -car.telemetry().vel.z / MPH;
                let past = breaks && mph * MPH > SNAPS;
                assert_eq!(kept > 0.7 * mph, past, "{name} at {mph}: {kept:.0} mph");
                (mph, kept.round())
            });
            let how = if breaks { "gives way" } else { "holds" };
            println!("{name:<28} {radius:.2} m {height:4.1} m {how:<10} {kept:?}");
        }
        // Nothing low stands in a town that is not in the list.
        let town = demo::DemoWorld::new();
        let (graph, tile) = (town.graph(), town.tile(0, 0).unwrap());
        let found = posts(&tile, &graph, &TileIndex::new(&graph));
        let low = |p: &&Post| p.top - p.base < LOW;
        assert!(found.iter().filter(low).count() > 20);
        for p in found.iter().filter(low) {
            let known = |s: &(&str, f64, f64, bool)| {
                let car = s.0 == "parked car" && p.radius > WIDE;
                car || (s.1 - p.radius).abs() < 1e-6
            };
            assert!(stands.iter().any(known), "what is this? {p:?}");
        }
    }

    /// Where a car driven south at 10 m/s from 15 m north of the bridge ends,
    /// having crossed under it at `x` unless something held it.
    fn under(city: &City, x: f64) -> DVec3 {
        let from = DVec3::new(x, 0.0, -195.0);
        drive(city, from, DVec3::Z, 10.0, 3.0).now.pos
    }

    #[test]
    fn car_parks_squares_and_the_campus_are_paving_and_lawns_are_not() {
        let square = |kind: AreaKind, x: f64| {
            let corners = [(0.0, 0.0), (20.0, 0.0), (20.0, 20.0), (0.0, 20.0)];
            Area {
                kind,
                outline: corners.map(|(a, b)| DVec2::new(x + a, 90.0 + b)).to_vec(),
                name: None,
            }
        };
        let kinds = [AreaKind::Parking, AreaKind::Plaza, AreaKind::Grass];
        let mut world = WorldGround::new(Arc::new(grid_city(3)));
        world.add(&Tile {
            tx: 0,
            tz: 0,
            terrain: HeightGrid {
                n: 2,
                cell: 512.0,
                heights: vec![0.0; 4],
            },
            buildings: Vec::new(),
            trees: Vec::new(),
            lights: Vec::new(),
            areas: (kinds.into_iter().zip([100.0, 150.0, 200.0]))
                .map(|(kind, x)| square(kind, x))
                .collect(),
            rails: Vec::new(),
        });
        let paved = [110.0, 160.0, 210.0, 250.0].map(|x| world.on_paving(x, 100.0));
        assert_eq!(paved, [true, true, false, false]);
        assert!(world.on_paving(1940.0, 1600.0), "the campus");
    }

    #[test]
    fn a_deck_has_a_barrier_on_its_open_edges() {
        let city = bridged();
        let edges = deck_edges(&city.0, tile_of(-120.0, -180.0));
        let half = f64::from(city.0.segments[0].width) / 2.0;
        for e in &edges {
            for p in [e.a, e.b] {
                assert!((p.y - 7.0 - LIFT).abs() < 1e-9, "{p}");
                assert!(((p.z + 180.0).abs() - half).abs() < 1e-6, "{p}");
            }
        }
        // Both sides, the whole way along.
        let along: f64 = edges.iter().map(|e| e.a.distance(e.b)).sum();
        assert!((along - 2.0 * 104.0).abs() < 1.0, "{along} m");
    }

    #[test]
    fn a_joint_at_the_end_of_a_bridge_has_walls_where_it_reaches_over_a_road() {
        // One street a bridge, 7 m up as the joint at its end is; the street
        // that crosses there goes on, up there or on the ground below.
        let mut graph = grid_city(3);
        let up = |graph: &mut RoadGraph, s: usize| {
            graph.segments[s]
                .centerline
                .iter_mut()
                .for_each(|p| p.y = 7.0);
        };
        let n = graph.segments[0].to as usize;
        let arms: Vec<usize> = graph.nodes[n]
            .segments
            .iter()
            .map(|&s| s as usize)
            .collect();
        arms.iter().for_each(|&s| up(&mut graph, s));
        (graph.segments[0].bridge, graph.nodes[n].pos.y) = (true, 7.0);
        let at = graph.nodes[n].pos;
        let walls = |graph: &RoadGraph| {
            let edges = deck_edges(graph, tile_of(at.x, at.z));
            let on = |p: DVec3| (p - at).with_y(0.0).abs().max_element() < 8.01;
            edges.iter().filter(|e| on(e.a) && on(e.b)).count()
        };
        assert_eq!(walls(&graph), 0);
        let mut below = graph.segments[0].clone();
        below.bridge = false;
        below.centerline = [-50.0, 50.0]
            .map(|x| at + DVec3::new(x, -7.0, 4.0))
            .to_vec();
        graph.segments.push(below);
        assert!(walls(&graph) > 0);
        assert_eq!(barred(&graph, tile_of(at.x, at.z)), []);
    }

    #[test]
    fn the_barriers_of_a_deck_meet_at_its_bends() {
        let mut graph = grid_city(3);
        let bridge = &mut graph.segments[0];
        bridge.bridge = true;
        let line = &mut bridge.centerline;
        let (a, b) = (line[0], line[line.len() - 1]);
        *line = vec![a, (a + b) / 2.0 + DVec3::Z * 10.0, b];
        line.iter_mut().for_each(|p| p.y += 7.0);
        let edges = deck_edges(&graph, tile_of(-120.0, -180.0));
        let ends: Vec<DVec3> = edges.iter().flat_map(|e| [e.a, e.b]).collect();
        let met = |p: &&DVec3| ends.iter().filter(|q| q.distance(**p) < 1e-6).count() > 1;
        // All but the two ends of each side.
        assert_eq!(ends.iter().filter(|p| !met(p)).count(), 4);
    }

    #[test]
    fn a_car_whose_driven_wheels_hang_over_an_edge_goes_back_on_the_road() {
        // Across the bridge with its back to the south edge, the barriers gone.
        let (graph, lanes, mut world) = bridged();
        world.tiles.clear();
        let edge = -180.0 + f64::from(graph.segments[0].width) / 2.0;
        let rear = Player::new(DVec3::ZERO, 0.0).spec.rear.z;
        for (over, stray) in [(0.4, true), (-0.4, false)] {
            let from = DVec3::new(-120.0, 7.0 + LIFT, edge - rear + over);
            let mut player = Player::new(from, 0.0);
            player.arrived = true;
            for _ in 0..240 {
                player.step(DT, Controls::default(), &world, &lanes, &graph);
            }
            assert_eq!(player.stray, stray, "{over} m over it: {}", player.now.pos);
        }
    }

    #[test]
    fn a_car_parked_far_along_its_street_is_solid() {
        // Filed with the tile of the street's middle, 1.1 km away.
        let (graph, _, _) = bridged_over(Vec::new(), Vec::new(), Vec::new());
        let mut world = WorldGround::new(graph.clone());
        let at = DVec3::new(1_100.0, 0.0, 5.0);
        let post = Post::standing(at, 0.8, 1.4);
        world
            .tiles
            .insert((0, 0), Solids::new(Vec::new(), vec![post]));
        assert_eq!(world.posts_near(1_101.0, 5.0, 2.0).len(), 1);
        assert!(world.posts_near(1_120.0, 5.0, 2.0).is_empty());
    }

    #[test]
    fn a_pole_at_a_barrier_does_not_catch_a_car_that_slides_along_it() {
        // At 30 mph, 10 degrees into the bridge's south wall, with a light a
        // little inside the wall 30 m on and a sign's post there after it.
        let half = f64::from(bridged().0.segments[0].width) / 2.0;
        let z = -180.0 + half - 0.1;
        let light = LightPole {
            pos: DVec3::new(-120.0, 7.0 + LIFT, z),
            height: 9.0,
        };
        let sign = Post::standing(DVec3::new(-115.0, 7.0 + LIFT, z), 0.28, 8.0);
        let city = bridged_over(Vec::new(), vec![light], vec![sign]);
        let from = DVec3::new(-155.0, 7.0, z - 1.5);
        let (sin, cos) = 10.0_f64.to_radians().sin_cos();
        let end = drive(&city, from, DVec3::new(cos, 0.0, sin), 13.4, 4.0);
        assert!(end.now.pos.x > -111.0, "held at {}", end.now.pos);
    }

    /// Where the ways cars follow, lanes and turns, run into a barrier on the
    /// deck edges in `tile`.
    fn barred(graph: &RoadGraph, tile: TileId) -> Vec<DVec3> {
        let flat = |p: DVec3| DVec2::new(p.x, p.z);
        let side = |p: DVec2, q: DVec2, r: DVec2| (q - p).perp_dot(r - p);
        let lo = DVec2::new(f64::from(tile.0), f64::from(tile.1)) * TILE_SIZE - EDGE_STEP;
        let hi = lo + TILE_SIZE + 2.0 * EDGE_STEP;
        let edges = deck_edges(graph, tile);
        let drive = |l: u32| graph.lanes[l as usize].kind == LaneKind::Drive;
        let lanes = graph.lanes.iter().filter(|l| l.kind == LaneKind::Drive);
        let turns = (graph.connections.iter()).filter(|c| drive(c.from) && drive(c.to));
        let ways = lanes.map(|l| &l.path).chain(turns.map(|c| &c.path));
        let mut found = Vec::new();
        for w in ways.flat_map(|path| path.windows(2)) {
            let (a, b) = (flat(w[0]), flat(w[1]));
            if !(a.min(b).cmplt(hi).all() && a.max(b).cmpgt(lo).all()) {
                continue;
            }
            found.extend(edges.iter().filter_map(|e| {
                let (c, d) = (flat(e.a), flat(e.b));
                let across = side(a, b, c) * side(a, b, d) < 0.0;
                if !across || side(c, d, a) * side(c, d, b) >= 0.0 {
                    return None;
                }
                let t = side(c, d, a) / (side(c, d, a) - side(c, d, b));
                let at = w[0].lerp(w[1], t);
                ((at.y + LIFT - e.a.y).abs() < SAME_DECK).then_some(at)
            }));
        }
        found
    }

    #[test]
    fn a_joint_between_decks_is_barred_at_its_sides_and_open_to_its_roads() {
        // Every street a bridge, so that each intersection joins decks.
        let mut graph = grid_city(3);
        graph.segments.iter_mut().for_each(|s| s.bridge = true);
        let (n, tile) = (&graph.nodes[0], tile_of(-180.0, -180.0));
        let sides = deck_edges(&graph, tile);
        // At the corner of the city two sides of its 16 m square are open.
        let on = |p: DVec3| (p - n.pos).with_y(0.0).abs().max_element() < 8.01;
        let open = sides.iter().filter(|e| on(e.a) && on(e.b));
        let along: f64 = open.map(|e| e.a.distance(e.b)).sum();
        assert!(along > 30.0, "{along} m");
        assert_eq!(barred(&graph, tile), []);
    }

    /// On the map pack at `PITSTOP_PACK` no barrier stands across a lane or
    /// turn: `cargo test -p pitstop-game no_barrier_on_the_map -- --ignored`.
    #[test]
    #[ignore = "needs a map pack"]
    fn no_barrier_on_the_map_stands_across_a_way() {
        let pack = pitstop_map::pack::Pack::open(std::env::var("PITSTOP_PACK").unwrap()).unwrap();
        let graph = pack.graph();
        let points = graph.segments.iter().flat_map(|s| &s.centerline);
        let tiles: std::collections::HashSet<TileId> = points.map(|p| tile_of(p.x, p.z)).collect();
        let found: Vec<DVec3> = tiles.iter().flat_map(|&t| barred(&graph, t)).collect();
        assert!(found.is_empty(), "{} at {found:.1?}", found.len());
    }

    #[test]
    fn the_barrier_holds_a_car_on_the_deck_and_lets_one_under_pass() {
        let city = bridged();
        let half = f64::from(city.0.segments[0].width) / 2.0;
        // Across the deck toward its south edge at 8 m/s: held on the deck.
        let on = drive(&city, DVec3::new(-120.0, 7.0, -180.0), DVec3::Z, 8.0, 2.0);
        let t = on.now;
        assert!(t.pos.y > 6.5 && t.pos.z < -180.0 + half, "at {}", t.pos);
        // Below, south across the bridge's line at 10 m/s: out the far side.
        let end = under(&city, -120.0);
        assert!(end.z > -172.0, "held at {end}");
    }

    #[test]
    fn what_stands_on_one_level_does_not_stop_a_car_on_another() {
        // Along the bridge and under it stand, on the deck, a light pole and
        // a parked car, and on the ground, the same and a low building.
        let light = |x: f64, y: f64| LightPole {
            pos: DVec3::new(x, y, -180.0),
            height: 5.0,
        };
        let car = |x: f64, y: f64| Post::standing(DVec3::new(x, y, -180.0), 0.9, 1.6);
        let along = |city: &City| {
            let from = DVec3::new(-168.0, 7.0, -180.0);
            drive(city, from, DVec3::X, 20.0, 4.0).now.pos
        };
        let deck = 7.0 + LIFT;
        let city = bridged_over(
            vec![block(-120.0, -184.0, 8.0, 5.0)],
            vec![light(-140.0, 0.0)],
            vec![car(-130.0, 0.0)],
        );
        let end = along(&city);
        assert!(end.x > -110.0 && end.y > 6.5, "held on the deck at {end}");
        for x in [-140.0, -130.0, -116.0] {
            let end = under(&city, x);
            assert!(end.z < -180.0, "not held under it, at {end}");
        }
        // One taller than the deck stands in the way on it too.
        let tall = block(-120.0, -184.0, 8.0, 15.0);
        let end = along(&bridged_over(vec![tall], Vec::new(), Vec::new()));
        assert!(end.x < -120.0 && end.y > 6.5, "through the wall to {end}");
        // On the deck: held there, passed under.
        for (lights, posts) in [
            (vec![light(-140.0, deck)], Vec::new()),
            (Vec::new(), vec![car(-140.0, deck)]),
        ] {
            let city = bridged_over(Vec::new(), lights, posts);
            let end = along(&city);
            assert!(end.x < -140.0 && end.y > 6.5, "not held on it, at {end}");
            let end = under(&city, -140.0);
            assert!(end.z > -172.0, "held under it at {end}");
        }
    }

    /// How many of the cars that leave the road before `wall` at 65 mph get
    /// behind it, and not onto the road beside the bridge.
    fn behind(city: &City, wall: &rail::tests::Wall) -> usize {
        let gets_behind = |&&(from, dir): &&(DVec3, DVec3)| {
            let mut behind = false;
            drive_past(city, from, dir, 29.0, 5.0, |p| {
                let on_road = city.2.ground.contact(p.x, p.z, p.y).is_some_and(|c| {
                    c.surface == Surface::Asphalt && (c.height - wall.at.y).abs() < 3.0
                });
                behind |= wall.behind(p) && !on_road;
            });
            behind
        };
        wall.cars.iter().filter(gets_behind).count()
    }

    /// Level ground around the middle of the map, with `graph`'s roads.
    fn level(graph: RoadGraph) -> City {
        let graph = Arc::new(graph);
        let mut world = WorldGround::new(graph.clone());
        for (tx, tz) in [(-1, -1), (0, -1), (-1, 0), (0, 0)] {
            let tile = Tile {
                tx,
                tz,
                terrain: HeightGrid {
                    n: 2,
                    cell: 512.0,
                    heights: vec![0.0; 4],
                },
                buildings: Vec::new(),
                trees: Vec::new(),
                lights: Vec::new(),
                areas: Vec::new(),
                rails: Vec::new(),
            };
            let part = world.ground.tile_part(&tile);
            world.file(TileGround::build(
                part,
                &graph,
                &tile,
                Vec::new(),
                Vec::new(),
            ));
        }
        (graph.clone(), LaneIndex::new(&graph), world)
    }

    #[test]
    fn a_car_leaving_the_road_does_not_get_behind_a_bridges_wall() {
        for gap in [4.0, 12.0] {
            let city = level(rail::tests::bridges(gap));
            let walls = rail::tests::walls(&city.0);
            assert_eq!(walls.len(), 4);
            for wall in &walls {
                assert_eq!(behind(&city, wall), 0, "of 20 at {}", wall.at);
            }
        }
    }

    /// Whether a car that leaves the road to the left at `place`, at 65 mph
    /// and 10 degrees, gets to the other side of the freeway.
    fn crosses_over(city: &City, place: &median::tests::Place) -> bool {
        let (sin, cos) = 10.0_f64.to_radians().sin_cos();
        let way = place.ahead * cos + DVec3::Y.cross(place.ahead) * sin;
        let mut crossed = false;
        drive_past(city, place.edge - way * 8.0, way, 29.0, 2.0, |p| {
            crossed |= place.crossed(p);
        });
        crossed
    }

    #[test]
    fn a_car_does_not_cross_to_the_other_side_of_a_freeway() {
        let city = level(rail::tests::bridges(4.0));
        let places = median::tests::places(&city.0, 15.0);
        // Not off the ends of the freeway, which are 100 m and 380 m up it.
        let within = |p: &&median::tests::Place| (-320.0..-160.0).contains(&p.edge.z);
        for place in places.iter().filter(within) {
            assert!(!crosses_over(&city, place), "from {}", place.edge);
        }
    }

    /// The same before the bridges of the freeways and ramps of the map pack
    /// at `PITSTOP_PACK`. Run with `PITSTOP_PACK=<pack> cargo test -p
    /// pitstop-game leaving_the_road_on_the_map -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn leaving_the_road_on_the_map() {
        let pack = pitstop_map::pack::Pack::open(std::env::var("PITSTOP_PACK").unwrap()).unwrap();
        let graph = pack.graph();
        let walls = rail::tests::walls(&graph);
        let (mut runs, mut lost) = (0, 0);
        // A dozen of them, from all over the map.
        for wall in walls.iter().step_by(walls.len() / 12) {
            let mut world = WorldGround::new(graph.clone());
            let (tx, tz) = tile_of(wall.at.x, wall.at.z);
            let near = (tx - 1..=tx + 1).flat_map(|x| (tz - 1..=tz + 1).map(move |z| (x, z)));
            for tile in near.filter_map(|(x, z)| pack.tile(x, z)) {
                let part = world.ground.tile_part(&tile);
                world.file(TileGround::build(
                    part,
                    &graph,
                    &tile,
                    Vec::new(),
                    Vec::new(),
                ));
            }
            let city = (graph.clone(), LaneIndex::new(&graph), world);
            let found = behind(&city, wall);
            println!("{found:2} of 20 behind the wall at {:.0}", wall.at);
            (runs, lost) = (runs + 20, lost + found);
        }
        println!("{lost} of {runs}");
    }

    /// The same along the freeways of the map pack at `PITSTOP_PACK`. Run
    /// with `PITSTOP_PACK=<pack> cargo test -p pitstop-game
    /// crossing_over_on_the_map -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn crossing_over_on_the_map() {
        let pack = pitstop_map::pack::Pack::open(std::env::var("PITSTOP_PACK").unwrap()).unwrap();
        let graph = pack.graph();
        let places = median::tests::places(&graph, 700.0);
        let mut crossed = 0;
        for place in &places {
            let mut world = WorldGround::new(graph.clone());
            let (tx, tz) = tile_of(place.edge.x, place.edge.z);
            let near = (tx - 1..=tx + 1).flat_map(|x| (tz - 1..=tz + 1).map(move |z| (x, z)));
            for tile in near.filter_map(|(x, z)| pack.tile(x, z)) {
                let part = world.ground.tile_part(&tile);
                world.file(TileGround::build(
                    part,
                    &graph,
                    &tile,
                    Vec::new(),
                    Vec::new(),
                ));
            }
            let city = (graph.clone(), LaneIndex::new(&graph), world);
            if crosses_over(&city, place) {
                println!("over from {:.0}", place.edge);
                crossed += 1;
            }
        }
        println!("{crossed} of {} cars got to the other side", places.len());
    }
}
