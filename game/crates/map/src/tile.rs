//! Map tiles: the terrain, buildings and street furniture of one square of the world.

use glam::{DVec2, DVec3};
use serde::{Deserialize, Serialize};

/// Side of a tile in meters.
pub const TILE_SIZE: f64 = 512.0;

/// The tile that contains a world position.
pub fn tile_of(x: f64, z: f64) -> (i32, i32) {
    (
        (x / TILE_SIZE).floor() as i32,
        (z / TILE_SIZE).floor() as i32,
    )
}

/// Terrain heights on a square grid of `n` by `n` samples, row by row from
/// the tile's north-west corner, with `cell` meters between samples.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HeightGrid {
    pub n: u16,
    pub cell: f32,
    #[serde(with = "crate::short::land")]
    pub heights: Vec<f32>,
}

impl HeightGrid {
    /// The height `x` meters east and `z` meters south of the tile's north-west
    /// corner, blended from the four nearest samples. Positions off the grid
    /// take the nearest edge. Needs `n >= 2` and `n * n` heights.
    pub fn sample(&self, x: f64, z: f64) -> f64 {
        let n = usize::from(self.n);
        let last = (n - 1) as f64;
        let (fx, fz) = (
            (x / f64::from(self.cell)).clamp(0.0, last),
            (z / f64::from(self.cell)).clamp(0.0, last),
        );
        let (i, j) = ((fx as usize).min(n - 2), (fz as usize).min(n - 2));
        let (u, v) = (fx - i as f64, fz - j as f64);
        let h = |i: usize, j: usize| f64::from(self.heights[j * n + i]);
        let north = h(i, j) + (h(i + 1, j) - h(i, j)) * u;
        let south = h(i, j + 1) + (h(i + 1, j + 1) - h(i, j + 1)) * u;
        north + (south - north) * v
    }
}

/// What a building is, for how it is drawn.
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize,
)]
pub enum BuildingKind {
    #[default]
    Unknown,
    House,
    Apartments,
    Retail,
    Office,
    /// Over 40 m tall, unless it is a house, industrial, a parking garage or civic.
    Tower,
    Industrial,
    ParkingGarage,
    /// Schools, churches, hospitals, government and stations.
    Civic,
    Other,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Building {
    /// The outline on the ground plane, as `(x, z)` points in world meters.
    #[serde(with = "crate::short::line")]
    pub footprint: Vec<DVec2>,
    pub base_y: f32,
    pub height: f32,
    pub kind: BuildingKind,
    /// From OpenStreetMap, where it names the building.
    pub name: Option<String>,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize,
)]
pub enum TreeKind {
    #[default]
    Broadleaf,
    Conifer,
    Palm,
    // Added after the first three, so packs baked before them read the same.
    /// An Italian cypress: a narrow column of foliage to the ground.
    Cypress,
    /// A broadleaf tree whose outer twigs hang, such as a California pepper.
    Weeping,
    /// A palm of several short trunks from one root, such as a Mediterranean
    /// fan palm.
    ClumpPalm,
    /// A shrub: leaves to the ground and no trunk to speak of.
    Shrub,
    /// A shrub in flower, such as a rose.
    FloweringShrub,
    /// A length of clipped hedge: a row of them makes a hedge.
    Hedge,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Tree {
    #[serde(with = "crate::short::point")]
    pub pos: DVec3,
    pub height: f32,
    /// Crown diameter.
    pub crown: f32,
    pub kind: TreeKind,
}

/// Ground cover, in drawing order: each kind goes over the ones before it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum AreaKind {
    /// Surface parking lots.
    Parking,
    /// Lawns, gardens, meadows, cemeteries and shrub beds.
    Grass,
    /// Parks, playgrounds and woods.
    Park,
    /// Sports pitches and running tracks.
    Pitch,
    /// Ponds, basins, and rivers and creeks widened from their center lines.
    Water,
    /// Squares, plazas and pedestrian streets.
    Plaza,
}

/// A patch of ground cover, cut to its tile.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Area {
    pub kind: AreaKind,
    /// A simple polygon of `(x, z)` points in world meters, without holes and
    /// without repeating the first point.
    #[serde(with = "crate::short::line")]
    pub outline: Vec<DVec2>,
    /// From OpenStreetMap; every piece of an area cut by tile edges has it.
    pub name: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum RailKind {
    /// Light rail and tram tracks.
    LightRail,
    /// Mainline, freight and yard tracks.
    Railway,
}

/// The center line of a track, cut to its tile. Tracks on bridges or in
/// tunnels are left out.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Rail {
    pub kind: RailKind,
    /// `(x, z)` points in world meters.
    #[serde(with = "crate::short::line")]
    pub path: Vec<DVec2>,
}

/// A named neighborhood. The pack holds them all in one list.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Neighborhood {
    pub name: String,
    /// Outer rings and holes as `(x, z)` points in world meters.
    pub rings: Vec<Vec<DVec2>>,
}

impl Neighborhood {
    pub fn contains(&self, p: DVec2) -> bool {
        inside(&self.rings, p)
    }
}

/// Whether `p` is inside an odd number of `rings`, so holes and separate
/// parts both count right. Rings may or may not repeat their first point.
pub fn inside(rings: &[Vec<DVec2>], p: DVec2) -> bool {
    let mut odd = false;
    for ring in rings {
        for (i, &a) in ring.iter().enumerate() {
            let b = ring[(i + 1) % ring.len()];
            if (a.y > p.y) != (b.y > p.y) && p.x < a.x + (p.y - a.y) / (b.y - a.y) * (b.x - a.x) {
                odd = !odd;
            }
        }
    }
    odd
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LightPole {
    #[serde(with = "crate::short::point")]
    pub pos: DVec3,
    pub height: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Tile {
    pub tx: i32,
    pub tz: i32,
    pub terrain: HeightGrid,
    pub buildings: Vec<Building>,
    pub trees: Vec<Tree>,
    pub lights: Vec<LightPole>,
    pub areas: Vec<Area>,
    pub rails: Vec<Rail>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tile_of_floors_negative_positions() {
        assert_eq!(tile_of(10.0, 600.0), (0, 1));
        assert_eq!(tile_of(-0.5, -512.5), (-1, -2));
    }

    #[test]
    fn height_grid_blends_and_clamps() {
        let grid = HeightGrid {
            n: 2,
            cell: 10.0,
            heights: vec![0.0, 10.0, 20.0, 30.0],
        };
        assert_eq!(grid.sample(5.0, 5.0), 15.0);
        assert_eq!(grid.sample(10.0, 0.0), 10.0);
        assert_eq!(grid.sample(-50.0, 99.0), 20.0);
    }

    #[test]
    fn inside_counts_holes_and_parts() {
        let square = |c: f64, h: f64| {
            vec![
                DVec2::new(c - h, c - h),
                DVec2::new(c + h, c - h),
                DVec2::new(c + h, c + h),
                DVec2::new(c - h, c + h),
            ]
        };
        let place = Neighborhood {
            name: "Ring".into(),
            rings: vec![square(0.0, 10.0), square(0.0, 2.0), square(50.0, 5.0)],
        };
        assert!(place.contains(DVec2::new(5.0, 0.0)));
        assert!(!place.contains(DVec2::ZERO), "in the hole");
        assert!(place.contains(DVec2::new(52.0, 48.0)), "in the second part");
        assert!(!place.contains(DVec2::new(20.0, 0.0)));
    }
}
