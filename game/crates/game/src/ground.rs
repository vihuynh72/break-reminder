//! What the car drives on: the terrain of the tiles streaming has loaded,
//! and the walls of their buildings.

use crate::world::{Roads, TileId};
use bevy::{
    math::{DVec2, DVec3},
    prelude::*,
};
use pitstop_core::ground::Ground;
use pitstop_map::{
    graph::RoadGraph,
    ground::MapGround,
    tile::{tile_of, Tile},
};
use pitstop_vehicle::collide::Wall;
use std::collections::HashMap;
use std::sync::Arc;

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
    walls: HashMap<TileId, Vec<Wall>>,
}

impl WorldGround {
    pub fn new(graph: Arc<RoadGraph>) -> Self {
        Self {
            ground: MapGround::new(graph),
            walls: HashMap::new(),
        }
    }

    pub fn add(&mut self, tile: &Tile) {
        self.ground.add_tile(tile);
        let walls = tile.buildings.iter().flat_map(|building| {
            let f = &building.footprint;
            (0..f.len()).map(move |i| Wall {
                a: f[i],
                b: f[(i + 1) % f.len()],
            })
        });
        self.walls.insert((tile.tx, tile.tz), walls.collect());
    }

    pub fn remove(&mut self, (tx, tz): TileId) {
        self.ground.remove_tile(tx, tz);
        self.walls.remove(&(tx, tz));
    }

    /// `p` moved onto the ground level nearest it, where there is ground.
    pub fn settle(&self, p: DVec3) -> DVec3 {
        p.with_y(self.ground.contact(p.x, p.z, p.y).map_or(p.y, |c| c.height))
    }

    /// The walls within `reach` meters of `(x, z)`. A building belongs to the
    /// tile holding its middle, so the neighboring tiles are searched too.
    pub fn walls_near(&self, x: f64, z: f64, reach: f64) -> Vec<Wall> {
        let (cx, cz) = tile_of(x, z);
        let p = DVec2::new(x, z);
        let near = |w: &&Wall| {
            let d = w.b - w.a;
            let t = ((p - w.a).dot(d) / d.length_squared().max(1e-9)).clamp(0.0, 1.0);
            p.distance(w.a + d * t) < reach
        };
        let mut found = Vec::new();
        for tx in cx - 1..=cx + 1 {
            for tz in cz - 1..=cz + 1 {
                if let Some(walls) = self.walls.get(&(tx, tz)) {
                    found.extend(walls.iter().filter(near));
                }
            }
        }
        found
    }
}
