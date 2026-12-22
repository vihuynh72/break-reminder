//! The key that puts the car back on the road, held so that a tap does
//! nothing by accident, and the line that says so: with a mark filling
//! while the key is down, and by itself to a driver who gets nowhere.

use super::Rescue;
use crate::autodrive::Autodrive;
use crate::car::Player;
use crate::coach::{Floor, Voice};
use crate::hud::BOLD;
use bevy::{math::DVec3, prelude::*};

/// Held this long the key moves the car, s; and the line stays this long
/// after a tap.
const HOLD: f64 = 0.5;
const LINGER: f64 = 1.5;
/// On the throttle this long, s, without getting this far, m, the driver
/// is told of the key.
const TRYING: f64 = 3.0;
const NOWHERE: f64 = 1.0;

#[derive(Resource, Default)]
pub(super) struct Hold {
    /// How long the key has been down, which moves the car once however long
    /// it stays there, and how long the line still shows.
    held: f64,
    linger: f64,
    /// How long the driver has tried to get away from a place.
    tried: f64,
    from: DVec3,
}

impl Hold {
    /// Moves on by `dt` s, the key `down` or not, the car at `at` and the
    /// driver `trying` to drive it. Returns whether to move the car now.
    fn tick(&mut self, dt: f64, down: bool, at: DVec3, trying: bool) -> bool {
        let before = self.held;
        self.held = if down { before + dt } else { 0.0 };
        self.linger = match self.held {
            0.0 => self.linger - dt,
            held if held < HOLD => LINGER,
            _ => 0.0,
        };
        if self.from.distance(at) > NOWHERE {
            (self.tried, self.from) = (0.0, at);
        } else if trying {
            self.tried += dt;
        }
        before < HOLD && self.held >= HOLD
    }

    fn stuck(&self) -> bool {
        self.tried >= TRYING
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
    let px = Val::Px;
    let words = |text: &str, color: Color| {
        (
            Text::new(text),
            TextFont {
                font: BOLD.into(),
                font_size: 24.0.into(),
                ..default()
            },
            TextColor(color),
            TextLayout::no_wrap(),
        )
    };
    let pale = Color::srgb(0.86, 0.88, 0.9);
    let amber = Color::srgb(1.0, 0.82, 0.3);
    commands.spawn((
        Line,
        Node {
            position_type: PositionType::Absolute,
            top: Val::Percent(24.0),
            width: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            display: Display::None,
            ..default()
        },
        children![(
            Node {
                flex_direction: FlexDirection::Column,
                border_radius: BorderRadius::all(px(10.0)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::srgba(0.03, 0.035, 0.045, 0.88)),
            children![
                (
                    Node {
                        padding: UiRect::axes(px(22.0), px(12.0)),
                        column_gap: px(8.0),
                        ..default()
                    },
                    children![
                        (Stuck, words("Stuck?", Color::WHITE)),
                        words("Hold", pale),
                        words("R", amber),
                        words("to get back on the road", pale),
                    ]
                ),
                (
                    Mark,
                    Node {
                        height: px(5.0),
                        ..default()
                    },
                    BackgroundColor(amber),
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
    (player, auto): (Res<Player>, Res<Autodrive>),
    (mut hold, mut floor): (ResMut<Hold>, ResMut<Floor>),
    mut rescue: ResMut<Rescue>,
    mut lines: Query<&mut Node, (With<Line>, Without<Stuck>, Without<Mark>)>,
    mut stuck: Query<&mut Node, (With<Stuck>, Without<Line>, Without<Mark>)>,
    mut marks: Query<&mut Node, (With<Mark>, Without<Line>, Without<Stuck>)>,
) {
    let free = !drive.is_paused() && !rescue.busy();
    let trying = free && !auto.on && player.controls.throttle > 0.5 && player.now.gear != 0;
    let at = player.now.pos;
    let held = hold.tick(
        time.delta_secs_f64(),
        keys.pressed(KeyCode::KeyR),
        at,
        trying,
    );
    if held && free {
        rescue.back_on_road();
        hold.tried = 0.0;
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
            let ticks = (0..steps).filter(|_| hold.tick(DT, down, DVec3::ZERO, false));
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
            let mut at = hold.from;
            for _ in 0..(seconds / DT) as usize {
                at.x += speed * DT;
                hold.tick(DT, false, at, trying);
            }
            hold.stuck()
        };
        assert!(!run(10.0, 0.0, false), "standing still by choice");
        assert!(!run(10.0, 2.0, true), "driving");
        assert!(!run(2.5, 0.0, true) && run(1.0, 0.05, true));
        assert!(run(2.0, 0.0, false), "and lets go to read it");
        assert!(!run(1.0, 2.0, true));
    }
}
