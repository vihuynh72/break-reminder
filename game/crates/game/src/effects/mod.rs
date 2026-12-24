//! What tires leave to see: the marks of a wheel that slides.
//!
//! Whatever drives a car writes a [`Tire`] for each of its wheels after each
//! fixed step; from there on nobody asks whose car it is.
//! All of it is quads in one kind of material (`effects.wesl`).

mod grain;
mod marks;

use crate::firsts::{nothing_to_hide, AddSample, Sample};
use crate::world::lamps::LampMap;
use bevy::{
    asset::{embedded_asset, RenderAssetUsages},
    math::DVec3,
    mesh::{Indices, MeshVertexBufferLayoutRef, PrimitiveTopology},
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{
        AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError,
    },
    shader::ShaderRef,
};
use pitstop_core::ground::Surface;

/// One wheel of a car after a fixed step.
#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct Tire {
    /// The car's number and the wheel's, the same from step to step.
    pub of: (u32, u8),
    /// The middle of the patch that is on the ground, and the ground's normal.
    pub at: DVec3,
    pub up: Vec3,
    /// The way the wheel points, how it travels, and how its tread moves over
    /// the ground: not at all where it rolls, and as the wheel does where it
    /// is locked, m/s.
    pub ahead: Vec3,
    pub vel: Vec3,
    pub slide: Vec3,
    /// Its slip as a share of what grips the most, and its load as a share of
    /// what the tire is made for.
    pub slip: f32,
    pub load: f32,
    /// What it stands on; none in the air.
    pub on: Option<Surface>,
}

impl Tire {
    /// Whether it is where rubber stays on the ground and burns.
    fn paved(&self) -> bool {
        matches!(self.on, Some(Surface::Asphalt | Surface::Sidewalk))
    }
}

/// A wheel that goes further in a step, m, was put down somewhere else.
const JUMP: f64 = 4.0;

pub struct EffectsPlugin;

impl Plugin for EffectsPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "effects.wesl");
        app.add_plugins(MaterialPlugin::<Effect>::default())
            .add_message::<Tire>()
            .init_resource::<Grain>()
            .init_resource::<marks::Marks>()
            .add_sample(Sample {
                show: sample,
                hide: nothing_to_hide,
            })
            .add_systems(Update, marks::lay);
    }
}

/// The one material: what each quad is stands in its corners.
#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
struct Effect {
    #[texture(1)]
    #[sampler(2)]
    grain: Handle<Image>,
    /// The streetlights' light (see `lamps`).
    #[texture(3)]
    #[sampler(4)]
    lamps: Handle<Image>,
    /// How much later it is drawn than what else is seen through, m: lane
    /// paint and glass are sorted by their middles, which may be anywhere.
    after: f32,
}

impl Effect {
    fn new(world: &mut World, after: f32) -> Handle<Self> {
        let effect = Self {
            grain: world.resource::<Grain>().0.clone(),
            lamps: world.resource::<LampMap>().image.clone(),
            after,
        };
        world.resource_mut::<Assets<Self>>().add(effect)
    }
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

/// The picture of billows and grit they all share.
#[derive(Resource)]
struct Grain(Handle<Image>);

impl FromWorld for Grain {
    fn from_world(world: &mut World) -> Self {
        Self(world.resource_mut::<Assets<Image>>().add(grain::image()))
    }
}

/// A corner of a mark, as the shader takes it: its place; which side it is
/// on, ±1, and how many meters along; and, after a nought, the mark's birth,
/// s, how straight the wheel slid and how much rubber there is.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Corner {
    at: Vec3,
    uv: Vec2,
    look: Vec4,
}

type Quad = [Corner; 4];

/// The corners' `uv` where they are only corners.
const CORNERS: [Vec2; 4] = [
    Vec2::NEG_ONE,
    Vec2::new(1.0, -1.0),
    Vec2::ONE,
    Vec2::new(-1.0, 1.0),
];

/// `quads` as a mesh for the renderer alone: at most 16,383 of them.
fn mesh(quads: &[Quad]) -> Mesh {
    let corners = || quads.iter().flatten();
    let at: Vec<[f32; 3]> = corners().map(|c| c.at.into()).collect();
    let uv: Vec<[f32; 2]> = corners().map(|c| c.uv.into()).collect();
    let look: Vec<[f32; 4]> = corners().map(|c| c.look.into()).collect();
    let faces = (0..quads.len() as u16).flat_map(|q| [0, 1, 2, 0, 2, 3].map(|k| 4 * q + k));
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, at)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, look)
    .with_inserted_indices(Indices::U16(faces.collect()))
}

/// For `firsts`: a quad a millimeter wide on each stand.
fn sample(world: &mut World, stands: [Entity; 2]) -> bool {
    let quad = CORNERS.map(|uv| Corner {
        at: (uv * 0.001).extend(0.0),
        uv,
        ..default()
    });
    let mesh = world.resource_mut::<Assets<Mesh>>().add(mesh(&[quad]));
    let material = Effect::new(world, 0.0);
    for stand in stands {
        let quad = (Mesh3d(mesh.clone()), MeshMaterial3d(material.clone()));
        world.spawn((quad, ChildOf(stand)));
    }
    true
}

/// 0 up to `from` and 1 from `to` on, with no corner at either.
fn smoothstep(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Numbers in [0, 1] that look random and come out the same every run.
#[derive(Default)]
struct Dice(u32);

impl Dice {
    fn roll(&mut self) -> f32 {
        self.0 = (self.0.wrapping_mul(747_796_405)).wrapping_add(2_891_336_453);
        let w = ((self.0 >> ((self.0 >> 28) + 4)) ^ self.0).wrapping_mul(277_803_737);
        ((w >> 22) ^ w) as f32 / u32::MAX as f32
    }
}
