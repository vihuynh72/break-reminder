//! Where to start: one card over the live view on a first drive, with a few
//! places unlike each other. Left and Right choose, Return starts there;
//! left alone, it starts where the car stands.

use super::{cap, words, Coach, Floor, Voice};
use crate::car::{Player, START};
use crate::gps::{FullMap, Offer, SearchBox, LANDMARK};
use crate::hud::CARD;
use crate::menu::{self, Menu};
use crate::rescue::Rescue;
use bevy::{
    ecs::message::MessageCursor,
    input::{
        keyboard::{KeyCode, KeyboardInput},
        ButtonState,
    },
    math::DVec2,
    prelude::*,
};

/// The places: a name, what it is like, and a point on the road to start
/// near, `(x, z)`. The first is where a new car stands; the freeway's is on
/// a ramp, past its light, so the drive begins by gathering speed to merge.
pub const PLACES: [(&str, &str, DVec2); 5] = [
    (
        "Downtown",
        "Shops and towers",
        DVec2::new(START.0.x, START.0.z),
    ),
    (
        "The university",
        "Along the campus",
        DVec2::new(575.0, -224.0),
    ),
    ("The freeway", "Speed up and merge", DVec2::new(-666.0, 1.0)),
    ("The arena", "Wide avenues", DVec2::new(-874.0, 324.0)),
    (
        "A quiet street",
        "Houses and trees",
        DVec2::new(1477.0, -552.0),
    ),
];

/// Starts afresh near `at`, a point on the ground: a place offered is one
/// near there, and where to start is not asked again.
pub fn go(at: DVec2, player: &mut Player, rescue: &mut Rescue, offer: &mut Offer) {
    rescue.move_to(at);
    offer.renew();
    player.learned.start = true;
}

/// The card comes up once the view has been seen for this long, s; with no
/// key pressed for `WAIT` s after, the drive starts at the place picked.
const LOOK: f32 = 1.0;
const WAIT: f32 = 15.0;

/// The choice, from when the drive is seen until it is made.
pub(super) struct Picker {
    pick: usize,
    /// Seconds since a key was last pressed; less than none until the card
    /// is up.
    idle: f32,
    /// The player has chosen.
    done: bool,
}

impl Default for Picker {
    fn default() -> Self {
        Self {
            pick: 0,
            idle: -LOOK,
            done: false,
        }
    }
}

impl Picker {
    /// Moves the pick with Left and Right, or takes it. W and Space take it
    /// too: whoever presses them wants to drive. Nothing counts before the
    /// card is up.
    fn press(&mut self, key: KeyCode, repeat: bool) {
        if self.idle < 0.0 {
            return;
        }
        self.idle = 0.0;
        match key {
            KeyCode::ArrowLeft | KeyCode::KeyA => self.pick = self.pick.saturating_sub(1),
            KeyCode::ArrowRight | KeyCode::KeyD => {
                self.pick = (self.pick + 1).min(PLACES.len() - 1)
            }
            KeyCode::Enter
            | KeyCode::NumpadEnter
            | KeyCode::Space
            | KeyCode::KeyW
            | KeyCode::ArrowUp
                if !repeat =>
            {
                self.done = true;
            }
            _ => {}
        }
    }
}

#[derive(Component)]
struct Card;

#[derive(Component)]
struct Tile(usize);

/// The time left, as a line running out.
#[derive(Component)]
struct Left;

pub(super) fn build(app: &mut App) {
    app.add_systems(Startup, spawn)
        // Before the menu, which would read a key passed on as a second one.
        .add_systems(PreUpdate, choose.before(menu::choose))
        .add_systems(Update, show.after(super::teach));
}

/// While the choice is up it takes the keys before anything else reads
/// them, each press once, though the queue keeps it until a fixed step has
/// run. Esc, the view and Command's keys go through, and all do behind the
/// menu.
fn choose(
    mut typed: ResMut<Messages<KeyboardInput>>,
    mut seen: Local<MessageCursor<KeyboardInput>>,
    menu: Res<Menu>,
    mut coach: ResMut<Coach>,
) {
    let new: Vec<_> = seen.read(&typed).cloned().collect();
    let Some(picker) = coach.picker.as_mut().filter(|_| !menu.open) else {
        return;
    };
    typed.clear();
    for key in new {
        match key.key_code {
            KeyCode::Escape
            | KeyCode::KeyV
            | KeyCode::KeyQ
            | KeyCode::SuperLeft
            | KeyCode::SuperRight => {
                typed.write(key);
            }
            code if key.state == ButtonState::Pressed => picker.press(code, key.repeat),
            // A key let go was perhaps held from before.
            _ => {
                typed.write(key);
            }
        }
    }
    seen.clear(&typed);
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn show(
    time: Res<Time>,
    (menu, search, map): (Res<Menu>, Res<SearchBox>, Res<FullMap>),
    mut coach: ResMut<Coach>,
    mut floor: ResMut<Floor>,
    mut player: ResMut<Player>,
    mut rescue: ResMut<Rescue>,
    mut offer: ResMut<Offer>,
    mut card: Single<&mut Node, (With<Card>, Without<Left>)>,
    mut left: Single<&mut Node, With<Left>>,
    mut tiles: Query<(&Tile, &mut BackgroundColor, &mut BorderColor)>,
) {
    let covered = menu.open || search.open || map.open;
    let speaks = floor.ask(Voice::Start, coach.picker.is_some() && !covered);
    let mut picker = coach.picker.as_mut().filter(|_| speaks);
    if let Some(picker) = &mut picker {
        picker.idle += time.delta_secs();
    }
    let picker = picker.filter(|p| p.idle >= 0.0);
    let display = if picker.is_some() {
        Display::Flex
    } else {
        Display::None
    };
    if card.display != display {
        card.display = display;
    }
    let Some(picker) = picker else {
        return;
    };
    left.width = Val::Percent(100.0 * (1.0 - picker.idle / WAIT).max(0.0));
    for (tile, mut fill, mut edge) in &mut tiles {
        let on = tile.0 == picker.pick;
        fill.set_if_neq(BackgroundColor(Color::srgba(
            1.0,
            1.0,
            1.0,
            if on { 0.2 } else { 0.06 },
        )));
        edge.set_if_neq(BorderColor::all(if on { LANDMARK } else { Color::NONE }));
    }
    if !picker.done && picker.idle < WAIT {
        return;
    }
    let (name, _, at) = PLACES[picker.pick];
    info!("starting at {name}");
    if picker.pick > 0 {
        go(at, &mut player, &mut rescue, &mut offer);
        coach.moving = true;
    }
    player.learned.start = true;
    coach.picker = None;
}

fn spawn(mut commands: Commands) {
    const TILE: f32 = 192.0;
    let px = Val::Px;
    let grey = Color::srgb(0.88, 0.89, 0.91);
    commands
        .spawn((
            Card,
            Node {
                position_type: PositionType::Absolute,
                bottom: px(40.0),
                width: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                display: Display::None,
                ..default()
            },
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: px(16.0),
                    padding: UiRect::axes(px(24.0), px(18.0)),
                    border_radius: BorderRadius::all(px(14.0)),
                    ..default()
                },
                BackgroundColor(CARD),
            ))
            .with_children(|card| {
                card.spawn(words("Where do you want to start?", 34.0, Color::WHITE));
                card.spawn(Node {
                    column_gap: px(10.0),
                    ..default()
                })
                .with_children(|row| {
                    for (k, (name, like, _)) in PLACES.into_iter().enumerate() {
                        row.spawn((
                            Tile(k),
                            Node {
                                width: px(TILE),
                                flex_direction: FlexDirection::Column,
                                align_items: AlignItems::Center,
                                padding: UiRect::axes(px(8.0), px(12.0)),
                                row_gap: px(2.0),
                                border: UiRect::all(px(3.0)),
                                border_radius: BorderRadius::all(px(10.0)),
                                ..default()
                            },
                            BackgroundColor(Color::NONE),
                            BorderColor::all(Color::NONE),
                            children![words(name, 26.0, Color::WHITE), words(like, 18.0, grey)],
                        ));
                    }
                });
                card.spawn(Node {
                    column_gap: px(10.0),
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|keys| {
                    keys.spawn(cap("LEFT", 18.0));
                    keys.spawn(cap("RIGHT", 18.0));
                    keys.spawn(words("to choose", 20.0, grey));
                    // Apart from the first pair.
                    keys.spawn(Node {
                        width: px(16.0),
                        ..default()
                    });
                    keys.spawn(cap("RETURN", 18.0));
                    keys.spawn(words("to start", 20.0, grey));
                });
                card.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        height: px(4.0),
                        border_radius: BorderRadius::all(px(2.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.12)),
                ))
                .with_child((
                    Left,
                    Node {
                        height: Val::Percent(100.0),
                        border_radius: BorderRadius::all(px(2.0)),
                        ..default()
                    },
                    BackgroundColor(grey),
                ));
            });
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::{input::InputSystems, math::DVec3};

    #[test]
    fn picks_with_the_arrows_and_starts_on_return() {
        let mut picker = Picker::default();
        picker.press(KeyCode::Enter, false);
        assert!(!picker.done, "the card is not up yet");
        picker.idle = 9.0;
        picker.press(KeyCode::ArrowLeft, false);
        assert_eq!((picker.pick, picker.idle), (0, 0.0));
        picker.idle = 9.0;
        for _ in 0..PLACES.len() + 2 {
            picker.press(KeyCode::ArrowRight, false);
        }
        assert_eq!((picker.pick, picker.idle), (PLACES.len() - 1, 0.0));
        picker.press(KeyCode::KeyA, false);
        assert_eq!(picker.pick, PLACES.len() - 2);
        // A key held from before the card came up does not start the drive.
        picker.press(KeyCode::KeyW, true);
        assert!(!picker.done);
        picker.press(KeyCode::Enter, false);
        assert!(picker.done);
    }

    /// Esc opens the menu over the card, and is not read twice: whichever
    /// was added first, and however long the queue keeps the key.
    #[test]
    fn esc_opens_the_menu_and_it_stays_open() {
        use bevy::ecs::message::{MessageRegistry, ShouldUpdateMessages};
        use bevy::input::keyboard::{keyboard_input_system, Key, KeyboardFocusLost, NativeKey};
        for menu_first in [true, false] {
            let mut app = App::new();
            app.init_resource::<ButtonInput<KeyCode>>()
                .init_resource::<ButtonInput<Key>>()
                .add_message::<KeyboardInput>()
                .add_message::<KeyboardFocusLost>()
                .add_message::<bevy::window::WindowFocused>()
                .init_resource::<Time>()
                .init_resource::<Time<Real>>()
                .init_resource::<Time<Virtual>>()
                .init_resource::<crate::session::Session>()
                .init_resource::<Floor>()
                .init_resource::<Rescue>()
                .init_resource::<Offer>()
                .init_resource::<SearchBox>()
                .init_resource::<FullMap>()
                .insert_resource(Player::new(DVec3::ZERO, 0.0))
                .insert_resource(Coach {
                    picker: Some(Picker::default()),
                    ..default()
                })
                .add_systems(PreUpdate, keyboard_input_system.in_set(InputSystems));
            if menu_first {
                app.add_plugins(crate::menu::MenuPlugin);
            }
            build(&mut app);
            if !menu_first {
                app.add_plugins(crate::menu::MenuPlugin);
            }
            app.world_mut()
                .resource_mut::<MessageRegistry>()
                .should_update = ShouldUpdateMessages::Waiting;
            for open in [true, false] {
                for state in [ButtonState::Pressed, ButtonState::Released] {
                    app.world_mut().write_message(KeyboardInput {
                        key_code: KeyCode::Escape,
                        logical_key: Key::Unidentified(NativeKey::Unidentified),
                        state,
                        text: None,
                        repeat: false,
                        window: Entity::PLACEHOLDER,
                    });
                    for _ in 0..3 {
                        app.update();
                    }
                }
                assert_eq!(app.world().resource::<Menu>().open, open);
            }
        }
    }

    /// The car is put near each place, on a street but for the freeway: there
    /// on a ramp that leads to one, where the lane runs on straight ahead.
    #[test]
    #[ignore = "needs the downtown pack"]
    fn every_place_is_on_a_straight_road_of_its_kind() {
        use crate::rescue::spot::{class_at, flat, places};
        use crate::route;
        use pitstop_map::graph::RoadClass;
        let dir = std::env::var("PITSTOP_PACK").unwrap();
        let graph = pitstop_map::pack::Pack::open(dir).unwrap().graph();
        let dead_ends = pitstop_traffic::dead_ends(&graph);
        let lanes = pitstop_map::index::LaneIndex::new(&graph);
        for (name, _, at) in PLACES {
            let want = crate::rescue::want(&graph, at);
            let spot = places(&graph, &dead_ends, &want)[0].spot;
            let off = flat(spot.pos).distance(at);
            assert!(off < 12.0, "{name} is {off:.0} m off the road");
            let class = class_at(&graph, flat(spot.pos), Some(spot.pos.y));
            let freeway = name == "The freeway";
            assert_eq!(class == Some(RoadClass::Ramp), freeway, "{name}: {class:?}");
            let (lane, along) = lanes.nearest(spot.pos, spot.yaw).unwrap();
            if freeway {
                // Room to gather speed on, and not a long way to go first.
                let (mut on, mut far) = (lane, -f64::from(along));
                while graph.segments[graph.lanes[on as usize].segment as usize].class
                    == RoadClass::Ramp
                {
                    let next = route::next(&graph, on, 0).unwrap();
                    far += f64::from(graph.lanes[on as usize].length + next.length);
                    on = next.to;
                }
                let class = graph.segments[graph.lanes[on as usize].segment as usize].class;
                assert_eq!(class, RoadClass::Motorway);
                assert!((100.0..400.0).contains(&far), "{far:.0} m of ramp");
            }
            let on = route::next(&graph, lane, 0).unwrap();
            let next = &graph.lanes[on.to as usize].path;
            let way = [&graph.lanes[lane as usize].path, &on.path, next].map(|p| &p[..]);
            let (there, _) = route::at(&way.concat(), f64::from(along) + 35.0);
            let right = DVec2::new(spot.yaw.cos(), -spot.yaw.sin());
            let aside = (flat(there) - flat(spot.pos)).dot(right).abs();
            assert!(aside < 0.5, "{name} bends {aside:.1} m aside");
        }
    }
}
