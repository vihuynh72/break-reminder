//! What each building and tree is.
//!
//! A building's kind comes from the first that has one: a specific
//! OpenStreetMap `building` tag on an outline holding its centroid, the
//! city's General Plan land use under its centroid, or nothing. Size then
//! splits homes into houses and apartments and makes tall buildings towers.

use std::collections::HashMap;

use glam::DVec2;
use pitstop_map::tile::{inside, BuildingKind, TreeKind};

use crate::sources::{LandUse, OsmShape, Tags};

/// Above this height most buildings are towers.
const TOWER: f64 = 40.0;
/// A home smaller and lower than this is a house; else apartments.
const HOUSE_AREA: f64 = 350.0;
const HOUSE_HEIGHT: f64 = 12.0;
/// Downtown and village buildings lower than this are shops.
const LOW: f64 = 10.0;

/// Where a building's kind came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Source {
    Osm,
    LandUse,
    Nothing,
}

pub struct Kinds<'a> {
    outlines: Lookup<&'a OsmShape>,
    land: Lookup<&'a LandUse>,
}

impl<'a> Kinds<'a> {
    pub fn new(shapes: &'a [OsmShape], land: &'a [LandUse]) -> Kinds<'a> {
        let outline = |s: &&OsmShape| {
            s.tags.contains_key("building")
                || s.tags.get("parking").is_some_and(|p| p == "multi-storey")
        };
        Kinds {
            outlines: Lookup::new(shapes.iter().filter(outline).map(|s| (s, &s.parts[..]))),
            land: Lookup::new(land.iter().map(|l| (l, &l.rings[..]))),
        }
    }

    /// The kind of the building whose centroid is `c`, with `area` square
    /// meters of footprint and `height` meters tall; where that came from;
    /// and its name.
    pub fn kind(&self, c: DVec2, area: f64, height: f64) -> (BuildingKind, Source, Option<String>) {
        let home = |small| {
            if small {
                BuildingKind::House
            } else {
                BuildingKind::Apartments
            }
        };
        let small = area < HOUSE_AREA && height < HOUSE_HEIGHT;
        let mut under = self.outlines.near(c).filter(|s| inside(&s.parts, c));
        let name = under.clone().find_map(|s| s.tags.get("name").cloned());
        let (kind, source) = if let Some(kind) = under.find_map(|s| osm_kind(&s.tags, home(small)))
        {
            (kind, Source::Osm)
        } else if let Some(land) = self.land.near(c).find(|l| inside(&l.rings, c)) {
            (
                land_kind(&land.class, home(small), height < LOW),
                Source::LandUse,
            )
        } else {
            (BuildingKind::Unknown, Source::Nothing)
        };
        use BuildingKind::*;
        let tall = height > TOWER && matches!(kind, Apartments | Office | Retail | Other | Unknown);
        (if tall { Tower } else { kind }, source, name)
    }
}

/// The kind an OpenStreetMap outline gives, or `None` for plain `building=yes`.
fn osm_kind(t: &Tags, home: BuildingKind) -> Option<BuildingKind> {
    use BuildingKind::*;
    let garage = t.get("amenity").is_some_and(|v| v == "parking")
        || t.get("parking").is_some_and(|v| v == "multi-storey");
    if garage {
        return Some(ParkingGarage);
    }
    Some(match t.get("building")?.as_str() {
        "yes" => return None,
        "house" | "detached" | "semidetached_house" | "bungalow" | "cabin" | "terrace" | "farm"
        | "static_caravan" | "houseboat" => House,
        "residential" => home,
        "apartments" | "dormitory" | "hotel" | "motel" => Apartments,
        "retail" | "commercial" | "supermarket" | "kiosk" => Retail,
        "office" => Office,
        "industrial" | "warehouse" | "manufacture" | "factory" | "hangar" | "service"
        | "storage_tank" | "silo" => Industrial,
        "parking" => ParkingGarage,
        "civic" | "public" | "government" | "school" | "university" | "college"
        | "kindergarten" | "hospital" | "church" | "cathedral" | "chapel" | "mosque" | "temple"
        | "synagogue" | "shrine" | "religious" | "fire_station" | "train_station"
        | "transportation" | "stadium" | "sports_hall" | "museum" | "library" | "courthouse"
        | "townhall" => Civic,
        _ => Other,
    })
}

/// The kind a General Plan 2040 designation gives a building in it.
fn land_kind(class: &str, home: BuildingKind, low: bool) -> BuildingKind {
    use BuildingKind::*;
    match class {
        "Residential Neighborhood"
        | "Rural Residential"
        | "Lower Hillside"
        | "Open Hillside"
        | "Mobile Home Park"
        | "Urban Residential"
        | "Transit Residential"
        | "Mixed Use Neighborhood" => home,
        "Downtown" | "Commercial Downtown" if low => Retail,
        "Downtown" | "Commercial Downtown" => Office,
        "Urban Village" if low => Retail,
        "Urban Village" => Apartments,
        "Urban Village Commercial"
        | "Main Street Commercial"
        | "Neighborhood/Community Commercial"
        | "Regional Commercial"
        | "Mixed Use Commercial" => Retail,
        "Transit Employment Center" | "Industrial Park" => Office,
        "Combined Industrial/Commercial"
        | "Light Industrial"
        | "Heavy Industrial"
        | "Transportation and Utilities" => Industrial,
        "Public/Quasi-Public" => Civic,
        _ => Other,
    }
}

const PALMS: &[&str] = &[
    "Washingtonia",
    "Syagrus",
    "Arecastrum",
    "Phoenix",
    "Trachycarpus",
    "Archontophoenix",
    "Acrocomia",
    "Brahea",
    "Butia",
    "Chamaerops",
    "Livistona",
    "Sabal",
    "Jubaea",
    "Howea",
];
const CONIFERS: &[&str] = &[
    "Pinus",
    "Cedrus",
    "Sequoia",
    "Sequoiadendron",
    "Metasequoia",
    "Cupressus",
    "Hesperocyparis",
    "Cupressocyparis",
    "Juniperus",
    "Thuja",
    "Thuga",
    "Calocedrus",
    "Chamaecyparis",
    "Araucaria",
    "Abies",
    "Picea",
    "Pseudotsuga",
    "Taxus",
    "Taxodium",
    "Cryptomeria",
    "Platycladus",
];

/// The kind of tree from its scientific name, by genus. Fern pines
/// (Podocarpus, Afrocarpus) are conifers with round crowns, so broadleaf.
pub fn tree_kind(species: &str) -> TreeKind {
    let genus = species.split_whitespace().next().unwrap_or("");
    let is = |list: &[&str]| list.iter().any(|g| g.eq_ignore_ascii_case(genus));
    let named = |names: &[&str]| {
        names.iter().any(|n| {
            species
                .to_ascii_lowercase()
                .starts_with(&n.to_ascii_lowercase())
        })
    };
    if named(&["Cupressus sempervirens"]) {
        TreeKind::Cypress
    } else if named(&["Schinus molle", "Salix babylonica"]) {
        TreeKind::Weeping
    } else if named(&["Chamaerops humilis"]) {
        TreeKind::ClumpPalm
    } else if is(PALMS) {
        TreeKind::Palm
    } else if is(CONIFERS) {
        TreeKind::Conifer
    } else {
        TreeKind::Broadleaf
    }
}

/// Side of a lookup cell in meters.
const CELL: f64 = 100.0;

/// Items by the cells their bounding boxes cover, in the order given.
struct Lookup<T> {
    cells: HashMap<(i32, i32), Vec<T>>,
}

fn cell(p: DVec2) -> (i32, i32) {
    ((p.x / CELL).floor() as i32, (p.y / CELL).floor() as i32)
}

impl<T: Copy> Lookup<T> {
    fn new<'r>(items: impl Iterator<Item = (T, &'r [Vec<DVec2>])>) -> Lookup<T> {
        let mut cells: HashMap<(i32, i32), Vec<T>> = HashMap::new();
        for (item, rings) in items {
            let points = rings.iter().flatten();
            let lo = points.clone().fold(DVec2::INFINITY, |a, p| a.min(*p));
            let hi = points.fold(DVec2::NEG_INFINITY, |a, p| a.max(*p));
            if lo.x > hi.x {
                continue;
            }
            let ((x0, z0), (x1, z1)) = (cell(lo), cell(hi));
            for z in z0..=z1 {
                for x in x0..=x1 {
                    cells.entry((x, z)).or_default().push(item);
                }
            }
        }
        Lookup { cells }
    }

    /// The items whose bounding boxes may hold `p`.
    fn near(&self, p: DVec2) -> impl Iterator<Item = T> + Clone + '_ {
        self.cells.get(&cell(p)).into_iter().flatten().copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use BuildingKind::*;

    fn square(c: DVec2, half: f64) -> Vec<DVec2> {
        [
            (-1.0, -1.0),
            (1.0, -1.0),
            (1.0, 1.0),
            (-1.0, 1.0),
            (-1.0, -1.0),
        ]
        .map(|(x, z)| c + DVec2::new(x, z) * half)
        .to_vec()
    }

    fn outline(c: DVec2, half: f64, pairs: &[(&str, &str)]) -> OsmShape {
        OsmShape {
            id: 0,
            tags: pairs
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
            parts: vec![square(c, half)],
        }
    }

    #[test]
    fn first_source_with_a_kind_wins() {
        let shapes = [
            outline(
                DVec2::ZERO,
                20.0,
                &[("building", "yes"), ("name", "Old Mill")],
            ),
            outline(DVec2::ZERO, 20.0, &[("building", "church")]),
            outline(DVec2::new(300.0, 0.0), 20.0, &[("building", "yes")]),
            outline(
                DVec2::new(600.0, 0.0),
                20.0,
                &[("amenity", "parking"), ("parking", "multi-storey")],
            ),
            // Not a building outline, so never used.
            outline(
                DVec2::new(900.0, 0.0),
                20.0,
                &[("leisure", "park"), ("name", "Green")],
            ),
        ];
        let land = [LandUse {
            class: "Residential Neighborhood".into(),
            rings: vec![square(DVec2::new(500.0, 0.0), 450.0)],
        }];
        let kinds = Kinds::new(&shapes, &land);
        let at = |x: f64, area, height| kinds.kind(DVec2::new(x, 5.0), area, height);
        assert_eq!(
            at(0.0, 200.0, 8.0),
            (Civic, Source::Osm, Some("Old Mill".into()))
        );
        // building=yes says nothing, so the land use decides.
        assert_eq!(at(300.0, 200.0, 8.0), (House, Source::LandUse, None));
        assert_eq!(at(300.0, 800.0, 8.0).0, Apartments);
        assert_eq!(at(600.0, 3000.0, 15.0).0, ParkingGarage);
        assert_eq!(at(900.0, 200.0, 8.0), (House, Source::LandUse, None));
        assert_eq!(at(2000.0, 200.0, 8.0), (Unknown, Source::Nothing, None));
        assert_eq!(at(2000.0, 900.0, 60.0), (Tower, Source::Nothing, None));
        // Tall homes are towers; a tall church stays a church.
        assert_eq!(at(300.0, 900.0, 60.0).0, Tower);
        assert_eq!(at(0.0, 900.0, 60.0).0, Civic);
    }

    #[test]
    fn land_use_classes() {
        let (house, low, high) = (House, true, false);
        assert_eq!(land_kind("Downtown", house, low), Retail);
        assert_eq!(land_kind("Downtown", house, high), Office);
        assert_eq!(land_kind("Urban Village", house, high), Apartments);
        assert_eq!(land_kind("Light Industrial", house, high), Industrial);
        assert_eq!(land_kind("Public/Quasi-Public", house, high), Civic);
        assert_eq!(
            land_kind("Open Space, Parklands and Habitat", house, low),
            Other
        );
        assert_eq!(
            land_kind("Transit Residential", Apartments, high),
            Apartments
        );
    }

    #[test]
    fn trees_by_genus() {
        assert_eq!(tree_kind("Washingtonia robusta"), TreeKind::Palm);
        assert_eq!(tree_kind("Syagrus romanzoffiana"), TreeKind::Palm);
        assert_eq!(tree_kind("Cupressus sempervirens"), TreeKind::Cypress);
        assert_eq!(tree_kind("Cupressus macrocarpa"), TreeKind::Conifer);
        assert_eq!(tree_kind("Schinus molle"), TreeKind::Weeping);
        assert_eq!(tree_kind("Chamaerops humilis"), TreeKind::ClumpPalm);
        assert_eq!(tree_kind("Platanus acerifolia"), TreeKind::Broadleaf);
        assert_eq!(tree_kind(""), TreeKind::Broadleaf);
    }
}
