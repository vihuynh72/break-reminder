//! What traffic and parked cars are drawn in: one material and one shader
//! (`finish.wesl`) for paint, glass, trim, lamps and wheels alike, so a car
//! is one mesh and any number of them is one batch. What their smooth surfaces
//! give back is the same as on the player's car (`shine.wesl`). A vertex says what its
//! surface is (see [`body::Surface`]); what differs from car to car is in
//! its mesh's tag: its paint, a number of its own, the lamps that are lit
//! and how fast its wheels turn.

use super::body::{self, Style, PAINTS};
use crate::firsts::{nothing_to_hide, AddSample, Sample};
use crate::world::parked::CarKit;
use bevy::{
    asset::embedded_asset,
    camera::visibility::VisibilityRange,
    mesh::MeshTag,
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::{AsBindGroup, ShaderType},
    shader::{load_shader_library, ShaderRef},
};

pub type CarMaterial = ExtendedMaterial<StandardMaterial, Finish>;

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct Finish {
    #[uniform(100)]
    looks: Looks,
    /// The streetlights' light (see `lamps`).
    #[texture(50)]
    #[sampler(51)]
    lamps: Handle<Image>,
}

/// The shader's tables: each paint's color, linear, with its share of
/// flake, and each body's cabin and gaps (see [`body::plan`]).
#[derive(ShaderType, Reflect, Debug, Clone)]
struct Looks {
    paints: [Vec4; PAINTS.len()],
    plans: [Vec4; 4 * Style::ALL.len()],
}

impl MaterialExtension for Finish {
    fn fragment_shader() -> ShaderRef {
        "embedded://pitstop_game/traffic_view/finish.wesl".into()
    }
}

/// The material every car is drawn in, under the streetlights of `lamps`.
pub fn material(lamps: Handle<Image>) -> CarMaterial {
    let plans: Vec<Vec4> = Style::ALL.into_iter().flat_map(body::plan).collect();
    ExtendedMaterial {
        // The shader sets the rest; the coat is given here for the engine to
        // light it at all.
        base: StandardMaterial {
            clearcoat: 1.0,
            clearcoat_perceptual_roughness: 0.04,
            ..default()
        },
        extension: Finish {
            looks: Looks {
                paints: PAINTS.map(|(_, [r, g, b], flake)| {
                    Color::srgb(r, g, b).to_linear().to_vec4().with_w(flake)
                }),
                plans: std::array::from_fn(|k| plans[k]),
            },
            lamps,
        },
    }
}

/// A car's tag, all lamps out: its paint, and its own number, which picks
/// its wheels and letters its plates.
pub fn tag(paint: usize, own: u32) -> u32 {
    paint as u32 | (own & 0xffff) << 16
}

/// Someone sits at the wheel.
pub const DRIVEN: u32 = 1 << 5;

/// The bits of the head, tail, left and right lamps that are lit.
pub fn lit(on: [bool; 4]) -> u32 {
    (0..4).map(|k| u32::from(on[k]) << (8 + k)).sum()
}

/// The bits for wheels turning past `rate` radians a second: from still,
/// through two blurs, to spokes that run together.
pub fn roll(rate: f64) -> u32 {
    let steps = [12.0, 25.0, 42.0];
    (steps.iter().filter(|&&s| rate.abs() > s).count() as u32) << 12
}

/// Draws cars in [`CarMaterial`]. Parked cars are spawned with the street's
/// other props, in one of the kit's stand-ins for each paint; this swaps
/// that for the finish and its tag.
pub struct FinishPlugin;

impl Plugin for FinishPlugin {
    fn build(&self, app: &mut App) {
        load_shader_library!(app, "shine.wesl");
        embedded_asset!(app, "finish.wesl");
        app.add_plugins(MaterialPlugin::<CarMaterial>::default())
            .add_sample(Sample {
                show: sample,
                hide: nothing_to_hide,
            })
            .add_observer(swap);
    }
}

fn swap(
    add: On<Add<MeshMaterial3d<StandardMaterial>>>,
    added: Query<&MeshMaterial3d<StandardMaterial>>,
    kit: Option<Res<CarKit>>,
    mut commands: Commands,
) {
    let (Some(kit), Ok(material)) = (kit, added.get(add.entity)) else {
        return;
    };
    if let Some(paint) = kit.stand_ins.iter().position(|m| *m == material.0) {
        commands
            .entity(add.entity)
            .remove::<MeshMaterial3d<StandardMaterial>>()
            .insert((
                MeshMaterial3d(kit.finish.clone()),
                MeshTag::new(tag(paint, body::mix(add.entity.index_u32()))),
            ));
    }
}

/// A speck cut off sharply with distance, as cars are in traffic where their
/// plainer mesh takes over, and one that fades, as parked cars do. The engine
/// may pass over a mesh as large as a car's the frame it is first seen.
fn sample(world: &mut World, stands: [Entity; 2]) -> bool {
    let finish = CarKit::get(world).finish;
    let speck = world.resource_mut::<Assets<Mesh>>().add(body::speck());
    for stand in stands {
        let car = (
            Mesh3d(speck.clone()),
            MeshMaterial3d(finish.clone()),
            MeshTag::new(0),
        );
        let abrupt = VisibilityRange::abrupt(0.0, 1000.0);
        world.spawn((car.clone(), abrupt, ChildOf(stand)));
        world.spawn((
            car,
            ChildOf(stand),
            VisibilityRange {
                start_margin: 0.0..0.0,
                end_margin: 1000.0..1010.0,
                use_aabb: false,
            },
        ));
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use body::Surface;

    #[test]
    fn the_shader_reads_what_the_cars_say() {
        let shader = include_str!("finish.wesl");
        for surface in [
            Surface::Paint,
            Surface::Trim,
            Surface::Metal,
            Surface::Glass,
            Surface::Head,
            Surface::Tail,
            Surface::Left,
            Surface::Right,
            Surface::Wheel,
            Surface::Plate,
            Surface::Grille,
        ] {
            let name = format!("{surface:?}").to_uppercase();
            let line = format!("const {name}: u32 = {}u;", surface as u32);
            assert!(shader.contains(&line), "the shader lacks `{line}`");
        }
        for line in [
            format!("paints: array<vec4<f32>, {}>", PAINTS.len()),
            format!("plans: array<vec4<f32>, {}>", 4 * Style::ALL.len()),
        ] {
            assert!(shader.contains(&line), "the shader lacks `{line}`");
        }
    }

    #[test]
    fn a_tag_keeps_its_parts_apart() {
        let own = tag(PAINTS.len() - 1, 0xabcd);
        let lamps = [true, false, true, true];
        let all = own | DRIVEN | lit(lamps) | roll(100.0);
        assert_eq!(all & 15, PAINTS.len() as u32 - 1);
        assert_eq!(all >> 16, 0xabcd);
        for (k, on) in lamps.into_iter().enumerate() {
            assert_eq!((all >> (8 + k)) & 1 == 1, on);
        }
        assert_eq!((all >> 12) & 3, 3);
        assert_eq!(roll(-15.0) >> 12, 1);
        assert_eq!(own & (DRIVEN | lit([true; 4]) | roll(100.0)), 0);
    }
}
