//! The key that puts the car back on the road, held so that a tap does
//! nothing by accident, and the line that says so: with a mark filling
//! while the key is down, and by itself to a driver who gets nowhere or is
//! off the road. One who goes on trying both ways and stays where they are
//! is put back without the key.

use super::Rescue;
use crate::autodrive::Autodrive;
use crate::car::Player;
use crate::coach::{cap, words, Floor, Voice};
use crate::ground::WorldGround;
use crate::hud::PANEL;
use bevy::{math::DVec3, prelude::*};
use pitstop_core::ground::{Ground, Surface};
use std::ops::Range;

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
    /// back or not. Returns whether it is stuck for good.
    pub(super) fn gives_up(&mut self, dt: f64, at: DVec3, back: Option<bool>) -> bool {
        if self.from.distance(at) > FAR {
            (self.pushed, self.from) = ([0.0; 2], at);
        }
        match back {
            Some(back) => self.pushed[usize::from(back)] += dt,
            None => self.pushed = self.pushed.map(|s| (s - dt / 2.0).max(0.0)),
        }
        let [on, back] = self.pushed;
        on + back >= FOR_GOOD && on.min(back) >= EACH_WAY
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
    (mut hold, mut floor): (ResMut<Hold>, ResMut<Floor>),
    mut rescue: ResMut<Rescue>,
    mut lines: Query<&mut Node, (With<Line>, Without<Stuck>, Without<Mark>)>,
    mut stuck: Query<&mut Node, (With<Stuck>, Without<Line>, Without<Mark>)>,
    mut marks: Query<&mut Node, (With<Mark>, Without<Line>, Without<Stuck>)>,
) {
    let free = !drive.is_paused() && !rescue.busy();
    let trying = free && !auto.on && player.controls.throttle > 0.5 && player.now.gear != 0;
    let at = player.now.pos;
    let off = free && !auto.on && off_road(&world, at);
    let dt = time.delta_secs_f64();
    let held = hold.tick(dt, keys.pressed(KeyCode::KeyR), at, off, trying);
    let back = pushes(&player).filter(|_| free && !auto.on);
    // A stutter is no trying.
    let for_good = hold.gives_up(dt.min(0.1), at, back);
    if (held || for_good) && free {
        rescue.back_on_road();
        (hold.tried, hold.off, hold.pushed) = default();
    }
    let show = |on: bool| if on { Display::Flex } else { Display::None };
    let wants = free && (hold.stuck() || hold.linger > 0.0);
    let speaks = floor.ask(Voice::Stuck, wants);
    for mut line in &mut lines {
        line.display = show(speaks);
    }
    for mut words in &mut stuck {
        words.display = show(hold.stuck());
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
    use bevy::math::DVec2;
    use pitstop_map::tile::Building;
    use pitstop_vehicle::Controls;
    use std::time::Duration;

    const DT: f64 = 1.0 / 60.0;
    /// Where the car stands on the street at z = -180, facing east.
    const STANDS: DVec3 = DVec3::new(-120.0, 0.0, -178.35);

    /// The city with something solid across the street `ahead` m before the
    /// car that stands there and `behind` m after it.
    fn between(ahead: f64, behind: f64) -> City {
        let spec = Player::new(DVec3::ZERO, 0.0).spec;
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

    #[test]
    fn a_car_is_put_back_only_while_the_drive_runs_and_a_person_drives() {
        // As the menu, the map and the search stop it.
        for (paused, itself) in [(false, false), (true, false), (false, true)] {
            let City { graph, world, .. } = between(0.1, 0.1);
            let mut app = App::new();
            app.insert_resource(Rescue::new(&graph))
                .insert_resource(Player::new(STANDS, 0.0))
                .insert_resource(Autodrive::new(itself))
                .insert_resource(world)
                .init_resource::<Time<Real>>()
                .init_resource::<Time<Virtual>>()
                .init_resource::<ButtonInput<KeyCode>>()
                .init_resource::<Hold>()
                .init_resource::<Floor>()
                .add_systems(Update, press);
            if paused {
                app.world_mut().resource_mut::<Time<Virtual>>().pause();
            }
            for k in 0..1_200 {
                let mut player = app.world_mut().resource_mut::<Player>();
                player.controls.throttle = 1.0;
                player.now.gear = if k % 300 < 150 { 1 } else { -1 };
                let mut time = app.world_mut().resource_mut::<Time<Real>>();
                time.advance_by(Duration::from_secs_f64(DT));
                app.update();
            }
            let put_back = app.world().resource::<Rescue>().busy();
            assert_eq!(put_back, !paused && !itself, "{paused} {itself}");
        }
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
