//! The places listed beside the map, numbered, and their pins on it: the
//! landmarks nearest first, then the grounds and squares nearby. The up and
//! down keys pick one and Return sets out for it.

use super::super::places::{Kind, Places};
use super::super::search::{font, key_cap, GREY, SELECTED};
use super::super::LANDMARK;
use super::{dot, FullMap, PIN};
use crate::street_names::distance;
use bevy::{math::DVec2, prelude::*};

/// The list's width, points.
const WIDTH: f32 = 420.0;
/// Landmarks, and grounds and squares nearby, listed at most.
const LANDMARKS: usize = 8;
const NEARBY: usize = 3;

#[derive(Component)]
pub(crate) struct Rows;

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
    /// Takes the keys that went down while open, up, down, Return and
    /// closing: picks a place, or closes on the one picked with Return.
    pub(super) fn press(&mut self, [up, down, enter, close]: [bool; 4]) -> Option<usize> {
        if up {
            self.pick = self.pick.saturating_sub(1);
        }
        if down {
            self.pick = (self.pick + 1).min(self.rows.len().saturating_sub(1));
        }
        self.open &= !(enter || close);
        self.rows.get(self.pick).copied().filter(|_| enter)
    }
}

/// The list's place beside the map, with its keys at the foot.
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
                Node {
                    padding: UiRect::axes(px(18.0), px(12.0)),
                    flex_wrap: FlexWrap::Wrap,
                    column_gap: px(18.0),
                    row_gap: px(8.0),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.3)),
            ))
            .with_children(|hints| {
                key_cap(hints, "UP  DOWN", "choose");
                key_cap(hints, "RETURN", "go");
                key_cap(hints, "M", "close");
            });
        });
}

/// A numbered pin for each place listed, the one picked larger and named.
pub(super) fn pins(pins: &mut ChildSpawnerCommands, map: &FullMap, places: &Places, from: DVec2) {
    let px = Val::Px;
    for (i, &k) in map.rows.iter().enumerate() {
        let place = &places.list[k];
        let p = place.nearest(from).0;
        let at = map.project(Vec2::new(p.x as f32, -p.y as f32));
        let picked = i == map.pick;
        let size = if picked { PIN * 1.35 } else { PIN };
        let ring = if picked {
            Color::WHITE
        } else {
            Color::srgb(0.05, 0.05, 0.06)
        };
        let mut pin = pins.spawn(dot(at, size, color_of(place.kind), ring));
        pin.with_child((
            Text::new((i + 1).to_string()),
            font(if picked { 19.0 } else { 15.0 }, true),
            TextColor(Color::srgb(0.06, 0.06, 0.07)),
        ));
        if picked {
            pin.with_child((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(size + 6.0),
                    padding: UiRect::axes(px(8.0), px(3.0)),
                    border_radius: BorderRadius::all(px(5.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.03, 0.035, 0.045, 0.9)),
                children![(
                    Text::new(place.name.clone()),
                    font(18.0, true),
                    TextColor(Color::WHITE),
                    TextLayout::no_wrap(),
                )],
            ));
        }
    }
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
        let picked = i == map.pick;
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
                    TextColor(Color::srgb(0.06, 0.06, 0.07)),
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
        map.open(&places, from, Vec2::new(300.0, -300.0), None);
        let names: Vec<&str> = map
            .rows
            .iter()
            .map(|&k| places.list[k].name.as_str())
            .collect();
        assert_eq!(names, [museum.0, "Plaza de César Chávez", "St. James Park"]);

        // Down past the last, up once and Return: the second place, and
        // closed.
        let no = [false; 4];
        let key = |k: usize| {
            let mut keys = no;
            keys[k] = true;
            keys
        };
        assert_eq!(map.press(key(1)), None);
        assert_eq!(map.press(key(1)), None);
        assert_eq!(map.press(key(1)), None);
        assert_eq!(map.pick, 2, "stops at the last");
        assert_eq!(map.press(key(0)), None);
        assert!(map.open);
        assert_eq!(map.press(key(2)), Some(map.rows[1]));
        assert!(!map.open);
        // Closing chooses nothing.
        map.open = true;
        assert_eq!(map.press(key(3)), None);
        assert!(!map.open);
    }
}
