//! Map packs on disk: a directory with files grouped by the source they come from.
//!
//! ```text
//! manifest.json
//! osm/roads.bin
//! usgs/terrain_<tx>_<tz>.bin
//! county/buildings_<tx>_<tz>.bin
//! city/props_<tx>_<tz>.bin
//! ```

use crate::graph::RoadGraph;
use crate::tile::{Building, HeightGrid, LightPole, Tile, Tree};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    sync::Arc,
};

pub const PACK_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Manifest {
    pub version: u32,
    pub area: String,
}

pub struct Pack {
    dir: PathBuf,
    graph: Arc<RoadGraph>,
}

impl Pack {
    /// Reads the manifest and the road graph; tiles are read on demand.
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
        let graph = Arc::new(read(&dir.join("osm/roads.bin"))?);
        Ok(Pack { dir, graph })
    }

    pub fn graph(&self) -> Arc<RoadGraph> {
        self.graph.clone()
    }

    /// `None` when the pack has no such tile or one of its files is missing or damaged.
    pub fn tile(&self, tx: i32, tz: i32) -> Option<Tile> {
        let [terrain, buildings, props] = tile_paths(&self.dir, tx, tz);
        let terrain: HeightGrid = read(&terrain).ok()?;
        let n = usize::from(terrain.n);
        if n < 2 || terrain.heights.len() != n * n {
            return None;
        }
        let buildings: Vec<Building> = read(&buildings).ok()?;
        let (trees, lights): (Vec<Tree>, Vec<LightPole>) = read(&props).ok()?;
        Some(Tile {
            tx,
            tz,
            terrain,
            buildings,
            trees,
            lights,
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

/// Splits the tile into its terrain, buildings and props files.
pub fn write_tile(dir: &Path, tile: &Tile) -> io::Result<()> {
    let [terrain, buildings, props] = tile_paths(dir, tile.tx, tile.tz);
    write_bin(&terrain, &tile.terrain)?;
    write_bin(&buildings, &tile.buildings)?;
    write_bin(&props, &(&tile.trees, &tile.lights))
}

fn tile_paths(dir: &Path, tx: i32, tz: i32) -> [PathBuf; 3] {
    [
        dir.join(format!("usgs/terrain_{tx}_{tz}.bin")),
        dir.join(format!("county/buildings_{tx}_{tz}.bin")),
        dir.join(format!("city/props_{tx}_{tz}.bin")),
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
mod tests {
    use super::*;
    use crate::fixtures::grid_city;
    use glam::{DVec2, DVec3};

    #[test]
    fn pack_round_trip() {
        let dir = std::env::temp_dir().join(format!("pitstop-pack-{}", std::process::id()));
        let graph = grid_city(3);
        let tile = Tile {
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
            }],
            trees: vec![Tree {
                pos: DVec3::new(-100.0, 2.0, 30.0),
                height: 8.0,
                crown: 3.0,
            }],
            lights: vec![LightPole {
                pos: DVec3::new(-200.0, 2.5, 40.0),
                height: 9.0,
            }],
        };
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

        let pack = Pack::open(&dir).unwrap();
        assert_eq!(*pack.graph(), graph);
        assert_eq!(pack.tile(-1, 0), Some(tile));
        assert_eq!(pack.tile(0, 0), None);
        fs::remove_dir_all(dir).unwrap();
    }
}
