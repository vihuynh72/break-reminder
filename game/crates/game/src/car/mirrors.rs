//! Live mirrors. One camera behind the car draws the road behind into an
//! image, and each mirror's glass shows, mirrored, the part of it the glass
//! reflects to the driver's eye. Each view costs a set of passes, so the
//! three mirrors share one, and the quality level sets how sharp and how
//! far it sees. It draws its own layer, lit by its own copy of the sun with
//! cheaper shadows (see [`LAYER`]), and works the sky out coarsely.

use super::model::EYE;
use crate::world::sky::{self, Sun};
use bevy::{
    anti_alias::smaa::Smaa,
    camera::{visibility::RenderLayers, RenderTarget},
    core_pipeline::prepass::{DepthPrepass, NormalPrepass},
    light::CascadeShadowConfigBuilder,
    math::Affine2,
    mesh::VertexAttributeValues,
    pbr::{AtmosphereSettings, ScreenSpaceAmbientOcclusion},
    post_process::bloom::Bloom,
    prelude::*,
    render::render_resource::TextureFormat,
    world_serialization::WorldInstanceReady,
};

/// The layer the mirrors' camera draws. Every mesh is on it as well as on
/// the default layer, but the main view's sun is not: the engine draws a
/// sun's full set of shadow maps for each view it lights, which took a third
/// of the frame for the mirrors. A copy of the sun on this layer lights the
/// mirrors and casts shadows in one cascade, as far as they see.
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

/// The mirrors' camera at a quality level: pixels per degree of its view,
/// where the main view at 1080 lines has about 25, and how far it sees, m.
fn settings(quality: MirrorQuality) -> Option<(f32, f32)> {
    match quality {
        MirrorQuality::Off => None,
        MirrorQuality::Low => Some((6.0, 100.0)),
        MirrorQuality::Medium => Some((12.0, 150.0)),
        MirrorQuality::High => Some((24.0, 300.0)),
    }
}

/// Mirror nodes and how many times wider than a flat mirror's each one
/// shows, the passenger side being convex.
const MIRRORS: [(&str, f32); 3] = [
    ("mirror_center", 1.0),
    ("mirror_left", 2.0),
    ("mirror_right", 3.5),
];
/// The camera in the model's frame: behind the tail at the driver's eye
/// height, looking back. Its vertical field of view, rad, and width over
/// height, which just take in what the three mirrors show; the less it
/// sees, the less it costs.
const REAR: Vec3 = Vec3::new(0.0, EYE.y, 2.4);
const FOV: f32 = 0.30;
const ASPECT: f32 = 2.1;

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
    mut commands: Commands,
) {
    let Some((density, far)) = settings(*quality) else {
        return;
    };
    let height = (FOV.to_degrees() * density).round();
    let image = images.add(Image::new_target_texture(
        (height * ASPECT) as u32,
        height as u32,
        TextureFormat::Rgba8UnormSrgb,
        None,
    ));
    let rear = Transform::from_translation(REAR).looking_to(Vec3::Z, Vec3::Y);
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
        let from_eye = at.translation - EYE;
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
        commands
            .entity(quad)
            .insert(MeshMaterial3d(materials.add(StandardMaterial {
                base_color_texture: Some(image.clone()),
                unlit: true,
                // Left and right swap in a mirror.
                uv_transform: Affine2::from_scale_angle_translation(
                    Vec2::new(lo.x - hi.x, hi.y - lo.y),
                    0.0,
                    Vec2::new(hi.x, lo.y),
                ),
                ..default()
            })));
    }
    let (sun, light) = *sun;
    commands.spawn((
        DirectionalLight {
            shadow_maps_enabled: true,
            ..light.clone()
        },
        CascadeShadowConfigBuilder {
            num_cascades: 1,
            maximum_distance: far,
            ..default()
        }
        .build(),
        RenderLayers::layer(LAYER),
        ChildOf(sun),
    ));
    // The main view's light and haze, without the effects too fine to see
    // in a mirror.
    commands
        .spawn((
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
        // A quarter of the main view's samples or fewer: the sky shows in a
        // thin strip, small.
        .insert(AtmosphereSettings {
            transmittance_lut_size: UVec2::new(128, 64),
            transmittance_lut_samples: 20,
            multiscattering_lut_size: UVec2::new(16, 16),
            multiscattering_lut_dirs: 32,
            multiscattering_lut_samples: 10,
            sky_view_lut_size: UVec2::new(100, 50),
            sky_view_lut_samples: 8,
            aerial_view_lut_size: UVec3::new(16, 16, 16),
            aerial_view_lut_samples: 5,
            ..default()
        });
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
