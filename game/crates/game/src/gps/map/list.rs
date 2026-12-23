//! The places listed beside the map, numbered, and their pins on it: the
//! landmarks nearest first, then the grounds and squares nearby. The up and
//! down keys or a click pick one, and at the foot is what can be done with
//! it.

use super::super::places::{Kind, Places};
use super::super::search::{font, key_cap, GREY, SELECTED};
use super::super::{LANDMARK, ROUTE};
use super::{dot, plane, Act, FullMap, PIN};
use crate::street_names::distance;
use bevy::{math::DVec2, picking::events::PointerClick, prelude::*};

/// The list's width, points.
const WIDTH: f32 = 420.0;
/// Landmarks, and grounds and squares nearby, listed at most.
const LANDMARKS: usize = 8;
const NEARBY: usize = 3;
/// The pin picked, against the others.
const PICKED: f32 = 1.35;
/// What is written on a pin or a gold button.
const INK: Color = Color::srgb(0.06, 0.06, 0.07);

#[derive(Component)]
pub(crate) struct Rows;

#[derive(Component)]
pub(crate) struct Foot;

/// The landmarks nearest `from`, then the grounds and squares nearby.
pub(super) fn listed(places: &Places, from: DVec2) -> Vec<usize> {
    let mut rows = places.landmarks(from);
    rows.truncate(LANDMARKS);
    // Grounds and squares: places to go for themselves.
    let others = places.nearby(from, usize::MAX);
    let others = others.into_iter().filter(|&k| {
        let place = &places.list[k];
        matches!(place.kind, Kind::Park | Kind::Plaza) && place.appeal() >= 0.0
    });
    rows.extend(others.take(NEARBY));
    rows
}

impl FullMap {
    /// Steps up or down the list, or back to it from a point clicked on.
    pub(super) fn step(&mut self, up: bool, down: bool) {
        if up {
            self.choose(self.pick.saturating_sub(1));
        }
        if down {
            self.choose((self.pick + 1).min(self.rows.len().saturating_sub(1)));
        }
    }

    /// Takes the keys that went down while open, Return, Space and closing,
    /// and the buttons: closes, with what to do with the place picked, if
    /// that can be done.
    pub(super) fn press(&mut self, [enter, space, close]: [bool; 3]) -> Option<Act> {
        let act = self.asks.take();
        let act = act.or(enter.then_some(Act::Drive));
        let act = act.or(space.then_some(Act::Start));
        let act = act.filter(|&act| self.can(act) && !close);
        self.open &= act.is_none() && !close;
        act
    }
}

/// The list's place beside the map, with what can be done at the foot.
pub(super) fn side(panel: &mut ChildSpawnerCommands) {
    let px = Val::Px;
    panel
        .spawn((
            Node {
                width: px(WIDTH),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::SpaceBetween,
                ..default()
            },
            BackgroundColor(Color::srgb(0.055, 0.06, 0.07)),
        ))
        .with_children(|side| {
            side.spawn((
                Rows,
                Node {
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::vertical(px(14.0)),
                    ..default()
                },
            ));
            side.spawn((
                Foot,
                Node {
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::axes(px(18.0), px(12.0)),
                    row_gap: px(7.0),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.3)),
            ));
        });
}

/// What can be done with the place picked, as buttons with their keys; where
/// the car would be put, which is only near the street named, as that may
/// turn out to have no room; and the other keys.
pub(super) fn foot(foot: &mut ChildSpawnerCommands, map: &FullMap) {
    let px = Val::Px;
    for (act, key, what, fill, ink) in [
        (Act::Drive, "RETURN", "Drive there", LANDMARK, INK),
        (Act::Start, "SPACE", "Start from here", ROUTE, Color::WHITE),
    ] {
        let (fill, ink) = if map.can(act) {
            (fill, ink)
        } else {
            (Color::WHITE.with_alpha(0.06), GREY.with_alpha(0.5))
        };
        foot.spawn((
            Node {
                height: px(40.0),
                padding: UiRect::horizontal(px(14.0)),
                align_items: AlignItems::Center,
                border_radius: BorderRadius::all(px(8.0)),
                ..default()
            },
            BackgroundColor(fill),
            children![
                (
                    Text::new(key),
                    font(13.0, true),
                    TextColor(ink),
                    Node {
                        width: px(76.0),
                        ..default()
                    }
                ),
                (Text::new(what), font(20.0, true), TextColor(ink))
            ],
        ))
        .observe(move |_: On<PointerClick>, mut map: ResMut<FullMap>| map.asks = Some(act));
    }
    let line = map.street().map_or("No road near here".into(), |street| {
        format!("Starting here puts the car near {street}")
    });
    foot.spawn((Text::new(line), font(15.0, false), TextColor(Color::WHITE)));
    foot.spawn(Node {
        flex_wrap: FlexWrap::Wrap,
        column_gap: px(14.0),
        row_gap: px(6.0),
        ..default()
    })
    .with_children(|hints| {
        key_cap(hints, "UP  DOWN", "choose");
        key_cap(hints, "CLICK", "anywhere");
        key_cap(hints, "SCROLL", "zoom");
        key_cap(hints, "M", "close");
    });
}

/// Where the pin of row `i` stands on the map plane, and in the frame.
fn stands(map: &FullMap, places: &Places, from: DVec2, i: usize) -> Vec2 {
    plane(places.list[map.rows[i]].nearest(from).0)
}

fn pinned(map: &FullMap, places: &Places, from: DVec2, i: usize) -> Vec2 {
    map.project(stands(map, places, from, i))
}

/// The row whose pin is at a point of the frame, the last listed first.
pub(super) fn row_at(map: &FullMap, places: &Places, from: DVec2, at: Vec2) -> Option<usize> {
    let hit = |&i: &usize| pinned(map, places, from, i).distance(at) < PIN * PICKED / 2.0;
    (0..map.rows.len()).rev().find(hit)
}

/// A numbered pin for each place listed, the one picked larger and named.
/// The map takes their clicks (see `row_at`).
pub(super) fn pins(pins: &mut ChildSpawnerCommands, map: &FullMap, places: &Places, from: DVec2) {
    for (i, &k) in map.rows.iter().enumerate() {
        let place = &places.list[k];
        let on = stands(map, places, from, i);
        let picked = i == map.pick && map.pin.is_none();
        let size = if picked { PIN * PICKED } else { PIN };
        let ring = if picked {
            Color::WHITE
        } else {
            Color::srgb(0.05, 0.05, 0.06)
        };
        let mut pin = pins.spawn(dot(map, on, size, color_of(place.kind), ring));
        pin.with_child((
            Pickable::IGNORE,
            Text::new((i + 1).to_string()),
            font(if picked { 19.0 } else { 15.0 }, true),
            TextColor(INK),
        ));
        if picked {
            // Its name over the other pins.
            pin.insert(ZIndex(1))
                .with_child(label(map.project(on), size, &place.name));
        }
    }
}

/// The name of a pin `size` points across at `at` in the frame, beside it:
/// on its left where the frame ends soon on its right.
fn label(at: Vec2, size: f32, name: &str) -> impl Bundle {
    let px = Val::Px;
    let (left, right) = if at.x < super::WIDTH * 0.7 {
        (px(size + 6.0), Val::Auto)
    } else {
        (Val::Auto, px(size + 6.0))
    };
    (
        Pickable::IGNORE,
        Node {
            position_type: PositionType::Absolute,
            left,
            right,
            padding: UiRect::axes(px(8.0), px(3.0)),
            border_radius: BorderRadius::all(px(5.0)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.03, 0.035, 0.045, 0.9)),
        children![(
            Pickable::IGNORE,
            Text::new(name),
            font(18.0, true),
            TextColor(Color::WHITE),
            TextLayout::no_wrap(),
        )],
    )
}

/// The pin for a point clicked on: on the road by it, or where no road is
/// near, on the point itself.
pub(super) fn pin(pins: &mut ChildSpawnerCommands, map: &FullMap) {
    let Some(pin) = map.pin else {
        return;
    };
    let on = plane(map.road.as_ref().map_or(pin, |(_, on)| *on));
    let size = PIN * 1.2;
    let street = map.street();
    // White, as the car's own mark is blue.
    let ring = if street.is_some() { ROUTE } else { GREY };
    let name = street.as_deref().unwrap_or("No road near here");
    pins.spawn(dot(map, on, size, Color::WHITE, ring))
        .with_child(label(map.project(on), size, name));
}

/// The list: where the car is bound, if anywhere, and the places, grouped.
pub(super) fn rows(
    list: &mut ChildSpawnerCommands,
    map: &FullMap,
    places: &Places,
    from: DVec2,
    to: Option<&str>,
) {
    let px = Val::Px;
    list.spawn((
        Text::new("Where to?"),
        font(28.0, true),
        TextColor(Color::WHITE),
        Node {
            margin: UiRect::new(px(20.0), px(20.0), px(4.0), px(6.0)),
            ..default()
        },
    ));
    if let Some(to) = to {
        list.spawn((
            Text::new(format!("Now driving to {to}")),
            font(15.0, false),
            TextColor(GREY),
            Node {
                margin: UiRect::new(px(20.0), px(20.0), px(0.0), px(6.0)),
                ..default()
            },
        ));
    }
    let mut heading = None;
    for (i, &k) in map.rows.iter().enumerate() {
        let place = &places.list[k];
        let group = if place.kind == Kind::Landmark {
            "Landmarks"
        } else {
            "Nearby"
        };
        if heading != Some(group) {
            heading = Some(group);
            list.spawn((
                Text::new(group.to_uppercase()),
                font(12.0, true),
                TextColor(LANDMARK),
                Node {
                    margin: UiRect::new(px(20.0), px(20.0), px(10.0), px(2.0)),
                    ..default()
                },
            ));
        }
        let picked = i == map.pick && map.pin.is_none();
        list.spawn((
            Node {
                height: px(46.0),
                padding: UiRect::horizontal(px(14.0)),
                margin: UiRect::horizontal(px(6.0)),
                align_items: AlignItems::Center,
                column_gap: px(12.0),
                border_radius: BorderRadius::all(px(8.0)),
                ..default()
            },
            BackgroundColor(if picked { SELECTED } else { Color::NONE }),
        ))
        .observe(move |_: On<PointerClick>, mut map: ResMut<FullMap>| map.choose(i))
        .with_children(|row| {
            row.spawn((
                Node {
                    width: px(26.0),
                    height: px(26.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border_radius: BorderRadius::all(px(13.0)),
                    ..default()
                },
                BackgroundColor(color_of(place.kind)),
                children![(
                    Text::new((i + 1).to_string()),
                    font(15.0, true),
                    TextColor(INK),
                )],
            ));
            row.spawn((
                Text::new(place.name.clone()),
                font(18.0, true),
                TextColor(Color::WHITE),
                TextLayout::no_wrap(),
                Node {
                    flex_grow: 1.0,
                    min_width: px(0.0),
                    overflow: Overflow::clip(),
                    ..default()
                },
            ));
            row.spawn((
                Text::new(distance(place.nearest(from).1)),
                font(16.0, false),
                TextColor(GREY),
                TextLayout::no_wrap(),
                Node {
                    flex_shrink: 0.0,
                    ..default()
                },
            ));
        });
    }
}

/// A pin's color: the landmarks' gold, or pale for other places.
fn color_of(kind: Kind) -> Color {
    if kind == Kind::Landmark {
        LANDMARK
    } else {
        Color::srgb(0.75, 0.8, 0.86)
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::places::tests::named_city;
    use super::*;

    #[test]
    fn lists_landmarks_then_grounds_and_picks_with_the_keys() {
        let (graph, tiles) = named_city();
        let museum = ("Children's Discovery Museum", DVec2::ZERO);
        let places = Places::build(&graph, &[], tiles, &[museum]);
        let mut map = FullMap::default();
        let from = DVec2::new(300.0, 300.0);
        let car = Vec2::new(300.0, -300.0);
        map.open(&places, Rect::EMPTY, from, car, None);
        let names: Vec<&str> = map
            .rows
            .iter()
            .map(|&k| places.list[k].name.as_str())
            .collect();
        assert_eq!(names, [museum.0, "Plaza de César Chávez", "St. James Park"]);

        // Down past the last and up once: the second place.
        for _ in 0..3 {
            map.step(false, true);
        }
        assert_eq!(map.pick, 2, "stops at the last");
        map.step(true, false);
        let second = places.list[map.rows[1]].nearest(from).0;
        assert_eq!(map.picked(&places, from), Some(second));
        // Its pin is where a click finds it, and nothing is beside it.
        let at = pinned(&map, &places, from, 1);
        assert_eq!(row_at(&map, &places, from, at + 10.0), Some(1));
        assert_eq!(row_at(&map, &places, from, at + 20.0), None);
    }

    #[test]
    fn drives_or_starts_only_where_a_road_is_near() {
        let press = |map: &mut FullMap, key: usize| {
            map.open = true;
            let mut keys = [false; 3];
            keys[key] = true;
            (map.press(keys), map.open)
        };
        // Nothing listed and nothing picked: nothing to do.
        let mut map = FullMap::default();
        assert_eq!(press(&mut map, 0), (None, true));
        // With no road near it, the car can set out for a place listed, but
        // not start there; a point clicked on allows neither.
        map.rows = vec![0, 1];
        assert_eq!(press(&mut map, 0), (Some(Act::Drive), false));
        assert_eq!(press(&mut map, 1), (None, true));
        map.pin = Some(DVec2::new(9.0, 9.0));
        assert_eq!(press(&mut map, 0), (None, true));
        assert_eq!(press(&mut map, 1), (None, true));
        // By a road, both, and by a button as well as its key.
        map.road = Some(("North 1st Street".into(), DVec2::ZERO));
        assert_eq!(press(&mut map, 0), (Some(Act::Drive), false));
        assert_eq!(press(&mut map, 1), (Some(Act::Start), false));
        (map.asks, map.open) = (Some(Act::Start), true);
        assert_eq!(map.press([false; 3]), Some(Act::Start));
        // Closing does nothing, and the keys go back to the list.
        assert_eq!(press(&mut map, 2), (None, false));
        map.step(false, true);
        assert_eq!((map.pick, map.pin), (1, None));
    }
}
