//! The pause menu. Esc opens the menu at any moment: the
//! drive pauses while the break clock runs on, the pointer is let go and the
//! sound hushes. The up and down keys or the pointer pick an entry, Return
//! or a click takes it, and Esc resumes. The left and right keys change the
//! car and its paint while it stands still, and where to start afresh. It
//! puts the car back on the road, too, and lists every key. The drive also
//! stands still while the player is in another app and as it fades out.

use crate::car::Player;
use crate::coach::start::{self, PLACES};
use crate::gps::{FullMap, Offer, SearchBox};
use crate::hud::BOLD;
use crate::input::KEYS;
use crate::ipc::READY;
use crate::rescue::Rescue;
use crate::session::{self, Phase, Session};
use bevy::{
    ecs::{message::MessageCursor, system::SystemParam},
    input::{keyboard::KeyboardInput, ButtonState, InputSystems},
    picking::events::{PointerClick, PointerOver},
    prelude::*,
    window::WindowFocused,
};
use pitstop_vehicle::cars;
use std::sync::atomic::Ordering::Relaxed;

const AMBER: Color = Color::srgb(1.0, 0.82, 0.3);
const PALE: Color = Color::srgb(0.78, 0.8, 0.83);
const PANEL: Color = Color::srgb(0.055, 0.06, 0.07);

/// What the menu offers, top to bottom.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Entry {
    Resume,
    Car,
    Paint,
    Road,
    Start,
    Park,
}

const ENTRIES: [Entry; 6] = [
    Entry::Resume,
    Entry::Car,
    Entry::Paint,
    Entry::Road,
    Entry::Start,
    Entry::Park,
];

/// `at` stepped `by` places along `n`, round from the last to the first.
fn step(at: usize, by: isize, n: usize) -> usize {
    (at as isize + by).rem_euclid(n as isize) as usize
}

impl Entry {
    fn label(self, phase: Phase) -> &'static str {
        match (self, phase) {
            (Entry::Resume, _) => "Resume",
            (Entry::Car, _) => "Car",
            (Entry::Paint, _) => "Paint",
            (Entry::Road, _) => "Get back on the road",
            (Entry::Start, _) => "Start somewhere else",
            (Entry::Park, Phase::Free) => "Park and quit",
            (Entry::Park, _) => "Park and end the break",
        }
    }

    /// What a row that chooses shows beside its label: the choice, or why
    /// it cannot change now.
    fn value(self, player: &Player, start: usize) -> String {
        let choice = match self {
            Entry::Car => &player.entry.name,
            Entry::Paint => &player.entry.paints[player.paint].name,
            Entry::Start if start == 0 => "Pick on the map",
            Entry::Start => PLACES[start - 1].0,
            _ => return String::new(),
        };
        if self.ready(player) {
            format!("\u{2039}   {choice}   \u{203a}")
        } else {
            format!("{choice}   \u{b7}   resume and stop to change it")
        }
    }

    /// Whether the row's choice can change now: only a car at rest does.
    fn ready(self, player: &Player) -> bool {
        self == Entry::Start || player.at_rest()
    }

    /// Steps the car, or its paint, `by` places along the catalogue's,
    /// leaving out test cars. Only a car at rest changes.
    fn change(self, by: isize, player: &mut Player) {
        let entry = player.entry;
        match self {
            Entry::Car => {
                let list: Vec<_> = cars::catalogue().iter().filter(|e| !e.fixture).collect();
                let next = match list.iter().position(|e| e.id == entry.id) {
                    Some(at) => step(at, by, list.len()),
                    None if by > 0 => 0,
                    None => list.len() - 1,
                };
                player.choose(&list[next].id, 0);
            }
            Entry::Paint => {
                player.choose(&entry.id, step(player.paint, by, entry.paints.len()));
            }
            _ => {}
        }
    }
}

#[derive(Resource, Default)]
pub struct Menu {
    pub open: bool,
    /// The entry the keys or the pointer are on.
    pick: usize,
    /// Where to start afresh: a place picked on the map, then `PLACES`.
    start: usize,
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

    /// Steps the choice on the row picked, if it has one.
    fn change(&mut self, by: isize, player: &mut Player) {
        match ENTRIES[self.pick] {
            Entry::Start => self.start = step(self.start, by, 1 + PLACES.len()),
            entry => entry.change(by, player),
        }
    }

    fn take(&mut self, entry: Entry, player: &mut Player, does: &mut Does) {
        self.open = matches!(entry, Entry::Car | Entry::Paint);
        match entry {
            Entry::Car | Entry::Paint => entry.change(1, player),
            Entry::Resume => {}
            Entry::Road => does.rescue.back_on_road(),
            Entry::Start if self.start == 0 => does.map.asked = true,
            Entry::Start => {
                let (_, _, at) = PLACES[self.start - 1];
                start::go(at, player, &mut does.rescue, &mut does.offer);
            }
            Entry::Park => does.session.park(),
        }
    }
}

/// What the entries act on, besides the car.
#[derive(SystemParam)]
pub(crate) struct Does<'w> {
    session: ResMut<'w, Session>,
    rescue: ResMut<'w, Rescue>,
    offer: ResMut<'w, Offer>,
    map: ResMut<'w, FullMap>,
}

pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Menu>()
            .add_systems(Startup, spawn)
            .add_systems(PreUpdate, choose.before(InputSystems))
            // In `Update`, after the search box has had its Escape.
            .add_systems(Update, (open, show).chain())
            // After the session's step, which may have begun the fade.
            .add_systems(PostUpdate, pause);
    }
}

/// While the menu is open it takes every key before anything else reads
/// them: its own keys move through it, Command-Q still ends the drive, and
/// no other key drives, types into the search box or is left held after.
/// Each key counts once, though the queue keeps it until a fixed step has
/// run: over a few frames at a high frame rate, and all through the pause.
pub(crate) fn choose(
    mut typed: ResMut<Messages<KeyboardInput>>,
    mut seen: Local<MessageCursor<KeyboardInput>>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut menu: ResMut<Menu>,
    mut player: ResMut<Player>,
    mut does: Does,
) {
    let new: Vec<_> = seen.read(&typed).cloned().collect();
    if !menu.open {
        return;
    }
    typed.clear();
    let mut passed = Vec::new();
    for key in new {
        let down = key.state == ButtonState::Pressed;
        match key.key_code {
            _ if !menu.open => passed.push(key),
            KeyCode::SuperLeft | KeyCode::SuperRight | KeyCode::KeyQ => passed.push(key),
            KeyCode::ArrowUp | KeyCode::KeyW if down => menu.pick = menu.pick.saturating_sub(1),
            KeyCode::ArrowDown | KeyCode::KeyS if down => {
                menu.pick = (menu.pick + 1).min(ENTRIES.len() - 1);
            }
            KeyCode::ArrowLeft | KeyCode::KeyA if down && !key.repeat => {
                menu.change(-1, &mut player);
            }
            KeyCode::ArrowRight | KeyCode::KeyD if down && !key.repeat => {
                menu.change(1, &mut player);
            }
            KeyCode::Escape if down && !key.repeat => menu.open = false,
            KeyCode::Enter | KeyCode::NumpadEnter | KeyCode::Space if down && !key.repeat => {
                let entry = ENTRIES[menu.pick];
                menu.take(entry, &mut player, &mut does);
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
    seen.clear(&typed);
}

fn open(keys: Res<ButtonInput<KeyCode>>, session: Res<Session>, mut menu: ResMut<Menu>) {
    if session.ending() {
        menu.open = false;
    } else if !menu.open && keys.just_pressed(KeyCode::Escape) {
        menu.open = true;
        (menu.pick, menu.start) = (0, 0);
    }
}

/// Stops the drive's clock, which the car, traffic and the world's time run
/// on, while the player is out of it, looks at the map, searches or it fades out.
/// The warm-up before a drive opens the map, too, and stops nothing.
fn pause(
    mut focus: MessageReader<WindowFocused>,
    (session, map, search): (Res<Session>, Res<FullMap>, Res<SearchBox>),
    mut menu: ResMut<Menu>,
    mut time: ResMut<Time<Virtual>>,
) {
    if let Some(f) = focus.read().last() {
        menu.had_focus |= f.focused;
        menu.away = menu.had_focus && !f.focused;
    }
    let covered = (map.open || search.open) && READY.load(Relaxed);
    let pause = menu.paused() || covered || session.ending();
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

/// A row's choice, beside its label.
#[derive(Component)]
struct Value(usize);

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
                                    column_gap: px(18.0),
                                    align_items: AlignItems::Center,
                                    border: UiRect::left(px(4.0)),
                                    border_radius: BorderRadius::all(px(8.0)),
                                    ..default()
                                },
                                children![
                                    (
                                        // Wide enough to line up the values, and
                                        // never narrower than its label's one line.
                                        Node {
                                            min_width: px(112.0),
                                            flex_shrink: 0.0,
                                            ..default()
                                        },
                                        children![(Label(k), words("", 28.0, true, Color::WHITE))]
                                    ),
                                    (Value(k), words("", 24.0, false, PALE))
                                ],
                            ))
                            .observe(move |_: On<PointerOver>, mut menu: ResMut<Menu>| {
                                menu.pick = k;
                            })
                            .observe(
                                move |_: On<PointerClick>,
                                      mut menu: ResMut<Menu>,
                                      mut player: ResMut<Player>,
                                      mut does: Does| {
                                    if menu.open {
                                        menu.take(ENTRIES[k], &mut player, &mut does);
                                    }
                                },
                            );
                        }
                    });
                panel.spawn(words(
                    "Up and down to choose   ·   Left and right to change   ·   Return or a click to take it   ·   Esc to resume",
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
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn show(
    menu: Res<Menu>,
    session: Res<Session>,
    player: Res<Player>,
    time: Res<Time<Real>>,
    mut root: Single<&mut Visibility, With<Root>>,
    mut status: Single<&mut Text, (With<Status>, Without<Label>, Without<Value>)>,
    mut rows: Query<(&Row, &mut BackgroundColor, &mut BorderColor)>,
    mut labels: Query<(&Label, &mut Text, &mut TextColor), Without<Value>>,
    mut values: Query<(&Value, &mut Text, &mut TextColor), Without<Label>>,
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
        Phase::Parking { .. } => {
            "The break is over. The car parks itself when the time is up.".into()
        }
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
    for (value, mut text, mut color) in &mut values {
        let words = ENTRIES[value.0].value(&player, menu.start);
        if text.0 != words {
            text.0 = words;
        }
        color.0 = if value.0 == menu.pick && ENTRIES[value.0].ready(&player) {
            AMBER
        } else {
            PALE
        };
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
            .init_resource::<FullMap>()
            .init_resource::<SearchBox>()
            .init_resource::<Rescue>()
            .init_resource::<Offer>()
            .init_resource::<Time<Virtual>>()
            .init_resource::<Seen>()
            .insert_resource(Player::new(bevy::math::DVec3::ZERO, 0.0))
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

    /// Opens the menu, goes `down` to an entry, steps its choice `right` and
    /// takes it, which closes the menu.
    fn take(app: &mut App, down: usize, right: usize) {
        tap(app, KeyCode::Escape);
        for _ in 0..down {
            tap(app, KeyCode::ArrowDown);
        }
        for _ in 0..right {
            tap(app, KeyCode::ArrowRight);
        }
        tap(app, KeyCode::Enter);
        assert!(!app.world().resource::<Menu>().open);
    }

    fn paused(app: &App) -> bool {
        app.world().resource::<Time<Virtual>>().is_paused()
    }

    /// The engine keeps messages until a fixed step has run: at more than 60
    /// frames a second for some frames, and for as long as the drive is paused.
    #[test]
    fn a_key_still_in_the_queue_is_taken_once() {
        use bevy::ecs::message::{MessageRegistry, ShouldUpdateMessages};
        let mut app = app();
        let mode = Mode::Break;
        app.world_mut()
            .resource_mut::<Session>()
            .show(mode, 300, 300, 0.0);
        app.world_mut()
            .resource_mut::<MessageRegistry>()
            .should_update = ShouldUpdateMessages::Waiting;
        let open = |app: &mut App| {
            app.update();
            app.update();
            app.world().resource::<Menu>().open
        };
        tap(&mut app, KeyCode::Escape);
        assert!(open(&mut app), "it stays open");
        tap(&mut app, KeyCode::ArrowDown);
        app.update();
        assert_eq!(app.world().resource::<Menu>().pick, 1);
        tap(&mut app, KeyCode::Escape);
        assert!(!open(&mut app), "it stays closed");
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
        // Down to the last, Park, and Return takes it.
        take(&mut app, ENTRIES.len() - 1, 0);
        let mut session = app.world_mut().resource_mut::<Session>();
        let here = session::Spot {
            pos: bevy::math::DVec3::ZERO,
            yaw: 0.0,
        };
        session.tick(1.0, (here, false), || unreachable!(), || here);
        assert!(matches!(
            session.phase,
            Phase::Fading {
                reason: pitstop_core::ipc::ParkReason::Player,
                ..
            }
        ));
    }

    #[test]
    fn the_menu_puts_the_car_back_or_somewhere_else() {
        // The row, the steps right, and whether the car is to be moved and
        // the map to open.
        for (down, right, moves, map) in [
            (0, 0, false, false),
            (3, 0, true, false),
            (4, 0, false, true),
            (4, 1, true, false),
            (4, PLACES.len(), true, false),
            // Round to the first again.
            (4, PLACES.len() + 1, false, true),
        ] {
            let mut app = app();
            // On the move, too.
            app.world_mut().resource_mut::<Player>().now.speed = 9.0;
            take(&mut app, down, right);
            let world = app.world();
            assert_eq!(world.resource::<Rescue>().busy(), moves, "{down} {right}");
            assert_eq!(world.resource::<FullMap>().asked, map, "{down} {right}");
        }
        let player = Player::new(bevy::math::DVec3::ZERO, 0.0);
        assert!(Entry::Start.value(&player, 0).contains("map"));
        assert!(Entry::Start.value(&player, 1).contains(PLACES[0].0));
    }

    #[test]
    fn left_and_right_change_the_car_and_its_paint_at_rest() {
        let mut app = app();
        let car = |app: &App| {
            let p = app.world().resource::<Player>();
            (p.entry.id.clone(), p.paint)
        };
        let ids: Vec<String> = cars::catalogue()
            .iter()
            .filter(|e| !e.fixture)
            .map(|e| e.id.clone())
            .collect();
        tap(&mut app, KeyCode::Escape);
        tap(&mut app, KeyCode::ArrowDown);
        // Right to the next car in its first paint, left back, and left
        // again round to the last, never a test car.
        tap(&mut app, KeyCode::ArrowRight);
        assert_eq!(car(&app), (ids[1].clone(), 0));
        tap(&mut app, KeyCode::KeyA);
        tap(&mut app, KeyCode::ArrowLeft);
        assert_eq!(car(&app), (ids[ids.len() - 1].clone(), 0));
        // The paint, round from its last to its first.
        tap(&mut app, KeyCode::ArrowDown);
        let paints = app.world().resource::<Player>().entry.paints.len();
        tap(&mut app, KeyCode::KeyD);
        assert_eq!(car(&app).1, 1);
        tap(&mut app, KeyCode::ArrowLeft);
        tap(&mut app, KeyCode::ArrowLeft);
        assert_eq!(car(&app).1, paints - 1);
        // Return on the car steps it on as right does, and the menu stays open.
        tap(&mut app, KeyCode::ArrowUp);
        tap(&mut app, KeyCode::Enter);
        assert_eq!(car(&app), (ids[0].clone(), 0));
        assert!(app.world().resource::<Menu>().open);
        // On the move nothing changes, and the row says why.
        let mut player = app.world_mut().resource_mut::<Player>();
        player.now.speed = 5.0;
        let before = car(&app);
        tap(&mut app, KeyCode::ArrowRight);
        tap(&mut app, KeyCode::Enter);
        assert_eq!(car(&app), before);
        let player = app.world().resource::<Player>();
        assert!(Entry::Car.value(player, 0).contains("resume and stop"));
        assert!(app.world().resource::<Menu>().open);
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
    fn the_open_map_pauses_the_drive() {
        let mut app = app();
        READY.store(true, Relaxed);
        for open in [true, false] {
            app.world_mut().resource_mut::<FullMap>().open = open;
            app.update();
            app.update();
            assert_eq!(paused(&app), open);
        }
    }

    #[test]
    fn the_open_search_box_pauses_the_drive() {
        let mut app = app();
        READY.store(true, Relaxed);
        for open in [true, false] {
            app.world_mut().resource_mut::<SearchBox>().open = open;
            app.update();
            assert_eq!(paused(&app), open);
        }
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
