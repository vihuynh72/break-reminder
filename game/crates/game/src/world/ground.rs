//! The ground's material: one shader (`ground.wesl`) paints the terrain
//! from photographed surfaces (`assets/textures/ground.*.jpg`) laid in
//! world space.
//!
//! A terrain vertex's color and uv are not a color and a texture position
//! but what the shader needs to know: its color holds how much of it is
//! grass, bare soil, paving and asphalt (water where they sum short of
//! one); uv.x how dry the grass is, uv.y how much of the paving is brick
//! rather than concrete.

use super::{sky::Graphics, Palette};
use crate::origin::RenderOrigin;
use bevy::{
    asset::embedded_asset,
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};
use pitstop_core::ipc::Quality;

pub type GroundMaterial = ExtendedMaterial<StandardMaterial, Ground>;

/// The shader's part of the material.
#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct Ground {
    /// x and z: the render origin, wrapped to [`PERIOD`]; y: which mesh
    /// (0 terrain, 1 road, 2 paint); w: 1 to break up tiling with a second
    /// sample, 0 at Low quality.
    #[uniform(100)]
    settings: Vec4,
    #[texture(101, dimension = "2d_array")]
    #[sampler(102)]
    color: Handle<Image>,
    #[texture(103, dimension = "2d_array")]
    surface: Handle<Image>,
}

impl MaterialExtension for Ground {
    fn fragment_shader() -> ShaderRef {
        "embedded://pitstop_game/world/ground.wesl".into()
    }
}

/// Every pattern the shader lays on the ground repeats after this many
/// meters, a whole number of tiles, so it is the same whichever tile the
/// render origin moves to.
const PERIOD: f64 = 4096.0;

/// What a terrain vertex's color holds: the share of each cover.
pub fn terrain(grass: f64, soil: f64, paved: f64, asphalt: f64) -> Color {
    Color::LinearRgba(LinearRgba::new(
        grass as f32,
        soil as f32,
        paved as f32,
        asphalt as f32,
    ))
}

pub struct GroundPlugin;

impl Plugin for GroundPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "ground.wesl");
        app.add_plugins(MaterialPlugin::<GroundMaterial>::default())
            .add_systems(Startup, setup)
            .add_systems(
                PostUpdate,
                follow.after(bevy::transform::TransformSystems::Propagate),
            )
            .add_observer(swap);
    }
}

/// The ground materials of terrain, roads and paint.
#[derive(Resource)]
struct Grounds([Handle<GroundMaterial>; 3]);

fn setup(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut materials: ResMut<Assets<GroundMaterial>>,
) {
    let color = assets.load("textures/ground.color.jpg");
    let surface = assets.load("textures/ground.surface.jpg");
    let mut add = |part: f32, alpha_mode: AlphaMode| {
        materials.add(ExtendedMaterial {
            base: StandardMaterial {
                alpha_mode,
                ..default()
            },
            extension: Ground {
                settings: Vec4::new(0.0, part, 0.0, 1.0),
                color: color.clone(),
                surface: surface.clone(),
            },
        })
    };
    commands.insert_resource(Grounds([
        add(0.0, AlphaMode::Opaque),
        add(1.0, AlphaMode::Opaque),
        // Worn paint shows the road through it.
        add(2.0, AlphaMode::Blend),
    ]));
}

/// Keeps the shader's patterns fixed to the world as the render origin
/// moves, and its cost to the quality level.
fn follow(
    origin: Res<RenderOrigin>,
    graphics: Res<Graphics>,
    grounds: Option<Res<Grounds>>,
    mut materials: ResMut<Assets<GroundMaterial>>,
) {
    let Some(grounds) = grounds else {
        return;
    };
    if !origin.is_changed() && !graphics.is_changed() && !grounds.is_added() {
        return;
    }
    let wrap = |v: f64| v.rem_euclid(PERIOD) as f32;
    let second = if graphics.0 == Quality::Low { 0.0 } else { 1.0 };
    for handle in &grounds.0 {
        if let Some(mut material) = materials.get_mut(handle) {
            let s = &mut material.extension.settings;
            (s.x, s.z, s.w) = (wrap(origin.0.x), wrap(origin.0.z), second);
        }
    }
}

/// Draws the palette's ground meshes with the ground shader. The world
/// spawns them with the palette's material; this swaps it for the
/// ground's.
fn swap(
    add: On<Add<MeshMaterial3d<StandardMaterial>>>,
    added: Query<&MeshMaterial3d<StandardMaterial>>,
    palette: Option<Res<Palette>>,
    grounds: Option<Res<Grounds>>,
    mut commands: Commands,
) {
    let (Some(palette), Some(grounds)) = (palette, grounds) else {
        return;
    };
    let Ok(material) = added.get(add.entity) else {
        return;
    };
    let part = [&palette.terrain].iter().position(|&h| *h == material.0);
    if let Some(part) = part {
        commands
            .entity(add.entity)
            .remove::<MeshMaterial3d<StandardMaterial>>()
            .insert(MeshMaterial3d(grounds.0[part].clone()));
    }
}
