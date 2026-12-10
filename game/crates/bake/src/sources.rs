//! What to request from each map source and how to read the answer.
//! Positions come out in local meters, lengths in meters, speeds in m/s.

use std::collections::{BTreeMap, HashMap};

use glam::DVec2;
use pitstop_core::geo::to_local;
use serde::de::DeserializeOwned;
use serde::Deserialize;

use crate::fetch::Fetcher;
use crate::Bbox;

const OVERPASS: &str = "https://overpass-api.de/api/interpreter";
const CITY: &str =
    "https://geo.sanjoseca.gov/server/rest/services/OPN/OPN_OpenDataService/MapServer";
const COUNTY: &str =
    "https://maps.santaclaracounty.gov/server/rest/services/basic/SCCBuildings2020/MapServer";

const FOOT: f64 = 0.3048;
const MPH: f64 = 0.44704;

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

// --- City of San José and Santa Clara County (ArcGIS map services) ----------

pub struct Street {
    pub id: i64,
    pub name: String,
    pub speed_limit: Option<f64>,
    /// Curb to curb.
    pub width: Option<f64>,
    pub paths: Vec<Vec<DVec2>>,
}

pub struct CitySignal {
    pub id: i64,
    pub pos: DVec2,
}

pub struct Pole {
    pub id: i64,
    pub pos: DVec2,
}

pub struct Tree {
    pub id: i64,
    pub pos: DVec2,
    pub species: String,
    pub height: Option<f64>,
    /// Crown diameter.
    pub spread: Option<f64>,
}

pub struct Building {
    pub id: i64,
    pub rings: Vec<Vec<DVec2>>,
    /// Ground elevation at the base.
    pub base: Option<f64>,
    /// From the base to the top.
    pub height: Option<f64>,
}

#[derive(Deserialize)]
#[serde(rename_all = "UPPERCASE")]
struct StreetAttrs {
    objectid: i64,
    fullname: Option<String>,
    speedlimit: Option<f64>,
    focwidth: Option<f64>,
}

#[derive(Deserialize)]
#[serde(rename_all = "UPPERCASE")]
struct SignalAttrs {
    objectid: i64,
    status: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "UPPERCASE")]
struct PoleAttrs {
    objectid: i64,
    polestatus: Option<String>,
    isduplicate: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "UPPERCASE")]
struct TreeAttrs {
    objectid: i64,
    namescientific: Option<String>,
    height: Option<f64>,
    diameter: Option<f64>,
    vacantsite: Option<String>,
}

#[derive(Deserialize)]
struct BuildingAttrs {
    #[serde(rename = "OBJECTID")]
    id: i64,
    #[serde(rename = "Base_Heigh")]
    base: Option<f64>,
    #[serde(rename = "Building_H")]
    height: Option<f64>,
}

pub fn streets(f: &Fetcher, b: &Bbox) -> Result<Vec<Street>, String> {
    let fields = "OBJECTID,FULLNAME,SPEEDLIMIT,FOCWIDTH";
    let features = layer::<StreetAttrs>(
        f,
        "city streets",
        "city/streets",
        &format!("{CITY}/60"),
        fields,
        b,
    )?;
    Ok(features
        .into_iter()
        .filter_map(|ft| {
            let a = ft.attributes;
            Some(Street {
                id: a.objectid,
                name: a.fullname.unwrap_or_default(),
                speed_limit: a.speedlimit.map(|v| v * MPH),
                width: a.focwidth.map(|v| v * FOOT),
                paths: local_lines(ft.geometry?.paths),
            })
        })
        .collect())
}

/// Signals in service; planned, cancelled and deactivated ones are left out.
pub fn signals(f: &Fetcher, b: &Bbox) -> Result<Vec<CitySignal>, String> {
    let features = layer::<SignalAttrs>(
        f,
        "city signals",
        "city/signals",
        &format!("{CITY}/506"),
        "OBJECTID,STATUS",
        b,
    )?;
    Ok(features
        .into_iter()
        .filter(|ft| {
            ft.attributes
                .status
                .as_deref()
                .is_some_and(|s| s.starts_with("Existing"))
        })
        .filter_map(|ft| {
            Some(CitySignal {
                id: ft.attributes.objectid,
                pos: local_point(&ft.geometry?)?,
            })
        })
        .collect())
}

/// Street light poles, without removed ones and duplicates.
pub fn lights(f: &Fetcher, b: &Bbox) -> Result<Vec<Pole>, String> {
    let fields = "OBJECTID,POLESTATUS,ISDUPLICATE";
    let features = layer::<PoleAttrs>(
        f,
        "city light poles",
        "city/lights",
        &format!("{CITY}/427"),
        fields,
        b,
    )?;
    let is = |v: &Option<String>, s: &str| v.as_deref().is_some_and(|v| v.eq_ignore_ascii_case(s));
    Ok(features
        .into_iter()
        .filter(|ft| {
            !is(&ft.attributes.polestatus, "removed") && !is(&ft.attributes.isduplicate, "yes")
        })
        .filter_map(|ft| {
            Some(Pole {
                id: ft.attributes.objectid,
                pos: local_point(&ft.geometry?)?,
            })
        })
        .collect())
}

/// Street trees, without the inventory's vacant planting sites.
pub fn trees(f: &Fetcher, b: &Bbox) -> Result<Vec<Tree>, String> {
    let fields = "OBJECTID,NAMESCIENTIFIC,HEIGHT,DIAMETER,VACANTSITE";
    let features = layer::<TreeAttrs>(
        f,
        "city trees",
        "city/trees",
        &format!("{CITY}/510"),
        fields,
        b,
    )?;
    Ok(features
        .into_iter()
        .filter(|ft| ft.attributes.vacantsite.as_deref() != Some("Yes"))
        .filter_map(|ft| {
            let a = ft.attributes;
            Some(Tree {
                id: a.objectid,
                pos: local_point(&ft.geometry?)?,
                species: a.namescientific.unwrap_or_default(),
                height: a.height.map(|v| v * FOOT),
                spread: a.diameter.map(|v| v * FOOT),
            })
        })
        .collect())
}

pub fn buildings(f: &Fetcher, b: &Bbox) -> Result<Vec<Building>, String> {
    let fields = "OBJECTID,Base_Heigh,Building_H";
    let features = layer::<BuildingAttrs>(
        f,
        "county buildings",
        "county/buildings",
        &format!("{COUNTY}/0"),
        fields,
        b,
    )?;
    Ok(features
        .into_iter()
        .filter_map(|ft| {
            let a = ft.attributes;
            Some(Building {
                id: a.id,
                rings: local_lines(ft.geometry?.rings),
                base: a.base.map(|v| v * FOOT),
                height: a.height.map(|v| v * FOOT),
            })
        })
        .collect())
}

const PAGE_SIZE: usize = 2000;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Page<A> {
    features: Option<Vec<Feature<A>>>,
    #[serde(default)]
    exceeded_transfer_limit: bool,
    error: Option<serde_json::Value>,
}

#[derive(Deserialize)]
struct Feature<A> {
    attributes: A,
    geometry: Option<Geometry>,
}

/// Longitude and latitude, as requested with `outSR=4326`.
#[derive(Deserialize)]
struct Geometry {
    x: Option<f64>,
    y: Option<f64>,
    #[serde(default)]
    paths: Vec<Vec<[f64; 2]>>,
    #[serde(default)]
    rings: Vec<Vec<[f64; 2]>>,
}

fn local_point(g: &Geometry) -> Option<DVec2> {
    Some(to_local(g.y?, g.x?))
}

fn local_lines(lines: Vec<Vec<[f64; 2]>>) -> Vec<Vec<DVec2>> {
    lines
        .into_iter()
        .map(|l| l.into_iter().map(|[lon, lat]| to_local(lat, lon)).collect())
        .collect()
}

fn parse_page<A: DeserializeOwned>(bytes: &[u8]) -> Result<(Vec<Feature<A>>, bool), String> {
    let page: Page<A> =
        serde_json::from_slice(bytes).map_err(|e| format!("malformed response: {e}"))?;
    match (page.error, page.features) {
        (Some(error), _) => Err(format!("server error: {error}")),
        (None, Some(features)) if page.exceeded_transfer_limit && features.is_empty() => {
            Err("the server says more features follow but sent none".into())
        }
        (None, Some(features)) => Ok((features, page.exceeded_transfer_limit)),
        (None, None) => Err("response has no features".into()),
    }
}

/// Every feature of an ArcGIS layer that touches `b`, one page at a time.
fn layer<A: DeserializeOwned>(
    f: &Fetcher,
    source: &str,
    key: &str,
    url: &str,
    fields: &str,
    b: &Bbox,
) -> Result<Vec<Feature<A>>, String> {
    let mut all = Vec::new();
    let mut page = 0;
    loop {
        let query = [
            ("where", "1=1".to_string()),
            ("geometry", format!("{},{},{},{}", b.w, b.s, b.e, b.n)),
            ("geometryType", "esriGeometryEnvelope".into()),
            ("inSR", "4326".into()),
            ("spatialRel", "esriSpatialRelIntersects".into()),
            ("outFields", fields.into()),
            ("outSR", "4326".into()),
            ("orderByFields", "OBJECTID".into()),
            ("resultOffset", all.len().to_string()),
            ("resultRecordCount", PAGE_SIZE.to_string()),
            ("f", "json".into()),
        ];
        let page_key = format!("{key}_{page:03}.json");
        let (features, more) = f.get(
            source,
            &page_key,
            &format!("{url}/query"),
            &query,
            parse_page::<A>,
        )?;
        all.extend(features);
        if !more {
            return Ok(all);
        }
        page += 1;
    }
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

    #[test]
    fn reads_city_streets_across_pages() {
        let streets = streets(&fixtures(), &BBOX).unwrap();
        assert_eq!(
            streets.iter().map(|s| s.id).collect::<Vec<_>>(),
            [101, 102, 103]
        );
        assert!((streets[0].speed_limit.unwrap() - 11.176).abs() < 1e-9);
        assert!((streets[0].width.unwrap() - 12.192).abs() < 1e-9);
        assert_eq!((streets[1].speed_limit, streets[1].width), (None, None));
        assert_eq!(streets[2].paths.len(), 2);
        assert!(streets[0].paths[0][1].length() < 1e-6);
    }

    #[test]
    fn reads_city_signals_lights_and_trees() {
        let f = fixtures();
        assert_eq!(
            signals(&f, &BBOX)
                .unwrap()
                .iter()
                .map(|s| s.id)
                .collect::<Vec<_>>(),
            [201, 202]
        );
        assert_eq!(
            lights(&f, &BBOX)
                .unwrap()
                .iter()
                .map(|p| p.id)
                .collect::<Vec<_>>(),
            [301, 304]
        );
        let trees = trees(&f, &BBOX).unwrap();
        assert_eq!(trees.len(), 1);
        assert_eq!(trees[0].species, "Platanus acerifolia");
        assert!((trees[0].height.unwrap() - 12.192).abs() < 1e-9);
    }

    #[test]
    fn reads_county_buildings() {
        let buildings = buildings(&fixtures(), &BBOX).unwrap();
        assert_eq!(buildings.len(), 2);
        assert!((buildings[0].height.unwrap() - 15.24).abs() < 1e-9);
        assert_eq!(buildings[0].rings[0].len(), 5);
        assert_eq!((buildings[1].base, buildings[1].height), (None, None));
    }

    #[test]
    fn arcgis_error_is_an_error() {
        let error = br#"{"error": {"code": 400, "message": "Invalid query"}}"#;
        assert!(parse_page::<SignalAttrs>(error)
            .err()
            .unwrap()
            .contains("Invalid query"));
    }
}
