//! The car's windows: every car's `glass`, seen from both sides.
//!
//! Blended the plain way, the renderer scales what a window reflects by how
//! opaque it is, so clear glass reflected almost nothing and, from outside,
//! read as an open hole: the coupe looked like a convertible. Premultiplied,
//! the outside keeps its reflection of the sky whole, brighter towards
//! grazing angles, as real glass does, while passing the share of what is
//! behind it that the model gives. From inside, that reflection washed the
//! road ahead out white, so the inside is a second, faint face: a light tint
//! and no reflection, enough that a window reads as glass and not as a gap.
//!
//! Both faces are shaded with their own normals (see [`OwnNormals`]).

use bevy::{
    camera::visibility::RenderLayers,
    gltf::GltfMaterialName,
    light::NotShadowCaster,
    mesh::MeshVertexBufferLayoutRef,
    pbr::{ExtendedMaterial, MaterialExtension, MaterialExtensionKey, MaterialExtensionPipeline},
    prelude::*,
    render::render_resource::{
        AsBindGroup, Face, RenderPipelineDescriptor, SpecializedMeshPipelineError,
    },
    shader::ShaderDefVal,
    world_serialization::WorldInstanceReady,
};

/// The material of both faces of the glass.
pub type Glass = ExtendedMaterial<StandardMaterial, OwnNormals>;

/// With a normal prepass, the renderer shades every surface with the normal
/// the prepass left at its pixel, which for a see-through surface is the
/// normal of whatever opaque surface is behind it. A window then reflected
/// the sky as if it were shaped like the seats behind it, so even a dark,
/// heavily tinted pane showed the cabin as through an open roof. This keeps
/// the glass's own normals.
#[derive(Asset, AsBindGroup, Reflect, Debug, Clone, Default)]
pub struct OwnNormals {}

impl MaterialExtension for OwnNormals {
    fn specialize(
        _pipeline: &MaterialExtensionPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        _key: MaterialExtensionKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        let prepass = ShaderDefVal::from("LOAD_PREPASS_NORMALS");
        if let Some(fragment) = &mut descriptor.fragment {
            fragment.shader_defs.retain(|def| *def != prepass);
        }
        Ok(())
    }
}

fn own_normals(base: StandardMaterial) -> Glass {
    ExtendedMaterial {
        base,
        extension: OwnNormals {},
    }
}

/// Reflectance of plain glass outside (the renderer fades a reflection out
/// under 0.35), and how smooth it is.
const REFLECTANCE: f32 = 0.5;
const ROUGHNESS: f32 = 0.05;
/// How much of the view a window's inside face takes, of its tint.
const INSIDE: f32 = 0.15;

/// The outside of the glass, whatever its tint: drawn from outside only.
pub fn outside(glass: &mut StandardMaterial) {
    glass.alpha_mode = AlphaMode::Premultiplied;
    glass.reflectance = REFLECTANCE;
    glass.perceptual_roughness = ROUGHNESS;
    glass.metallic = 0.0;
    glass.double_sided = false;
    glass.cull_mode = Some(Face::Back);
}

/// The inside of the glass, from its outside: drawn from inside only.
pub fn inside(glass: &StandardMaterial) -> StandardMaterial {
    StandardMaterial {
        base_color: glass.base_color.with_alpha(INSIDE),
        alpha_mode: AlphaMode::Blend,
        cull_mode: Some(Face::Front),
        reflectance: 0.0,
        perceptual_roughness: 1.0,
        ..default()
    }
}

/// One window as the wedge's cabin has it, both faces: colored by vertex,
/// which the other cars' glass is not. The first change to that car froze
/// the frame it appeared in.
pub fn sample(world: &mut World, stands: [Entity; 2]) -> bool {
    let pane = Plane3d::default().mesh().build();
    let white = vec![[1.0f32; 4]; pane.count_vertices()];
    let pane = pane.with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, white);
    let pane = world.resource_mut::<Assets<Mesh>>().add(pane);
    let mut out = StandardMaterial::default();
    outside(&mut out);
    let face = inside(&out);
    let mut glass = world.resource_mut::<Assets<Glass>>();
    let faces = [out, face].map(|m| glass.add(own_normals(m)));
    for stand in stands {
        for face in &faces {
            world.spawn((
                Mesh3d(pane.clone()),
                MeshMaterial3d(face.clone()),
                NotShadowCaster,
                ChildOf(stand),
            ));
        }
    }
    true
}

/// Finishes the model's glass, and gives each window its inside face.
pub fn tag(
    ready: On<WorldInstanceReady>,
    children: Query<&Children>,
    surfaces: Query<(
        &GltfMaterialName,
        &MeshMaterial3d<StandardMaterial>,
        &Mesh3d,
        &Name,
    )>,
    standard: Res<Assets<StandardMaterial>>,
    mut glass: ResMut<Assets<Glass>>,
    mut commands: Commands,
) {
    let mut faces = None;
    for e in children.iter_descendants(ready.entity) {
        let Ok((name, material, mesh, part)) = surfaces.get(e) else {
            continue;
        };
        if name.0 != "glass" {
            continue;
        }
        let faces = faces.get_or_insert_with(|| {
            let mut out = standard.get(&material.0)?.clone();
            outside(&mut out);
            let face = inside(&out);
            Some((glass.add(own_normals(out)), glass.add(own_normals(face))))
        });
        let Some((out, face)) = faces.clone() else {
            continue;
        };
        commands
            .entity(e)
            .remove::<MeshMaterial3d<StandardMaterial>>()
            .insert(MeshMaterial3d(out));
        // Its own layer, so the mirrors' camera, which sees out from inside
        // the car, is not tinted by it.
        let inner = commands
            .spawn((
                Mesh3d(mesh.0.clone()),
                MeshMaterial3d(face),
                RenderLayers::layer(0),
                ChildOf(e),
            ))
            .id();
        // Glass within the cabin is in the body's shadow already. Only one
        // car has any, and its own would take pipelines no other car makes.
        if part.starts_with("interior") {
            for face in [e, inner] {
                commands.entity(face).insert(NotShadowCaster);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn glass_reads_as_glass_from_both_sides() {
        let mut glass = StandardMaterial {
            base_color: Color::srgba(0.05, 0.08, 0.09, 0.32),
            alpha_mode: AlphaMode::Blend,
            ..default()
        };
        outside(&mut glass);
        // Blended, the reflection would be scaled by the 0.32 alpha.
        assert_eq!(glass.alpha_mode, AlphaMode::Premultiplied);
        assert!(glass.reflectance >= 0.35 && glass.perceptual_roughness < 0.1);
        assert_eq!(glass.cull_mode, Some(Face::Back));
        // The tint and how much it lets through are the model's.
        assert_eq!(glass.base_color.alpha(), 0.32);
        // Inside, the other faces: a faint tint and no reflection.
        let face = inside(&glass);
        assert_eq!(face.cull_mode, Some(Face::Front));
        assert!(face.base_color.alpha() > 0.0 && face.base_color.alpha() < 0.25);
        assert_eq!(face.reflectance, 0.0);
    }
}
