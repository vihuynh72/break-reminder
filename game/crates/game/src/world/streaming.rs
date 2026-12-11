//! Tiles within 1,000 m of the camera load on a worker thread; tiles beyond
//! 1,400 m are dropped. The gap keeps a tile on the border from flickering.

use super::{BuiltTile, Palette, TileId, WorldSource};
use crate::ground::WorldGround;
use crate::ipc::WORLD_LOADED;
use crate::origin::{OriginFocus, WorldPos};
use bevy::prelude::*;
use pitstop_map::graph::RoadGraph;
use pitstop_map::tile::{tile_of, Tile, TILE_SIZE};
use std::collections::{HashMap, HashSet};
use std::sync::atomic::Ordering::Relaxed;
use std::sync::{mpsc, Arc, Mutex};

pub const LOAD: f64 = 1_000.0;
pub const UNLOAD: f64 = 1_400.0;

/// The tiles to keep around a moving point.
#[derive(Default)]
pub struct Ring {
    pub wanted: HashSet<TileId>,
}

impl Ring {
    /// Moves the ring to `(x, z)`; returns the tiles to load and the tiles to drop.
    pub fn update(&mut self, x: f64, z: f64) -> (Vec<TileId>, Vec<TileId>) {
        let reach = (LOAD / TILE_SIZE).ceil() as i32 + 1;
        let (cx, cz) = tile_of(x, z);
        let mut load = Vec::new();
        for tx in cx - reach..=cx + reach {
            for tz in cz - reach..=cz + reach {
                if distance((tx, tz), x, z) <= LOAD && self.wanted.insert((tx, tz)) {
                    load.push((tx, tz));
                }
            }
        }
        let drop: Vec<TileId> = self
            .wanted
            .iter()
            .copied()
            .filter(|&id| distance(id, x, z) > UNLOAD)
            .collect();
        for id in &drop {
            self.wanted.remove(id);
        }
        (load, drop)
    }
}

/// Meters from `(x, z)` to the nearest point of a tile.
fn distance((tx, tz): TileId, x: f64, z: f64) -> f64 {
    let gap = |p: f64, t: i32| {
        let start = f64::from(t) * TILE_SIZE;
        (start - p).max(p - start - TILE_SIZE).max(0.0)
    };
    gap(x, tx).hypot(gap(z, tz))
}

#[derive(Resource)]
pub struct Streaming {
    ring: Ring,
    requests: mpsc::Sender<TileId>,
    results: Mutex<mpsc::Receiver<(TileId, Option<(BuiltTile, Tile)>)>>,
    pending: usize,
    spawned: HashMap<TileId, Entity>,
}

impl Streaming {
    pub fn new(source: Arc<dyn WorldSource>) -> Self {
        let (requests, jobs) = mpsc::channel::<TileId>();
        let (done, results) = mpsc::channel();
        std::thread::Builder::new()
            .name("tile loader".into())
            .spawn(move || {
                let graph = source.graph();
                let index = super::TileIndex::new(&graph);
                let keep = Keep {
                    source,
                    last: Mutex::new(None),
                };
                for id in jobs {
                    let built = super::build(&keep, &graph, &index, id);
                    let tile = keep.last.lock().unwrap().take();
                    if done.send((id, built.zip(tile))).is_err() {
                        break;
                    }
                }
            })
            .expect("the tile loader thread starts");
        Self {
            ring: Ring::default(),
            requests,
            results: Mutex::new(results),
            pending: 0,
            spawned: HashMap::new(),
        }
    }
}

/// Keeps the last tile the mesh builder read, for the ground.
struct Keep {
    source: Arc<dyn WorldSource>,
    last: Mutex<Option<Tile>>,
}

impl WorldSource for Keep {
    fn graph(&self) -> Arc<RoadGraph> {
        self.source.graph()
    }

    fn tile(&self, tx: i32, tz: i32) -> Option<Tile> {
        let tile = self.source.tile(tx, tz);
        self.last.lock().unwrap().clone_from(&tile);
        tile
    }
}

pub fn stream(
    mut commands: Commands,
    focus: Single<&WorldPos, With<OriginFocus>>,
    mut streaming: ResMut<Streaming>,
    mut ground: ResMut<WorldGround>,
    mut meshes: ResMut<Assets<Mesh>>,
    palette: Res<Palette>,
) {
    let Streaming {
        ring,
        requests,
        results,
        pending,
        spawned,
    } = &mut *streaming;
    let (load, drop) = ring.update(focus.0.x, focus.0.z);
    for id in load {
        *pending += 1;
        requests.send(id).expect("the tile loader is running");
    }
    for id in drop {
        ground.remove(id);
        if let Some(root) = spawned.remove(&id) {
            commands.entity(root).despawn();
        }
    }
    while let Ok((id, built)) = results.get_mut().unwrap().try_recv() {
        *pending -= 1;
        // Dropped while it loaded, or loaded twice after a quick return.
        if !ring.wanted.contains(&id) || spawned.contains_key(&id) {
            continue;
        }
        if let Some((built, tile)) = built {
            ground.add(&tile);
            let root = super::spawn(&mut commands, &mut meshes, &palette, id, built);
            spawned.insert(id, root);
        }
    }
    if *pending == 0 {
        WORLD_LOADED.store(true, Relaxed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn streaming_loads_ring() {
        let within = |ids: &HashSet<TileId>, x, z, r| ids.iter().all(|&id| distance(id, x, z) <= r);
        let mut ring = Ring::default();
        let (load, drop) = ring.update(100.0, 100.0);
        assert!(drop.is_empty());
        assert_eq!(load.len(), ring.wanted.len());
        assert!(within(&ring.wanted, 100.0, 100.0, LOAD));
        assert!(ring.wanted.contains(&(2, 0)) && !ring.wanted.contains(&(3, 0)));
        let before = ring.wanted.clone();

        // 2 km east: the far side loads, the near side goes, the band between stays.
        let (load, drop) = ring.update(2_100.0, 100.0);
        assert!(within(&ring.wanted, 2_100.0, 100.0, UNLOAD));
        for tx in -6..12 {
            for tz in -6..6 {
                let d = distance((tx, tz), 2_100.0, 100.0);
                if d <= LOAD {
                    assert!(ring.wanted.contains(&(tx, tz)));
                }
                assert_eq!(
                    drop.contains(&(tx, tz)),
                    before.contains(&(tx, tz)) && d > UNLOAD
                );
                assert_eq!(
                    load.contains(&(tx, tz)),
                    !before.contains(&(tx, tz)) && d <= LOAD
                );
            }
        }
        assert!(drop.contains(&(-1, 0)));
        // Tile (1, 0) ends 1,076 m away: outside the load radius, kept by the gap.
        assert!(ring.wanted.contains(&(1, 0)) && !load.contains(&(1, 0)));
    }
}
