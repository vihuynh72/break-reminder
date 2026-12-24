//! What to request from each map source and how to read the answer.
//! Positions come out in local meters, lengths in meters, speeds in m/s.

use std::collections::{BTreeMap, HashMap};
use std::path::Path;

use glam::DVec2;
use pitstop_core::geo::{to_latlon, to_local};
use pitstop_map::tile::Neighborhood;
use serde::de::DeserializeOwned;
use serde::Deserialize;

use crate::fetch::Fetcher;
use crate::Bbox;

const OVERPASS: &str = "https://overpass-api.de/api/interpreter";
const CITY: &str =
    "https://geo.sanjoseca.gov/server/rest/services/OPN/OPN_OpenDataService/MapServer";
const COUNTY: &str =
    "https://maps.santaclaracounty.gov/server/rest/services/basic/SCCBuildings2020/MapServer";
const USGS: &str =
    "https://elevation.nationalmap.gov/arcgis/rest/services/3DEPElevation/ImageServer/exportImage";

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
    secondary|secondary_link|tertiary|tertiary_link|unclassified|residential|living_street";

/// Degrees per side of one Overpass query, so each stays well inside the
/// public server's time limits.
const OSM_PIECE: f64 = 0.04;

/// Which parts of a box to ask for: all of it, or the pieces that touch some land.
pub type Wanted<'a> = &'a (dyn Fn(&Bbox) -> bool + Sync);

/// The Overpass pieces covering what is `wanted` of `b`: row, column and box.
fn osm_pieces(b: &Bbox, wanted: Wanted) -> Vec<(usize, usize, Bbox)> {
    let rows = ((b.n - b.s) / OSM_PIECE).ceil() as usize;
    let cols = ((b.e - b.w) / OSM_PIECE).ceil() as usize;
    let lat = |r: usize| b.s + (b.n - b.s) * r as f64 / rows as f64;
    let lon = |c: usize| b.w + (b.e - b.w) * c as f64 / cols as f64;
    let mut pieces = Vec::new();
    for r in 0..rows {
        for c in 0..cols {
            let (s, w, n, e) = (lat(r), lon(c), lat(r + 1), lon(c + 1));
            pieces.push((r, c, Bbox { s, w, n, e }));
        }
    }
    pieces.retain(|p| wanted(&p.2));
    pieces
}

/// The middles of the freeways in `b`.
pub fn freeways(f: &Fetcher, b: &Bbox) -> Result<Vec<Vec<DVec2>>, String> {
    let query = format!("[out:json][timeout:900][bbox:{b}];way[highway=motorway];out body geom;");
    let source = "osm freeways (Overpass)";
    let query = [("data", query)];
    let shapes = f.get(source, "osm/freeways.json", OVERPASS, &query, parse_shapes)?;
    if shapes.is_empty() {
        return Err(format!("{source}: none in the area"));
    }
    Ok(shapes.into_iter().flat_map(|s| s.parts).collect())
}

pub fn osm(f: &Fetcher, b: &Bbox, wanted: Wanted) -> Result<Osm, String> {
    let mut osm = Osm::default();
    for (r, c, bbox) in osm_pieces(b, wanted) {
        let query = format!(
            "[out:json][timeout:900][bbox:{bbox}];\
             way[highway~\"^({DRIVEABLE})$\"][area!=yes]->.roads;\
             (.roads;.roads>;node[highway~\"^(traffic_signals|stop|crossing)$\"];\
             rel[type=restriction];);out body;"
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

/// An OpenStreetMap way or multipolygon, for ground cover, rails and
/// building types.
pub struct OsmShape {
    /// A way's id, or a relation's negated, so the two never collide.
    pub id: i64,
    pub tags: Tags,
    /// A way's points, or a relation's outer rings, each closed.
    pub parts: Vec<Vec<DVec2>>,
}

const COVER: &str = "\
    wr[leisure~\"^(park|garden|dog_park|playground|pitch|track|golf_course)$\"];\
    wr[landuse~\"^(grass|meadow|recreation_ground|village_green|cemetery|forest|reservoir|basin)$\"];\
    wr[natural~\"^(water|wood|scrub|shrubbery|grassland)$\"];wr[waterway=riverbank];\
    way[waterway~\"^(river|stream|canal)$\"];wr[amenity=parking];wr[place=square];\
    wr[highway=pedestrian];wr[\"area:highway\"=pedestrian];\
    way[railway~\"^(rail|light_rail|tram)$\"];wr[building][building!=yes];wr[building][name];";

pub fn osm_shapes(f: &Fetcher, b: &Bbox, wanted: Wanted) -> Result<Vec<OsmShape>, String> {
    let mut shapes = Vec::new();
    for (r, c, bbox) in osm_pieces(b, wanted) {
        let query = format!("[out:json][timeout:900][bbox:{bbox}];({COVER});out body geom;");
        let key = format!("osm/cover_{r}_{c}.json");
        let source = "osm ground cover (Overpass)";
        shapes.extend(f.get(source, &key, OVERPASS, &[("data", query)], parse_shapes)?);
    }
    // Shapes across the edge between two pieces come in both.
    shapes.sort_by_key(|s| s.id);
    shapes.dedup_by_key(|s| s.id);
    Ok(shapes)
}

#[derive(Deserialize)]
struct ShapesJson {
    elements: Vec<ShapeElement>,
    remark: Option<String>,
}

#[derive(Deserialize)]
struct ShapeElement {
    #[serde(rename = "type")]
    kind: String,
    id: i64,
    #[serde(default)]
    tags: Tags,
    #[serde(default)]
    geometry: Vec<Option<LatLon>>,
    #[serde(default)]
    members: Vec<ShapeMember>,
}

#[derive(Deserialize)]
struct ShapeMember {
    #[serde(rename = "type")]
    kind: String,
    role: String,
    #[serde(default)]
    geometry: Vec<Option<LatLon>>,
}

#[derive(Deserialize)]
struct LatLon {
    lat: f64,
    lon: f64,
}

fn parse_shapes(bytes: &[u8]) -> Result<Vec<OsmShape>, String> {
    let json: ShapesJson =
        serde_json::from_slice(bytes).map_err(|e| format!("malformed response: {e}"))?;
    if let Some(remark) = json.remark {
        return Err(format!("incomplete response: {remark}"));
    }
    let line = |id: i64, points: Vec<Option<LatLon>>| {
        points
            .into_iter()
            .map(|p| p.map(|p| to_local(p.lat, p.lon)))
            .collect::<Option<Vec<DVec2>>>()
            .ok_or_else(|| format!("incomplete response: {id} has a point with no position"))
    };
    let mut shapes = Vec::new();
    for e in json.elements {
        let parts = match e.kind.as_str() {
            "way" => vec![line(e.id, e.geometry)?],
            "relation" => rings(
                e.members
                    .into_iter()
                    .filter(|m| m.kind == "way" && m.role != "inner")
                    .map(|m| line(e.id, m.geometry))
                    .collect::<Result<_, _>>()?,
            ),
            _ => continue,
        };
        let id = if e.kind == "way" { e.id } else { -e.id };
        shapes.push(OsmShape {
            id,
            tags: e.tags,
            parts,
        });
    }
    Ok(shapes)
}

/// Joins lines end to end into closed rings, dropping what never closes.
fn rings(mut lines: Vec<Vec<DVec2>>) -> Vec<Vec<DVec2>> {
    let mut rings = Vec::new();
    while let Some(mut ring) = lines.pop() {
        while let (Some(&start), Some(&end)) = (ring.first(), ring.last()) {
            if start == end {
                break;
            }
            let Some(k) = lines
                .iter()
                .position(|l| l.first() == Some(&end) || l.last() == Some(&end))
            else {
                break;
            };
            let mut next = lines.swap_remove(k);
            if next.first() != Some(&end) {
                next.reverse();
            }
            ring.extend(next.into_iter().skip(1));
        }
        if ring.len() > 3 && ring.first() == ring.last() {
            rings.push(ring);
        }
    }
    rings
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
    /// From the ground at its middle to the top as the lidar has it, for one
    /// whose height the county may have wrong.
    pub roof: Option<f64>,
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

/// Street trees, without the inventory's vacant planting sites and stumps.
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
        .filter(|ft| {
            let a = &ft.attributes;
            let stump = a
                .namescientific
                .as_deref()
                .is_some_and(|s| s.starts_with("Stump"));
            a.vacantsite.as_deref() != Some("Yes") && !stump
        })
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
                roof: None,
            })
        })
        .collect())
}

/// Tells `buildings` the roofs that were measured in the USGS's lidar, if the
/// file of them is there.
pub fn roofs(file: &Path, buildings: &mut [Building]) -> Result<(), String> {
    #[derive(Deserialize)]
    struct Roof {
        id: i64,
        top: f64,
    }
    let wrong = |e: &dyn std::fmt::Display| format!("usgs lidar roofs: {}: {e}", file.display());
    let bytes = match std::fs::read(file) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(wrong(&e)),
    };
    let read: Vec<Roof> = serde_json::from_slice(&bytes).map_err(|e| wrong(&e))?;
    let tops: HashMap<i64, f64> = read.into_iter().map(|r| (r.id, r.top)).collect();
    for b in buildings {
        b.roof = tops.get(&b.id).copied();
    }
    Ok(())
}

/// A General Plan 2040 land-use area.
pub struct LandUse {
    /// The designation, such as `Residential Neighborhood`.
    pub class: String,
    pub rings: Vec<Vec<DVec2>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "UPPERCASE")]
struct LandUseAttrs {
    gpdesignation: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "UPPERCASE")]
struct NameAttrs {
    name: Option<String>,
}

pub fn land_use(f: &Fetcher, b: &Bbox) -> Result<Vec<LandUse>, String> {
    let features = layer::<LandUseAttrs>(
        f,
        "city land use",
        "city/land_use",
        &format!("{CITY}/404"),
        "OBJECTID,GPDESIGNATION",
        b,
    )?;
    Ok(features
        .into_iter()
        .filter_map(|ft| {
            Some(LandUse {
                class: ft.attributes.gpdesignation?,
                rings: local_lines(ft.geometry?.rings),
            })
        })
        .collect())
}

pub fn neighborhoods(f: &Fetcher, b: &Bbox) -> Result<Vec<Neighborhood>, String> {
    let features = layer::<NameAttrs>(
        f,
        "city neighborhoods",
        "city/neighborhoods",
        &format!("{CITY}/549"),
        "OBJECTID,NAME",
        b,
    )?;
    Ok(features
        .into_iter()
        .filter_map(|ft| {
            Some(Neighborhood {
                name: ft.attributes.name.filter(|n| !n.trim().is_empty())?,
                rings: local_lines(ft.geometry?.rings),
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

// --- USGS 3DEP elevation -----------------------------------------------------

pub struct Dem {
    /// Local position of `heights[0]`, the centre of the north-west sample.
    pub origin: DVec2,
    pub spacing: f64,
    pub cols: usize,
    pub rows: usize,
    /// Bare-earth elevation in meters, row by row from north to south,
    /// each row from west to east.
    pub heights: Vec<f32>,
}

impl Dem {
    /// Takes over every sample of `other`, a smaller box inside this one whose
    /// samples lie in the same grid.
    pub fn lay(&mut self, other: &Dem) {
        let at = ((other.origin - self.origin) / self.spacing).round();
        let (col, row) = (at.x as usize, at.y as usize);
        for (r, line) in other.heights.chunks(other.cols).enumerate() {
            self.heights[(row + r) * self.cols + col..][..other.cols].copy_from_slice(line);
        }
    }
}

pub const DEM_SPACING: f64 = 2.0;
/// Pixels per side of one request; the service allows up to 8000.
const PIECE: usize = 2000;

/// The north-west corner of the elevation grid in local meters, and its
/// columns and rows.
pub fn dem_grid(b: &Bbox) -> (DVec2, usize, usize) {
    let nw = to_local(b.n, b.w);
    let size = to_local(b.s, b.e) - nw;
    (
        nw,
        (size.x / DEM_SPACING).ceil() as usize,
        (size.y / DEM_SPACING).ceil() as usize,
    )
}

/// One request to the elevation service.
pub struct DemPiece {
    pub key: String,
    /// West, south, east and north edges in degrees.
    pub bbox: [f64; 4],
    pub w: usize,
    pub h: usize,
    /// Where its top-left pixel sits in the whole raster.
    pub col: usize,
    pub row: usize,
}

/// The raster the service is asked for: its north-west corner in degrees,
/// the size of a pixel in degrees, its columns and rows, and the pieces.
/// The service hands out pixels square in degrees whatever size is asked
/// for, widening the box to fit, so the pixels are 2 m tall and as many
/// degrees wide (about 1.6 m here); [`dem`] resamples them onto the local
/// 2 m grid.
pub fn dem_raster(b: &Bbox) -> ((f64, f64), f64, usize, usize, Vec<DemPiece>) {
    let (nw, cols, rows) = dem_grid(b);
    let (north, west) = to_latlon(nw);
    let (south, east) = to_latlon(nw + DVec2::new(cols as f64, rows as f64) * DEM_SPACING);
    let d = north - to_latlon(nw + DVec2::new(0.0, DEM_SPACING)).0;
    // One more pixel each way, so every local sample has neighbours to blend.
    let dc = ((east - west) / d).ceil() as usize + 1;
    let dr = ((north - south) / d).ceil() as usize + 1;
    let mut pieces = Vec::new();
    for row in (0..dr).step_by(PIECE) {
        for col in (0..dc).step_by(PIECE) {
            let (w, h) = (PIECE.min(dc - col), PIECE.min(dr - row));
            let bbox = [
                west + col as f64 * d,
                north - (row + h) as f64 * d,
                west + (col + w) as f64 * d,
                north - row as f64 * d,
            ];
            let key = format!("usgs/deg_{}_{}.tif", row / PIECE, col / PIECE);
            pieces.push(DemPiece {
                key,
                bbox,
                w,
                h,
                col,
                row,
            });
        }
    }
    ((north, west), d, dc, dr, pieces)
}

/// The elevation of `b`, 0 where it is not `wanted`. Only two rows of pieces
/// are in memory at a time.
pub fn dem(f: &Fetcher, b: &Bbox, wanted: Wanted) -> Result<Dem, String> {
    let (nw, cols, rows) = dem_grid(b);
    let ((north, west), d, dc, dr, mut pieces) = dem_raster(b);
    pieces.retain(|p| {
        let [w, s, e, n] = p.bbox;
        wanted(&Bbox { s, w, n, e })
    });
    let mut loaded: BTreeMap<(usize, usize), Vec<f32>> = BTreeMap::new();
    let mut heights = vec![0f32; cols * rows];
    for (r, out) in heights.chunks_mut(cols).enumerate() {
        let at = |c: usize| to_latlon(nw + (DVec2::new(c as f64, r as f64) + 0.5) * DEM_SPACING);
        let fy = ((north - at(0).0) / d - 0.5).max(0.0);
        let (y0, ty) = (fy.floor() as usize, fy - fy.floor());
        let [top, bottom] = [y0, y0 + 1].map(|y| y.min(dr - 1));
        loaded.retain(|&(row, _), _| row + PIECE > top);
        for p in &pieces {
            let here = p.row <= bottom && p.row + PIECE > top;
            if here && !loaded.contains_key(&(p.row, p.col)) {
                loaded.insert((p.row, p.col), dem_piece(f, p)?);
            }
        }
        // The two lines of pixels around the row, by the column of their piece.
        let lines = [top, bottom].map(|y| {
            let piece = |col: usize| {
                let w = PIECE.min(dc - col);
                let heights = loaded.get(&(y / PIECE * PIECE, col))?;
                Some(&heights[y % PIECE * w..][..w])
            };
            (0..dc).step_by(PIECE).map(piece).collect::<Vec<_>>()
        });
        for (c, height) in out.iter_mut().enumerate() {
            let fx = ((at(c).1 - west) / d - 0.5).max(0.0);
            let (x0, tx) = (fx.floor() as usize, fx - fx.floor());
            let [x0, x1] = [x0, x0 + 1].map(|x| x.min(dc - 1));
            let pixel =
                |line: usize, x: usize| lines[line][x / PIECE].map(|l| f64::from(l[x % PIECE]));
            let across = |line| Some(pixel(line, x0)? * (1.0 - tx) + pixel(line, x1)? * tx);
            if let (Some(top), Some(bottom)) = (across(0), across(1)) {
                *height = (top * (1.0 - ty) + bottom * ty) as f32;
            }
        }
    }
    Ok(Dem {
        origin: nw + DVec2::splat(DEM_SPACING / 2.0),
        spacing: DEM_SPACING,
        cols,
        rows,
        heights,
    })
}

fn dem_piece(f: &Fetcher, p: &DemPiece) -> Result<Vec<f32>, String> {
    let [w, s, e, n] = p.bbox;
    let query = [
        ("bbox", format!("{w},{s},{e},{n}")),
        ("bboxSR", "4326".into()),
        ("imageSR", "4326".into()),
        ("size", format!("{},{}", p.w, p.h)),
        ("format", "tiff".into()),
        ("pixelType", "F32".into()),
        ("interpolation", "RSP_BilinearInterpolation".into()),
        ("f", "image".into()),
    ];
    f.get("usgs elevation", &p.key, USGS, &query, |bytes| {
        parse_tiff(bytes, p.w, p.h)
    })
}

fn parse_tiff(bytes: &[u8], w: usize, h: usize) -> Result<Vec<f32>, String> {
    use tiff::decoder::{Decoder, DecodingResult};
    let bad = |e: tiff::TiffError| format!("malformed TIFF: {e}");
    let mut decoder = Decoder::new(std::io::Cursor::new(bytes)).map_err(bad)?;
    let (iw, ih) = decoder.dimensions().map_err(bad)?;
    if (iw as usize, ih as usize) != (w, h) {
        return Err(format!("image is {iw} x {ih}, expected {w} x {h}"));
    }
    let DecodingResult::F32(heights) = decoder.read_image().map_err(bad)? else {
        return Err("image is not 32-bit float".into());
    };
    if heights.len() != w * h {
        return Err(format!(
            "image has {} samples, expected {}",
            heights.len(),
            w * h
        ));
    }
    // The service fills gaps in its coverage with a huge negative number.
    if let Some(z) = heights.iter().find(|z| !(-100.0..9000.0).contains(*z)) {
        return Err(format!(
            "elevation {z} is out of range, so the coverage has a gap"
        ));
    }
    Ok(heights)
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

    fn tiff(w: u32, h: u32, heights: &[f32]) -> Vec<u8> {
        use tiff::encoder::{colortype::Gray32Float, TiffEncoder};
        let mut out = std::io::Cursor::new(Vec::new());
        TiffEncoder::new(&mut out)
            .unwrap()
            .write_image::<Gray32Float>(w, h, heights)
            .unwrap();
        out.into_inner()
    }

    #[test]
    fn reads_overpass() {
        let osm = osm(&fixtures(), &BBOX, &|_| true).unwrap();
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
        let osm = osm(&Fetcher::new(dir, true), &wide, &|_| true).unwrap();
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
    fn reads_overpass_shapes() {
        let shapes = osm_shapes(&fixtures(), &BBOX, &|_| true).unwrap();
        assert_eq!(
            shapes.iter().map(|s| s.id).collect::<Vec<_>>(),
            [-11, 11, 12, 13]
        );
        let pond = &shapes[0];
        assert_eq!(pond.tags["name"], "Pond");
        // The two outer ways join into one closed ring; the inner is dropped.
        assert_eq!(pond.parts.len(), 1);
        let ring = &pond.parts[0];
        assert_eq!((ring.len(), ring.first()), (5, ring.last()));
        assert_eq!(ring[2], to_local(37.3342, -121.8890));
        assert_eq!(shapes[2].parts[0].len(), 2, "the rail stays a line");
        assert_eq!(shapes[3].tags["building"], "apartments");
    }

    #[test]
    fn overpass_shape_without_position_is_an_error() {
        let hole = br#"{"elements": [{"type": "way", "id": 7, "tags": {},
            "geometry": [{"lat": 37.3, "lon": -121.9}, null]}]}"#;
        assert!(parse_shapes(hole).err().unwrap().contains("no position"));
        let remark = br#"{"elements": [], "remark": "runtime error: out of memory"}"#;
        assert!(parse_shapes(remark)
            .err()
            .unwrap()
            .contains("out of memory"));
    }

    #[test]
    fn reads_city_land_use_and_neighborhoods() {
        let f = fixtures();
        let land = land_use(&f, &BBOX).unwrap();
        assert_eq!(land.len(), 1, "the area with no designation is dropped");
        assert_eq!(land[0].class, "Downtown");
        assert!(pitstop_map::tile::inside(&land[0].rings, DVec2::ZERO));
        let places = neighborhoods(&f, &BBOX).unwrap();
        assert_eq!(places.len(), 1, "the blank name is dropped");
        assert_eq!(places[0].name, "Downtown");
        assert!(
            !places[0].contains(DVec2::ZERO),
            "the origin is in its hole"
        );
        assert!(places[0].contains(to_local(37.3365, -121.891)));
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

    #[test]
    fn reads_usgs_tiff() {
        assert_eq!(
            parse_tiff(&tiff(3, 2, &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0]), 3, 2).unwrap()[5],
            6.0
        );
        assert!(parse_tiff(&tiff(3, 2, &[0.0; 6]), 2, 3)
            .err()
            .unwrap()
            .contains("expected 2 x 3"));
        assert!(parse_tiff(&tiff(2, 1, &[1.0, -3.4e38]), 2, 1)
            .err()
            .unwrap()
            .contains("gap"));
        assert!(parse_tiff(b"{\"error\": {}}", 2, 1)
            .err()
            .unwrap()
            .contains("malformed"));
    }

    #[test]
    fn elevation_lands_where_it_belongs() {
        // Each pixel holds its own distance east plus three times its
        // distance south of the raster corner, in meters, so the resampled
        // grid must hold the same for its own cells.
        let dir = std::env::temp_dir().join("pitstop-bake-elevation-lands");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("usgs")).unwrap();
        let ((north, west), d, _, _, pieces) = dem_raster(&BBOX);
        let corner = to_local(north, west);
        let mx = to_local(north, west + d).x - corner.x;
        let my = to_local(north - d, west).y - corner.y;
        for p in &pieces {
            let v: Vec<f32> = (0..p.w * p.h)
                .map(|i| {
                    ((p.col + i % p.w) as f64 + 0.5) * mx
                        + 3.0 * ((p.row + i / p.w) as f64 + 0.5) * my
                })
                .map(|v| v as f32)
                .collect();
            std::fs::write(dir.join(&p.key), tiff(p.w as u32, p.h as u32, &v)).unwrap();
        }
        let dem = dem(&Fetcher::new(dir, true), &BBOX, &|_| true).unwrap();
        for (c, r) in [(0, 0), (40, 7), (88, 111)] {
            let want = (c as f64 + 0.5) * 2.0 + 3.0 * (r as f64 + 0.5) * 2.0;
            assert!(
                (f64::from(dem.heights[r * dem.cols + c]) - want).abs() < 0.01,
                "{c},{r}"
            );
        }
    }

    #[test]
    fn dem_grid_has_2_m_cells() {
        let (nw, cols, rows) = dem_grid(&BBOX);
        assert_eq!((cols, rows), (89, 112));
        assert!((nw - to_local(BBOX.n, BBOX.w)).length() < 1e-9);
    }
}
