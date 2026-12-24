//! The hills on the horizon (`world/horizon.rs` in the game).

use bevy::{
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};

pub type HillsMaterial = ExtendedMaterial<StandardMaterial, Hills>;

/// The shader's part of the material: the land's relief and woods.
#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct Hills {
    #[texture(100)]
    #[sampler(101)]
    pub relief: Handle<Image>,
}

impl MaterialExtension for Hills {
    fn fragment_shader() -> ShaderRef {
        "embedded://pitstop_game/world/horizon.wesl".into()
    }
}

/// The engine's plugin for [`HillsMaterial`].
pub fn plugin(app: &mut App) {
    app.add_plugins(MaterialPlugin::<HillsMaterial>::default());
}
