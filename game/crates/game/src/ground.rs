//! What the car drives on: the paved ground of the tiles streaming has
//! loaded, the walls of their buildings or of the landmarks standing in for
//! them, the barriers along the open edges of bridge decks, and the posts
//! standing along the streets: trees and light poles from the tiles, signal
//! poles and the posts of street signs from the road graph, and landmarks'
//! columns.

use crate::street_names::signs;
use crate::world::{campus, landmarks, props, signals, Roads, TileId};
use bevy::{
    math::{DVec2, DVec3},
    prelude::*,
};
use pitstop_core::ground::Ground;
use pitstop_map::{
    graph::{NodeId, RoadGraph},
    ground::{MapGround, TilePart},
    street::LIFT,
    tile::{self, tile_of, Building, Tile, TILE_SIZE},
};
use pitstop_vehicle::collide::{Post, Wall};
use std::collections::HashMap;
use std::sync::Arc;

/// Side of the squares walls and posts are filed by, m.
const CELL: f64 = 8.0;
/// Radius and height of a signal pole and of a street sign's post, as
/// drawn, m.
const SIGNAL_POLE: (f64, f64) = (0.125, 6.5);
const SIGN_POST: (f64, f64) = (0.05, 3.3);
/// A building's walls are met this far below the ground at its foot, and
/// what has no roof, as a garden wall or a porch's column, is taken to be
/// this tall, m: less than any deck stands over the ground.
const FOUNDATION: f64 = 3.0;
const ROOFLESS: f64 = 3.0;
/// Height of the barrier along an open deck edge, m, and how far below the
/// deck the car meets it.
pub const BARRIER: f64 = 1.0;
const BARRIER_FOOT: f64 = 0.5;
/// Meters between the points a deck edge is tested at.
const EDGE_STEP: f64 = 2.0;
/// Just past a deck's edge, another road this close in height carries the
/// deck on, as where a ramp joins it, m.
const SAME_DECK: f64 = 1.5;
const PAST_EDGE: f64 = 0.6;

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
    /// Signal poles and sign posts, which come with the road graph.
    streets: Solids,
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
    /// its parked cars and street furniture.
    pub fn build(map: TilePart, graph: &RoadGraph, tile: &Tile, posts: Vec<Post>) -> Self {
        // Buildings' outlines, but landmarks' own where they declare them.
        let (mut outlines, mut columns) = landmarks::solids(tile);
        let (walls, more) = campus::solids(tile);
        outlines.extend(walls);
        columns.extend(more);
        let walls = outlines.iter().flat_map(|f| walled(tile, f)).chain(
            deck_edges(graph, (tile.tx, tile.tz))
                .into_iter()
                .map(|e| e.wall()),
        );
        let columns = columns.into_iter().map(|(at, r)| column(tile, at, r));
        let posts = props::posts(tile).into_iter().chain(columns).chain(posts);
        TileGround {
            id: (tile.tx, tile.tz),
            map,
            solids: Solids::new(walls.collect(), posts.collect()),
        }
    }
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

/// Walls and posts, filed by the squares of side `CELL` they reach into.
#[derive(Default, Debug, PartialEq)]
struct Solids {
    walls: Vec<Wall>,
    posts: Vec<Post>,
    cells: HashMap<(i32, i32), (Vec<u32>, Vec<u32>)>,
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
        let nodes: Vec<NodeId> = (0..graph.nodes.len() as NodeId).collect();
        let poles = signals::heads(&graph, &nodes, DVec3::ZERO)
            .into_iter()
            .map(|head| (head.base.as_dvec3(), SIGNAL_POLE));
        let corner = |(tx, tz): TileId| DVec3::new(f64::from(tx), 0.0, f64::from(tz)) * TILE_SIZE;
        let posts = signs::place(&graph)
            .into_iter()
            .flat_map(|(tile, (_, posts))| {
                posts
                    .into_iter()
                    .map(move |signs::Post(foot)| (corner(tile) + foot.as_dvec3(), SIGN_POST))
            });
        let streets = poles
            .chain(posts)
            .map(|(foot, (radius, height))| Post::standing(foot, radius, height))
            .collect();
        Self {
            ground: MapGround::paved(graph),
            tiles: HashMap::new(),
            streets: Solids::new(Vec::new(), streets),
        }
    }

    /// Adds `tile` on this thread, with no parked cars or street furniture,
    /// for tests.
    #[cfg(test)]
    pub fn add(&mut self, tile: &Tile) {
        let part = TileGround::build(
            self.ground.tile_part(tile),
            self.ground.graph(),
            tile,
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

    /// The tiles whose walls may reach `(x, z)`: a building belongs to the
    /// tile holding its middle, so the neighboring tiles too.
    fn around(&self, x: f64, z: f64) -> impl Iterator<Item = &Solids> {
        let (cx, cz) = tile_of(x, z);
        let near = (cx - 1..=cx + 1).flat_map(move |tx| (cz - 1..=cz + 1).map(move |tz| (tx, tz)));
        near.filter_map(|id| self.tiles.get(&id))
            .chain([&self.streets])
    }

    /// The walls within `reach` meters of `(x, z)`.
    pub fn walls_near(&self, x: f64, z: f64, reach: f64) -> Vec<Wall> {
        let p = DVec2::new(x, z);
        let near = |w: &Wall| {
            let d = w.b - w.a;
            let t = ((p - w.a).dot(d) / d.length_squared().max(1e-9)).clamp(0.0, 1.0);
            p.distance(w.a + d * t) < reach
        };
        let mut found = Vec::new();
        for solids in self.around(x, z) {
            let (walls, _) = solids.near(p, reach);
            found.extend(walls.iter().map(|&i| solids.walls[i as usize]).filter(near));
        }
        found
    }

    /// The posts whose edge lies within `reach` meters of `(x, z)`.
    pub fn posts_near(&self, x: f64, z: f64, reach: f64) -> Vec<Post> {
        let p = DVec2::new(x, z);
        let mut found = Vec::new();
        for solids in self.around(x, z) {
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

/// The open edges of the bridge decks in tile `tile`, that is of the bridge
/// pieces whose middle lies in it: each side of the deck, piece by piece,
/// wherever no other road at the deck's height lies just past it. The car
/// meets a barrier along each (see `DeckEdge::wall`), and the same edges are
/// for drawing it.
pub fn deck_edges(graph: &RoadGraph, (tx, tz): TileId) -> Vec<DeckEdge> {
    let corner = DVec2::new(f64::from(tx), f64::from(tz)) * TILE_SIZE;
    let (lo, hi) = (corner - 60.0, corner + TILE_SIZE + 60.0);
    // Every road piece near the tile, with its half width.
    let pieces: Vec<(DVec3, DVec3, f64)> = graph
        .segments
        .iter()
        .flat_map(|s| {
            let half = f64::from(s.width) / 2.0;
            s.centerline.windows(2).map(move |w| (w[0], w[1], half))
        })
        .filter(|(a, b, _)| {
            let (a, b) = (DVec2::new(a.x, a.z), DVec2::new(b.x, b.z));
            a.min(b).cmplt(hi).all() && a.max(b).cmpgt(lo).all()
        })
        .collect();
    let paved = |p: DVec2, y: f64| {
        pieces.iter().any(|&(a, b, half)| {
            let (a2, d) = (DVec2::new(a.x, a.z), DVec2::new(b.x - a.x, b.z - a.z));
            let t = ((p - a2).dot(d) / d.length_squared().max(1e-9)).clamp(0.0, 1.0);
            let height = a.y + (b.y - a.y) * t + LIFT;
            p.distance(a2 + d * t) < half && (height - y).abs() < SAME_DECK
        })
    };
    let mut edges = Vec::new();
    for segment in graph.segments.iter().filter(|s| s.bridge) {
        let half = f64::from(segment.width) / 2.0;
        for w in segment.centerline.windows(2) {
            let mid = (w[0] + w[1]) / 2.0;
            let along = DVec2::new(w[1].x - w[0].x, w[1].z - w[0].z);
            if tile_of(mid.x, mid.z) != (tx, tz) || along.length() < 1e-6 {
                continue;
            }
            let out = along.normalize().perp();
            let steps = (along.length() / EDGE_STEP).ceil() as u32;
            for side in [-1.0, 1.0] {
                let edge = |k: u32| {
                    let c = w[0].lerp(w[1], f64::from(k) / f64::from(steps));
                    let e = DVec2::new(c.x, c.z) + out * side * half;
                    let open = !paved(e + out * side * PAST_EDGE, c.y + LIFT);
                    (DVec3::new(e.x, c.y + LIFT, e.y), open)
                };
                let mut last = edge(0);
                for k in 1..=steps {
                    let next = edge(k);
                    if last.1 && next.1 {
                        edges.push(DeckEdge {
                            a: last.0,
                            b: next.0,
                        });
                    }
                    last = next;
                }
            }
        }
    }
    edges
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::car::Player;
    use crate::route;
    use pitstop_map::{
        fixtures::grid_city,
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
            world.file(TileGround::build(part, &graph, &tile, own));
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
        let walls = outlines.iter().flat_map(|f| walled(tile, f)).chain(
            deck_edges(world.ground.graph(), (tile.tx, tile.tz))
                .into_iter()
                .map(|e| e.wall()),
        );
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

    /// Where a car driven south at 10 m/s from 15 m north of the bridge ends,
    /// having crossed under it at `x` unless something held it.
    fn under(city: &City, x: f64) -> DVec3 {
        let from = DVec3::new(x, 0.0, -195.0);
        drive(city, from, DVec3::Z, 10.0, 3.0).now.pos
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
}
