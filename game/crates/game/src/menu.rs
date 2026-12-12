//! The pause menu. Esc opens it at any moment: the drive pauses while the
//! break clock runs on, the pointer is let go and the sound hushes. The up
//! and down keys or the pointer pick an entry, Return or a click takes it,
//! and Esc resumes. The drive also stands still while the player is in
//! another app and as it fades out.

use crate::hud::BOLD;
use crate::session::{self, Phase, Session};
use bevy::{
    input::InputSystems,
    picking::events::{PointerClick, PointerOver},
    prelude::*,
    window::WindowFocused,
};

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

pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Menu>()
            .add_systems(Startup, spawn)
            .add_systems(
                PreUpdate,
                choose.after(InputSystems).after(session::command_keys),
            )
            // In `Update`, after the search box has had its Escape.
            .add_systems(Update, (open, show).chain())
            // After the session's step, which may have begun the fade.
            .add_systems(PostUpdate, pause);
    }
}

/// While the menu is open the keys move through it, and nothing else sees
/// them: no key drives, and none is left held when it closes.
fn choose(
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut menu: ResMut<Menu>,
    mut session: ResMut<Session>,
) {
    if !menu.open {
        return;
    }
    let tap = |any: &[KeyCode]| keys.any_just_pressed(any.iter().copied());
    if tap(&[KeyCode::ArrowUp, KeyCode::KeyW]) {
        menu.pick = menu.pick.saturating_sub(1);
    }
    if tap(&[KeyCode::ArrowDown, KeyCode::KeyS]) {
        menu.pick = (menu.pick + 1).min(ENTRIES.len() - 1);
    }
    if tap(&[KeyCode::Escape]) {
        menu.open = false;
    } else if tap(&[KeyCode::Enter, KeyCode::NumpadEnter, KeyCode::Space]) {
        let entry = ENTRIES[menu.pick];
        menu.take(entry, &mut session);
    }
    keys.reset_all();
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
            });
        });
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

#[cfg(test)]
mod tests {
    use super::*;
    use pitstop_core::ipc::Mode;

    fn app() -> App {
        let mut app = App::new();
        app.init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Session>()
            .init_resource::<Menu>()
            .init_resource::<Time<Virtual>>()
            .add_message::<WindowFocused>()
            .add_systems(PreUpdate, choose)
            .add_systems(Update, (open, pause).chain());
        app
    }

    fn tap(app: &mut App, key: KeyCode) {
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.clear();
        keys.press(key);
        app.update();
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.clear();
        keys.release(key);
        app.update();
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
        tap(&mut app, KeyCode::Escape);
        assert!(app.world().resource::<Menu>().open && paused(&app));
        // While it is open, keys held do not reach the car.
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyD);
        app.update();
        assert!(!app
            .world()
            .resource::<ButtonInput<KeyCode>>()
            .pressed(KeyCode::KeyD));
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
