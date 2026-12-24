//! What stands beside the freeways, on a small one and on the whole map at
//! `PITSTOP_PACK`.

use super::*;
use crate::world::freeway::rail::tests::bridges;
use crate::world::{source, TileIndex};
use pitstop_map::tile::{tile_of, Building, HeightGrid};
use std::collections::BTreeSet;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// Nothing stands nearer than this to the edge of a freeway or ramp, m.
const CLEAR: f64 = 0.9;

/// Level ground north of z = 0, with homes in a row to the west along some of
/// it.
fn tile(tx: i32) -> Tile {
    let home = |k: i32| {
        let (x, z) = (-40.0, -300.0 + 15.0 * f64::from(k));
        Building {
            footprint: [(0.0, 0.0), (9.0, 0.0), (9.0, 10.0), (0.0, 10.0)]
                .map(|(a, b)| DVec2::new(x + a, z + b))
                .to_vec(),
            base_y: 0.0,
            height: 6.0,
            kind: BuildingKind::House,
            name: None,
        }
    };
    Tile {
        tx,
        tz: -1,
        terrain: HeightGrid {
            n: 129,
            cell: 4.0,
            heights: vec![0.0; 129 * 129],
        },
        buildings: (0..12).filter(|_| tx < 0).map(home).collect(),
        trees: Vec::new(),
        lights: Vec::new(),
        areas: Vec::new(),
        rails: Vec::new(),
    }
}

#[test]
fn the_edges_run_on_over_the_joints_and_close_on_the_bridges() {
    let graph = bridges(14.0);
    let edges = Edges::new(&graph);
    let runs = edges.runs(&graph, DVec2::splat(-600.0), DVec2::splat(600.0));
    // The two edges of each side, 7 m and 17 m from the middle, 380 m long.
    assert_eq!(runs.len(), 4);
    for run in &runs {
        assert_eq!(run.len(), 76);
        let step = |w: &[Place]| w[0].at.distance(w[1].at);
        assert!(run.windows(2).all(|w| (step(w) - 5.0).abs() < 1e-6));
        for place in run {
            let (x, out) = (place.at.x, place.out.x);
            let far = if place.inner { 7.0 } else { 17.0 };
            assert!((x.abs() - far).abs() < 1e-6 && (x * out > 0.0) != place.inner);
            // The joints before and after a bridge are 10 m long.
            let bridge = (-280.5..-199.5).contains(&place.at.z);
            assert!(place.open || bridge, "closed at {}", place.at);
            assert!(!place.open || !(-270.0..-210.0).contains(&place.at.z));
        }
    }
}

#[test]
fn the_land_tells_what_comes_first_past_an_edge() {
    let graph = bridges(14.0);
    let edges = Edges::new(&graph);
    let land = Land::new(&graph, &tile(-1));
    let runs = edges.runs(&graph, DVec2::new(-20.0, -200.0), DVec2::new(0.0, -150.0));
    for place in runs.iter().flatten() {
        let past = land.past(place);
        if place.inner {
            // The other side, across the 14 m between.
            assert!(matches!(past.road, Some((What::Fast, x, _)) if (x - 14.0).abs() < 0.5));
        } else {
            assert!(past.road.is_none());
            // Homes 14 m off, with 5 m between them.
            let home = (past.free - 14.0).abs() < 0.5;
            assert!(home || past.free == FAR, "{} m", past.free);
        }
    }
    assert_eq!(runs.len(), 2);
}

#[test]
fn a_fence_stands_along_the_land_and_not_on_a_bridge() {
    let graph = bridges(14.0);
    let edges = Edges::new(&graph);
    let plan = |tx| plan(&graph, &edges, &[], &tile(tx)).panels;
    let [near, far] = [plan(-1), plan(0)];
    // The two sides end 17 m from the middle, and are on bridges from 210 m
    // to 270 m up it.
    for panel in near.iter().chain(&far) {
        let middle = (panel.a + panel.b) / 2.0;
        assert!(!(-270.0..-210.0).contains(&middle.z), "on a bridge");
        assert!(panel.a.x.abs() - 17.0 > CLEAR, "in the way at {}", panel.a);
    }
    assert!(near.len() > 40 && far.len() > 40);
}

/// Calls `work` with 0 to `n` on every core.
fn each<T: Send>(n: usize, work: impl Fn(usize) -> Option<T> + Sync) -> Vec<T> {
    let (next, found) = (AtomicUsize::new(0), Mutex::new(Vec::new()));
    std::thread::scope(|scope| {
        for _ in 0..std::thread::available_parallelism().map_or(4, |n| n.get()) {
            scope.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                if i >= n {
                    break;
                }
                let done = work(i);
                found.lock().unwrap().extend(done);
            });
        }
    });
    found.into_inner().unwrap()
}

/// Prints what all of it comes to, the fullest tiles first, and that nothing
/// stands in a car's way. Run with `PITSTOP_PACK=<pack> cargo test -p
/// pitstop-game roadside_on_the_map -- --ignored --nocapture`.
#[test]
#[ignore]
fn roadside_on_the_map() {
    struct Of {
        id: TileId,
        /// Of the posts and links.
        vertices: [u32; 2],
        took: Duration,
        /// Meters of fence.
        long: f64,
        faults: Vec<String>,
    }
    let pack = std::env::var("PITSTOP_PACK").unwrap();
    let source = source(Some(pack.as_ref())).unwrap();
    let graph = source.graph();
    let index = TileIndex::new(&graph);
    let fast = graph.segments.iter().filter(|s| roads::freeway(s.class));
    let ids = fast.flat_map(|s| s.centerline.iter().map(|p| tile_of(p.x, p.z)));
    let ids: Vec<TileId> = ids.collect::<BTreeSet<_>>().into_iter().collect();
    let mut tiles: Vec<Of> = each(ids.len(), |i| {
        let id = ids[i];
        let tile = source.tile(id.0, id.1)?;
        let start = Instant::now();
        let side = index.roadside(&graph, &tile);
        let took = start.elapsed();
        let land = Land::new(&graph, &tile);
        let mut faults = Vec::new();
        let mut check = |what: &str, p: DVec3| {
            let room = land.room(flat(p)).fast;
            if room < CLEAR {
                faults.push(format!("{what} {room:.2} m from a road at {p:.0}"));
            }
        };
        let mut long = 0.0;
        for panel in &side.panels {
            long += panel.a.distance(panel.b);
            (0..=10).for_each(|k| check("a fence", panel.a.lerp(panel.b, f64::from(k) / 10.0)));
        }
        let mut parts = [0; 2].map(|_| Geometry::new(corner(id)));
        let [posts, links] = &mut parts;
        side.build(posts, links);
        Some(Of {
            id,
            vertices: parts.map(|g| g.vertex_count()),
            took,
            long,
            faults,
        })
    });
    let of = |t: &Of| t.vertices.iter().sum::<u32>();
    tiles.sort_by_key(|t| std::cmp::Reverse(of(t)));
    println!("tile: vertices of posts, links; plan; m of fence");
    for t in tiles.iter().take(8) {
        println!(
            "{:?}: {:?}; {:.1?}; {:.0}",
            t.id, t.vertices, t.took, t.long
        );
    }
    let n = tiles.len();
    let slowest = tiles.iter().map(|t| t.took).max().unwrap();
    let all: Duration = tiles.iter().map(|t| t.took).sum();
    let long = tiles.iter().map(|t| t.long).sum::<f64>() / 1000.0;
    println!(
        "{n} tiles, {long:.1} km of fence, {} vertices in the mean",
        tiles.iter().map(of).sum::<u32>() / n as u32,
    );
    println!(
        "planned in {:.1?} each, the slowest {slowest:.1?}",
        all / n as u32
    );
    let faults: Vec<&String> = tiles.iter().flat_map(|t| &t.faults).collect();
    faults.iter().take(40).for_each(|fault| println!("{fault}"));
    assert!(faults.is_empty(), "{} faults", faults.len());
}
