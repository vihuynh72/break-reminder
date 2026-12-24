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
use std::panic::{catch_unwind, AssertUnwindSafe};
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
                    let shared = || {
                        shared.get_or_init(|| {
                            let index = super::TileIndex::new(&graph);
                            (index, TilePlanner::new(graph.clone()))
                        })
                    };
                    let load = |id: TileId| -> Option<Loaded> {
                        let (index, planner) = shared();
                        let mut tile = source.tile(id.0, id.1)?;
                        let side = index.roadside(&graph, &mut tile);
                        let beside = side.solids();
                        let built = super::build(&tile, &graph, index, id, side);
                        let mut posts = built.props.posts();
                        posts.extend(index.signs(id).iter().flat_map(|s| s.posts()));
                        let (heads, feet) = (&built.signals, &built.sign_posts);
                        posts.extend(street_posts(super::corner(id), heads, feet));
                        let part = planner.part(&tile);
                        let ground = TileGround::build(part, &graph, &tile, posts, beside);
                        Some((built, ground, Arc::new(tile)))
                    };
                    // A tile that cannot be built is left out: waited for, it
                    // would keep the game loading for ever.
                    let load = |id| catch_unwind(AssertUnwindSafe(|| load(id))).unwrap_or_default();
                    // Begun before the first tile is asked for.
                    let _ = catch_unwind(AssertUnwindSafe(|| _ = shared()));
                    loop {
                        let Ok(id) = jobs.lock().unwrap().recv() else {
                            break;
                        };
                        if done.send((id, load(id))).is_err() {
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
    use pitstop_map::graph::RoadGraph;

    #[test]
    fn a_tile_that_cannot_be_built_is_left_out() {
        struct Damaged;
        impl WorldSource for Damaged {
            fn graph(&self) -> Arc<RoadGraph> {
                Arc::default()
            }
            fn tile(&self, _: i32, _: i32) -> Option<Tile> {
                panic!("a damaged tile")
            }
        }
        let mut streaming = Streaming::new(Arc::new(Damaged));
        // More of them than there are workers.
        for tx in 0..=WORKERS as i32 {
            streaming.requests.send((tx, 0)).unwrap();
        }
        let results = streaming.results.get_mut().unwrap();
        for _ in 0..=WORKERS {
            let wait = std::time::Duration::from_secs(20);
            let (_, loaded) = results.recv_timeout(wait).expect("word of each tile");
            assert!(loaded.is_none());
        }
    }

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

    /// Bytes in use on the heap.
    fn heap() -> f64 {
        #[repr(C)]
        #[derive(Default)]
        struct Stats {
            blocks: u32,
            used: usize,
            most: usize,
            held: usize,
        }
        extern "C" {
            fn malloc_zone_statistics(zone: *mut std::ffi::c_void, stats: *mut Stats);
        }
        let mut stats = Stats::default();
        // SAFETY: the struct is laid out as the system's, and no zone means all.
        unsafe { malloc_zone_statistics(std::ptr::null_mut(), &mut stats) };
        stats.used as f64
    }

    /// Runs `f` and prints how long it took and what it left on the heap.
    fn cost<T>(name: &str, f: impl FnOnce() -> T) -> T {
        let (was, start) = (heap(), std::time::Instant::now());
        let made = f();
        let took = start.elapsed().as_secs_f64() * 1e3;
        eprintln!("{name:<42} {took:>9.1} ms {:>8.1} MB", (heap() - was) / 1e6);
        made
    }

    /// Prints what the map pack at `PITSTOP_PACK` costs in time and memory:
    /// at launch, for the tiles around the car, and as one drives. Run with
    /// `PITSTOP_PACK=<pack> cargo test -p pitstop-game what_a_map_costs --
    /// --ignored --nocapture`.
    #[test]
    #[ignore = "prints what a whole map pack costs"]
    fn what_a_map_costs() {
        use crate::gps::{places::Target, Trip};
        use bevy::math::{DVec2, DVec3};
        use pitstop_map::index::LaneIndex;
        use pitstop_traffic::{PlayerObs, TrafficConfig, TrafficSim};

        let dir = std::env::var("PITSTOP_PACK").unwrap();
        let (at, yaw) = (DVec3::new(583.96, 27.63, 322.91), -2.7188);
        let from = DVec2::new(at.x, at.z);

        let source = cost("the pack opened", || {
            crate::world::source(Some(std::path::Path::new(&dir))).unwrap()
        });
        let graph = source.graph();
        eprintln!(
            "  {} segments, {} lanes, {} connections, {} nodes",
            graph.segments.len(),
            graph.lanes.len(),
            graph.connections.len(),
            graph.nodes.len()
        );
        let index = cost("the tile index", || super::super::TileIndex::new(&graph));
        let planner = cost("one loader's planner", || TilePlanner::new(graph.clone()));
        let mut ground = cost("the paved ground", || WorldGround::new(graph.clone()));
        let lanes = cost("the lane index", || LaneIndex::new(&graph));
        let ways = cost("the ways for routes", || crate::route::Ways::new(&graph));
        let rescue = cost("the rescue's dead ends", || Rescue::new(&graph));
        let places = cost("the places list", || crate::gps::load(&*source));
        let mut traffic = cost("the traffic's network", || {
            TrafficSim::new(graph.clone(), TrafficConfig::default())
        });
        let mut player = PlayerObs {
            pos: at,
            yaw,
            ..Default::default()
        };
        cost("the first step of the traffic", || {
            traffic.step(1.0 / 60.0, 0.0, 12.0, &player).len()
        });
        cost("600 steps of the traffic", || {
            (0..600)
                .map(|k| {
                    traffic
                        .step(1.0 / 60.0, f64::from(k) / 60.0, 12.0, &player)
                        .len()
                })
                .sum::<usize>()
        });
        player.pos.x += 60.0;
        cost("a step of it 60 m on", || {
            traffic.step(1.0 / 60.0, 10.0, 12.0, &player).len()
        });
        drop(traffic);
        use crate::minimap::roads::Filed;
        let filed = cost("the roads filed for the maps", || Filed::new(graph.clone()));
        for span in [2_000.0, 6_000.0, 12_000.0, 24_000.0, 48_000.0] {
            let name = format!("  a map {:.0} km high", span / 1e3);
            let (n, made) = cost(&name, || {
                filed.drawn(Vec2::new(at.x as f32, -at.z as f32), span)
            });
            eprintln!("    {n} squares, {made} corners");
        }

        let ids = Ring::default().update(at.x, at.z).0;
        eprintln!("around the car, {} tiles:", ids.len());
        let mut tiles: Vec<Tile> = cost("reading them", || {
            ids.iter().filter_map(|t| source.tile(t.0, t.1)).collect()
        });
        let all = |f: &dyn Fn(TileId) -> usize| ids.iter().map(|&id| f(id)).sum::<usize>();
        cost("  deck edges", || {
            all(&|id| crate::ground::deck_edges(&graph, id).len())
        });
        cost("  rails", || {
            all(&|id| super::super::freeway::rail::rails(&graph, id).len())
        });
        cost("  freeway barriers", || {
            all(&|id| super::super::freeway::median::barriers(&graph, id).len())
        });
        // One at a time: drawn, they are the most of the game's memory.
        cost("drawing them, and their ground", || {
            for tile in &mut tiles {
                let id = (tile.tx, tile.tz);
                let side = index.roadside(&graph, tile);
                let beside = side.solids();
                let built = super::super::build(tile, &graph, &index, id, side);
                let posts = built.props.posts();
                ground.file(TileGround::build(
                    planner.part(tile),
                    &graph,
                    tile,
                    posts,
                    beside,
                ));
            }
        });

        eprintln!("as one drives:");
        let near: Vec<DVec3> = graph.lanes.iter().map(|l| l.path[0]).collect();
        let near: Vec<DVec3> = near
            .into_iter()
            .filter(|p| p.distance(at) < 900.0)
            .collect();
        let many = near.iter().cycle().take(10_000);
        cost("10,000 looks at the ground", || {
            many.clone().map(|&p| ground.settle(p).y).sum::<f64>()
        });
        cost("10,000 looks for a lane", || {
            many.filter(|&&p| lanes.nearest(p, yaw).is_some()).count()
        });
        cost("1,000 looks for a neighborhood", || {
            let list = source.neighborhoods();
            let named = |_: &i32| crate::street_names::neighborhood(&list, from).is_some();
            (0..1_000).filter(named).count()
        });
        let route = |name: &str, target: &Target| {
            let mut trip = Trip::new(&graph, &ways, name, target, 0.0);
            trip.replan(&graph, &ways, &lanes, (at, yaw), 0.0);
            trip.plan.map(|p| p.line.length())
        };
        let streets = places
            .list
            .iter()
            .filter(|p| matches!(p.target, Target::Street(_)));
        let mut far: Vec<_> = streets.map(|p| (p.nearest(from).1, p)).collect();
        far.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (_, p) in &far[..3] {
            let long = cost("a route to a street at the far end", || {
                route(&p.name, &p.target)
            });
            eprintln!("  {:.1} km", long.unwrap_or(0.0) / 1e3);
        }
        let famous = cost("the famous places", || places.famous(from, 16));
        cost("16 routes to weigh an offer", || {
            let to = |k: &usize| route(&places.list[*k].name, &places.list[*k].target);
            famous.iter().filter_map(to).count()
        });
        cost("the nearby places", || places.nearby(from, 16).len());
        for query in ["city hall", "1st and julian", "santa clara", "san fer"] {
            cost(&format!("a search for {query}"), || {
                places.search(query, from, 8).len()
            });
        }
        cost("a road near a click on a street", || {
            rescue.road_near(&graph, from).is_some()
        });
        let out = graph.nodes.iter().map(|n| n.pos).fold(at, DVec3::min);
        cost("a road near a click off the map", || {
            rescue
                .road_near(&graph, DVec2::new(out.x - 900.0, out.z))
                .is_some()
        });
    }
}
