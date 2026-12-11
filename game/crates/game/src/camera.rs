//! The view. It rides in the car, from the driver's seat or chasing it (V),
//! looking left, back or right while J, K or L is held. With `--at` it
//! stands still; with `--fly` it flies: W A S D move, Space and Left Shift
//! rise and sink, the arrow keys turn.

use crate::car::Player;
use crate::origin::{OriginFocus, WorldPos};
use crate::{route, Args};
use bevy::{
    camera::RenderTarget,
    math::{DQuat, DVec3},
    prelude::*,
    render::render_resource::TextureFormat,
};
use std::f64::consts::{FRAC_PI_2, PI, TAU};

/// The driver's eye in the car's frame (x right, y up, z back): the left
/// seat, about 1.1 m above the ground.
const EYE: DVec3 = DVec3::new(-0.37, 1.1, 0.2);
/// The chase camera sits here behind the car, turned with its heading, and
/// looks at a point this high over it.
const CHASE: DVec3 = DVec3::new(0.0, 2.2, 6.5);
const CHASE_AIM: f64 = 1.0;
/// How quickly the chase camera swings round after the car, per second.
const CHASE_SWING: f64 = 4.0;

/// Which camera is on. The chase camera remembers the heading it trails.
#[derive(Resource, Default)]
pub struct View {
    pub chase: bool,
    trail: Option<f64>,
}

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
        let args = app.world().resource::<Args>();
        let (flying, riding) = (args.fly, !args.fly && args.at.is_none());
        app.insert_resource(View {
            chase: args.chase,
            trail: None,
        })
        .add_systems(Startup, spawn);
        if flying {
            app.add_systems(Update, fly);
        }
        if riding {
            app.add_systems(Update, follow);
        }
    }
}

fn spawn(
    mut commands: Commands,
    args: Res<Args>,
    mut images: ResMut<Assets<Image>>,
    player: Res<Player>,
) {
    // At the car unless told otherwise, so the world loads around it first.
    let [x, y, z, yaw, pitch] = args.at.unwrap_or_else(|| {
        let p = player.now.pos + DVec3::Y * EYE.y;
        [p.x, p.y, p.z, player.yaw().to_degrees(), 0.0]
    });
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
        // The overlays draw over this view even when it renders to an image.
        IsDefaultUiCamera,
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

/// Puts the camera at the driver's eye or behind the car.
fn follow(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    fixed: Res<Time<Fixed>>,
    player: Res<Player>,
    mut view: ResMut<View>,
    mut camera: Single<(&mut WorldPos, &mut Transform), With<Camera3d>>,
) {
    view.chase ^= keys.just_pressed(KeyCode::KeyV);
    let look = if keys.pressed(KeyCode::KeyK) {
        PI
    } else if keys.pressed(KeyCode::KeyJ) {
        FRAC_PI_2
    } else if keys.pressed(KeyCode::KeyL) {
        -FRAC_PI_2
    } else {
        0.0
    };
    let (pos, rot) = player.pose(fixed.overstep_fraction_f64());
    let (at, transform) = &mut *camera;
    if view.chase {
        let heading = route::yaw_of(rot * DVec3::NEG_Z);
        let trail = view.trail.get_or_insert(heading);
        let behind = (heading - *trail + PI).rem_euclid(TAU) - PI;
        *trail += behind * (1.0 - (-CHASE_SWING * time.delta_secs_f64()).exp());
        at.0 = pos + DQuat::from_rotation_y(*trail + look) * CHASE;
        let aim = pos + DVec3::Y * CHASE_AIM - at.0;
        transform.look_to(aim.as_vec3(), Vec3::Y);
    } else {
        view.trail = None;
        at.0 = pos + rot * EYE;
        transform.rotation =
            (rot * DQuat::from_rotation_y(look) * DQuat::from_rotation_x(-0.03)).as_quat();
    }
}
