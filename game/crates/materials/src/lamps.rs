//! What the streetlights light (`world/lamps.rs` in the game).

use bevy::{
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};

/// A plain material that takes the streetlights' light too.
pub type Lamplit = ExtendedMaterial<StandardMaterial, UnderLamps>;

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
#[bindless(index_table(range(50..52), binding(100)))]
pub struct UnderLamps {
    #[texture(50)]
    #[sampler(51)]
    pub map: Handle<Image>,
}

impl MaterialExtension for UnderLamps {
    fn fragment_shader() -> ShaderRef {
        "embedded://pitstop_game/world/lamplit.wesl".into()
    }
}

/// The engine's plugin for [`Lamplit`].
pub fn plugin(app: &mut App) {
    app.add_plugins(MaterialPlugin::<Lamplit>::default());
}
