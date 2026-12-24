//! What tires and bodywork leave to see: the marks of a wheel that slides and
//! the smoke over them, dust and scraps of grass off the road, and sparks
//! where a body scrapes along something.
//!
//! Whatever drives a car writes a [`Tire`] for each of its wheels after each
//! fixed step, and a [`Scrape`] for a step in which its body drags along
//! something or runs into it; from there on nobody asks whose car it is. All
//! of it is quads in one kind of material (`effects.wesl`): a mesh for each
//! stretch of marks (`marks`), and one for all that is in the air (`air`),
//! made afresh each frame.
//!
//! `PITSTOP_SLIP=<m/s>` has the player's rear tires act as if their tread ran
//! that much faster than the road, standing or driving, to look at the smoke
//! at its thickest and to time it.

mod air;
mod cloud;
mod grain;
mod marks;
mod touch;

use crate::car::Player;
use crate::firsts::{nothing_to_hide, AddSample, Sample};
use crate::ground::WorldGround;
use crate::ipc::READY;
use crate::traffic_view::Traffic;
use crate::world::{campus, lamps::LampMap};
use bevy::{
    asset::{embedded_asset, RenderAssetUsages},
    math::{DQuat, DVec2, DVec3},
    mesh::{Indices, MeshVertexBufferLayoutRef, PrimitiveTopology},
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{
        AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError,
    },
    shader::ShaderRef,
};
use pitstop_core::ground::{Contact, Ground, Surface};
use pitstop_vehicle::{CarSpec, Telemetry};
use std::sync::atomic::Ordering::Relaxed;
pub use touch::Scrape;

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

/// The wheels of the car numbered `car` after a step of `dt` s, on `ground`:
/// [`Drawn`] in play.
pub fn tires(
    car: u32,
    spec: &CarSpec,
    [before, now]: [&Telemetry; 2],
    dt: f64,
    ground: &dyn Ground,
) -> [Tire; 4] {
    std::array::from_fn(|i| {
        let (was, w) = (&before.wheels[i], &now.wheels[i]);
        let axle = if i < 2 { &spec.front } else { &spec.rear };
        let tire = &axle.tire;
        let foot = w.center - now.rot * DVec3::Y * tire.radius;
        let under = ground.contact(foot.x, foot.z, foot.y);
        let under = under.filter(|_| w.contact);
        let up = under.map_or(DVec3::Y, |c| c.normal);
        let level = |v: DVec3| v - up * v.dot(up);
        let ahead = now.rot * (DQuat::from_rotation_y(w.steer) * DVec3::NEG_Z);
        let ahead = level(ahead).normalize_or_zero();
        let vel = level((w.center - was.center) / dt);
        Tire {
            of: (car, i as u8),
            at: under.map_or(foot, |c| foot.with_y(c.height)),
            up: up.as_vec3(),
            ahead: ahead.as_vec3(),
            vel: vel.as_vec3(),
            slide: (vel - ahead * w.omega * tire.radius).as_vec3(),
            slip: w.slip as f32,
            load: (w.load / tire.nominal_load) as f32,
            on: under.map(|c| c.surface),
        }
    })
}

/// The ground as it is drawn: what the physics takes for grass in car parks,
/// on squares and on the campus is paved, and the campus's paving lies this
/// far over it, m.
pub struct Drawn<'a>(pub &'a WorldGround);

const SLABS: f64 = 0.06;

impl Ground for Drawn<'_> {
    fn contact(&self, x: f64, z: f64, near_y: f64) -> Option<Contact> {
        let mut contact = self.0.ground.contact(x, z, near_y)?;
        if contact.surface == Surface::Grass && self.0.on_paving(x, z) {
            contact.surface = Surface::Asphalt;
            if campus::on_grounds(DVec2::new(x, z)) {
                contact.height += SLABS;
            }
        }
        Some(contact)
    }
}

/// A wheel that goes further in a step, m, was put down somewhere else.
const JUMP: f64 = 4.0;

/// The player's car's number.
const PLAYER: u32 = 0;

pub struct EffectsPlugin;

impl Plugin for EffectsPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "effects.wesl");
        let slip = std::env::var("PITSTOP_SLIP").ok();
        app.add_plugins(MaterialPlugin::<Effect>::default())
            .add_message::<Tire>()
            .add_message::<Scrape>()
            .insert_resource(Spun(slip.and_then(|s| s.parse().ok())))
            .init_resource::<Grain>()
            .init_resource::<marks::Marks>()
            .init_resource::<air::Air>()
            .add_sample(Sample {
                show: sample,
                hide: nothing_to_hide,
            })
            .add_systems(Startup, air::setup)
            .add_systems(FixedPostUpdate, player)
            .add_systems(Update, (marks::lay, air::show).after(crate::camera::follow));
    }
}

/// The speed `PITSTOP_SLIP` gives, m/s.
#[derive(Resource)]
struct Spun(Option<f32>);

/// Tells of the player's car after each step.
fn player(
    player: Res<Player>,
    world: Res<WorldGround>,
    traffic: Res<Traffic>,
    time: Res<Time>,
    spun: Res<Spun>,
    mut tires: MessageWriter<Tire>,
    mut scrapes: MessageWriter<Scrape>,
) {
    if !READY.load(Relaxed) {
        return;
    }
    let (steps, dt) = ([&player.before, &player.now], time.delta_secs_f64());
    let mut wheels = self::tires(PLAYER, &player.spec, steps, dt, &Drawn(&world));
    if let Some(speed) = spun.0 {
        for tire in &mut wheels[2..] {
            (tire.slip, tire.slide) = (10.0, tire.ahead * -speed);
        }
    }
    tires.write_batch(wheels);
    scrapes.write_batch(touch::touch(
        &world,
        traffic.cars(),
        &player.spec,
        steps,
        dt,
    ));
}

/// The one material: what each quad is stands in its corners.
#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
struct Effect {
    /// The way from the mesh's frame into the player's car's: x right, y up,
    /// z back from its middle on the ground.
    #[uniform(0)]
    car: Mat4,
    /// Half the car's width, its height and half its length, m, and how
    /// bright its tail lamps are.
    #[uniform(0)]
    body: Vec4,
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
            car: Mat4::IDENTITY,
            body: Vec4::ZERO,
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

/// What a quad is; the shader has the same numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Mark = 0,
    /// The shadow of smoke or dust on the ground.
    Shade = 1,
    Smoke = 2,
    Dust = 3,
    /// Grass and soil.
    Scrap = 4,
    Spark = 5,
}

/// A corner of a quad, as the shader takes it:
/// - `at`: a mark's or a shade's own place, else the middle of its bit;
/// - `size`: a sheet's half width and the height of the ground under it, m,
///   and how much of the sky's light gets to it; half a streak, from its
///   middle to its head;
/// - `uv`: which corner, ±1 either way, but a mark's y is meters along it;
/// - `look`: its [`Kind`] and, past the point, a number of its own; then a
///   mark's birth, s, how straight it slid and how much rubber it is of; a
///   sheet's age, how much of the sun gets to it and how deep it is; a
///   streak's age, half its width, m, and how much there is of it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Corner {
    at: Vec3,
    size: Vec3,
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
    let size: Vec<[f32; 3]> = corners().map(|c| c.size.into()).collect();
    let uv: Vec<[f32; 2]> = corners().map(|c| c.uv.into()).collect();
    let look: Vec<[f32; 4]> = corners().map(|c| c.look.into()).collect();
    let faces = (0..quads.len() as u16).flat_map(|q| [0, 1, 2, 0, 2, 3].map(|k| 4 * q + k));
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, at)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, size)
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

    /// Between `from` and `to`.
    fn between(&mut self, from: f32, to: f32) -> f32 {
        from + (to - from) * self.roll()
    }

    /// Up to `far` either way along each axis.
    fn about(&mut self, far: f32) -> Vec3 {
        Vec3::from_array([(); 3].map(|()| self.between(-far, far)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pitstop_core::ground::FlatGround;
    use pitstop_map::{
        fixtures::grid_city,
        tile::{Area, AreaKind, HeightGrid, Tile},
    };
    use pitstop_vehicle::{coupe90, Assists, Car, Controls};
    use std::sync::Arc;

    const DT: f64 = 1.0 / 60.0;

    /// The tires after `seconds` of `controls` on level asphalt, from 40 mph.
    fn after(controls: Controls, seconds: f64) -> [Tire; 4] {
        let (spec, ground) = (coupe90(), FlatGround(0.0));
        let mut car = Car::new(spec.clone(), DVec3::ZERO, 0.0);
        let go = Controls {
            throttle: 1.0,
            ..default()
        };
        let assists = Assists {
            auto_shift: true,
            ..default()
        };
        while car.telemetry().speed < 40.0 * 0.44704 {
            car.step(DT, &go, &assists, &ground);
        }
        let mut before = car.telemetry();
        for _ in 0..(seconds / DT) as usize {
            before = car.telemetry();
            car.step(DT, &controls, &assists, &ground);
        }
        tires(0, &spec, [&before, &car.telemetry()], DT, &ground)
    }

    #[test]
    fn a_locked_wheel_slides_and_a_rolling_one_does_not() {
        let lock = Controls {
            handbrake: true,
            ..default()
        };
        let [front, _, rear, _] = after(lock, 0.5);
        assert!(front.slip < 0.5 && front.slide.length() < 1.0, "{front:?}");
        // Its tread stands still on the wheel, so it goes over the road as
        // fast as the car does, and that way.
        assert!(rear.slip > 5.0 && rear.paved(), "{rear:?}");
        assert!(rear.slide.distance(rear.vel) < 0.3, "{rear:?}");
        assert!(
            rear.vel.z < -12.0 && rear.ahead.dot(Vec3::NEG_Z) > 0.99,
            "{rear:?}"
        );
        assert!(rear.at.y.abs() < 1e-6, "on the ground: {rear:?}");
    }

    #[test]
    fn car_parks_and_the_campus_are_paved() {
        let mut world = WorldGround::level(Arc::new(grid_city(3)));
        let corners = [(100.0, 90.0), (120.0, 90.0), (120.0, 110.0), (100.0, 110.0)];
        let lot = Area {
            kind: AreaKind::Parking,
            outline: corners.map(DVec2::from).to_vec(),
            name: None,
        };
        for (at, areas) in [(0, vec![lot]), (3, Vec::new())] {
            world.add(&Tile {
                tx: at,
                tz: at,
                terrain: HeightGrid {
                    n: 2,
                    cell: 512.0,
                    heights: vec![0.0; 4],
                },
                buildings: Vec::new(),
                trees: Vec::new(),
                lights: Vec::new(),
                areas,
                rails: Vec::new(),
            });
        }
        let at = |x, z| {
            let contact = Drawn(&world).contact(x, z, 0.0);
            contact.map(|c| (c.surface, c.height))
        };
        assert_eq!(at(110.0, 100.0), Some((Surface::Asphalt, 0.0)));
        assert_eq!(at(250.0, 100.0), Some((Surface::Grass, 0.0)));
        assert_eq!(at(1940.0, 1600.0), Some((Surface::Asphalt, SLABS)));
    }

    #[test]
    fn the_shader_numbers_the_kinds_the_same() {
        let shader = include_str!("effects.wesl");
        for (name, kind) in [
            ("MARK", Kind::Mark),
            ("SHADE", Kind::Shade),
            ("SMOKE", Kind::Smoke),
            ("DUST", Kind::Dust),
            ("SCRAP", Kind::Scrap),
            ("SPARK", Kind::Spark),
        ] {
            let line = format!("const {name}: u32 = {}u;", kind as u32);
            assert!(shader.contains(&line), "the shader lacks `{line}`");
        }
    }
}
