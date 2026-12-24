//! Trees and what else thins out before the chase view (`world/trees.rs` in the game).

use bevy::{
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};

/// What trees are drawn with: see `foliage.wesl`.
pub type TreeMaterial = ExtendedMaterial<StandardMaterial, Thin>;

/// How a tree thins out before the camera behind the car.
#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct Thin {
    /// The near plane that view is known by, how near a tree is gone, from
    /// where on it is whole, and how far off the way to the car is kept
    /// clear, m.
    #[uniform(100)]
    pub off: Vec4,
    /// Where the car is in that view and how far round it is kept clear, as
    /// slopes from straight ahead; and 1 on what is no plant.
    #[uniform(100)]
    pub car: Vec4,
    /// The streetlights' light (see `lamps`).
    #[texture(101)]
    #[sampler(102)]
    pub lamps: Option<Handle<Image>>,
}

impl MaterialExtension for Thin {
    fn fragment_shader() -> ShaderRef {
        "embedded://pitstop_game/world/foliage.wesl".into()
    }

    fn prepass_fragment_shader() -> ShaderRef {
        Self::fragment_shader()
    }
}

/// The engine's plugin for [`TreeMaterial`].
pub fn plugin(app: &mut App) {
    app.add_plugins(MaterialPlugin::<TreeMaterial>::default());
}
