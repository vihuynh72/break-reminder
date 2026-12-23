//! The search box. `/` opens it over the game; typing lists the places that
//! match, with what each is and how far; the up and down keys and Return
//! pick one; Escape closes it. Before anything is typed it suggests recent,
//! nearby and well-known places, so a destination is two keys away. While it
//! is open the keys type instead of driving, and the drive waits, as nobody
//! steers (see `menu::pause`).

use super::map::FullMap;
use super::places::{Kind, Places};
use super::{choose, Nav, RoadWays, LANDMARK};
use crate::car::{Lanes, Player};
use crate::coach::{Floor, Voice};
use crate::hud::{tabular, BOLD};
use crate::street_names::{distance, neighborhood};
use crate::world::{Neighborhoods, Roads};
use bevy::{
    input::{
        keyboard::{Key, KeyboardInput},
        ButtonState,
    },
    math::DVec2,
    prelude::*,
};

/// Rows the box lists at most.
const ROWS: usize = 7;
const WIDTH: f32 = 640.0;
const TYPED: usize = 48;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Choice {
    Place(usize),
    End,
}

#[derive(Resource, Default)]
pub struct SearchBox {
    pub open: bool,
    pub text: String,
    /// The row picked with the arrow keys.
    pub pick: usize,
    /// What the box lists, and the heading of the group each row opens.
    pub rows: Vec<(Choice, Option<&'static str>)>,
    /// Chosen with Return or Command-Delete, for `pick` to act on.
    chosen: Option<Choice>,
    /// The rows need finding again.
    stale: bool,
}

impl SearchBox {
    /// Opens the box with `text` typed.
    pub(super) fn show(&mut self, text: &str) {
        self.open = true;
        self.text = text.chars().take(TYPED).collect();
        self.pick = 0;
        self.stale = true;
    }
}

/// Reads the keys for the box and, while it is open, keeps them from
/// everything else, so typing never drives and Escape only closes it.
pub(super) fn keys(
    mut events: MessageReader<KeyboardInput>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut search: ResMut<SearchBox>,
    map: Res<FullMap>,
) {
    let was_open = search.open;
    // Ending the route takes Command-Delete, as macOS deletes things, so a
    // stray key while driving never does it.
    let command = keys.any_pressed([KeyCode::SuperLeft, KeyCode::SuperRight]);
    for event in events.read() {
        if event.state != ButtonState::Pressed {
            continue;
        }
        if !search.open {
            match event.key_code {
                KeyCode::Slash if !map.open => search.show(""),
                KeyCode::Backspace if command && !event.repeat => {
                    search.chosen = Some(Choice::End);
                }
                _ => {}
            }
            continue;
        }
        let last = search.rows.len().saturating_sub(1);
        match &event.logical_key {
            Key::Escape => search.open = false,
            Key::Enter => {
                if let Some(&(choice, _)) = search.rows.get(search.pick) {
                    search.chosen = Some(choice);
                    search.open = false;
                }
            }
            Key::ArrowDown => search.pick = (search.pick + 1).min(last),
            Key::ArrowUp => search.pick = search.pick.saturating_sub(1),
            Key::Backspace => {
                search.text.pop();
                search.stale = true;
            }
            _ => {
                let typed = event
                    .text
                    .iter()
                    .flat_map(|t| t.chars())
                    .filter(|c| !c.is_control());
                for c in typed {
                    if search.text.chars().count() < TYPED {
                        search.text.push(c);
                        search.stale = true;
                    }
                }
            }
        }
    }
    if was_open || search.open {
        keys.reset_all();
    }
}

/// While a place is picked here or on the map, no card offers another or tells
/// of the next turn where the box stands.
pub(super) fn hush(search: Res<SearchBox>, map: Res<FullMap>, mut floor: ResMut<Floor>) {
    floor.ask(Voice::Picking, search.open || map.open);
}

/// Acts on what was chosen: sets out for a place or ends the trip.
pub(super) fn pick(
    time: Res<Time<Real>>,
    player: Res<Player>,
    (roads, lanes, ways): (Res<Roads>, Res<Lanes>, Res<RoadWays>),
    mut search: ResMut<SearchBox>,
    mut nav: ResMut<Nav>,
) {
    // Looking must not mark the box changed, which draws it again.
    match search.bypass_change_detection().chosen.take() {
        Some(Choice::Place(k)) => choose(
            &mut nav,
            k,
            &roads.0,
            &ways.0,
            &lanes.0,
            &player,
            time.elapsed_secs_f64(),
        ),
        Some(Choice::End) if nav.bound() => nav.end(),
        _ => {}
    }
}

/// Finds the rows again after typing, or once the places are in.
pub(super) fn refresh(player: Res<Player>, nav: Res<Nav>, mut search: ResMut<SearchBox>) {
    let Some(places) = &nav.places else {
        return;
    };
    // Typed text stays stale until the places are in.
    if !search.open || !search.stale {
        return;
    }
    let from = DVec2::new(player.now.pos.x, player.now.pos.z);
    search.rows = if search.text.trim().is_empty() {
        suggestions(places, &nav, from)
    } else {
        let found = places.search(&search.text, from, ROWS);
        found
            .into_iter()
            .map(|k| (Choice::Place(k), None))
            .collect()
    };
    search.pick = search.pick.min(search.rows.len().saturating_sub(1));
    search.stale = false;
}

/// Before anything is typed: recent places, a few nearby and a few well
/// known, each place once, then ending the trip.
fn suggestions(places: &Places, nav: &Nav, from: DVec2) -> Vec<(Choice, Option<&'static str>)> {
    let mut rows: Vec<(Choice, Option<&'static str>)> = Vec::new();
    let groups = [
        ("Recent", nav.recent.clone()),
        ("Nearby", places.nearby(from, 3)),
        ("Well known", places.famous(from, 6)),
    ];
    for (heading, list) in groups {
        let mut first = true;
        for k in list {
            if rows.len() >= ROWS || rows.iter().any(|r| r.0 == Choice::Place(k)) {
                continue;
            }
            rows.push((Choice::Place(k), first.then_some(heading)));
            first = false;
        }
    }
    // Last, so Return never ends the trip by chance.
    if nav.trip.is_some() {
        rows.push((Choice::End, Some("Route")));
    }
    rows
}

#[derive(Component)]
pub(super) struct Root;

#[derive(Component)]
pub(super) struct Typed;

#[derive(Component)]
pub(super) struct List;

pub(super) const GREY: Color = Color::srgb(0.66, 0.69, 0.73);
pub(super) const SELECTED: Color = Color::srgba(0.16, 0.48, 0.95, 0.42);

pub(super) fn font(size: f32, bold: bool) -> TextFont {
    TextFont {
        font: if bold { BOLD } else { default() }.into(),
        font_size: size.into(),
        font_features: tabular(),
        ..default()
    }
}

/// A key as a small cap with its name, for the hints.
pub(super) fn key_cap(parent: &mut ChildSpawnerCommands, name: &str, what: &str) {
    parent
        .spawn(Node {
            align_items: AlignItems::Center,
            column_gap: Val::Px(6.0),
            ..default()
        })
        .with_children(|hint| {
            hint.spawn((
                Node {
                    padding: UiRect::axes(Val::Px(6.0), Val::Px(1.0)),
                    border: UiRect::all(Val::Px(1.0)),
                    border_radius: BorderRadius::all(Val::Px(4.0)),
                    ..default()
                },
                BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.3)),
            ))
            .with_child((Text::new(name), font(12.0, true), TextColor(GREY)));
            hint.spawn((Text::new(what), font(13.0, false), TextColor(GREY)));
        });
}

pub(super) fn spawn(mut commands: Commands) {
    let px = Val::Px;
    commands
        .spawn((
            Root,
            Node {
                position_type: PositionType::Absolute,
                top: px(64.0),
                width: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                display: Display::None,
                ..default()
            },
            GlobalZIndex(5),
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    width: px(WIDTH),
                    flex_direction: FlexDirection::Column,
                    border: UiRect::all(px(1.0)),
                    border_radius: BorderRadius::all(px(12.0)),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.055, 0.06, 0.07, 0.95)),
                BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.12)),
                BoxShadow::new(
                    Color::BLACK.with_alpha(0.5),
                    px(0.0),
                    px(8.0),
                    px(0.0),
                    px(24.0),
                ),
            ))
            .with_children(|panel| {
                panel
                    .spawn((
                        Node {
                            height: px(60.0),
                            padding: UiRect::horizontal(px(18.0)),
                            align_items: AlignItems::Center,
                            column_gap: px(14.0),
                            border: UiRect::bottom(px(1.0)),
                            ..default()
                        },
                        BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.1)),
                    ))
                    .with_children(|row| {
                        row.spawn((
                            Node {
                                width: px(28.0),
                                height: px(28.0),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                border_radius: BorderRadius::all(px(6.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgb(1.0, 0.82, 0.3)),
                        ))
                        .with_child((
                            Text::new("/"),
                            font(18.0, true),
                            TextColor(Color::srgb(0.08, 0.08, 0.09)),
                        ));
                        row.spawn((
                            Typed,
                            Text::new(""),
                            font(25.0, false),
                            TextColor(Color::WHITE),
                        ));
                    });
                panel.spawn((
                    List,
                    Node {
                        flex_direction: FlexDirection::Column,
                        padding: UiRect::vertical(px(6.0)),
                        ..default()
                    },
                ));
                panel
                    .spawn((
                        Node {
                            height: px(34.0),
                            padding: UiRect::horizontal(px(18.0)),
                            align_items: AlignItems::Center,
                            column_gap: px(22.0),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.3)),
                    ))
                    .with_children(|hints| {
                        key_cap(hints, "UP  DOWN", "choose");
                        key_cap(hints, "RETURN", "go");
                        key_cap(hints, "ESC", "close");
                        key_cap(hints, "CMD DELETE", "end route");
                    });
            });
        });
}

/// The color of a kind's badge, and its letter.
fn badge(kind: Kind) -> (Color, &'static str) {
    match kind {
        Kind::Street => (Color::srgb(0.6, 0.63, 0.67), "S"),
        Kind::Intersection => (Color::srgb(0.6, 0.63, 0.67), "+"),
        Kind::Building => (Color::srgb(0.55, 0.66, 0.9), "B"),
        Kind::Park => (Color::srgb(0.38, 0.74, 0.45), "P"),
        Kind::Plaza => (Color::srgb(0.95, 0.74, 0.35), "P"),
        Kind::Water => (Color::srgb(0.35, 0.62, 0.95), "W"),
        Kind::Parking => (Color::srgb(0.5, 0.55, 0.62), "P"),
        Kind::Neighborhood => (Color::srgb(0.78, 0.6, 0.95), "N"),
        Kind::Landmark => (LANDMARK, "L"),
        Kind::Town => (Color::srgb(0.75, 0.8, 0.86), "T"),
    }
}

/// Draws the box: the typed text with a blinking caret, and the rows.
#[allow(clippy::too_many_arguments)]
pub(super) fn show(
    mut commands: Commands,
    search: Res<SearchBox>,
    nav: Res<Nav>,
    player: Res<Player>,
    hoods: Res<Neighborhoods>,
    time: Res<Time<Real>>,
    mut root: Single<&mut Node, With<Root>>,
    mut typed: Single<(&mut Text, &mut TextColor), With<Typed>>,
    list: Single<Entity, With<List>>,
    mut had_places: Local<bool>,
) {
    let display = if search.open {
        Display::Flex
    } else {
        Display::None
    };
    if root.display != display {
        root.display = display;
    }
    if !search.open {
        return;
    }
    let caret = if time.elapsed_secs() % 1.0 < 0.55 {
        "|"
    } else {
        " "
    };
    let (text, color) = &mut *typed;
    let (wanted, shade) = if search.text.is_empty() {
        (format!("{caret}Search streets, corners, places"), GREY)
    } else {
        (format!("{}{caret}", search.text), Color::WHITE)
    };
    if text.0 != wanted {
        text.0 = wanted;
        color.0 = shade;
    }
    // Again after each key, and once the places are in.
    let loaded = nav.places.is_some() && !*had_places;
    *had_places = nav.places.is_some();
    if !search.is_changed() && !loaded {
        return;
    }
    let px = Val::Px;
    let from = DVec2::new(player.now.pos.x, player.now.pos.z);
    let mut list = commands.entity(*list);
    list.despawn_children();
    list.with_children(|list| {
        let Some(places) = &nav.places else {
            list.spawn((
                Node {
                    padding: UiRect::axes(px(18.0), px(14.0)),
                    ..default()
                },
                children![(
                    Text::new("Gathering places..."),
                    font(17.0, false),
                    TextColor(GREY)
                )],
            ));
            return;
        };
        if search.rows.is_empty() {
            list.spawn((
                Node {
                    padding: UiRect::axes(px(18.0), px(14.0)),
                    ..default()
                },
                children![(
                    Text::new("Nothing by that name"),
                    font(17.0, false),
                    TextColor(GREY)
                )],
            ));
        }
        for (i, &(choice, heading)) in search.rows.iter().enumerate() {
            if let Some(heading) = heading {
                list.spawn((
                    Node {
                        padding: UiRect::new(px(18.0), px(18.0), px(8.0), px(2.0)),
                        ..default()
                    },
                    children![(
                        Text::new(heading.to_uppercase()),
                        font(12.0, true),
                        TextColor(Color::srgb(1.0, 0.82, 0.3)),
                    )],
                ));
            }
            let (badge_color, letter, name, detail, far) = match choice {
                Choice::End => (
                    Color::srgb(0.95, 0.4, 0.35),
                    "×",
                    "End route".to_string(),
                    nav.trip
                        .as_ref()
                        .map_or(String::new(), |t| format!("to {}", t.name)),
                    String::new(),
                ),
                Choice::Place(k) => {
                    let place = &places.list[k];
                    let (color, letter) = badge(place.kind);
                    let (at, meters) = place.nearest(from);
                    let mut detail = place.kind.label().to_string();
                    let hood = neighborhood(&hoods.0, at).filter(|h| *h != place.name);
                    if let Some(hood) = hood {
                        detail = format!("{detail} · {hood}");
                    }
                    (color, letter, place.name.clone(), detail, distance(meters))
                }
            };
            let picked = i == search.pick;
            list.spawn((
                Node {
                    height: px(52.0),
                    padding: UiRect::horizontal(px(16.0)),
                    margin: UiRect::horizontal(px(6.0)),
                    align_items: AlignItems::Center,
                    column_gap: px(14.0),
                    border_radius: BorderRadius::all(px(8.0)),
                    ..default()
                },
                BackgroundColor(if picked { SELECTED } else { Color::NONE }),
            ))
            .with_children(|row| {
                row.spawn((
                    Node {
                        width: px(30.0),
                        height: px(30.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border_radius: BorderRadius::all(px(7.0)),
                        ..default()
                    },
                    BackgroundColor(badge_color),
                ))
                .with_child((
                    Text::new(letter),
                    font(17.0, true),
                    TextColor(Color::srgb(0.06, 0.06, 0.07)),
                ));
                row.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    flex_grow: 1.0,
                    overflow: Overflow::clip(),
                    ..default()
                })
                .with_children(|words| {
                    words.spawn((
                        Text::new(name),
                        font(19.0, true),
                        TextColor(Color::WHITE),
                        TextLayout::no_wrap(),
                    ));
                    words.spawn((
                        Text::new(detail),
                        font(14.0, false),
                        TextColor(GREY),
                        TextLayout::no_wrap(),
                    ));
                });
                row.spawn((Text::new(far), font(16.0, false), TextColor(GREY)));
            });
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::{message::Messages, system::RunSystemOnce};

    /// A world with the keyboard as the search box sees it.
    fn keyboard() -> World {
        let mut world = World::new();
        world.init_resource::<Messages<KeyboardInput>>();
        world.init_resource::<ButtonInput<KeyCode>>();
        world.init_resource::<SearchBox>();
        world.init_resource::<FullMap>();
        world
    }

    /// Presses a key, typing `text`, as the input plugin would, and lets the
    /// search box read it.
    fn press(world: &mut World, code: KeyCode, key: Key, text: Option<&str>) {
        world.resource_mut::<ButtonInput<KeyCode>>().press(code);
        world.write_message(KeyboardInput {
            key_code: code,
            logical_key: key,
            state: ButtonState::Pressed,
            text: text.map(Into::into),
            repeat: false,
            window: Entity::PLACEHOLDER,
        });
        world.run_system_once(keys).unwrap();
        // Each run reads from the start; the game's one reader reads on.
        world.resource_mut::<Messages<KeyboardInput>>().clear();
    }

    fn letter(world: &mut World, code: KeyCode, c: &str) {
        press(world, code, Key::Character(c.into()), Some(c));
    }

    #[test]
    fn typing_never_drives_and_ending_takes_command_delete() {
        let mut world = keyboard();
        // A bare Delete while driving ends nothing; Command-Delete does.
        press(&mut world, KeyCode::Backspace, Key::Backspace, None);
        assert_eq!(world.resource::<SearchBox>().chosen, None);
        let mut keys = world.resource_mut::<ButtonInput<KeyCode>>();
        keys.reset_all();
        keys.press(KeyCode::SuperLeft);
        press(&mut world, KeyCode::Backspace, Key::Backspace, None);
        assert_eq!(world.resource::<SearchBox>().chosen, Some(Choice::End));

        // While the box is open, W and A type and reach nothing else.
        let mut world = keyboard();
        letter(&mut world, KeyCode::Slash, "/");
        assert!(world.resource::<SearchBox>().open);
        letter(&mut world, KeyCode::KeyW, "w");
        letter(&mut world, KeyCode::KeyA, "a");
        let keys = world.resource::<ButtonInput<KeyCode>>();
        assert!(!keys.pressed(KeyCode::KeyW) && !keys.pressed(KeyCode::KeyA));
        assert_eq!(world.resource::<SearchBox>().text, "wa");
        // Escape closes the box, and nothing else sees it.
        press(&mut world, KeyCode::Escape, Key::Escape, None);
        assert!(!world.resource::<SearchBox>().open);
        let keys = world.resource::<ButtonInput<KeyCode>>();
        assert!(!keys.just_pressed(KeyCode::Escape));
    }

    #[test]
    fn no_card_stands_while_a_place_is_picked() {
        let mut world = keyboard();
        world.init_resource::<Floor>();
        letter(&mut world, KeyCode::Slash, "/");
        world.run_system_once(hush).unwrap();
        let mut floor = world.resource_mut::<Floor>();
        for voice in [Voice::Turn, Voice::Arrival, Voice::Offer] {
            assert!(!floor.ask(voice, true), "{voice:?}");
            floor.ask(voice, false);
        }
        press(&mut world, KeyCode::Escape, Key::Escape, None);
        world.run_system_once(hush).unwrap();
        assert!(world.resource_mut::<Floor>().ask(Voice::Offer, true));
        world.resource_mut::<FullMap>().open = true;
        world.run_system_once(hush).unwrap();
        assert!(!world.resource_mut::<Floor>().ask(Voice::Offer, true));
    }
}
