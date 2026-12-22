//! The view. It chases the car or rides in the driver's seat (V switches,
//! and the save keeps the choice; `--chase` and `--driver` override it),
//! and looks round where the pointer turns it (see `look` and `pointer`),
//! or left, back or right while J, K or L is held. With `--at` it stands still; with `--fly`
//! it flies: W A S D move, Space and Left Shift rise and sink, the arrow
//! keys turn.
//!
//! The chase camera hangs on a springy arm: it swings round after the car,
//! looks a little into the turn, drops back and widens with speed, and eases
//! back under power and closer under braking. Looking round circles it about
//! the car. It stays out of buildings and above the ground. From the seat
//! the head gives a little to the car's pull and leans into a shoulder
//! check, the view widens slightly with speed, and the horizon rolls half as
//! much as the body.

mod look;
mod pointer;

use crate::car::Player;
use crate::ground::WorldGround;
use crate::origin::{OriginFocus, WorldPos};
use crate::traffic_view::{cabin, Traffic};
use crate::{route, Args};
use bevy::{
    math::{DQuat, DVec2, DVec3},
    prelude::*,
};
use pitstop_core::ground::Ground;
use pitstop_traffic::Vehicle;
use pitstop_vehicle::collide::Wall;
use std::f64::consts::{FRAC_PI_2, PI, TAU};

/// The chase camera at rest: this far behind the car's ground point and this
/// high over it, aimed at a point `AIM` high and `AHEAD` in front of it, m.
const BACK: f64 = 7.0;
const HIGH: f64 = 2.3;
const AIM: f64 = 1.0;
const AHEAD: f64 = 12.0;
/// How much further back and higher it hangs at full speed, m.
const PULL: f64 = 0.6;
const LIFT: f64 = 0.2;
/// The speed by which the view has widened and pulled back fully, m/s.
const FULL: f64 = 32.0;
/// Vertical field of view at rest and the most speed adds, degrees. From
/// the seat it is about the 70 degrees across of a racing game's cockpit
/// view at 16:9, so the windscreen fills the view rather than the roof
/// lining and the dashboard.
const CHASE_FOV: (f64, f64) = (56.0, 12.0);
const DRIVER_FOV: (f64, f64) = (44.0, 6.0);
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
/// Meters the chase camera drops back per m/s² of pull, and the most.
const SURGE: f64 = 0.06;
const MAX_SURGE: f64 = 0.5;
/// The chase camera keeps this far from walls, over low ones and over the
/// ground, m, rises up to `OVER` m as walls push it in, and slides back out
/// at this rate, 1/s.
const MARGIN: f64 = 0.5;
const OVER_WALL: f64 = 0.3;
const CLEAR: f64 = 0.5;
const OVER: f64 = 1.8;
const OUT: f64 = 1.5;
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
#[derive(Resource, Default)]
pub struct View {
    pub chase: bool,
    rig: Rig,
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
            app.init_resource::<pointer::Pointer>()
                .add_systems(Update, (pointer::take, follow).chain());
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
        view.chase ^= true;
        player.cockpit = !view.chase;
        view.rig.gaze = look::Gaze::default();
    }
    let (chase, rig) = (view.chase, &mut view.rig);
    if std::mem::replace(&mut *moves, rescue.moves()) != rescue.moves() {
        // Put down somewhere else: straight behind it, not swinging round.
        rig.chase = None;
    }
    let dt = time.delta_secs_f64();
    let m = Motion::of(
        &player,
        fixed.overstep_fraction_f64(),
        fixed.timestep().as_secs_f64(),
    );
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
        let arm = BACK + PULL + MAX_SURGE + HIGH + LIFT;
        let walls = world.walls_near(m.pos.x, m.pos.z, arm + MARGIN);
        let near = |v: &&Vehicle| v.pos.with_y(0.0).distance(m.pos.with_y(0.0)) < arm + 4.0;
        // Their cabins: the arm passes over hoods, trunks and beds.
        let cars: Vec<Solid> = traffic
            .iter()
            .flat_map(|t| t.sim.vehicles().iter().filter(near))
            .map(|v| {
                let [from, to, height] = cabin(v.kind);
                let fwd = DVec3::new(-v.yaw.sin(), 0.0, -v.yaw.cos());
                let middle = f64::from(v.length) / 2.0 - (from + to) / 2.0;
                Solid {
                    center: v.pos + fwd * middle,
                    yaw: v.yaw,
                    half: DVec2::new(f64::from(v.width) / 2.0, (to - from) / 2.0),
                    height,
                }
            })
            .collect();
        rig.chase(&m, look, &world.ground, &walls, &cars, dt)
    } else {
        let (mut eye, room) = (player.eye(), player.head_room());
        eye.y = (eye.y + RAISE).min(room[1].y - ROOF).max(eye.y);
        rig.driver(&m, eye, room, look, dt)
    };
    let (at, transform, projection) = &mut *camera;
    at.0 = shot.at;
    transform.rotation = shot.rot;
    if let Projection::Perspective(p) = &mut **projection {
        p.fov = (shot.fov as f32).to_radians();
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

/// 0 at rest to 1 at `FULL` speed either way, rising fastest at first.
fn widen(speed: f64) -> f64 {
    let s = (speed.abs() / FULL).min(1.0);
    s * (2.0 - s)
}

fn chase_fov(speed: f64) -> f64 {
    CHASE_FOV.0 + CHASE_FOV.1 * widen(speed)
}

fn driver_fov(speed: f64) -> f64 {
    DRIVER_FOV.0 + DRIVER_FOV.1 * widen(speed)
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
        Self {
            pos,
            rot,
            speed: now.vel.dot(fwd),
            surge: acc.dot(fwd),
            sway: acc.dot(left),
            turn: wrap(yaw(now.rot) - yaw(before.rot)) / step,
        }
    }

    fn heading(&self) -> f64 {
        route::yaw_of(self.rot * DVec3::NEG_Z)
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
    /// Which view the springs below are set for, if any.
    chase: Option<bool>,
    fov: Spring,
    /// The chase arm's heading, and the share of its length that walls allow.
    arm: Spring,
    reach: f64,
    /// The driver's view pitch and roll.
    pitch: Spring,
    roll: Spring,
}

impl Rig {
    fn feel(&mut self, m: &Motion, dt: f64) {
        self.surge.step(m.surge.clamp(-12.0, 12.0), FEEL, dt);
        self.sway.step(m.sway.clamp(-12.0, 12.0), FEEL, dt);
        self.turn.step(m.turn.clamp(-3.0, 3.0), FEEL, dt);
    }

    /// Sets the springs of a view just switched to where they settle.
    fn cut(&mut self, chase: bool, m: &Motion, fov: f64) {
        if self.chase != Some(chase) {
            self.chase = Some(chase);
            self.fov = Spring::at(fov);
            self.arm = Spring::at(m.heading());
            self.reach = 1.0;
            let (_, pitch, roll) = m.rot.to_euler(EulerRot::YXZ);
            (self.pitch, self.roll) = (Spring::at(pitch), Spring::at(roll * ROLL));
        }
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
        self.cut(true, m, chase_fov(m.speed));
        let heading = m.heading();
        // The arm swings round after the car, but never trails it by much.
        let lag = wrap(self.arm.turn(heading, SWING, dt) - heading);
        if lag.abs() > MAX_LAG {
            self.arm = Spring::at(heading + lag.clamp(-MAX_LAG, MAX_LAG));
        }
        let w = widen(m.speed);
        let back = BACK + PULL * w + (SURGE * self.surge.x).clamp(-MAX_SURGE, MAX_SURGE);
        let high = HIGH + LIFT * w;
        let rise = high.atan2(back) - look.1;
        let arm = DQuat::from_rotation_y(self.arm.x + look.0)
            * DVec3::new(0.0, rise.sin(), rise.cos())
            * high.hypot(back);
        let pivot = m.pos + DVec3::Y * AIM;
        let full = m.pos + arm;

        // Walls and cars taller than the arm pull the camera in at once and
        // let it out slowly; drawn in close it rises to look over the roof.
        let room = room(pivot, full, walls)
            .min(clear_of(pivot, full, cars))
            .min(1.0);
        self.reach = if room < self.reach {
            room
        } else {
            self.reach + (room - self.reach) * (1.0 - (-OUT * dt).exp())
        };
        let k = self.reach;
        let mut at = pivot + (full - pivot) * k + DVec3::Y * OVER * (1.0 - k);
        if let Some(c) = ground.contact(at.x, at.z, at.y) {
            at.y = at.y.max(c.height + CLEAR);
        }

        // Aimed ahead, where the car is turning.
        let lead = (LEAD * self.turn.x).clamp(-MAX_LEAD, MAX_LEAD);
        // Looking down from above, it aims nearer the car, which stays in view.
        let ahead = AHEAD * (1.0 + look.1.min(0.0) / look::ORBIT.down);
        let aim = pivot + DQuat::from_rotation_y(heading + lead + look.0) * DVec3::NEG_Z * ahead;
        Shot {
            at,
            rot: Transform::default()
                .looking_to((aim - at).as_vec3(), Vec3::Y)
                .rotation,
            fov: self.fov.step(chase_fov(m.speed), WIDEN, dt),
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
        self.cut(false, m, driver_fov(m.speed));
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
            at: m.pos + m.rot * (eye + head).clamp(room[0], room[1]),
            rot: (car * turn).as_quat(),
            fov: self.fov.step(driver_fov(m.speed), WIDEN, dt),
        }
    }
}

/// A traffic car's cabin, which the chase camera keeps out of: its middle
/// on the ground, its heading (0 faces -z), half width and half length, and
/// the height of its roof, m.
#[derive(Clone, Copy, Debug)]
struct Solid {
    center: DVec3,
    yaw: f64,
    half: DVec2,
    height: f64,
}

/// The chase camera keeps this far above a cabin's roof, m: enough for the
/// near plane, so the arm still passes over a sedan close behind.
const ABOVE: f64 = 0.15;

/// The share of the way from `from` to `to` the camera can go and stay
/// `MARGIN` beside and `ABOVE` over every cabin: all of it if none is in
/// the way.
fn clear_of(from: DVec3, to: DVec3, cars: &[Solid]) -> f64 {
    cars.iter().fold(1.0, |most: f64, c| {
        // In the car's frame, its cabin grown by the margins.
        let turn = DQuat::from_rotation_y(-c.yaw);
        let (a, d) = (turn * (from - c.center), turn * (to - from));
        let hi = DVec3::new(c.half.x + MARGIN, c.height + ABOVE, c.half.y + MARGIN);
        let lo = DVec3::new(-hi.x, -1.0, -hi.z);
        let (mut enter, mut leave) = (0.0_f64, 1.0_f64);
        for i in 0..3 {
            if d[i].abs() < 1e-12 {
                if a[i] < lo[i] || a[i] > hi[i] {
                    return most;
                }
                continue;
            }
            let (t0, t1) = ((lo[i] - a[i]) / d[i], (hi[i] - a[i]) / d[i]);
            (enter, leave) = (enter.max(t0.min(t1)), leave.min(t0.max(t1)));
        }
        if enter <= leave {
            most.min(enter)
        } else {
            most
        }
    })
}

/// The share of the way from `from` to `to` the camera can go and stay
/// `MARGIN` short of every wall in the way: all of it if none is. It passes
/// `OVER_WALL` or more over a low one, such as a ramp's barrier, and under
/// one high over the street.
fn room(from: DVec3, to: DVec3, walls: &[Wall]) -> f64 {
    let flat = |p: DVec3| DVec2::new(p.x, p.z);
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
            let met = (0.0..=length + MARGIN).contains(&s)
                && (0.0..=1.0).contains(&u)
                && (w.base..w.top + OVER_WALL).contains(&y);
            met.then_some(s)
        })
        .fold(f64::INFINITY, f64::min);
    ((hit - MARGIN) / length).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use pitstop_core::ground::{Contact, FlatGround, Surface};

    const DT: f64 = 1.0 / 60.0;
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

    #[test]
    fn view_widens_within_bounds() {
        let mut last = 0.0;
        for k in 0..=200 {
            let speed = f64::from(k) * 0.5;
            let (c, d) = (chase_fov(speed), driver_fov(speed));
            assert!((56.0..=68.0).contains(&c) && (44.0..=50.0).contains(&d));
            assert!(c >= last && chase_fov(-speed) == c);
            last = c;
        }
        // The springs keep it there through any change of speed.
        let mut rig = Rig::default();
        for (k, speed) in [0.0, 40.0, 0.0, 25.0, 90.0, -10.0].iter().enumerate() {
            for _ in 0..90 {
                let m = moving(DVec3::ZERO, 0.0, *speed);
                let (f, range) = if k % 2 == 0 {
                    let shot = rig.chase(&m, (0.0, 0.0), &FlatGround(0.0), &[], &[], DT);
                    (shot.fov, 56.0..=68.0)
                } else {
                    (rig.driver(&m, EYE, ROOM, (0.0, 0.0), DT).fov, 44.0..=50.0)
                };
                assert!(range.contains(&f), "{f}");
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
        let at = rig.chase(&m, (0.0, 0.0), &ground, &[wall], &[], DT).at;
        assert!(at.z <= 3.0 - MARGIN + 1e-9 && at.y > HIGH, "{at}");
        // Away from it, the camera slides back out to its place.
        let mut last = at.z;
        for _ in 0..300 {
            let at = rig.chase(&m, (0.0, 0.0), &ground, &[], &[], DT).at;
            assert!(at.z >= last - 1e-9);
            last = at.z;
        }
        assert!((last - BACK).abs() < 0.05, "{last}");
        // A wall beside the arm is not in the way.
        let side = Wall::tall(DVec2::new(1.0, -5.0), DVec2::new(1.0, 10.0));
        let (from, to) = (DVec3::Y * AIM, DVec3::new(0.0, HIGH, BACK));
        assert_eq!(room(from, to, &[side]), 1.0);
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
        assert_eq!(room(from, to, &[low, deck]), 1.0);
        assert!(room(from, to, &[Wall { top: 2.0, ..low }]) < 0.6);
    }

    #[test]
    fn chase_stays_out_of_tall_cars_and_over_low_ones() {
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
        // A van: the camera comes in ahead of it and rises over the roof.
        let van = behind(cabin(pitstop_traffic::Kind::Van));
        let mut rig = Rig::default();
        let at = rig
            .chase(&m, (0.0, 0.0), &FlatGround(0.0), &[], &[van], DT)
            .at;
        assert!(
            !inside(&van, at) && at.z < BACK - 0.5 && at.y > HIGH,
            "{at}"
        );
        // Sweeping round, it never enters it.
        for k in 0..=72 {
            let yaw = f64::from(k) * 5f64.to_radians();
            let at = rig
                .chase(&m, (yaw, 0.0), &FlatGround(0.0), &[], &[van], DT)
                .at;
            assert!(!inside(&van, at), "{yaw}: {at}");
        }
        // A sedan's roof is below the arm, which stays where it was.
        let sedan = behind(cabin(pitstop_traffic::Kind::Sedan));
        let mut rig = Rig::default();
        let at = rig
            .chase(&m, (0.0, 0.0), &FlatGround(0.0), &[], &[sedan], DT)
            .at;
        assert!(
            (at.z - BACK).abs() < 1e-9 && (at.y - HIGH).abs() < 1e-9,
            "{at}"
        );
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
                assert!(at.x < 2.5 - 0.15, "{yaw} {pitch}: {at}");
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
        assert!(high(-reach.down) > HIGH + 2.0);
        assert!(high(reach.up) < HIGH - 0.8);
        assert!((high(0.0) - HIGH).abs() < 1e-9);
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
