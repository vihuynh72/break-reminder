//! Turns open map data into a Pit Stop map pack.

pub mod area;
pub mod cache;
pub mod cover;
pub mod fetch;
pub mod kinds;
#[cfg(test)]
mod picture;
pub mod roads;
pub mod sources;
pub mod street_trees;
pub mod terrain;
pub mod tiles;

use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::thread;

use area::TileSet;
use fetch::Fetcher;
use glam::DVec2;
use pitstop_map::graph::RoadGraph;
use pitstop_map::ground::MapGround;
use pitstop_map::pack::{
    write_graph, write_manifest, write_neighborhoods, write_skyline, write_tile, write_trees,
    Manifest, PACK_VERSION,
};
use pitstop_map::steps::{faults, Fault, Kind};
use pitstop_map::tile::{Neighborhood, Tile};
use sources::{Building, CitySignal, Dem, LandUse, Osm, OsmShape, Pole, Street, Tree, Wanted};
use street_trees::{Ways, Wild};

pub const USAGE: &str = "usage: pitstop-bake --area downtown|ring --out <dir> \
                         [--bbox s,w,n,e] [--cache <dir>] [--offline]";

/// Latitude and longitude bounds in degrees.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bbox {
    pub s: f64,
    pub w: f64,
    pub n: f64,
    pub e: f64,
}

pub const DOWNTOWN: Bbox = Bbox {
    s: 37.305,
    w: -121.945,
    n: 37.375,
    e: -121.845,
};

/// Around the freeways of the South Bay, whose land [`area::ring`] picks.
pub const RING: Bbox = Bbox {
    s: 37.206,
    w: -122.1044,
    n: 37.4732,
    e: -121.7393,
};

/// San José between the freeways of the ring and the hills to the east.
pub const EAST: Bbox = Bbox {
    s: 37.2945,
    w: -121.845,
    n: 37.375,
    e: -121.767,
};

impl std::str::FromStr for Bbox {
    type Err = String;
    fn from_str(text: &str) -> Result<Bbox, String> {
        let v: Vec<f64> = text
            .split(',')
            .map(|p| p.trim().parse())
            .collect::<Result<_, _>>()
            .map_err(|_| format!("bad --bbox {text}"))?;
        match v[..] {
            [s, w, n, e] if s < n && w < e => Ok(Bbox { s, w, n, e }),
            _ => Err(format!(
                "--bbox needs south,west,north,east with south < north and west < east, got {text}"
            )),
        }
    }
}

/// The same `s,w,n,e` text `--bbox` takes; it also names the cache folder.
impl fmt::Display for Bbox {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{},{},{},{}", self.s, self.w, self.n, self.e)
    }
}

pub struct Args {
    pub area: String,
    pub out: PathBuf,
    pub bbox: Bbox,
    pub cache: PathBuf,
    pub offline: bool,
}

impl Args {
    pub fn parse(mut args: impl Iterator<Item = String>) -> Result<Args, String> {
        let (mut area, mut out, mut bbox, mut cache, mut offline) =
            (None, None, None, PathBuf::from("data/cache"), false);
        while let Some(flag) = args.next() {
            let mut value = || {
                args.next()
                    .ok_or_else(|| format!("{flag} needs a value\n{USAGE}"))
            };
            match flag.as_str() {
                "--area" => area = Some(value()?),
                "--out" => out = Some(PathBuf::from(value()?)),
                "--bbox" => bbox = Some(value()?.parse()?),
                "--cache" => cache = PathBuf::from(value()?),
                "--offline" => offline = true,
                _ => return Err(format!("unknown argument {flag}\n{USAGE}")),
            }
        }
        let area = area.ok_or_else(|| format!("--area is required\n{USAGE}"))?;
        let whole = match area.as_str() {
            "downtown" => DOWNTOWN,
            "ring" => RING,
            _ => return Err(format!("unknown area {area}; there are downtown and ring")),
        };
        let out = out.ok_or_else(|| format!("--out is required\n{USAGE}"))?;
        Ok(Args {
            area,
            out,
            bbox: bbox.unwrap_or(whole),
            cache,
            offline,
        })
    }
}

/// Every source, parsed, with positions in local meters.
pub struct Raw {
    pub osm: Osm,
    pub streets: Vec<Street>,
    pub signals: Vec<CitySignal>,
    pub lights: Vec<Pole>,
    pub trees: Vec<Tree>,
    pub buildings: Vec<Building>,
    pub dem: Dem,
    /// Ground cover, rails and tagged building outlines.
    pub cover: Vec<OsmShape>,
    pub land_use: Vec<LandUse>,
    pub neighborhoods: Vec<Neighborhood>,
}

/// Loads every source of one box from the cache, downloading what is missing
/// unless `--offline`.
pub fn load(args: &Args) -> Result<Raw, String> {
    let f = Fetcher::new(args.cache.join(args.bbox.to_string()), args.offline);
    fetch_all(&f, &args.bbox, &|_| true)
}

/// Every source of the box `b`, those that come in pieces only where `wanted`.
/// Each server gets one request at a time.
fn fetch_all(f: &Fetcher, b: &Bbox, wanted: Wanted) -> Result<Raw, String> {
    thread::scope(|s| -> Result<Raw, String> {
        let osm = s.spawn(|| -> Result<_, String> {
            Ok((
                sources::osm(f, b, wanted)?,
                sources::osm_shapes(f, b, wanted)?,
            ))
        });
        let city = s.spawn(|| -> Result<_, String> {
            let streets = (sources::streets(f, b)?, sources::signals(f, b)?);
            let stands = (sources::lights(f, b)?, sources::trees(f, b)?);
            Ok((
                streets,
                stands,
                sources::land_use(f, b)?,
                sources::neighborhoods(f, b)?,
            ))
        });
        let buildings = s.spawn(|| sources::buildings(f, b));
        let dem = sources::dem(f, b, wanted)?;
        let whole = "a source's thread panicked";
        let (osm, cover) = osm.join().expect(whole)?;
        let ((streets, signals), (lights, trees), land_use, neighborhoods) =
            city.join().expect(whole)?;
        Ok(Raw {
            osm,
            streets,
            signals,
            lights,
            trees,
            buildings: buildings.join().expect(whole)?,
            dem,
            cover,
            land_use,
            neighborhoods,
        })
    })
}

/// Every source of the area `args` names, and the tiles it covers: a whole
/// box, or the ring of freeways with downtown in full.
pub fn load_area(args: &Args) -> Result<(Raw, TileSet), String> {
    let (mut raw, tiles) = match args.area.as_str() {
        "ring" => load_ring(args)?,
        _ => (load(args)?, area::whole(&args.bbox)),
    };
    terrain::fill_pits(&mut raw.dem);
    let roofs = args.cache.join(&args.area).join("usgs/roofs.json");
    sources::roofs(&roofs, &mut raw.buildings)?;
    Ok((raw, tiles))
}

fn load_ring(args: &Args) -> Result<(Raw, TileSet), String> {
    let f = Fetcher::new(args.cache.join("ring"), args.offline);
    let b = area::aligned(&args.bbox, &DOWNTOWN);
    let freeways = sources::freeways(&f, &b)?;
    let boxes = &area::whole(&DOWNTOWN) | &area::whole(&EAST);
    let buildings = sources::buildings(&f, &b)?;
    let tiles = area::filled(&area::ring(&freeways, &b) | &boxes, &buildings);
    let mut rest = fetch_all(&f, &b, &|b| area::touches(&tiles, b))?;
    let f = Fetcher::new(args.cache.join(DOWNTOWN.to_string()), args.offline);
    let full = fetch_all(&f, &DOWNTOWN, &|_| true)?;
    rest.dem.lay(&full.dem);
    let mut raw = area::join(full, rest, &DOWNTOWN);
    area::thin(&mut raw, &tiles, &freeways, &DOWNTOWN);
    Ok((raw, tiles))
}

/// The most the pavement may step up or down under a wheel on a freeway or a
/// ramp, m, and the ways that may break that, with why.
pub const BUMP: f64 = 0.1;
const BUMPY: [(i64, &str); 1] = [(
    95_002_411,
    "a ramp that runs into Terminal Drive as it comes up from under a bridge",
)];

/// What a bake wrote.
pub struct Baked {
    pub graph: RoadGraph,
    pub tiles: Vec<Tile>,
    pub bridges: roads::BridgeStats,
    pub kinds: tiles::KindCounts,
    /// Trees and light poles moved out of the roadway, and how many are
    /// still in it.
    pub moved: usize,
    pub in_road: usize,
    /// Where the pavement steps along the lanes.
    pub steps: Vec<Fault>,
    /// What is wrong with the heights of freeways and ramps.
    pub breaches: Vec<String>,
}

/// Writes the pack for `raw` to `args.out`. A failure leaves `args.out` as it was.
pub fn write_pack(raw: &Raw, args: &Args) -> Result<Baked, String> {
    write_area(raw, args, &area::whole(&args.bbox))
}

/// The same for an area of `tiles`. The ring is written with the faults its
/// roads still have, told in what this gives; a box is refused for them.
pub fn write_area(raw: &Raw, args: &Args, tiles: &TileSet) -> Result<Baked, String> {
    let strict = args.area != "ring";
    if raw.dem.cols < 2 || raw.dem.rows < 2 {
        return Err("usgs elevation: the grid needs at least 2 by 2 samples".into());
    }
    let wild = (!strict).then(|| Wild::load(args)).transpose()?;
    let (graph, bridges) = roads::build(raw);
    let breaches = roads::breaches(&graph);
    if strict && !breaches.is_empty() {
        return Err(format!("road heights: {}", breaches.join("; ")));
    }
    let shared = Arc::new(graph.clone());
    let roads = MapGround::for_land(shared.clone());
    // Survey points the lanes could not fit around move behind the curb.
    let roadway = roads::Roadway::new(&graph);
    let trees = raw.trees.iter().map(|t| t.pos);
    let points: Vec<DVec2> = trees.chain(raw.lights.iter().map(|p| p.pos)).collect();
    let (placed, moved) = roadway.move_off(&points);
    let in_road = placed.iter().filter(|&&p| roadway.contains(p)).count();
    let (trees, poles) = placed.split_at(raw.trees.len());
    let driven = roads::Driven::new(&graph);
    let (mut tiles, kinds) = tiles::build(raw, tiles, &roads, &driven, trees, poles);
    // No trunk stands where cars drive: the city's are left out, and others
    // are not to be there.
    let ways = Ways::new(&graph);
    let mut left_out = 0;
    for tile in &mut tiles {
        let all = tile.trees.len();
        tile.trees.retain(|t| !ways.blocked(t.pos));
        left_out += all - tile.trees.len();
    }
    let others = match &wild {
        Some(wild) => street_trees::plant(&tiles, &graph, &roadway, wild)?,
        None => Default::default(),
    };
    let others_there = others.values().flatten();
    let blocking = others_there.filter(|t| ways.blocked(t.pos)).count();
    println!(
        "trees in a lane or in the way of a turn: {left_out} of the city's, left out, \
         and {blocking} others"
    );
    if blocking > 0 {
        return Err(format!(
            "{blocking} trees not the city's stand where cars drive"
        ));
    }
    let over = terrain::over_pavement(&graph, &tiles);
    for (at, by) in &over {
        println!("the land lies {by:.2} m over a road at {at:.0}");
    }
    if strict && !over.is_empty() {
        return Err(format!("the land lies over roads at {} points", over.len()));
    }
    let mut ground = MapGround::paved(shared);
    tiles.iter().for_each(|tile| ground.add_tile(tile));
    let steps = faults(&graph, &ground);
    let fast = |way: i64| {
        let mut ways = graph.segments.iter().filter(|s| s.way_id == way);
        ways.any(|s| roads::freeway(s.class)) && BUMPY.iter().all(|b| b.0 != way)
    };
    let bump = |f: &&Fault| f.kind == Kind::Felt && f.by.abs() > BUMP && fast(f.way);
    if let Some(Fault { at, by, way, .. }) = steps.iter().filter(|_| strict).find(bump) {
        return Err(format!(
            "the pavement of way {way} steps {by:.2} m at {at:.0}"
        ));
    }
    let manifest = Manifest {
        version: PACK_VERSION,
        area: args.area.clone(),
    };
    replace_dir(&args.out, |dir| {
        write_manifest(dir, &manifest)?;
        write_graph(dir, &graph)?;
        write_neighborhoods(dir, &raw.neighborhoods)?;
        write_skyline(dir, &tiles)?;
        tiles.iter().try_for_each(|tile| write_tile(dir, tile))?;
        let mut others = others.iter();
        others.try_for_each(|(&(tx, tz), trees)| write_trees(dir, tx, tz, trees))
    })
    .map_err(|e| format!("writing the pack to {}: {e}", args.out.display()))?;
    Ok(Baked {
        graph,
        tiles,
        bridges,
        kinds,
        moved,
        in_road,
        steps,
        breaches,
    })
}

/// Runs `build` on an empty folder beside `out`, then puts that folder in
/// place of `out`. When `build` fails, the folder is removed and `out` is
/// left as it was.
pub fn replace_dir(out: &Path, build: impl FnOnce(&Path) -> io::Result<()>) -> io::Result<()> {
    let name = out
        .file_name()
        .ok_or_else(|| io::Error::other("the output path has no folder name"))?
        .to_string_lossy();
    let (partial, old) = (
        out.with_file_name(format!(".{name}.partial")),
        out.with_file_name(format!(".{name}.old")),
    );
    let _ = fs::remove_dir_all(&partial);
    fs::create_dir_all(&partial)?;
    let result = build(&partial).and_then(|()| {
        let _ = fs::remove_dir_all(&old);
        let had_out = out.exists();
        if had_out {
            fs::rename(out, &old)?;
        }
        fs::rename(&partial, out).inspect_err(|_| {
            if had_out {
                let _ = fs::rename(&old, out);
            }
        })?;
        let _ = fs::remove_dir_all(&old);
        Ok(())
    });
    if result.is_err() {
        let _ = fs::remove_dir_all(&partial);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failed_step_leaves_out_untouched() {
        let root =
            std::env::temp_dir().join(format!("pitstop-bake-replace-{}", std::process::id()));
        let out = root.join("pack");
        let fail = |dir: &Path| -> io::Result<()> {
            fs::write(dir.join("half"), "")?;
            Err(io::Error::other("step failed"))
        };
        assert!(replace_dir(&out, fail).is_err());
        assert!(!out.exists());

        replace_dir(&out, |dir| fs::write(dir.join("old"), "")).unwrap();
        assert!(replace_dir(&out, fail).is_err());
        assert!(out.join("old").exists() && !out.join("half").exists());

        replace_dir(&out, |dir| fs::write(dir.join("new"), "")).unwrap();
        assert!(out.join("new").exists() && !out.join("old").exists());
        // Nothing is left beside the pack.
        assert_eq!(fs::read_dir(&root).unwrap().count(), 1);
        fs::remove_dir_all(root).unwrap();
    }
}
