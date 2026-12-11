//! Afternoon light: a low, warm sun from the south-west with soft shadows, a
//! physical sky, sunlight thrown back into the shade, ambient occlusion, a
//! little bloom, filmic tone mapping, and haze that thickens with distance
//! over plain ground out to the horizon.

use crate::origin::WorldPos;
use bevy::{
    anti_alias::smaa::{Smaa, SmaaPreset},
    camera::Exposure,
    light::{
        atmosphere::ScatteringMedium, light_consts::lux, Atmosphere, AtmosphereEnvironmentMapLight,
        CascadeShadowConfigBuilder, DirectionalLightShadowMap, NotShadowCaster,
    },
    math::DVec3,
    pbr::{
        AtmosphereSettings, ScreenSpaceAmbientOcclusion, ScreenSpaceAmbientOcclusionQualityLevel,
    },
    post_process::bloom::Bloom,
    prelude::*,
    render::view::{Msaa, Tonemapping},
};

/// The sun: this many degrees above the horizon, from this compass bearing.
/// Across the downtown grid, so every street gets long shadows.
const SUN_HEIGHT: f32 = 22.0;
const SUN_BEARING: f32 = 215.0;
/// The plain ground beyond the tiles: meters across, and its height, below
/// any ground the downtown map holds.
const FAR_GROUND: f32 = 60_000.0;
const FAR_GROUND_HEIGHT: f64 = 8.0;

pub fn setup(
    mut commands: Commands,
    mut media: ResMut<Assets<ScatteringMedium>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn(Atmosphere::earth(
        media.add(ScatteringMedium::earth(256, 256)),
    ));
    // Plain ground under the loaded tiles out to the horizon, where the fog
    // takes it, so the sky's own dark ground never shows past their edge.
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(FAR_GROUND, FAR_GROUND))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.42, 0.42, 0.38),
            perceptual_roughness: 1.0,
            ..default()
        })),
        WorldPos(DVec3::Y * FAR_GROUND_HEIGHT),
        Transform::default(),
        NotShadowCaster,
    ));
    commands.insert_resource(DirectionalLightShadowMap { size: 4096 });
    commands.spawn((
        DirectionalLight {
            // Unfiltered sunlight: the atmosphere dims and warms it.
            illuminance: lux::RAW_SUNLIGHT,
            shadow_maps_enabled: true,
            ..default()
        },
        // Yaw 0 faces north (−Z) and turns toward the west; the light
        // shines away from the sun.
        Transform::from_rotation(Quat::from_euler(
            EulerRot::YXZ,
            (180.0 - SUN_BEARING).to_radians(),
            -SUN_HEIGHT.to_radians(),
            0.0,
        )),
        CascadeShadowConfigBuilder {
            num_cascades: 4,
            first_cascade_far_bound: 18.0,
            maximum_distance: 450.0,
            overlap_proportion: 0.3,
            ..default()
        }
        .build(),
    ));
}

/// The camera components that show the sky, light the shade, shade
/// creases, and fade the distance where the loaded tiles end, 1,000 to
/// 1,400 m out.
pub fn view() -> impl Bundle {
    (
        AtmosphereSettings::default(),
        // The sky alone leaves the shade dark and blue.
        AtmosphereEnvironmentMapLight {
            intensity: 0.7,
            ..default()
        },
        // Sunlight thrown back by the ground and the facades into the shade.
        AmbientLight {
            color: Color::srgb(1.0, 0.94, 0.86),
            brightness: 15_000.0,
            ..default()
        },
        Exposure { ev100: 12.9 },
        Tonemapping::AcesFitted,
        Bloom {
            intensity: 0.06,
            ..Bloom::NATURAL
        },
        // Ambient occlusion needs multisampling off; SMAA smooths the edges.
        Msaa::Off,
        Smaa {
            preset: SmaaPreset::High,
        },
        ScreenSpaceAmbientOcclusion {
            quality_level: ScreenSpaceAmbientOcclusionQualityLevel::Medium,
            radius: 1.2,
            ..default()
        },
        DistanceFog {
            color: Color::srgb(0.74, 0.79, 0.86),
            // Warm glow looking toward the sun.
            directional_light_color: Color::srgba(1.0, 0.86, 0.66, 0.5),
            directional_light_exponent: 12.0,
            // Squared, so the near city stays clear.
            falloff: FogFalloff::from_visibility_squared(2_600.0),
        },
    )
}
