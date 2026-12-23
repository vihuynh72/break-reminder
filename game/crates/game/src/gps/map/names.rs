//! The names on the map: cities and freeways on a map of a whole region, the
//! big streets' further in, and the neighborhoods' where there is room. They
//! move with the map, and are chosen again when it shows something else.

use super::super::places::{Kind, Place, Places};
use super::super::search::font;
use super::{plane, FullMap, Names, Nav, Stands, HEIGHT, WIDTH};
use crate::minimap::{
    roads::{Filed, Shield},
    sign, SHIELD,
};
use bevy::prelude::*;
use pitstop_core::geo::to_local;

/// Streets at least this well known are named on a map of up to so many
/// meters from top to bottom.
const STREETS: [(f32, f32); 2] = [(9_000.0, 0.45), (16_000.0, 0.6)];
/// Neighborhoods are named on a map of up to so many meters, and cities on
/// one of more.
const HOODS: f32 = 9_000.0;
const CITIES_FROM: f32 = 10_000.0;
/// A city's name stands this far above its middle, where the car or a pin may
/// be, points.
const ABOVE: f32 = 26.0;
/// The numbers of one freeway stand this far apart on the map, points.
const APART: f32 = 190.0;
/// Names are chosen this far past the frame, against its size, and again
/// once the map has moved or zoomed by these shares.
const PAST: f32 = 0.25;
const MOVED: f32 = 0.15;
const ZOOMED: f32 = 1.12;

/// Where the cities of the South Bay and round it have their middles:
/// latitude and longitude.
const CITIES: [(&str, f64, f64); 15] = [
    ("San José", 37.3361, -121.8906),
    ("Santa Clara", 37.3541, -121.9552),
    ("Sunnyvale", 37.3688, -122.0363),
    ("Mountain View", 37.3861, -122.0839),
    ("Palo Alto", 37.4419, -122.1430),
    ("Los Altos", 37.3852, -122.1141),
    ("Cupertino", 37.3230, -122.0322),
    ("Campbell", 37.2872, -121.9500),
    ("Saratoga", 37.2638, -122.0230),
    ("Los Gatos", 37.2358, -121.9624),
    ("Milpitas", 37.4323, -121.8996),
    ("Fremont", 37.5485, -121.9886),
    ("Newark", 37.5297, -122.0402),
    ("Menlo Park", 37.4530, -122.1817),
    ("Morgan Hill", 37.1305, -121.6544),
];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Of {
    City,
    Freeway(Color),
    Street,
    Hood,
}

/// A name and what it is the name of.
#[derive(Component, Clone, Debug, PartialEq)]
pub(in crate::gps) struct Named(Of, String);

/// The names for the map as it is, and where each stands on the map plane,
/// the most important first, as many as fit apart.
fn choose(map: &FullMap, places: &Places, shields: &[Shield]) -> Vec<(Named, Vec2)> {
    let mut names: Vec<(Named, Vec2)> = Vec::new();
    let mut taken: Vec<Rect> = Vec::new();
    let frame = Rect::from_corners(Vec2::ZERO, Vec2::new(WIDTH, HEIGHT));
    let past = frame.inflate(WIDTH.min(HEIGHT) * PAST);
    let mut fit = |of: Of, name: &str, on: Vec2, half: Vec2| {
        let up = if of == Of::City { ABOVE } else { 0.0 };
        let rect = Rect::from_center_half_size(map.project(on) - Vec2::Y * up, half);
        let fits = taken.iter().all(|r| r.intersect(rect).is_empty());
        if fits {
            taken.push(rect);
            names.push((Named(of, name.to_string()), on));
        }
    };
    // About the width of a name for each letter, and its height.
    let size = |name: &str, letter: f32, half: f32| {
        Vec2::new(name.chars().count() as f32 * letter + 6.0, half)
    };

    if map.span > CITIES_FROM {
        for (name, lat, lon) in CITIES {
            let on = plane(to_local(lat, lon));
            if map.area.contains(on) && past.contains(map.project(on)) {
                fit(Of::City, name, on, size(name, 5.8, 15.0));
            }
        }
    }
    let mut numbers: Vec<(&str, Vec2)> = Vec::new();
    for s in shields {
        let at = map.project(s.at);
        let near = |(n, p): &(&str, Vec2)| *n == s.number && p.distance(at) < APART;
        if past.contains(at) && !numbers.iter().any(near) {
            numbers.push((&s.number, at));
            fit(Of::Freeway(s.color), &s.number, s.at, SHIELD / 2.0 + 3.0);
        }
    }
    let known = STREETS.iter().find(|(span, _)| map.span <= *span);
    if let Some((_, fame)) = known {
        let big = |p: &&Place| p.kind == Kind::Street && p.fame >= *fame;
        let mut streets: Vec<_> = places.list.iter().filter(big).collect();
        streets.sort_by(|a, b| b.fame.total_cmp(&a.fame));
        for street in streets {
            // In the middle of the stretch in view, else of that just past.
            let on = [frame, past].iter().find_map(|view| {
                let points = street.points.iter().map(|&p| plane(p));
                let seen: Vec<Vec2> = points.filter(|&p| view.contains(map.project(p))).collect();
                let middle = seen.iter().sum::<Vec2>() / seen.len().max(1) as f32;
                let near = |a: &Vec2, b: &Vec2| a.distance(middle).total_cmp(&b.distance(middle));
                seen.into_iter().min_by(near)
            });
            if let Some(on) = on {
                fit(Of::Street, &street.name, on, size(&street.name, 3.4, 10.0));
            }
        }
    }
    if map.span <= HOODS {
        // None past the last street.
        for hood in places.list.iter().filter(|p| p.kind == Kind::Neighborhood) {
            let on = plane(hood.points[0]);
            if map.area.contains(on) && past.contains(map.project(on)) {
                fit(Of::Hood, &hood.name, on, size(&hood.name, 4.4, 9.0));
            }
        }
    }
    names
}

/// Puts up the names while the map is open, keeping those that stay.
pub(in crate::gps) fn show(
    mut commands: Commands,
    map: Res<FullMap>,
    nav: Res<Nav>,
    roads: Res<Filed>,
    all: Single<Entity, With<Names>>,
    mut up: Query<(Entity, &Named, &mut Stands)>,
    mut chosen: Local<Option<(Vec2, f32, bool)>>,
) {
    if !map.open {
        return;
    }
    let now = (map.middle, map.span, nav.places.is_some());
    let still = chosen.is_some_and(|(middle, span, known)| {
        let by = (span / map.span).max(map.span / span);
        known == now.2 && by < ZOOMED && middle.distance(map.middle) < MOVED * span
    });
    if still {
        return;
    }
    *chosen = Some(now);
    let places = nav.places.clone().unwrap_or_default();
    let mut names = choose(&map, &places, roads.shields());
    for (entity, named, mut stands) in &mut up {
        // Of a freeway's many numbers, the one that stood there.
        let same = |(n, on): &(Named, Vec2)| {
            n == named && (!matches!(n.0, Of::Freeway(_)) || *on == stands.0)
        };
        match names.iter().position(same) {
            Some(k) => stands.0 = names.swap_remove(k).1,
            None => commands.entity(entity).despawn(),
        }
    }
    commands.entity(*all).with_children(|all| {
        for (named, on) in names {
            let mut name = all.spawn((
                Pickable::IGNORE,
                Stands(on),
                map.place(on),
                // Its middle on the point: a box of no size there.
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::ZERO,
                    height: Val::ZERO,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
            ));
            let Named(of, text) = &named;
            let (letters, color, ground) = match of {
                Of::City => (21.0, Color::WHITE, 0.88),
                Of::Street => (13.0, Color::srgb(0.85, 0.87, 0.9), 0.8),
                Of::Hood => (14.0, Color::srgba(0.8, 0.82, 0.9, 0.5), 0.0),
                Of::Freeway(color) => {
                    name.with_child(sign(text, *color, PositionType::Relative));
                    name.insert(named);
                    continue;
                }
            };
            let up = if *of == Of::City { ABOVE } else { 0.0 };
            let text = if *of == Of::Hood {
                text.to_uppercase()
            } else {
                text.clone()
            };
            name.with_child((
                Pickable::IGNORE,
                Node {
                    padding: UiRect::axes(Val::Px(5.0), Val::Px(1.0)),
                    // Kept in its middle, so moved up by half of this.
                    margin: UiRect::bottom(Val::Px(2.0 * up)),
                    border_radius: BorderRadius::all(Val::Px(4.0)),
                    flex_shrink: 0.0,
                    ..default()
                },
                BackgroundColor(Color::srgba(0.07, 0.08, 0.09, ground)),
                children![(
                    Pickable::IGNORE,
                    Text::new(text),
                    font(letters, true),
                    TextColor(color),
                    TextLayout::no_wrap(),
                )],
            ));
            name.insert(named);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::super::super::places::tests::named_city;
    use super::*;
    use pitstop_map::graph::RoadClass;

    #[test]
    fn cities_and_freeways_from_far_out_and_streets_from_near_by() {
        let (mut graph, tiles) = named_city();
        for s in graph
            .segments
            .iter_mut()
            .filter(|s| s.name.starts_with("East"))
        {
            s.class = RoadClass::Arterial;
        }
        let places = Places::build(&graph, &[], tiles, &[]);
        let shields: Vec<Shield> = (0..40)
            .map(|k| Shield {
                number: "101".into(),
                color: Color::WHITE,
                at: Vec2::new(0.0, k as f32 * 700.0),
            })
            .collect();
        let named = |span: f32| {
            let map = FullMap {
                span,
                area: Rect::from_center_half_size(Vec2::ZERO, Vec2::splat(30_000.0)),
                ..default()
            };
            let names = choose(&map, &places, &shields);
            for (k, a) in names.iter().enumerate() {
                for b in &names[k + 1..] {
                    assert!(map.project(a.1).distance(map.project(b.1)) > 15.0);
                }
            }
            let of = |of: fn(&Of) -> bool| names.iter().filter(|(n, _)| of(&n.0)).count();
            // Never a small street's.
            let small =
                |(Named(of, name), _): &(Named, Vec2)| *of == Of::Street && !name.starts_with("E ");
            assert!(!names.iter().any(small));
            [
                of(|of| *of == Of::City),
                of(|of| matches!(of, Of::Freeway(_))),
                of(|of| *of == Of::Street),
            ]
        };
        let [cities, numbers, streets] = named(40_000.0);
        assert!(cities > 8 && (1..5).contains(&numbers) && streets == 0);
        let [cities, numbers, streets] = named(1_600.0);
        assert!(cities == 0 && numbers > 0 && streets > 1);
    }
}
