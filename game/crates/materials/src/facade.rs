//! Buildings (`world/facade.rs` in the game).

use bevy::{
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};

pub type FacadeMaterial = ExtendedMaterial<StandardMaterial, Facade>;

/// The facade shader's part of the material; but for this, everything it
/// needs comes from the vertices.
#[derive(Asset, AsBindGroup, Reflect, Debug, Clone, Default)]
pub struct Facade {
    /// x and z: the render origin, so rooms behind glass keep their place
    /// in the world; y: how far off, in meters, rooms are drawn behind
    /// landmarks' glass at the quality level. Past that the glass shows
    /// the average light of its rooms, which costs no more than paint.
    #[uniform(100)]
    pub settings: Vec4,
    /// What the game's `lit` says of the hour.
    #[uniform(101)]
    pub lit: Vec4,
    /// The streetlights' light (see `lamps`).
    #[texture(102)]
    #[sampler(103)]
    pub lamps: Handle<Image>,
}

impl MaterialExtension for Facade {
    fn fragment_shader() -> ShaderRef {
        "embedded://pitstop_game/world/facade.wesl".into()
    }
}

/// The engine's plugin for [`FacadeMaterial`].
pub fn plugin(app: &mut App) {
    app.add_plugins(MaterialPlugin::<FacadeMaterial>::default());
}
