//! Trees where the city lists none. Only San José publishes its street
//! trees; in the towns round it stand those OpenStreetMap maps.

mod site;
mod sorts;
#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, HashMap};

use glam::DVec2;
use pitstop_core::geo::to_local;
use pitstop_map::tile::TreeKind::{Broadleaf, Conifer, Palm};
use pitstop_map::tile::{tile_of, HeightGrid, Tile, Tree, TILE_SIZE};
use serde::Deserialize;

use crate::fetch::Fetcher;
use crate::kinds::tree_kind;
use crate::roads::Roadway;
use crate::sources::Tags;
use crate::Args;
use site::{cell, every, flat, Site, REACH};
use sorts::{any, key, roll, OAK};

/// Trees by the `(tx, tz)` of their tile.
pub type TileTrees = BTreeMap<(i32, i32), Vec<Tree>>;

const OVERPASS: &str = "https://overpass-api.de/api/interpreter";

/// What is read for the land beyond the city's list.
pub struct Wild {
    /// The trees OpenStreetMap maps, one point each, and its rows of trees.
    mapped: Vec<(Vec<DVec2>, Tags)>,
}

impl Wild {
    pub fn load(args: &Args) -> Result<Wild, String> {
        let f = Fetcher::new(args.cache.join(&args.area), args.offline);
        let b = &args.bbox;
        let query = format!(
            "[out:json][timeout:900][bbox:{b}];\
             (node[natural=tree];way[natural=tree_row];);out body geom;"
        );
        let source = "osm trees (Overpass)";
        let query = [("data", query)];
        let mapped = f.get(source, "osm/trees.json", OVERPASS, &query, parse_trees)?;
        Ok(Wild { mapped })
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
/// their tile.
pub fn plant(tiles: &[Tile], roads: &Roadway, wild: &Wild) -> TileTrees {
    let planted = all(tiles, roads, wild);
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
    trees
}

/// The trees to plant, on level ground, the first to come having the place.
fn all(tiles: &[Tile], roads: &Roadway, wild: &Wild) -> Vec<Tree> {
    let mut site = Site::new(tiles, roads);
    mapped(&mut site, wild);
    site.out
}

/// How far apart the trees of a mapped row stand, m.
const ROW: f64 = 8.0;

/// The trees OpenStreetMap maps, off the roadway as the city's own are.
fn mapped(site: &mut Site, wild: &Wild) {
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
            if there || site.listed.contains(&cell(p, REACH)) {
                continue;
            }
            site.put(p, sort, roll(p, 0));
        }
    }
}
