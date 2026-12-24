//! Traffic and parked cars (`traffic_view/finish.rs` in the game).

use bevy::{
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::{AsBindGroup, ShaderType},
    shader::ShaderRef,
};

/// How long the shader's tables are.
pub const PAINTS: usize = 16;
pub const PLANS: usize = 40;

pub type CarMaterial = ExtendedMaterial<StandardMaterial, Finish>;

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct Finish {
    #[uniform(100)]
    pub looks: Looks,
    /// The streetlights' light (see `lamps`).
    #[texture(50)]
    #[sampler(51)]
    pub lamps: Handle<Image>,
}

/// The shader's tables: each paint's color, linear, with its share of
/// flake, and each body's cabin and gaps (see `body::plan` there).
#[derive(ShaderType, Reflect, Debug, Clone)]
pub struct Looks {
    pub paints: [Vec4; PAINTS],
    pub plans: [Vec4; PLANS],
}

impl MaterialExtension for Finish {
    fn fragment_shader() -> ShaderRef {
        "embedded://pitstop_game/traffic_view/finish.wesl".into()
    }
}

/// The engine's plugin for [`CarMaterial`].
pub fn plugin(app: &mut App) {
    app.add_plugins(MaterialPlugin::<CarMaterial>::default());
}
