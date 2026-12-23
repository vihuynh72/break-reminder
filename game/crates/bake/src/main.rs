use std::collections::BTreeMap;

use pitstop_bake::kinds::Source;
use pitstop_bake::{cover, load_area, write_area, Args, BUMP};
use pitstop_map::pack::SKYLINE;
use pitstop_map::steps::{places, Kind};
use pitstop_map::tile::{RailKind, TreeKind};

fn main() {
    if let Err(e) = run() {
        eprintln!("pitstop-bake: {e}");
        std::process::exit(1);
    }
}

/// Loads every source first, so nothing is written to `--out` unless they all load.
fn run() -> Result<(), String> {
    let args = Args::parse(std::env::args().skip(1))?;
    let (raw, area) = load_area(&args)?;
    let osm = &raw.osm;
    println!("osm ways: {}", osm.ways.len());
    println!("osm signals: {}", osm.count_nodes("traffic_signals"));
    println!("osm stops: {}", osm.count_nodes("stop"));
    println!("osm crossings: {}", osm.count_nodes("crossing"));
    println!("osm turn restrictions: {}", osm.restrictions.len());
    println!("city street segments: {}", raw.streets.len());
    println!("city signals: {}", raw.signals.len());
    println!("city light poles: {}", raw.lights.len());
    println!("city trees: {}", raw.trees.len());
    println!("county buildings: {}", raw.buildings.len());
    println!("osm ground cover and outlines: {}", raw.cover.len());
    println!("city land-use areas: {}", raw.land_use.len());
    println!("city neighborhoods: {}", raw.neighborhoods.len());
    println!(
        "usgs elevation grid: {} x {} at {} m",
        raw.dem.cols, raw.dem.rows, raw.dem.spacing
    );

    let baked = write_area(&raw, &args, &area)?;
    let (graph, tiles, bridges) = (&baked.graph, &baked.tiles, baked.bridges);
    let count =
        |items: fn(&pitstop_map::tile::Tile) -> usize| tiles.iter().map(items).sum::<usize>();
    let (low, high) = tiles
        .iter()
        .flat_map(|t| &t.terrain.heights)
        .fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), &h| {
            (lo.min(h), hi.max(h))
        });
    println!(
        "pack roads: {} nodes, {} segments, {} lanes, {} connections, {} signals",
        graph.nodes.len(),
        graph.segments.len(),
        graph.lanes.len(),
        graph.connections.len(),
        graph.signals.len()
    );
    let grade = graph
        .segments
        .iter()
        .flat_map(|s| s.centerline.windows(2))
        .filter_map(|w| {
            let run = (w[1] - w[0]).with_y(0.0).length();
            (run > 2.0).then(|| (w[1].y - w[0].y).abs() / run)
        })
        .fold(0.0, f64::max);
    println!("pack steepest road grade: {:.1}%", 100.0 * grade);
    println!(
        "pack bridges: {} road crossings, least headroom {}, {} raised (most {:.1} m)",
        bridges.crossings,
        bridges
            .headroom
            .map_or("none".into(), |c| format!("{c:.1} m")),
        bridges.raised,
        bridges.max_raise
    );
    println!("pack tiles: {}", tiles.len());
    println!("pack buildings: {}", count(|t| t.buildings.len()));
    println!(
        "pack skyline: {} buildings of {SKYLINE} m or higher",
        count(|t| t.buildings.iter().filter(|b| b.height >= SKYLINE).count())
    );
    println!("pack trees: {}", count(|t| t.trees.len()));
    println!("pack light poles: {}", count(|t| t.lights.len()));
    println!(
        "pack trees and light poles moved behind the curb: {}, left in lanes or intersections: {}",
        baked.moved, baked.in_road
    );
    for breach in &baked.breaches {
        println!("pack road heights: {breach}");
    }
    // What a wheel feels, then where the eye sees something else than it feels.
    for felt in [true, false] {
        let steps = baked
            .steps
            .iter()
            .filter(|f| (f.kind == Kind::Felt) == felt);
        let steps = places(&steps.copied().collect::<Vec<_>>());
        let what = if felt { "felt" } else { "only seen" };
        println!("pack pavement steps {what}: {} places", steps.len());
        for f in steps.iter().filter(|f| f.by.abs() > BUMP) {
            let on = if f.turn { "a turn off way" } else { "way" };
            println!("  {:+.2} m at {:.0}, {on} {}", f.by, f.at, f.way);
        }
    }

    let (areas, rails) = cover::cover(&raw.cover);
    let mut by_kind = BTreeMap::new();
    for a in &areas {
        *by_kind.entry(a.kind).or_insert(0) += 1;
    }
    println!("pack ground cover (whole areas): {by_kind:?}");
    for kind in [RailKind::LightRail, RailKind::Railway] {
        let km: f64 = rails
            .iter()
            .filter(|r| r.kind == kind)
            .flat_map(|r| r.path.windows(2).map(|w| w[0].distance(w[1])))
            .sum::<f64>()
            / 1000.0;
        println!("pack rails {kind:?}: {km:.1} km");
    }
    let total: usize = baked.kinds.values().sum();
    let share = |n: usize| 100.0 * n as f64 / total.max(1) as f64;
    for source in [Source::Osm, Source::LandUse, Source::Nothing] {
        let n: usize = baked
            .kinds
            .iter()
            .filter(|(k, _)| k.1 == source)
            .map(|e| e.1)
            .sum();
        println!(
            "pack building kinds from {source:?}: {n} ({:.1}%)",
            share(n)
        );
    }
    let mut kinds = BTreeMap::new();
    for ((kind, source), n) in &baked.kinds {
        kinds
            .entry(*kind)
            .or_insert_with(Vec::new)
            .push((*source, *n));
    }
    for (kind, sources) in kinds {
        let n: usize = sources.iter().map(|s| s.1).sum();
        println!("  {kind:?}: {n} ({:.1}%) {sources:?}", share(n));
    }
    for kind in [TreeKind::Palm, TreeKind::Conifer] {
        let n = tiles
            .iter()
            .flat_map(|t| &t.trees)
            .filter(|t| t.kind == kind)
            .count();
        println!("pack trees {kind:?}: {n}");
    }
    println!("pack terrain: {low:.1} m to {high:.1} m");
    println!("pack written to {}", args.out.display());
    Ok(())
}
