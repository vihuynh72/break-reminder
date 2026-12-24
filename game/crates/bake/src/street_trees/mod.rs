//! Trees where the city lists none. Only San José publishes its street
//! trees; in the towns round it stand those OpenStreetMap maps and those the
//! USGS's lidar shows, as tall and as wide as they are (`lidar_trees.py` reads
//! them). Ground it has not read is planted by rule: along the streets as San
//! José plants its own, in parks and gardens as thick as the national land
//! cover (USGS) has them, round playing fields and in car parks. Each of those
//! rolls its dice by where it stands, so the same place always gets the same.

mod cover;
mod palms;
mod rule;
mod site;
mod sorts;
mod survey;
#[cfg(test)]
mod tests;
mod ways;

use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;

use glam::DVec2;
use pitstop_core::geo::to_local;
use pitstop_map::graph::{NodeId, RoadGraph, SegId};
use pitstop_map::street::{self, Walk};
use pitstop_map::tile::TreeKind::{Broadleaf, Conifer, Palm};
use pitstop_map::tile::{tile_of, HeightGrid, Tile, Tree, TILE_SIZE};
use serde::Deserialize;

use crate::fetch::Fetcher;
use crate::kinds::tree_kind;
use crate::roads::Roadway;
use crate::sources::Tags;
use crate::Args;
use cover::Cover;
use palms::PALMS;
use site::{cell, every, flat, Filed, Site, ASIDE, REACH};
use sorts::{any, key, roll, OAK};
use survey::Survey;
pub use ways::Ways;

/// Trees by the `(tx, tz)` of their tile.
pub type TileTrees = BTreeMap<(i32, i32), Vec<Tree>>;

const OVERPASS: &str = "https://overpass-api.de/api/interpreter";

/// What is read for the land beyond the city's list.
pub struct Wild {
    /// The trees OpenStreetMap maps, one point each, and its rows of trees.
    mapped: Vec<(Vec<DVec2>, Tags)>,
    survey: Survey,
    cover: Cover,
    /// Where the squares of `REACH` m are written that the survey has yet to read.
    missing: PathBuf,
}

impl Wild {
    pub fn load(args: &Args) -> Result<Wild, String> {
        let dir = args.cache.join(&args.area);
        let f = Fetcher::new(dir.clone(), args.offline);
        let b = &args.bbox;
        let query = format!(
            "[out:json][timeout:900][bbox:{b}];\
             (node[natural=tree];way[natural=tree_row];);out body geom;"
        );
        let source = "osm trees (Overpass)";
        let query = [("data", query)];
        let mapped = f.get(source, "osm/trees.json", OVERPASS, &query, parse_trees)?;
        let cover = cover::read(&f, b)?;
        let read = dir.join("usgs/trees.json");
        let survey = match fs::read(&read) {
            Ok(bytes) => serde_json::from_slice(&bytes)
                .map_err(|e| format!("usgs lidar trees: {}: {e}", read.display()))?,
            Err(e) if e.kind() == ErrorKind::NotFound => Survey::default(),
            Err(e) => return Err(format!("usgs lidar trees: {}: {e}", read.display())),
        };
        let missing = dir.join("usgs/tree_squares.txt");
        Ok(Wild {
            mapped,
            survey,
            cover,
            missing,
        })
    }
}

#[derive(Deserialize)]
struct TreesJson {
    elements: Vec<TreeElement>,
    remark: Option<String>,
}

#[derive(Deserialize)]
struct TreeElement {
    /// A tree's own place, or a row's points.
    #[serde(flatten)]
    at: Option<LatLon>,
    #[serde(default)]
    geometry: Vec<LatLon>,
    #[serde(default)]
    tags: Tags,
}

#[derive(Deserialize)]
struct LatLon {
    lat: f64,
    lon: f64,
}

fn parse_trees(bytes: &[u8]) -> Result<Vec<(Vec<DVec2>, Tags)>, String> {
    let json: TreesJson =
        serde_json::from_slice(bytes).map_err(|e| format!("malformed response: {e}"))?;
    if let Some(remark) = json.remark {
        return Err(format!("incomplete response: {remark}"));
    }
    let line = |e: TreeElement| {
        let points = e.at.into_iter().chain(e.geometry);
        let points = points.map(|p| to_local(p.lat, p.lon)).collect();
        (points, e.tags)
    };
    Ok(json.elements.into_iter().map(line).collect())
}

/// The trees of the towns the city's list does not reach, by the `(tx, tz)` of
/// their tile. Writes down the squares there the survey has yet to read.
pub fn plant(
    tiles: &[Tile],
    graph: &RoadGraph,
    roads: &Roadway,
    wild: &Wild,
) -> Result<TileTrees, String> {
    let (planted, missing) = all(tiles, &graph.clone().file(), roads, wild);
    if !missing.is_empty() {
        let lines: Vec<String> = missing.iter().map(|(x, z)| format!("{x} {z}")).collect();
        let to = wild.missing.display();
        fs::write(&wild.missing, lines.join("\n")).map_err(|e| format!("writing {to}: {e}"))?;
        println!(
            "{} squares beside roads are planted by rule until lidar_trees.py has read them",
            missing.len()
        );
    }
    let terrain: HashMap<(i32, i32), &HeightGrid> =
        (tiles.iter().map(|t| ((t.tx, t.tz), &t.terrain))).collect();
    let mut trees = TileTrees::new();
    for mut tree in planted {
        let (tx, tz) = tile_of(tree.pos.x, tree.pos.z);
        if let Some(terrain) = terrain.get(&(tx, tz)) {
            let corner = DVec2::new(f64::from(tx), f64::from(tz)) * TILE_SIZE;
            let at = flat(tree.pos) - corner;
            tree.pos.y = terrain.sample(at.x, at.y);
            trees.entry((tx, tz)).or_default().push(tree);
        }
    }
    Ok(trees)
}

/// The trees to plant, on level ground, the first to come having the place;
/// and the squares beside the roads neither the city nor the survey tells of.
fn all(
    tiles: &[Tile],
    graph: &RoadGraph,
    roads: &Roadway,
    wild: &Wild,
) -> (Vec<Tree>, Vec<(i32, i32)>) {
    let along = (0..graph.segments.len() as SegId).flat_map(|id| {
        street::walks(graph, &[id], &[])
            .into_iter()
            .map(move |w| (id, w))
    });
    let corners = (0..graph.nodes.len() as NodeId).flat_map(|id| {
        street::walks(graph, &[], &[id])
            .into_iter()
            .map(|w| (CORNER, w))
    });
    let walks: Vec<(SegId, Walk)> = along.chain(corners).collect();
    let mut site = Site::new(tiles, graph, &walks, roads, &wild.cover);
    let mut told = Vec::new();
    let mut before = 0;
    let mut tell = |site: &Site, what: &str| {
        told.push(format!("{} {what}", site.out.len() - before));
        before = site.out.len();
    };
    for [x, z, height, crown] in PALMS {
        // They stand as close as their crowns let them.
        if let Some(p) = site.settle(DVec2::new(x, z), crown / 2.0) {
            site.stand(p, height, crown, Palm);
        }
    }
    tell(&site, "known palms");
    mapped(&mut site, wild);
    tell(&site, "mapped");
    survey::stand(&mut site, &wild.survey);
    tell(&site, "surveyed");
    let mut missing: Vec<_> = site.seen.difference(&site.listed).copied().collect();
    missing.sort_unstable();
    rule::streets(&mut site, graph, &walks);
    tell(&site, "by streets");
    tiles.iter().for_each(|t| rule::car_parks(&mut site, t));
    tell(&site, "in car parks");
    tiles.iter().for_each(|t| rule::parks(&mut site, t));
    tell(&site, "in parks and round fields");
    tiles.iter().for_each(|t| rule::gardens(&mut site, t));
    tell(&site, "in gardens");
    println!("trees where the city lists none: {}", told.join(", "));
    (site.out, missing)
}

/// Marks the walk round a corner, which is no one street's.
const CORNER: SegId = SegId::MAX;

/// How far apart the trees of a mapped row stand, m.
const ROW: f64 = 8.0;

/// The trees OpenStreetMap maps, off the roadway as the city's own are, as
/// tall and wide as the survey shows them.
fn mapped(site: &mut Site, wild: &Wild) {
    let mut shown = Filed(HashMap::new());
    for &(x, z, height, crown, _) in &wild.survey.trees {
        let p = DVec2::new(x, z);
        shown.add(&[p], ASIDE, (p, height, crown));
    }
    for (line, tags) in &wild.mapped {
        let tag = |k: &str| tags.get(k).map_or("", String::as_str);
        let named = match tag("species") {
            "" => tree_kind(tag("genus")),
            species => tree_kind(species),
        };
        let kind = match tag("leaf_type") {
            "needleleaved" if named == Broadleaf => Conifer,
            "palm" if named == Broadleaf => Palm,
            _ => named,
        };
        let points = if line.len() == 1 {
            line.clone()
        } else {
            every(line, ROW)
        };
        // A row is of one sort.
        let mut sorts = (0..99).map(|n| any(key(line[0], n)));
        let sort = sorts.find(|s| s.kind == kind).unwrap_or(OAK);
        for p in site.roads.move_off(&points).0 {
            let there = site.stems.near(p).any(|q| p.distance(q) < 2.0);
            let driven = site.ways.across(p).next().is_some();
            if there || driven || site.listed.contains(&cell(p, REACH)) {
                continue;
            }
            let near = shown.near(p).filter(|t| t.0.distance(p) < ASIDE);
            match near.min_by(|a, b| a.0.distance(p).total_cmp(&b.0.distance(p))) {
                Some((_, height, crown)) => site.stand(p, height, crown, kind),
                None => site.put(p, sort, roll(p, 0)),
            }
        }
    }
}
