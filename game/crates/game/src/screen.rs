//! Where the picture goes. The world is drawn into an image with as many
//! pixels as the quality level affords, then stretched over the window under
//! the overlays, which are laid out in points and drawn at the window's full
//! resolution, so they keep their size on any screen and stay sharp. The
//! stretched world is an opaque sprite under the overlays rather than an
//! overlay itself: an overlay's shading of rounded corners and borders, and
//! its blending, at every pixel of the window cost several times as much.
//! With `--screenshot` or `--bench` the whole picture goes into an image the
//! window's size instead, which macOS draws even while another app has
//! focus.

use crate::{origin::OriginFocus, world::sky::Graphics, Args};
use bevy::{
    camera::{visibility::RenderLayers, RenderTarget},
    core_pipeline::tonemapping::{DebandDither, Tonemapping},
    prelude::*,
    render::render_resource::{Extent3d, TextureFormat},
    sprite::SpriteAlphaMode,
    window::PrimaryWindow,
};
use pitstop_core::ipc::Quality;

/// With `--screenshot` or `--bench`, the image the picture goes into.
#[derive(Resource)]
pub struct Offscreen(pub Handle<Image>);

/// The image the world is drawn into, and its size in pixels.
#[derive(Resource)]
pub struct Drawn(pub UVec2, Handle<Image>);

/// The world's image stretched over the window.
#[derive(Component)]
pub struct Stretched;

/// The overlay camera's layer, which nothing else is on.
const OVERLAYS: usize = 31;

/// The overlays are laid out in points for a window this tall and shrink
/// with shorter ones, which show the cockpit as large: on a 1512 by 982 point
/// screen the mini-map then just clears the wheel's rim.
const LAYOUT_HEIGHT: f32 = 1200.0;

/// Pixels drawn per point of the window: Low as many as a screen without
/// Retina has, High every pixel a Retina screen has.
fn density(quality: Quality) -> f32 {
    match quality {
        Quality::Low => 1.0,
        Quality::Medium => 1.25,
        Quality::High => 2.0,
    }
}

/// Runs after the main camera is spawned.
pub fn setup(
    mut commands: Commands,
    args: Res<Args>,
    mut images: ResMut<Assets<Image>>,
    main: Single<Entity, (With<Camera3d>, With<OriginFocus>)>,
) {
    let world = images.add(Image::new_target_texture(
        1,
        1,
        TextureFormat::Rgba8UnormSrgb,
        None,
    ));
    commands
        .entity(*main)
        .insert(RenderTarget::Image(world.clone().into()));
    let mut overlays = commands.spawn((
        Camera2d,
        Camera {
            order: 1,
            ..default()
        },
        Msaa::Off,
        // The world's image arrives finished: drawn as it is, with no tone
        // mapping or dither of the overlay camera's own.
        Tonemapping::None,
        DebandDither::Disabled,
        IsDefaultUiCamera,
        // It draws only the overlays, which take no layer; on the world's
        // it would test every mesh against its view each frame.
        RenderLayers::layer(OVERLAYS),
    ));
    if args.offscreen() {
        let [width, height] = args.size;
        let image = images.add(Image::new_target_texture(
            width,
            height,
            TextureFormat::Rgba8Unorm,
            Some(TextureFormat::Rgba8UnormSrgb),
        ));
        overlays.insert(RenderTarget::Image(image.clone().into()));
        commands.insert_resource(Offscreen(image));
    }
    // Under the overlays, which are drawn after the overlay camera's
    // sprites; sized by `fit`.
    commands.spawn((
        Sprite {
            image: world.clone(),
            alpha_mode: SpriteAlphaMode::Opaque,
            ..default()
        },
        RenderLayers::layer(OVERLAYS),
        Stretched,
    ));
    commands.insert_resource(Drawn(UVec2::ONE, world));
}

/// Keeps the world's image the size the window and the quality level call
/// for, and the overlays the size of the screen's points.
pub fn fit(
    args: Res<Args>,
    graphics: Res<Graphics>,
    offscreen: Option<Res<Offscreen>>,
    window: Single<&Window, With<PrimaryWindow>>,
    mut drawn: ResMut<Drawn>,
    mut images: ResMut<Assets<Image>>,
    mut ui: ResMut<UiScale>,
    mut stretched: Single<&mut Sprite, With<Stretched>>,
) {
    let full = match offscreen {
        Some(_) => UVec2::from(args.size),
        None => window.physical_size(),
    };
    // The overlay camera counts a pixel of its target as a unit.
    let cover = Some(full.as_vec2());
    if stretched.custom_size != cover {
        stretched.custom_size = cover;
    }
    // The window counts in pixels, so the overlays scale by the screen's
    // pixels per point.
    let scale = args.scale.unwrap_or(window.resolution.base_scale_factor());
    let fits = (full.y as f32 / scale / LAYOUT_HEIGHT).min(1.0);
    if ui.0 != scale * fits {
        ui.0 = scale * fits;
    }
    let share = (density(graphics.0) / scale).min(1.0);
    let size = (full.as_vec2() * share).round().as_uvec2().max(UVec2::ONE);
    if drawn.0 != size {
        drawn.0 = size;
        if let Some(mut image) = images.get_mut(&drawn.1) {
            image.resize(Extent3d {
                width: size.x,
                height: size.y,
                depth_or_array_layers: 1,
            });
        }
    }
}
