//! The places listed beside the map, numbered, and their pins on it, in
//! three groups: those near the car, those a drive as long as the break
//! away, and the towns. The up and down keys or a click pick one, and at the
//! foot is what can be done with it.

use super::super::guide::minutes;
use super::super::places::{freeway, Kind, Place, Places, Target};
use super::super::search::{font, key_cap, GREY, SELECTED};
use super::super::{closest, BESIDE, BY, LANDMARK, ROUTE};
use super::{dot, plane, Act, FullMap, PIN};
use crate::route::{self, Ways};
use crate::street_names::distance;
use bevy::{math::DVec2, picking::events::PointerClick, prelude::*};
use pitstop_map::graph::{LaneId, RoadGraph};

/// The list's width, points.
const WIDTH: f32 = 420.0;
/// Landmarks, and grounds and squares, listed near the car at most, and how
/// near they lie, m.
const NEAR: f64 = 1_000.0;
const LANDMARKS: usize = 3;
const GROUNDS: usize = 2;
/// Places a break's drive away listed at most, how far apart, m, and how well
/// known at least. Lying this much further, m, makes up for any fame.
const FITTING: usize = 3;
const APART: f64 = 1_000.0;
const KNOWN: f32 = 0.6;
const FURTHER: f64 = 4_000.0;
/// A row's height, points.
const ROW: f32 = 34.0;
/// What stands over each group, and the last of them.
const GROUPS: [&str; 3] = ["NEAR HERE", "FITS YOUR BREAK", "TOWNS"];
const TOWNS: usize = 2;
/// The pin picked, against the others.
const PICKED: f32 = 1.35;
/// What is written on a pin or a gold button.
const INK: Color = Color::srgb(0.06, 0.06, 0.07);

#[derive(Component)]
pub(crate) struct Rows;

#[derive(Component)]
pub(crate) struct Foot;

/// The best known landmarks near `from`, then the best known grounds and
/// squares, each the nearest first.
pub(super) fn near(places: &Places, from: DVec2) -> Vec<usize> {
    let near = |k: &usize| places.list[*k].nearest(from).1 < NEAR;
    let landmarks = places.landmarks(from).into_iter().filter(near);
    // Grounds and squares: places to go for themselves.
    let grounds = places.nearby(from, usize::MAX).into_iter().filter(near);
    let grounds = grounds.filter(|&k| {
        let place = &places.list[k];
        matches!(place.kind, Kind::Park | Kind::Plaza) && place.appeal() >= 0.0
    });
    let best = |nearest: Vec<usize>, most: usize| {
        let mut best = nearest.clone();
        best.sort_by(|&a, &b| places.list[b].fame.total_cmp(&places.list[a].fame));
        best.truncate(most);
        nearest.into_iter().filter(move |k| best.contains(k))
    };
    let landmarks = best(landmarks.collect(), LANDMARKS);
    landmarks.chain(best(grounds.collect(), GROUNDS)).collect()
}

/// How long the drives from the car to the places take.
pub(super) struct Drives<'a> {
    places: &'a Places,
    graph: &'a RoadGraph,
    ways: &'a Ways,
    /// Seconds to the start of each way.
    times: Vec<f64>,
}

impl<'a> Drives<'a> {
    /// From `start`, a lane and meters along it, if the car is by one.
    pub fn new(
        places: &'a Places,
        (graph, ways): (&'a RoadGraph, &'a Ways),
        start: Option<(LaneId, f32)>,
    ) -> Self {
        let times = start.map(|(lane, along)| route::reach(graph, ways, (lane, along.into())));
        Self {
            places,
            graph,
            ways,
            times: times.unwrap_or_else(|| vec![f64::INFINITY; ways.list.len()]),
        }
    }

    /// Seconds to place `k`, by the first of the streets beside it.
    pub fn to(&self, k: usize) -> Option<f64> {
        let Target::Point(at) = self.places.list[k].target else {
            return None;
        };
        let lanes = self.graph.lanes_near(at - BY, at + BY).into_iter();
        // Each street by one of its lanes: how far from the place, and when.
        let by = lanes.filter_map(|l| {
            let w = self.ways.of_lane[l as usize]? as usize;
            let way = &self.ways.list[w];
            let class = self.graph.segments[way.segment as usize].class;
            if way.lanes[0] != l || freeway(class) {
                return None;
            }
            let (along, far, _) = closest(&self.graph.lanes[l as usize].path, at);
            Some((far, self.times[w] + along / way.speed))
        });
        let by: Vec<_> = by.collect();
        let near = by.iter().map(|b| b.0).fold(BY, f64::min) + BESIDE;
        let first = by.iter().filter(|b| b.0 < near).map(|b| b.1);
        first.reduce(f64::min).filter(|t| t.is_finite())
    }

    /// Places not near `from` that a drive of between half of `most` seconds
    /// and all of them leads to, and the seconds it takes: the best worth
    /// going to, the nearest first.
    pub fn fitting(&self, from: DVec2, most: f64) -> Vec<(usize, f64)> {
        let list = &self.places.list;
        // The better known, and of those as well known the further: more road
        // and fewer lights for the same time.
        let worth = |p: &Place| f64::from(p.fame) + p.nearest(from).1 / FURTHER;
        let kinds = [Kind::Landmark, Kind::Park, Kind::Plaza];
        let mut worth: Vec<(f64, usize)> = (list.iter().enumerate())
            .filter(|(_, p)| kinds.contains(&p.kind) && p.appeal() >= 0.0 && p.fame >= KNOWN)
            .filter(|(_, p)| p.nearest(from).1 >= NEAR)
            .map(|(k, p)| (worth(p), k))
            .collect();
        worth.sort_by(|a, b| b.0.total_cmp(&a.0));
        let mut out: Vec<(usize, f64)> = Vec::new();
        for (_, k) in worth {
            let apart = |o: &(usize, f64)| list[k].nearest(list[o.0].points[0]).1 > APART;
            if out.len() < FITTING && out.iter().all(apart) {
                let takes = self.to(k).filter(|t| (most / 2.0..most).contains(t));
                out.extend(takes.map(|t| (k, t)));
            }
        }
        out.sort_by(|a, b| a.1.total_cmp(&b.1));
        out
    }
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
        let act = act.or(enter.then_some(self.main()));
        let act = act.or(space.then_some(self.main().other()));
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

/// What can be done with the place picked, as buttons with their keys, the
/// one that fits the time left first, and the minutes each takes or leaves;
/// where the car would be put, which is only near the street named, as that
/// may turn out to have no room; and the other keys.
pub(super) fn foot(foot: &mut ChildSpawnerCommands, map: &FullMap) {
    let px = Val::Px;
    let (main, drive) = (map.main(), map.drive());
    for (act, key, fill, ink) in [
        (main, "RETURN", LANDMARK, INK),
        (main.other(), "SPACE", ROUTE, Color::WHITE),
    ] {
        let (what, time) = match act {
            Act::Drive => ("Drive there", drive.map(minutes)),
            Act::Start => ("Start from here", drive.map(|_| left(map.left))),
        };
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
                (
                    Text::new(what),
                    font(20.0, true),
                    TextColor(ink),
                    Node {
                        flex_grow: 1.0,
                        ..default()
                    }
                ),
                (
                    Text::new(time.unwrap_or_default()),
                    font(16.0, true),
                    TextColor(ink)
                )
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

/// The time there is to drive about, as a button says it.
fn left(seconds: f64) -> String {
    format!("{} to drive", minutes(seconds))
}

/// Where the pin of row `i` stands on the map plane, and in the frame.
fn stands(map: &FullMap, places: &Places, from: DVec2, i: usize) -> Vec2 {
    plane(places.list[map.rows[i]].nearest(from).0)
}

fn pinned(map: &FullMap, places: &Places, from: DVec2, i: usize) -> Vec2 {
    map.project(stands(map, places, from, i))
}

/// Whether row `i` has a pin: on the map of the towns only they do, as the
/// rest would lie in a heap on the car.
fn has_pin(map: &FullMap, i: usize) -> bool {
    map.framed < TOWNS || map.group(i) == TOWNS
}

/// The row whose pin is at a point of the frame, the last listed first.
pub(super) fn row_at(map: &FullMap, places: &Places, from: DVec2, at: Vec2) -> Option<usize> {
    let near = |i: usize| pinned(map, places, from, i).distance(at) < PIN * PICKED / 2.0;
    let hit = |&i: &usize| has_pin(map, i) && near(i);
    (0..map.rows.len()).rev().find(hit)
}

/// A numbered pin for each place listed, the one picked larger and named.
/// The map takes their clicks (see `row_at`).
pub(super) fn pins(pins: &mut ChildSpawnerCommands, map: &FullMap, places: &Places, from: DVec2) {
    for (i, &k) in map.rows.iter().enumerate().filter(|r| has_pin(map, r.0)) {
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
            // Over the other pins, and named, as the map itself names the towns.
            pin.insert(ZIndex(1));
            if place.kind != Kind::Town {
                pin.with_child(label(map.project(on), size, &place.name));
            }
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
        let group = map.group(i);
        if heading != Some(group) {
            heading = Some(group);
            list.spawn((
                Text::new(GROUPS[group]),
                font(12.0, true),
                TextColor(LANDMARK),
                Node {
                    margin: UiRect::new(px(20.0), px(20.0), px(9.0), px(2.0)),
                    ..default()
                },
            ));
        }
        // How long the drive takes, or for a place near by how far it is.
        let far = map.takes.get(&k).map(|&t| minutes(t));
        let far = far.unwrap_or_else(|| distance(place.nearest(from).1));
        let picked = i == map.pick && map.pin.is_none();
        list.spawn((
            Node {
                height: px(ROW),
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
                    width: px(24.0),
                    height: px(24.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border_radius: BorderRadius::all(px(12.0)),
                    ..default()
                },
                BackgroundColor(color_of(place.kind)),
                children![(
                    Text::new((i + 1).to_string()),
                    font(14.0, true),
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
                Text::new(far),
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
    use super::super::super::places::{self, tests::named_city};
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

    #[test]
    fn return_starts_at_a_place_further_than_the_time_left() {
        let mut map = FullMap {
            rows: vec![0, 1],
            takes: [(0, 1_260.0), (1, 200.0)].into(),
            left: 300.0,
            road: Some(("North 1st Street".into(), DVec2::ZERO)),
            ..default()
        };
        let (enter, space) = ([true, false, false], [false, true, false]);
        assert_eq!(map.press(enter), Some(Act::Start));
        assert_eq!(map.press(space), Some(Act::Drive));
        // One the time is enough for is driven to, and so is one the car
        // cannot be put near.
        map.choose(1);
        assert_eq!(map.press(enter), Some(Act::Drive));
        (map.pick, map.road) = (0, None);
        assert_eq!(map.press(enter), Some(Act::Drive));
        assert_eq!(left(map.left), "5 min to drive");
    }

    #[test]
    fn groups_what_is_near_what_fits_the_break_and_the_towns() {
        let (mut graph, tiles) = named_city();
        let tower = ("Tower Hall", DVec2::new(180.0, -180.0));
        let mut places = Places::build(&graph, &[], tiles, &[tower]);
        // A road by Los Gatos and none by any other town.
        let mut far = graph.nodes[0].clone();
        let (_, lat, lon) = places::TOWNS
            .into_iter()
            .find(|t| t.0 == "Los Gatos")
            .unwrap();
        let at = pitstop_core::geo::to_local(lat, lon);
        (far.pos.x, far.pos.z) = (at.x, at.y);
        graph.nodes.push(far);
        places.add_towns(&graph);
        let name = |k: &usize| places.list[*k].name.as_str();
        let ways = Ways::new(&graph);
        let start = Some((ways.list[0].lanes[0], 0.0));
        let drives = Drives::new(&places, (&graph, &ways), start);
        // The parks lie within a kilometer, and Tower Hall a little past it.
        let from = DVec2::new(-900.0, 0.0);
        let listed = near(&places, from);
        assert!(!listed.is_empty() && listed.iter().all(|k| name(k) != "Tower Hall"));
        // Tower Hall fits a break it takes most of, and no shorter or much
        // longer one.
        let fits = |most: f64| {
            let fitting = drives.fitting(from, most);
            fitting.into_iter().find(|d| name(&d.0) == "Tower Hall")
        };
        let most = (10..200)
            .map(f64::from)
            .find(|&m| fits(m).is_some())
            .unwrap();
        let (_, takes) = fits(most).unwrap();
        assert!((most - 1.0..most).contains(&takes), "{takes}");
        assert!(fits(2.0 * takes + 1.0).is_none());

        let mut map = FullMap::default();
        let car = plane(from);
        map.open(&places, Rect::EMPTY, from, car, None);
        map.time(&drives, from, most);
        let groups: Vec<usize> = (0..map.rows.len()).map(|i| map.group(i)).collect();
        assert!(groups.is_sorted() && groups.contains(&0) && groups.contains(&1));
        assert_eq!(groups.last(), Some(&2));
        assert_eq!(name(map.rows.last().unwrap()), "Los Gatos");
        // Down to the towns, the view widens to them, and back it closes in.
        let close = map.span;
        for (up, group) in [(false, 2), (true, 0)] {
            for _ in 0..map.rows.len() {
                map.step(up, !up);
            }
            map.frame(&places, from, car, None);
            assert_eq!(map.framed, group);
            let seen = map.seen(1.0).contains(plane(at));
            assert_eq!(seen, group == 2);
        }
        assert_eq!(map.span, close);
    }

    /// Prints what is listed in each town, and checks that a drive can start
    /// there, on a street.
    #[test]
    #[ignore = "needs a map pack"]
    fn a_drive_can_start_in_every_town() {
        use crate::rescue::spot::{class_at, flat};
        use crate::rescue::Rescue;
        let dir = std::env::var("PITSTOP_PACK").unwrap();
        let pack = pitstop_map::pack::Pack::open(dir).unwrap();
        let graph = (*pack.graph()).clone().file();
        let places = super::super::super::load(&pack);
        let (ways, rescue) = (Ways::new(&graph), Rescue::new(&graph));
        let lanes = pitstop_map::index::LaneIndex::new(&graph);
        for k in places.towns(DVec2::splat(1e6)) {
            let (name, from) = (&places.list[k].name, places.list[k].points[0]);
            let (street, on) = rescue.road_near(&graph, from).expect(name);
            let off = on.distance(from);
            eprintln!("\n{name}: on {street}, {off:.0} m off, {on:.0}");
            assert!(off < 120.0, "{name}");
            let class = class_at(&graph, on, None);
            assert!(!class.is_some_and(freeway));
            let spot = crate::rescue::spot::places(
                &graph,
                &pitstop_traffic::dead_ends(&graph),
                &crate::rescue::want(&graph, from),
            )[0]
            .spot;
            let start = lanes.nearest(spot.pos, spot.yaw);
            let from = flat(spot.pos);
            let rows = near(&places, from);
            for &k in &rows {
                let p = &places.list[k];
                eprintln!("  near  {} {:.0} m", p.name, p.nearest(from).1);
            }
            let at = std::time::Instant::now();
            let drives = Drives::new(&places, (&graph, &ways), start);
            let fits = drives.fitting(from, 300.0);
            let took = at.elapsed().as_secs_f64() * 1_000.0;
            for &(k, t) in &fits {
                let p = &places.list[k];
                eprintln!("  fits  {} {:.0} m, {t:.0} s", p.name, p.nearest(from).1);
            }
            for k in places.towns(from) {
                let (town, takes) = (&places.list[k].name, drives.to(k).expect("a way"));
                eprintln!("  town  {town} {takes:.0} s");
            }
            eprintln!("  found in {took:.1} ms");
        }
    }
}
