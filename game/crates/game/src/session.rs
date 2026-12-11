//! The break (spec 6.1): drive until the break is over, then park at the
//! marked curb before the grace period runs out, or the autopilot fades out
//! and parks the car there. In free mode there is no timer and Esc parks the
//! car where it stands. Each way ends with a save, `parked` and the exit.

use crate::car::{Lanes, Player};
use crate::ground::WorldGround;
use crate::ipc::{self, Received};
use crate::origin::WorldPos;
use crate::world::Roads;
use crate::{route, save};
use bevy::{input::InputSystems, math::DVec3, prelude::*};
use pitstop_core::ipc::{FromGame, Mode, ParkReason, ToGame};
use pitstop_vehicle::Assists;

/// Parked this close to the marked spot counts, m.
const NEAR: f64 = 8.0;
/// The fade to black before the autopilot parks the car, s.
pub const FADE: f64 = 1.5;
/// The spot is marked this far down the road, m.
const SPOT_AHEAD: f64 = 60.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spot {
    /// The ground point under the parked car's middle.
    pub pos: DVec3,
    pub yaw: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Phase {
    /// No timer: free mode, or before `show`.
    Free,
    Driving {
        ends: f64,
    },
    /// The break is over: park at `spot` before `grace_ends`.
    Parking {
        spot: Spot,
        grace_ends: f64,
    },
    /// Fading out until `done`, when the autopilot parks the car at `spot`.
    Fading {
        spot: Spot,
        done: f64,
    },
    Over(ParkReason),
}

/// Times are seconds on any clock that keeps running.
#[derive(Resource, Debug)]
pub struct Session {
    pub phase: Phase,
    grace: f64,
}

impl Default for Session {
    fn default() -> Self {
        Self {
            phase: Phase::Free,
            grace: 0.0,
        }
    }
}

impl Session {
    pub fn show(&mut self, mode: Mode, break_seconds: u32, grace_seconds: u32, now: f64) {
        self.grace = f64::from(grace_seconds);
        self.phase = match mode {
            Mode::Free => Phase::Free,
            Mode::Break => Phase::Driving {
                ends: now + f64::from(break_seconds),
            },
        };
    }

    /// Esc. Only free mode can be left this way.
    pub fn quit(&mut self) {
        if self.phase == Phase::Free {
            self.phase = Phase::Over(ParkReason::Quit);
        }
    }

    /// Command-Q: any drive ends at once, the car saved where it stands.
    pub fn quit_now(&mut self) {
        if !matches!(self.phase, Phase::Over(_)) {
            self.phase = Phase::Over(ParkReason::Quit);
        }
    }

    /// Moves on to `now` with the car's ground point at `car`, `parked` when
    /// it is at rest with the handbrake on. `spot` marks where to park.
    pub fn tick(&mut self, now: f64, car: DVec3, parked: bool, spot: impl FnOnce() -> Spot) {
        let near = |spot: Spot| car.with_y(0.0).distance(spot.pos.with_y(0.0)) < NEAR;
        self.phase = match self.phase {
            Phase::Driving { ends } if now >= ends => Phase::Parking {
                spot: spot(),
                grace_ends: ends + self.grace,
            },
            Phase::Parking { spot, .. } if parked && near(spot) => Phase::Over(ParkReason::Player),
            Phase::Parking { spot, grace_ends } if now >= grace_ends => Phase::Fading {
                spot,
                done: now + FADE,
            },
            Phase::Fading { done, .. } if now >= done => Phase::Over(ParkReason::Autopilot),
            phase => phase,
        };
    }
}

pub struct SessionPlugin;

impl Plugin for SessionPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Session>()
            .add_systems(PreUpdate, command_keys.after(InputSystems))
            .add_systems(Update, (receive, advance).chain());
    }
}

/// The time since startup on `Time<Real>`'s own base, read now. The frame
/// that wakes a resting game still carries the time it went to rest, and a
/// break timed from that would be over before it began.
pub fn now(time: &Time<Real>) -> f64 {
    time.startup().elapsed().as_secs_f64()
}

/// With Command held the keys do not drive: Command-Q ends the drive, and
/// any other Command key, such as -H or -M, does nothing. The game has no
/// menu to take them (see `place`).
fn command_keys(mut keys: ResMut<ButtonInput<KeyCode>>, mut session: ResMut<Session>) {
    const COMMAND: [KeyCode; 2] = [KeyCode::SuperLeft, KeyCode::SuperRight];
    if !keys.any_pressed(COMMAND) {
        return;
    }
    if keys.just_pressed(KeyCode::KeyQ) {
        session.quit_now();
    }
    let held: Vec<KeyCode> = keys.get_pressed().copied().collect();
    for key in held.into_iter().filter(|k| !COMMAND.contains(k)) {
        keys.reset(key);
    }
}

fn receive(
    mut messages: MessageReader<Received>,
    time: Res<Time<Real>>,
    mut session: ResMut<Session>,
    mut player: ResMut<Player>,
) {
    for Received(message) in messages.read() {
        match *message {
            ToGame::Show {
                mode,
                break_seconds,
                grace_seconds,
                ..
            } => session.show(mode, break_seconds, grace_seconds, now(&time)),
            ToGame::Settings(s) => {
                player.assists = Assists {
                    abs: s.abs,
                    traction_control: s.traction_control,
                    auto_clutch: s.auto_clutch,
                    auto_shift: false,
                    steering: s.steer_assist,
                    ..Assists::default()
                };
            }
            ToGame::Quit => {}
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn advance(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time<Real>>,
    mut session: ResMut<Session>,
    mut player: ResMut<Player>,
    (world, lanes, roads): (Res<WorldGround>, Res<Lanes>, Res<Roads>),
    mut exit: MessageWriter<AppExit>,
    mut seen: Local<Option<Phase>>,
) {
    // The phase this saw last, so a drive ended elsewhere since, by Esc or
    // Command-Q, is wound up here too.
    let before = seen.unwrap_or(session.phase);
    if keys.just_pressed(KeyCode::Escape) {
        session.quit();
    }
    let spot = || {
        let (pos, yaw) = lanes.0.nearest(player.now.pos, player.yaw()).map_or(
            (player.now.pos, player.yaw()),
            |(lane, along)| {
                let half_width = player.spec.half_extents.x;
                route::curb_spot(&roads.0, lane, f64::from(along), SPOT_AHEAD, half_width)
            },
        );
        Spot {
            pos: world.settle(pos),
            yaw,
        }
    };
    let (now, at, parked) = (now(&time), player.now.pos, player.parked());
    session.tick(now, at, parked, spot);
    *seen = Some(session.phase);
    match (before, session.phase) {
        (Phase::Driving { .. }, Phase::Parking { spot, .. }) => {
            // A glowing bay at the curb.
            commands.spawn((
                Mesh3d(meshes.add(Cuboid::new(2.4, 0.04, 5.5))),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: Color::BLACK,
                    emissive: LinearRgba::rgb(0.1, 1.0, 0.4) * 1.5,
                    ..default()
                })),
                WorldPos(spot.pos + DVec3::Y * 0.03),
                Transform::from_rotation(Quat::from_rotation_y(spot.yaw as f32)),
            ));
        }
        (before, Phase::Over(reason)) if before != session.phase => {
            if let Phase::Fading { spot, .. } = before {
                player.place(spot.pos, spot.yaw);
            }
            save::store(&player);
            ipc::send(&FromGame::Parked { reason });
            exit.write(AppExit::Success);
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SPOT: Spot = Spot {
        pos: DVec3::new(100.0, 26.0, -60.0),
        yaw: 0.0,
    };

    #[test]
    fn player_parks_at_the_spot_after_the_break() {
        let mut s = Session::default();
        s.show(Mode::Break, 300, 300, 10.0);
        s.tick(309.9, DVec3::ZERO, false, || unreachable!());
        assert_eq!(s.phase, Phase::Driving { ends: 310.0 });
        s.tick(310.0, DVec3::ZERO, false, || SPOT);
        let parking = Phase::Parking {
            spot: SPOT,
            grace_ends: 610.0,
        };
        assert_eq!(s.phase, parking);
        // Stopped with the handbrake on, but far from the spot.
        s.tick(320.0, DVec3::ZERO, true, || unreachable!());
        assert_eq!(s.phase, parking);
        // At the spot but still rolling.
        let close = SPOT.pos + DVec3::new(1.0, 0.0, 3.0);
        s.tick(330.0, close, false, || unreachable!());
        assert_eq!(s.phase, parking);
        s.tick(331.0, close, true, || unreachable!());
        assert_eq!(s.phase, Phase::Over(ParkReason::Player));
    }

    #[test]
    fn autopilot_parks_after_the_grace_period() {
        let mut s = Session::default();
        s.show(Mode::Break, 300, 60, 0.0);
        s.tick(300.0, DVec3::ZERO, false, || SPOT);
        s.tick(359.9, DVec3::ZERO, true, || unreachable!());
        assert!(matches!(s.phase, Phase::Parking { .. }));
        s.tick(360.0, DVec3::ZERO, false, || unreachable!());
        let fading = Phase::Fading {
            spot: SPOT,
            done: 360.0 + FADE,
        };
        assert_eq!(s.phase, fading);
        s.tick(361.0, DVec3::ZERO, false, || unreachable!());
        assert_eq!(s.phase, fading);
        s.tick(360.0 + FADE, DVec3::ZERO, false, || unreachable!());
        assert_eq!(s.phase, Phase::Over(ParkReason::Autopilot));
    }

    #[test]
    fn free_mode_has_no_timer_and_quits_on_esc() {
        let mut s = Session::default();
        s.show(Mode::Free, 300, 300, 0.0);
        s.tick(1e6, DVec3::ZERO, true, || unreachable!());
        assert_eq!(s.phase, Phase::Free);
        s.quit();
        assert_eq!(s.phase, Phase::Over(ParkReason::Quit));

        // A break cannot be quit.
        let mut s = Session::default();
        s.show(Mode::Break, 300, 300, 0.0);
        s.quit();
        assert_eq!(s.phase, Phase::Driving { ends: 300.0 });
    }

    #[test]
    fn command_q_ends_a_break_and_other_command_keys_do_nothing() {
        let mut app = App::new();
        app.init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Session>()
            .add_systems(Update, command_keys);
        app.world_mut()
            .resource_mut::<Session>()
            .show(Mode::Break, 300, 300, 0.0);
        let press = |app: &mut App, keys: &[KeyCode]| {
            let mut input = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            input.reset_all();
            keys.iter().for_each(|&k| input.press(k));
            app.update();
        };
        // Command-H and -M neither hide anything nor honk, and W alone drives.
        press(
            &mut app,
            &[KeyCode::SuperLeft, KeyCode::KeyH, KeyCode::KeyM],
        );
        let input = app.world().resource::<ButtonInput<KeyCode>>();
        assert!(!input.pressed(KeyCode::KeyH) && !input.pressed(KeyCode::KeyM));
        press(&mut app, &[KeyCode::KeyW]);
        assert!(app
            .world()
            .resource::<ButtonInput<KeyCode>>()
            .pressed(KeyCode::KeyW));
        assert_eq!(
            app.world().resource::<Session>().phase,
            Phase::Driving { ends: 300.0 }
        );
        // Command-Q ends it, and does not shift down on the way.
        press(&mut app, &[KeyCode::SuperRight, KeyCode::KeyQ]);
        assert!(!app
            .world()
            .resource::<ButtonInput<KeyCode>>()
            .pressed(KeyCode::KeyQ));
        assert_eq!(
            app.world().resource::<Session>().phase,
            Phase::Over(ParkReason::Quit)
        );
    }
}
