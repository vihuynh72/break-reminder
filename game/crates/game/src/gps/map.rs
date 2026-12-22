//! The map of the whole area, on M: north up, the roads and the bigger
//! streets' names, the neighborhoods, the route and its destination, and
//! where the car is and which way it faces, with places to drive to listed
//! beside it (see `list`). M or Escape closes it. The drive waits while it
//! is open, as the map covers the road.

mod list;

use super::places::{Kind, Places};
use super::search::font;
use super::{choose, Nav, RoadWays, SearchBox, GOAL, LANDMARK, ROUTE};
use crate::car::{Lanes, Player};
use crate::minimap::{arrow_mesh, background, flat, Shapes, ROADS};
use crate::world::Roads;
use bevy::{
    camera::{visibility::RenderLayers, RenderTarget, ScalingMode},
    math::DVec2,
    prelude::*,
    render::{
        render_resource::{Extent3d, TextureFormat},
        view::{DebandDither, Msaa, Tonemapping},
    },
};

/// The map's frame, points.
const WIDTH: f32 = 960.0;
const HEIGHT: f32 = 860.0;
/// Pixels drawn to each point of the frame at a UI scale of one.
const SHARPNESS: f32 = 1.5;
/// The map spans at least this many meters from top to bottom, and this
/// much more than the car and the places on it.
const LEAST: f32 = 1_600.0;
const ROOM: f32 = 1.3;
/// The route's width, the car arrow's length and a pin's width, points.
const ROUTE_WIDTH: f32 = 8.0;
const CAR: f32 = 30.0;
pub(super) const PIN: f32 = 26.0;
/// Streets at least this well known are named on the map.
const STREET_FAME: f32 = 0.45;
/// The map's own render layer, beside the roads it shares with the mini-map.
const LAYER: usize = 3;

#[derive(Resource, Default)]
pub struct FullMap {
    pub open: bool,
    /// The places listed, by their index among all places.
    rows: Vec<usize>,
    pick: usize,
    /// Whether opening the map paused the drive, so closing it goes on.
    paused: bool,
    /// The middle of the view on the map plane, and meters top to bottom.
    middle: Vec2,
    span: f32,
}

impl FullMap {
    /// Opens on the landmarks and the places near `from`, framing them with
    /// the car at `car` and the destination, if any.
    fn open(&mut self, places: &Places, from: DVec2, car: Vec2, goal: Option<Vec2>) {
        let rows = list::listed(places, from);
        let at = |k: usize| {
            let p = places.list[k].nearest(from).0;
            Vec2::new(p.x as f32, -p.y as f32)
        };
        let points = rows.iter().map(|&k| at(k)).chain(goal);
        let (lo, hi) = points.fold((car, car), |(lo, hi), p| (lo.min(p), hi.max(p)));
        let size = hi - lo;
        *self = FullMap {
            open: true,
            rows,
            pick: 0,
            paused: self.paused,
            middle: (lo + hi) / 2.0,
            span: (size.y.max(size.x * HEIGHT / WIDTH) * ROOM).max(LEAST),
        };
    }

    /// Where a point of the map plane falls in the frame, points from its
    /// top left.
    fn project(&self, p: Vec2) -> Vec2 {
        let per = self.span / HEIGHT;
        Vec2::new(
            WIDTH / 2.0 + (p.x - self.middle.x) / per,
            HEIGHT / 2.0 - (p.y - self.middle.y) / per,
        )
    }
}

#[derive(Component)]
pub(super) struct FullCamera;

#[derive(Component)]
pub(super) struct Root;

#[derive(Component)]
pub(super) struct Pins;

#[derive(Component)]
pub(super) struct RouteMark;

/// The car's arrow, and its size against [`CAR`].
#[derive(Component)]
pub(super) struct CarMark(f32);

/// For `firsts`: the map, open round the car, once the places are known.
pub(super) fn sample(world: &mut World, _: [Entity; 2]) -> bool {
    let Some(places) = world.resource::<Nav>().places.clone() else {
        return false;
    };
    let car = world.resource::<Player>().now.pos;
    let from = DVec2::new(car.x, car.z);
    world
        .resource_mut::<FullMap>()
        .open(&places, from, flat(car), None);
    true
}

pub(super) fn hide_sample(world: &mut World) {
    world.resource_mut::<FullMap>().open = false;
}

pub(super) fn spawn(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let image = images.add(Image::new_target_texture(
        (WIDTH * SHARPNESS) as u32,
        (HEIGHT * SHARPNESS) as u32,
        TextureFormat::Rgba8Unorm,
        Some(TextureFormat::Rgba8UnormSrgb),
    ));
    commands.spawn((
        FullCamera,
        Camera2d,
        Camera {
            order: -2,
            // Drawn only while the map is open.
            is_active: false,
            clear_color: ClearColorConfig::Custom(background()),
            ..default()
        },
        RenderTarget::Image(image.clone().into()),
        Msaa::Off,
        Tonemapping::None,
        DebandDither::Disabled,
        Projection::Orthographic(OrthographicProjection::default_2d()),
        RenderLayers::from_layers(&[ROADS, LAYER]),
    ));
    let white = materials.add(Color::WHITE);
    // The car: a white arrow on a blue disc ringed in white, unlike any pin.
    let (disc, arrow) = (meshes.add(Circle::new(0.5)), meshes.add(arrow_mesh()));
    for (shape, color, scale, z) in [
        (&disc, Color::srgb(0.05, 0.05, 0.06), 1.4, 9.0),
        (&disc, Color::WHITE, 1.25, 9.1),
        (&disc, ROUTE, 1.0, 9.2),
        (&arrow, Color::WHITE, 0.62, 9.3),
    ] {
        commands.spawn((
            CarMark(scale),
            Mesh2d(shape.clone()),
            MeshMaterial2d(materials.add(color)),
            Transform::from_xyz(0.0, 0.0, z),
            RenderLayers::layer(LAYER),
        ));
    }
    commands.spawn((
        RouteMark,
        Mesh2d::default(),
        MeshMaterial2d(white),
        Transform::default(),
        RenderLayers::layer(LAYER),
    ));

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
                display: Display::None,
                ..default()
            },
            BackgroundColor(Color::BLACK.with_alpha(0.6)),
            GlobalZIndex(4),
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    border_radius: BorderRadius::all(px(12.0)),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BoxShadow::new(
                    Color::BLACK.with_alpha(0.5),
                    px(0.0),
                    px(8.0),
                    px(0.0),
                    px(28.0),
                ),
            ))
            .with_children(|panel| {
                panel.spawn((
                    Pins,
                    ImageNode::new(image),
                    Node {
                        width: px(WIDTH),
                        height: px(HEIGHT),
                        overflow: Overflow::clip(),
                        ..default()
                    },
                ));
                list::side(panel);
            });
        });
}

/// Opens and closes the map and takes its keys: none but M reaches the car
/// or anything else while it is open. Keys count when they go down, as a
/// script holds them, too.
#[allow(clippy::too_many_arguments)]
pub(super) fn keys(
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut held: Local<Vec<KeyCode>>,
    mut map: ResMut<FullMap>,
    search: Res<SearchBox>,
    mut drive: ResMut<Time<Virtual>>,
    time: Res<Time<Real>>,
    player: Res<Player>,
    (roads, lanes, ways): (Res<Roads>, Res<Lanes>, Res<RoadWays>),
    mut nav: ResMut<Nav>,
) {
    let mut tap = |key: KeyCode| {
        let (down, was) = (keys.pressed(key), held.contains(&key));
        if down && !was {
            held.push(key);
        } else if !down {
            held.retain(|&k| k != key);
        }
        down && !was
    };
    let [m, up, down, enter, escape] = [
        KeyCode::KeyM,
        KeyCode::ArrowUp,
        KeyCode::ArrowDown,
        KeyCode::Enter,
        KeyCode::Escape,
    ]
    .map(&mut tap);
    // Command-M is the system's, not the map's.
    let command = keys.any_pressed([KeyCode::SuperLeft, KeyCode::SuperRight]);
    if !map.open {
        let Some(places) = nav.places.clone() else {
            return;
        };
        if m && !command && !search.open {
            let from = DVec2::new(player.now.pos.x, player.now.pos.z);
            let goal = nav.trip.as_ref().map(|t| flat(t.point));
            map.open(&places, from, flat(player.now.pos), goal);
            if !drive.is_paused() {
                drive.pause();
                map.paused = true;
            }
        }
        return;
    }
    if let Some(k) = map.press([up, down, enter, escape || m]) {
        let now = time.elapsed_secs_f64();
        choose(&mut nav, k, &roads.0, &ways.0, &lanes.0, &player, now);
    }
    if !map.open && std::mem::take(&mut map.paused) {
        drive.unpause();
    }
    let pressed: Vec<KeyCode> = keys.get_pressed().copied().collect();
    for key in pressed.into_iter().filter(|&k| k != KeyCode::KeyM) {
        keys.reset(key);
    }
}

/// Draws the map while it is open: the view, the car, the route, the names
/// and the places listed.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn show(
    mut commands: Commands,
    map: Res<FullMap>,
    nav: Res<Nav>,
    player: Res<Player>,
    ui: Res<UiScale>,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    camera: Single<(&mut Camera, &mut Transform, &mut Projection, &RenderTarget), With<FullCamera>>,
    mut cars: Query<(&CarMark, &mut Transform), Without<FullCamera>>,
    mut line: Single<&mut Mesh2d, With<RouteMark>>,
    mut root: Single<&mut Node, With<Root>>,
    pins: Single<Entity, With<Pins>>,
    rows: Single<Entity, With<list::Rows>>,
    mut drawn: Local<Option<(u32, usize)>>,
) {
    let (mut camera, mut view, mut projection, target) = camera.into_inner();
    if !map.open {
        if camera.is_active {
            camera.is_active = false;
            root.display = Display::None;
            *drawn = None;
        }
        return;
    }
    let Some(places) = &nav.places else {
        return;
    };
    if !camera.is_active {
        camera.is_active = true;
        root.display = Display::Flex;
        if let RenderTarget::Image(target) = target {
            let size = UVec2::new(
                (WIDTH * SHARPNESS * ui.0).round() as u32,
                (HEIGHT * SHARPNESS * ui.0).round() as u32,
            );
            if images.get(&target.handle).is_some_and(|i| i.size() != size) {
                if let Some(mut image) = images.get_mut(&target.handle) {
                    image.resize(Extent3d {
                        width: size.x,
                        height: size.y,
                        depth_or_array_layers: 1,
                    });
                }
            }
        }
    }
    view.translation = map.middle.extend(0.0);
    *projection = Projection::Orthographic(OrthographicProjection {
        scaling_mode: ScalingMode::FixedVertical {
            viewport_height: map.span,
        },
        ..OrthographicProjection::default_2d()
    });
    let per = map.span / HEIGHT;
    let yaw = player.yaw() as f32;
    for (&CarMark(scale), mut t) in &mut cars {
        t.translation = flat(player.now.pos).extend(t.translation.z);
        t.rotation = Quat::from_rotation_z(yaw);
        t.scale = Vec3::splat(scale * CAR * per);
    }
    if *drawn == Some((nav.version, map.pick)) {
        return;
    }
    *drawn = Some((nav.version, map.pick));

    let plan = nav.trip.as_ref().and_then(|t| t.plan.as_ref());
    let mut shapes = Shapes::default();
    if let Some(plan) = plan {
        let mut points = vec![flat(plan.line.at(plan.done))];
        let ahead = plan.line.s.iter().zip(&plan.line.points);
        points.extend(
            ahead
                .filter(|(s, _)| **s > plan.done)
                .map(|(_, &p)| flat(p)),
        );
        let half = ROUTE_WIDTH / 2.0 * per;
        shapes.band(&points, half + 1.5 * per, 5.0, Color::srgb(0.02, 0.1, 0.25));
        shapes.band(&points, half, 5.1, ROUTE);
    }
    line.0 = shapes
        .into_mesh()
        .map_or_else(Handle::default, |m| meshes.add(m));

    let from = DVec2::new(player.now.pos.x, player.now.pos.z);
    let px = Val::Px;
    commands
        .entity(*pins)
        .despawn_children()
        .with_children(|pins| {
            let inside =
                |at: Vec2| at.cmpge(Vec2::ZERO).all() && at.cmple(Vec2::new(WIDTH, HEIGHT)).all();
            // The bigger streets' names, each in the middle of the stretch
            // in view, the best known first, as many as fit apart.
            let mut streets: Vec<_> = places
                .list
                .iter()
                .filter(|p| p.kind == Kind::Street && p.fame >= STREET_FAME)
                .collect();
            streets.sort_by(|a, b| b.fame.total_cmp(&a.fame));
            let mut taken: Vec<Rect> = Vec::new();
            for street in streets {
                let seen: Vec<Vec2> = street
                    .points
                    .iter()
                    .map(|p| map.project(Vec2::new(p.x as f32, -p.y as f32)))
                    .filter(|&a| inside(a))
                    .collect();
                let middle = seen.iter().sum::<Vec2>() / seen.len().max(1) as f32;
                let Some(&at) = seen
                    .iter()
                    .min_by(|a, b| a.distance(middle).total_cmp(&b.distance(middle)))
                else {
                    continue;
                };
                // About the width of the name at this size.
                let half = Vec2::new(street.name.chars().count() as f32 * 3.4 + 6.0, 10.0);
                let rect = Rect::from_center_half_size(at, half);
                if taken.iter().any(|r| !r.intersect(rect).is_empty()) {
                    continue;
                }
                taken.push(rect);
                pins.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(at.x - half.x),
                        top: px(at.y - half.y),
                        padding: UiRect::axes(px(5.0), px(1.0)),
                        border_radius: BorderRadius::all(px(4.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.07, 0.08, 0.09, 0.8)),
                    children![(
                        Text::new(street.name.clone()),
                        font(13.0, true),
                        TextColor(Color::srgb(0.85, 0.87, 0.9)),
                        TextLayout::no_wrap(),
                    )],
                ));
            }
            // The neighborhoods' names, faint, where no street's name is.
            for place in places.list.iter().filter(|p| p.kind == Kind::Neighborhood) {
                let p = place.points[0];
                let at = map.project(Vec2::new(p.x as f32, -p.y as f32));
                let half = Vec2::new(place.name.chars().count() as f32 * 4.6, 9.0);
                let rect = Rect::from_center_half_size(at, half);
                if !inside(at) || taken.iter().any(|r| !r.intersect(rect).is_empty()) {
                    continue;
                }
                taken.push(rect);
                pins.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(at.x),
                        top: px(at.y - 9.0),
                        // Centered on its point: a box no wider than that.
                        width: px(0.0),
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    children![(
                        Text::new(place.name.to_uppercase()),
                        font(14.0, true),
                        TextColor(Color::srgba(0.8, 0.82, 0.9, 0.5)),
                        TextLayout::no_wrap(),
                    )],
                ));
            }
            // North is up.
            pins.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(WIDTH / 2.0 - 14.0),
                    top: px(10.0),
                    width: px(28.0),
                    height: px(28.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border_radius: BorderRadius::all(px(14.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.05, 0.05, 0.06, 0.9)),
                children![(Text::new("N"), font(17.0, true), TextColor(LANDMARK))],
            ));
            if let Some(trip) = &nav.trip {
                let at = map.project(flat(trip.point));
                pins.spawn(dot(at, PIN * 0.8, GOAL, Color::WHITE));
            }
            list::pins(pins, &map, places, from);
        });

    commands
        .entity(*rows)
        .despawn_children()
        .with_children(|list| {
            let to = nav.trip.as_ref().map(|t| t.name.as_str());
            list::rows(list, &map, places, from, to);
        });
}

/// A round pin `size` points across, centered on `at` in the frame.
pub(super) fn dot(at: Vec2, size: f32, fill: Color, ring: Color) -> impl Bundle {
    (
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(at.x - size / 2.0),
            top: Val::Px(at.y - size / 2.0),
            width: Val::Px(size),
            height: Val::Px(size),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border: UiRect::all(Val::Px(2.5)),
            border_radius: BorderRadius::all(Val::Px(size / 2.0)),
            ..default()
        },
        BorderColor::all(ring),
        BackgroundColor(fill),
    )
}

#[cfg(test)]
mod tests {
    use super::super::places::tests::named_city;
    use super::*;

    #[test]
    fn frames_the_car_and_the_landmarks_north_up() {
        let (graph, tiles) = named_city();
        let museum = ("Children's Discovery Museum", DVec2::ZERO);
        let places = Places::build(&graph, &[], tiles, &[museum]);
        let mut map = FullMap::default();
        let (from, car) = (DVec2::new(300.0, 300.0), Vec2::new(300.0, -300.0));
        map.open(&places, from, car, None);
        assert!(map.open && map.span >= LEAST);
        let frame = Vec2::new(WIDTH, HEIGHT);
        let museum = places.list[places.landmarks(from)[0]].nearest(from).0;
        for p in [car, Vec2::new(museum.x as f32, -museum.y as f32)] {
            let at = map.project(p);
            assert!(at.cmpgt(Vec2::ZERO).all() && at.cmplt(frame).all(), "{at}");
        }
        // North is up: a point north of the middle is straight above it.
        let up = map.project(map.middle + Vec2::Y * 100.0) - frame / 2.0;
        assert!(up.y < 0.0 && up.x.abs() < 1e-3, "{up}");
    }
}
