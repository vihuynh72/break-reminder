//! The pause menu and the key card. Esc opens the menu at any moment: the
//! drive pauses while the break clock runs on, the pointer is let go and the
//! sound hushes. The up and down keys or the pointer pick an entry, Return
//! or a click takes it, and Esc resumes. It lists every key. The drive also
//! stands still while the player is in another app and as it fades out. The
//! key card shows the main keys at the start of a drive and fades once the
//! car is under way.

use crate::car::Player;
use crate::hud::BOLD;
use crate::input::{CARD, KEYS};
use crate::ipc::{Received, READY};
use crate::session::{self, Phase, Session};
use bevy::{
    input::{keyboard::KeyboardInput, ButtonState, InputSystems},
    picking::events::{PointerClick, PointerOver},
    prelude::*,
    window::WindowFocused,
};
use pitstop_core::ipc::ToGame;
use std::sync::atomic::Ordering::Relaxed;

/// The key card fades once the car has gone this far, m, over this long, s.
const UNDER_WAY: f64 = 30.0;
const CARD_FADE: f32 = 0.6;
const AMBER: Color = Color::srgb(1.0, 0.82, 0.3);
const PALE: Color = Color::srgb(0.78, 0.8, 0.83);
const PANEL: Color = Color::srgb(0.055, 0.06, 0.07);

/// What the menu offers, top to bottom.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Entry {
    Resume,
    Park,
}

const ENTRIES: [Entry; 2] = [Entry::Resume, Entry::Park];

impl Entry {
    fn label(self, phase: Phase) -> &'static str {
        match (self, phase) {
            (Entry::Resume, _) => "Resume",
            (Entry::Park, Phase::Free) => "Park and quit",
            (Entry::Park, _) => "Park and end the break",
        }
    }
}

#[derive(Resource, Default)]
pub struct Menu {
    pub open: bool,
    /// The entry the keys or the pointer are on.
    pick: usize,
    /// The window had focus and lost it to another app. A window kept out
    /// of sight, as in picture runs and while the game waits for a break,
    /// never had it.
    away: bool,
    had_focus: bool,
}

impl Menu {
    /// Whether the player has stepped out of the drive: the menu is open or
    /// another app is in front.
    pub fn paused(&self) -> bool {
        self.open || self.away
    }

    fn take(&mut self, entry: Entry, session: &mut Session) {
        self.open = false;
        if entry == Entry::Park {
            session.park();
        }
    }
}

/// The odometer when the drive was shown, and how much the key card shows.
#[derive(Resource, Default)]
struct Card {
    from: Option<f64>,
    alpha: f32,
}

pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Menu>()
            .init_resource::<Card>()
            .add_systems(Startup, spawn)
            .add_systems(PreUpdate, choose.before(InputSystems))
            // In `Update`, after the search box has had its Escape.
            .add_systems(Update, (open, show, card).chain())
            // After the session's step, which may have begun the fade.
            .add_systems(PostUpdate, pause);
    }
}

/// While the menu is open it takes every key before anything else reads
/// them: its own keys move through it, Command-Q still ends the drive, and
/// no other key drives, types into the search box or is left held after.
fn choose(
    mut typed: ResMut<Messages<KeyboardInput>>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut menu: ResMut<Menu>,
    mut session: ResMut<Session>,
) {
    if !menu.open {
        return;
    }
    let mut passed = Vec::new();
    for key in typed.drain() {
        let down = key.state == ButtonState::Pressed;
        match key.key_code {
            _ if !menu.open => passed.push(key),
            KeyCode::SuperLeft | KeyCode::SuperRight | KeyCode::KeyQ => passed.push(key),
            KeyCode::ArrowUp | KeyCode::KeyW if down => menu.pick = menu.pick.saturating_sub(1),
            KeyCode::ArrowDown | KeyCode::KeyS if down => {
                menu.pick = (menu.pick + 1).min(ENTRIES.len() - 1);
            }
            KeyCode::Escape if down && !key.repeat => menu.open = false,
            KeyCode::Enter | KeyCode::NumpadEnter | KeyCode::Space if down && !key.repeat => {
                let entry = ENTRIES[menu.pick];
                menu.take(entry, &mut session);
            }
            _ => {}
        }
    }
    // Command stays held, for Command-Q.
    let command = [KeyCode::SuperLeft, KeyCode::SuperRight];
    let held: Vec<KeyCode> = keys.get_pressed().copied().collect();
    for key in held.into_iter().filter(|k| !command.contains(k)) {
        keys.reset(key);
    }
    typed.write_batch(passed);
}

fn open(keys: Res<ButtonInput<KeyCode>>, session: Res<Session>, mut menu: ResMut<Menu>) {
    let live = !matches!(session.phase, Phase::Fading { .. } | Phase::Over(_));
    if !live {
        menu.open = false;
    } else if !menu.open && keys.just_pressed(KeyCode::Escape) {
        menu.open = true;
        menu.pick = 0;
    }
}

/// Stops the drive's clock, which the car, traffic and the world's time run
/// on, while the player is out of it or it fades out.
fn pause(
    mut focus: MessageReader<WindowFocused>,
    session: Res<Session>,
    mut menu: ResMut<Menu>,
    mut time: ResMut<Time<Virtual>>,
) {
    if let Some(f) = focus.read().last() {
        menu.had_focus |= f.focused;
        menu.away = menu.had_focus && !f.focused;
    }
    let ending = matches!(session.phase, Phase::Fading { .. } | Phase::Over(_));
    let pause = menu.paused() || ending;
    if pause != time.is_paused() {
        info!("drive {}", if pause { "paused" } else { "resumed" });
        if pause {
            time.pause();
        } else {
            time.unpause();
        }
    }
}

/// The menu's root, shown while it is open.
#[derive(Component)]
struct Root;

/// The line under the title: the break's state.
#[derive(Component)]
struct Status;

/// An entry's row, and its label.
#[derive(Component)]
struct Row(usize);

#[derive(Component)]
struct Label(usize);

#[derive(Component)]
struct CardPanel;

fn words(text: &str, size: f32, bold: bool, color: Color) -> impl Bundle {
    (
        Text::new(text),
        TextFont {
            font: if bold { BOLD } else { default() }.into(),
            font_size: size.into(),
            ..default()
        },
        TextColor(color),
    )
}

/// The keys in `list` as rows: the key in amber, what it does beside it.
fn key_rows(parent: &mut ChildSpawnerCommands, list: &[(&str, &str)], size: f32) {
    parent
        .spawn(Node {
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(size * 0.35),
            ..default()
        })
        .with_children(|rows| {
            for (key, does) in list {
                rows.spawn(Node {
                    column_gap: Val::Px(size * 0.8),
                    ..default()
                })
                .with_children(|row| {
                    row.spawn((
                        Node {
                            min_width: Val::Px(size * 4.2),
                            justify_content: JustifyContent::FlexEnd,
                            ..default()
                        },
                        children![words(key, size, true, AMBER)],
                    ));
                    row.spawn(words(does, size, false, PALE));
                });
            }
        });
}

fn spawn(mut commands: Commands) {
    let px = Val::Px;
    commands
        .spawn((
            Root,
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::BLACK.with_alpha(0.55)),
            GlobalZIndex(20),
            Visibility::Hidden,
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    width: px(720.0),
                    padding: UiRect::all(px(36.0)),
                    row_gap: px(14.0),
                    border_radius: BorderRadius::all(px(14.0)),
                    ..default()
                },
                BackgroundColor(PANEL),
            ))
            .with_children(|panel| {
                panel.spawn(words("Paused", 40.0, true, Color::WHITE));
                panel.spawn((Status, words("", 20.0, false, PALE)));
                panel
                    .spawn(Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: px(6.0),
                        margin: UiRect::vertical(px(8.0)),
                        ..default()
                    })
                    .with_children(|list| {
                        for k in 0..ENTRIES.len() {
                            list.spawn((
                                Row(k),
                                Node {
                                    height: px(54.0),
                                    padding: UiRect::left(px(18.0)),
                                    align_items: AlignItems::Center,
                                    border: UiRect::left(px(4.0)),
                                    border_radius: BorderRadius::all(px(8.0)),
                                    ..default()
                                },
                                children![(Label(k), words("", 28.0, true, Color::WHITE))],
                            ))
                            .observe(move |_: On<PointerOver>, mut menu: ResMut<Menu>| {
                                menu.pick = k;
                            })
                            .observe(
                                move |_: On<PointerClick>,
                                      mut menu: ResMut<Menu>,
                                      mut session: ResMut<Session>| {
                                    if menu.open {
                                        menu.take(ENTRIES[k], &mut session);
                                    }
                                },
                            );
                        }
                    });
                panel.spawn(words(
                    "Up and down to choose   ·   Return or a click to take it   ·   Esc to resume",
                    16.0,
                    false,
                    PALE,
                ));
                panel.spawn((
                    Node {
                        height: px(1.0),
                        margin: UiRect::vertical(px(8.0)),
                        ..default()
                    },
                    BackgroundColor(Color::WHITE.with_alpha(0.15)),
                ));
                panel
                    .spawn(Node {
                        column_gap: px(28.0),
                        ..default()
                    })
                    .with_children(|columns| {
                        let half = KEYS.len().div_ceil(2);
                        key_rows(columns, &KEYS[..half], 17.0);
                        key_rows(columns, &KEYS[half..], 17.0);
                    });
            });
        });
    commands
        .spawn((
            CardPanel,
            Node {
                position_type: PositionType::Absolute,
                left: px(28.0),
                top: px(24.0),
                padding: UiRect::axes(px(18.0), px(14.0)),
                border_radius: BorderRadius::all(px(10.0)),
                ..default()
            },
            BackgroundColor(Color::NONE),
            Visibility::Hidden,
        ))
        .with_children(|card| key_rows(card, &KEYS[..CARD], 19.0));
}

fn show(
    menu: Res<Menu>,
    session: Res<Session>,
    time: Res<Time<Real>>,
    mut root: Single<&mut Visibility, With<Root>>,
    mut status: Single<&mut Text, (With<Status>, Without<Label>)>,
    mut rows: Query<(&Row, &mut BackgroundColor, &mut BorderColor)>,
    mut labels: Query<(&Label, &mut Text, &mut TextColor)>,
) {
    root.set_if_neq(if menu.open {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    });
    if !menu.open {
        return;
    }
    let line = match session.phase {
        Phase::Driving { ends } => {
            let left = (ends - session::now(&time)).max(0.0).ceil() as u64;
            format!(
                "{}:{:02} of the break left. The break clock keeps running.",
                left / 60,
                left % 60
            )
        }
        Phase::Parking { .. } => "The break is over. Park whenever you like.".into(),
        _ => "Free drive".into(),
    };
    if status.0 != line {
        status.0 = line;
    }
    for (row, mut fill, mut edge) in &mut rows {
        let on = row.0 == menu.pick;
        fill.0 = if on {
            Color::WHITE.with_alpha(0.08)
        } else {
            Color::NONE
        };
        *edge = BorderColor::all(if on { AMBER } else { Color::NONE });
    }
    for (label, mut text, mut color) in &mut labels {
        let words = ENTRIES[label.0].label(session.phase);
        if text.0 != words {
            text.0 = words.into();
        }
        color.0 = if label.0 == menu.pick {
            Color::WHITE
        } else {
            PALE
        };
    }
}

/// Shows the key card from the start of a drive until the car is under way,
/// out of the menu's way and while the break lasts.
#[allow(clippy::type_complexity)]
fn card(
    mut received: MessageReader<Received>,
    (player, menu, session): (Res<Player>, Res<Menu>, Res<Session>),
    time: Res<Time<Real>>,
    mut card: ResMut<Card>,
    mut panel: Single<(&mut BackgroundColor, &mut Visibility), With<CardPanel>>,
    mut texts: Query<&mut TextColor, Without<Label>>,
    children: Query<&Children>,
    card_entity: Single<Entity, With<CardPanel>>,
) {
    for Received(message) in received.read() {
        if let ToGame::Show { .. } = message {
            card.from = Some(player.odometer);
        }
    }
    let wanted = READY.load(Relaxed)
        && card
            .from
            .is_some_and(|from| player.odometer - from < UNDER_WAY)
        && !menu.open
        && matches!(session.phase, Phase::Free | Phase::Driving { .. });
    let step = time.delta_secs() / CARD_FADE;
    let alpha = if wanted {
        (card.alpha + step).min(1.0)
    } else {
        (card.alpha - step).max(0.0)
    };
    if alpha == card.alpha {
        return;
    }
    card.alpha = alpha;
    let (fill, visibility) = &mut *panel;
    fill.0 = Color::srgba(0.02, 0.02, 0.03, 0.6 * alpha);
    **visibility = if alpha > 0.0 {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    for entity in children.iter_descendants(*card_entity) {
        if let Ok(mut color) = texts.get_mut(entity) {
            color.0.set_alpha(alpha);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pitstop_core::ipc::Mode;

    use bevy::input::keyboard::{keyboard_input_system, Key, KeyboardFocusLost};

    /// The menu with the engine's own keyboard step and a reader after it,
    /// as the search box reads keys.
    fn app() -> App {
        let mut app = App::new();
        app.init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<Key>>()
            .add_message::<KeyboardInput>()
            .add_message::<KeyboardFocusLost>()
            .init_resource::<Session>()
            .init_resource::<Menu>()
            .init_resource::<Time<Virtual>>()
            .init_resource::<Seen>()
            .add_message::<WindowFocused>()
            .add_systems(
                PreUpdate,
                (
                    keyboard_input_system.in_set(InputSystems),
                    choose.before(InputSystems),
                    (session::command_keys, see).after(InputSystems),
                ),
            )
            .add_systems(Update, open)
            .add_systems(PostUpdate, pause);
        app
    }

    /// The keys a reader after the menu saw pressed.
    #[derive(Resource, Default)]
    struct Seen(Vec<KeyCode>);

    fn see(mut typed: MessageReader<KeyboardInput>, mut seen: ResMut<Seen>) {
        let down = typed.read().filter(|k| k.state == ButtonState::Pressed);
        seen.0.extend(down.map(|k| k.key_code));
    }

    fn key(app: &mut App, key_code: KeyCode, state: ButtonState) {
        app.world_mut().write_message(KeyboardInput {
            key_code,
            logical_key: Key::Unidentified(bevy::input::keyboard::NativeKey::Unidentified),
            state,
            text: None,
            repeat: false,
            window: Entity::PLACEHOLDER,
        });
        app.update();
    }

    fn tap(app: &mut App, code: KeyCode) {
        key(app, code, ButtonState::Pressed);
        key(app, code, ButtonState::Released);
    }

    fn paused(app: &App) -> bool {
        app.world().resource::<Time<Virtual>>().is_paused()
    }

    #[test]
    fn esc_pauses_and_the_menu_parks_or_resumes() {
        let mut app = app();
        app.world_mut()
            .resource_mut::<Session>()
            .show(Mode::Break, 300, 300, 0.0);
        // A key held as the menu opens is let go.
        key(&mut app, KeyCode::KeyW, ButtonState::Pressed);
        tap(&mut app, KeyCode::Escape);
        assert!(app.world().resource::<Menu>().open && paused(&app));
        let pressed = |app: &App, k| app.world().resource::<ButtonInput<KeyCode>>().pressed(k);
        assert!(!pressed(&app, KeyCode::KeyW));
        // While it is open no other key reaches the car or the search box.
        app.world_mut().resource_mut::<Seen>().0.clear();
        key(&mut app, KeyCode::KeyD, ButtonState::Pressed);
        tap(&mut app, KeyCode::Slash);
        assert!(!pressed(&app, KeyCode::KeyD));
        assert!(app.world().resource::<Seen>().0.is_empty());
        // Esc again resumes.
        tap(&mut app, KeyCode::Escape);
        assert!(!app.world().resource::<Menu>().open && !paused(&app));
        // Down to Park, and Return takes it.
        tap(&mut app, KeyCode::Escape);
        tap(&mut app, KeyCode::ArrowDown);
        tap(&mut app, KeyCode::Enter);
        assert!(!app.world().resource::<Menu>().open);
        let mut session = app.world_mut().resource_mut::<Session>();
        let here = session::Spot {
            pos: bevy::math::DVec3::ZERO,
            yaw: 0.0,
        };
        session.tick(1.0, false, || unreachable!(), || here);
        assert!(matches!(
            session.phase,
            Phase::Fading {
                reason: pitstop_core::ipc::ParkReason::Player,
                ..
            }
        ));
    }

    #[test]
    fn command_q_still_ends_the_drive_from_the_menu() {
        let mut app = app();
        app.world_mut()
            .resource_mut::<Session>()
            .show(Mode::Break, 300, 300, 0.0);
        tap(&mut app, KeyCode::Escape);
        key(&mut app, KeyCode::SuperLeft, ButtonState::Pressed);
        tap(&mut app, KeyCode::KeyQ);
        assert_eq!(
            app.world().resource::<Session>().phase,
            Phase::Over(pitstop_core::ipc::ParkReason::Quit)
        );
    }

    #[test]
    fn another_app_in_front_pauses_the_drive() {
        let mut app = app();
        let window = app.world_mut().spawn_empty().id();
        // A window out of sight starts without focus, and that is no pause.
        for (focused, want) in [(false, false), (true, false), (false, true), (true, false)] {
            app.world_mut()
                .write_message(WindowFocused { window, focused });
            app.update();
            assert_eq!(paused(&app), want);
        }
    }
}
