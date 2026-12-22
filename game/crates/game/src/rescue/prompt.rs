//! The key that puts the car back on the road, held so that a tap does
//! nothing by accident, and the line that says so: with a mark filling
//! while the key is down, and by itself to a driver who gets nowhere or is
//! off the road.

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
}

impl Hold {
    /// Moves on by `dt` s, the key `down` or not, the car at `at`, `off` the
    /// road or on it, and the driver `trying` to drive it. Returns whether to
    /// move the car now.
    fn tick(&mut self, dt: f64, down: bool, at: DVec3, off: bool, trying: bool) -> bool {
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

    fn stuck(&self) -> bool {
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
    let ground = world.ground.contact(at.x, at.z, at.y);
    let off = free
        && !auto.on
        && ground.is_some_and(|c| c.surface != Surface::Asphalt)
        && !world.on_paving(at.x, at.z);
    let held = hold.tick(
        time.delta_secs_f64(),
        keys.pressed(KeyCode::KeyR),
        at,
        off,
        trying,
    );
    if held && free {
        rescue.back_on_road();
        (hold.tried, hold.off) = default();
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

    const DT: f64 = 1.0 / 60.0;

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
