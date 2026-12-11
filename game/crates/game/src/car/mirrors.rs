//! Live mirrors. A camera at each mirror's glass draws what the glass
//! reflects to the driver's eye into a small image, shown mirrored on it.

use super::model::EYE;
use crate::world::sky;
use bevy::{
    camera::RenderTarget, math::Affine2, mesh::VertexAttributeValues, prelude::*,
    render::render_resource::TextureFormat, world_serialization::WorldInstanceReady,
};

/// Mirror nodes; how many times wider than a flat mirror's each one shows,
/// the passenger side being convex; and the height of its image in pixels.
const MIRRORS: [(&str, f32, u32); 3] = [
    ("mirror_center", 1.0, 128),
    ("mirror_left", 2.0, 64),
    ("mirror_right", 3.5, 64),
];

/// Which mirror draws on each frame of a cycle: the rear-view mirror every
/// other frame, each side mirror every fourth. A mirror's view costs about
/// as much as the main view, shadows and all, so only one draws a frame.
const TURNS: [usize; 4] = [0, 1, 0, 2];

/// A mirror's camera, by its place in [`MIRRORS`].
#[derive(Component)]
pub struct MirrorCamera(usize);

pub fn take_turns(mut frame: Local<usize>, mut cameras: Query<(&MirrorCamera, &mut Camera)>) {
    *frame = (*frame + 1) % TURNS.len();
    for (mirror, mut camera) in &mut cameras {
        let on = mirror.0 == TURNS[*frame];
        if camera.is_active != on {
            camera.is_active = on;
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
    mut commands: Commands,
) {
    for node in children.iter_descendants(ready.entity) {
        let Ok((name, at)) = nodes.get(node) else {
            continue;
        };
        let Some(index) = MIRRORS.iter().position(|m| m.0 == name.as_str()) else {
            continue;
        };
        let (_, wide, height) = MIRRORS[index];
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
        let look = from_eye.reflect(normal);
        let fov = 2.0 * (up.length() / 2.0 / from_eye.length()).atan() * wide;
        let width = (height as f32 * right.length() / up.length()).round() as u32;
        let image = images.add(Image::new_target_texture(
            width,
            height,
            TextureFormat::Rgba8UnormSrgb,
            None,
        ));
        commands
            .entity(quad)
            .insert(MeshMaterial3d(materials.add(StandardMaterial {
                base_color_texture: Some(image.clone()),
                unlit: true,
                // Left and right swap in a mirror.
                uv_transform: Affine2::from_scale_angle_translation(
                    Vec2::new(-1.0, 1.0),
                    0.0,
                    Vec2::X,
                ),
                ..default()
            })));
        commands.spawn((
            MirrorCamera(index),
            Camera3d::default(),
            Camera {
                order: -1,
                ..default()
            },
            RenderTarget::Image(image.into()),
            Projection::from(PerspectiveProjection {
                fov,
                near: 0.05,
                far: 600.0,
                ..default()
            }),
            Msaa::Off,
            sky::view(),
            Transform::from_translation(at.translation).looking_to(look, Vec3::Y),
            ChildOf(ready.entity),
        ));
    }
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
