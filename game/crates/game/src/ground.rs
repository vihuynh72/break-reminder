//! What the car drives on: the paved ground of the tiles streaming has
//! loaded, the walls of their buildings or of the landmarks standing in for
//! them, and the posts standing along the streets: trees and light poles
//! from the tiles, signal poles and the posts of street signs from the road
//! graph, and landmarks' columns.

use crate::street_names::signs;
use crate::world::{campus, landmarks, props, signals, Roads, TileId};
use bevy::{
    math::{DVec2, DVec3},
    prelude::*,
};
use pitstop_core::ground::Ground;
use pitstop_map::{
    graph::{NodeId, RoadGraph},
    ground::MapGround,
    tile::{tile_of, Tile, TILE_SIZE},
};
use pitstop_vehicle::collide::{Post, Wall};
use std::collections::HashMap;
use std::sync::Arc;

/// Side of the squares walls and posts are filed by, m.
const CELL: f64 = 8.0;
/// Radius of a signal pole and of a street sign's post, as drawn, m.
const SIGNAL_POLE: f64 = 0.125;
const SIGN_POST: f64 = 0.05;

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

/// Walls and posts, filed by the squares of side `CELL` they reach into.
#[derive(Default)]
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
            .map(|(p, radius)| Post {
                at: DVec2::new(p.x, p.z),
                radius,
            })
            .collect();
        Self {
            ground: MapGround::paved(graph),
            tiles: HashMap::new(),
            streets: Solids::new(Vec::new(), streets),
        }
    }

    pub fn add(&mut self, tile: &Tile) {
        self.ground.add_tile(tile);
        // Buildings' outlines, but landmarks' own where they declare them.
        let (mut outlines, mut columns) = landmarks::solids(tile);
        let (walls, posts) = campus::solids(tile);
        outlines.extend(walls);
        columns.extend(posts);
        let walls = outlines.iter().flat_map(|f| {
            (0..f.len()).map(move |i| Wall {
                a: f[i],
                b: f[(i + 1) % f.len()],
            })
        });
        let props = props::posts(tile)
            .into_iter()
            .map(|(at, r)| (at, f64::from(r)));
        let posts = props.chain(columns).map(|(at, radius)| Post { at, radius });
        let solids = Solids::new(walls.collect(), posts.collect());
        self.tiles.insert((tile.tx, tile.tz), solids);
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
