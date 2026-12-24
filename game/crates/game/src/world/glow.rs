//! Lamps as the eye sees them lit after dark: a bright core in a soft halo,
//! drawn over the world by one material (`glow.wesl`), and by day the glare
//! of the sun. Nothing here lights anything: the light on the ground is
//! `lamps`' and the car's own headlights'.

use super::{roads::hash, Geometry, IntoMesh};
use crate::clock::Daytime;
use crate::firsts::{nothing_to_hide, AddSample, Sample};
use bevy::{
    asset::embedded_asset,
    camera::visibility::NoFrustumCulling,
    light::NotShadowCaster,
    math::{vec2, DVec3},
    mesh::{MeshTag, MeshVertexBufferLayoutRef},
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{
        AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError,
    },
    shader::ShaderRef,
};

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone, Default, PartialEq)]
pub struct Glow {
    /// x: how far the city's lamps are up, 0 to 1; y: how far the night sky
    /// is; z: how much of the dusk is left in it, where the sun went down.
    /// The sun's glare has its color here, and w: how much of it is haze.
    #[uniform(0)]
    up: Vec4,
    /// The way to the sun on the level: east and south. The glare has the
    /// way itself, and w: how wide it is, as a slope from its middle.
    #[uniform(0)]
    sun: Vec4,
}

impl Glow {
    /// In steps, as a change to a material has everything that wears it
    /// looked over again.
    fn at(daytime: &Daytime) -> Self {
        let share = |v: f32| (v.clamp(0.0, 1.0) * 64.0).round() / 64.0;
        // The engine's own dusk is over at 9.5 degrees down; what the eye
        // still sees of it after that goes by 19.
        let night = share((-daytime.height - 6.0) / 6.0);
        let dusk = night.min(share((daytime.height + 19.0) / 7.0));
        let toward = daytime.sun.xz().normalize_or_zero() * f32::from(dusk > 0.0);
        let toward = (toward * 32.0).round() / 32.0;
        Self {
            up: Vec4::new((daytime.lamps() * 64.0).ceil() / 64.0, night, dusk, 0.0),
            sun: toward.extend(0.0).extend(0.0),
        }
    }

    /// The glare of the sun: white and close about it high up, and warmer
    /// and wider the lower it stands, until it has set.
    fn glare(daytime: &Daytime) -> Self {
        let low = 1.0 - (daytime.height / 16.0).clamp(0.0, 1.0);
        let color = Vec3::new(1.0, 0.95, 0.86).lerp(Vec3::new(1.0, 0.55, 0.03), low);
        let left = ((daytime.height + 1.5) / 2.0).clamp(0.0, 1.0);
        Self {
            up: (color * left).extend(0.35.lerp(2.0, low)),
            sun: daytime.sun.extend(0.25.lerp(0.6, low)),
        }
    }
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
    /// The ground it lights, on which it lays a faint pool where it is too
    /// far off for the painted one.
    pub foot: Option<Vec3>,
}

/// How far a far lamp's pool reaches, m, and its light beside the lamp's.
const POOL: f32 = 17.0;
const FAINT: f32 = 0.045;

/// The mesh of some lamps, which the shader turns to the eye.
fn lamps(spots: impl IntoIterator<Item = Spot>) -> Geometry {
    let mut mesh = Geometry::new(DVec3::ZERO);
    for s in spots {
        let color = Color::linear_rgba(s.color[0], s.color[1], s.color[2], s.radius);
        let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
        let quad =
            corners.map(|(x, y)| mesh.vertex(s.at.as_dvec3(), s.facing, Vec2::new(x, y), color));
        mesh.quad(quad);
        let Some(foot) = s.foot else { continue };
        let [r, g, b] = s.color.map(|c| c * FAINT);
        let color = Color::linear_rgba(r, g, b, -5.0);
        let pool = corners.map(|(x, y)| {
            let at = s.at.with_y(foot.y + 0.4) + Vec3::new(x, 0.0, y) * POOL;
            mesh.vertex(at.as_dvec3(), Vec3::Y, Vec2::new(x, y), color)
        });
        mesh.quad(pool);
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
        foot: None,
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

/// The sun's glare.
#[derive(Component)]
struct Glare;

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
            .add_systems(Startup, (night, sun))
            .add_systems(Update, ((wire, brake, follow).chain(), dazzle));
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

/// How many stars show over a city, and how high the lowest stand, as the
/// sine of it: haze and lamps hide the others.
const STARS: u64 = 420;
const LOWEST: f32 = 0.22;

/// Hangs the night sky over the city: a box all round the eye, which the
/// shader colors by the way it is seen and draws only where the sky is, and
/// the stars.
fn night(
    mut commands: Commands,
    glows: Res<Glows>,
    daytime: Res<Daytime>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let mut sky = Geometry::new(DVec3::ZERO);
    let dome = Color::linear_rgba(0.0, 0.0, 0.0, -2.0);
    let mut face = |corners: [Vec3; 4]| {
        let corners = corners.map(|at| sky.vertex(at.as_dvec3(), Vec3::ZERO, Vec2::ZERO, dome));
        sky.quad(corners);
    };
    // From just under the horizon to the top.
    let (low, high) = (-0.05, 1.0);
    let ring = [Vec2::NEG_ONE, vec2(1.0, -1.0), Vec2::ONE, vec2(-1.0, 1.0)];
    for k in 0..4 {
        let (a, b) = (ring[k], ring[(k + 1) % 4]);
        face([(a, low), (b, low), (b, high), (a, high)].map(|(p, y)| Vec3::new(p.x, y, p.y)));
    }
    face(ring.map(|p| Vec3::new(p.x, high, p.y)));
    for k in 0..STARS {
        let [up, round, bright, tone] = [0, 1, 2, 3].map(|n| hash(4 * k + n) as f32);
        // As many to each part of the sky, few of them bright, and fewer
        // toward the lamps.
        let y = LOWEST.lerp(1.0, up);
        let (sin, cos) = (round * std::f32::consts::TAU).sin_cos();
        let at = Vec3::new(sin, 0.0, cos) * (1.0 - y * y).sqrt() + Vec3::Y * y;
        let light = (0.08 + 0.5 * bright.powi(6)) * ((y - LOWEST) / 0.3).min(1.0);
        let color = Vec3::new(1.0, 0.95, 0.88).lerp(Vec3::new(0.8, 0.9, 1.0), tone) * light;
        let color = Color::linear_rgba(color.x, color.y, color.z, -3.0);
        let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
        let corners =
            corners.map(|(x, y)| sky.vertex(at.as_dvec3(), Vec3::ZERO, Vec2::new(x, y), color));
        sky.quad(corners);
    }
    commands.spawn((
        lit(
            &glows,
            meshes.add(sky.into_mesh().expect("the sky has sides")),
        ),
        shown(&daytime),
        AfterDark,
        NoFrustumCulling,
    ));
}

/// Hangs the glare round the sun, where the engine draws no more than a bare
/// white disk. Like the night sky it shows only where the sky does, so all
/// that stands before the sun hides it. A material of its own follows the
/// sun, so that nothing else is looked over again as it moves.
fn sun(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<Glow>>,
) {
    let mut glare = Geometry::new(DVec3::ZERO);
    let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
    let color = Color::linear_rgba(1.0, 1.0, 1.0, -4.0);
    let corners =
        corners.map(|(x, y)| glare.vertex(DVec3::ZERO, Vec3::ZERO, Vec2::new(x, y), color));
    glare.quad(corners);
    commands.spawn((
        Glare,
        Mesh3d(meshes.add(glare.into_mesh().expect("a quad"))),
        MeshMaterial3d(materials.add(Glow::default())),
        NotShadowCaster,
        NoFrustumCulling,
    ));
}

/// Keeps the glare on the sun, and off once it has set.
fn dazzle(
    daytime: Res<Daytime>,
    mut glare: Single<(&MeshMaterial3d<Glow>, &mut Visibility), With<Glare>>,
    mut materials: ResMut<Assets<Glow>>,
) {
    if !daytime.is_changed() {
        return;
    }
    let now = Glow::glare(&daytime);
    glare.1.set_if_neq(if now.up.x == 0.0 {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    });
    if let Some(mut glow) = materials.get_mut(glare.0) {
        *glow = now;
    }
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

/// Brings the lamps up with the dusk and down with the dawn, and the night
/// sky after them.
fn follow(
    daytime: Res<Daytime>,
    glows: Res<Glows>,
    reflective: Res<Reflective>,
    mut materials: ResMut<Assets<Glow>>,
    mut signs: ResMut<Assets<StandardMaterial>>,
    mut glowing: Query<&mut Visibility, With<AfterDark>>,
    mut was: Local<Glow>,
) {
    let now = Glow::at(&daytime);
    if now == *was {
        return;
    }
    let up = now.up.x;
    if (up > 0.0) != (was.up.x > 0.0) {
        for mut visibility in &mut glowing {
            *visibility = shown(&daytime);
        }
    }
    *was = now.clone();
    if let Some(mut glow) = materials.get_mut(&glows.material) {
        *glow = now;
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

    #[test]
    fn the_last_of_the_dusk_is_over_before_the_night_is_deep() {
        let at = |height: f32| {
            let sun = Vec3::new(-1.0, 0.0, 0.5);
            Glow::at(&Daytime {
                hour: 18.0,
                sun,
                height,
            })
        };
        assert_eq!(at(22.0), Glow::default());
        let (dusk, late, night) = (at(-3.0), at(-15.5), at(-40.0));
        assert!(dusk.up.x > 0.7 && dusk.up.y == 0.0, "{dusk:?}");
        assert!(
            late.up.y == 1.0 && (0.3..0.7).contains(&late.up.z),
            "{late:?}"
        );
        assert!(late.sun.x < -0.8 && late.sun.y > 0.3, "{late:?}");
        assert_eq!((night.up.y, night.up.z), (1.0, 0.0));
        // The sun's glare grows wider and redder as it sinks, and is gone
        // with it.
        let glare = |height: f32| {
            Glow::glare(&Daytime {
                hour: 16.0,
                sun: Vec3::NEG_X,
                height,
            })
        };
        let (high, low) = (glare(26.0), glare(3.0));
        assert!(low.sun.w > 1.5 * high.sun.w, "{high:?} {low:?}");
        assert!(
            low.up.z < 0.5 * high.up.z && low.up.x == high.up.x,
            "{high:?} {low:?}"
        );
        assert_eq!(glare(-2.0).up.x, 0.0);
    }
}
