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
    /// The trim of a wall, such as a cornice: lighter than brick, a shade
    /// off stucco and concrete.
    Trim,
    /// One color as it looks, sRGB `0xRRGGBB`, with a roughness and a
    /// metalness from 0 to 1, for shapes made by hand, laid on in a
    /// `pattern`. The kind and hash are not used.
    Paint {
        rgb: u32,
        rough: f32,
        metal: f32,
        pattern: Pattern,
    },
}

/// How a painted surface is worked. The numbers are the shader's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pattern {
    Flat = 5,
    /// Horizontal blades with dark glass between; uv.y in meters up.
    Slats = 6,
    /// Clay tile in barrel courses; uv in meters along the eaves and up
    /// the slope, as on pitched roofs.
    Tile = 7,
    /// Stucco or render, mottled and grained; uv.x in 3 m bays, uv.y in
    /// meters up, as walls have them.
    Stucco = 8,
    /// Woven awning canvas; uv in meters along and down it.
    Canvas = 9,
    /// Canvas striped with white every 0.3 m along it.
    Stripes = 10,
    /// Brick in running bond; uv in meters across and up.
    Brick = 12,
    /// Solar panels' cells; uv in meters.
    Solar = 13,
}

/// The vertex color that tells the shader about a surface of a building of
/// `kind` (numbered as in the shader) with an 8-bit `hash`.
pub fn tag(kind: u32, hash: u32, surface: Surface) -> Color {
    let id = (kind * 256 + (hash & 255)) as f32;
    let (r, g, b, a) = match surface {
        Surface::Wall { floor, ground, top } => (id, floor, ground, top),
        Surface::Roof => (id, -1.0, 0.0, 0.0),
        Surface::Deck => (id, -2.0, 0.0, 0.0),
        Surface::Plain => (id, -3.0, 0.0, 0.0),
        Surface::Unit => (id, -4.0, 0.0, 0.0),
        Surface::Trim => (id, -11.0, 0.0, 0.0),
        Surface::Paint {
            rgb,
            rough,
            metal,
            pattern,
        } => {
            // Six bits a channel: small enough a number to survive
            // interpolation across a triangle.
            let six = |shift: u32| (rgb >> shift & 255) >> 2;
            let packed = six(16) << 12 | six(8) << 6 | six(0);
            (packed as f32, -(pattern as i32 as f32), rough, metal)
        }
    };
    // Linear, so the mesh keeps the numbers as they are.
    Color::LinearRgba(LinearRgba::new(r, g, b, a))
}

/// A wall's tag with the width of its bays, in eighths of a meter beside
/// the building's number: small enough to survive interpolation across a
/// triangle. Tags of other surfaces come back as they are.
pub fn with_bay(color: Color, bay: f64) -> Color {
    let mut c = color.to_linear();
    if c.green >= 0.0 {
        let id = c.red.round() as u32 % 4096;
        let eighths = (bay * 8.0).round().clamp(1.0, 127.0) as u32;
        c.red = (id + 4096 * eighths) as f32;
    }
    Color::LinearRgba(c)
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
        let paint = Surface::Paint {
            rgb: 0xFF8040,
            rough: 0.5,
            metal: 0.25,
            pattern: Pattern::Slats,
        };
        let c = tag(0, 0, paint).to_linear().to_f32_array();
        assert_eq!(c, [(63 * 4096 + 32 * 64 + 16) as f32, -6.0, 0.5, 0.25]);
        let wall = Surface::Wall {
            floor: 3.5,
            ground: 4.5,
            top: 40.0,
        };
        let bayed = with_bay(tag(5, 300, wall), 3.3).to_linear();
        assert_eq!(bayed.red, (5 * 256 + 44 + 4096 * 26) as f32);
        assert_eq!(
            with_bay(tag(0, 1, Surface::Unit), 3.3),
            tag(0, 1, Surface::Unit)
        );
    }
}
