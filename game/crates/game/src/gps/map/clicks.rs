//! The mouse on the map and the menu, through the engine's own picking: the
//! window's events go in, and what lies on top under the pointer takes them.

use super::super::places::tests::named_city;
use super::*;
use crate::hud::HudPlugin;
use crate::menu::{Menu, MenuPlugin};
use crate::route::Ways;
use crate::street_names::Whereabouts;
use bevy::{
    input::{mouse::MouseButtonInput, ButtonState, InputSystems},
    log::LogPlugin,
    math::DVec3,
    render::{settings::WgpuSettings, RenderPlugin},
    ui::UiGlobalTransform,
    window::{CursorMoved, PrimaryWindow, WindowEvent, WindowResolution},
    winit::WinitPlugin,
};
use pitstop_map::index::LaneIndex;
use std::sync::Arc;

/// The gauges with the fade over everything, the menu and the map, in a
/// window that is never made and drawn by no graphics card.
fn app() -> App {
    let (graph, tiles) = named_city();
    let museum = ("Children's Discovery Museum", DVec2::ZERO);
    let places = Places::build(&graph, &[], tiles, &[museum]);
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(Window {
                    resolution: WindowResolution::new(1600, 1200).with_scale_factor_override(1.0),
                    ..default()
                }),
                ..default()
            })
            .set(RenderPlugin {
                render_creation: WgpuSettings {
                    backends: None,
                    ..default()
                }
                .into(),
                ..default()
            })
            .disable::<LogPlugin>()
            .disable::<WinitPlugin>(),
    )
    .insert_resource(Rescue::new(&graph))
    .insert_resource(Lanes(LaneIndex::new(&graph)))
    .insert_resource(RoadWays(Ways::new(&graph)))
    .insert_resource(Roads(Arc::new(graph)))
    .insert_resource(Player::new(DVec3::new(-60.0, 0.0, 60.0), 0.0))
    .insert_resource(Nav {
        places: Some(Arc::new(places)),
        ..default()
    })
    .init_resource::<FullMap>()
    .init_resource::<SearchBox>()
    .init_resource::<Offer>()
    .init_resource::<Session>()
    .init_resource::<Whereabouts>()
    .init_resource::<crate::coach::Floor>()
    .add_plugins((HudPlugin, MenuPlugin))
    .add_systems(Startup, (spawn, |mut c: Commands| drop(c.spawn(Camera2d))))
    .add_systems(PreUpdate, keys.after(InputSystems))
    .add_systems(Update, show);
    app.finish();
    app.cleanup();
    app.update();
    app
}

/// Moves the pointer to a point of the window and clicks there.
fn click_at(app: &mut App, position: Vec2) {
    let mut windows = app
        .world_mut()
        .query_filtered::<Entity, With<PrimaryWindow>>();
    let window = windows.single(app.world()).unwrap();
    let button = |state| MouseButtonInput {
        button: MouseButton::Left,
        state,
        window,
    };
    let moved = CursorMoved {
        window,
        position,
        delta: None,
    };
    for event in [
        WindowEvent::from(moved),
        button(ButtonState::Pressed).into(),
        button(ButtonState::Released).into(),
    ] {
        app.world_mut().write_message(event);
        app.update();
    }
    // What it asked for is done, and laid out.
    app.update();
    app.update();
}

/// The middle of the words `text` where they are shown.
fn find(app: &mut App, text: &str) -> Option<Vec2> {
    let mut texts = app.world_mut().query::<(
        &Text,
        &UiGlobalTransform,
        &InheritedVisibility,
        &ComputedNode,
    )>();
    texts
        .iter(app.world())
        .find(|(t, _, seen, node)| t.0 == text && seen.get() && node.size().min_element() > 0.0)
        .map(|(_, at, ..)| at.translation)
}

fn click_on(app: &mut App, text: &str) {
    let at = find(app, text).unwrap_or_else(|| panic!("{text} is not shown"));
    click_at(app, at);
}

#[test]
fn a_click_on_the_map_picks_the_ground_under_it_and_its_button_starts_there() {
    let mut app = app();
    app.world_mut().resource_mut::<FullMap>().asked = true;
    for _ in 0..3 {
        app.update();
    }
    let mut frames = app
        .world_mut()
        .query_filtered::<&UiGlobalTransform, With<Pins>>();
    let middle = frames.single(app.world()).unwrap().translation;
    // By South 4th Street, away from every pin.
    let wanted = DVec2::new(182.0, 100.0);
    let map = app.world().resource::<FullMap>();
    let at = map.project(Vec2::new(182.0, -100.0)) - Vec2::new(WIDTH, HEIGHT) / 2.0;
    click_at(&mut app, middle + at);
    let pin = app.world().resource::<FullMap>().pin;
    assert!(
        pin.is_some_and(|p| p.distance(wanted) < 1.0),
        "the click never reached the map: {pin:?}"
    );
    assert!(find(&mut app, "Starting here puts the car near S 4th St").is_some());

    click_on(&mut app, "Start from here");
    assert!(!app.world().resource::<FullMap>().open);
    assert!(app.world().resource::<Rescue>().busy());
}

#[test]
fn a_click_on_a_row_of_the_menu_takes_it() {
    let mut app = app();
    app.world_mut().resource_mut::<Menu>().open = true;
    for _ in 0..3 {
        app.update();
    }
    assert!(!app.world().resource::<Rescue>().busy());
    click_on(&mut app, "Get back on the road");
    assert!(!app.world().resource::<Menu>().open);
    assert!(app.world().resource::<Rescue>().busy());
}

#[test]
fn a_press_before_the_places_are_in_opens_the_map_once_they_are() {
    let mut app = app();
    let places = app.world_mut().resource_mut::<Nav>().places.take();
    let open = |app: &App| app.world().resource::<FullMap>().open;
    let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
    keys.press(KeyCode::KeyM);
    app.update();
    let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
    keys.release(KeyCode::KeyM);
    app.update();
    assert!(!open(&app));
    app.world_mut().resource_mut::<Nav>().places = places;
    app.update();
    assert!(open(&app));
}
