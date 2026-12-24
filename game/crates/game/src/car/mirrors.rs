//! Live mirrors. One camera at the driver's eye draws the road behind into
//! an image, and each mirror's glass shows, mirrored, the part of it the
//! glass reflects to that eye. Each view costs a set of passes, so the three
//! mirrors share one, and the quality level sets how sharp and how far it
//! sees. It draws its own layer, lit by its own copy of the sun with cheaper
//! shadows (see [`LAYER`]). The player's own car is not on that layer, so the
//! camera sees out through it; seen from the tail instead, a car stopped
//! behind came out more than twice as large and filled every mirror.
//! From behind the car nobody looks into them: nothing is drawn then, and
//! the glass is a plain dark mirror.

use super::model::{self, Cabin};
use crate::camera::View;
use crate::ipc::READY;
use crate::world::sky::{self, Sun};
use bevy::{
    anti_alias::smaa::Smaa,
    camera::{visibility::RenderLayers, RenderTarget},
    core_pipeline::prepass::{DepthPrepass, NormalPrepass},
    light::{CascadeShadowConfig, CascadeShadowConfigBuilder},
    math::Affine2,
    mesh::VertexAttributeValues,
    pbr::ScreenSpaceAmbientOcclusion,
    post_process::bloom::Bloom,
    prelude::*,
    render::{
        gpu_readback::{ReadbackComplete, ReadbackOnce},
        render_resource::{Extent3d, TextureFormat, TextureUsages},
    },
    world_serialization::WorldInstanceReady,
};
use std::sync::atomic::Ordering::Relaxed;

/// The layer the mirrors' camera draws. Every mesh is on it as well as on
/// the default layer, but the main view's sun is not: the engine draws a
/// sun's full set of shadow cascades for each view it lights, so the mirrors'
/// shadows cost as much as the main view's. A copy of the sun on this layer
/// lights the mirrors and casts shadows in one cascade, as far as they see.
pub const LAYER: usize = 2;

/// Puts each new mesh on the mirrors' layer too, unless it has its own layers.
pub fn show_in_mirrors(
    add: On<Add<Mesh3d>>,
    layered: Query<(), With<RenderLayers>>,
    mut commands: Commands,
) {
    if !layered.contains(add.entity) {
        commands
            .entity(add.entity)
            .try_insert(RenderLayers::from_layers(&[0, LAYER]));
    }
}

/// How much the mirrors may cost. Off leaves the glass a plain mirror finish.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[allow(dead_code)] // The other levels come with the quality settings.
pub enum MirrorQuality {
    Off,
    Low,
    #[default]
    Medium,
    High,
}

/// The mirrors' camera at a quality level.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Mirror {
    /// Pixels per degree of its view, where the main view at 1080 lines has
    /// about 25.
    density: f32,
    /// How far it sees, m.
    far: f32,
    /// Whether its sun casts shadows.
    shadows: bool,
    /// Whether it draws only every other frame, keeping its picture between.
    halved: bool,
}

fn settings(quality: MirrorQuality) -> Option<Mirror> {
    let mirror = |density, far, shadows, halved| {
        Some(Mirror {
            density,
            far,
            shadows,
            halved,
        })
    };
    match quality {
        MirrorQuality::Off => None,
        MirrorQuality::Low => mirror(6.0, 100.0, false, true),
        MirrorQuality::Medium => mirror(12.0, 150.0, true, false),
        MirrorQuality::High => mirror(24.0, 300.0, true, false),
    }
}

/// Mirror nodes and how many times wider than a flat mirror's each one
/// shows, the passenger side being convex.
const MIRRORS: [(&str, f32); 3] = [
    ("mirror_center", 1.0),
    ("mirror_left", 2.0),
    ("mirror_right", 3.5),
];
/// The camera's vertical field of view, rad, and width over height, which
/// just take in what the three mirrors show; the less it sees, the less it
/// costs.
const FOV: f32 = 0.30;
const ASPECT: f32 = 2.1;

/// The mirrors' camera, and the copy of the sun that lights its layer.
#[derive(Component)]
pub struct MirrorView;
#[derive(Component)]
pub struct MirrorSun;

/// A mirror's glass: how it looks from behind the car, and the picture the
/// driver sees in it.
#[derive(Component)]
pub struct Glass {
    plain: Handle<StandardMaterial>,
    picture: Handle<StandardMaterial>,
}

/// The glass as seen from behind the car. The ground in the sky's light that a
/// plain mirror shows is far brighter than the road, so it is tinted down.
fn plain_glass() -> StandardMaterial {
    StandardMaterial {
        base_color: Color::linear_rgb(0.11, 0.115, 0.12),
        metallic: 1.0,
        perceptual_roughness: 0.1,
        ..default()
    }
}

/// The image's size in pixels and the sun copy's shadows for a quality level.
fn image_size(density: f32) -> Extent3d {
    let height = (FOV.to_degrees() * density).round();
    Extent3d {
        width: (height * ASPECT) as u32,
        height: height as u32,
        depth_or_array_layers: 1,
    }
}

fn shadows(far: f32) -> CascadeShadowConfig {
    CascadeShadowConfigBuilder {
        num_cascades: 1,
        maximum_distance: far,
        ..default()
    }
    .build()
}

/// Whether the mirrors' camera draws this frame, given whether anybody looks
/// into them now, whether they did last frame, and whether it drew then: every
/// frame, or every other one at a level that halves them, but always the first
/// one back, so that none ever shows an old picture.
fn draws(mirror: &Mirror, seen: bool, before: bool, drew: bool) -> bool {
    seen && !(mirror.halved && before && drew)
}

/// Draws the mirrors while the driver looks into them, and keeps their
/// sharpness, reach and shadows with the quality level, which the app's
/// settings change after the car is built.
#[allow(clippy::type_complexity)]
pub fn follow_quality(
    (quality, view): (Res<MirrorQuality>, Res<View>),
    mut views: Query<(&RenderTarget, &mut Projection, &mut Camera), With<MirrorView>>,
    mut suns: Query<(&mut CascadeShadowConfig, &mut DirectionalLight), With<MirrorSun>>,
    mut images: ResMut<Assets<Image>>,
    mut glass: Query<(&Glass, &mut MeshMaterial3d<StandardMaterial>)>,
    mut before: Local<bool>,
) {
    let Some(mirror) = settings(*quality) else {
        return;
    };
    // `firsts` has them drawn while the game loads, from whichever seat.
    let seen = !view.chase || !READY.load(Relaxed);
    let before = std::mem::replace(&mut *before, seen);
    for (_, _, mut camera) in &mut views {
        let active = draws(&mirror, seen, before, camera.is_active);
        if camera.is_active != active {
            camera.is_active = active;
        }
    }
    for (glass, mut material) in &mut glass {
        let shown = if view.chase {
            &glass.plain
        } else {
            &glass.picture
        };
        if material.0 != *shown {
            material.0 = shown.clone();
        }
    }
    if !quality.is_changed() {
        return;
    }
    for (target, mut projection, _) in &mut views {
        if let (RenderTarget::Image(image), Projection::Perspective(p)) = (target, &mut *projection)
        {
            p.far = mirror.far;
            if let Some(mut image) = images.get_mut(&image.handle) {
                image.resize(image_size(mirror.density));
            }
        }
    }
    for (mut config, mut light) in &mut suns {
        *config = shadows(mirror.far);
        light.shadow_maps_enabled = mirror.shadows;
    }
}

/// Once, on the first frame a second or more after the world is ready, which
/// for a game loaded out of sight is when it is shown: reads the mirrors' image back
/// and logs an error if nothing was ever drawn into it, which is all zeros.
pub fn check_drawn(
    mut commands: Commands,
    views: Query<&RenderTarget, With<MirrorView>>,
    time: Res<Time<Real>>,
    mut ready_at: Local<Option<f64>>,
    mut checked: Local<bool>,
) {
    if *checked || !READY.load(Relaxed) {
        return;
    }
    let now = crate::session::now(&time);
    if now - *ready_at.get_or_insert(now) < 1.0 {
        return;
    }
    *checked = true;
    for target in &views {
        if let RenderTarget::Image(image) = target {
            commands
                .spawn(ReadbackOnce::texture(image.handle.clone()))
                .observe(|read: On<ReadbackComplete>| {
                    if read.data.iter().all(|&b| b == 0) {
                        error!("the mirrors' image is blank: their camera draws nothing");
                    } else {
                        info!("the mirrors are drawn");
                    }
                });
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn fit(
    ready: On<WorldInstanceReady>,
    children: Query<&Children>,
    nodes: Query<(&Name, &Transform)>,
    glass: Query<&Mesh3d>,
    meshes: Res<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    quality: Res<MirrorQuality>,
    sun: Single<(Entity, &DirectionalLight), With<Sun>>,
    old_suns: Query<Entity, With<MirrorSun>>,
    mut commands: Commands,
) {
    let Some(Mirror {
        density,
        far,
        shadows: shadowed,
        ..
    }) = settings(*quality)
    else {
        return;
    };
    // The last car's, whose camera went with its model.
    for old in &old_suns {
        commands.entity(old).despawn();
    }
    let eye = model::cabin(ready.entity, &children, &nodes).map_or(Cabin::default().eye, |c| c.eye);
    let size = image_size(density);
    let mut target =
        Image::new_target_texture(size.width, size.height, TextureFormat::Rgba8UnormSrgb, None);
    // So `check_drawn` can read it back.
    target.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    let image = images.add(target);
    let rear = Transform::from_translation(eye).looking_to(Vec3::Z, Vec3::Y);
    let plain = materials.add(plain_glass());
    for node in children.iter_descendants(ready.entity) {
        if glass.contains(node) {
            commands.entity(node).insert(RenderLayers::layer(0));
        }
    }
    for node in children.iter_descendants(ready.entity) {
        let Ok((name, at)) = nodes.get(node) else {
            continue;
        };
        let Some(&(_, wide)) = MIRRORS.iter().find(|m| m.0 == name.as_str()) else {
            continue;
        };
        let Some((quad, mesh)) = children
            .iter_descendants(node)
            .find_map(|e| Some((e, meshes.get(&glass.get(e).ok()?.0)?)))
        else {
            continue;
        };
        let Some((right, up)) = extent(mesh) else {
            continue;
        };
        // The glass faces the eye; the eye sees along its view reflected.
        let normal = right.cross(up).normalize();
        let from_eye = at.translation - eye;
        let look = Transform::default().looking_to(from_eye.reflect(normal), Vec3::Y);
        let fov = 2.0 * (up.length() / 2.0 / from_eye.length()).atan() * wide;
        let (lo, hi) = window(
            rear.rotation,
            look.rotation,
            fov,
            right.length() / up.length(),
        );
        if lo.min_element() < 0.0 || hi.max_element() > 1.0 {
            warn!("{name} sees past the rear camera's image: {lo} to {hi}");
        }
        let picture = materials.add(StandardMaterial {
            base_color_texture: Some(image.clone()),
            unlit: true,
            // Left and right swap in a mirror.
            uv_transform: Affine2::from_scale_angle_translation(
                Vec2::new(lo.x - hi.x, hi.y - lo.y),
                0.0,
                Vec2::new(hi.x, lo.y),
            ),
            ..default()
        });
        let shown = MeshMaterial3d(picture.clone());
        let plain = plain.clone();
        commands
            .entity(quad)
            .insert((shown, Glass { plain, picture }));
    }
    let (sun, light) = *sun;
    commands.spawn((
        MirrorSun,
        DirectionalLight {
            shadow_maps_enabled: shadowed,
            ..light.clone()
        },
        shadows(far),
        RenderLayers::layer(LAYER),
        ChildOf(sun),
    ));
    // The main view's light and haze, without the effects too fine to see
    // in a mirror.
    commands
        .spawn((
            MirrorView,
            Camera3d::default(),
            Camera {
                order: -1,
                ..default()
            },
            RenderTarget::Image(image.into()),
            Projection::from(PerspectiveProjection {
                fov: FOV,
                aspect_ratio: ASPECT,
                near: 0.05,
                far,
                ..default()
            }),
            sky::view(),
            RenderLayers::layer(LAYER),
            rear,
            ChildOf(ready.entity),
        ))
        .remove::<(
            Bloom,
            Smaa,
            ScreenSpaceAmbientOcclusion,
            DepthPrepass,
            NormalPrepass,
        )>()
        // They borrow the main view's kept light from the sky.
        .insert(sky::kept_sky_tables());
}

/// The part of the rear camera's image, as texture coordinates from its top
/// left, that a view turned `mirror`, `fov` high and `aspect` times as wide,
/// takes in. The rear camera is turned `rear`.
fn window(rear: Quat, mirror: Quat, fov: f32, aspect: f32) -> (Vec2, Vec2) {
    let (t, a, s) = ((FOV / 2.0).tan(), ASPECT, (fov / 2.0).tan());
    let corners = [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)].map(|(x, y)| {
        let d = rear.inverse() * (mirror * Vec3::new(x * s * aspect, y * s, -1.0));
        Vec2::new(
            0.5 + d.x / -d.z / (2.0 * t * a),
            0.5 - d.y / -d.z / (2.0 * t),
        )
    });
    corners.iter().fold((Vec2::MAX, Vec2::MIN), |(lo, hi), c| {
        (lo.min(*c), hi.max(*c))
    })
}

/// The glass quad's right and up edges, from its texture coordinates.
fn extent(mesh: &Mesh) -> Option<(Vec3, Vec3)> {
    let at = mesh.attribute(Mesh::ATTRIBUTE_POSITION)?.as_float3()?;
    let Some(VertexAttributeValues::Float32x2(uv)) = mesh.attribute(Mesh::ATTRIBUTE_UV_0) else {
        return None;
    };
    // The middle of the side at 1 less the middle of the side at 0; v runs down.
    let edge = |side: fn([f32; 2]) -> f32| {
        let middle = |end: f32| {
            let corners = at.iter().zip(uv).filter(|(_, t)| side(**t).round() == end);
            let (lo, hi) = corners.fold((Vec3::MAX, Vec3::MIN), |(lo, hi), (p, _)| {
                (lo.min(Vec3::from(*p)), hi.max(Vec3::from(*p)))
            });
            (lo + hi) / 2.0
        };
        middle(1.0) - middle(0.0)
    };
    Some((edge(|t| t[0]), -edge(|t| t[1])))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mirrors_follow_a_quality_change_after_they_are_built() {
        let mut app = App::new();
        app.insert_resource(MirrorQuality::High)
            .init_resource::<View>()
            .init_resource::<Assets<Image>>()
            .add_systems(Update, follow_quality);
        let size = image_size(settings(MirrorQuality::High).unwrap().density);
        let image = app
            .world_mut()
            .resource_mut::<Assets<Image>>()
            .add(Image::new_target_texture(
                size.width,
                size.height,
                TextureFormat::Rgba8UnormSrgb,
                None,
            ));
        let view = app
            .world_mut()
            .spawn((
                MirrorView,
                RenderTarget::Image(image.clone().into()),
                Projection::from(PerspectiveProjection::default()),
                Camera::default(),
            ))
            .id();
        let sun = app
            .world_mut()
            .spawn((MirrorSun, shadows(300.0), DirectionalLight::default()))
            .id();
        app.update();
        *app.world_mut().resource_mut::<MirrorQuality>() = MirrorQuality::Low;
        let mut drawn_frames = 0;
        for _ in 0..4 {
            app.update();
            drawn_frames += usize::from(app.world().get::<Camera>(view).unwrap().is_active);
        }
        let low = settings(MirrorQuality::Low).unwrap();
        let world = app.world();
        let drawn = world.resource::<Assets<Image>>().get(&image).unwrap();
        assert_eq!(drawn.texture_descriptor.size, image_size(low.density));
        let Projection::Perspective(p) = world.get::<Projection>(view).unwrap() else {
            panic!("not perspective");
        };
        assert_eq!(p.far, low.far);
        let reach = world.get::<CascadeShadowConfig>(sun).unwrap().bounds[0];
        assert!(reach <= low.far, "{reach}");
        // At Low, drawn every other frame and without its sun's shadows.
        assert_eq!(drawn_frames, 2);
        assert!(
            !world
                .get::<DirectionalLight>(sun)
                .unwrap()
                .shadow_maps_enabled
        );
    }

    #[test]
    fn mirrors_rest_behind_the_car_and_are_drawn_in_the_first_frame_back() {
        for (quality, every) in [(MirrorQuality::Low, 2), (MirrorQuality::Medium, 1)] {
            let mirror = settings(quality).unwrap();
            let (mut before, mut drew) = (false, false);
            let mut frames = |seen: bool| {
                [(); 4].map(|()| {
                    drew = draws(&mirror, seen, before, drew);
                    before = seen;
                    drew
                })
            };
            for _ in 0..3 {
                let drawn = frames(true);
                assert!(drawn[0], "{quality:?}");
                assert_eq!(drawn.iter().filter(|&&d| d).count(), 4 / every);
                assert_eq!(frames(false), [false; 4]);
            }
        }
    }

    #[test]
    fn the_glass_is_plain_from_behind_the_car() {
        let mut app = App::new();
        app.init_resource::<MirrorQuality>()
            .init_resource::<View>()
            .init_resource::<Assets<Image>>()
            .add_systems(Update, follow_quality);
        let mut materials = Assets::<StandardMaterial>::default();
        let [plain, picture] = [(); 2].map(|()| materials.add(StandardMaterial::default()));
        let glass = Glass {
            plain: plain.clone(),
            picture: picture.clone(),
        };
        let quad = app
            .world_mut()
            .spawn((glass, MeshMaterial3d(picture.clone())))
            .id();
        for (chase, shown) in [(false, &picture), (true, &plain), (false, &picture)] {
            app.world_mut().resource_mut::<View>().chase = chase;
            app.update();
            let material = app.world().get::<MeshMaterial3d<StandardMaterial>>(quad);
            assert_eq!(&material.unwrap().0, shown, "{chase}");
        }
    }

    #[test]
    fn mirrors_cost_less_at_each_lower_level() {
        let levels = [
            MirrorQuality::Low,
            MirrorQuality::Medium,
            MirrorQuality::High,
        ];
        let [low, medium, high] = levels.map(|q| settings(q).unwrap());
        for (lower, higher) in [(low, medium), (medium, high)] {
            assert!(lower.density <= higher.density && lower.far <= higher.far);
            assert!(lower.shadows <= higher.shadows && lower.halved >= higher.halved);
        }
    }

    #[test]
    fn mirrors_see_their_part_of_the_rear_view() {
        let rear = Transform::default().looking_to(Vec3::Z, Vec3::Y).rotation;
        let (lo, hi) = window(rear, rear, FOV, ASPECT);
        assert!(lo.abs().max_element() < 1e-5 && (hi - Vec2::ONE).abs().max_element() < 1e-5);
        // Half as tall, in the middle; turned to the car's right, on the left of the image.
        let (lo, hi) = window(rear, rear, FOV / 2.0, 1.0);
        assert!((lo + hi - Vec2::ONE).length() < 1e-5 && hi.y - lo.y < 0.55);
        let right = Transform::default()
            .looking_to(Vec3::new(0.15, 0.0, 1.0), Vec3::Y)
            .rotation;
        let (lo, hi) = window(rear, right, 0.1, 1.0);
        assert!(hi.x < 0.5 && lo.x > 0.0, "{lo} {hi}");
    }

    #[test]
    fn glass_extent_from_texture_coordinates() {
        // A 0.2 by 0.1 m quad facing +z, its corners in any order, one repeated.
        let corners = [
            ([0.1, -0.05, 0.0], [1.0, 1.0]),
            ([-0.1, 0.05, 0.0], [0.0, 0.0]),
            ([-0.1, -0.05, 0.0], [0.0, 1.0]),
            ([0.1, 0.05, 0.0], [1.0, 0.0]),
            ([-0.1, 0.05, 0.0], [0.0, 0.0]),
        ];
        let mesh = Mesh::new(
            bevy::mesh::PrimitiveTopology::TriangleList,
            bevy::asset::RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, corners.map(|c| c.0).to_vec())
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, corners.map(|c| c.1).to_vec());
        let (right, up) = extent(&mesh).unwrap();
        assert!(right.distance(Vec3::X * 0.2) < 1e-6, "{right}");
        assert!(up.distance(Vec3::Y * 0.1) < 1e-6, "{up}");
        assert_eq!(right.cross(up).normalize(), Vec3::Z);
    }
}
