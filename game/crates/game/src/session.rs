//! The drive. In a break: drive until the break time is up, then
//! park by stopping in the marked bay or by pressing Return, or the autopilot
//! parks there, or at the curb once the bay is out of reach, when the grace
//! period runs out. The menu ends any drive at any moment (`park`). Each way
//! fades out, leaves the car somewhere sensible (`curbside`), saves, sends
//! `parked` and exits; Command-Q does the same at once.

use crate::car::{Lanes, Player};
use crate::ground::WorldGround;
use crate::ipc::{self, Received};
use crate::origin::WorldPos;
use crate::rescue::Rescue;
use crate::world::Roads;
use crate::{route, save};
use bevy::{input::InputSystems, math::DVec3, prelude::*};
use pitstop_core::ipc::{FromGame, Mode, ParkReason, ToGame};
use pitstop_map::{graph::RoadGraph, index::LaneIndex};

/// The fade to black before the drive ends, s.
pub const FADE: f64 = 1.5;
/// The spot is marked this far down the road, m, or for a fast car where it
/// can stop with this much braking, m/s².
const SPOT_AHEAD: f64 = 60.0;
const BRAKING: f64 = 3.0;
/// The marked bay's width and length, and how far outside it the middle of a
/// car parked there may be, m.
const SIZE: (f64, f64) = (2.4, 5.5);
const SLACK: f64 = 0.6;
/// A bay is in sight up to this far ahead, m.
const REACH: f64 = 70.0;
/// A car this close to the curb spot beside it is parked at the curb, m;
/// one in the middle of the lane, about half a meter off, is moved to it.
const AT_CURB: f64 = 0.2;
/// The glowing bay lies this far over the road, m.
const GLOW: f64 = 0.03;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spot {
    /// The ground point under the parked car's middle.
    pub pos: DVec3,
    pub yaw: f64,
}

impl Spot {
    /// How far `to` lies to the right of the car here and ahead of it, m.
    fn see(&self, to: DVec3) -> (f64, f64) {
        let (sin, cos) = self.yaw.sin_cos();
        let d = to - self.pos;
        (d.x * cos - d.z * sin, -d.x * sin - d.z * cos)
    }

    /// Whether a car at `car` stands in the bay here.
    fn holds(&self, car: Spot) -> bool {
        let (right, ahead) = self.see(car.pos);
        right.abs() < SIZE.0 / 2.0 + SLACK
            && ahead.abs() < SIZE.1 / 2.0 + SLACK
            && (car.pos.y - self.pos.y).abs() < 3.0
    }

    /// Whether the driver of a car at `car` sees the bay here and can still
    /// stop in it: it lies a little down the same road, on the same side and
    /// deck.
    pub fn in_reach(&self, car: Spot) -> bool {
        let (right, ahead) = car.see(self.pos);
        let down_the_road = (self.yaw - car.yaw).cos() > 0.5
            && (0.0..REACH).contains(&ahead)
            && right.abs() < 10.0 + ahead / 3.0
            && (car.pos.y - self.pos.y).abs() < 3.0 + 0.08 * ahead;
        down_the_road || self.holds(car)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Phase {
    /// No timer: free mode, or before `show`.
    #[default]
    Free,
    Driving {
        ends: f64,
    },
    /// The break is over: park in the bay at `spot`, or with Return anywhere,
    /// before `grace_ends`.
    Parking {
        spot: Spot,
        grace_ends: f64,
    },
    /// Fading out until `done`, when the car is left at `spot` and the drive
    /// ends for `reason`.
    Fading {
        spot: Spot,
        done: f64,
        reason: ParkReason,
    },
    Over(ParkReason),
}

/// Times are seconds on any clock that keeps running.
#[derive(Resource, Debug, Default)]
pub struct Session {
    pub phase: Phase,
    grace: f64,
    /// Asked to park now, by the menu or Return.
    asked: bool,
    /// Whether the car stood in the bay at the last tick, so only a fresh
    /// stop parks.
    stood: bool,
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

    /// Marks another bay to park at, for a car put down somewhere else since.
    pub fn mark(&mut self, bay: Spot) {
        if let Phase::Parking { spot, .. } = &mut self.phase {
            *spot = bay;
        }
    }

    /// Whether the drive is fading out or over.
    pub fn ending(&self) -> bool {
        matches!(self.phase, Phase::Fading { .. } | Phase::Over(_))
    }

    /// Ends the drive at the next tick, parking the car: the menu, or Return
    /// once the break is over.
    pub fn park(&mut self) {
        self.asked = true;
    }

    /// Command-Q: any drive ends at once.
    pub fn quit_now(&mut self) {
        if !matches!(self.phase, Phase::Over(_)) {
            self.phase = Phase::Over(ParkReason::Quit);
        }
    }

    /// Moves on to `now`, the car at `car`, and at `rest` or not. `bay` marks
    /// a place to park down the road, and `here` is where the car belongs if
    /// the drive ends now (`curbside`).
    pub fn tick(
        &mut self,
        now: f64,
        (car, rest): (Spot, bool),
        bay: impl FnOnce() -> Spot,
        here: impl FnOnce() -> Spot,
    ) {
        let stands = matches!(self.phase, Phase::Parking { spot, .. } if rest && spot.holds(car));
        let parked = stands && !std::mem::replace(&mut self.stood, stands);
        let asked = std::mem::take(&mut self.asked);
        let fade = |spot, reason| Phase::Fading {
            spot,
            done: now + FADE,
            reason,
        };
        self.phase = match self.phase {
            Phase::Free if asked => fade(here(), ParkReason::Quit),
            Phase::Driving { .. } if asked => fade(here(), ParkReason::Player),
            Phase::Driving { ends } if now >= ends => Phase::Parking {
                spot: bay(),
                grace_ends: ends + self.grace,
            },
            Phase::Parking { .. } if asked || parked => fade(here(), ParkReason::Player),
            Phase::Parking { spot, grace_ends } if now >= grace_ends => {
                let spot = if spot.in_reach(car) { spot } else { here() };
                fade(spot, ParkReason::Autopilot)
            }
            Phase::Fading { done, reason, .. } if now >= done => Phase::Over(reason),
            phase => phase,
        };
    }
}

/// Where a car left at `pos` facing `yaw` belongs: where it stands when it
/// is off the road or already at a curb, else at the curb beside its lane,
/// clear of the junction ahead. A car `half_width` wide that reaches onto
/// a lane, a crosswalk or a junction counts as on the road.
pub fn curbside(
    world: &WorldGround,
    lanes: &LaneIndex,
    graph: &RoadGraph,
    pos: DVec3,
    yaw: f64,
    half_width: f64,
) -> Spot {
    let here = Spot { pos, yaw };
    let Some((lane, along)) = lanes.nearest(pos, yaw) else {
        return here;
    };
    let flat = |p: DVec3| p.with_y(0.0);
    let l = &graph.lanes[lane as usize];
    let (middle, _) = route::at(&l.path, f64::from(along));
    // Bridges are not in the ground's roads, but their lanes are lanes.
    let in_lane = flat(middle).distance(flat(pos)) < f64::from(l.width) / 2.0 + half_width;
    let on_road = in_lane
        || world
            .ground
            .road_near(pos.x, pos.z, pos.y, half_width)
            .is_some();
    let (curb, yaw) = route::curb_spot(graph, lane, f64::from(along), 0.0, half_width);
    if !on_road || flat(curb).distance(flat(pos)) < AT_CURB {
        return here;
    }
    Spot {
        pos: world.settle(curb),
        yaw,
    }
}

/// The glowing bay the car may park at.
#[derive(Component)]
struct Bay;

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
pub fn command_keys(mut keys: ResMut<ButtonInput<KeyCode>>, mut session: ResMut<Session>) {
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
            ToGame::Settings(ref s) => crate::car::apply(&mut player, s),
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
    (rescue, mut moves): (Res<Rescue>, Local<u32>),
    mut bays: Query<(&mut WorldPos, &mut Transform), With<Bay>>,
    mut exit: MessageWriter<AppExit>,
    mut seen: Local<Option<Phase>>,
) {
    // The phase this saw last, so a drive ended elsewhere since, by
    // Command-Q, is wound up here too.
    let before = seen.unwrap_or(session.phase);
    if keys.just_pressed(KeyCode::Enter) && matches!(session.phase, Phase::Parking { .. }) {
        session.park();
    }
    let (at, yaw, half_width) = (player.now.pos, player.yaw(), player.spec.half_extents.x);
    let ahead = SPOT_AHEAD.max(player.now.speed.powi(2) / (2.0 * BRAKING));
    let bay = || {
        let (pos, yaw) = lanes.0.nearest(at, yaw).map_or((at, yaw), |(lane, along)| {
            route::curb_spot(&roads.0, lane, f64::from(along), ahead, half_width)
        });
        Spot {
            pos: world.settle(pos),
            yaw,
        }
    };
    let here = || curbside(&world, &lanes.0, &roads.0, at, yaw, half_width);
    if std::mem::replace(&mut *moves, rescue.moves()) != rescue.moves() {
        let spot = bay();
        session.mark(spot);
        for (mut pos, mut transform) in &mut bays {
            pos.0 = spot.pos + DVec3::Y * GLOW;
            transform.rotation = Quat::from_rotation_y(spot.yaw as f32);
        }
    }
    let car = (Spot { pos: at, yaw }, player.at_rest());
    session.tick(now(&time), car, bay, &here);
    *seen = Some(session.phase);
    match (before, session.phase) {
        (Phase::Driving { .. }, Phase::Parking { spot, .. }) => {
            // A glowing bay at the curb.
            commands.spawn((
                Bay,
                Mesh3d(meshes.add(Cuboid::new(SIZE.0 as f32, 0.04, SIZE.1 as f32))),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: Color::BLACK,
                    emissive: LinearRgba::rgb(0.1, 1.0, 0.4) * 1.5,
                    ..default()
                })),
                WorldPos(spot.pos + DVec3::Y * GLOW),
                Transform::from_rotation(Quat::from_rotation_y(spot.yaw as f32)),
            ));
        }
        (before, Phase::Over(reason)) if before != session.phase => {
            let spot = match before {
                Phase::Fading { spot, .. } => spot,
                _ => here(),
            };
            player.place(spot.pos, spot.yaw);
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

    const BAY: Spot = Spot {
        pos: DVec3::new(100.0, 26.0, -60.0),
        yaw: 0.0,
    };
    /// On the way to the bay, 40 m short of it.
    const NEAR: (Spot, bool) = (
        Spot {
            pos: DVec3::new(97.0, 26.0, -20.0),
            yaw: 0.0,
        },
        false,
    );
    const HERE: Spot = Spot {
        pos: DVec3::new(40.0, 26.0, -60.0),
        yaw: 1.0,
    };
    fn none() -> Spot {
        unreachable!()
    }
    fn fading(at: f64, spot: Spot, reason: ParkReason) -> Phase {
        Phase::Fading {
            spot,
            done: at + FADE,
            reason,
        }
    }

    /// A car `ahead` m further on than the bay and `right` m beside it.
    fn beside(right: f64, ahead: f64) -> Spot {
        Spot {
            pos: BAY.pos + DVec3::new(right, 0.0, -ahead),
            yaw: 0.1,
        }
    }

    #[test]
    fn only_a_stop_in_the_bay_parks_after_the_break() {
        let mut s = Session::default();
        s.show(Mode::Break, 300, 300, 10.0);
        // Stopped before the break is over: driving on.
        s.tick(309.9, (BAY, true), none, none);
        assert_eq!(s.phase, Phase::Driving { ends: 310.0 });
        s.tick(310.0, NEAR, || BAY, none);
        let parking = Phase::Parking {
            spot: BAY,
            grace_ends: 610.0,
        };
        assert_eq!(s.phase, parking);
        // At a stand short of it and beside it, and through it on the move.
        for (car, rest) in [
            (beside(0.0, -20.0), true),
            (beside(-3.0, 0.0), true),
            (beside(0.0, 0.0), false),
        ] {
            s.tick(321.0, (car, rest), none, none);
            assert_eq!(s.phase, parking);
        }
        s.tick(322.0, (beside(0.5, -1.0), true), none, || HERE);
        assert_eq!(s.phase, fading(322.0, HERE, ParkReason::Player));
        s.tick(322.0 + FADE, (BAY, true), none, none);
        assert_eq!(s.phase, Phase::Over(ParkReason::Player));
    }

    #[test]
    fn a_bay_is_in_reach_until_it_is_passed() {
        assert!(BAY.in_reach(NEAR.0) && BAY.in_reach(beside(0.0, 1.0)));
        assert!(!BAY.in_reach(beside(-3.0, 20.0)) && !BAY.in_reach(beside(0.0, -300.0)));
        // Not two junctions off, nor round a corner.
        let turned = Spot {
            yaw: 1.3,
            ..beside(0.0, -30.0)
        };
        assert!(!BAY.in_reach(beside(0.0, -110.0)) && !BAY.in_reach(turned));
        // On the way back, and on the road above.
        let back = Spot {
            pos: BAY.pos + DVec3::new(-6.0, 0.0, -30.0),
            yaw: std::f64::consts::PI,
        };
        let mut above = NEAR.0;
        above.pos.y += 8.0;
        assert!(!BAY.in_reach(back) && !BAY.in_reach(above));
    }

    #[test]
    fn a_car_put_down_elsewhere_parks_at_a_bay_there_in_the_same_time() {
        let mut s = Session::default();
        s.show(Mode::Break, 300, 60, 0.0);
        s.mark(HERE);
        assert_eq!(s.phase, Phase::Driving { ends: 300.0 });
        s.tick(300.0, NEAR, || BAY, none);
        s.mark(HERE);
        s.tick(360.0, (HERE, false), none, none);
        assert_eq!(s.phase, fading(360.0, HERE, ParkReason::Autopilot));
    }

    #[test]
    fn autopilot_parks_at_the_bay_after_the_grace_period() {
        let mut s = Session::default();
        s.show(Mode::Break, 300, 60, 0.0);
        s.tick(300.0, NEAR, || BAY, none);
        s.tick(359.9, NEAR, none, none);
        assert!(matches!(s.phase, Phase::Parking { .. }));
        s.tick(360.0, NEAR, none, none);
        assert_eq!(s.phase, fading(360.0, BAY, ParkReason::Autopilot));
        s.tick(361.0, NEAR, none, none);
        assert_eq!(s.phase, fading(360.0, BAY, ParkReason::Autopilot));
        s.tick(360.0 + FADE, NEAR, none, none);
        assert_eq!(s.phase, Phase::Over(ParkReason::Autopilot));
        // Not back at a bay left behind.
        let mut s = Session::default();
        s.show(Mode::Break, 300, 60, 0.0);
        s.tick(300.0, NEAR, || BAY, none);
        s.tick(360.0, (beside(-3.0, 170.0), false), none, || HERE);
        assert_eq!(s.phase, fading(360.0, HERE, ParkReason::Autopilot));
    }

    #[test]
    fn any_drive_can_be_parked_at_any_moment() {
        // A break, before its time is up, and after.
        for (now, reason) in [(5.0, ParkReason::Player), (305.0, ParkReason::Player)] {
            let mut s = Session::default();
            s.show(Mode::Break, 300, 300, 0.0);
            s.tick(now, NEAR, || BAY, none);
            s.park();
            s.tick(now + 1.0, NEAR, none, || HERE);
            assert_eq!(s.phase, fading(now + 1.0, HERE, reason));
        }
        // Free mode has no timer and quits.
        let mut s = Session::default();
        s.show(Mode::Free, 300, 300, 0.0);
        s.tick(1e6, (BAY, true), none, none);
        assert_eq!(s.phase, Phase::Free);
        s.park();
        s.tick(1e6, NEAR, none, || HERE);
        assert_eq!(s.phase, fading(1e6, HERE, ParkReason::Quit));
        // Asking again while it fades changes nothing.
        s.park();
        s.tick(1e6 + 1.0, NEAR, none, none);
        assert_eq!(s.phase, fading(1e6, HERE, ParkReason::Quit));
    }

    #[test]
    fn a_car_left_in_the_road_belongs_at_the_curb() {
        use pitstop_map::fixtures::grid_city;
        use std::f64::consts::FRAC_PI_2;
        // Streets 120 m apart with a 3.3 m lane each way; the one at z =
        // -180 runs east from x = -172 to -68, its eastbound lane at z =
        // -178.35 and its south curb at z = -176.7.
        let graph = std::sync::Arc::new(grid_city(3));
        let (lanes, world) = (LaneIndex::new(&graph), WorldGround::new(graph.clone()));
        let east = -FRAC_PI_2;
        let at = |x: f64, z: f64, yaw: f64| {
            curbside(&world, &lanes, &graph, DVec3::new(x, 0.0, z), yaw, 0.9)
        };
        let curb = Spot {
            pos: DVec3::new(-120.0, 0.0, -177.9),
            yaw: east,
        };
        // At the curb, and on the walk beyond it: left there.
        assert_eq!(at(-120.0, -177.9, east), curb);
        let walk = at(-120.0, -174.0, 0.3);
        assert_eq!(walk.pos, DVec3::new(-120.0, 0.0, -174.0));
        // In the middle of the street's one lane: over to its curb side.
        let middle = at(-120.0, -178.35, east);
        assert!(middle.pos.distance(curb.pos) < 1e-6 && middle.yaw == east);
        // The wrong way in the far lane: turned round to the curb.
        let wrong = at(-120.0, -181.65, east);
        assert!(wrong.pos.distance(curb.pos) < 1e-6 && wrong.yaw == east);
        // In the crosswalk before the junction at x = -60, and in the
        // junction: across it, clear of it on the next street.
        for x in [-70.0, -60.0] {
            let spot = at(x, -178.35, east);
            assert!(
                spot.pos.x > -45.0 && (spot.pos.z + 177.9).abs() < 1e-6,
                "{x}: {spot:?}"
            );
        }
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
