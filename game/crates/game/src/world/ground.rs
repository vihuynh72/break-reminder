//! The ground's material: one shader (`ground.wesl`) paints the terrain,
//! the roads and walks, and the paint on them from photographed surfaces
//! (`assets/textures/ground.*.jpg`) laid in world space, with the wear,
//! patches, joints and stains of a real street worked out per pixel.
//!
//! A vertex's color and uv are not a color and a texture position but what
//! the shader needs to know, by the kind of mesh:
//! - terrain: color holds how much of it is grass, bare soil, paving and
//!   asphalt (water where they sum short of one); uv.x how dry the grass
//!   is, uv.y how much of the paving is brick rather than concrete;
//! - road: color is [`road`]'s; uv.x is the distance to the middle of the
//!   nearest drive lane on asphalt and the distance out from the asphalt or
//!   curb on gutters and walks, uv.y the distance along the street or walk;
//! - paint: color is the paint's;
//! - campus: color is [`campus`]'s; uv is meters in the frame its slabs are
//!   laid in, along and across them, or from a round plaza's middle; a
//!   bed's or lawn's uv, green, blue and alpha hold its distances to its
//!   edges ([`Paving::Bed`], [`Paving::Lawn`]).

use super::{sky::Graphics, Palette};
use crate::origin::RenderOrigin;
use bevy::{
    asset::embedded_asset,
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};
use pitstop_core::ipc::Quality;

pub type GroundMaterial = ExtendedMaterial<StandardMaterial, Ground>;

/// The shader's part of the material.
#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct Ground {
    /// x and z: the render origin, wrapped to [`PERIOD`]; y: which mesh
    /// (0 terrain, 1 road, 2 paint, 3 campus); w: 0 at Low quality, where
    /// the shader draws less (see `ground.wesl`), 1 above.
    #[uniform(100)]
    settings: Vec4,
    #[texture(101, dimension = "2d_array")]
    #[sampler(102)]
    color: Handle<Image>,
    #[texture(103, dimension = "2d_array")]
    surface: Handle<Image>,
    /// The streetlights' light (see `lamps`).
    #[texture(104)]
    #[sampler(105)]
    lamps: Handle<Image>,
}

impl MaterialExtension for Ground {
    fn fragment_shader() -> ShaderRef {
        "embedded://pitstop_game/world/ground.wesl".into()
    }
}

/// Every pattern the shader lays on the ground repeats after this many
/// meters, a whole number of tiles, so it is the same whichever tile the
/// render origin moves to.
const PERIOD: f64 = 4096.0;

/// What a road mesh's vertex color holds, in red the surface and two flags:
/// on asphalt and gutters which of the street's ends traffic stops at (1
/// its start, 2 its end), on curbs and walks 1 round a corner; in green how
/// worn it is (0 to 1); in blue the street's length; in alpha, on asphalt
/// how far right of the street's middle the vertex lies, on curbs the
/// height of the road beside it.
pub fn road(surface: Surface, flags: u32, age: f64, length: f64, alpha: f64) -> Color {
    Color::LinearRgba(LinearRgba::new(
        (surface as u32 * 4 + flags) as f32,
        age as f32,
        length as f32,
        alpha as f32,
    ))
}

/// The surfaces of a road mesh. The numbers are the shader's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Surface {
    Asphalt = 0,
    /// The concrete strip between the asphalt and the curb; uv.x runs
    /// across it from the asphalt.
    Gutter = 1,
    /// The faces of curbs and of the walks' backs; uv.y runs along them.
    Curb = 2,
    /// The top of a walk; uv.x runs across it from the curb.
    Walk = 3,
    /// The planting strip between the curb and the walk.
    Strip = 4,
    /// A bridge deck's sides and underside; uv.y runs along it.
    Deck = 5,
    /// A track's bed, uv.x running across it from its middle; the flag is 1
    /// where it is set into a street.
    Track = 6,
    /// Asphalt with no pipes below it: no covers, no cuts, no tarred cracks.
    Freeway = 7,
    /// The galvanized steel of a guard rail; uv.y runs along it.
    Rail = 8,
}

/// What a campus vertex's color holds: in red the surface, in green and
/// blue its slabs' length and width in meters (0 for none), in alpha a
/// number of its own that varies its slabs' tones.
pub fn campus(surface: Paving, [length, width]: [f64; 2], seed: f64) -> Color {
    Color::LinearRgba(LinearRgba::new(
        surface as u32 as f32,
        length as f32,
        width as f32,
        seed as f32,
    ))
}

/// The surfaces of the campus's ground. The numbers are the shader's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Paving {
    /// Concrete, poured in slabs with tooled joints between if they have a
    /// size.
    Concrete = 0,
    /// Concrete pavers in running bond, as long as the slabs; the
    /// photograph they are drawn from sets the courses' width.
    Pavers = 1,
    /// Clay brick as pavers are.
    Brick = 2,
    Asphalt = 3,
    /// Mown lawn, striped along the campus's grid, inside a concrete mow
    /// curb where it meets paving: its corners carry their distances to
    /// those edges as a bed's do.
    Lawn = 4,
    /// A planting bed: low leafy groundcover inside a margin of mulch. Its
    /// corners carry, in place of a frame and slabs, their distances to the
    /// bed's edges near them (`campus/margin.rs`).
    Bed = 5,
    /// A sports court's colored acrylic.
    Court = 6,
    Water = 7,
    /// Pavers in rings round a plaza's middle: the slabs' length is a
    /// ring's width, their width a paver's length round it.
    Rings = 8,
    /// A sand court's raked sand.
    Sand = 9,
    /// Courts and pitches with their lines: the slabs' frame from the
    /// middle along the length, the slabs' size half the length and width.
    Tennis = 10,
    Basketball = 11,
    Soccer = 12,
    /// American football.
    Football = 13,
    /// A car park, its stalls in rows along its frame's length on the side
    /// the frame starts from.
    Lot = 14,
    /// A tree well of bark mulch in a concrete curb, square in its frame
    /// round the trunk at its origin, the slabs' length its side; one
    /// covered by an iron grate; and one of decomposed granite.
    Well = 15,
    Grate = 16,
    /// Ball diamonds, laid from home plate toward center field, the
    /// slabs' length the base path.
    Baseball = 17,
    Softball = 18,
    /// A tennis complex's green acrylic round its courts.
    Surround = 19,
    Granite = 20,
    /// A bank too steep to mow: clumps of shrubs and groundcover in bark
    /// mulch.
    Bank = 21,
}

/// What a terrain vertex's color holds: the share of each cover.
pub fn terrain(grass: f64, soil: f64, paved: f64, asphalt: f64) -> Color {
    Color::LinearRgba(LinearRgba::new(
        grass as f32,
        soil as f32,
        paved as f32,
        asphalt as f32,
    ))
}

pub struct GroundPlugin;

impl Plugin for GroundPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "ground.wesl");
        app.add_plugins(MaterialPlugin::<GroundMaterial>::default())
            .add_systems(Startup, setup)
            .add_systems(
                PostUpdate,
                follow.after(bevy::transform::TransformSystems::Propagate),
            )
            .add_observer(swap);
    }
}

/// The ground materials of terrain, roads, paint and the campus.
#[derive(Resource)]
struct Grounds([Handle<GroundMaterial>; 4]);

fn setup(
    mut commands: Commands,
    assets: Res<AssetServer>,
    lamps: Res<super::lamps::LampMap>,
    mut materials: ResMut<Assets<GroundMaterial>>,
) {
    let color = assets.load("textures/ground.color.jpg");
    let surface = assets.load("textures/ground.surface.jpg");
    let mut add = |part: f32, alpha_mode: AlphaMode| {
        materials.add(ExtendedMaterial {
            base: StandardMaterial {
                alpha_mode,
                ..default()
            },
            extension: Ground {
                settings: Vec4::new(0.0, part, 0.0, 1.0),
                color: color.clone(),
                surface: surface.clone(),
                lamps: lamps.image.clone(),
            },
        })
    };
    commands.insert_resource(Grounds([
        add(0.0, AlphaMode::Opaque),
        add(1.0, AlphaMode::Opaque),
        // Worn paint shows the road through it.
        add(2.0, AlphaMode::Blend),
        add(3.0, AlphaMode::Opaque),
    ]));
}

/// Keeps the shader's patterns fixed to the world as the render origin
/// moves, and its cost to the quality level.
fn follow(
    origin: Res<RenderOrigin>,
    graphics: Res<Graphics>,
    grounds: Option<Res<Grounds>>,
    mut materials: ResMut<Assets<GroundMaterial>>,
) {
    let Some(grounds) = grounds else {
        return;
    };
    if !origin.is_changed() && !graphics.is_changed() && !grounds.is_added() {
        return;
    }
    let wrap = |v: f64| v.rem_euclid(PERIOD) as f32;
    let level = if graphics.0 == Quality::Low { 0.0 } else { 1.0 };
    for handle in &grounds.0 {
        if let Some(mut material) = materials.get_mut(handle) {
            let s = &mut material.extension.settings;
            (s.x, s.z, s.w) = (wrap(origin.0.x), wrap(origin.0.z), level);
        }
    }
}

/// Draws the palette's ground, road and paint meshes with the ground
/// shader. The world spawns them with the palette's materials; this swaps
/// those for the ground's.
fn swap(
    add: On<Add<MeshMaterial3d<StandardMaterial>>>,
    added: Query<&MeshMaterial3d<StandardMaterial>>,
    palette: Option<Res<Palette>>,
    grounds: Option<Res<Grounds>>,
    mut commands: Commands,
) {
    let (Some(palette), Some(grounds)) = (palette, grounds) else {
        return;
    };
    let Ok(material) = added.get(add.entity) else {
        return;
    };
    let part = [
        &palette.terrain,
        &palette.road,
        &palette.marking,
        &palette.campus,
    ]
    .iter()
    .position(|&h| *h == material.0);
    if let Some(part) = part {
        commands
            .entity(add.entity)
            .remove::<MeshMaterial3d<StandardMaterial>>()
            .insert(MeshMaterial3d(grounds.0[part].clone()));
    }
}

#[cfg(test)]
mod tests {
    use super::Surface;

    #[test]
    fn the_shader_numbers_road_surfaces_the_same() {
        let shader = include_str!("ground.wesl");
        for (name, surface) in [
            ("ASPHALT", Surface::Asphalt),
            ("GUTTER", Surface::Gutter),
            ("CURB", Surface::Curb),
            ("WALK", Surface::Walk),
            ("STRIP", Surface::Strip),
            ("DECK", Surface::Deck),
            ("TRACK", Surface::Track),
            ("FREEWAY", Surface::Freeway),
        ] {
            let line = format!("const S_{name}: u32 = {}u;", surface as u32);
            assert!(shader.contains(&line), "the shader lacks `{line}`");
        }
    }
}
