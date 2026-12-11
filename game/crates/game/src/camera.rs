//! The view. It stands still at the start pose, or flies with `--fly`:
//! W A S D move, Space and Left Shift rise and sink, the arrow keys turn.

use crate::origin::{OriginFocus, WorldPos};
use crate::Args;
use bevy::{camera::RenderTarget, math::DVec3, prelude::*, render::render_resource::TextureFormat};

/// Where the camera starts: x, y, z in meters, then yaw and pitch in degrees.
/// Yaw 0 faces north (−Z) and positive yaw turns left.
pub const START: [f64; 5] = [1.65, 27.4, 60.0, 0.0, 0.0];

/// Heading of the camera in radians.
#[derive(Component, Clone, Copy, Debug)]
pub struct Look {
    pub yaw: f32,
    pub pitch: f32,
}

impl Look {
    fn rotation(self) -> Quat {
        Quat::from_euler(EulerRot::YXZ, self.yaw, self.pitch, 0.0)
    }
}

/// With `--screenshot`, the camera draws into this image instead of the
/// window, which macOS stops drawing while another app has focus.
#[derive(Resource)]
pub struct Offscreen(pub Handle<Image>);

pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn);
        if app.world().resource::<Args>().fly {
            app.add_systems(Update, fly);
        }
    }
}

fn spawn(mut commands: Commands, args: Res<Args>, mut images: ResMut<Assets<Image>>) {
    let [x, y, z, yaw, pitch] = args.at.unwrap_or(START);
    let look = Look {
        yaw: (yaw as f32).to_radians(),
        pitch: (pitch as f32).to_radians(),
    };
    let mut camera = commands.spawn((
        Camera3d::default(),
        Projection::from(PerspectiveProjection {
            fov: 70f32.to_radians(),
            far: 2_000.0,
            ..default()
        }),
        Transform::from_rotation(look.rotation()),
        look,
        WorldPos(DVec3::new(x, y, z)),
        OriginFocus,
        crate::world::sky::view(),
    ));
    if args.screenshot.is_some() {
        let image = images.add(Image::new_target_texture(
            1920,
            1080,
            TextureFormat::Rgba8Unorm,
            Some(TextureFormat::Rgba8UnormSrgb),
        ));
        camera.insert(RenderTarget::Image(image.clone().into()));
        commands.insert_resource(Offscreen(image));
    }
}

fn fly(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut camera: Single<(&mut WorldPos, &mut Look, &mut Transform)>,
) {
    const SPEED: f64 = 25.0;
    const TURN: f32 = 1.5;
    let dt = time.delta_secs();
    let axis = |plus: KeyCode, minus: KeyCode| {
        f32::from(u8::from(keys.pressed(plus))) - f32::from(u8::from(keys.pressed(minus)))
    };
    let (pos, look, transform) = &mut *camera;
    look.yaw += axis(KeyCode::ArrowLeft, KeyCode::ArrowRight) * TURN * dt;
    look.pitch =
        (look.pitch + axis(KeyCode::ArrowUp, KeyCode::ArrowDown) * TURN * dt).clamp(-1.5, 1.5);
    transform.rotation = look.rotation();
    let step = transform.rotation
        * Vec3::new(
            axis(KeyCode::KeyD, KeyCode::KeyA),
            0.0,
            axis(KeyCode::KeyS, KeyCode::KeyW),
        )
        + Vec3::Y * axis(KeyCode::Space, KeyCode::ShiftLeft);
    if step != Vec3::ZERO {
        pos.0 += step.normalize().as_dvec3() * SPEED * f64::from(dt);
    }
}
