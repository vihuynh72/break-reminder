//! The city's landmarks and the university campus, made by hand in code, and
//! what they are built from: triangles under construction, flat shapes,
//! walls, lettering, and the numbers the game's shaders read from a vertex.
//! Of the engine this knows only the colors: the game makes the meshes and
//! draws each by its [`Part`].

pub mod buildings;
pub mod campus;
pub mod facade;
pub mod ground;
pub mod landmarks;
pub mod shape;
pub mod signs;

use bevy_color::{Color, ColorToComponents};
use glam::{DVec3, Vec2, Vec3};
use pitstop_map::tile::TILE_SIZE;

pub type TileId = (i32, i32);

/// The materials of each part of a tile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// The ground from every height sample, near the camera.
    Terrain,
    /// The ground from fewer samples, further out.
    FarTerrain,
    Road,
    /// Bridge decks, which shade the streets under them.
    Deck,
    Marking,
    /// The guide signs of freeways, with their posts.
    Sign,
    /// The street names at the junctions, with their posts.
    StreetSign,
    Building,
    /// A landmark's small parts, drawn only near it.
    Detail,
    /// The campus's paving, lawns and paths, drawn where the near terrain is.
    Campus,
    /// The campus fences' chain link, seen through, drawn as a landmark's
    /// small parts are.
    Mesh,
}

impl Part {
    pub const ALL: [Part; 11] = [
        Part::Terrain,
        Part::FarTerrain,
        Part::Road,
        Part::Deck,
        Part::Marking,
        Part::Sign,
        Part::StreetSign,
        Part::Building,
        Part::Detail,
        Part::Campus,
        Part::Mesh,
    ];

    /// Whether it casts no shadow: flat on the ground, or seen through.
    pub fn shadeless(self) -> bool {
        !matches!(
            self,
            Part::Deck | Part::Sign | Part::StreetSign | Part::Building | Part::Detail
        )
    }
}

pub fn corner((tx, tz): TileId) -> DVec3 {
    DVec3::new(f64::from(tx), 0.0, f64::from(tz)) * TILE_SIZE
}

/// Triangles under construction, stored relative to a point of the tile.
pub struct Geometry {
    pub corner: DVec3,
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub uvs: Vec<[f32; 2]>,
    pub colors: Vec<[f32; 4]>,
    pub indices: Vec<u32>,
}

impl Geometry {
    pub fn new(corner: DVec3) -> Self {
        Self {
            corner,
            positions: Vec::new(),
            normals: Vec::new(),
            uvs: Vec::new(),
            colors: Vec::new(),
            indices: Vec::new(),
        }
    }

    /// Adds a vertex at a world position and returns its index.
    pub fn vertex(&mut self, p: DVec3, normal: Vec3, uv: Vec2, color: Color) -> u32 {
        self.positions.push((p - self.corner).as_vec3().to_array());
        self.normals.push(normal.to_array());
        self.uvs.push(uv.to_array());
        self.colors.push(color.to_linear().to_f32_array());
        (self.positions.len() - 1) as u32
    }

    pub fn vertex_count(&self) -> u32 {
        self.positions.len() as u32
    }

    /// The corners go counter-clockwise seen from the front.
    pub fn triangle(&mut self, a: u32, b: u32, c: u32) {
        self.indices.extend([a, b, c]);
    }

    /// Two triangles; the corners go counter-clockwise seen from the front.
    pub fn quad(&mut self, [a, b, c, d]: [u32; 4]) {
        self.indices.extend([a, b, c, a, c, d]);
    }
}
