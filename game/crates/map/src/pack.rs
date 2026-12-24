//! Map packs on disk: a directory with files grouped by the source they come from.
//!
//! ```text
//! manifest.json
//! osm/roads.bin
//! osm/areas_<tx>_<tz>.bin
//! osm/trees_<tx>_<tz>.bin
//! usgs/terrain_<tx>_<tz>.bin
//! county/buildings_<tx>_<tz>.bin
//! county/skyline.bin
//! city/props_<tx>_<tz>.bin
//! city/neighborhoods.bin
//! ```

use crate::graph::RoadGraph;
use crate::tile::{Area, Building, HeightGrid, LightPole, Neighborhood, Rail, Tile, Tree};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    sync::Arc,
};

/// From this height, m, a building is part of the skyline.
pub const SKYLINE: f32 = 18.0;

/// Goes up when the files change, and when the game drives on the same roads
/// in a way older ones were not laid for.
pub const PACK_VERSION: u32 = 5;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Manifest {
    pub version: u32,
    pub area: String,
}

pub struct Pack {
    dir: PathBuf,
    /// The file's, or the one put here in its place.
    pub graph: Arc<RoadGraph>,
    neighborhoods: Arc<Vec<Neighborhood>>,
}

impl Pack {
    /// Reads the manifest, the road graph and the neighborhoods; tiles are
    /// read on demand.
    pub fn open(dir: impl AsRef<Path>) -> io::Result<Pack> {
        let dir = dir.as_ref().to_path_buf();
        let manifest: Manifest = serde_json::from_slice(&fs::read(dir.join("manifest.json"))?)
            .map_err(io::Error::other)?;
        if manifest.version != PACK_VERSION {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("pack version {} is not {PACK_VERSION}", manifest.version),
            ));
        }
        let graph: RoadGraph = read(&dir.join("osm/roads.bin"))?;
        graph
            .check()
            .map_err(|wrong| io::Error::new(io::ErrorKind::InvalidData, wrong))?;
        let neighborhoods = Arc::new(read(&dir.join(NEIGHBORHOODS))?);
        Ok(Pack {
            dir,
            graph: Arc::new(graph),
            neighborhoods,
        })
    }

    pub fn graph(&self) -> Arc<RoadGraph> {
        self.graph.clone()
    }

    pub fn neighborhoods(&self) -> Arc<Vec<Neighborhood>> {
        self.neighborhoods.clone()
    }

    /// Every building of the map [`SKYLINE`] or higher, by the `(tx, tz)` of its
    /// tile. None in a pack without the file.
    pub fn skyline(&self) -> Vec<((i32, i32), Vec<Building>)> {
        read(&self.dir.join(SKYLINE_FILE)).unwrap_or_default()
    }

    /// `None` when the pack has no such tile or one of its files is missing or
    /// damaged. Its trees are the city's and then the others, if it has any.
    pub fn tile(&self, tx: i32, tz: i32) -> Option<Tile> {
        let [terrain, buildings, props, areas] = tile_paths(&self.dir, tx, tz);
        let terrain: HeightGrid = read(&terrain).ok()?;
        let n = usize::from(terrain.n);
        if n < 2 || terrain.heights.len() != n * n {
            return None;
        }
        let buildings: Vec<Building> = read(&buildings).ok()?;
        let (mut trees, lights): (Vec<Tree>, Vec<LightPole>) = read(&props).ok()?;
        match read::<Vec<Tree>>(&trees_path(&self.dir, tx, tz)) {
            Ok(others) => trees.extend(others),
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(_) => return None,
        }
        let (areas, rails): (Vec<Area>, Vec<Rail>) = read(&areas).ok()?;
        Some(Tile {
            tx,
            tz,
            terrain,
            buildings,
            trees,
            lights,
            areas,
            rails,
        })
    }
}

pub fn write_manifest(dir: &Path, manifest: &Manifest) -> io::Result<()> {
    let json = serde_json::to_vec_pretty(manifest).map_err(io::Error::other)?;
    write_atomic(&dir.join("manifest.json"), &json)
}

pub fn write_graph(dir: &Path, graph: &RoadGraph) -> io::Result<()> {
    write_bin(&dir.join("osm/roads.bin"), graph)
}

pub fn write_neighborhoods(dir: &Path, neighborhoods: &[Neighborhood]) -> io::Result<()> {
    write_bin(&dir.join(NEIGHBORHOODS), neighborhoods)
}

const NEIGHBORHOODS: &str = "city/neighborhoods.bin";

/// Copies the high buildings out of the tiles, so they can be read without them.
pub fn write_skyline(dir: &Path, tiles: &[Tile]) -> io::Result<()> {
    let high = tiles.iter().filter_map(|t| {
        let high: Vec<_> = t.buildings.iter().filter(|b| b.height >= SKYLINE).collect();
        (!high.is_empty()).then_some(((t.tx, t.tz), high))
    });
    write_bin(&dir.join(SKYLINE_FILE), &high.collect::<Vec<_>>())
}

const SKYLINE_FILE: &str = "county/skyline.bin";

/// Splits the tile into its terrain, buildings, props and areas files.
pub fn write_tile(dir: &Path, tile: &Tile) -> io::Result<()> {
    let [terrain, buildings, props, areas] = tile_paths(dir, tile.tx, tile.tz);
    write_bin(&terrain, &tile.terrain)?;
    write_bin(&buildings, &tile.buildings)?;
    write_bin(&props, &(&tile.trees, &tile.lights))?;
    write_bin(&areas, &(&tile.areas, &tile.rails))
}

/// Writes the trees of a tile that are not from the city, which its own file of
/// props is kept clear of.
pub fn write_trees(dir: &Path, tx: i32, tz: i32, trees: &[Tree]) -> io::Result<()> {
    write_bin(&trees_path(dir, tx, tz), trees)
}

fn trees_path(dir: &Path, tx: i32, tz: i32) -> PathBuf {
    dir.join(format!("osm/trees_{tx}_{tz}.bin"))
}

fn tile_paths(dir: &Path, tx: i32, tz: i32) -> [PathBuf; 4] {
    [
        dir.join(format!("usgs/terrain_{tx}_{tz}.bin")),
        dir.join(format!("county/buildings_{tx}_{tz}.bin")),
        dir.join(format!("city/props_{tx}_{tz}.bin")),
        dir.join(format!("osm/areas_{tx}_{tz}.bin")),
    ]
}

fn read<T: DeserializeOwned>(path: &Path) -> io::Result<T> {
    postcard::from_bytes(&fs::read(path)?).map_err(io::Error::other)
}

fn write_bin<T: Serialize + ?Sized>(path: &Path, value: &T) -> io::Result<()> {
    write_atomic(path, &postcard::to_stdvec(value).map_err(io::Error::other)?)
}

/// Writes to a temporary name and renames it, so a crash never leaves half a file.
fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("tmp");
    let mut file = fs::File::create(&tmp)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    fs::rename(tmp, path)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::fixtures::grid_city;
    use crate::tile::{AreaKind, BuildingKind, RailKind, TreeKind};
    use glam::{DVec2, DVec3};

    /// `value` as it is read back from a pack, and how many bytes it took.
    pub fn again<T: Serialize + DeserializeOwned>(value: &T) -> (T, usize) {
        let bytes = postcard::to_stdvec(value).unwrap();
        (postcard::from_bytes(&bytes).unwrap(), bytes.len())
    }

    #[test]
    fn pack_round_trip() {
        let dir = std::env::temp_dir().join(format!("pitstop-pack-{}", std::process::id()));
        // A second time round nothing changes any more.
        let graph = again(&grid_city(3)).0;
        let mut tile = Tile {
            tx: -1,
            tz: 0,
            terrain: HeightGrid {
                n: 2,
                cell: 512.0,
                heights: vec![1.0, 2.0, 3.0, 4.0],
            },
            buildings: vec![Building {
                footprint: vec![
                    DVec2::new(-10.0, 5.0),
                    DVec2::new(-5.0, 5.0),
                    DVec2::new(-5.0, 9.0),
                ],
                base_y: 1.5,
                height: 20.0,
                kind: BuildingKind::Civic,
                name: Some("Hall".into()),
            }],
            trees: vec![Tree {
                pos: DVec3::new(-100.0, 2.0, 30.0),
                height: 8.0,
                crown: 3.0,
                kind: TreeKind::Palm,
            }],
            lights: vec![LightPole {
                pos: DVec3::new(-200.0, 2.5, 40.0),
                height: 9.0,
            }],
            areas: vec![Area {
                kind: AreaKind::Water,
                outline: vec![DVec2::new(-50.0, 5.0), DVec2::new(-40.0, 5.0), DVec2::ZERO],
                name: None,
            }],
            rails: vec![Rail {
                kind: RailKind::LightRail,
                path: vec![DVec2::new(-500.0, 0.0), DVec2::new(-10.0, 400.0)],
            }],
        };
        let neighborhoods = vec![Neighborhood {
            name: "Downtown".into(),
            rings: vec![vec![DVec2::ZERO, DVec2::X, DVec2::Y]],
        }];
        write_manifest(
            &dir,
            &Manifest {
                version: PACK_VERSION,
                area: "test".into(),
            },
        )
        .unwrap();
        write_graph(&dir, &graph).unwrap();
        write_tile(&dir, &tile).unwrap();
        write_neighborhoods(&dir, &neighborhoods).unwrap();

        let pack = Pack::open(&dir).unwrap();
        assert_eq!(*pack.graph(), graph);
        assert_eq!(*pack.neighborhoods(), neighborhoods);
        assert_eq!(pack.tile(-1, 0).as_ref(), Some(&tile));
        assert_eq!(pack.tile(0, 0), None);

        // Trees from elsewhere have a file of their own and join the city's;
        // a tile whose file is damaged is not read.
        let elm = Tree {
            kind: TreeKind::Broadleaf,
            ..tile.trees[0].clone()
        };
        write_trees(&dir, -1, 0, std::slice::from_ref(&elm)).unwrap();
        let joined = pack.tile(-1, 0).unwrap().trees;
        assert_eq!(joined, [tile.trees[0].clone(), elm]);
        fs::write(trees_path(&dir, -1, 0), [9]).unwrap();
        assert_eq!(pack.tile(-1, 0), None);

        // A pack without a skyline opens too; with one, it is the high buildings only.
        assert_eq!(pack.skyline(), []);
        let hall = tile.buildings[0].clone();
        tile.buildings[0].height = SKYLINE - 0.1;
        let low = tile.clone();
        tile.tx = 3;
        tile.buildings.push(hall.clone());
        write_skyline(&dir, &[low, tile]).unwrap();
        assert_eq!(pack.skyline(), [((3, 0), vec![hall])]);

        // One with a damaged road graph is not opened.
        type Damage = fn(&mut RoadGraph);
        let damages: [(&str, Damage); 5] = [
            ("node", |g| g.nodes[1].segments[0] = 9_999),
            ("segment", |g| g.segments[2].to = 9_999),
            ("segment", |g| _ = g.segments[2].centerline.pop()),
            ("lane", |g| g.lanes[3].path.clear()),
            ("connection", |g| g.connections[0].to = 9_999),
        ];
        for (what, damage) in damages {
            let mut damaged = graph.clone();
            damage(&mut damaged);
            write_graph(&dir, &damaged).unwrap();
            let wrong = Pack::open(&dir).err().expect(what).to_string();
            assert!(wrong.starts_with(what), "{wrong}");
        }
        write_graph(&dir, &graph).unwrap();

        // One made for another version of the game is not opened.
        let area = "test".into();
        let version = PACK_VERSION - 1;
        write_manifest(&dir, &Manifest { version, area }).unwrap();
        let err = Pack::open(&dir).err().unwrap();
        assert_eq!(err.kind(), io::ErrorKind::InvalidData);
        fs::remove_dir_all(dir).unwrap();
    }

    /// On the map pack at `PITSTOP_PACK`: that the game takes it.
    #[test]
    #[ignore = "needs a map pack"]
    fn the_map_pack_opens() {
        let graph = Pack::open(std::env::var("PITSTOP_PACK").unwrap())
            .unwrap()
            .graph();
        let lines = (graph.segments.iter().map(|s| s.centerline.len()))
            .chain(graph.lanes.iter().map(|l| l.path.len()))
            .chain(graph.connections.iter().map(|c| c.path.len()));
        let (all, least) = lines.fold((0, usize::MAX), |(n, least), len| (n + 1, least.min(len)));
        println!("{all} lines, the shortest of {least} points");
    }
}
