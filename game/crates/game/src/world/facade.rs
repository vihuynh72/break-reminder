//! Facade materials for buildings: windows, ground floors and parapets.
//!
//! One shader (`facade.wesl`) paints every wall and roof from numbers the
//! mesh carries on its vertices, so windows are laid out in meters and line
//! up with floors whatever shape the wall has. A vertex's color is not a
//! color but a [`tag`].

use super::{sky::Graphics, Palette};
use crate::clock::Daytime;
use crate::origin::RenderOrigin;
use bevy::{
    asset::embedded_asset,
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};
use pitstop_core::ipc::Quality;
pub use pitstop_landmarks::facade::*;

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
    settings: Vec4,
    /// What [`lit`] says of the hour.
    #[uniform(101)]
    lit: Vec4,
    /// The streetlights' light (see `lamps`).
    #[texture(102)]
    #[sampler(103)]
    lamps: Handle<Image>,
}

/// The share of homes, of offices and of shops with their lights on, by the
/// hour, straight between.
const IN_USE: [(f32, [f32; 3]); 9] = [
    (0.0, [0.15, 0.08, 0.20]),
    (5.0, [0.06, 0.08, 0.20]),
    (7.0, [0.40, 0.35, 0.60]),
    (9.0, [0.25, 0.90, 1.00]),
    (16.0, [0.25, 0.90, 1.00]),
    (18.5, [0.60, 0.45, 1.00]),
    (20.0, [0.65, 0.22, 0.95]),
    (22.0, [0.50, 0.12, 0.45]),
    (24.0, [0.15, 0.08, 0.20]),
];

/// The share of homes, offices and shops lit, and how dark it is outside, 0
/// by day, when no lamp shows from the street, to 1. In steps, as each
/// change has every building on screen looked over again.
fn lit(daytime: &Daytime) -> Vec4 {
    let dark = daytime.lamps();
    if dark == 0.0 {
        return Vec4::ZERO;
    }
    let next = IN_USE.partition_point(|&(hour, _)| hour <= daytime.hour);
    let next = next.min(IN_USE.len() - 1);
    let ((from, a), (to, b)) = (IN_USE[next - 1], IN_USE[next]);
    let share = Vec3::from(a).lerp(Vec3::from(b), (daytime.hour - from) / (to - from));
    (share.extend(dark) * 64.0).round() / 64.0
}

impl MaterialExtension for Facade {
    fn fragment_shader() -> ShaderRef {
        "embedded://pitstop_game/world/facade.wesl".into()
    }
}

/// Draws building meshes with the facade shader. The world spawns them with
/// the palette's building material; this swaps that for the facade.
pub struct FacadePlugin;

impl Plugin for FacadePlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "facade.wesl");
        app.add_plugins(MaterialPlugin::<FacadeMaterial>::default())
            .add_systems(Startup, setup)
            .add_systems(
                PostUpdate,
                follow.after(bevy::transform::TransformSystems::Propagate),
            )
            .add_observer(swap);
    }
}

#[derive(Resource)]
struct Facades(Handle<FacadeMaterial>);

fn setup(
    mut commands: Commands,
    lamps: Res<super::lamps::LampMap>,
    mut materials: ResMut<Assets<FacadeMaterial>>,
) {
    commands.insert_resource(Facades(materials.add(ExtendedMaterial {
        base: StandardMaterial::default(),
        extension: Facade {
            lamps: lamps.image.clone(),
            ..default()
        },
    })));
}

/// How far off rooms behind landmarks' glass are drawn, m: at Low only
/// along the walks beside them.
fn reach(quality: Quality) -> f32 {
    match quality {
        Quality::Low => 30.0,
        Quality::Medium => 80.0,
        Quality::High => 250.0,
    }
}

/// Keeps the shader's rooms fixed to the world as the render origin moves,
/// their reach to the quality level, and their lamps to the hour.
fn follow(
    origin: Res<RenderOrigin>,
    graphics: Res<Graphics>,
    daytime: Res<Daytime>,
    mut shown: Local<Vec4>,
    facades: Option<Res<Facades>>,
    mut materials: ResMut<Assets<FacadeMaterial>>,
) {
    let Some(facades) = facades else {
        return;
    };
    let lit = lit(&daytime);
    if !origin.is_changed() && !graphics.is_changed() && !facades.is_added() && *shown == lit {
        return;
    }
    *shown = lit;
    if let Some(mut material) = materials.get_mut(&facades.0) {
        // Tile corners: whole meters, kept exactly by 32 bits.
        let o = origin.0.as_vec3();
        material.extension.settings = Vec4::new(o.x, reach(graphics.0), o.z, 0.0);
        material.extension.lit = lit;
    }
}

fn swap(
    add: On<Add<MeshMaterial3d<StandardMaterial>>>,
    added: Query<&MeshMaterial3d<StandardMaterial>>,
    palette: Option<Res<Palette>>,
    facades: Option<Res<Facades>>,
    mut commands: Commands,
) {
    let (Some(palette), Some(facades)) = (palette, facades) else {
        return;
    };
    if added.get(add.entity).is_ok_and(|m| m.0 == palette.building) {
        commands
            .entity(add.entity)
            .remove::<MeshMaterial3d<StandardMaterial>>()
            .insert(MeshMaterial3d(facades.0.clone()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_light_up_after_sunset_by_use_and_hour() {
        let at = |hour, height| {
            lit(&Daytime {
                hour,
                sun: Vec3::Y,
                height,
            })
        };
        assert_eq!(at(14.0, 23.0), Vec4::ZERO);
        // Shops are all up in the evening while offices empty, and by the
        // end of the day most of every kind is dark.
        let (evening, late) = (at(18.5, -19.0), at(23.9, -70.0));
        assert!(evening.z > evening.x && evening.x > evening.y, "{evening}");
        assert!(late.xyz().cmplt(evening.xyz()).all(), "{late}");
        for tenth in 0..240 {
            let share = at(tenth as f32 / 10.0, -10.0);
            assert!(share.min_element() > 0.0 && share.max_element() <= 1.0);
        }
    }
}
