//! What stands beside the freeways, on a small one and on the whole map at
//! `PITSTOP_PACK`.

use super::edges::View;
use super::*;
use crate::world::freeway::{rail::tests::bridges, signs::signs};
use crate::world::markings::freeway::tests::exit;
use crate::world::{source, TileIndex};
use pitstop_map::tile::{tile_of, Building, HeightGrid, Tree, TreeKind};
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
    let edges = Edges::new(&graph, std::iter::empty());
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
    let edges = Edges::new(&graph, std::iter::empty());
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
fn a_wall_stands_before_homes_and_a_fence_where_there_are_none() {
    let graph = bridges(14.0);
    let edges = Edges::new(&graph, std::iter::empty());
    let plan = |tx| plan(&graph, &edges, &[], &mut tile(tx)).panels;
    let [near, far] = [plan(-1), plan(0)];
    // The two sides end 17 m from the middle, and are on bridges from 210 m
    // to 270 m up it.
    for panel in near.iter().chain(&far) {
        let middle = (panel.a + panel.b) / 2.0;
        assert!(!(-270.0..-210.0).contains(&middle.z), "on a bridge");
        // On the level ground beside it.
        let off = panel.a.x.abs() - 17.0;
        assert!((CLEAR..4.7).contains(&off), "{off} m off at {}", panel.a);
    }
    let walls = |panels: &[Panel]| panels.iter().filter(|p| p.top.is_some()).count();
    assert!(walls(&near) >= 20, "{} panels of wall", walls(&near));
    assert!(near.len() > walls(&near), "no fence beyond the homes");
    assert!(!far.is_empty() && walls(&far) == 0);
}

#[test]
fn a_fence_stands_close_where_a_car_could_not_back_away() {
    let graph = bridges(14.0);
    let edges = Edges::new(&graph, std::iter::empty());
    // How far off the pavement those east of the freeway stand, with land that
    // falls away from it and with the post of a lamp beside it.
    let off = |fall: f32, posts: &[DVec2]| {
        let mut tile = tile(0);
        for (k, y) in tile.terrain.heights.iter_mut().enumerate() {
            *y = -((k % 129) as f32 * 4.0 - 17.0).max(0.0) * fall;
        }
        let panels = plan(&graph, &edges, posts, &mut tile).panels;
        let near = panels.iter().filter(|p| (-155.0..-140.0).contains(&p.a.z));
        let off: Vec<f64> = near.map(|p| p.a.x - 17.0).collect();
        assert!(!off.is_empty());
        off
    };
    let post = DVec2::new(18.5, -150.0);
    let near = |to: f64| move |x: &f64| (x - to).abs() < 0.1;
    assert!(off(0.0, &[]).iter().all(near(4.0)));
    assert!(off(0.3, &[]).iter().all(near(1.85)));
    assert!(off(0.0, &[post]).iter().all(near(1.85)));
}

#[test]
fn a_wall_holds_a_bank_too_steep_to_stand() {
    let graph = bridges(14.0);
    let edges = Edges::new(&graph, std::iter::empty());
    // From 3 m off the pavement on it rises as fast as it goes back, 7 m high.
    let mut tile = tile(-1);
    for (k, y) in tile.terrain.heights.iter_mut().enumerate() {
        let x = (k % 129) as f32 * 4.0 - 512.0;
        *y = (-20.0 - x).clamp(0.0, 7.0);
    }
    let side = plan(&graph, &edges, &[], &mut tile);
    // On all the 260 m of road but for a little at its ends.
    assert!(side.held.len() > 40, "{} panels", side.held.len());
    for held in &side.held {
        let (face, x) = (held.walls().next().unwrap(), held.foot[0].x);
        assert!((-22.0..-17.0 - CLEAR).contains(&x), "at {x}");
        assert!((4.0..6.0).contains(&face.top), "up to {}", face.top);
    }
    // No car gets behind it at the two ends of each of its two lengths, before
    // and after the bridge.
    let sides = side.held.iter().flat_map(|h| h.walls().skip(1));
    let sides: Vec<Wall> = sides.collect();
    assert_eq!(sides.len(), 4);
    assert!(sides.iter().all(|w| w.a.distance(w.b) > 3.0));
    // What stands along the edge of the land stands above it.
    let up = |p: &Panel| p.a.y > 4.0 && p.a.x < -23.0;
    assert!(!side.panels.is_empty() && side.panels.iter().all(up));
}

#[test]
fn trees_of_the_map_make_room_for_a_wall() {
    let graph = bridges(14.0);
    let edges = Edges::new(&graph, std::iter::empty());
    let mut tile = tile(-1);
    let tree = |x| Tree {
        pos: DVec3::new(x, 0.0, -160.0),
        height: 9.0,
        crown: 8.0,
        kind: Default::default(),
    };
    // The wall stands at x = -21: one on it, one close behind, one far off.
    tile.trees = [-21.3, -23.0, -60.0].map(tree).to_vec();
    plan(&graph, &edges, &[], &mut tile);
    let own = tile.trees.iter().filter(|t| t.pos.z == -160.0);
    let own: Vec<(f64, f32)> = own.map(|t| (t.pos.x, t.crown)).collect();
    assert_eq!(own.len(), 2, "{own:?}");
    assert!(own[0].1 < 4.5 && own[1] == (-60.0, 8.0), "{own:?}");
}

#[test]
fn no_trunk_stands_where_a_car_would_come_down_on_it() {
    let graph = bridges(14.0);
    let edges = Edges::new(&graph, std::iter::empty());
    // The land east of the freeway, level or falling away from it.
    let trunks = |fall: f32| {
        let mut tile = tile(0);
        for (k, y) in tile.terrain.heights.iter_mut().enumerate() {
            *y = -((k % 129) as f32 * 4.0 - 17.0).max(0.0) * fall;
        }
        plan(&graph, &edges, &[], &mut tile);
        // Beside the road, not past its ends.
        let beside = |t: &&Tree| t.pos.x > 17.0 && (-380.0..0.0).contains(&t.pos.z);
        let shrub = |t: &Tree| matches!(t.kind, TreeKind::Shrub | TreeKind::FloweringShrub);
        tile.trees
            .iter()
            .filter(beside)
            .filter(|t| !shrub(t))
            .count()
    };
    assert!(trunks(0.0) > 0);
    assert_eq!(trunks(0.3), 0);
}

#[test]
fn a_wall_does_not_hide_a_sign() {
    let graph = bridges(14.0);
    let mut edges = Edges::new(&graph, std::iter::empty());
    let count = |edges: &Edges| {
        let panels = plan(&graph, edges, &[], &mut tile(-1)).panels;
        panels.iter().filter(|p| p.top.is_some()).count()
    };
    let all = count(&edges);
    // From a lane to a sign that stands off the road, low over the wall.
    let sign = DVec3::new(-60.0, 5.6, -200.0);
    edges.show(DVec3::new(-7.0, 1.2, -140.0), sign);
    let left = count(&edges);
    assert!((all - 2..all).contains(&left), "{left} of {all}");
}

#[test]
fn a_sign_is_looked_at_all_the_way_from_far_off() {
    let mut graph = exit();
    // Its ramp's sign has something to say.
    graph.segments[2].places = vec!["Here".to_string()];
    let signs = signs(&graph);
    assert!(!signs.is_empty());
    let edges = Edges::new(&graph, signs.values().flatten());
    let views = (-2..2).flat_map(|x| (-3..1).map(move |z| (x, z)));
    let views = views.flat_map(|id| edges.views(id));
    // Not those of cars where the two roads end.
    let views: Vec<&View> = views.filter(|v| v.to.y > 2.0).collect();
    let far = views.iter().map(|v| v.eye.distance(v.to));
    let (near, far) = far.fold((f64::INFINITY, 0.0_f64), |(a, b), d| (a.min(d), b.max(d)));
    assert!(
        near < 60.0 && (380.0..420.0).contains(&far),
        "{near} to {far}"
    );
    // The freeway goes north, its pavement around x = 0.
    assert!(views
        .iter()
        .all(|v| v.eye.z > v.to.z && v.eye.x.abs() < 6.0));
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
/// stands in a car's way or hides a sign or a merge. Run with
/// `PITSTOP_PACK=<pack> cargo test -p pitstop-game roadside_on_the_map --
/// --ignored --nocapture`.
#[test]
#[ignore]
fn roadside_on_the_map() {
    struct Of {
        id: TileId,
        /// Of the walls, the fences' posts and links, and the ground cover.
        vertices: [u32; 4],
        trees: usize,
        took: Duration,
        /// Meters of wall, of fence and of banks held.
        long: [f64; 3],
        faults: Vec<String>,
    }
    let pack = std::env::var("PITSTOP_PACK").unwrap();
    let source = source(Some(pack.as_ref())).unwrap();
    let graph = source.graph();
    let signs = signs(&graph);
    let start = Instant::now();
    let edges = Edges::new(&graph, signs.values().flatten());
    println!("the edges in {:.0?}", start.elapsed());
    let index = TileIndex::new(&graph);
    let fast = graph.segments.iter().filter(|s| roads::freeway(s.class));
    let ids = fast.flat_map(|s| s.centerline.iter().map(|p| tile_of(p.x, p.z)));
    let ids: Vec<TileId> = ids.collect::<BTreeSet<_>>().into_iter().collect();
    let mut tiles: Vec<Of> = each(ids.len(), |i| {
        let id = ids[i];
        let mut tile = source.tile(id.0, id.1)?;
        let own: Vec<DVec3> = tile.trees.iter().map(|t| t.pos).collect();
        let start = Instant::now();
        let side = index.roadside(&graph, &mut tile);
        let took = start.elapsed();
        let (land, views) = (Land::new(&graph, &tile), edges.views(id));
        let mut faults = Vec::new();
        let mut check = |what: &str, p: DVec3| {
            let room = land.room(flat(p)).fast;
            if room < CLEAR {
                faults.push(format!("{what} {room:.2} m from a road at {p:.0}"));
            }
        };
        let mut long = [0.0; 3];
        for panel in &side.panels {
            long[usize::from(panel.top.is_none())] += panel.a.distance(panel.b);
            (0..=10).for_each(|k| check("a wall", panel.a.lerp(panel.b, f64::from(k) / 10.0)));
        }
        for held in &side.held {
            let [a, b] = held.foot;
            long[2] += a.distance(b);
            (0..=10).for_each(|k| check("a bank", a.lerp(b, f64::from(k) / 10.0)));
        }
        let new = tile.trees.iter().filter(|t| !own.contains(&t.pos));
        let trees: Vec<&Tree> = new.collect();
        trees.iter().for_each(|t| check("a tree", t.pos));
        // What stands on the line from the eyes, all the way.
        let hides = |view: &View| {
            (0..=200).find_map(|k| {
                let p = view.eye.lerp(view.to, f64::from(k) / 200.0);
                let by_wall = side.panels.iter().find(|w| {
                    let far = off(flat(w.a), flat(w.b), flat(p)).0;
                    w.top.is_some_and(|top| p.y < top) && far < 0.1
                });
                let by_tree = trees.iter().find(|t| {
                    let far = flat(t.pos).distance(flat(p));
                    far < f64::from(t.crown) / 2.0 && p.y < t.pos.y + f64::from(t.height)
                });
                let wall = by_wall.map(|w| format!("a wall at {:.1}, up to {:.1?}", w.a, w.top));
                let what = wall.or(by_tree.map(|t| format!("{t:.1?}")))?;
                Some(format!(
                    "{:.0} is hidden from {:.0} at {p:.1} by {what}",
                    view.to, view.eye
                ))
            })
        };
        faults.extend(views.iter().filter_map(hides));
        let mut parts = [0; 3].map(|_| Geometry::new(corner(id)));
        let [walls, posts, links] = &mut parts;
        let cover = side.build(walls, posts, links).vertex_count();
        let [a, b, c] = parts.map(|g| g.vertex_count());
        Some(Of {
            id,
            vertices: [a, b, c, cover],
            trees: trees.len(),
            took,
            long,
            faults,
        })
    });
    let of = |t: &Of| t.vertices.iter().sum::<u32>();
    tiles.sort_by_key(|t| std::cmp::Reverse(of(t)));
    println!("tile: vertices of walls, posts, links, cover; trees; plan; m of wall, fence, bank");
    for t in tiles.iter().take(8) {
        let long = t.long.map(f64::round);
        println!(
            "{:?}: {:?}; {}; {:.1?}; {long:?}",
            t.id, t.vertices, t.trees, t.took
        );
    }
    let n = tiles.len();
    let slowest = tiles.iter().map(|t| t.took).max().unwrap();
    let all: Duration = tiles.iter().map(|t| t.took).sum();
    let long = [0, 1, 2].map(|n| tiles.iter().map(|t| t.long[n]).sum::<f64>() / 1000.0);
    let trees = tiles.iter().map(|t| t.trees);
    println!(
        "{n} tiles, {:.1} km of wall, {:.1} of fence and {:.1} of banks, {} trees, at most {} in one, {} vertices in the mean",
        long[0],
        long[1],
        long[2],
        trees.clone().sum::<usize>(),
        trees.max().unwrap(),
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
