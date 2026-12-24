//! Marks, smoke, dust and sparks (`effects` in the game).

use bevy::{
    mesh::MeshVertexBufferLayoutRef,
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{
        AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError,
    },
    shader::ShaderRef,
};

/// The one material: what each quad is stands in its corners.
#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct Effect {
    /// The way from the mesh's frame into the player's car's: x right, y up,
    /// z back from its middle on the ground.
    #[uniform(0)]
    pub car: Mat4,
    /// Half the car's width, its height and half its length, m, and how
    /// bright its tail lamps are.
    #[uniform(0)]
    pub body: Vec4,
    #[texture(1)]
    #[sampler(2)]
    pub grain: Handle<Image>,
    /// The streetlights' light (see `lamps`).
    #[texture(3)]
    #[sampler(4)]
    pub lamps: Handle<Image>,
    /// How much later it is drawn than what else is seen through, m: lane
    /// paint and glass are sorted by their middles, which may be anywhere.
    pub after: f32,
}

impl Material for Effect {
    fn vertex_shader() -> ShaderRef {
        "embedded://pitstop_game/effects/effects.wesl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "embedded://pitstop_game/effects/effects.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Premultiplied
    }

    fn depth_bias(&self) -> f32 {
        self.after
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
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

/// The engine's plugin for [`Effect`].
pub fn plugin(app: &mut App) {
    app.add_plugins(MaterialPlugin::<Effect>::default());
}
