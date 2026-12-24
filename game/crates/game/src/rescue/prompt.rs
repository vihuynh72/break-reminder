//! The key that puts the car back on the road, held so that a tap does
//! nothing by accident, and the line that says so: with a mark filling
//! while the key is down, and by itself to a driver who gets nowhere or is
//! off the road. One who goes on trying both ways and stays where they are
//! is put back without the key, and so is a car that drives itself against
//! something. Neither is stuck that waits behind another car.

use super::{spot, Rescue};
use crate::autodrive::Autodrive;
use crate::car::{Lanes, Player};
use crate::clock::WorldClock;
use crate::coach::{cap, words, Floor, Voice};
use crate::ground::WorldGround;
use crate::hud::PANEL;
use crate::ipc::READY;
use crate::race::Racing;
use crate::session::Spot;
use crate::traffic_view::Traffic;
use crate::world::Roads;
use bevy::{
    math::{DVec2, DVec3},
    prelude::*,
};
use pitstop_core::ground::{Ground, Surface};
use pitstop_map::{
    graph::{Control, Light, RoadGraph},
    index::LaneIndex,
};
use pitstop_race::CarId;
use pitstop_traffic::Vehicle;
use std::ops::Range;
use std::sync::atomic::Ordering::Relaxed;

/// Held this long the key moves the car, s; and the line stays this long
/// after a tap.
const HOLD: f64 = 0.5;
const LINGER: f64 = 1.5;
/// On the throttle this long, s, without getting this far, m, the driver
/// is told of the key: at a stand, or rocking to and fro.
const NOWHERE: [(f64, f64); 2] = [(3.0, 1.0), (5.0, 4.0)];
/// So is one off the road and off any paving, from and until so long after
/// leaving it, s.
const OFF: Range<f64> = 5.0..13.0;
/// Pushed this long in all, s, and this long at least both forward and back,
/// without getting this far, m, the car is stuck for good. It counts while the
/// car goes slower than this, m/s, and wears off while it does not.
const FOR_GOOD: f64 = 8.0;
const EACH_WAY: f64 = 1.5;
const FAR: f64 = 1.0;
const HARDLY: f64 = 0.5;
/// A car that drives itself is put on past what stands within so far before
/// it, m, when it has got nowhere for so long, s.
const BEFORE: f64 = 4.0;
const BLOCKED: f64 = 5.0;
/// It waits at a light no further than this from the line, m, and a driver
/// behind a car that stands no further than that before them.
const AT_LINE: f64 = 12.0;
const BEHIND: f64 = 3.0;

#[derive(Resource, Default)]
pub(super) struct Hold {
    /// How long the key has been down, which moves the car once however long
    /// it stays there, and how long the line still shows.
    held: f64,
    linger: f64,
    /// How long the driver has tried to get away from a place, for each of
    /// `NOWHERE`, and how long the car has been off the road.
    tried: [(f64, DVec3); 2],
    off: f64,
    /// How long the driver has pushed the car forward and back without
    /// moving it, and from where.
    pushed: [f64; 2],
    from: DVec3,
    /// How long the car has driven itself against something, and where.
    blocked: (f64, DVec3),
    /// Whether another car stands right before it.
    behind: bool,
}

/// Whether one of `cars` stands right before the player's.
fn behind(player: &Player, cars: &[Vehicle]) -> bool {
    let (t, half) = (&player.now, player.spec.half_extents);
    let nose = half.y - player.spec.box_offset;
    cars.iter().any(|v| {
        let fwd = DVec3::new(-v.yaw.sin(), 0.0, -v.yaw.cos()) * f64::from(v.length) / 2.0;
        let side = DVec3::new(-fwd.z, 0.0, fwd.x).normalize() * f64::from(v.width) / 2.0;
        // Its corners from the middle of the player's bumper: right, and ahead.
        let corners = [fwd + side, fwd - side, -fwd + side, -fwd - side].map(|c| {
            let q = t.rot.inverse() * (v.pos + c - t.pos);
            DVec2::new(q.x, -q.z - nose)
        });
        let lo = corners.iter().fold(DVec2::INFINITY, |a, &c| a.min(c));
        let hi = corners.iter().fold(DVec2::NEG_INFINITY, |a, &c| a.max(c));
        v.speed < HARDLY
            && (v.pos.y - t.pos.y).abs() < 2.5
            && (lo.x < half.x && hi.x > -half.x)
            && (lo.y < BEHIND && hi.y > 0.0)
    })
}

/// Notes the car the player waits behind, if any.
pub(super) fn look(traffic: Res<Traffic>, player: Res<Player>, mut hold: ResMut<Hold>) {
    if READY.load(Relaxed) {
        hold.behind = behind(&player, traffic.sim.vehicles());
    }
}

/// Whether the car at `spot` is at the line of a light that is not green for
/// every way on, at world time `t`.
fn at_a_light(graph: &RoadGraph, lanes: &LaneIndex, spot: Spot, t: f64) -> bool {
    lanes
        .nearest(spot.pos, spot.yaw)
        .is_some_and(|(id, along)| {
            let lane = &graph.lanes[id as usize];
            lane.length - along < AT_LINE as f32
                && lane.outgoing.iter().any(|&c| {
                    let node = graph.connections[c as usize].node;
                    match graph.nodes[node as usize].control {
                        Control::Signal(s) => graph.signals[s as usize].light(c, t) != Light::Green,
                        _ => false,
                    }
                })
        })
}

/// Whether the car at `at` is off the road and off any paving.
pub(super) fn off_road(world: &WorldGround, at: DVec3) -> bool {
    let ground = world.ground.contact(at.x, at.z, at.y);
    ground.is_some_and(|c| c.surface != Surface::Asphalt) && !world.on_paving(at.x, at.z)
}

/// Whether the driver pushes a car that hardly moves for it, and if so
/// whether back. Not with a brake on or the clutch down, as for a burnout.
pub(super) fn pushes(player: &Player) -> Option<bool> {
    let (c, t) = (&player.controls, &player.now);
    let declutched = c.clutch > 0.5 && !player.assists.auto_clutch;
    let held = c.brake > 0.0 || c.handbrake || declutched;
    (c.throttle > 0.5 && !held && t.gear != 0 && t.speed < HARDLY).then_some(t.gear < 0)
}

impl Hold {
    /// Moves on by `dt` s, the key `down` or not, the car at `at`, `off` the
    /// road or on it, and the driver `trying` to drive it. Returns whether to
    /// move the car now.
    pub(super) fn tick(&mut self, dt: f64, down: bool, at: DVec3, off: bool, trying: bool) -> bool {
        let before = self.held;
        self.held = if down { before + dt } else { 0.0 };
        self.linger = match self.held {
            0.0 => self.linger - dt,
            held if held < HOLD => LINGER,
            _ => 0.0,
        };
        for ((tried, from), (_, far)) in self.tried.iter_mut().zip(NOWHERE) {
            if from.distance(at) > far {
                (*tried, *from) = (0.0, at);
            } else if trying {
                *tried += dt;
            }
        }
        self.off = if off { self.off + dt } else { 0.0 };
        before < HOLD && self.held >= HOLD
    }

    /// Moves on by `dt` s, the car at `at` and the driver pushing it forward,
    /// back or not. Returns whether it is stuck for good, while they push it
    /// forward: on the road with S down it would set off backward.
    pub(super) fn gives_up(&mut self, dt: f64, at: DVec3, back: Option<bool>) -> bool {
        if self.from.distance(at) > FAR {
            (self.pushed, self.from) = ([0.0; 2], at);
        }
        match back {
            Some(back) => self.pushed[usize::from(back)] += dt,
            None => self.pushed = self.pushed.map(|s| (s - dt / 2.0).max(0.0)),
        }
        let [on, off] = self.pushed;
        on + off >= FOR_GOOD && on.min(off) >= EACH_WAY && back == Some(false)
    }

    /// Moves on by `dt` s, the car at `at` driving itself against something
    /// or not. Returns whether it gets nowhere there.
    fn gets_nowhere(&mut self, dt: f64, at: DVec3, against: bool) -> bool {
        let (time, from) = &mut self.blocked;
        if !against || from.distance(at) > FAR {
            (*time, *from) = (0.0, at);
        }
        *time += dt;
        *time >= BLOCKED
    }

    pub(super) fn stuck(&self) -> bool {
        let nowhere = |((tried, _), (long, _)): (&(f64, DVec3), (f64, f64))| *tried >= long;
        self.tried.iter().zip(NOWHERE).any(nowhere) || OFF.contains(&self.off)
    }
}

/// The line's panel, its first words, and the mark that fills.
#[derive(Component)]
pub(super) struct Line;

#[derive(Component)]
pub(super) struct Stuck;

#[derive(Component)]
pub(super) struct Mark;

pub(super) fn spawn(mut commands: Commands) {
    const SIZE: f32 = 36.0;
    let px = Val::Px;
    let say = |text| words(text, SIZE, Color::WHITE);
    commands.spawn((
        Line,
        Node {
            position_type: PositionType::Absolute,
            // Where the coach's hints are.
            bottom: px(40.0),
            width: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            display: Display::None,
            ..default()
        },
        children![(
            Node {
                flex_direction: FlexDirection::Column,
                border_radius: BorderRadius::all(px(14.0)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(PANEL),
            children![
                (
                    Node {
                        padding: UiRect::axes(px(24.0), px(12.0)),
                        column_gap: px(10.0),
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    children![
                        (Stuck, say("Stuck?")),
                        say("Hold"),
                        cap("R", SIZE * 0.9),
                        say("to get back on the road"),
                    ]
                ),
                (
                    Mark,
                    Node {
                        height: px(5.0),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(1.0, 0.82, 0.3)),
                ),
            ]
        )],
    ));
}

/// Reads the key while the drive runs: with the menu or the map open, or
/// as the drive ends, it does nothing.
pub(super) fn press(
    (time, drive): (Res<Time<Real>>, Res<Time<Virtual>>),
    keys: Res<ButtonInput<KeyCode>>,
    (player, auto, world): (Res<Player>, Res<Autodrive>, Res<WorldGround>),
    (lanes, roads, clock): (Res<Lanes>, Res<Roads>, Res<WorldClock>),
    racing: Res<Racing>,
    (mut hold, mut floor): (ResMut<Hold>, ResMut<Floor>),
    mut rescue: ResMut<Rescue>,
    mut lines: Query<&mut Node, (With<Line>, Without<Stuck>, Without<Mark>)>,
    mut stuck: Query<&mut Node, (With<Stuck>, Without<Line>, Without<Mark>)>,
    mut marks: Query<&mut Node, (With<Mark>, Without<Line>, Without<Stuck>)>,
) {
    let free = !drive.is_paused() && !rescue.busy() && !racing.held(CarId(0));
    let pressed = player.controls.throttle > 0.5 && player.now.gear != 0;
    let trying = free && !auto.on && pressed && !hold.behind;
    let at = player.now.pos;
    let off = free && !auto.on && off_road(&world, at);
    let dt = time.delta_secs_f64();
    let held = hold.tick(dt, keys.pressed(KeyCode::KeyR), at, off, trying);
    // Pushing on behind another car is no trying to get out either.
    let back = pushes(&player).filter(|&back| free && !auto.on && (back || !hold.behind));
    // A stutter is no trying. In a chase a move is the end, so only by the key.
    let for_good = hold.gives_up(dt.min(0.1), at, back) && !racing.rules().chase;
    if (held || for_good) && free {
        rescue.back_on_road();
        (hold.tried, hold.off, hold.pushed) = default();
    }
    let here = Spot {
        pos: at,
        yaw: player.yaw(),
    };
    let against = free
        && auto.on
        && !hold.behind
        && spot::blocked(&world, &player.spec, here, BEFORE)
        && !at_a_light(&roads.0, &lanes.0, here, clock.0);
    if hold.gets_nowhere(dt.min(0.1), at, against) {
        rescue.past(&roads.0, &lanes.0, &auto.route(), here);
        hold.blocked.0 = 0.0;
    }
    let show = |on: bool| if on { Display::Flex } else { Display::None };
    let stuck_now = hold.stuck() && !hold.behind;
    let wants = free && (stuck_now || hold.linger > 0.0);
    let speaks = floor.ask(Voice::Stuck, wants);
    for mut line in &mut lines {
        line.display = show(speaks);
    }
    for mut words in &mut stuck {
        words.display = show(stuck_now);
    }
    for mut mark in &mut marks {
        mark.width = Val::Percent((hold.held / HOLD) as f32 * 100.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input;
    use crate::rescue::tests::{city, City, ALL};
    use pitstop_map::{
        graph::{Phase, Signal},
        tile::Building,
    };
    use pitstop_traffic::{PlayerObs, TrafficConfig, TrafficSim};
    use pitstop_vehicle::Controls;
    use std::time::Duration;

    const DT: f64 = 1.0 / 60.0;
    /// Where the car stands on the street at z = -180, facing east.
    const STANDS: DVec3 = DVec3::new(-120.0, 0.0, -178.35);

    /// The city with something solid across the street `ahead` m before the
    /// car that stands there and `behind` m after it.
    fn between(ahead: f64, behind: f64) -> City {
        let spec = Player::new(DVec3::ZERO, 0.0).real.spec;
        let (half, off) = (spec.half_extents.y, spec.box_offset);
        let block = |x: f64| Building {
            footprint: [(0.0, -3.0), (1.0, -3.0), (1.0, 3.0), (0.0, 3.0)]
                .map(|(a, b)| DVec2::new(x + a, STANDS.z + b))
                .to_vec(),
            base_y: 0.0,
            height: 3.0,
            kind: default(),
            name: None,
        };
        let (front, back) = (STANDS.x + half - off, STANDS.x - half - off);
        city(&ALL, vec![block(front + ahead), block(back - behind - 1.0)])
    }

    /// When the car is given up in 60 s of these `keys`, asked for each
    /// moment, if it is.
    fn given_up(city: &City, keys: impl Fn(f64) -> Controls) -> Option<f64> {
        let mut player = Player::new(STANDS, -std::f64::consts::FRAC_PI_2);
        (player.arrived, player.assists.auto_shift) = (true, true);
        let (mut hold, mut braking) = (Hold::default(), None);
        (0..3_600).map(|k| f64::from(k) * DT).find(|&t| {
            let ahead = player.now.vel.dot(player.now.rot * DVec3::NEG_Z);
            let c = input::automatic(keys(t), &mut braking, player.now.gear, ahead, DT);
            let c = input::hold(c, player.now.speed, false);
            city.step(&mut player, DT, c);
            hold.gives_up(DT, player.now.pos, pushes(&player))
        })
    }

    /// W and S by turns, `on` s each and `rest` s of nothing after each.
    fn by_turns(t: f64, on: f64, rest: f64) -> Controls {
        let at = t % (2.0 * (on + rest));
        Controls {
            throttle: f64::from(u8::from(at < on)),
            brake: f64::from(u8::from((on + rest..2.0 * on + rest).contains(&at))),
            ..default()
        }
    }

    #[test]
    fn a_driver_who_tries_both_ways_and_stays_there_is_put_back() {
        let city = between(0.1, 0.1);
        // Letting go for a moment at each change of gear.
        let gave_up = given_up(&city, |t| by_turns(t, 2.5, 0.4));
        assert!(
            gave_up.is_some_and(|t| (8.0..13.0).contains(&t)),
            "{gave_up:?}"
        );
        // Not one who only ever tries one way.
        let on = |_| Controls {
            throttle: 1.0,
            ..default()
        };
        assert_eq!(given_up(&city, on), None);
    }

    #[test]
    fn one_who_holds_a_brake_is_not() {
        let city = between(0.1, 0.1);
        let burnout = |t| Controls {
            handbrake: true,
            ..by_turns(t, 2.5, 0.4)
        };
        assert_eq!(given_up(&city, burnout), None);
        // Against the foot brake or with the clutch down, in either gear.
        let mut player = Player::new(STANDS, 0.0);
        player.assists.auto_clutch = false;
        for gear in [-1, 1] {
            player.now.gear = gear;
            player.controls = Controls {
                throttle: 1.0,
                ..default()
            };
            assert_eq!(pushes(&player), Some(gear < 0));
            player.controls.brake = 1.0;
            assert_eq!(pushes(&player), None);
            (player.controls.brake, player.controls.clutch) = (0.0, 1.0);
            assert_eq!(pushes(&player), None);
        }
    }

    #[test]
    fn nor_one_who_waits_behind_a_car() {
        // Up against it now and then, and once back from it, with room there.
        let city = between(0.1, 20.0);
        let waits = |t: f64| Controls {
            throttle: f64::from(u8::from(t % 5.0 < 3.0 && !(20.0..24.0).contains(&t))),
            brake: f64::from(u8::from((20.0..22.0).contains(&t))),
            ..default()
        };
        assert_eq!(given_up(&city, waits), None);
    }

    #[test]
    fn nor_one_who_parks_in_a_tight_space() {
        let city = between(0.4, 0.4);
        let parks = |t: f64| Controls {
            steer: if t % 2.0 < 1.0 { 1.0 } else { -1.0 },
            ..by_turns(t, 0.5, 0.5)
        };
        assert_eq!(given_up(&city, parks), None);
    }

    #[test]
    fn nor_one_who_rocks_the_car_out_or_creeps_away() {
        let mut player = Player::new(STANDS, 0.0);
        player.controls.throttle = 1.0;
        let mut gave_up = |along: &dyn Fn(f64) -> f64| {
            let mut hold = Hold::default();
            (0..3_600).map(|k| f64::from(k) * DT).any(|t| {
                let speed = (along(t + DT) - along(t)) / DT;
                (player.now.speed, player.now.gear) = (speed.abs(), speed.signum() as i8);
                hold.gives_up(DT, DVec3::X * along(t), pushes(&player))
            })
        };
        // A second and a half to and fro, a little further each time, and out
        // of the hole after 20 s.
        let rocks = |t: f64| (0.2 + t * 0.03) * (t * std::f64::consts::TAU / 1.5).sin();
        assert!(!gave_up(&rocks));
        assert!(!gave_up(&|t| 0.2 * t), "a meter in five seconds");
        // Shaking on the spot is not getting anywhere.
        assert!(gave_up(&|t| 0.01 * (t * std::f64::consts::TAU / 4.0).sin()));
    }

    /// What a case of the test below has: the drive stopped, the car driving
    /// itself, its yaw, and another car before it.
    #[derive(Clone, Copy, Default)]
    struct Case {
        paused: bool,
        itself: bool,
        yaw: f64,
        behind: bool,
    }

    /// When the car, held between two walls east and west of it with a foot
    /// on the throttle, is put somewhere else in 20 s, if it is.
    fn moved(case: Case) -> Option<f64> {
        let City { graph, world, .. } = between(0.1, 0.1);
        let mut app = App::new();
        app.insert_resource(Rescue::new(&graph))
            .insert_resource(Player::new(STANDS, case.yaw))
            .insert_resource(Autodrive::new(case.itself))
            .insert_resource(world)
            .insert_resource(Lanes(LaneIndex::new(&graph)))
            .insert_resource(Roads(graph))
            .init_resource::<WorldClock>()
            .init_resource::<Time<Real>>()
            .init_resource::<Time<Virtual>>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Hold>()
            .init_resource::<Floor>()
            .init_resource::<Racing>()
            .add_systems(Update, press);
        app.world_mut().resource_mut::<Hold>().behind = case.behind;
        if case.paused {
            app.world_mut().resource_mut::<Time<Virtual>>().pause();
        }
        (0..1_200).map(|k| f64::from(k) * DT).find(|t| {
            let mut player = app.world_mut().resource_mut::<Player>();
            player.controls.throttle = 1.0;
            player.now.gear = if t % 5.0 < 2.5 || case.itself { 1 } else { -1 };
            let mut time = app.world_mut().resource_mut::<Time<Real>>();
            time.advance_by(Duration::from_secs_f64(DT));
            app.update();
            app.world().resource::<Rescue>().busy()
        })
    }

    #[test]
    fn a_car_is_moved_only_while_the_drive_runs_and_not_behind_another() {
        let east = -std::f64::consts::FRAC_PI_2;
        let person = Case::default();
        let itself = Case {
            itself: true,
            yaw: east,
            ..person
        };
        let after = |case| moved(case).unwrap_or(f64::INFINITY);
        // After 8 s, when the foot is on the throttle forward again.
        assert!((9.9..10.1).contains(&after(person)));
        assert!((4.9..5.1).contains(&after(itself)));
        // As the menu, the map and the search stop the drive, and with a car
        // before it.
        for case in [person, itself] {
            let (paused, behind) = (
                Case {
                    paused: true,
                    ..case
                },
                Case {
                    behind: true,
                    ..case
                },
            );
            assert_eq!((moved(paused), moved(behind)), (None, None));
        }
        // The walls beside it are in nobody's way.
        assert_eq!(moved(Case { yaw: 0.0, ..itself }), None);
    }

    #[test]
    fn a_car_waits_at_a_light_that_is_not_green() {
        let City { graph, .. } = between(0.1, 0.1);
        let mut graph = (*graph).clone();
        let all: Vec<u32> = (0..graph.connections.len() as u32).collect();
        // Green for all from 10 s to 20 s of every 20.
        let phase = |connections| Phase {
            green: 10.0,
            yellow: 0.0,
            all_red: 0.0,
            connections,
        };
        graph.signals = vec![Signal {
            node: 0,
            phases: [phase(Vec::new()), phase(all)].into_iter().collect(),
            offset: 0.0,
        }];
        graph
            .nodes
            .iter_mut()
            .for_each(|n| n.control = Control::Signal(0));
        let lanes = LaneIndex::new(&graph);
        // The street ends at x = -68.
        let at = |x: f64, t: f64| {
            let pos = STANDS.with_x(x);
            let yaw = -std::f64::consts::FRAC_PI_2;
            at_a_light(&graph, &lanes, Spot { pos, yaw }, t)
        };
        assert!(at(-74.0, 5.0) && !at(-74.0, 15.0) && !at(-120.0, 5.0));
    }

    #[test]
    fn only_a_car_that_stands_right_before_it_holds_a_driver_up() {
        let graph = between(0.1, 0.1).graph;
        let mut sim = TrafficSim::new(graph, TrafficConfig::default());
        let aside = PlayerObs {
            pos: DVec3::new(60.0, 0.0, 60.0),
            ..default()
        };
        while sim.vehicles().is_empty() {
            sim.step(DT, 0.0, 14.0, &aside);
        }
        let mut other = sim.vehicles()[0].clone();
        let player = Player::new(STANDS, 0.0);
        let nose = player.spec.half_extents.y - player.spec.box_offset;
        // `ahead` m from bumper to bumper, `aside` m to the right, at `speed`.
        let mut held = |ahead: f64, aside: f64, speed: f64| {
            let middle = nose + ahead + f64::from(other.length) / 2.0;
            other.pos = STANDS + DVec3::new(aside, 0.0, -middle);
            (other.yaw, other.speed) = (0.0, speed);
            behind(&player, std::slice::from_ref(&other))
        };
        assert!(held(0.0, 0.0, 0.0) && held(2.0, 0.5, 0.0));
        assert!(!held(2.0, 0.0, 3.0) && !held(5.0, 0.0, 0.0) && !held(2.0, 3.5, 0.0));
        assert!(!held(-12.0, 0.0, 0.0), "behind it");
    }

    #[test]
    fn only_a_held_key_moves_the_car_and_only_once() {
        let mut hold = Hold::default();
        let mut run = |seconds: f64, down: bool| {
            let steps = (seconds / DT) as usize;
            let ticks = (0..steps).filter(|_| hold.tick(DT, down, DVec3::ZERO, false, false));
            ticks.count()
        };
        assert_eq!((run(0.3, true), run(0.1, false), run(0.3, true)), (0, 0, 0));
        run(0.1, false);
        assert_eq!((run(2.0, true), run(0.1, false), run(0.7, true)), (1, 0, 1));
        assert!(hold.linger <= 0.0, "the line goes as the car does");
    }

    #[test]
    fn a_driver_who_gets_nowhere_is_told_until_the_car_moves() {
        let mut hold = Hold::default();
        let mut run = |seconds: f64, speed: f64, trying: bool| {
            let mut at = hold.tried[0].1;
            for _ in 0..(seconds / DT) as usize {
                at.x += speed * DT;
                hold.tick(DT, false, at, false, trying);
            }
            hold.stuck()
        };
        assert!(!run(10.0, 0.0, false), "standing still by choice");
        assert!(!run(10.0, 2.0, true), "driving");
        assert!(!run(2.5, 0.0, true) && run(1.0, 0.05, true));
        assert!(run(2.0, 0.0, false), "and lets go to read it");
        assert!(!run(1.0, 2.0, true));
    }

    #[test]
    fn a_driver_who_rocks_to_and_fro_or_is_off_the_road_is_told() {
        let mut hold = Hold::default();
        // Three meters forward, then back, a second and a half each way.
        let mut told = (0..600_i32).filter(|k| {
            let half = 90;
            let along = f64::from((k % (2 * half) - half).abs()) / f64::from(half);
            hold.tick(DT, false, DVec3::X * 3.0 * along, false, true);
            hold.stuck()
        });
        let first = told.next().map(f64::from).unwrap() * DT;
        assert!((4.9..5.1).contains(&first), "told after {first} s");
        // Over the grass at a run: told for a while, and again next time.
        let mut hold = Hold::default();
        let mut run = |seconds: f64, off: bool| {
            let ticks = (0..(seconds / DT) as i32).filter(|k| {
                hold.tick(DT, false, DVec3::X * 0.2 * f64::from(*k), off, true);
                hold.stuck()
            });
            ticks.count() as f64 * DT
        };
        let long = OFF.end - OFF.start;
        for _ in 0..2 {
            assert_eq!(run(OFF.start - 0.1, true), 0.0);
            let told = run(60.0, true);
            assert!((told - long).abs() < 0.1, "told for {told} s");
            assert_eq!(run(1.0, false), 0.0);
        }
    }
}
