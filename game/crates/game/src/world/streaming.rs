//! Tiles within 1,000 m of the camera load on worker threads, nearest
//! first; tiles beyond 1,400 m are dropped. The gap keeps a tile on the
//! border from flickering. A worker builds a tile's meshes and its ground,
//! so the main thread only files them.

use super::{BuiltTile, Palette, Part, TileId, Tiles, WorldSource};
use crate::ground::{street_posts, TileGround, WorldGround};
use crate::ipc::{READY, WORLD_LOADED};
use crate::origin::{OriginFocus, WorldPos};
use crate::rescue::Rescue;
use bevy::prelude::*;
use pitstop_map::ground::TilePlanner;
use pitstop_map::tile::{tile_of, Tile, TILE_SIZE};
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::atomic::Ordering::Relaxed;
use std::sync::{mpsc, Arc, Mutex, OnceLock};

pub const LOAD: f64 = 1_000.0;
pub const UNLOAD: f64 = 1_400.0;
/// Threads reading and building tiles. Building is most of a tile's cost,
/// tens of milliseconds each.
const WORKERS: usize = 3;

/// The tiles to keep around a moving point.
#[derive(Default)]
pub struct Ring {
    pub wanted: HashSet<TileId>,
}

impl Ring {
    /// Moves the ring to `(x, z)`; returns the tiles to load, nearest first,
    /// and the tiles to drop.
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
        load.sort_by(|&a, &b| distance(a, x, z).total_cmp(&distance(b, x, z)));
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

/// A tile as a worker hands it over: its meshes and props, its ground, and
/// the tile.
type Loaded = (BuiltTile, TileGround, Arc<Tile>);

#[derive(Resource)]
pub struct Streaming {
    ring: Ring,
    requests: mpsc::Sender<TileId>,
    results: Mutex<mpsc::Receiver<(TileId, Option<Loaded>)>>,
    pending: usize,
    spawned: HashMap<TileId, Entity>,
    /// Meshes still to put up, and the tile each hangs from.
    waiting: VecDeque<(Entity, Part, Mesh)>,
}

impl Streaming {
    /// Whether all there is around `(x, z)` has loaded, once the camera is there.
    pub fn settled(&self, x: f64, z: f64) -> bool {
        self.pending == 0 && self.ring.wanted.contains(&tile_of(x, z))
    }

    pub fn new(source: Arc<dyn WorldSource>) -> Self {
        let (requests, jobs) = mpsc::channel::<TileId>();
        let jobs = Arc::new(Mutex::new(jobs));
        let (done, results) = mpsc::channel();
        let graph = source.graph();
        // What all tiles are built from, made by the first worker to need it,
        // off the main thread.
        let shared = Arc::new(OnceLock::new());
        for n in 0..WORKERS {
            let (source, graph, shared) = (source.clone(), graph.clone(), shared.clone());
            let (jobs, done) = (jobs.clone(), done.clone());
            std::thread::Builder::new()
                .name(format!("tile loader {n}"))
                .spawn(move || {
                    let (index, planner) = shared.get_or_init(|| {
                        let index = super::TileIndex::new(&graph);
                        (index, TilePlanner::new(graph.clone()))
                    });
                    loop {
                        let Ok(id) = jobs.lock().unwrap().recv() else {
                            break;
                        };
                        let loaded = source.tile(id.0, id.1).map(|tile| {
                            let built = super::build(&tile, &graph, index, id);
                            let mut posts = built.props.posts();
                            posts.extend(index.signs(id).iter().flat_map(|s| s.posts()));
                            posts.extend(street_posts(&graph, id));
                            let ground =
                                TileGround::build(planner.part(&tile), &graph, &tile, posts);
                            (built, ground, Arc::new(tile))
                        });
                        if done.send((id, loaded)).is_err() {
                            break;
                        }
                    }
                })
                .expect("the tile loader threads start");
        }
        Self {
            ring: Ring::default(),
            requests,
            results: Mutex::new(results),
            pending: 0,
            spawned: HashMap::new(),
            waiting: VecDeque::new(),
        }
    }
}

pub fn stream(
    mut commands: Commands,
    focus: Single<&WorldPos, With<OriginFocus>>,
    mut streaming: ResMut<Streaming>,
    mut ground: ResMut<WorldGround>,
    mut tiles: ResMut<Tiles>,
    mut meshes: ResMut<Assets<Mesh>>,
    palette: Res<Palette>,
    rescue: Res<Rescue>,
) {
    let Streaming {
        ring,
        requests,
        results,
        pending,
        spawned,
        waiting,
    } = &mut *streaming;
    let (load, drop) = ring.update(focus.0.x, focus.0.z);
    for id in load {
        *pending += 1;
        requests.send(id).expect("the tile loader is running");
    }
    for id in drop {
        ground.remove(id);
        tiles.0.remove(&id);
        if let Some(root) = spawned.remove(&id) {
            waiting.retain(|(of, ..)| *of != root);
            commands.entity(root).despawn();
        }
    }
    // Until the game is ready, and behind the black of a move, every loaded
    // tile goes in at once; else one mesh a frame, and the next tile after
    // the last one's, as each is megabytes to upload.
    let shown = READY.load(Relaxed) && !rescue.busy();
    let take = match shown {
        true => usize::from(waiting.is_empty()),
        false => usize::MAX,
    };
    for (id, loaded) in results.get_mut().unwrap().try_iter().take(take) {
        *pending -= 1;
        // Dropped while it loaded, or loaded twice after a quick return.
        let wanted = ring.wanted.contains(&id) && !spawned.contains_key(&id);
        if let Some((built, part, tile)) = loaded.filter(|_| wanted) {
            ground.file(part);
            tiles.0.insert(id, tile);
            let (root, left) = super::spawn(&mut commands, &palette, id, built);
            waiting.extend(left.into_iter().map(|(part, mesh)| (root, part, mesh)));
            spawned.insert(id, root);
        }
    }
    let up = if shown { 1 } else { waiting.len() };
    for mesh in waiting.drain(..up.min(waiting.len())) {
        super::put_up(&mut commands, &mut meshes, &palette, mesh);
    }
    crate::startup::tiles(spawned.len(), ring.wanted.len());
    if *pending == 0 && !WORLD_LOADED.load(Relaxed) {
        crate::startup::mark(&format!("{} tiles around the camera loaded", spawned.len()));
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
