//! The map of the whole area, on M: north up, the roads and the bigger
//! streets' names, the neighborhoods, the route and its destination, and
//! where the car is and which way it faces, with places to drive to listed
//! beside it (see `list`). A click picks any other point, scrolling zooms and
//! dragging moves the map. Return sets out for what is picked, and Space
//! puts the car there. The menu opens it, too, and M or Escape closes it.
//! The drive waits while it is open, as the map covers the road (see
//! `menu::pause`).

#[cfg(test)]
mod clicks;
mod list;
pub(super) mod names;

use super::places::{Places, Target};
use super::search::font;
use super::{choose, offer, set_out, Nav, Offer, RoadWays, SearchBox, GOAL, LANDMARK, ROUTE};
use crate::car::{Lanes, Player};
use crate::coach::start;
use crate::minimap::{
    arrow_mesh, background, flat,
    roads::{level, Filed, Squares},
    Shapes,
};
use crate::rescue::Rescue;
use crate::session::{self, Session};
use crate::street_names::abbreviate;
use crate::world::Roads;
use bevy::{
    camera::{visibility::RenderLayers, RenderTarget, ScalingMode},
    input::mouse::MouseScrollUnit,
    math::DVec2,
    picking::events::{PointerClick, PointerDrag, PointerPress, PointerScroll},
    prelude::*,
    render::{
        render_resource::{Extent3d, TextureFormat},
        view::{DebandDither, Msaa, Tonemapping},
    },
};
use pitstop_map::graph::RoadGraph;
use std::collections::HashMap;

/// The map's frame, points.
const WIDTH: f32 = 960.0;
const HEIGHT: f32 = 860.0;
/// Pixels drawn to each point of the frame at a UI scale of one.
const SHARPNESS: f32 = 1.5;
/// The map opens on at least this many meters from top to bottom, and this
/// much more than the car and the places on it. Zoomed in, it shows no less
/// than `CLOSE`.
const LEAST: f32 = 1_600.0;
const ROOM: f32 = 1.3;
const CLOSE: f32 = 400.0;
/// How much a line and a pixel scrolled zoom, and how far the pointer goes
/// with its button down before that is a drag and no click, points.
const LINE: f32 = 0.2;
const PIXEL: f32 = 0.002;
const DRAG: f32 = 4.0;
/// The route's width, the car arrow's length and a pin's width, points.
const ROUTE_WIDTH: f32 = 8.0;
const CAR: f32 = 30.0;
pub(super) const PIN: f32 = 26.0;
/// The route's band is drawn again when the map has zoomed by this share.
const REDRAW_ZOOM: f32 = 0.06;
/// The small streets show whole on a map this many meters from top to bottom,
/// and fade to the ground's color, this share of their own, over the second.
const STREETS: (f32, f32) = (4_500.0, 12_800.0);
const FADED: f32 = 0.06;
/// Roads are made this much past the frame, against its size, before a drag
/// brings them into it, and kept this much past it.
const AHEAD: (f32, f32) = (1.3, 2.0);
/// The map's own render layer.
const LAYER: usize = 3;

#[derive(Resource, Default)]
pub struct FullMap {
    pub open: bool,
    /// Asked for from elsewhere than its key: it opens at the next chance.
    pub asked: bool,
    /// The places listed, by their index among all places: so many near the
    /// car, then so many that fit the break, then the towns.
    rows: Vec<usize>,
    near: usize,
    fitting: usize,
    /// Seconds the drives to some of them take, and seconds left to drive.
    takes: HashMap<usize, f64>,
    left: f64,
    pick: usize,
    /// The group the view was last set for.
    framed: usize,
    /// A ground point clicked on, picked instead of a place listed.
    pin: Option<DVec2>,
    /// The ground point of what is picked, and the road the car would be put
    /// on for it, if one is near (see `Rescue::road_near`).
    at: Option<DVec2>,
    road: Option<(String, DVec2)>,
    /// A button pressed with the pointer.
    asks: Option<Act>,
    /// The pointer has moved the map since its button went down.
    dragged: bool,
    /// The middle of the view on the map plane, and meters top to bottom.
    middle: Vec2,
    span: f32,
    /// The part of the map plane with roads.
    area: Rect,
}

/// What to do with the place picked.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Act {
    Drive,
    Start,
}

impl Act {
    fn other(self) -> Self {
        match self {
            Act::Drive => Act::Start,
            Act::Start => Act::Drive,
        }
    }
}

impl FullMap {
    /// Opens on the places near `from`, framing them with the car at `car` and
    /// the destination, if any. The roads lie in `area`.
    fn open(&mut self, places: &Places, area: Rect, from: DVec2, car: Vec2, goal: Option<Vec2>) {
        let mut rows = list::near(places, from);
        let near = rows.len();
        rows.extend(places.towns(from));
        *self = FullMap {
            open: true,
            rows,
            near,
            area,
            ..default()
        };
        self.frame(places, from, car, goal);
    }

    /// Lists what a drive of `whole` seconds leads to, too, and notes how long
    /// the drives there and to the towns take.
    fn time(&mut self, drives: &list::Drives, from: DVec2, whole: f64) {
        self.left = whole;
        let fitting = drives.fitting(from, whole);
        let at = self.near;
        let towns = self.rows[at..].iter();
        self.takes = towns.filter_map(|&k| Some((k, drives.to(k)?))).collect();
        let takes = |k: &usize| self.takes.get(k).copied().unwrap_or(f64::INFINITY);
        self.rows[at..].sort_by(|a, b| takes(a).total_cmp(&takes(b)));
        self.rows.splice(at..at, fitting.iter().map(|f| f.0));
        self.fitting = fitting.len();
        self.takes.extend(fitting);
    }

    /// Which group row `i` is in.
    fn group(&self, i: usize) -> usize {
        usize::from(i >= self.near) + usize::from(i >= self.near + self.fitting)
    }

    /// Frames the car, the destination and the group picked from.
    fn frame(&mut self, places: &Places, from: DVec2, car: Vec2, goal: Option<Vec2>) {
        self.framed = self.group(self.pick);
        let rows = (0..self.rows.len()).filter(|&i| self.group(i) == self.framed);
        let points = rows.map(|i| plane(places.list[self.rows[i]].nearest(from).0));
        let points = points.chain(goal);
        let (lo, hi) = points.fold((car, car), |(lo, hi), p| (lo.min(p), hi.max(p)));
        let size = hi - lo;
        self.middle = (lo + hi) / 2.0;
        self.span = (size.y.max(size.x * HEIGHT / WIDTH) * ROOM).max(LEAST);
    }

    /// Picks the place on row `i`.
    fn choose(&mut self, i: usize) {
        (self.pick, self.pin) = (i, None);
    }

    /// The ground point of what is picked, of a place's points the one
    /// nearest `from`.
    fn picked(&self, places: &Places, from: DVec2) -> Option<DVec2> {
        let listed = || Some(places.list[*self.rows.get(self.pick)?].nearest(from).0);
        self.pin.or_else(listed)
    }

    /// Seconds the drive to the place picked takes, if known.
    fn drive(&self) -> Option<f64> {
        let k = self.rows.get(self.pick).filter(|_| self.pin.is_none());
        k.and_then(|k| self.takes.get(k)).copied()
    }

    /// What Return does with what is picked: drives there, or starts there
    /// when the drive takes longer than is left and the car can be put there.
    /// Space does the other.
    fn main(&self) -> Act {
        match self.drive() {
            Some(takes) if takes > self.left && self.can(Act::Start) => Act::Start,
            _ => Act::Drive,
        }
    }

    /// Whether `act` can be done with what is picked.
    fn can(&self, act: Act) -> bool {
        self.road.is_some() || act == Act::Drive && self.pin.is_none() && !self.rows.is_empty()
    }

    /// The name of the road the car would be put on.
    fn street(&self) -> Option<String> {
        let (name, _) = self.road.as_ref()?;
        Some(if name.is_empty() {
            "the nearest road".into()
        } else {
            abbreviate(name)
        })
    }

    /// The ground point at a point of the frame, from -0.5 to 0.5 each way.
    fn ground(&self, at: Vec2) -> DVec2 {
        let p = self.middle + Vec2::new(at.x * WIDTH, -at.y * HEIGHT) * self.span / HEIGHT;
        DVec2::new(p.x.into(), (-p.y).into())
    }

    /// Moves the view, its middle staying where the roads are.
    fn shift(&mut self, by: Vec2) {
        self.middle = (self.middle + by).clamp(self.area.min, self.area.max);
    }

    /// Shows `by` times as much, the ground at `at` in the frame staying
    /// there.
    fn zoom(&mut self, by: f32, at: Vec2) {
        let was = self.ground(at);
        let all = self.area.height().max(self.area.width() * HEIGHT / WIDTH);
        self.span = (self.span * by).clamp(CLOSE, all.max(LEAST));
        let off = was - self.ground(at);
        self.shift(Vec2::new(off.x as f32, -off.y as f32));
    }

    /// The part of the map plane in the frame, `by` times as wide and high.
    fn seen(&self, by: f32) -> Rect {
        let size = Vec2::new(self.span * WIDTH / HEIGHT, self.span);
        Rect::from_center_size(self.middle, size * by)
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

impl FullMap {
    /// Moves what lies at the frame's top left corner to a point of the map
    /// plane, without laying the frame out again.
    fn place(&self, on: Vec2) -> UiTransform {
        let at = self.project(on);
        UiTransform::from_translation(Val2::px(at.x, at.y))
    }
}

#[derive(Component)]
pub(super) struct FullCamera;

#[derive(Component)]
pub(super) struct Root;

#[derive(Component)]
pub(super) struct Pins;

/// What stands on the map: the names, and the pins over them.
#[derive(Component)]
pub(super) struct Names;

#[derive(Component)]
pub(super) struct Marks;

/// Something that stands on a point of the map plane, however the map moves.
#[derive(Component)]
pub(super) struct Stands(Vec2);

#[derive(Component)]
pub(super) struct RouteMark;

/// The roads on the map.
#[derive(Resource)]
pub(super) struct AllRoads(Squares);

impl AllRoads {
    pub fn new(roads: Filed) -> Self {
        Self(Squares::new(roads, LAYER))
    }
}

/// Puts up the roads in view while the map is open.
pub(super) fn roads(
    mut commands: Commands,
    map: Res<FullMap>,
    mut roads: ResMut<AllRoads>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut paint: Local<Option<([Handle<ColorMaterial>; 2], f32)>>,
) {
    if !map.open {
        return;
    }
    let whole = fade(map.span);
    let ([main, streets], was) = paint.get_or_insert_with(|| {
        let paint = [(); 2].map(|_| materials.add(Color::WHITE));
        (paint, 1.0)
    });
    if *was != whole {
        *was = whole;
        if let Some(mut streets) = materials.get_mut(&*streets) {
            streets.color = Color::linear_rgb(whole, whole, whole);
        }
    }
    let views = (map.seen(AHEAD.0), map.seen(AHEAD.1));
    let materials = [&*main, &*streets];
    (roads.0).show(
        level(map.span),
        views,
        &mut commands,
        &mut meshes,
        materials,
    );
}

/// How bright the small streets are on a map with `span` meters from top to
/// bottom, against their own color.
fn fade(span: f32) -> f32 {
    let (whole, gone) = STREETS;
    let t = ((span - whole) / (gone - whole)).clamp(0.0, 1.0);
    1.0 + (FADED - 1.0) * t
}

/// The car's arrow, and its size against [`CAR`].
#[derive(Component)]
pub(super) struct CarMark(f32);

/// For `firsts`: the map, open round the car.
pub(super) fn sample(world: &mut World, _: [Entity; 2]) -> bool {
    // Reading a wide map for its places takes longer than all else.
    let places = world.resource::<Nav>().places.clone().unwrap_or_default();
    let car = world.resource::<Player>().now.pos;
    let from = DVec2::new(car.x, car.z);
    let area = area(&world.resource::<Roads>().0);
    world
        .resource_mut::<FullMap>()
        .open(&places, area, from, flat(car), None);
    true
}

/// A ground point `(x, z)` on the map plane.
fn plane(p: DVec2) -> Vec2 {
    Vec2::new(p.x as f32, -p.y as f32)
}

/// The part of the map plane with roads.
fn area(graph: &RoadGraph) -> Rect {
    let nodes = graph.nodes.iter().map(|n| flat(n.pos));
    nodes.fold(Rect::EMPTY, |r, p| r.union_point(p))
}

/// Picks the place whose pin is clicked on, else the point itself. A click
/// that ends a drag picks nothing.
fn click(click: On<PointerClick>, mut map: ResMut<FullMap>, nav: Res<Nav>, player: Res<Player>) {
    let Some(at) = click.hit.position.filter(|_| !map.dragged) else {
        return;
    };
    let at = at.truncate();
    let from = DVec2::new(player.now.pos.x, player.now.pos.z);
    let frame = (at + 0.5) * Vec2::new(WIDTH, HEIGHT);
    let row = nav.places.as_ref();
    match row.and_then(|places| list::row_at(&map, places, from, frame)) {
        Some(i) => {
            map.choose(i);
            // In view already.
            map.framed = map.group(i);
        }
        None => map.pin = Some(map.ground(at)),
    }
}

fn drag(drag: On<PointerDrag>, ui: Res<UiScale>, mut map: ResMut<FullMap>) {
    map.dragged |= drag.distance.length() > DRAG;
    if map.dragged {
        let per = map.span / HEIGHT / ui.0;
        map.shift(Vec2::new(-drag.delta.x, drag.delta.y) * per);
    }
}

fn scroll(scroll: On<PointerScroll>, mut map: ResMut<FullMap>) {
    let by = match scroll.unit {
        MouseScrollUnit::Line => scroll.y * LINE,
        MouseScrollUnit::Pixel => scroll.y * PIXEL,
    };
    if let Some(at) = scroll.hit.position {
        map.zoom((-by).exp(), at.truncate());
    }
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
        RenderLayers::layer(LAYER),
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
                panel
                    .spawn((
                        Pins,
                        ImageNode::new(image),
                        Node {
                            width: px(WIDTH),
                            height: px(HEIGHT),
                            overflow: Overflow::clip(),
                            ..default()
                        },
                    ))
                    .with_children(|map| {
                        let all = || Node {
                            position_type: PositionType::Absolute,
                            width: Val::Percent(100.0),
                            height: Val::Percent(100.0),
                            ..default()
                        };
                        map.spawn((Names, Pickable::IGNORE, all()));
                        map.spawn(north());
                        map.spawn((Marks, Pickable::IGNORE, all()));
                    })
                    .observe(|_: On<PointerPress>, mut map: ResMut<FullMap>| map.dragged = false)
                    .observe(click)
                    .observe(drag)
                    .observe(scroll);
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
    session: Res<Session>,
    time: Res<Time<Real>>,
    mut player: ResMut<Player>,
    (roads, lanes, ways): (Res<Roads>, Res<Lanes>, Res<RoadWays>),
    (mut rescue, mut offer): (ResMut<Rescue>, ResMut<Offer>),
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
    let [m, up, down, enter, space, escape] = [
        KeyCode::KeyM,
        KeyCode::ArrowUp,
        KeyCode::ArrowDown,
        KeyCode::Enter,
        KeyCode::Space,
        KeyCode::Escape,
    ]
    .map(&mut tap);
    // Command-M is the system's, not the map's.
    let command = keys.any_pressed([KeyCode::SuperLeft, KeyCode::SuperRight]);
    let asks = m && !command && !search.open;
    let Some(places) = nav.places.clone() else {
        // It opens once the places are in.
        map.asked |= asks;
        return;
    };
    let from = DVec2::new(player.now.pos.x, player.now.pos.z);
    let car = flat(player.now.pos);
    let goal = nav.trip.as_ref().map(|t| flat(t.point));
    let now = time.elapsed_secs_f64();
    if !map.open {
        if map.asked || asks {
            map.open(&places, area(&roads.0), from, car, goal);
            let start = lanes.0.nearest(player.now.pos, player.yaw());
            let whole = offer::whole(session.phase, session::now(&time));
            let drives = list::Drives::new(&places, (&roads.0, &ways.0), start);
            map.time(&drives, from, whole);
        }
        return;
    }
    if session.ending() {
        map.open = false;
        return;
    }
    map.step(up, down);
    if map.pin.is_none() && map.framed != map.group(map.pick) {
        map.frame(&places, from, car, goal);
    }
    let at = map.picked(&places, from);
    if map.at != at {
        map.at = at;
        map.road = at.and_then(|at| rescue.road_near(&roads.0, at));
    }
    match (map.press([enter, space, escape || m]), at) {
        (Some(Act::Start), Some(at)) => start::go(at, &mut player, &mut rescue, &mut offer),
        (Some(Act::Drive), _) => match (map.pin, map.street(), &map.road) {
            (Some(_), Some(name), Some((_, on))) => {
                let to = (name.as_str(), &Target::Point(*on));
                set_out(&mut nav, to, &roads.0, &ways.0, &lanes.0, &player, now);
            }
            _ => {
                let k = map.rows[map.pick];
                choose(&mut nav, k, &roads.0, &ways.0, &lanes.0, &player, now);
            }
        },
        _ => {}
    }
    let pressed: Vec<KeyCode> = keys.get_pressed().copied().collect();
    for key in pressed.into_iter().filter(|&k| k != KeyCode::KeyM) {
        keys.reset(key);
    }
}

/// What the route, the pins and the list were last drawn from.
type Drawn = (u32, usize, Option<DVec2>);

/// Draws the map while it is open: the view, the car, the route, the pins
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
    mut standing: Query<(&Stands, &mut UiTransform)>,
    (marks, rows, foot): (
        Single<Entity, With<Marks>>,
        Single<Entity, With<list::Rows>>,
        Single<Entity, With<list::Foot>>,
    ),
    mut drawn: Local<Option<(Drawn, f32)>>,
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
    for (stands, mut at) in &mut standing {
        at.set_if_neq(map.place(stands.0));
    }

    let now = (nav.version, map.pick, map.at);
    let stale = |now: Drawn, drawn: Option<(Drawn, f32)>| match drawn {
        Some((was, span)) => was.0 != now.0 || (map.span / span - 1.0).abs() > REDRAW_ZOOM,
        None => true,
    };
    let before = *drawn;
    if stale(now, before) {
        *drawn = Some((now, map.span));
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
    }

    if before.is_some_and(|(was, _)| was == now) {
        return;
    }
    if let Some((was, _)) = &mut *drawn {
        *was = now;
    }
    let places = nav.places.clone().unwrap_or_default();
    let from = DVec2::new(player.now.pos.x, player.now.pos.z);
    commands
        .entity(*marks)
        .despawn_children()
        .with_children(|pins| {
            if let Some(trip) = &nav.trip {
                let on = flat(trip.point);
                pins.spawn(dot(&map, on, PIN * 0.8, GOAL, Color::WHITE));
            }
            list::pins(pins, &map, &places, from);
            list::pin(pins, &map);
        });
    commands
        .entity(*rows)
        .despawn_children()
        .with_children(|list| {
            let to = nav.trip.as_ref().map(|t| t.name.as_str());
            list::rows(list, &map, &places, from, to);
        });
    commands
        .entity(*foot)
        .despawn_children()
        .with_children(|foot| list::foot(foot, &map));
}

/// North is up.
fn north() -> impl Bundle {
    let px = Val::Px;
    (
        Pickable::IGNORE,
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
        children![(
            Pickable::IGNORE,
            Text::new("N"),
            font(17.0, true),
            TextColor(LANDMARK)
        )],
    )
}

/// A round pin `size` points across, its middle on the point `on` of the map
/// plane.
fn dot(map: &FullMap, on: Vec2, size: f32, fill: Color, ring: Color) -> impl Bundle {
    (
        Pickable::IGNORE,
        Stands(on),
        map.place(on),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(-size / 2.0),
            top: Val::Px(-size / 2.0),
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
        map.open(&places, area(&graph), from, car, None);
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

    #[test]
    fn the_ground_stays_under_the_pointer_while_zooming() {
        let mut map = FullMap {
            middle: Vec2::new(300.0, -200.0),
            span: 4_000.0,
            area: Rect::from_center_half_size(Vec2::ZERO, Vec2::splat(4_000.0)),
            ..default()
        };
        // A quarter right of the middle and a quarter up: east and north.
        let at = Vec2::new(0.25, -0.25);
        let under = map.ground(at);
        assert!(under.x > 300.0 && under.y < 200.0, "{under}");
        let seen = map.project(Vec2::new(under.x as f32, -under.y as f32));
        let want = (at + 0.5) * Vec2::new(WIDTH, HEIGHT);
        assert!(seen.distance(want) < 0.01, "{seen}");
        for by in [0.5, 0.01, 1.7] {
            map.zoom(by, at);
            assert!(map.ground(at).distance(under) < 0.01);
        }
        assert!((map.span - CLOSE * 1.7).abs() < 0.01, "{}", map.span);
        // All of it at most, and never off its roads.
        map.zoom(100.0, at);
        assert_eq!(map.span, 8_000.0);
        map.shift(Vec2::splat(1e6));
        assert_eq!(map.middle, map.area.max);
    }
}
