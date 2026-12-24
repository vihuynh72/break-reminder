//! Facade materials for buildings: windows, ground floors and parapets.
//!
//! One shader (`facade.wesl`) paints every wall and roof from numbers the
//! mesh carries on its vertices, so windows are laid out in meters and line
//! up with floors whatever shape the wall has. A vertex's color is not a
//! color: it holds the building's kind and hash, then either its floor
//! heights or the kind of surface (see [`Surface`]).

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

/// What a surface is, for the shader.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Surface {
    /// A wall with windows. Floors are `floor` meters apart above a ground
    /// floor `ground` meters tall; windows stop `top` meters above the
    /// ground floor's floor, where the cornice or the gable starts. See
    /// [`ordinary`] for how they are laid out.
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
    /// Precast or stone panels of a color, sRGB `0xRRGGBB`, `size` =
    /// [width, height] m (to 5 cm, up to 51 m), with joints both ways
    /// `joint` m wide (to the millimeter, up to a meter) and `tone` (0 to
    /// 1) darker; uv.x in 3 m bays and uv.y in meters up, as walls have
    /// them. The kind and hash are not used.
    Panels {
        rgb: u32,
        size: [f32; 2],
        joint: f32,
        tone: f32,
    },
    /// The ink of a thin stroke, sRGB `0xRRGGBB`, with a roughness and a
    /// metalness from 0 to 1 (to a hundredth), that fades into `under`,
    /// the color of the surface the stroke lies on, as the stroke narrows
    /// on screen: uv.v runs from -1 to 1 across the stroke. The kind and
    /// hash are not used.
    Ink {
        rgb: u32,
        under: u32,
        rough: f32,
        metal: f32,
    },
    /// Glass of a color, sRGB `0xRRGGBB`, with a `room` behind it on each
    /// floor: floors `floor` m apart over a ground floor `ground` m tall,
    /// up from the uv's v. The kind and hash are not used.
    Glass {
        room: Room,
        tint: u32,
        floor: f32,
        ground: f32,
    },
}

/// What stands behind glass, each room as wide and deep as the shader
/// makes its kind. The numbers are the shader's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Room {
    /// Bedrooms and studies, curtains drawn in some.
    Residence = 0,
    /// Desks under panel lights, blinds down in some.
    Office = 1,
    /// Shelves of goods under bright lights.
    Shop = 2,
    /// An open floor with a desk in some, and a far wall of wood or stone.
    Lobby = 3,
    /// Rows of desks facing a board under strip lights, and some offices.
    Classroom = 5,
    /// Black benches, cabinets and fume hoods.
    Lab = 6,
    /// Ranges of shelving full of books.
    Stacks = 7,
    /// Tables, a counter and a menu board under pendant lights.
    Dining = 8,
    /// A court with a wood floor and a backboard under high lights.
    Gym = 9,
    /// Flights, landings and a rail.
    Stair = 10,
    /// A plain dark room.
    Service = 11,
    /// Rows of exercise machines facing the glass on a dark rubber floor,
    /// screens high on the far wall.
    Fitness = 12,
}

/// A landmark's own render under a wall's windows, where the palettes have
/// not got its color. The numbers are the shader's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Render {
    /// Cream, as Campus Village's bays and top floors.
    Cream = 1,
    /// Dusty rose, as Campus Village's walls between them.
    Rose = 2,
    /// Terracotta red, as Campus Village 2's ends.
    Terracotta = 3,
}

/// The tag of an ordinary building's wall, which the shader lays out by what
/// the building is and how tall, with a base, a middle and a top. Without it
/// a wall keeps the plain windows landmarks were made with.
pub fn ordinary(color: Color) -> Color {
    let mut c = color.to_linear();
    c.alpha = -c.alpha;
    Color::LinearRgba(c)
}

/// An [`ordinary`] wall's tag with how many bays its facade has, so the
/// shader knows its ends: in the ground floor's height, times `COUNT` meters.
/// Tags of other surfaces come back as they are.
pub fn with_count(color: Color, bays: f64) -> Color {
    let mut c = color.to_linear();
    if c.green >= 0.0 && c.alpha < 0.0 && c.blue < COUNT {
        c.blue += COUNT * bays.round().clamp(0.0, 99.0) as f32;
    }
    Color::LinearRgba(c)
}

/// The shader's.
const COUNT: f32 = 64.0;

/// The bit a wall's render starts at in its number, over the bay's.
const RENDER: u32 = 20;

/// A wall's or plain wall's tag drawn over `render` instead of its kind's
/// palette.
pub fn with_render(color: Color, render: Render) -> Color {
    let mut c = color.to_linear();
    c.red += ((render as u32) << RENDER) as f32;
    Color::LinearRgba(c)
}

/// The building kind the shader reads a wall's number as glass by.
const GLASS: u32 = 15;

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
    /// Precast or stone panels with joints both ways; see
    /// [`Surface::Panels`].
    Panels = 14,
    /// Ink of thin strokes that fades into the surface under it; see
    /// [`Surface::Ink`].
    Ink = 15,
    /// Flat by day, and a shop's sign, lit from within, after dark.
    Sign = 16,
}

/// The vertex color that tells the shader about a surface of a building of
/// `kind` (numbered as in the shader) with an 8-bit `hash`.
pub fn tag(kind: u32, hash: u32, surface: Surface) -> Color {
    let id = (kind * 256 + (hash & 255)) as f32;
    // Six bits a channel: small enough a number to survive interpolation
    // across a triangle.
    let packed = |rgb: u32| {
        let six = |shift: u32| (rgb >> shift & 255) >> 2;
        (six(16) << 12 | six(8) << 6 | six(0)) as f32
    };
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
        } => (packed(rgb), -(pattern as i32 as f32), rough, metal),
        // Each pair of sizes in one number, ten bits apiece.
        Surface::Panels {
            rgb,
            size: [width, height],
            joint,
            tone,
        } => {
            let ten = |x: f32| x.round().clamp(1.0, 1023.0);
            (
                packed(rgb),
                -(Pattern::Panels as i32 as f32),
                ten(width * 20.0) + 1024.0 * ten(height * 20.0),
                ten(joint * 1000.0) + 1024.0 * (tone * 100.0).round().clamp(0.0, 100.0),
            )
        }
        // Roughness and metalness in hundredths, ten bits apiece.
        Surface::Ink {
            rgb,
            under,
            rough,
            metal,
        } => (
            packed(rgb),
            -(Pattern::Ink as i32 as f32),
            packed(under),
            (rough * 100.0).round().clamp(0.0, 100.0)
                + 1024.0 * (metal * 100.0).round().clamp(0.0, 100.0),
        ),
        // A wall's numbers, with the tint where its top would be.
        Surface::Glass {
            room,
            tint,
            floor,
            ground,
        } => (
            (GLASS * 256 + room as u32) as f32,
            floor,
            ground,
            packed(tint),
        ),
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
        let number = c.red.round() as u32;
        let render = number >> RENDER << RENDER;
        let eighths = (bay * 8.0).round().clamp(1.0, 127.0) as u32;
        c.red = (render + number % 4096 + 4096 * eighths) as f32;
    }
    Color::LinearRgba(c)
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
        // An ordinary building's top is below zero, its other numbers as before.
        let laid_out = ordinary(with_bay(tag(5, 300, wall), 3.3)).to_linear();
        assert_eq!((laid_out.red, laid_out.alpha), (bayed.red, -40.0));
        // With its bays counted, both they and the ground floor come back.
        let counted = with_count(ordinary(tag(5, 300, wall)), 12.0).to_linear();
        assert_eq!((counted.blue / COUNT).floor(), 12.0);
        assert_eq!(counted.blue - 12.0 * COUNT, 4.5);
        assert_eq!(with_count(tag(5, 300, wall), 12.0), tag(5, 300, wall));
        // A render rides over the bay, which keeps it, all exact in a float.
        let rendered = with_bay(with_render(tag(5, 300, wall), Render::Rose), 3.3);
        let red = rendered.to_linear().red;
        assert_eq!(red, (2 * (1 << 20) + 5 * 256 + 44 + 4096 * 26) as f32);
        assert_eq!(red as u32 >> RENDER, Render::Rose as u32);
        assert!(
            with_bay(with_render(tag(15, 255, wall), Render::Rose), 15.9)
                .to_linear()
                .red
                < (1 << 24) as f32
        );
        assert_eq!(
            with_bay(tag(0, 1, Surface::Unit), 3.3),
            tag(0, 1, Surface::Unit)
        );
        let glass = Surface::Glass {
            room: Room::Stacks,
            tint: 0xFF8040,
            floor: 4.5,
            ground: 6.0,
        };
        let c = with_bay(tag(0, 0, glass), 3.0).to_linear().to_f32_array();
        let packed = (63 * 4096 + 32 * 64 + 16) as f32;
        assert_eq!(c, [(15 * 256 + 7 + 4096 * 24) as f32, 4.5, 6.0, packed]);
    }
}
