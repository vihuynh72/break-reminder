//! The view. It chases the car from afar or close by, or rides in the
//! driver's seat (V goes from one to the next, and the save keeps whether it
//! is the seat; `--chase` and `--driver` override it), and looks round where
//! the pointer turns it (see `look` and `pointer`), or left, back or right
//! while J, K or L is held. With `--at` it stands still; with `--fly` it
//! flies: W A S D move, Space and Left Shift rise and sink, the arrow keys
//! turn.
//!
//! The chase camera hangs on a springy arm: it swings round after the car,
//! looks a little into the turn, widens with speed all the way to the
//! fastest, and eases back under power and closer under braking. In a slide
//! it goes with the car's way rather than its nose, and it stands still
//! while the car spins too fast to follow. Looking round circles it about
//! the car. It stays out of buildings and above the ground. From the seat
//! the head gives a little to the car's pull and leans into a shoulder
//! check, the view widens with speed too, and the horizon rolls half as much
//! as the body. What a hit, a shift and the road add is `shake`'s.

mod look;
mod pointer;
#[cfg(test)]
mod proof;
mod shake;

use crate::car::{mirrors, Player};
use crate::ground::WorldGround;
use crate::origin::{OriginFocus, WorldPos};
use crate::rescue::spot::flat;
use crate::step::Step;
use crate::traffic_view::{cabin, Traffic};
use crate::{route, Args};
use bevy::{
    math::{DQuat, DVec2, DVec3},
    prelude::*,
};
use pitstop_core::ground::Ground;
use pitstop_traffic::Vehicle;
use pitstop_vehicle::collide::{Post, Wall};
use std::f64::consts::{FRAC_PI_2, PI, TAU};

/// The chase camera at rest: this far behind the car's ground point and this
/// high over it, from afar and close by, aimed at a point `AIM` high and
/// `AHEAD` in front of it, m.
const AFAR: DVec2 = DVec2::new(7.0, 2.3);
const CLOSE: DVec2 = DVec2::new(5.0, 1.75);
const AIM: f64 = 1.0;
const AHEAD: f64 = 12.0;
/// How much further back and higher it hangs at a road's speed, m.
const PULL: f64 = 0.6;
const LIFT: f64 = 0.2;
/// From a street's speed to the fastest a car goes, m/s, it comes in and down
/// again by this share, so that the car keeps its size in a view that widens
/// and the road runs by near under it; but at full throttle it stays this much
/// further back, m.
const FAST: (f64, f64) = (13.4, 90.0);
const FAST_IN: f64 = 0.25;
const POWER: f64 = 0.6;
/// No further from the car than this, whatever it does, m.
const ARM: f64 = AFAR.x + PULL + POWER + MAX_SURGE + AFAR.y + LIFT;
/// The speed by which the view has widened and pulled back fully as far as a
/// road's speed goes, m/s.
const FULL: f64 = 32.0;
/// Vertical field of view at rest, what a road's speed adds and what the
/// fastest adds to that, degrees. From the seat it is about the 70 degrees
/// across of a racing game's cockpit view at 16:9, so the windscreen fills
/// the view rather than the roof lining and the dashboard.
const CHASE_FOV: [f64; 3] = [56.0, 12.0, 16.0];
const DRIVER_FOV: [f64; 3] = [44.0, 6.0, 10.0];
/// Nearest the views draw, m. From the seat the roof lining is a hand's
/// width above the eye. Trees thin out in the one view with the chase
/// camera's (see `foliage.wesl`), so no other may have it.
pub(crate) const CHASE_NEAR: f32 = 0.2;
const SEAT_NEAR: f32 = 0.03;

/// How briskly each spring follows, rad/s: a critically damped spring settles
/// in about 5 / this seconds without passing its target.
const SWING: f64 = 5.0;
const FEEL: f64 = 5.0;
const WIDEN: f64 = 3.0;
const GLANCE: f64 = 10.0;
const STEADY: f64 = 10.0;
/// The chase arm trails the car's heading by at most this much, rad.
const MAX_LAG: f64 = 0.2;
/// The chase camera aims where the car will head this far ahead, s, turning
/// by at most `MAX_LEAD`, rad.
const LEAD: f64 = 0.3;
const MAX_LEAD: f64 = 0.2;
/// Past this much slide, rad, more than tires that grip ever show, the chase
/// view turns from the nose toward the way the car goes: gently over the next
/// `SOFT` rad, then by nearly all there is, which in a slide of 30 degrees is
/// 70% of it, and at most about `ASIDE` rad, so that the nose stays in the
/// picture. From the first angle of `BACKWARD` on, rad, it turns back to the
/// nose, as it is going backward.
const GRIPS: f64 = 0.087;
const SOFT: f64 = 0.07;
const FOLLOW: f64 = 1.12;
const ASIDE: f64 = 0.63;
const BACKWARD: (f64, f64) = (1.05, PI);
/// Slower than this, m/s, as in parking and when a spin ends, it goes by the
/// nose, and eases from one to the other at this rate, rad/s.
const ROLLS: f64 = 3.0;
const EASE: f64 = 4.0;
/// It turns no faster than this, rad/s, less as the car spins faster than the
/// first of these, rad/s, and not at all from the second on. What it left
/// behind it makes up for at the rate `CATCH`, rad/s.
const SPIN: f64 = 2.2;
const WHIRL: (f64, f64) = (1.6, 3.2);
const CATCH: f64 = 5.0;
/// Meters the chase camera drops back per m/s² of pull, and the most.
const SURGE: f64 = 0.06;
const MAX_SURGE: f64 = 0.5;
/// The chase camera keeps this far from walls, or this close if it must
/// hurry, over low ones and over the ground, m, rises up to `OVER` m as
/// walls push it in, and comes in and slides back out at these rates, 1/s.
const MARGIN: f64 = 0.5;
const TIGHT: f64 = 0.35;
const OVER_WALL: f64 = 0.3;
const CLEAR: f64 = 0.5;
const OVER: f64 = 1.8;
const IN: f64 = 12.0;
const OUT: f64 = 1.5;
/// The arm feels for walls and cars this many steps to either side, rad
/// each, and what it finds counts less the further off it is: so it comes in
/// little by little as it swings toward a corner, not at once.
const FEELERS: i32 = 6;
const FEELER: f64 = 0.07;
/// Over the cars behind, the camera looks down on the car's tail, this far
/// back and high, m. It rises up to `RISE` m for that and comes closer for
/// the rest, following a sight line up to `STEEPEST` (rise over run) at the
/// rate `SEE`, rad/s.
const TAIL: DVec2 = DVec2::new(2.2, 0.75);
const RISE: f64 = 1.4;
const STEEPEST: f64 = 1.5;
const SEE: f64 = 5.0;
/// Of the posts beside the road, only parked cars are this wide, m.
const PARKED: f64 = 0.7;
/// Drawn in all the way, the chase view is this much wider, degrees. It keeps
/// the car's near end, down to the foot of its bumper, m, and the horizon
/// this far inside the picture, rad.
const CLOSE_FOV: f64 = 12.0;
const BUMPER: f64 = 0.25;
const EDGE: f64 = 0.05;
/// The driver's head moves this many meters per m/s² of pull, at most
/// `HEAD` m, and nods this many radians, at most `MAX_NOD`.
const HEAD_GIVE: f64 = 0.006;
const HEAD: f64 = 0.06;
const NOD: f64 = 0.004;
const MAX_NOD: f64 = 0.04;
/// The driver looks into a turn as far as the car turns in this time, s, at
/// most `MAX_INTO` rad, and keeps this share of the body's roll.
const INTO: f64 = 0.12;
const MAX_INTO: f64 = 0.08;
const ROLL: f64 = 0.5;
/// The driver's view tilts down this far, rad, and the driver sits up to this
/// much higher than the seat has it, but this far below the top of the head
/// room, m: the road fills the view and the tops of the dials show under it.
const TILT: f64 = 0.028;
const RAISE: f64 = 0.035;
const ROOF: f64 = 0.03;

/// Which camera is on, and its springs.
#[derive(Resource)]
pub struct View {
    pub chase: bool,
    /// Whether the chase camera hangs close by.
    pub close: bool,
    /// How strongly the view answers hits, shifts, full throttle and the
    /// road's shake: 1 is as made, 0 not at all.
    pub shake: f64,
    rig: Rig,
}

impl Default for View {
    fn default() -> Self {
        Self {
            chase: false,
            close: false,
            shake: 1.0,
            rig: Rig::default(),
        }
    }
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

pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        let args = app.world().resource::<Args>();
        let (flying, riding) = (args.fly, !args.fly && args.at.is_none());
        let shot = args.offscreen();
        app.init_resource::<View>().add_systems(Startup, spawn);
        if flying {
            app.add_systems(Update, fly);
        }
        if riding {
            if !shot {
                pointer::let_go_on_exit();
            }
            // The mirrors are drawn in the very frame they are looked into again.
            let view = follow.before(mirrors::follow_quality);
            app.init_resource::<pointer::Pointer>()
                .add_systems(Update, (pointer::take, view).chain())
                .add_systems(FixedPostUpdate, shake::feel.in_set(Step::Tell));
        }
    }
}

fn spawn(mut commands: Commands, args: Res<Args>, player: Res<Player>, mut view: ResMut<View>) {
    view.chase = args.chase || !(args.driver || player.cockpit);
    // At the car unless told otherwise, so the world loads around it first.
    let [x, y, z, yaw, pitch] = args.at.unwrap_or_else(|| {
        let p = player.now.pos + DVec3::Y * player.eye().y;
        [p.x, p.y, p.z, player.yaw().to_degrees(), 0.0]
    });
    let look = Look {
        yaw: (yaw as f32).to_radians(),
        pitch: (pitch as f32).to_radians(),
    };
    commands.spawn((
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

/// Puts the camera behind the car or at the driver's eye.
#[allow(clippy::too_many_arguments)]
pub(crate) fn follow(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    fixed: Res<Time<Fixed>>,
    args: Res<Args>,
    pointer: Res<pointer::Pointer>,
    mut player: ResMut<Player>,
    (world, traffic): (Res<WorldGround>, Option<Res<Traffic>>),
    (rescue, mut moves): (Res<crate::rescue::Rescue>, Local<u32>),
    mut view: ResMut<View>,
    mut camera: Single<(&mut WorldPos, &mut Transform, &mut Projection), With<Camera3d>>,
) {
    if keys.just_pressed(KeyCode::KeyV) {
        // From afar, close by, the driver's seat, and round again.
        let afar = view.chase && !view.close;
        (view.chase, view.close) = (afar || !view.chase, afar);
        player.cockpit = !view.chase;
        view.rig.gaze = look::Gaze::default();
    }
    let view = &mut *view;
    let (chase, rig) = (view.chase, &mut view.rig);
    if std::mem::replace(&mut *moves, rescue.moves()) != rescue.moves() {
        // Put down somewhere else: straight behind it, not swinging round.
        rig.chase = None;
    }
    let dt = time.delta_secs_f64();
    let a = fixed.overstep_fraction_f64();
    let stir = rig.shake.at(a, view.shake);
    let m = Motion {
        off: stir.off,
        ..Motion::of(&player, a, fixed.timestep().as_secs_f64())
    };
    rig.feel(&m, dt);
    let reach = if chase { look::ORBIT } else { look::SEAT };
    match args.look {
        Some([yaw, pitch]) => rig.gaze.hold(yaw.to_radians(), pitch.to_radians(), reach),
        None => rig.gaze.turn(pointer.turn.x, pointer.turn.y, reach),
    }
    // Back over the shoulder on the passenger's side, unless already turned left.
    let back = reach.yaw.unwrap_or(PI);
    let glance = if keys.pressed(KeyCode::KeyK) {
        if rig.glance.x > 0.1 {
            back
        } else {
            -back
        }
    } else if keys.pressed(KeyCode::KeyJ) {
        FRAC_PI_2
    } else if keys.pressed(KeyCode::KeyL) {
        -FRAC_PI_2
    } else {
        0.0
    };
    let glance = rig.glance.step(glance, GLANCE, dt);
    // A glance takes over from the free look as it swings out.
    let (yaw, pitch) = rig.gaze.step(m.speed, dt);
    let free = 1.0 - (glance.abs() / FRAC_PI_2).min(1.0);
    let look = (glance + yaw * free, pitch * free);
    let shot = if chase {
        let walls = world.walls_near(m.pos.x, m.pos.z, ARM + MARGIN);
        let posts = world.posts_near(m.pos.x, m.pos.z, ARM);
        let traffic = traffic.as_ref().map_or(&[][..], |t| t.cars());
        let cars = solids(m.pos, traffic, &posts);
        rig.hang(view.close, dt);
        rig.chase(&m, look, &world.ground, &walls, &cars, dt)
    } else {
        let (mut eye, room) = (player.eye(), player.head_room());
        eye.y = (eye.y + RAISE).min(room[1].y - ROOF).max(eye.y);
        rig.driver(&m, eye, room, look, dt)
    };
    let (at, transform, projection) = &mut *camera;
    at.0 = shot.at;
    let turn = stir.turn.as_vec3();
    transform.rotation = shot.rot * Quat::from_euler(EulerRot::YXZ, turn.y, turn.x, turn.z);
    if let Projection::Perspective(p) = &mut **projection {
        p.fov = ((shot.fov * (1.0 + stir.wide)) as f32).to_radians();
        p.near = if chase { CHASE_NEAR } else { SEAT_NEAR };
    }
}

/// A critically damped spring: from rest it never passes its target.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Spring {
    x: f64,
    v: f64,
}

impl Spring {
    fn at(x: f64) -> Self {
        Self { x, v: 0.0 }
    }

    /// Moves `dt` seconds toward `target` at angular frequency `w`, solved
    /// exactly so long frames stay steady.
    fn step(&mut self, target: f64, w: f64, dt: f64) -> f64 {
        let d = self.x - target;
        let k = (self.v + w * d) * dt;
        let e = (-w * dt).exp();
        self.v = (self.v - w * k) * e;
        self.x = target + (d + k) * e;
        self.x
    }

    /// The same for an angle, turning the short way round.
    fn turn(&mut self, target: f64, w: f64, dt: f64) -> f64 {
        self.step(self.x + wrap(target - self.x), w, dt)
    }
}

/// `a` in (-π, π].
fn wrap(a: f64) -> f64 {
    PI - (PI - a).rem_euclid(TAU)
}

/// 0 at rest to 1 at `FULL` speed, rising fastest at first.
fn widen(speed: f64) -> f64 {
    let s = (speed / FULL).min(1.0);
    s * (2.0 - s)
}

/// 0 up to 0 and 1 from 1 on, with no corner at either.
fn smooth(x: f64) -> f64 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// 0 up to a street's speed, on to 1 at the fastest.
fn fast(speed: f64) -> f64 {
    smooth((speed - FAST.0) / (FAST.1 - FAST.0))
}

fn wide([rest, road, top]: [f64; 3], speed: f64) -> f64 {
    rest + road * widen(speed) + top * fast(speed)
}

fn chase_fov(speed: f64) -> f64 {
    wide(CHASE_FOV, speed)
}

fn driver_fov(speed: f64) -> f64 {
    wide(DRIVER_FOV, speed)
}

/// How the car moves, from its last step.
#[derive(Clone, Copy, Debug, Default)]
struct Motion {
    /// Ground point and rotation drawn this frame.
    pos: DVec3,
    rot: DQuat,
    /// Forward speed, m/s, and forward and leftward acceleration, m/s².
    speed: f64,
    surge: f64,
    sway: f64,
    /// Turn rate, rad/s, positive left.
    turn: f64,
    /// Leftward speed of the rear axle, m/s: none on tires that grip.
    side: f64,
    /// The throttle the engine gets, 0 to 1.
    throttle: f64,
    /// How far the camera is thrown off its place, m, in the car's frame.
    off: DVec3,
}

impl Motion {
    /// `a` is the share of the next step already due, `step` its length, s.
    fn of(player: &Player, a: f64, step: f64) -> Self {
        let (pos, rot) = player.pose(a);
        let (before, now) = (&player.before, &player.now);
        let fwd = (now.rot * DVec3::NEG_Z)
            .with_y(0.0)
            .normalize_or(DVec3::NEG_Z);
        let left = DVec3::new(fwd.z, 0.0, -fwd.x);
        let acc = (now.vel - before.vel) / step;
        let yaw = |r: DQuat| route::yaw_of(r * DVec3::NEG_Z);
        let turn = wrap(yaw(now.rot) - yaw(before.rot)) / step;
        Self {
            pos,
            rot,
            speed: now.vel.dot(fwd),
            surge: acc.dot(fwd),
            sway: acc.dot(left),
            turn,
            side: now.vel.dot(left) - turn * player.spec.rear.z,
            throttle: now.throttle,
            off: DVec3::ZERO,
        }
    }

    fn heading(&self) -> f64 {
        route::yaw_of(self.rot * DVec3::NEG_Z)
    }

    /// How fast it goes, whichever way it points, m/s.
    fn pace(&self) -> f64 {
        self.speed.hypot(self.side)
    }

    /// How far round from the nose the chase view turns in a slide, rad.
    fn aside(&self) -> f64 {
        let slide = self.side.atan2(self.speed);
        let far = (slide.abs() - GRIPS).max(0.0);
        let turn = ASIDE * (FOLLOW * far * far / (far + SOFT) / ASIDE).tanh();
        let backward = (slide.abs() - BACKWARD.0) / (BACKWARD.1 - BACKWARD.0);
        slide.signum() * turn * (1.0 - smooth(backward))
    }
}

/// Where the camera is, where it points and how wide it sees (degrees).
#[derive(Clone, Copy, Debug)]
struct Shot {
    at: DVec3,
    rot: Quat,
    fov: f64,
}

/// The camera's springs.
#[derive(Clone, Copy, Debug, Default)]
struct Rig {
    /// The look keys' glance, and the free look, rad.
    glance: Spring,
    gaze: look::Gaze,
    /// The car's pull and turn rate, smoothed so the camera answers them
    /// with a shift rather than a shake.
    surge: Spring,
    sway: Spring,
    turn: Spring,
    power: Spring,
    shake: shake::Shake,
    /// Which view the springs below are set for, if any.
    chase: Option<bool>,
    fov: Spring,
    /// How far aside the slide last turned the chase view, rad, and how much of
    /// that counts, 0 to 1.
    aside: f64,
    rolls: Spring,
    /// The heading it last wanted, rad, and how far it has stayed behind that.
    course: f64,
    behind: Spring,
    /// How far in the chase camera has come to hang close by, 0 to 1.
    near: Spring,
    /// The chase arm's heading, the share of its length it has out, and how
    /// steeply it looks down over the cars behind.
    arm: Spring,
    reach: f64,
    over: Spring,
    /// How much of what the fastest speeds do to it is done, 0 to 1.
    fast: Spring,
    /// The driver's view pitch and roll.
    pitch: Spring,
    roll: Spring,
}

impl Rig {
    fn feel(&mut self, m: &Motion, dt: f64) {
        self.surge.step(m.surge.clamp(-12.0, 12.0), FEEL, dt);
        self.sway.step(m.sway.clamp(-12.0, 12.0), FEEL, dt);
        self.turn.step(m.turn.clamp(-3.0, 3.0), FEEL, dt);
        self.power.step(m.throttle, FEEL, dt);
    }

    /// Sets the springs of a view just switched to where they settle.
    fn cut(&mut self, chase: bool, m: &Motion, fov: f64) {
        if self.chase != Some(chase) {
            self.chase = Some(chase);
            self.fov = Spring::at(fov);
            self.arm = Spring::at(m.heading());
            let (_, pitch, roll) = m.rot.to_euler(EulerRot::YXZ);
            (self.pitch, self.roll) = (Spring::at(pitch), Spring::at(roll * ROLL));
        }
    }

    /// Has the chase camera hang close by or afar: from one to the other in a
    /// moment, from the seat at once.
    fn hang(&mut self, close: bool, dt: f64) {
        let near = f64::from(u8::from(close));
        if self.chase != Some(true) {
            self.near = Spring::at(near);
        }
        self.near.step(near, GLANCE, dt);
    }

    /// The heading the chase view goes by: the nose's, or in a slide one nearer
    /// the car's way, turning no faster than the eye follows.
    fn course(&mut self, m: &Motion, dt: f64) -> f64 {
        let fresh = self.chase != Some(true);
        let rolls = f64::from(u8::from(m.pace() > ROLLS));
        if rolls > 0.0 {
            self.aside = m.aside();
        }
        if fresh {
            self.rolls = Spring::at(rolls);
        }
        let course = m.heading() + self.aside * self.rolls.step(rolls, EASE, dt);
        if fresh {
            (self.course, self.behind) = (course, Spring::default());
        }
        let turned = wrap(course - std::mem::replace(&mut self.course, course));
        let calm = 1.0 - smooth((m.turn.abs() - WHIRL.0) / (WHIRL.1 - WHIRL.0));
        let most = SPIN * calm * dt;
        self.behind.x = wrap(self.behind.x + turned - turned.clamp(-most, most));
        let left = self.behind.x;
        let back = self.behind.step(0.0, CATCH, dt) - left;
        if back.abs() > most {
            let back = back.clamp(-most, most);
            (self.behind.x, self.behind.v) = (left + back, back / dt);
        }
        course - self.behind.x
    }

    /// `look` turns the camera round the car (yaw, rad, positive left) and
    /// tilts its view (pitch, rad, positive up, which lowers the camera).
    fn chase(
        &mut self,
        m: &Motion,
        look: (f64, f64),
        ground: &dyn Ground,
        walls: &[Wall],
        cars: &[Solid],
        dt: f64,
    ) -> Shot {
        let fresh = self.chase != Some(true);
        let (course, pace) = (self.course(m, dt), m.pace());
        self.cut(true, m, chase_fov(pace));
        if fresh {
            (self.arm, self.fast) = (Spring::at(course), Spring::at(fast(pace)));
        }
        // The arm swings round after the car, but never trails it by much.
        let lag = wrap(self.arm.turn(course, SWING, dt) - course);
        if lag.abs() > MAX_LAG {
            self.arm = Spring::at(course + lag.clamp(-MAX_LAG, MAX_LAG));
        }
        let (speed, w) = (self.fast.step(fast(pace), WIDEN, dt), widen(pace));
        let surge = (SURGE * self.surge.x).clamp(-MAX_SURGE, MAX_SURGE);
        let rest = AFAR.lerp(CLOSE, self.near.x);
        let share = 1.0 - FAST_IN * speed;
        let back = (rest.x + PULL * w) * share + POWER * speed * self.power.x + surge;
        let high = (rest.y + LIFT * w) * share;
        // How much lower it hangs than from afar at a road's speed.
        let lower = AFAR.y + LIFT * w - high;
        let rise = high.atan2(back) - look.1;
        let arm = DQuat::from_rotation_y(self.arm.x + look.0)
            * DVec3::new(0.0, rise.sin(), rise.cos())
            * high.hypot(back);
        let (far, high) = (flat(arm).length(), arm.y);
        let pivot = m.pos + DVec3::Y * AIM;

        // The camera stays in front of walls and of cars taller than it at
        // its highest, and looks over the others.
        let (low, tall): (Vec<Solid>, Vec<Solid>) = cars
            .iter()
            .copied()
            .partition(|c| c.center.y + c.height + ABOVE < m.pos.y + high + lower);
        let free = |to: DVec3, margin| {
            let cars = clear_of(pivot, to, &tall, margin);
            room(pivot, to, walls, margin).min(cars).min(1.0)
        };
        let (mut reach, mut steep) = (1.0_f64, 0.0_f64);
        for k in -FEELERS..=FEELERS {
            let counts = f64::from(FEELERS + 1 - k.abs()) / f64::from(FEELERS - 1);
            let counts = counts.min(1.0);
            let arm = DQuat::from_rotation_y(f64::from(k) * FEELER) * arm;
            reach = reach.min(1.0 - counts * (1.0 - free(m.pos + arm, MARGIN)));
            for c in &low {
                if let Some(share) = meets(m.pos, arm.with_y(0.0), c, 0.0) {
                    let up = c.center.y + c.height + ABOVE - m.pos.y - TAIL.y;
                    let line = up / (share * far - TAIL.x).max(0.1);
                    steep = steep.max(counts * line.min(STEEPEST));
                }
            }
        }
        if fresh {
            self.over = Spring::at(steep);
        }
        let steep = self.over.step(steep, SEE, dt);
        let lift = (TAIL.y + steep * (far - TAIL.x) - high).clamp(0.0, RISE);
        let full = m.pos + arm + DVec3::Y * lift;
        // How far out it is above that line once it has risen all it may.
        let top = AIM + OVER;
        let sinks = steep * far + top - high - RISE;
        if sinks > 0.0 {
            reach = reach.min((top - TAIL.y + steep * TAIL.x) / sinks);
        }
        if fresh {
            self.reach = reach;
        }
        // Drawn in close it rises to look over the roof.
        let rate = if reach < self.reach { IN } else { OUT };
        self.reach += (reach - self.reach) * (1.0 - (-rate * dt).exp());
        self.reach = self.reach.min(free(full, TIGHT));
        let k = self.reach;
        let mut at = pivot + (full - pivot) * k + DVec3::Y * OVER * (1.0 - k);
        if let Some(c) = ground.contact(at.x, at.z, at.y) {
            at.y = at.y.max(c.height + CLEAR);
        }

        // Aimed ahead, where the car is turning.
        let lead = (LEAD * self.turn.x).clamp(-MAX_LEAD, MAX_LEAD);
        // Looking down from above, it aims nearer the car.
        let ahead = AHEAD * (1.0 + look.1.min(0.0) / look::ORBIT.down);
        let aim = pivot + DQuat::from_rotation_y(course + lead + look.0) * DVec3::NEG_Z * ahead;
        // Drawn in, it sees wider and tilts down to the car's near end, though
        // never so far that the horizon leaves the picture.
        let fov = chase_fov(pace) + CLOSE_FOV * (1.0 - k);
        if fresh {
            self.fov = Spring::at(fov);
        }
        let fov = self.fov.step(fov, WIDEN, dt);
        let half = fov.to_radians() / 2.0;
        let (off, way) = (at - m.pos, aim - at);
        let end = (BUMPER - off.y).atan2(flat(off).length() - TAIL.x);
        let level = flat(way).length();
        let pitch = way.y.atan2(level);
        let pitch = pitch.min((end + half - EDGE).max(EDGE - half));
        Shot {
            at: at + m.rot * m.off,
            rot: Transform::default()
                .looking_to(way.with_y(level * pitch.tan()).as_vec3(), Vec3::Y)
                .rotation,
            fov,
        }
    }

    /// `look` turns the head in the car: yaw and pitch, rad, positive left and
    /// up. The eye rests at `eye` and stays in the box `room`, both in the
    /// car's frame.
    fn driver(
        &mut self,
        m: &Motion,
        eye: DVec3,
        room: [DVec3; 2],
        look: (f64, f64),
        dt: f64,
    ) -> Shot {
        self.cut(false, m, driver_fov(m.pace()));
        let (yaw, pitch, roll) = m.rot.to_euler(EulerRot::YXZ);
        // Slopes come through, bumps and body roll only in part.
        let pitch = self.pitch.step(pitch, STEADY, dt);
        let roll = self.roll.turn(roll * ROLL, STEADY, dt);
        let car = DQuat::from_euler(EulerRot::YXZ, yaw, pitch, roll);
        let give = |pull: f64| (HEAD_GIVE * pull).clamp(-HEAD, HEAD);
        // Pushed back under power, forward under braking, out in a turn.
        let head = look::head(
            look.0,
            DVec3::new(give(self.sway.x), 0.0, give(self.surge.x)),
        );
        let nod = (NOD * self.surge.x).clamp(-MAX_NOD, MAX_NOD);
        let into = (INTO * self.turn.x).clamp(-MAX_INTO, MAX_INTO);
        let turn =
            DQuat::from_rotation_y(look.0 + into) * DQuat::from_rotation_x(look.1 - TILT + nod);
        Shot {
            at: m.pos + m.rot * (eye + head + m.off).clamp(room[0], room[1]),
            rot: (car * turn).as_quat(),
            fov: self.fov.step(driver_fov(m.pace()), WIDEN, dt),
        }
    }
}

/// Another car's cabin: its middle on the ground, its heading (0 faces
/// -z), half width and half length, and the height of its roof, m.
#[derive(Clone, Copy, Debug)]
struct Solid {
    center: DVec3,
    yaw: f64,
    half: DVec2,
    height: f64,
}

/// The cabins the chase arm of a car at `pos` may reach, as it passes over
/// hoods, trunks and beds: those of the `traffic`, and of the parked cars,
/// which are the widest `posts`.
fn solids(pos: DVec3, traffic: &[Vehicle], posts: &[Post]) -> Vec<Solid> {
    let near = |v: &&Vehicle| in_reach(pos, v.pos, v.length);
    let solid = |v: &Vehicle| {
        let [from, to, height] = cabin(v.kind);
        let fwd = DVec3::new(-v.yaw.sin(), 0.0, -v.yaw.cos());
        let middle = f64::from(v.length) / 2.0 - (from + to) / 2.0;
        Solid {
            center: v.pos + fwd * middle,
            yaw: v.yaw,
            half: DVec2::new(f64::from(v.width) / 2.0, (to - from) / 2.0),
            height,
        }
    };
    let parked = posts.iter().filter(|p| p.radius > PARKED).map(|p| {
        let at = DVec3::new(p.at.x, p.base, p.at.y);
        Solid {
            center: at,
            yaw: route::yaw_of(at - pos),
            half: DVec2::splat(p.radius),
            height: p.top - p.base,
        }
    });
    let traffic = traffic.iter().filter(near).map(solid);
    traffic.chain(parked).collect()
}

/// Whether a vehicle `length` m long with its middle at `other` may come within
/// the chase arm's reach of a car at `pos`: a truck does with its middle far off.
fn in_reach(pos: DVec3, other: DVec3, length: f32) -> bool {
    flat(other).distance(flat(pos)) < ARM + MARGIN + f64::from(length) / 2.0
}

/// The chase camera sees and stays this far over a cabin's roof, m: more
/// than its near plane reaches down.
const ABOVE: f64 = 0.25;

/// The share of the way from `from` on by `way` at which it meets the cabin
/// `c` grown by `margin` to the sides, if it does.
fn meets(from: DVec3, way: DVec3, c: &Solid, margin: f64) -> Option<f64> {
    // In the car's frame.
    let turn = DQuat::from_rotation_y(-c.yaw);
    let (a, d) = (turn * (from - c.center), turn * way);
    let hi = DVec3::new(c.half.x + margin, c.height + ABOVE, c.half.y + margin);
    let lo = DVec3::new(-hi.x, -1.0, -hi.z);
    let (mut enter, mut leave) = (0.0_f64, 1.0_f64);
    for i in 0..3 {
        if d[i].abs() < 1e-12 {
            if a[i] < lo[i] || a[i] > hi[i] {
                return None;
            }
            continue;
        }
        let (t0, t1) = ((lo[i] - a[i]) / d[i], (hi[i] - a[i]) / d[i]);
        (enter, leave) = (enter.max(t0.min(t1)), leave.min(t0.max(t1)));
    }
    (enter <= leave).then_some(enter)
}

/// The share of the way from `from` to `to` the camera can go and stay
/// `margin` beside and `ABOVE` over every cabin: all of it if none is in
/// the way.
fn clear_of(from: DVec3, to: DVec3, cars: &[Solid], margin: f64) -> f64 {
    let hits = cars
        .iter()
        .filter_map(|c| meets(from, to - from, c, margin));
    hits.fold(1.0, f64::min)
}

/// The share of the way from `from` to `to` the camera can go and stay
/// `margin` short of every wall in the way: all of it if none is. It passes
/// `OVER_WALL` or more over a low one, such as a ramp's barrier, and under
/// one high over the street.
fn room(from: DVec3, to: DVec3, walls: &[Wall], margin: f64) -> f64 {
    let (start, way) = (flat(from), flat(to - from));
    let length = way.length().max(1e-6);
    let dir = way / length;
    let hit = walls
        .iter()
        .filter_map(|w| {
            let side = w.b - w.a;
            let across = dir.perp_dot(side);
            if across.abs() < 1e-12 {
                return None;
            }
            let d = w.a - start;
            let (s, u) = (d.perp_dot(side) / across, d.perp_dot(dir) / across);
            let y = from.y + (to.y - from.y) * (s / length).min(1.0);
            let met = (0.0..=length + margin).contains(&s)
                && (0.0..=1.0).contains(&u)
                && (w.base..w.top + OVER_WALL).contains(&y);
            met.then_some(s)
        })
        .fold(f64::INFINITY, f64::min);
    ((hit - margin) / length).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use pitstop_core::ground::{Contact, FlatGround, Surface};
    use pitstop_traffic::Kind;
    use pitstop_vehicle::{Assists, Controls};

    const DT: f64 = 1.0 / 60.0;
    const MPH: f64 = 0.44704;
    /// An eye and its room, as the car gives them.
    const EYE: DVec3 = DVec3::new(-0.37, 1.07, 0.78);
    const ROOM: [DVec3; 2] = [DVec3::new(-0.52, 1.0, 0.53), DVec3::new(0.25, 1.13, 0.9)];

    /// A car driving at `speed` along heading `yaw` from `pos`.
    fn moving(pos: DVec3, yaw: f64, speed: f64) -> Motion {
        Motion {
            pos,
            rot: DQuat::from_rotation_y(yaw),
            speed,
            ..default()
        }
    }

    #[test]
    fn springs_settle_without_overshoot() {
        for w in [SWING, FEEL, WIDEN, GLANCE, STEADY] {
            for dt in [1.0 / 120.0, DT, 1.0 / 20.0, 0.25] {
                let mut s = Spring::at(0.0);
                let (mut top, mut t) = (0.0_f64, 0.0);
                while t < 8.0 / w {
                    top = top.max(s.step(1.0, w, dt));
                    t += dt;
                }
                assert!(top <= 1.1, "{w} {dt}: {top}");
                assert!((s.x - 1.0).abs() < 0.02, "{w} {dt}: {}", s.x);
            }
        }
        // An angle goes the short way round.
        let mut a = Spring::at(3.0);
        for _ in 0..120 {
            let x = a.turn(-3.0, SWING, DT);
            assert!(x >= 3.0 - 0.01 && x <= 3.0 + TAU - 6.0 + 0.03, "{x}");
        }
    }

    #[test]
    fn chase_settles_after_a_turn() {
        // North at 12 m/s, then a quarter turn left over two seconds.
        let (mut rig, ground) = (Rig::default(), FlatGround(0.0));
        let (mut pos, mut yaw, mut peak) = (DVec3::ZERO, 0.0, 0.0_f64);
        let mut lags = Vec::new();
        for step in 0..600 {
            let turn = if (60..180).contains(&step) {
                FRAC_PI_2 / 2.0
            } else {
                0.0
            };
            yaw += turn * DT;
            pos += DQuat::from_rotation_y(yaw) * DVec3::NEG_Z * 12.0 * DT;
            let m = Motion {
                turn,
                ..moving(pos, yaw, 12.0)
            };
            rig.feel(&m, DT);
            let shot = rig.chase(&m, (0.0, 0.0), &ground, &[], &[], DT);
            // The camera sits behind and to the inside while turning, at most `MAX_LAG` round.
            let lag = wrap(rig.arm.x - yaw);
            assert!(lag.abs() <= MAX_LAG + 1e-9);
            peak = peak.max(-lag);
            // Once the turn is under way it looks a little into it.
            let view = route::yaw_of((shot.rot * Vec3::NEG_Z).as_dvec3());
            if (150..180).contains(&step) {
                assert!((0.01..0.1).contains(&wrap(view - yaw)), "{}", view - yaw);
            }
            if step >= 180 {
                lags.push(lag);
            }
            assert!(shot.at.y >= CLEAR);
        }
        assert!(peak > 0.05, "{peak}");
        // After the turn it swings back in behind without passing.
        let past = lags.iter().fold(0.0_f64, |a, &l| a.max(l));
        assert!(past <= 0.1 * peak, "{past} of {peak}");
        assert!(lags.last().unwrap().abs() < 0.01 * peak);
    }

    /// The chase view, from afar or close by, once settled behind a car moving
    /// so, on level ground.
    fn settled(m: &Motion, near: f64) -> Shot {
        let mut rig = Rig {
            near: Spring::at(near),
            ..default()
        };
        let mut step = |_| {
            rig.feel(m, DT);
            rig.chase(m, (0.0, 0.0), &FlatGround(0.0), &[], &[], DT)
        };
        (0..600).map(&mut step).last().unwrap()
    }

    #[test]
    fn view_widens_as_ever_in_town_and_on_to_the_fastest_the_cars_go() {
        let views = |speed: f64| [chase_fov(speed), driver_fov(speed)];
        // In town as it always has, seen from behind and from the seat.
        let town = |mph: f64| views(mph * MPH).map(|fov| (10.0 * fov).round() / 10.0);
        assert_eq!(
            [0.0, 25.0, 30.0].map(town),
            [[56.0, 44.0], [62.9, 47.5], [64.0, 48.0]]
        );
        let at = settled(&moving(DVec3::ZERO, 0.0, 25.0 * MPH), 0.0).at;
        assert!(at.distance(DVec3::new(0.0, 2.415, 7.346)) < 0.002, "{at}");
        // Half of what it does by 70 mph, all of it by the fastest, and more
        // for every bit of speed between.
        let share = |speed: f64| {
            let [chase, seat] = views(speed);
            ((chase - 56.0) / 28.0, (seat - 44.0) / 16.0)
        };
        for (speed, most) in [(70.0 * MPH, 0.5), (170.0 * MPH, 0.95), (90.0, 1.0)] {
            let (chase, seat) = share(speed);
            assert!((chase - most).abs() < 0.05 && (seat - most).abs() < 0.05);
        }
        for speed in (0..90).map(f64::from) {
            let (slow, fast) = (share(speed), share(speed + 1.0));
            assert!(fast.0 > slow.0 && fast.1 > slow.1, "{speed}");
        }
        // As wide backward, and sideways as in a spin.
        let ahead = settled(&moving(DVec3::ZERO, 0.0, 40.0), 0.0).fov;
        for degrees in [90.0, 180.0] {
            assert!((settled(&sliding(degrees, 40.0), 0.0).fov - ahead).abs() < 1e-6);
        }
        // The springs keep it there through any change of speed.
        let mut rig = Rig::default();
        for (k, speed) in [0.0, 40.0, 0.0, 25.0, 90.0, -10.0].iter().enumerate() {
            for _ in 0..90 {
                let m = moving(DVec3::ZERO, 0.0, *speed);
                let (f, range) = if k % 2 == 0 {
                    let shot = rig.chase(&m, (0.0, 0.0), &FlatGround(0.0), &[], &[], DT);
                    (shot.fov, 56.0..=84.0)
                } else {
                    (rig.driver(&m, EYE, ROOM, (0.0, 0.0), DT).fov, 44.0..=60.0)
                };
                assert!(range.contains(&f), "{f}");
            }
        }
    }

    #[test]
    fn full_power_leaves_the_camera_further_behind_at_speed_but_not_in_town() {
        let back = |speed: f64, throttle: f64| {
            let m = Motion {
                throttle,
                ..moving(DVec3::ZERO, 0.0, speed)
            };
            settled(&m, 0.0).at.z
        };
        assert_eq!(back(25.0 * MPH, 1.0), back(25.0 * MPH, 0.0));
        let (off, on) = (back(76.0, 0.0), back(76.0, 1.0));
        assert!((0.4..1.0).contains(&(on - off)), "{off} {on}");
        // Off the throttle it is in, so the car keeps much of its size.
        assert!(off < AFAR.x, "{off}");
    }

    /// A car heading north that slides so many degrees to the left of its
    /// nose at `speed`.
    fn sliding(degrees: f64, speed: f64) -> Motion {
        let (side, ahead) = degrees.to_radians().sin_cos();
        Motion {
            side: side * speed,
            ..moving(DVec3::ZERO, 0.0, ahead * speed)
        }
    }

    /// How far round from the north a shot hangs and looks, degrees, positive
    /// when it is behind a car going left of north.
    fn round(shot: &Shot, m: &Motion) -> [f64; 2] {
        let look = (shot.rot * Vec3::NEG_Z).as_dvec3();
        [m.pos - shot.at, look].map(|way| route::yaw_of(way.with_y(0.0)).to_degrees())
    }

    #[test]
    fn a_slide_is_seen_from_the_way_the_car_goes() {
        for near in [0.0, 1.0] {
            let seen = |degrees: f64, speed: f64| {
                let m = sliding(degrees, speed);
                round(&settled(&m, near), &m)
            };
            // In a slide of 30 degrees it hangs and looks about 70% of the way
            // round, either way, at any speed one happens at.
            for speed in [8.0, 20.0, 40.0] {
                for way in [-1.0, 1.0] {
                    let [hangs, looks] = seen(way * 30.0, speed).map(|a| a * way);
                    assert!((19.0..23.0).contains(&hangs), "{speed}: {hangs}");
                    assert!((19.0..23.0).contains(&looks), "{speed}: {looks}");
                }
            }
            // However far the car slides, its nose stays in the picture.
            for degrees in (30..=180).step_by(5) {
                let [_, looks] = seen(f64::from(degrees), 20.0);
                assert!((-0.01..37.0).contains(&looks), "{degrees}: {looks}");
            }
            // On tires that grip, at walking pace, standing and backing up it
            // is behind the car's tail.
            for (degrees, speed) in [(4.9, 40.0), (40.0, 1.9), (90.0, 0.0), (180.0, 12.0)] {
                let [hangs, looks] = seen(degrees, speed).map(f64::abs);
                assert!(hangs < 0.01 && looks < 0.01, "{degrees} at {speed}");
            }
        }
    }

    #[test]
    fn a_handbrake_slide_shows_the_cars_flank_and_turns_the_view_slowly() {
        // On the keys, with no helper against the slide, from 50 mph.
        let mut player = Player::new(DVec3::ZERO, 0.0);
        let assists = Assists {
            auto_shift: true,
            traction_control: false,
            stability: false,
            ..default()
        };
        let (mut rig, ground) = (Rig::default(), FlatGround(0.0));
        let (mut last, mut slid, mut nose, mut view, mut back) =
            (None, 0.0_f64, 0.0_f64, 0.0_f64, 0.0_f64);
        let mut since = None;
        while since < Some(3.0) {
            let t = *since.get_or_insert(0.0);
            let there = player.now.speed > 50.0 * MPH || t > 0.0;
            let keys = Controls {
                throttle: f64::from(u8::from(!there || t > 0.6)),
                steer: f64::from(u8::from(there && t < 0.6)),
                handbrake: there && t < 0.6,
                ..default()
            };
            player.before = player.now;
            player.car.step(DT, &keys, &assists, &ground);
            player.now = player.car.telemetry();
            let m = Motion::of(&player, 1.0, DT);
            rig.feel(&m, DT);
            let shot = rig.chase(&m, (0.0, 0.0), &ground, &[], &[], DT);
            if !there {
                continue;
            }
            since = Some(t + DT);
            let [hangs, looks] = round(&shot, &m).map(f64::to_radians);
            let turned = last.replace(looks).map_or(0.0, |l| wrap(looks - l) / DT);
            (view, back) = (view.max(turned), back.min(turned));
            nose = nose.max(m.turn);
            let slide = -m.side.atan2(m.speed);
            slid = slid.max(slide);
            // The slide shows: the car's flank by as much or more.
            if slide > 20f64.to_radians() {
                assert!(wrap(m.heading() - hangs) > 0.6 * slide, "{t}");
            }
        }
        assert!(slid > 20f64.to_radians(), "{}", slid.to_degrees());
        assert!(view < 0.8 * nose, "{view} {nose}");
        assert!(back > -0.05, "{back}");
    }

    #[test]
    fn the_view_stands_still_while_the_car_whirls_and_comes_round_once() {
        let mut rig = Rig::default();
        let (mut last, mut turns) = (0.0, Vec::new());
        for step in 0..420 {
            // North at 20 m/s, struck into a spin of a turn a second for two
            // and a quarter turns, then off to the west where it points.
            let t = f64::from(step) * DT;
            let yaw = (t - 0.5).clamp(0.0, 2.25) * TAU;
            let whirls = (0.5..2.75).contains(&t);
            let way = if t > 2.75 { FRAC_PI_2 } else { 0.0 };
            let (side, ahead) = (way - yaw).sin_cos();
            let m = Motion {
                turn: if whirls { TAU } else { 0.0 },
                side: 20.0 * side,
                ..moving(DVec3::ZERO, yaw, 20.0 * ahead)
            };
            rig.feel(&m, DT);
            let shot = rig.chase(&m, (0.0, 0.0), &FlatGround(0.0), &[], &[], DT);
            let [_, looks] = round(&shot, &m).map(f64::to_radians);
            let turned = wrap(looks - last);
            // No faster than it follows and the lead into the turn dies away.
            assert!(turned.abs() <= (SPIN + 1.0) * DT, "{t}: {}", turned / DT);
            if (1.5..2.75).contains(&t) {
                assert!(turned.abs() < 0.1 * DT, "{t}: {}", turned / DT);
            }
            last = looks;
            turns.push(turned);
        }
        let (back, on) = turns
            .iter()
            .fold((0.0, 0.0), |(b, o), &t| (b + t.min(0.0), o + t.max(0.0)));
        assert!((last - FRAC_PI_2).abs() < 0.01, "{last}");
        assert!(on < FRAC_PI_2 + 0.3 && back > -0.3, "{on} {back}");
    }

    #[test]
    fn a_slide_that_ends_at_a_standstill_lets_the_view_come_round_gently_once() {
        // Sideways from 12 m/s to rest in a second and a half, the nose still.
        let (mut rig, mut last) = (Rig::default(), None::<f64>);
        for step in 0..300 {
            let speed = 12.0 - f64::from(step.min(90)) * 12.0 / 90.0;
            let m = sliding(60.0, speed);
            rig.feel(&m, DT);
            let shot = rig.chase(&m, (0.0, 0.0), &FlatGround(0.0), &[], &[], DT);
            let [_, looks] = round(&shot, &m);
            let turned = last.replace(looks).map_or(0.0, |l| (looks - l) / DT);
            assert!(
                (-60.0..0.1).contains(&turned),
                "{step}: {turned} degrees a second"
            );
        }
        assert!(last.unwrap().abs() < 0.1, "{last:?}");
    }

    #[test]
    fn put_down_elsewhere_the_view_is_straight_behind_at_once() {
        // Mid-slide, then stood on the road facing east.
        let mut rig = Rig::default();
        let look = |rig: &mut Rig, m: &Motion| {
            rig.feel(m, DT);
            rig.chase(m, (0.0, 0.0), &FlatGround(0.0), &[], &[], DT)
        };
        for _ in 0..60 {
            look(&mut rig, &sliding(40.0, 20.0));
        }
        rig.chase = None;
        let m = moving(DVec3::X * 300.0, -FRAC_PI_2, 0.0);
        for _ in 0..30 {
            let [hangs, looks] = round(&look(&mut rig, &m), &m);
            assert!((hangs + 90.0).abs() < 0.01, "{hangs}");
            // All but what the turn it was in still leads the eye.
            assert!((looks + 90.0).abs() < 8.0, "{looks}");
        }
    }

    #[test]
    fn close_by_the_camera_hangs_5_m_back_and_moves_there_smoothly() {
        let m = moving(DVec3::ZERO, 0.0, 0.0);
        let at = settled(&m, 1.0).at;
        assert!(
            (at - DVec3::new(0.0, CLOSE.y, CLOSE.x)).length() < 0.01,
            "{at}"
        );
        let (mut rig, mut last) = (Rig::default(), None::<DVec3>);
        for step in 0..90 {
            rig.hang(step > 10, DT);
            let at = rig.chase(&m, (0.0, 0.0), &FlatGround(0.0), &[], &[], DT).at;
            let speed = last.replace(at).map_or(0.0, |l| at.distance(l) / DT);
            assert!(speed < 12.0, "{step}: {speed} m/s");
        }
        assert!((last.unwrap().z - CLOSE.x).abs() < 0.01, "{last:?}");
        // From there to the seat, and back to the view from afar at once.
        rig.driver(&m, EYE, ROOM, (0.0, 0.0), DT);
        rig.hang(false, DT);
        let back = rig.chase(&m, (0.0, 0.0), &FlatGround(0.0), &[], &[], DT);
        assert!((back.at.z - AFAR.x).abs() < 0.01, "{}", back.at);
    }

    #[test]
    fn close_by_and_at_speed_it_stays_clear_of_walls_cars_and_trucks() {
        let ground = FlatGround(0.0);
        let wall = Wall::tall(DVec2::new(-20.0, 3.0), DVec2::new(20.0, 3.0));
        for (near, speed) in [(0.0, 76.0), (1.0, 0.0), (1.0, 25.0), (1.0, 76.0)] {
            let m = moving(DVec3::ZERO, 0.0, speed);
            let shot = |walls: &[Wall], cars: &[Solid], look: f64| {
                let mut rig = Rig {
                    near: Spring::at(near),
                    ..default()
                };
                rig.chase(&m, (look, 0.0), &ground, walls, cars, DT)
            };
            // A building's face 3 m behind.
            let at = shot(&[wall], &[], 0.0).at;
            assert!(at.z <= 3.0 - MARGIN + 1e-9, "{near} {speed}: {at}");
            // A sedan, a van and a truck 1.5 m behind the tail.
            for kind in [Kind::Sedan, Kind::Van, Kind::Semi] {
                let [from, to, height] = cabin(kind);
                let car = Solid {
                    center: DVec3::new(0.3, 0.0, 2.3 + 1.5 + (from + to) / 2.0),
                    yaw: 0.0,
                    half: DVec2::new(1.0, (to - from) / 2.0),
                    height,
                };
                for k in 0..=72 {
                    let from = shot(&[], &[car], f64::from(k) * 5f64.to_radians()).at;
                    let tail = DVec3::new(0.0, TAIL.y, TAIL.x);
                    // Nowhere round the car is it in the other's cabin, and
                    // from behind nothing stands before the tail.
                    let way = if k == 0 { tail - from } else { DVec3::ZERO };
                    let own = Solid {
                        height: height - ABOVE,
                        ..car
                    };
                    assert!(
                        meets(from, way, &own, 0.0).is_none(),
                        "{kind:?} {k} {near} {speed}: {from}"
                    );
                }
            }
        }
    }

    /// Ground rising one in one toward +z from z = 2, and rolling hills along x.
    struct Hill;

    impl Ground for Hill {
        fn contact(&self, x: f64, z: f64, _: f64) -> Option<Contact> {
            Some(Contact {
                height: (z - 2.0).max(0.0) + 2.0 * (x / 15.0).sin(),
                normal: DVec3::Y,
                surface: Surface::Grass,
            })
        }
    }

    #[test]
    fn chase_stays_over_the_ground() {
        let mut rig = Rig::default();
        let height = |p: DVec3| Hill.contact(p.x, p.z, p.y).unwrap().height;
        // Backing toward the bank, then driving along the hills looking back.
        for step in 0..900 {
            let (pos, yaw, look) = if step < 300 {
                (
                    DVec3::new(0.0, 0.0, 2.0 - f64::from(step) / 300.0),
                    0.0,
                    0.0,
                )
            } else {
                let x = f64::from(step - 300) * 0.3;
                (DVec3::new(x, 0.0, -20.0), -FRAC_PI_2, PI)
            };
            let m = moving(pos.with_y(height(pos)), yaw, 10.0);
            let at = rig.chase(&m, (look, 0.0), &Hill, &[], &[], DT).at;
            assert!(at.y >= height(at) + CLEAR - 1e-9, "{step}: {at}");
        }
    }

    #[test]
    fn chase_stays_out_of_walls() {
        // A building's face 3 m behind the car, north-facing.
        let wall = Wall::tall(DVec2::new(-20.0, 3.0), DVec2::new(20.0, 3.0));
        let (mut rig, ground) = (Rig::default(), FlatGround(0.0));
        let m = moving(DVec3::ZERO, 0.0, 0.0);
        let shot = rig.chase(&m, (0.0, 0.0), &ground, &[wall], &[], DT);
        let at = shot.at;
        assert!(at.z <= 3.0 - MARGIN + 1e-9 && at.y > AFAR.y, "{at}");
        // From there it still sees the road ahead, and with the wall 1.5 m
        // further off all of the car too.
        let edges = |shot: &Shot| {
            let pitch = f64::from(shot.rot.to_euler(EulerRot::YXZ).1);
            let half = shot.fov.to_radians() / 2.0;
            [pitch - half, pitch + half]
        };
        assert!(edges(&shot)[1] > EDGE - 1e-3, "{:?}", edges(&shot));
        let off = Wall::tall(DVec2::new(-20.0, 4.5), DVec2::new(20.0, 4.5));
        let far = Rig::default().chase(&m, (0.0, 0.0), &ground, &[off], &[], DT);
        let tail = (BUMPER - far.at.y).atan2(far.at.z - TAIL.x);
        let [low, high] = edges(&far);
        assert!(low < tail && high > EDGE - 1e-3, "{low} {tail} {high}");
        // Away from it, the camera slides back out to its place.
        let mut last = at.z;
        for _ in 0..300 {
            let at = rig.chase(&m, (0.0, 0.0), &ground, &[], &[], DT).at;
            assert!(at.z >= last - 1e-9);
            last = at.z;
        }
        assert!((last - AFAR.x).abs() < 0.05, "{last}");
        // A wall beside the arm is not in the way.
        let side = Wall::tall(DVec2::new(1.0, -5.0), DVec2::new(1.0, 10.0));
        let (from, to) = (DVec3::Y * AIM, DVec3::new(0.0, AFAR.y, AFAR.x));
        assert_eq!(room(from, to, &[side], MARGIN), 1.0);
        // Nor is the barrier a curving ramp puts behind the car, which the
        // arm passes over, nor a deck's high above; one as tall as it is.
        let low = Wall {
            top: 1.0,
            base: -0.5,
            ..wall
        };
        let deck = Wall {
            top: 7.0,
            base: 5.5,
            ..wall
        };
        assert_eq!(room(from, to, &[low, deck], MARGIN), 1.0);
        assert!(room(from, to, &[Wall { top: 2.0, ..low }], MARGIN) < 0.6);
    }

    #[test]
    fn chase_sees_the_car_past_those_behind_it() {
        // Queued 1.5 m behind the car's tail, turned a little, as at a
        // light: a cabin `from` to `to` back from that car's front.
        let behind = |[from, to, height]: [f64; 3]| Solid {
            center: DVec3::new(0.3, 0.0, 2.3 + 1.5 + (from + to) / 2.0),
            yaw: 0.2,
            half: DVec2::new(1.0, (to - from) / 2.0),
            height,
        };
        let inside = |c: &Solid, p: DVec3| {
            let q = DQuat::from_rotation_y(-c.yaw) * (p - c.center);
            q.x.abs() < c.half.x && q.z.abs() < c.half.y && q.y < c.height
        };
        let m = moving(DVec3::ZERO, 0.0, 0.0);
        let [sedan, van] = [Kind::Sedan, Kind::Van].map(|k| behind(cabin(k)));
        let truck = behind([0.2, 6.0, 3.2]);
        for car in [sedan, van, truck] {
            let mut rig = Rig::default();
            let mut at = |yaw| {
                let ground = FlatGround(0.0);
                rig.chase(&m, (yaw, 0.0), &ground, &[], &[car], DT).at
            };
            let (from, tail) = (at(0.0), DVec3::new(0.0, TAIL.y, TAIL.x));
            for k in 0..=50 {
                let p = from.lerp(tail, f64::from(k) / 50.0);
                assert!(!inside(&car, p), "{} m: {p} from {from}", car.height);
            }
            // Over the sedan from where it always is, over the van from
            // higher up, and in ahead of the truck.
            if car.height < 1.5 {
                assert!((from - DVec3::new(0.0, AFAR.y, AFAR.x)).length() < 1e-9);
            } else if car.height < 2.0 {
                assert!(from.y > AFAR.y + 0.5 && from.z > AFAR.x - 1.0, "{from}");
            } else {
                assert!(from.z < 4.0 && from.y > AFAR.y, "{from}");
            }
            // Sweeping round, it never enters it.
            for k in 0..=72 {
                let p = at(f64::from(k) * 5f64.to_radians());
                assert!(!inside(&car, p), "{k}: {p}");
            }
        }
    }

    #[test]
    fn a_long_truck_close_behind_is_in_reach() {
        // Its nose 4 m behind the car's tail, where the camera hangs.
        let (length, width) = Kind::Semi.size();
        let middle = DVec3::Z * (2.3 + 4.0 + f64::from(length) / 2.0);
        assert!(in_reach(DVec3::ZERO, middle, length));
        assert!(!in_reach(DVec3::ZERO, middle * 2.0, length));
        // The camera stays ahead of it, whatever the speed.
        let [from, to, height] = cabin(Kind::Semi);
        let truck = Solid {
            center: middle,
            yaw: 0.0,
            half: DVec2::new(f64::from(width), to - from) / 2.0,
            height,
        };
        for speed in [0.0, 31.0] {
            let m = moving(DVec3::ZERO, 0.0, speed);
            let ground = FlatGround(0.0);
            let at = Rig::default()
                .chase(&m, (0.0, 0.0), &ground, &[], &[truck], DT)
                .at;
            assert!(at.z < 6.3 && at.z > 3.0, "{speed}: {at}");
        }
    }

    #[test]
    fn chase_comes_in_smoothly_as_it_swings_past_a_corner() {
        // Turning on the spot, a quarter turn in two seconds, with a
        // building's corner 4 m behind.
        let wall = Wall::tall(DVec2::new(-20.0, 4.0), DVec2::new(-1.0, 4.0));
        let (mut rig, mut last) = (Rig::default(), None::<DVec3>);
        let mut nearest = f64::INFINITY;
        for step in 0..120 {
            let m = moving(DVec3::ZERO, f64::from(step) / 60.0 * -FRAC_PI_2 / 2.0, 0.0);
            let ground = FlatGround(0.0);
            let at = rig.chase(&m, (0.0, 0.0), &ground, &[wall], &[], DT).at;
            let at = m.rot.inverse() * at;
            let speed = last.map_or(0.0, |l| at.distance(l) / DT);
            assert!(speed < 20.0, "{step}: {speed} m/s");
            (last, nearest) = (Some(at), nearest.min(at.z));
        }
        assert!(nearest < 4.5, "{nearest}");
    }

    #[test]
    fn looking_round_keeps_the_chase_camera_clear() {
        // A building's face 2.5 m to the car's right, on the hills.
        let wall = Wall::tall(DVec2::new(2.5, -20.0), DVec2::new(2.5, 20.0));
        let height = |p: DVec3| Hill.contact(p.x, p.z, p.y).unwrap().height;
        let (mut rig, reach) = (Rig::default(), look::ORBIT);
        let m = moving(DVec3::ZERO, 0.0, 0.0);
        for k in 0..=72 {
            let yaw = f64::from(k) * 5f64.to_radians();
            for pitch in [-reach.down, 0.0, reach.up] {
                let at = rig.chase(&m, (yaw, pitch), &Hill, &[wall], &[], DT).at;
                assert!(at.x < 2.5 - 0.1, "{yaw} {pitch}: {at}");
                assert!(at.y >= height(at) + CLEAR - 1e-9, "{yaw} {pitch}: {at}");
            }
        }
        // Looking down lifts it over the roof and looking up lowers it,
        // with no wall to hold it in.
        let mut rig = Rig::default();
        let mut high = |pitch| {
            rig.chase(&m, (0.0, pitch), &FlatGround(0.0), &[], &[], DT)
                .at
                .y
        };
        assert!(high(-reach.down) > AFAR.y + 2.0);
        assert!(high(reach.up) < AFAR.y - 0.8);
        assert!((high(0.0) - AFAR.y).abs() < 1e-9);
    }

    #[test]
    fn driver_head_gives_and_horizon_steadies() {
        let mut rig = Rig::default();
        // Braking hard in a left turn on a body rolled 4° to the right.
        let m = Motion {
            rot: DQuat::from_rotation_z(-0.07),
            speed: 15.0,
            surge: -8.0,
            sway: 5.0,
            turn: 0.4,
            ..default()
        };
        for _ in 0..120 {
            rig.feel(&m, DT);
            rig.driver(&m, EYE, ROOM, (0.0, 0.0), DT);
        }
        let shot = rig.driver(&m, EYE, ROOM, (0.0, 0.0), DT);
        let eye = m.rot * EYE;
        let moved = m.rot.inverse() * (shot.at - eye);
        // Thrown forward and out to the right, by a few centimeters.
        assert!(
            moved.z < -0.03 && moved.x > 0.02 && moved.length() < 0.09,
            "{moved}"
        );
        let (yaw, pitch, roll) = shot.rot.to_euler(EulerRot::YXZ);
        assert!(yaw > 0.0 && f64::from(yaw) <= MAX_INTO + 1e-6, "{yaw}");
        assert!(f64::from(pitch) < -TILT, "{pitch}");
        assert!((f64::from(roll) + 0.035).abs() < 1e-3, "{roll}");
    }

    #[test]
    fn head_turns_about_the_neck_inside_its_room() {
        let mut rig = Rig::default();
        let m = moving(DVec3::ZERO, 0.0, 0.0);
        let eye_at = |rig: &mut Rig, yaw: f64| rig.driver(&m, EYE, ROOM, (yaw, 0.0), DT).at;
        assert!(eye_at(&mut rig, 0.0).distance(EYE) < 1e-9);
        // A quarter turn left swings the eye left and back about the neck.
        let left = eye_at(&mut rig, FRAC_PI_2);
        assert!(left.x < EYE.x - 0.08 && left.z > EYE.z + 0.03, "{left}");
        for k in -30..=30 {
            let at = eye_at(&mut rig, f64::from(k) * 0.05);
            assert!(at.cmpge(ROOM[0]).all() && at.cmple(ROOM[1]).all(), "{at}");
        }
    }
}
