//! Clear daylight: the sun with shadows, a physical sky and distance fog.

use bevy::{
    camera::Exposure,
    light::{
        atmosphere::ScatteringMedium, light_consts::lux, Atmosphere, AtmosphereEnvironmentMapLight,
        CascadeShadowConfigBuilder,
    },
    pbr::AtmosphereSettings,
    prelude::*,
};
use std::f32::consts::FRAC_PI_4;

pub fn setup(mut commands: Commands, mut media: ResMut<Assets<ScatteringMedium>>) {
    commands.spawn(Atmosphere::earth(
        media.add(ScatteringMedium::earth(256, 256)),
    ));
    commands.spawn((
        DirectionalLight {
            // Unfiltered sunlight: the atmosphere dims and tints it.
            illuminance: lux::RAW_SUNLIGHT,
            shadow_maps_enabled: true,
            ..default()
        },
        // Mid-afternoon: 40 degrees up, in the south-west.
        Transform::from_rotation(Quat::from_euler(
            EulerRot::YXZ,
            -FRAC_PI_4,
            -40f32.to_radians(),
            0.0,
        )),
        CascadeShadowConfigBuilder {
            num_cascades: 4,
            first_cascade_far_bound: 20.0,
            maximum_distance: 400.0,
            ..default()
        }
        .build(),
    ));
}

/// The camera components that show the sky, light the shade from it and fade
/// the distance, where the loaded tiles end.
pub fn view() -> impl Bundle {
    (
        AtmosphereSettings::default(),
        AtmosphereEnvironmentMapLight::default(),
        Exposure { ev100: 13.0 },
        DistanceFog {
            color: Color::srgb(0.78, 0.83, 0.88),
            falloff: FogFalloff::from_visibility(2_000.0),
            ..default()
        },
    )
}
