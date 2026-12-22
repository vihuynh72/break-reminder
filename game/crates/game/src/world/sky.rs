//! Afternoon light: a low, warm sun from the south-west with soft shadows, a
//! physical sky that also lights the shade, sunlight thrown back from the
//! ground, ambient occlusion, a little bloom, filmic tone mapping, an
//! exposure that follows the eye between shade and sun, and haze the color
//! of the horizon that thickens with distance over plain ground. The
//! quality level decides which of the costly parts are drawn.

use crate::car::mirrors::MirrorQuality;
use crate::ipc::Received;
use crate::origin::{OriginFocus, WorldPos};
use bevy::{
    anti_alias::smaa::{Smaa, SmaaPreset},
    asset::RenderAssetUsages,
    camera::{visibility::RenderLayers, Exposure},
    core_pipeline::prepass::{DepthPrepass, NormalPrepass},
    curve::cubic_splines::LinearSpline,
    light::{
        atmosphere::ScatteringMedium, light_consts::lux, Atmosphere, AtmosphereEnvironmentMapLight,
        CascadeShadowConfigBuilder, Cascades, DirectionalLightShadowMap, EnvironmentMapLight,
        NotShadowCaster, ShadowFilteringMethod,
    },
    math::{vec2, DVec3},
    pbr::{
        AtmosphereSettings, ScreenSpaceAmbientOcclusion, ScreenSpaceAmbientOcclusionQualityLevel,
    },
    post_process::{
        auto_exposure::{AutoExposure, AutoExposureCompensationCurve},
        bloom::Bloom,
    },
    prelude::*,
    render::{
        render_resource::{
            Extent3d, TextureDimension, TextureFormat, TextureUsages, TextureViewDescriptor,
            TextureViewDimension,
        },
        view::{Msaa, Tonemapping},
    },
};
use pitstop_core::ipc::{Quality, ToGame};

/// The sun: this many degrees above the horizon, from this compass bearing.
/// Across the downtown grid, so every street gets long shadows.
const SUN_HEIGHT: f32 = 22.0;
const SUN_BEARING: f32 = 215.0;
/// The plain ground beyond the tiles: meters across, and its height, below
/// any ground the downtown map holds.
const FAR_GROUND: f32 = 60_000.0;
const FAR_GROUND_HEIGHT: f64 = 8.0;

/// The quality the picture is drawn at: from `--quality` until the app's
/// settings say otherwise. What each level draws, Low being the one that
/// must hold 60 frames a second on a base M1:
///
/// | | Low | Medium | High |
/// |---|---|---|---|
/// | World's pixels a point of the window (`screen`) | 1 | 1.25 | 2 |
/// | Sun's shadow map; cascades; reach, m | 1024; 2; 120 | 2048; 2; 200 | 4096; 4; 450 |
/// | Shadow edges | 2 by 2 hardware | 5 by 5 Gaussian | 5 by 5 Gaussian |
/// | Ambient occlusion | off | lower preset | 6 slices |
/// | Bloom | off | off | on |
/// | Edge smoothing (SMAA) | low | medium | high |
/// | Mirrors: pixels a degree; reach, m; shadows; drawn (`mirrors`) | 6; 100; none; every other frame | 12; 150; yes; every frame | 24; 300; yes; every frame |
/// | Parked cars in detail, then as boxes, to m (`props::Band`) | 25, 90 | 40, 140 | 55, 170 |
/// | Meters, hydrants, bins, benches, campus objects, m | 60 | 100 | 140 |
/// | Shelters, utility poles and wires, hedges, fences, phones, pylons, umbrellas, m | 150 | 220 | 320 |
/// | Light poles, campus lanterns, m | 160 | 220 | 260 |
/// | Signals, m | 290 | 480 | 600 |
/// | Trees in full, then as cards, to m (`trees`) | 50, 300 | 120, 450 | 400, 600 |
/// | People about the car, and how far out, m (`campus::people`) | 40, 110 | 80, 150 | 130, 190 |
///
/// Each module's tests hold its numbers falling from High to Low.
#[derive(Resource, Clone, Copy, PartialEq, Eq, Debug)]
pub struct Graphics(pub Quality);

/// The sun. The mirrors have their own copy (see `mirrors::LAYER`).
#[derive(Component)]
pub struct Sun;

/// How the exposure follows the scene, made once.
#[derive(Resource)]
pub struct Metering(AutoExposure);

pub fn setup(
    mut commands: Commands,
    mut media: ResMut<Assets<ScatteringMedium>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut curves: ResMut<Assets<AutoExposureCompensationCurve>>,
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
    commands.spawn((
        Sun,
        DirectionalLight {
            // Unfiltered sunlight: the atmosphere dims and warms it.
            illuminance: lux::RAW_SUNLIGHT,
            // Edges by the engine's Gaussian filter, steady with no
            // temporal pass. No screen-space contact shadows: their march is
            // dithered by noise only a temporal pass would average, and
            // without one it stipples the shade under corbels and sills.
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
    ));
    // The eye adapts two thirds of the way beyond a middle scene, so a
    // shaded street stays darker than a sunlit one.
    let curve = LinearSpline::new([vec2(-8.0, -3.8), vec2(-2.5, -2.0), vec2(8.0, 1.5)]);
    commands.insert_resource(Metering(AutoExposure {
        speed_brighten: 1.5,
        speed_darken: 1.0,
        metering_mask: images.add(metering_mask()),
        compensation_curve: curves.add(
            AutoExposureCompensationCurve::from_curve(curve)
                .expect("the exposure curve rises steadily"),
        ),
        ..default()
    }));
    commands.insert_resource(SkyLight(sky_light_maps(&mut images)));
}

/// The light from the sky, shared by every camera that shows the sky from
/// its first frame. The main camera's sky fills its maps while it forms.
/// A camera that drew a frame without it would have its meshes' pipelines
/// made again for that frame alone, which on a first start costs seconds.
#[derive(Resource)]
pub struct SkyLight(EnvironmentMapLight);

/// Empty maps for the sky's light, made as the engine makes them for a
/// light worked out from a sky of [`SKY_MAP`] pixels a side.
fn sky_light_maps(images: &mut Assets<Image>) -> EnvironmentMapLight {
    let mut cube = |side: u32, mips: u32| {
        let mut image = Image::new_uninit(
            Extent3d {
                width: side,
                height: side,
                depth_or_array_layers: 6,
            },
            TextureDimension::D2,
            TextureFormat::Rgba16Float,
            RenderAssetUsages::all(),
        );
        image.texture_descriptor.usage =
            TextureUsages::TEXTURE_BINDING | TextureUsages::STORAGE_BINDING;
        image.texture_descriptor.mip_level_count = mips;
        image.texture_view_descriptor = Some(TextureViewDescriptor {
            dimension: Some(TextureViewDimension::Cube),
            mip_level_count: Some(mips),
            ..default()
        });
        images.add(image)
    };
    EnvironmentMapLight {
        diffuse_map: cube(32, 1),
        specular_map: cube(SKY_MAP, SKY_MAP.ilog2() + 1),
        intensity: SKY_LIGHT,
        ..default()
    }
}

/// A column weighting the rows of the view the exposure is metered on: the
/// band the road ahead fills, seen through the windscreen from the seat,
/// fully; the sky above a third; the dashboard or the car's own tail below
/// hardly at all.
fn metering_mask() -> Image {
    const ROWS: u32 = 16;
    let data = (0..ROWS)
        .map(|y| match y {
            0..3 => 85,
            3..10 => 255,
            _ => 16,
        })
        .collect();
    Image::new(
        Extent3d {
            width: 1,
            height: ROWS,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::R8Unorm,
        RenderAssetUsages::RENDER_WORLD,
    )
}

/// The camera components that show the sky, light the shade and fade the
/// distance where the loaded tiles end, 1,000 to 1,400 m out. [`apply`]
/// adds the ones the quality level decides.
pub fn view() -> impl Bundle {
    (
        AtmosphereSettings::default(),
        // Sunlight thrown back by the ground and the facades into the shade;
        // the sky's blue light comes from the environment map.
        AmbientLight {
            color: Color::srgb(1.0, 0.92, 0.82),
            brightness: 26_500.0,
            ..default()
        },
        // Where the exposure starts; it then follows the scene.
        Exposure { ev100: 12.9 },
        Tonemapping::AcesFitted,
        // Ambient occlusion needs multisampling off; SMAA smooths the edges.
        Msaa::Off,
        DistanceFog {
            // The sky's color at the horizon, so the far city fades into it.
            color: Color::srgb(0.9, 0.93, 0.97),
            // Warm glow looking toward the sun.
            directional_light_color: Color::srgba(1.0, 0.86, 0.66, 0.5),
            directional_light_exponent: 12.0,
            // Squared, so the near city stays clear.
            falloff: FogFalloff::from_visibility_squared(3_200.0),
        },
    )
}

/// The sky's light has formed and is kept.
#[derive(Resource)]
pub struct KeptSky;

/// Frames the main camera has worked the sky's light out for since the
/// world loaded.
#[derive(Component)]
pub struct Forming(u32);

/// Frames the sky's light is worked out for once the world has loaded,
/// enough for its map to fill.
const FORMING: u32 = 30;
/// How strongly the sky lights the shade and shows in reflections. Glossy
/// paint takes most of its color in the shade from this, so stronger turns
/// red cars pink.
const SKY_LIGHT: f32 = 0.50;
/// Pixels a side of the sky the main camera works its light out from.
const SKY_MAP: u32 = 128;

/// Keeps the main camera's light from the sky once it has formed. The sky
/// does not change while the sun stands still, and working its light out
/// each frame costs more than any other effect.
pub fn keep_sky_light(mut commands: Commands, mut forming: Query<(Entity, &mut Forming)>) {
    if !crate::ipc::DRAWN.load(std::sync::atomic::Ordering::Relaxed) {
        return;
    }
    for (camera, mut frames) in &mut forming {
        frames.0 += 1;
        if frames.0 >= FORMING {
            commands.insert_resource(KeptSky);
            commands
                .entity(camera)
                .remove::<(AtmosphereEnvironmentMapLight, Forming)>()
                .insert(kept_sky_tables());
        }
    }
}

/// Gives the sky's light to every camera that shows the sky and lacks it:
/// each new one, and the main one again in the frame its sky's generator
/// goes, which takes the light with it.
pub fn lend_sky_light(
    mut commands: Commands,
    light: Res<SkyLight>,
    bare: Query<Entity, (With<AtmosphereSettings>, Without<EnvironmentMapLight>)>,
) {
    for camera in &bare {
        // A mirrors' camera goes with its car.
        commands.entity(camera).try_insert(light.0.clone());
    }
}

/// The sky's lookup tables once its light is kept: a quarter of the usual
/// sizes and samples. The light from the sky needs the full tables while it
/// forms, but the sky and haze drawn each frame look the same from these,
/// which take a third of the time to work out each frame.
pub fn kept_sky_tables() -> AtmosphereSettings {
    AtmosphereSettings {
        transmittance_lut_size: UVec2::new(128, 64),
        transmittance_lut_samples: 20,
        multiscattering_lut_size: UVec2::new(16, 16),
        multiscattering_lut_dirs: 32,
        multiscattering_lut_samples: 10,
        sky_view_lut_size: UVec2::new(200, 100),
        sky_view_lut_samples: 8,
        aerial_view_lut_size: UVec3::new(16, 16, 16),
        aerial_view_lut_samples: 5,
        ..default()
    }
}

/// Keeps each sun's shadow cascades only for the 3D cameras on its layers,
/// the only ones that draw its shadows. The engine builds a sun's cascades
/// for every active camera, the 2D overlays' too, and tests every mesh
/// against each of them on the main thread.
pub fn keep_own_cascades(
    mut suns: Query<(&mut Cascades, Option<&RenderLayers>), With<DirectionalLight>>,
    cameras: Query<Option<&RenderLayers>, With<Camera3d>>,
) {
    for (mut cascades, layers) in &mut suns {
        let layers = layers.cloned().unwrap_or_default();
        cascades.cascades.retain(|view, _| {
            cameras
                .get(*view)
                .is_ok_and(|seen| seen.cloned().unwrap_or_default().intersects(&layers))
        });
    }
}

/// The sun's shadow map size and cascades, and how far shadows reach, m.
/// The engine needs the size a power of two, or the cascades shift about.
fn shadow_settings(q: Quality) -> (usize, usize, f32) {
    match q {
        Quality::Low => (1024, 2, 120.0),
        Quality::Medium => (2048, 2, 200.0),
        Quality::High => (4096, 4, 450.0),
    }
}

/// Takes the quality from the app's settings.
pub fn settings(mut received: MessageReader<Received>, mut graphics: ResMut<Graphics>) {
    for Received(message) in received.read() {
        if let ToGame::Settings(s) = message {
            graphics.set_if_neq(Graphics(s.quality));
        }
    }
}

/// Sets the shadows, the mirrors and the main camera's effects for the
/// quality level, when it changes or a camera arrives. Every camera that
/// shows the sky follows the scene's brightness and is lit by the sky's
/// light; the main one works the light out.
#[allow(clippy::too_many_arguments)]
pub fn apply(
    mut commands: Commands,
    graphics: Res<Graphics>,
    metering: Res<Metering>,
    light: Res<SkyLight>,
    main: Query<Entity, (With<AtmosphereSettings>, With<OriginFocus>)>,
    added: Query<(Entity, Has<OriginFocus>), Added<AtmosphereSettings>>,
    sun: Single<Entity, With<Sun>>,
    mut shadow_map: ResMut<DirectionalLightShadowMap>,
    mut mirrors: ResMut<MirrorQuality>,
) {
    if !graphics.is_changed() && added.is_empty() {
        return;
    }
    let q = graphics.0;
    let (size, cascades, reach) = shadow_settings(q);
    shadow_map.size = size;
    commands.entity(*sun).insert(
        CascadeShadowConfigBuilder {
            num_cascades: cascades,
            first_cascade_far_bound: 18.0,
            maximum_distance: reach,
            overlap_proportion: 0.3,
            ..default()
        }
        .build(),
    );
    mirrors.set_if_neq(match q {
        Quality::Low => MirrorQuality::Low,
        Quality::Medium => MirrorQuality::Medium,
        Quality::High => MirrorQuality::High,
    });
    for (camera, is_main) in &added {
        let mut camera = commands.entity(camera);
        // A mirrors' camera goes with its car.
        camera.try_insert((metering.0.clone(), light.0.clone()));
        if is_main {
            // Its sky fills the shared maps the camera already has.
            camera.insert((
                AtmosphereEnvironmentMapLight {
                    intensity: SKY_LIGHT,
                    size: UVec2::splat(SKY_MAP),
                    ..default()
                },
                Forming(0),
            ));
        }
    }
    for camera in &main {
        let mut camera = commands.entity(camera);
        camera.insert((
            Smaa {
                preset: match q {
                    Quality::Low => SmaaPreset::Low,
                    Quality::Medium => SmaaPreset::Medium,
                    Quality::High => SmaaPreset::High,
                },
            },
            // At Low one hardware-filtered sample a pixel. The main pass
            // samples the sun's shadow at every pixel, and again at every
            // layer of leaf cards, so the Gaussian's many samples cost most
            // there; its shade is crisper and steps at the map's texels.
            match q {
                Quality::Low => ShadowFilteringMethod::Hardware2x2,
                _ => ShadowFilteringMethod::Gaussian,
            },
        ));
        // Fewer samples than High's leave grain on the car's paint and trim,
        // which fill much of the driver's view; Medium takes the engine's
        // own lower setting for its cost. Bloom at 0.06 shows only at High.
        let quality_level = match q {
            Quality::Low => {
                camera.remove::<(
                    Bloom,
                    ScreenSpaceAmbientOcclusion,
                    DepthPrepass,
                    NormalPrepass,
                )>();
                continue;
            }
            Quality::Medium => {
                camera.remove::<Bloom>();
                ScreenSpaceAmbientOcclusionQualityLevel::Medium
            }
            Quality::High => {
                camera.insert(Bloom {
                    intensity: 0.06,
                    ..Bloom::NATURAL
                });
                ScreenSpaceAmbientOcclusionQualityLevel::Custom {
                    slice_count: 6,
                    samples_per_slice_side: 3,
                }
            }
        };
        camera.insert(ScreenSpaceAmbientOcclusion {
            quality_level,
            radius: 1.2,
            ..default()
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shadows_cost_less_at_each_lower_level() {
        let [low, medium, high] =
            [Quality::Low, Quality::Medium, Quality::High].map(shadow_settings);
        for (lower, higher) in [(low, medium), (medium, high)] {
            assert!(lower.0 <= higher.0 && lower.1 <= higher.1 && lower.2 <= higher.2);
        }
        for (size, ..) in [low, medium, high] {
            assert!(size.is_power_of_two(), "{size}");
        }
    }

    #[test]
    fn suns_keep_cascades_only_for_the_cameras_they_light() {
        let mut app = App::new();
        app.add_systems(Update, keep_own_cascades);
        let world = app.world_mut();
        let main = world.spawn(Camera3d::default()).id();
        let mirrors = world
            .spawn((Camera3d::default(), RenderLayers::layer(2)))
            .id();
        let overlay = world.spawn(Camera2d).id();
        let every = || Cascades {
            cascades: [main, mirrors, overlay]
                .into_iter()
                .map(|view| (view, Vec::new()))
                .collect(),
        };
        let sun = world.spawn((DirectionalLight::default(), every())).id();
        let mirror_sun = world
            .spawn((DirectionalLight::default(), every(), RenderLayers::layer(2)))
            .id();
        app.update();
        let kept = |light| {
            let cascades = &app.world().get::<Cascades>(light).unwrap().cascades;
            cascades.keys().copied().collect::<Vec<_>>()
        };
        assert_eq!(kept(sun), [main]);
        assert_eq!(kept(mirror_sun), [mirrors]);
    }
}
