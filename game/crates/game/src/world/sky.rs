//! The light of the hour: the sun where it stands over the city, or the
//! moon, with soft shadows, a physical sky that also lights the shade, light
//! thrown back from the ground, ambient occlusion, a little bloom, filmic
//! tone mapping, an exposure that follows the eye between shade and sun, and
//! haze the color of the horizon that thickens with distance over plain
//! ground. [`HOURS`] holds all that changes with the sun's height. The
//! quality level decides which of the costly parts are drawn.

use crate::car::mirrors::MirrorQuality;
use crate::clock::Daytime;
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
        NotShadowCaster, ShadowFilteringMethod, SunDisk,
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

/// The light at one height of the sun, in degrees. The exposure never
/// changes with the hour: the lights do, so the low sun is stronger here
/// than it is, and whatever glows by itself keeps one brightness all day.
#[derive(Clone, Copy)]
struct Light {
    height: f32,
    /// The sun's strength above the air, as a share of the true one.
    sun: f32,
    /// Light thrown back by the ground and the facades into the shade, and
    /// by night by the lamps of the whole city; the sky's blue light comes
    /// from the environment map.
    bounce: Color,
    brightness: f32,
    /// The sky's color at the horizon, so the far city fades into it, and
    /// the strength of the warm glow in it toward the sun.
    haze: Color,
    glow: f32,
    /// How bright the sky is beside the afternoon's.
    sky: f32,
}

/// From the afternoon down to the night. Higher suns light the city as the
/// first does, and deeper nights as the last.
const HOURS: [Light; 9] = [
    Light {
        height: 22.0,
        sun: 1.0,
        bounce: Color::srgb(1.0, 0.92, 0.82),
        brightness: 26_500.0,
        haze: Color::srgb(0.9, 0.93, 0.97),
        glow: 0.5,
        sky: 1.0,
    },
    Light {
        height: 10.0,
        sun: 1.1,
        bounce: Color::srgb(1.0, 0.90, 0.80),
        brightness: 21_000.0,
        haze: Color::srgb(0.90, 0.90, 0.90),
        glow: 0.45,
        sky: 0.75,
    },
    Light {
        height: 4.0,
        sun: 1.4,
        bounce: Color::srgb(1.0, 0.86, 0.76),
        brightness: 15_000.0,
        haze: Color::srgb(0.88, 0.80, 0.72),
        glow: 0.3,
        sky: 0.50,
    },
    Light {
        height: 0.0,
        sun: 2.4,
        bounce: Color::srgb(0.90, 0.85, 0.88),
        brightness: 9_000.0,
        haze: Color::srgb(0.72, 0.64, 0.60),
        glow: 0.05,
        sky: 0.18,
    },
    Light {
        height: -3.0,
        sun: 4.5,
        bounce: Color::srgb(0.80, 0.84, 1.0),
        brightness: 4_200.0,
        haze: Color::srgb(0.44, 0.46, 0.56),
        glow: 0.0,
        sky: 0.06,
    },
    Light {
        height: -6.0,
        sun: 13.0,
        bounce: Color::srgb(0.78, 0.80, 0.95),
        brightness: 2_200.0,
        haze: Color::srgb(0.19, 0.21, 0.30),
        glow: 0.0,
        sky: 0.018,
    },
    Light {
        height: MOONRISE,
        sun: 45.0,
        bounce: Color::srgb(0.82, 0.86, 1.0),
        brightness: 2_100.0,
        haze: Color::srgb(0.105, 0.11, 0.15),
        glow: 0.0,
        sky: 0.006,
    },
    Light {
        height: -13.0,
        sun: 45.0,
        bounce: Color::srgb(0.82, 0.88, 1.0),
        brightness: 2_000.0,
        haze: Color::srgb(0.095, 0.10, 0.135),
        glow: 0.0,
        sky: 0.005,
    },
    Light {
        height: -19.0,
        sun: 45.0,
        bounce: Color::srgb(0.90, 0.92, 1.0),
        brightness: 1_700.0,
        haze: Color::srgb(0.10, 0.10, 0.12),
        glow: 0.0,
        sky: 0.005,
    },
];

/// The sun's height when the moon takes over its light, the last of the
/// dusk gone, and the full moon's strength beside the sun's: far more than
/// it has, as an eye used to the dark sees it.
const MOONRISE: f32 = -9.5;
const MOON: f32 = 0.0015;

impl Light {
    /// The light with the sun `height` degrees up. What spans many times
    /// its size changes by shares, so it falls as evenly as the eye sees it.
    fn at(height: f32) -> Self {
        let below = HOURS.iter().position(|l| l.height <= height);
        let (a, b) = match below {
            Some(0) => (HOURS[0], HOURS[0]),
            Some(i) => (HOURS[i - 1], HOURS[i]),
            None => (HOURS[HOURS.len() - 1], HOURS[HOURS.len() - 1]),
        };
        let t = if a.height > b.height {
            (a.height - height) / (a.height - b.height)
        } else {
            0.0
        };
        let share = |a: f32, b: f32| a * (b / a).powf(t);
        Self {
            height,
            sun: share(a.sun, b.sun),
            bounce: a.bounce.mix(&b.bounce, t),
            brightness: share(a.brightness, b.brightness),
            haze: a.haze.mix(&b.haze, t),
            glow: a.glow.lerp(b.glow, t),
            sky: share(a.sky, b.sky),
        }
    }

    /// 0 with the sun up to 1 in the night, for the eye.
    fn dark(&self) -> f32 {
        (self.height / MOONRISE).clamp(0.0, 1.0)
    }
}

/// The plain ground beyond the tiles: meters across, and its height, below
/// any ground a map holds: it hides whatever lies under it from above, and
/// the land by the bay goes down to 11 m below the sea.
const FAR_GROUND: f32 = 60_000.0;
const FAR_GROUND_HEIGHT: f64 = -20.0;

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
    ));
    commands.insert_resource(Metering(AutoExposure {
        speed_brighten: 1.5,
        speed_darken: 1.0,
        metering_mask: images.add(metering_mask()),
        compensation_curve: curves.add(adapting(0.0)),
        ..default()
    }));
    commands.insert_resource(SkyLight(sky_light_maps(&mut images)));
}

/// How far the eye adapts to a scene, `dark` from 0 by day to 1 by night.
/// By day it goes two thirds of the way beyond a middle scene, so a shaded
/// street stays darker than a sunlit one. By night it hardly moves: the dark
/// stays dark, and a lit crossing does not dim the road beyond it.
fn adapting(dark: f32) -> AutoExposureCompensationCurve {
    // In steps of 1/256 stop, as the engine takes a curve only if its pieces
    // meet to the last bit, which sums of other fractions miss.
    let (day, night) = ([-3.8, -2.0, 1.5], [-6.0, -2.0, 1.5]);
    let y = |i: usize| (f32::lerp(day[i], night[i], dark) * 256.0).round() / 256.0;
    AutoExposureCompensationCurve::from_curve(LinearSpline::new([
        vec2(-8.0, y(0)),
        vec2(-2.5, y(1)),
        vec2(8.0, y(2)),
    ]))
    .expect("the exposure curve rises steadily")
}

/// Sets the light of the hour: for every sun and camera when the sun has
/// moved, and for a camera just arrived. It changes numbers alone, so it
/// makes no pipeline.
#[allow(clippy::too_many_arguments)]
pub fn follow(
    mut commands: Commands,
    daytime: Res<Daytime>,
    metering: Res<Metering>,
    kept: Option<Res<KeptSky>>,
    mut light: ResMut<SkyLight>,
    mut curves: ResMut<Assets<AutoExposureCompensationCurve>>,
    mut behind: ResMut<ClearColor>,
    mut suns: Query<&mut DirectionalLight>,
    mut sun: Single<(Entity, &mut Transform), With<Sun>>,
    mut cameras: Query<
        (
            &mut AmbientLight,
            &mut DistanceFog,
            Option<&mut EnvironmentMapLight>,
        ),
        With<AtmosphereSettings>,
    >,
    added: Query<(), Added<AtmosphereSettings>>,
    mut formed: Local<f32>,
    mut adapted: Local<f32>,
) {
    if !daytime.is_changed() && added.is_empty() {
        return;
    }
    let now = Light::at(daytime.height);
    // The full moon stands across the sky from the sun, and takes its place
    // when it has gone: one light and one set of shadows for both.
    let moon = daytime.height < MOONRISE;
    let (toward, strength, disk) = if moon {
        let up = ((MOONRISE - daytime.height) / 3.0).min(1.0);
        let disk = SunDisk {
            intensity: 0.02,
            ..SunDisk::EARTH
        };
        (-daytime.sun, MOON * up, disk)
    } else {
        (daytime.sun, now.sun, SunDisk::EARTH)
    };
    sun.1.look_to(-toward, Vec3::Y);
    commands.entity(sun.0).insert(disk);
    for mut sun in &mut suns {
        // Unfiltered: the atmosphere dims and warms it.
        sun.illuminance = lux::RAW_SUNLIGHT * strength;
    }
    // The engine draws the sky over its own dark gray, which shows as brown
    // once there is no light in the air: the night is drawn over black.
    let night = ((-daytime.height - 7.0) / 4.0).clamp(0.0, 1.0);
    behind.0 = ClearColor::default().0.mix(&Color::BLACK, night);
    // The sky the light was worked out from brightens and darkens.
    if kept.is_none() {
        *formed = now.sky;
    }
    // shortcut: its colors stay those it formed in; form it again if one
    // drive ever spans a whole dusk.
    light.0.intensity = SKY_LIGHT * now.sky / *formed;
    for (mut ambient, mut fog, map) in &mut cameras {
        (ambient.color, ambient.brightness) = (now.bounce, now.brightness);
        fog.color = now.haze;
        fog.directional_light_color.set_alpha(now.glow);
        if let Some(mut map) = map {
            map.intensity = light.0.intensity;
        }
    }
    if (now.dark() - *adapted).abs() > 0.01 {
        *adapted = now.dark();
        let _ = curves.insert(&metering.0.compensation_curve, adapting(*adapted));
    }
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
        // The hour sets these two's colors (see `follow`).
        AmbientLight::default(),
        // Where the exposure starts; it then follows the scene.
        Exposure { ev100: 12.9 },
        Tonemapping::AcesFitted,
        // Ambient occlusion needs multisampling off; SMAA smooths the edges.
        Msaa::Off,
        DistanceFog {
            // Warm glow looking toward the sun.
            directional_light_color: Color::srgba(1.0, 0.86, 0.66, 0.5),
            directional_light_exponent: 12.0,
            // Squared, so the near city stays clear.
            falloff: FogFalloff::from_visibility_squared(3_200.0),
            ..default()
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
/// hardly changes in one drive, and working its light out each frame costs
/// more than any other effect.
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

    /// `PITSTOP_PACK=<pack> cargo test -p pitstop-game no_land_lies_under
    /// -- --ignored`.
    #[test]
    #[ignore = "needs a map pack"]
    fn no_land_lies_under_the_far_ground() {
        use pitstop_map::tile::tile_of;
        use std::collections::BTreeSet;
        let pack = pitstop_map::pack::Pack::open(std::env::var("PITSTOP_PACK").unwrap()).unwrap();
        let graph = pack.graph();
        let road = || graph.segments.iter().flat_map(|s| &s.centerline);
        let tiles: BTreeSet<_> = road().map(|p| tile_of(p.x, p.z)).collect();
        let land = tiles
            .iter()
            .filter_map(|&(x, z)| pack.tile(x, z))
            .flat_map(|t| t.terrain.heights)
            .map(f64::from)
            .fold(f64::INFINITY, f64::min);
        let lowest = road().map(|p| p.y).fold(land, f64::min);
        println!("{} tiles, lowest at {lowest:.1} m", tiles.len());
        assert!(lowest > FAR_GROUND_HEIGHT + 1.0, "{lowest} m");
    }

    #[test]
    fn the_light_falls_evenly_from_the_afternoon_into_the_night() {
        assert!(HOURS.is_sorted_by(|a, b| a.height > b.height));
        // A 5 s step of the clock is at most 0.02° of sun.
        let step = 0.02;
        for i in 0..2_000 {
            let h = 22.5 - i as f32 * step;
            let (a, b) = (Light::at(h), Light::at(h - step));
            for (a, b) in [(a.brightness, b.brightness), (a.sky, b.sky)] {
                assert!(b <= a && b > 0.98 * a, "{a} to {b} at {h}");
            }
            let haze = |l: Light| l.haze.to_linear().luminance();
            assert!((haze(a) - haze(b)).abs() < 0.01, "haze at {h}");
        }
        // Whatever is above the first row or below the last holds.
        assert_eq!(Light::at(76.0).brightness, HOURS[0].brightness);
        assert_eq!(Light::at(-76.0).sky, HOURS[HOURS.len() - 1].sky);
        assert_eq!((Light::at(5.0).dark(), Light::at(-20.0).dark()), (0.0, 1.0));
        // The engine takes the exposure curve of every step between.
        for i in 0..=1_000 {
            adapting(i as f32 / 1_000.0);
        }
    }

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
