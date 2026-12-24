//! The ground (`world/ground.rs` in the game).

use bevy::{
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};

pub type GroundMaterial = ExtendedMaterial<StandardMaterial, Ground>;

/// The shader's part of the material.
#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct Ground {
    /// x and z: the render origin, wrapped to `PERIOD`; y: which mesh
    /// (0 terrain, 1 road, 2 paint, 3 campus); w: 0 at Low quality, where
    /// the shader draws less (see `ground.wesl`), 1 above.
    #[uniform(100)]
    pub settings: Vec4,
    #[texture(101, dimension = "2d_array")]
    #[sampler(102)]
    pub color: Handle<Image>,
    #[texture(103, dimension = "2d_array")]
    pub surface: Handle<Image>,
    /// The streetlights' light (see `lamps`).
    #[texture(104)]
    #[sampler(105)]
    pub lamps: Handle<Image>,
}

impl MaterialExtension for Ground {
    fn fragment_shader() -> ShaderRef {
        "embedded://pitstop_game/world/ground.wesl".into()
    }
}

/// The engine's plugin for [`GroundMaterial`].
pub fn plugin(app: &mut App) {
    app.add_plugins(MaterialPlugin::<GroundMaterial>::default());
}
