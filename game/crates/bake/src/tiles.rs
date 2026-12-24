//! Cuts the sources into 512 m tiles of terrain, buildings, trees, light
//! poles, ground cover and rails.

use std::collections::BTreeMap;

use glam::{DVec2, DVec3};
use pitstop_map::ground::MapGround;
use pitstop_map::tile::{
    tile_of, Building, BuildingKind, LightPole, Tile, Tree, TreeKind, TILE_SIZE,
};

use crate::area::TileSet;
use crate::cover;
use crate::kinds::{tree_kind, Kinds, Source};
use crate::roads::Driven;
use crate::terrain::tile_terrain;
use crate::Raw;

/// Outlines enclosing less than this many square meters are not buildings.
const MIN_BUILDING_AREA: f64 = 4.0;
/// Heights in meters where the sources have none.
const BUILDING_HEIGHT: f64 = 6.0;
const TREE_HEIGHT: f64 = 8.0;
/// No roof comes lower than this over the ground at the middle, m, and none
/// stays that is higher than the lidar's by more than this share. A lower one
/// does: trees stand over the smallest.
const LOWEST: f64 = 2.5;
const WRONG: f64 = 1.0 / 3.0;
/// Crown diameter of a palm the city gives no spread for.
const PALM_CROWN: f64 = 4.0;
/// The city records no pole heights.
const POLE_HEIGHT: f32 = 9.0;

/// Tiles keyed by `(tz, tx)`, so they come out row by row from the north-west.
type Tiles = BTreeMap<(i32, i32), Tile>;

/// How many buildings got each kind from each source.
pub type KindCounts = BTreeMap<(BuildingKind, Source), usize>;

/// Every tile of `area`, its terrain fitted to `roads`. Each building
/// goes to the tile holding its centroid, and everything stands on that
/// tile's terrain; ground cover and rails are cut at tile edges, and buildings
/// back from where cars are `driven`. Trees and
/// light poles stand at `trees` and `poles`, one place for each in `raw`.
pub fn build(
    raw: &Raw,
    area: &TileSet,
    roads: &MapGround,
    driven: &Driven,
    trees: &[DVec2],
    poles: &[DVec2],
) -> (Vec<Tile>, KindCounts) {
    let mut tiles = Tiles::new();
    for &(tz, tx) in area {
        let terrain = tile_terrain(&raw.dem, tx, tz, roads);
        let tile = Tile {
            tx,
            tz,
            terrain,
            buildings: Vec::new(),
            trees: Vec::new(),
            lights: Vec::new(),
            areas: Vec::new(),
            rails: Vec::new(),
        };
        tiles.insert((tz, tx), tile);
    }
    let kinds = Kinds::new(&raw.cover, &raw.land_use);
    let mut counts = KindCounts::new();
    // The second part of a building that a road runs through, and so on.
    let mut more = Vec::new();
    for b in &raw.buildings {
        let Some((footprint, centroid, area)) = b.rings.first().and_then(|ring| outline(ring))
        else {
            continue;
        };
        if let Some((tile, y)) = ground(&mut tiles, centroid) {
            let corner = DVec2::new(f64::from(tile.tx), f64::from(tile.tz)) * TILE_SIZE;
            let ground = |p: &DVec2| tile.terrain.sample(p.x - corner.x, p.y - corner.y);
            let low = footprint.iter().map(ground).fold(y, f64::min);
            let told = b.height.filter(|h| *h > 0.0).unwrap_or(BUILDING_HEIGHT);
            // The county counts from the lowest corner, a tile from the middle.
            let mut height = (told - (y - low)).max(told.min(LOWEST));
            if let Some(roof) = b.roof.filter(|r| height > r * (1.0 + WRONG)) {
                height = roof;
            }
            let (kind, source, name) = kinds.kind(centroid, area, height);
            let parts = driven.cut(footprint, low, y + height);
            for (i, footprint) in parts.into_iter().enumerate() {
                *counts.entry((kind, source)).or_default() += 1;
                let part = Building {
                    footprint,
                    base_y: y as f32,
                    height: height as f32,
                    kind,
                    name: name.clone(),
                };
                if i == 0 {
                    tile.buildings.push(part);
                } else {
                    more.push(((tile.tz, tile.tx), part));
                }
            }
        }
    }
    // Last, so the others keep their places.
    for (at, part) in more {
        tiles.entry(at).and_modify(|t| t.buildings.push(part));
    }
    for (t, &pos) in raw.trees.iter().zip(trees) {
        if let Some((tile, y)) = ground(&mut tiles, pos) {
            let height = t.height.filter(|h| *h > 0.0).unwrap_or(TREE_HEIGHT);
            let kind = tree_kind(&t.species);
            let crown = match kind {
                TreeKind::Palm => PALM_CROWN,
                _ => (0.6 * height).max(2.0),
            };
            tile.trees.push(Tree {
                pos: DVec3::new(pos.x, y, pos.y),
                height: height as f32,
                // The city's spread where it is plausible.
                crown: t
                    .spread
                    .filter(|s| (1.0..=30.0).contains(s))
                    .unwrap_or(crown) as f32,
                kind,
            });
        }
    }
    for &pos in poles {
        if let Some((tile, y)) = ground(&mut tiles, pos) {
            tile.lights.push(LightPole {
                pos: DVec3::new(pos.x, y, pos.y),
                height: POLE_HEIGHT,
            });
        }
    }
    let (areas, rails) = cover::cover(&raw.cover);
    cover::add_to_tiles(&areas, &rails, &mut tiles);
    (tiles.into_values().collect(), counts)
}

/// The tile holding a ground position and its terrain height there, or `None`
/// outside every tile.
fn ground(tiles: &mut Tiles, p: DVec2) -> Option<(&mut Tile, f64)> {
    let (tx, tz) = tile_of(p.x, p.y);
    let tile = tiles.get_mut(&(tz, tx))?;
    let corner = DVec2::new(f64::from(tx), f64::from(tz)) * TILE_SIZE;
    let y = tile.terrain.sample(p.x - corner.x, p.y - corner.y);
    Some((tile, y))
}

/// The ring without its repeated closing point, its centroid and its area;
/// `None` when it has under three points or encloses under `MIN_BUILDING_AREA`.
pub(crate) fn outline(ring: &[DVec2]) -> Option<(Vec<DVec2>, DVec2, f64)> {
    let mut ring = ring.to_vec();
    if ring.len() > 1 && ring.first() == ring.last() {
        ring.pop();
    }
    if ring.len() < 3 {
        return None;
    }
    // Measured from the first point, to keep precision far from the origin.
    let o = ring[0];
    let (mut twice_area, mut sum) = (0.0, DVec2::ZERO);
    for (i, &a) in ring.iter().enumerate() {
        let (a, b) = (a - o, ring[(i + 1) % ring.len()] - o);
        let cross = a.perp_dot(b);
        twice_area += cross;
        sum += (a + b) * cross;
    }
    let area = twice_area.abs() / 2.0;
    (area >= MIN_BUILDING_AREA).then(|| (ring, o + sum / (3.0 * twice_area), area))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sources::{self, Dem, Osm, OsmShape, Pole};
    use crate::terrain::SAMPLES;
    use crate::{area, write_pack, Args, Bbox};
    use pitstop_core::geo::to_latlon;
    use pitstop_core::ground::Ground;
    use pitstop_map::ground::MapGround;
    use pitstop_map::pack::Pack;
    use std::path::PathBuf;

    /// The fixture's elevation: it rises 5 cm per meter east and 10 cm per
    /// meter south across a 200 m grid centred on the origin.
    fn truth(p: DVec2) -> f64 {
        10.0 + 0.05 * (p.x + 100.0) + 0.1 * (p.y + 100.0)
    }

    fn square(c: DVec2, side: f64) -> Vec<DVec2> {
        let h = side / 2.0;
        [(-h, -h), (h, -h), (h, h), (-h, h), (-h, -h)]
            .map(|(x, z)| c + DVec2::new(x, z))
            .to_vec()
    }

    fn building(ring: Vec<DVec2>, height: Option<f64>) -> sources::Building {
        sources::Building {
            id: 0,
            rings: vec![ring],
            base: None,
            roof: None,
            height,
        }
    }

    fn tree(x: f64, z: f64, height: Option<f64>) -> sources::Tree {
        sources::Tree {
            id: 0,
            pos: DVec2::new(x, z),
            species: String::new(),
            height,
            spread: None,
        }
    }

    /// The tiles with every tree and pole where the sources put it.
    fn build_here(raw: &Raw, bbox: &Bbox) -> Vec<Tile> {
        let trees: Vec<DVec2> = raw.trees.iter().map(|t| t.pos).collect();
        let poles: Vec<DVec2> = raw.lights.iter().map(|p| p.pos).collect();
        let graph = pitstop_map::graph::RoadGraph::default();
        let driven = Driven::new(&graph);
        let roads = MapGround::new(std::sync::Arc::new(graph));
        build(raw, &area::whole(bbox), &roads, &driven, &trees, &poles).0
    }

    /// Sources around the origin, and a bbox 50 m around it that touches four tiles.
    fn fixture() -> (Raw, Bbox) {
        let (n, origin) = (101, DVec2::splat(-100.0));
        let dem = Dem {
            origin,
            spacing: 2.0,
            cols: n,
            rows: n,
            heights: (0..n * n)
                .map(|k| truth(origin + DVec2::new((k % n) as f64, (k / n) as f64) * 2.0) as f32)
                .collect(),
        };
        let triangle = vec![
            DVec2::new(-30.0, -30.0),
            DVec2::new(-20.0, -30.0),
            DVec2::new(-25.0, -20.0),
        ];
        let raw = Raw {
            osm: Osm::default(),
            streets: Vec::new(),
            signals: Vec::new(),
            lights: vec![Pole {
                id: 0,
                pos: DVec2::new(0.0, -20.0),
            }],
            trees: vec![
                tree(5.0, 5.0, None),
                tree(-5.0, 5.0, Some(0.0)),
                tree(10.0, -10.0, Some(2.0)),
            ],
            buildings: vec![
                building(square(DVec2::new(20.0, 30.0), 10.0), Some(12.0)),
                building(triangle, None),
                // Too small, too few points, and outside every tile.
                building(square(DVec2::new(-40.0, -40.0), 1.0), Some(5.0)),
                building(vec![DVec2::ZERO, DVec2::X, DVec2::ZERO], Some(5.0)),
                building(square(DVec2::splat(5000.0), 10.0), Some(5.0)),
            ],
            dem,
            // A park over the corner where the four tiles meet.
            cover: vec![OsmShape {
                id: 1,
                tags: [("leisure".into(), "park".into())].into(),
                parts: vec![square(DVec2::ZERO, 20.0)],
            }],
            land_use: Vec::new(),
            neighborhoods: Vec::new(),
        };
        let ((n, w), (s, e)) = (
            to_latlon(DVec2::splat(-50.0)),
            to_latlon(DVec2::splat(50.0)),
        );
        (raw, Bbox { s, w, n, e })
    }

    #[test]
    fn buildings_sit_on_terrain() {
        let (mut raw, bbox) = fixture();
        let built = |raw: &Raw| -> Vec<Building> {
            let tiles = build_here(raw, &bbox);
            tiles.into_iter().flat_map(|t| t.buildings).collect()
        };
        // The triangle's tile comes first, from the north-west.
        let buildings = built(&raw);
        let corners: Vec<usize> = buildings.iter().map(|b| b.footprint.len()).collect();
        assert_eq!(corners, [3, 4]);
        for (b, told) in buildings.iter().zip([6.0, 12.0]) {
            // For a triangle and a square the centroid is the mean of the corners.
            let centroid = b.footprint.iter().sum::<DVec2>() / b.footprint.len() as f64;
            assert!((f64::from(b.base_y) - truth(centroid)).abs() < 0.5);
            // Its height counts from its lowest corner.
            let low = b
                .footprint
                .iter()
                .map(|&p| truth(p))
                .fold(f64::MAX, f64::min);
            let roof = f64::from(b.base_y + b.height);
            assert!((roof - low - told).abs() < 0.1, "a roof at {roof}");
        }
        // The lidar's roof stands where the county's is far higher.
        for (roof, height) in [
            (5.0, 5.0),
            (10.0, buildings[1].height),
            (20.0, buildings[1].height),
        ] {
            raw.buildings[0].roof = Some(roof);
            assert_eq!(built(&raw)[1].height, height, "with a roof at {roof} m");
        }
    }

    #[test]
    fn neighbouring_tiles_share_edges() {
        let (raw, bbox) = fixture();
        let tiles = build_here(&raw, &bbox);
        assert_eq!(tiles.len(), 4);
        let at = |tx, tz| {
            &tiles
                .iter()
                .find(|t| (t.tx, t.tz) == (tx, tz))
                .unwrap()
                .terrain
        };
        let n = usize::from(SAMPLES);
        assert_eq!((at(0, 0).n, at(0, 0).cell), (129, 4.0));
        for k in 0..n {
            assert_eq!(at(-1, 0).heights[k * n + n - 1], at(0, 0).heights[k * n]);
            assert_eq!(at(0, -1).heights[(n - 1) * n + k], at(0, 0).heights[k]);
        }
    }

    #[test]
    fn trees_and_poles_stand_on_terrain() {
        let (raw, bbox) = fixture();
        let tiles = build_here(&raw, &bbox);
        let trees: Vec<&Tree> = tiles.iter().flat_map(|t| &t.trees).collect();
        assert_eq!(trees.len(), 3);
        for t in trees {
            let expected = if t.pos.x == 10.0 {
                (2.0, 2.0)
            } else {
                (8.0, 4.8)
            };
            assert_eq!((t.height, t.crown), expected);
            assert!((t.pos.y - truth(DVec2::new(t.pos.x, t.pos.z))).abs() < 1e-3);
        }
        let poles: Vec<&LightPole> = tiles.iter().flat_map(|t| &t.lights).collect();
        assert_eq!(poles.len(), 1);
        assert_eq!(poles[0].height, 9.0);
        assert!((poles[0].pos.y - truth(DVec2::new(0.0, -20.0))).abs() < 1e-3);
    }

    #[test]
    fn pack_round_trip_gives_ground_height() {
        let (raw, bbox) = fixture();
        let out = std::env::temp_dir().join(format!("pitstop-bake-pack-{}", std::process::id()));
        let args = Args {
            area: "downtown".into(),
            out: out.clone(),
            bbox,
            cache: PathBuf::new(),
            offline: true,
        };
        write_pack(&raw, &args).unwrap();

        let pack = Pack::open(&out).unwrap();
        let mut ground = MapGround::new(pack.graph());
        for (tx, tz) in [(-1, -1), (0, -1), (-1, 0), (0, 0)] {
            ground.add_tile(&pack.tile(tx, tz).unwrap());
        }
        for p in [
            DVec2::ZERO,
            DVec2::new(37.0, -61.5),
            DVec2::new(-80.0, 90.0),
        ] {
            let y = ground.contact(p.x, p.y, 0.0).unwrap().height;
            // The pack keeps the land to 4 mm.
            assert!((y - truth(p)).abs() < 5e-3, "{y} at {p}");
        }
        assert_eq!(pack.tile(0, 0).unwrap().buildings.len(), 1);
        for (tx, tz) in [(-1, -1), (0, -1), (-1, 0), (0, 0)] {
            assert_eq!(pack.tile(tx, tz).unwrap().areas.len(), 1);
        }
        std::fs::remove_dir_all(out).unwrap();
    }
}
