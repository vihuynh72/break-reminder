use pitstop_bake::{load, Args};

fn main() {
    // Nothing is written to --out yet; later steps write the pack only after
    // every source has loaded.
    let raw = match Args::parse(std::env::args().skip(1)).and_then(|args| load(&args)) {
        Ok(raw) => raw,
        Err(e) => {
            eprintln!("pitstop-bake: {e}");
            std::process::exit(1);
        }
    };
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
    println!(
        "usgs elevation grid: {} x {} at {} m",
        raw.dem.cols, raw.dem.rows, raw.dem.spacing
    );
}
