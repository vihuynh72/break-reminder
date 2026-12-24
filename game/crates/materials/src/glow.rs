//! Lamps as the eye sees them lit (`world/glow.rs` in the game).

use bevy::{
    mesh::MeshVertexBufferLayoutRef,
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{
        AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError,
    },
    shader::ShaderRef,
};

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone, Default, PartialEq)]
pub struct Glow {
    /// x: how far the city's lamps are up, 0 to 1; y: how far the night sky
    /// is; z: how much of the dusk is left in it, where the sun went down.
    /// The sun's glare has its color here, and w: how much of it is haze.
    #[uniform(0)]
    pub up: Vec4,
    /// The way to the sun on the level: east and south. The glare has the
    /// way itself, and w: how wide it is, as a slope from its middle.
    #[uniform(0)]
    pub sun: Vec4,
}

impl Material for Glow {
    fn vertex_shader() -> ShaderRef {
        "embedded://pitstop_game/world/glow.wesl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "embedded://pitstop_game/world/glow.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Add
    }

    fn specialize(
        _pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        _key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

/// The engine's plugin for [`Glow`].
pub fn plugin(app: &mut App) {
    app.add_plugins(MaterialPlugin::<Glow>::default());
}
