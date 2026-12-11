//! Facade materials for buildings: windows, ground floors and parapets.
//!
//! One shader (`facade.wesl`) paints every wall and roof from numbers the
//! mesh carries on its vertices, so windows are laid out in meters and line
//! up with floors whatever shape the wall has. A vertex's color is not a
//! color: it holds the building's kind and hash, then either its floor
//! heights or the kind of surface (see [`Surface`]).

use super::Palette;
use bevy::{
    asset::embedded_asset,
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};

pub type FacadeMaterial = ExtendedMaterial<StandardMaterial, Facade>;

/// The facade shader's part of the material; everything it needs comes from
/// the vertices.
#[derive(Asset, AsBindGroup, Reflect, Debug, Clone, Default)]
pub struct Facade {}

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
            .add_observer(swap);
    }
}

#[derive(Resource)]
struct Facades(Handle<FacadeMaterial>);

fn setup(mut commands: Commands, mut materials: ResMut<Assets<FacadeMaterial>>) {
    commands.insert_resource(Facades(materials.add(ExtendedMaterial {
        base: StandardMaterial::default(),
        extension: Facade {},
    })));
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

/// What a surface is, for the shader.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Surface {
    /// A wall with windows. Floors are `floor` meters apart above a ground
    /// floor `ground` meters tall; windows stop `top` meters above the
    /// ground floor's floor, where the cornice or the gable starts.
    Wall { floor: f32, ground: f32, top: f32 },
    /// A pitched roof; uv runs along the eaves and up the slope, in meters.
    Roof,
    /// A flat roof; uv in meters.
    Deck,
    /// Bare wall without windows, such as the inside of a parapet.
    Plain,
    /// A rooftop unit.
    Unit,
}

/// The vertex color that tells the shader about a surface of a building of
/// `kind` (numbered as in the shader) with an 8-bit `hash`.
pub fn tag(kind: u32, hash: u32, surface: Surface) -> Color {
    let id = (kind * 256 + (hash & 255)) as f32;
    let (g, b, a) = match surface {
        Surface::Wall { floor, ground, top } => (floor, ground, top),
        Surface::Roof => (-1.0, 0.0, 0.0),
        Surface::Deck => (-2.0, 0.0, 0.0),
        Surface::Plain => (-3.0, 0.0, 0.0),
        Surface::Unit => (-4.0, 0.0, 0.0),
    };
    // Linear, so the mesh keeps the numbers as they are.
    Color::LinearRgba(LinearRgba::new(id, g, b, a))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tags_survive_the_mesh() {
        let c = tag(
            5,
            300,
            Surface::Wall {
                floor: 3.5,
                ground: 4.5,
                top: 40.0,
            },
        )
        .to_linear()
        .to_f32_array();
        assert_eq!(c, [5.0 * 256.0 + 44.0, 3.5, 4.5, 40.0]);
        assert_eq!(tag(0, 1, Surface::Unit).to_linear().green, -4.0);
    }
}
