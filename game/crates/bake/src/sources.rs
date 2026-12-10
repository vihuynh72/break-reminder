//! What to request from each map source and how to read the answer.
//! Positions come out in local meters, lengths in meters, speeds in m/s.

use std::collections::{BTreeMap, HashMap};

use glam::DVec2;
use pitstop_core::geo::to_local;
use serde::Deserialize;

use crate::fetch::Fetcher;
use crate::Bbox;

const OVERPASS: &str = "https://overpass-api.de/api/interpreter";

// --- OpenStreetMap ---------------------------------------------------------

pub type Tags = BTreeMap<String, String>;

#[derive(Default)]
pub struct Osm {
    /// Nodes of the roads, plus signals, stops and crossings off them.
    pub nodes: HashMap<i64, OsmNode>,
    pub ways: Vec<OsmWay>,
    pub restrictions: Vec<OsmRelation>,
}

pub struct OsmNode {
    pub pos: DVec2,
    pub tags: Tags,
}

#[derive(Deserialize)]
pub struct OsmWay {
    pub id: i64,
    pub nodes: Vec<i64>,
    #[serde(default)]
    pub tags: Tags,
}

#[derive(Deserialize)]
pub struct OsmRelation {
    pub id: i64,
    pub members: Vec<Member>,
    #[serde(default)]
    pub tags: Tags,
}

#[derive(Deserialize)]
pub struct Member {
    /// `node`, `way` or `relation`.
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(rename = "ref")]
    pub id: i64,
    pub role: String,
}

impl Osm {
    /// How many nodes carry `highway=<value>`.
    pub fn count_nodes(&self, value: &str) -> usize {
        self.nodes
            .values()
            .filter(|n| n.tags.get("highway").is_some_and(|v| v == value))
            .count()
    }
}

const DRIVEABLE: &str = "motorway|motorway_link|trunk|trunk_link|primary|primary_link|\
    secondary|secondary_link|tertiary|tertiary_link|unclassified|residential|living_street|service";

/// Degrees per side of one Overpass query, so each stays well inside the
/// public server's time limits.
const OSM_PIECE: f64 = 0.04;

pub fn osm(f: &Fetcher, b: &Bbox) -> Result<Osm, String> {
    let rows = ((b.n - b.s) / OSM_PIECE).ceil() as usize;
    let cols = ((b.e - b.w) / OSM_PIECE).ceil() as usize;
    let lat = |r: usize| b.s + (b.n - b.s) * r as f64 / rows as f64;
    let lon = |c: usize| b.w + (b.e - b.w) * c as f64 / cols as f64;
    let mut osm = Osm::default();
    for r in 0..rows {
        for c in 0..cols {
            let query = format!(
                "[out:json][timeout:900][bbox:{},{},{},{}];\
                 way[highway~\"^({DRIVEABLE})$\"][area!=yes]->.roads;\
                 (.roads;.roads>;node[highway~\"^(traffic_signals|stop|crossing)$\"];\
                 rel[type=restriction];);out body;",
                lat(r),
                lon(c),
                lat(r + 1),
                lon(c + 1)
            );
            let key = format!("osm/overpass_{r}_{c}.json");
            let piece = f.get(
                "osm (Overpass)",
                &key,
                OVERPASS,
                &[("data", query)],
                parse_overpass,
            )?;
            osm.nodes.extend(piece.nodes);
            osm.ways.extend(piece.ways);
            osm.restrictions.extend(piece.restrictions);
        }
    }
    // Ways and restrictions across the edge between two pieces come in both.
    osm.ways.sort_by_key(|w| w.id);
    osm.ways.dedup_by_key(|w| w.id);
    osm.restrictions.sort_by_key(|r| r.id);
    osm.restrictions.dedup_by_key(|r| r.id);
    if osm.ways.is_empty() {
        return Err("osm (Overpass): no roads in the area".into());
    }
    Ok(osm)
}

#[derive(Deserialize)]
struct OverpassJson {
    elements: Vec<Element>,
    remark: Option<String>,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
enum Element {
    Node {
        id: i64,
        lat: f64,
        lon: f64,
        #[serde(default)]
        tags: Tags,
    },
    Way(OsmWay),
    Relation(OsmRelation),
}

fn parse_overpass(bytes: &[u8]) -> Result<Osm, String> {
    let json: OverpassJson =
        serde_json::from_slice(bytes).map_err(|e| format!("malformed response: {e}"))?;
    // Overpass reports timeouts and memory limits in `remark` and sends
    // whatever it had so far.
    if let Some(remark) = json.remark {
        return Err(format!("incomplete response: {remark}"));
    }
    let mut osm = Osm {
        nodes: HashMap::new(),
        ways: Vec::new(),
        restrictions: Vec::new(),
    };
    for element in json.elements {
        match element {
            Element::Node { id, lat, lon, tags } => {
                osm.nodes.insert(
                    id,
                    OsmNode {
                        pos: to_local(lat, lon),
                        tags,
                    },
                );
            }
            Element::Way(way) => osm.ways.push(way),
            Element::Relation(relation) => osm.restrictions.push(relation),
        }
    }
    for way in &osm.ways {
        if let Some(node) = way.nodes.iter().find(|n| !osm.nodes.contains_key(n)) {
            return Err(format!(
                "incomplete response: way {} uses node {node}, which is missing",
                way.id
            ));
        }
    }
    Ok(osm)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    const BBOX: Bbox = Bbox {
        s: 37.334,
        w: -121.891,
        n: 37.336,
        e: -121.889,
    };

    fn fixtures_dir() -> PathBuf {
        PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data"))
    }

    fn fixtures() -> Fetcher {
        Fetcher::new(fixtures_dir(), true)
    }

    #[test]
    fn reads_overpass() {
        let osm = osm(&fixtures(), &BBOX).unwrap();
        assert_eq!(
            (osm.nodes.len(), osm.ways.len(), osm.restrictions.len()),
            (6, 2, 1)
        );
        assert_eq!(osm.count_nodes("traffic_signals"), 1);
        assert_eq!(osm.count_nodes("stop"), 1);
        assert_eq!(osm.count_nodes("crossing"), 2);
        assert!(
            osm.nodes[&2].pos.length() < 1e-6,
            "node 2 sits on the origin"
        );
        assert_eq!(osm.ways[0].tags["lanes"], "3");
        assert_eq!(osm.restrictions[0].members[1].role, "via");
    }

    #[test]
    fn merges_overpass_pieces() {
        let dir = std::env::temp_dir().join("pitstop-bake-merges-overpass-pieces");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("osm")).unwrap();
        for key in ["overpass_0_0.json", "overpass_0_1.json"] {
            std::fs::copy(
                fixtures_dir().join("osm/overpass_0_0.json"),
                dir.join("osm").join(key),
            )
            .unwrap();
        }
        let wide = Bbox {
            e: BBOX.w + 1.5 * OSM_PIECE,
            ..BBOX
        };
        let osm = osm(&Fetcher::new(dir, true), &wide).unwrap();
        assert_eq!(
            (osm.nodes.len(), osm.ways.len(), osm.restrictions.len()),
            (6, 2, 1)
        );
    }

    #[test]
    fn overpass_remark_or_missing_node_is_an_error() {
        let remark = br#"{"elements": [], "remark": "runtime error: Query timed out"}"#;
        assert!(parse_overpass(remark).err().unwrap().contains("timed out"));
        let orphan = br#"{"elements": [{"type": "way", "id": 7, "nodes": [1, 2]}]}"#;
        assert!(parse_overpass(orphan).err().unwrap().contains("node 1"));
    }
}
