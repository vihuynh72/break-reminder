//! Lamps as the eye sees them lit after dark: a bright core in a soft halo,
//! drawn over the world by one material (`glow.wesl`). Nothing here lights
//! anything: the light on the ground is `lamps`' and the car's own
//! headlights'. By day nothing of it is drawn.

use super::Geometry;
use crate::clock::Daytime;
use crate::firsts::{nothing_to_hide, AddSample, Sample};
use bevy::{
    asset::embedded_asset,
    camera::visibility::NoFrustumCulling,
    light::NotShadowCaster,
    math::DVec3,
    mesh::{MeshTag, MeshVertexBufferLayoutRef},
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{
        AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError,
    },
    shader::ShaderRef,
};
use std::f64::consts::TAU;

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone, Default)]
pub struct Glow {
    /// x: how far the city's lamps are up, 0 to 1.
    #[uniform(0)]
    settings: Vec4,
}

impl Material for Glow {
    fn vertex_shader() -> ShaderRef {
        "embedded://pitstop_game/world/glow.wesl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "embedded://pitstop_game/world/glow.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Add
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

/// One lamp of a glow mesh: where, the way it shines (zero for all round),
/// its color, near 1.5 and up for white-hot, and its halo's radius, m.
pub struct Spot {
    pub at: Vec3,
    pub facing: Vec3,
    pub color: [f32; 3],
    pub radius: f32,
}

/// The mesh of some lamps, which the shader turns to the eye.
fn lamps(spots: impl IntoIterator<Item = Spot>) -> Geometry {
    let mut mesh = Geometry::new(DVec3::ZERO);
    for s in spots {
        let color = Color::linear_rgba(s.color[0], s.color[1], s.color[2], s.radius);
        let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
        let quad =
            corners.map(|(x, y)| mesh.vertex(s.at.as_dvec3(), s.facing, Vec2::new(x, y), color));
        mesh.quad(quad);
    }
    mesh
}

/// The lamps of a car in a frame where its headlamps stand at (±1, 1, −1)
/// and its tail lamps at (±1, 1, 1), so every car shares one mesh, and the
/// light its headlamps throw on the road before it.
fn car() -> Mesh {
    let lamp = |x: f32, z: f32, color, radius| Spot {
        at: Vec3::new(x, 1.0, z),
        facing: Vec3::Z * z,
        color,
        radius,
    };
    let mut mesh = lamps([-1.0, 1.0].into_iter().flat_map(|x| {
        [
            lamp(x, -1.0, [2.4, 2.3, 2.1], 0.7),
            lamp(x, 1.0, [0.9, 0.02, 0.01], 0.5),
        ]
    }));
    // Asphalt gives back a tenth of what falls on it.
    let road = Color::linear_rgba(0.060, 0.057, 0.050, -1.0);
    let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
    let patch = corners.map(|(x, y)| {
        let at = DVec3::new(f64::from(x) * 4.0, 0.1, -3.6 - 2.5 * f64::from(y));
        mesh.vertex(at, Vec3::Y, Vec2::new(x, y), road)
    });
    mesh.quad(patch);
    mesh.into_mesh().expect("a car has lamps")
}

/// The glow material and the mesh of a car's lamps.
#[derive(Resource)]
pub struct Glows {
    material: Handle<Glow>,
    car: Handle<Mesh>,
}

/// Materials of signs that throw light back to where it comes from: after
/// dark they show their `emissive_texture`, as a driver's lamps show them,
/// from near and far alike. By day they are white under their texture, and
/// as glossy as most things.
// shortcut: they shine whether or not the headlights are on them; light them
// by the beams once dark streets without lamps are on the map.
#[derive(Resource, Default)]
pub struct Reflective(pub Vec<Handle<StandardMaterial>>);

/// How bright a white sign shows after dark, and the share of other light it
/// then shows: headlights right before it would bleach it.
const THROWN_BACK: f32 = 0.3;
const BESIDES: f32 = 0.04;

/// Something that glows after dark and is not drawn by day.
#[derive(Component)]
struct AfterDark;

/// On a car with its lamps on after dark: where its headlamps and tail
/// lamps are, in its own frame, right of its middle; and whether it brakes.
#[derive(Component, Clone, Copy, PartialEq)]
pub struct CarLamps {
    pub head: Vec3,
    pub tail: Vec3,
    pub braking: bool,
}

#[derive(Component)]
struct GlowOf(Entity);

pub struct GlowPlugin;

impl Plugin for GlowPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "glow.wesl");
        app.add_plugins(MaterialPlugin::<Glow>::default())
            .init_resource::<Glows>()
            .init_resource::<Reflective>()
            .add_sample(Sample {
                show: sample,
                hide: nothing_to_hide,
            })
            .add_systems(Startup, horizon)
            .add_systems(Update, (wire, brake, follow).chain());
    }
}

impl FromWorld for Glows {
    fn from_world(world: &mut World) -> Self {
        Self {
            material: world.resource_mut::<Assets<Glow>>().add(Glow::default()),
            car: world.resource_mut::<Assets<Mesh>>().add(car()),
        }
    }
}

/// Hangs a glow of these lamps under `root`, if there are any.
pub fn hang(world: &mut World, root: Entity, spots: impl IntoIterator<Item = Spot>) {
    let Some(mesh) = lamps(spots).into_mesh() else {
        return;
    };
    let mesh = world.resource_mut::<Assets<Mesh>>().add(mesh);
    let glow = lit(world.resource::<Glows>(), mesh);
    let shown = shown(world.resource::<Daytime>());
    if let Ok(mut root) = world.get_entity_mut(root) {
        root.with_child((glow, AfterDark, shown));
    }
}

fn lit(glows: &Glows, mesh: Handle<Mesh>) -> impl Bundle {
    (
        Mesh3d(mesh),
        MeshMaterial3d(glows.material.clone()),
        NotShadowCaster,
    )
}

fn shown(daytime: &Daytime) -> Visibility {
    if daytime.lamps() > 0.0 {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    }
}

/// Puts the lamps of the shared mesh on a car's.
fn stretch(CarLamps { head, tail, .. }: &CarLamps) -> Transform {
    Transform {
        translation: Vec3::Z * (head.z + tail.z) / 2.0,
        scale: Vec3::new(head.x, (head.y + tail.y) / 2.0, (tail.z - head.z) / 2.0),
        ..default()
    }
}

/// Hangs the light of the whole city over its horizon: a band all round the
/// eye, which the shader draws only where the sky is.
fn horizon(
    mut commands: Commands,
    glows: Res<Glows>,
    daytime: Res<Daytime>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    const SIDES: usize = 24;
    let light = Color::linear_rgba(0.022, 0.015, 0.010, -2.0);
    let mut band = Geometry::new(DVec3::ZERO);
    for side in 0..SIDES {
        let corners = [(0, 0.0), (1, 0.0), (1, 1.0), (0, 1.0)].map(|(i, up)| {
            let (sin, cos) = (((side + i) as f64 / SIDES as f64) * TAU).sin_cos();
            let at = DVec3::new(sin, 0.4 * f64::from(up), cos);
            band.vertex(at, Vec3::ZERO, Vec2::new(0.0, up), light)
        });
        band.quad(corners);
    }
    commands.spawn((
        lit(
            &glows,
            meshes.add(band.into_mesh().expect("the band has sides")),
        ),
        shown(&daytime),
        AfterDark,
        NoFrustumCulling,
    ));
}

/// Gives each new car its glow.
fn wire(
    mut commands: Commands,
    glows: Res<Glows>,
    daytime: Res<Daytime>,
    cars: Query<(Entity, &CarLamps), Added<CarLamps>>,
) {
    for (car, lamps) in &cars {
        commands.spawn((
            lit(&glows, glows.car.clone()),
            stretch(lamps),
            MeshTag::default(),
            shown(&daytime),
            AfterDark,
            GlowOf(car),
            ChildOf(car),
        ));
    }
}

/// Brightens the tail lamps of the cars that brake.
fn brake(cars: Query<&CarLamps, Changed<CarLamps>>, mut glows: Query<(&GlowOf, &mut MeshTag)>) {
    if cars.is_empty() {
        return;
    }
    for (of, mut tag) in &mut glows {
        if let Ok(car) = cars.get(of.0) {
            tag.set_if_neq(MeshTag::new(u32::from(car.braking)));
        }
    }
}

/// Brings the lamps up with the dusk and down with the dawn, in steps, as a
/// change to a material has everything that wears it looked over again.
fn follow(
    daytime: Res<Daytime>,
    glows: Res<Glows>,
    reflective: Res<Reflective>,
    mut materials: ResMut<Assets<Glow>>,
    mut signs: ResMut<Assets<StandardMaterial>>,
    mut glowing: Query<&mut Visibility, With<AfterDark>>,
    mut was: Local<f32>,
) {
    let up = (daytime.lamps() * 64.0).ceil() / 64.0;
    if up == *was {
        return;
    }
    if (up > 0.0) != (*was > 0.0) {
        for mut visibility in &mut glowing {
            *visibility = shown(&daytime);
        }
    }
    *was = up;
    if let Some(mut glow) = materials.get_mut(&glows.material) {
        glow.settings.x = up;
    }
    for sign in &reflective.0 {
        if let Some(mut sign) = signs.get_mut(sign) {
            sign.emissive = LinearRgba::WHITE * (THROWN_BACK * up);
            let left = 1.0 - (1.0 - BESIDES) * up;
            sign.base_color = Color::linear_rgb(left, left, left);
            sign.reflectance = 0.5 * left;
        }
    }
}

/// A car's glow and a lamp's on each stand, by day too.
fn sample(world: &mut World, stands: [Entity; 2]) -> bool {
    let mesh = world.resource::<Glows>().car.clone();
    for stand in stands {
        let glow = lit(world.resource::<Glows>(), mesh.clone());
        world.spawn((glow, MeshTag::default(), ChildOf(stand)));
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cars_glow_sits_on_its_lamps() {
        let lamps = CarLamps {
            head: Vec3::new(0.7, 0.8, -2.2),
            tail: Vec3::new(0.7, 0.8, 2.6),
            braking: false,
        };
        let at = stretch(&lamps);
        assert!((at * Vec3::new(1.0, 1.0, -1.0)).abs_diff_eq(lamps.head, 1e-5));
        assert!((at * Vec3::new(1.0, 1.0, 1.0)).abs_diff_eq(lamps.tail, 1e-5));
        // By day nothing glows.
        let day = Daytime {
            hour: 14.0,
            sun: Vec3::Y,
            height: 23.0,
        };
        assert_eq!(shown(&day), Visibility::Hidden);
    }
}
