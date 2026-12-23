//! The mini-map in the bottom-right corner: a second camera looks straight
//! down on flat shapes of the roads, signals, buildings, ground cover and
//! rails and draws them into an image shown in the corner. The map turns so
//! the car points up, puts the car below the middle to show more road ahead,
//! and zooms out as the car speeds up. The car is a white arrow on a blue
//! disc; freeways are orange with their numbers on, and their ramps yellow.
//!
//! Roads come from the road graph, those near the car (see `roads`). The rest
//! comes from the map tiles the world has loaded there, turned into shapes on
//! a worker thread. A route shows as a bold blue line to a pin, and a pin on
//! the frame's edge points the way when the destination is off the map.

pub mod roads;

use crate::car::Player;
use crate::gps::{Nav, GOAL, LANDMARK, ROUTE};
use crate::route;
use crate::world::{Roads, TileId, Tiles};
use bevy::{
    asset::RenderAssetUsages,
    camera::{visibility::RenderLayers, RenderTarget, ScalingMode},
    math::{DVec2, DVec3},
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
    render::{
        render_resource::{Extent3d, TextureFormat},
        view::{DebandDither, Msaa, Tonemapping},
    },
};
use pitstop_map::{
    graph::{RoadClass, RoadGraph, Segment},
    tile::{AreaKind, RailKind, Tile, TILE_SIZE},
};
use roads::{Filed, Squares};
use std::collections::{HashMap, HashSet};
use std::f32::consts::TAU;
use std::sync::{mpsc, Arc, Mutex};

/// The frame on screen, in points, and its gap from the screen's corner.
pub const WIDTH: f32 = 340.0;
pub const HEIGHT: f32 = 300.0;
pub const MARGIN: f32 = 24.0;
/// The strips along the top and bottom of the frame that carry street names.
pub const TOP_STRIP: f32 = 32.0;
pub const BOTTOM_STRIP: f32 = 44.0;
/// The image has twice as many pixels as the frame on screen, so edges stay
/// smooth.
const SHARPNESS: f32 = 2.0;
/// The car sits this share of the height up from the bottom of the map.
const CAR_AT: f32 = 0.36;
/// Meters of map from top to bottom when stopped and at full speed, and the
/// speed that counts as full, m/s.
const NEAR_VIEW: f32 = 240.0;
const FAR_VIEW: f32 = 1_050.0;
const FAST: f32 = 31.0;
/// Seconds for the zoom to settle after the speed changes.
const ZOOM_EASE: f32 = 1.2;
/// Signals show while the map spans less than this, m.
const SIGNALS_UNDER: f32 = 420.0;
/// The car's disc is this wide on screen, points, and its arrow this share
/// of that.
const CAR: f32 = 30.0;
const ARROW: f32 = 0.62;
/// Tiles whose nearest point is this close to the car get their buildings,
/// ground cover and rails drawn; beyond the second distance they are
/// dropped, m.
const LOAD: f64 = 950.0;
const UNLOAD: f64 = 1_350.0;
/// The mini-map's own render layer.
const OWN: usize = 4;

/// Depth of each kind of shape: higher draws on top. Ground cover lies
/// under the buildings, railways under the roads and light rail, which runs
/// in the streets, over them.
const Z_BUILDING: f32 = 1.0;
const Z_RAILWAY: f32 = 1.5;
const Z_LIGHT_RAIL: f32 = 2.95;
const Z_SIGHT: f32 = 4.0;
const Z_ROUTE: f32 = 5.0;
const Z_SIGNAL: f32 = 6.0;
const Z_GOAL: f32 = 7.0;
const Z_ARROW: f32 = 8.0;
/// Bridges lift this far above the roads they cross.
const Z_BRIDGE: f32 = 1.0;

/// The route's width on screen and its dark edge each side, and the
/// destination pin's radius, points.
const ROUTE_WIDTH: f32 = 9.0;
const ROUTE_EDGE: f32 = 1.5;
const PIN: f32 = 8.0;
/// A landmark's dot's radius, points.
const SIGHT: f32 = 6.0;
/// The route is drawn again when the car has come this far along it, m, or
/// the map has zoomed by this share.
const REDRAW_AFTER: f64 = 6.0;
const REDRAW_ZOOM: f32 = 0.06;

pub fn background() -> Color {
    Color::srgb(0.115, 0.125, 0.14)
}

fn building() -> Color {
    Color::srgb(0.235, 0.25, 0.275)
}

/// Color and depth of each kind of ground cover.
fn cover(kind: AreaKind) -> (Color, f32) {
    match kind {
        AreaKind::Parking => (Color::srgb(0.15, 0.16, 0.18), 0.2),
        AreaKind::Grass => (Color::srgb(0.15, 0.24, 0.17), 0.3),
        AreaKind::Park => (Color::srgb(0.16, 0.31, 0.19), 0.4),
        AreaKind::Pitch => (Color::srgb(0.19, 0.36, 0.22), 0.5),
        AreaKind::Water => (Color::srgb(0.14, 0.28, 0.44), 0.6),
        AreaKind::Plaza => (Color::srgb(0.21, 0.22, 0.25), 0.7),
    }
}

/// Color, depth and half width in meters of each kind of track.
fn track(kind: RailKind) -> (Color, f32, f32) {
    match kind {
        RailKind::LightRail => (Color::srgb(0.72, 0.5, 0.95), Z_LIGHT_RAIL, 2.0),
        RailKind::Railway => (Color::srgb(0.42, 0.4, 0.38), Z_RAILWAY, 1.5),
    }
}

/// Color, depth and narrowest drawn width in meters of each road class.
fn style(class: RoadClass) -> (Color, f32, f32) {
    match class {
        RoadClass::Motorway => (Color::srgb(0.95, 0.55, 0.17), 2.5, 16.0),
        RoadClass::Ramp => (Color::srgb(0.95, 0.8, 0.42), 2.4, 7.0),
        RoadClass::Arterial => (Color::srgb(0.9, 0.9, 0.91), 2.3, 10.0),
        RoadClass::Collector => (Color::srgb(0.66, 0.68, 0.71), 2.2, 8.0),
        RoadClass::Residential => (Color::srgb(0.5, 0.53, 0.56), 2.1, 7.0),
        RoadClass::Service => (Color::srgb(0.36, 0.38, 0.41), 2.0, 5.0),
    }
}

/// The frame holding the map, for overlays that sit on it.
#[derive(Component)]
pub struct Frame;

#[derive(Component)]
struct MapCamera;

/// A part of the car's mark, and its size against `CAR`.
#[derive(Component)]
struct CarMark(f32);

/// The number of a freeway, by its place in the list, and where it is on the
/// map plane.
#[derive(Component)]
struct Shield(usize, Vec2);

/// The roads near the car.
#[derive(Resource)]
struct NearRoads(Squares);

#[derive(Component)]
struct SignalLayer;

#[derive(Component)]
struct North;

/// The column above the frame, bottom up: overlays that sit on the map.
#[derive(Component)]
pub struct Above;

#[derive(Component)]
struct RouteLine;

/// The destination pin on the map, and its size against `PIN`.
#[derive(Component)]
struct Goal(f32);

/// A landmark's dot.
#[derive(Component)]
struct Sight;

/// The pin on the frame's edge toward a destination off the map.
#[derive(Component)]
struct EdgePin;

pub struct MinimapPlugin;

impl Plugin for MinimapPlugin {
    fn build(&self, app: &mut App) {
        let roads = Filed::new(app.world().resource::<Roads>().0.clone());
        app.insert_resource(MapTiles::new())
            .insert_resource(NearRoads(Squares::new(roads.clone(), OWN)))
            .insert_resource(roads)
            .add_systems(Startup, spawn)
            .add_systems(
                Update,
                (
                    (near_roads, shields),
                    (follow, (route, place_shields)).chain(),
                    load_tiles,
                    sharpen,
                )
                    .chain(),
            );
    }
}

/// Keeps the map's image at [`SHARPNESS`] pixels to each of the frame's
/// pixels on the screen, whose points the overlays are laid out in.
fn sharpen(
    ui: Res<UiScale>,
    camera: Single<&RenderTarget, With<MapCamera>>,
    mut images: ResMut<Assets<Image>>,
) {
    let RenderTarget::Image(target) = *camera else {
        return;
    };
    if !ui.is_changed() {
        return;
    }
    if let Some(mut image) = images.get_mut(&target.handle) {
        image.resize(Extent3d {
            width: (WIDTH * SHARPNESS * ui.0).round() as u32,
            height: (HEIGHT * SHARPNESS * ui.0).round() as u32,
            depth_or_array_layers: 1,
        });
    }
}

pub fn spawn(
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
        MapCamera,
        Camera2d,
        Camera {
            // Before the main view, whose overlays show this image.
            order: -1,
            clear_color: ClearColorConfig::Custom(background()),
            ..default()
        },
        RenderTarget::Image(image.clone().into()),
        // Drawn at twice the size it shows at, so it needs no more smoothing.
        Msaa::Off,
        Tonemapping::None,
        DebandDither::Disabled,
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::FixedVertical {
                viewport_height: NEAR_VIEW,
            },
            viewport_origin: Vec2::new(0.5, CAR_AT),
            ..OrthographicProjection::default_2d()
        }),
        RenderLayers::layer(OWN),
    ));

    // The car: a white arrow on a blue disc ringed in white.
    let arrow = meshes.add(arrow_mesh());
    let mut disc = Shapes::default();
    disc.fan(Vec2::ZERO, &circle(Vec2::ZERO, 0.5), 0.0, Color::WHITE);
    let disc = meshes.add(disc.into_mesh().expect("a disc has triangles"));
    for (mesh, color, scale, z) in [
        (&disc, Color::srgb(0.05, 0.05, 0.06), 1.12, 0.0),
        (&disc, Color::WHITE, 1.0, 0.1),
        (&disc, Color::srgb(0.08, 0.36, 0.86), 0.86, 0.2),
        (&arrow, Color::WHITE, ARROW, 0.3),
    ] {
        commands.spawn((
            CarMark(scale),
            Mesh2d(mesh.clone()),
            MeshMaterial2d(materials.add(color)),
            Transform::from_xyz(0.0, 0.0, Z_ARROW + z),
            RenderLayers::layer(OWN),
        ));
    }

    // The route, and its pin: a dark disc, a red one and a white dot.
    commands.spawn((
        RouteLine,
        Mesh2d::default(),
        MeshMaterial2d(materials.add(Color::WHITE)),
        Transform::default(),
        Visibility::Hidden,
        RenderLayers::layer(OWN),
    ));
    for (color, scale, z) in [
        (Color::srgb(0.05, 0.05, 0.06), 1.0, 0.0),
        (GOAL, 0.75, 0.1),
        (Color::WHITE, 0.3, 0.2),
    ] {
        let mut disc = Shapes::default();
        disc.fan(Vec2::ZERO, &circle(Vec2::ZERO, 1.0), 0.0, color);
        commands.spawn((
            Goal(scale),
            Mesh2d(meshes.add(disc.into_mesh().expect("a disc has triangles"))),
            MeshMaterial2d(materials.add(Color::WHITE)),
            Transform::from_xyz(0.0, 0.0, Z_GOAL + z),
            Visibility::Hidden,
            RenderLayers::layer(OWN),
        ));
    }

    // The landmarks: gold dots in a dark ring, as large at any zoom.
    let mut dot = Shapes::default();
    let dark = Color::srgb(0.05, 0.05, 0.06);
    dot.fan(Vec2::ZERO, &circle(Vec2::ZERO, 1.0), 0.0, dark);
    dot.fan(Vec2::ZERO, &circle(Vec2::ZERO, 0.7), 0.05, LANDMARK);
    let dot = meshes.add(dot.into_mesh().expect("a dot has triangles"));
    let white = materials.add(Color::WHITE);
    for (_, at) in crate::world::landmarks::sights() {
        commands.spawn((
            Sight,
            Mesh2d(dot.clone()),
            MeshMaterial2d(white.clone()),
            Transform::from_xyz(at.x as f32, -at.y as f32, Z_SIGHT),
            RenderLayers::layer(OWN),
        ));
    }

    let px = Val::Px;
    commands.spawn((
        Above,
        Node {
            position_type: PositionType::Absolute,
            right: px(MARGIN),
            bottom: px(MARGIN + HEIGHT + 8.0),
            width: px(WIDTH),
            flex_direction: FlexDirection::ColumnReverse,
            align_items: AlignItems::FlexEnd,
            row_gap: px(10.0),
            ..default()
        },
    ));
    commands
        .spawn((
            Frame,
            Node {
                position_type: PositionType::Absolute,
                right: px(MARGIN),
                bottom: px(MARGIN),
                width: px(WIDTH),
                height: px(HEIGHT),
                border: UiRect::all(px(2.0)),
                overflow: Overflow::clip(),
                ..default()
            },
            BorderColor::all(Color::srgba(0.0, 0.0, 0.0, 0.75)),
            BackgroundColor(background()),
        ))
        .with_children(|frame| {
            frame.spawn((
                ImageNode::new(image),
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    ..default()
                },
            ));
            frame
                .spawn((
                    North,
                    Node {
                        position_type: PositionType::Absolute,
                        width: px(22.0),
                        height: px(22.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border_radius: BorderRadius::all(px(11.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.05, 0.05, 0.06, 0.85)),
                ))
                .with_child((
                    Text::new("N"),
                    TextFont {
                        font: crate::hud::BOLD.into(),
                        font_size: 14.0.into(),
                        ..default()
                    },
                    TextColor(Color::srgb(1.0, 0.82, 0.3)),
                ));
            frame.spawn((
                EdgePin,
                Node {
                    position_type: PositionType::Absolute,
                    width: px(EDGE_PIN),
                    height: px(EDGE_PIN),
                    border: UiRect::all(px(2.5)),
                    border_radius: BorderRadius::all(px(EDGE_PIN / 2.0)),
                    display: Display::None,
                    ..default()
                },
                BorderColor::all(Color::WHITE),
                BackgroundColor(GOAL),
            ));
        });
}

/// The edge pin's size and a freeway shield's, points.
const EDGE_PIN: f32 = 18.0;
pub(crate) const SHIELD: Vec2 = Vec2::new(36.0, 23.0);

/// The parts of the map plane whose roads are put up, and kept.
fn around(player: &Player) -> (Rect, Rect) {
    let at = flat(player.now.pos);
    let around = |reach: f64| Rect::from_center_half_size(at, Vec2::splat(reach as f32));
    (around(LOAD), around(UNLOAD))
}

fn near_roads(
    mut commands: Commands,
    player: Res<Player>,
    mut roads: ResMut<NearRoads>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut white: Local<Option<Handle<ColorMaterial>>>,
) {
    let white = &*white.get_or_insert_with(|| materials.add(Color::WHITE));
    let around = around(&player);
    let materials = [white, white];
    (roads.0).show(0, around, &mut commands, &mut meshes, materials);
}

/// Keeps the map on the car, turned to its heading and zoomed for its speed,
/// and the north marker on the edge of the frame toward north.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn follow(
    player: Res<Player>,
    fixed: Res<Time<Fixed>>,
    time: Res<Time>,
    mut view: Local<Option<f32>>,
    mut camera: Single<(&mut Transform, &mut Projection), With<MapCamera>>,
    mut marks: Query<(&CarMark, &mut Transform), Without<MapCamera>>,
    mut sights: Query<&mut Transform, (With<Sight>, Without<MapCamera>, Without<CarMark>)>,
    mut signals: Query<&mut Visibility, With<SignalLayer>>,
    mut north: Single<&mut Node, With<North>>,
) {
    let (pos, rot) = player.pose(fixed.overstep_fraction_f64());
    let yaw = route::yaw_of(rot * DVec3::NEG_Z) as f32;
    let wanted = zoom(player.now.speed as f32);
    let ease = 1.0 - (-time.delta_secs() / ZOOM_EASE).exp();
    let height = view.map_or(wanted, |h| h + (wanted - h) * ease);
    *view = Some(height);

    let at = flat(pos);
    let (transform, projection) = &mut *camera;
    transform.translation = at.extend(0.0);
    transform.rotation = Quat::from_rotation_z(yaw);
    if let Projection::Orthographic(ortho) = &mut **projection {
        ortho.scaling_mode = ScalingMode::FixedVertical {
            viewport_height: height,
        };
    }
    let meters_per_pixel = height / HEIGHT;
    for (&CarMark(size), mut mark) in &mut marks {
        mark.translation = at.extend(mark.translation.z);
        mark.rotation = Quat::from_rotation_z(yaw);
        mark.scale = Vec3::splat(size * CAR * meters_per_pixel);
    }
    for mut sight in &mut sights {
        sight.scale = Vec3::splat(SIGHT * meters_per_pixel);
    }
    let shown = if height < SIGNALS_UNDER {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    for mut visibility in &mut signals {
        visibility.set_if_neq(shown);
    }
    let [left, top] = edge(Vec2::new(yaw.sin(), -yaw.cos()), 22.0);
    north.left = Val::Px(left);
    north.top = Val::Px(top);
}

/// Draws the rest of the route and its pin, or the pin on the frame's edge
/// when the destination lies off the map.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn route(
    nav: Res<Nav>,
    player: Res<Player>,
    fixed: Res<Time<Fixed>>,
    camera: Single<&Projection, With<MapCamera>>,
    line: Single<(&mut Mesh2d, &mut Visibility), With<RouteLine>>,
    mut goals: Query<(&Goal, &mut Transform, &mut Visibility), Without<RouteLine>>,
    mut pin: Single<&mut Node, With<EdgePin>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut drawn: Local<Option<(u32, f64, f32)>>,
) {
    let Some(meters_per_pixel) = scale(*camera) else {
        return;
    };
    let viewport_height = meters_per_pixel * HEIGHT;
    let (mut mesh, mut shown) = line.into_inner();
    let plan = nav
        .trip
        .as_ref()
        .and_then(|t| t.plan.as_ref().map(|p| (t, p)));
    let visible = if plan.is_some() {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    shown.set_if_neq(visible);
    for (_, _, mut v) in &mut goals {
        v.set_if_neq(visible);
    }
    let Some((trip, plan)) = plan else {
        pin.display = Display::None;
        *drawn = None;
        return;
    };
    let stale = drawn.is_none_or(|(version, done, height)| {
        version != nav.version
            || (plan.done - done).abs() > REDRAW_AFTER
            || (viewport_height / height - 1.0).abs() > REDRAW_ZOOM
    });
    if stale {
        *drawn = Some((nav.version, plan.done, viewport_height));
        let mut points = vec![flat(plan.line.at(plan.done))];
        let ahead = plan.line.s.iter().zip(&plan.line.points);
        points.extend(
            ahead
                .filter(|(s, _)| **s > plan.done)
                .map(|(_, &p)| flat(p)),
        );
        let mut shapes = Shapes::default();
        let half = ROUTE_WIDTH / 2.0 * meters_per_pixel;
        let edge = Color::srgb(0.02, 0.1, 0.25);
        shapes.band(&points, half + ROUTE_EDGE * meters_per_pixel, Z_ROUTE, edge);
        shapes.band(&points, half, Z_ROUTE + 0.1, ROUTE);
        if let Some(m) = shapes.into_mesh() {
            mesh.0 = meshes.add(m);
        }
    }
    let goal = flat(trip.point);
    for (&Goal(scale), mut t, _) in &mut goals {
        t.translation = goal.extend(t.translation.z);
        t.scale = Vec3::splat(scale * PIN * meters_per_pixel);
    }
    let (inner_w, inner_h) = (WIDTH - 4.0, HEIGHT - 4.0);
    let at = on_frame(&player, &fixed, goal, meters_per_pixel);
    let offset = at - Vec2::new(inner_w / 2.0, inner_h * (1.0 - CAR_AT));
    let inside = at.x > PIN
        && at.x < inner_w - PIN
        && at.y > TOP_STRIP + PIN
        && at.y < inner_h - BOTTOM_STRIP - PIN;
    pin.display = if inside { Display::None } else { Display::Flex };
    let [left, top] = edge(offset.normalize_or(Vec2::NEG_Y), EDGE_PIN);
    pin.left = Val::Px(left);
    pin.top = Val::Px(top);
}

/// The route number a freeway goes by, which its signs show and its name in
/// the map often is not, and the color of its shield. The Sinclair Freeway
/// changes number where it crosses US 101, `z` m south of the map's middle.
fn number(name: &str, z: f64) -> Option<(&str, Color)> {
    const CROSSING: f64 = -560.0;
    let (kind, number) = match name {
        "Bayshore Freeway" => ("US", "101"),
        "Guadalupe Freeway" | "Guadalupe Parkway" => ("CA", "87"),
        "Nimitz Freeway" => ("I", "880"),
        "Junipero Serra Freeway" => ("I", "280"),
        "West Valley Freeway" => ("CA", "85"),
        "Southbay Freeway" => ("CA", "237"),
        "Sinclair Freeway" if z > CROSSING => ("I", "280"),
        "Sinclair Freeway" => ("I", "680"),
        _ => name.split_once(' ')?,
    };
    let color = match kind {
        "I" => Color::srgb(0.1, 0.27, 0.62),
        "US" => Color::srgb(0.16, 0.17, 0.19),
        "CA" => Color::srgb(0.0, 0.4, 0.24),
        _ => return None,
    };
    Some((number, color))
}

/// Puts the numbers of the freeways near the car along them.
fn shields(
    mut commands: Commands,
    player: Res<Player>,
    roads: Res<Filed>,
    frame: Single<Entity, With<Frame>>,
    up: Query<(Entity, &Shield)>,
) {
    let (near, keep) = around(&player);
    for (shield, _) in up.iter().filter(|(_, s)| !keep.contains(s.1)) {
        commands.entity(shield).despawn();
    }
    for (k, shield) in roads.shields().iter().enumerate() {
        if !near.contains(shield.at) || up.iter().any(|(_, s)| s.0 == k) {
            continue;
        }
        let sign = sign(&shield.number, shield.color, PositionType::Absolute);
        let sign = commands.spawn((Shield(k, shield.at), sign)).id();
        // Over the map, the frame's first child, and under its pins.
        commands.entity(*frame).insert_child(1, sign);
    }
}

/// A freeway's shield, laid out beside its fellows or placed on its own.
pub(crate) fn sign(number: &str, color: Color, position_type: PositionType) -> impl Bundle {
    let px = Val::Px;
    (
        Pickable::IGNORE,
        Node {
            position_type,
            width: px(SHIELD.x),
            height: px(SHIELD.y),
            flex_shrink: 0.0,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border: UiRect::all(px(1.5)),
            border_radius: BorderRadius::all(px(6.0)),
            ..default()
        },
        BorderColor::all(Color::WHITE),
        BackgroundColor(color),
        children![(
            Pickable::IGNORE,
            Text::new(number),
            TextFont {
                font: crate::hud::BOLD.into(),
                font_size: 15.0.into(),
                ..default()
            },
            TextColor(Color::WHITE),
        )],
    )
}

/// Keeps the freeways' numbers upright at their places on the map.
fn place_shields(
    player: Res<Player>,
    fixed: Res<Time<Fixed>>,
    camera: Single<&Projection, With<MapCamera>>,
    mut shields: Query<(&Shield, &mut Node)>,
) {
    let Some(meters_per_point) = scale(*camera) else {
        return;
    };
    for (&Shield(_, at), mut node) in &mut shields {
        let p = on_frame(&player, &fixed, at, meters_per_point);
        let half = SHIELD / 2.0;
        // Never on the car itself.
        let car = Vec2::new((WIDTH - 4.0) / 2.0, (HEIGHT - 4.0) * (1.0 - CAR_AT));
        let inside = (p - car).abs().cmpgt(half + CAR / 2.0).any()
            && p.cmpgt(Vec2::new(0.0, TOP_STRIP) + half).all()
            && p.cmplt(Vec2::new(WIDTH - 4.0, HEIGHT - 4.0 - BOTTOM_STRIP) - half)
                .all();
        // Off the map a shield is left as it is, so its layout is not redone.
        if inside {
            node.display = Display::Flex;
            (node.left, node.top) = (Val::Px(p.x - half.x), Val::Px(p.y - half.y));
        } else if node.display != Display::None {
            node.display = Display::None;
        }
    }
}

/// Meters of map to a point of the frame.
fn scale(camera: &Projection) -> Option<f32> {
    match camera {
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::FixedVertical { viewport_height },
            ..
        }) => Some(viewport_height / HEIGHT),
        _ => None,
    }
}

/// Where a point of the map plane lies in the frame, points: x right, y down.
fn on_frame(player: &Player, fixed: &Time<Fixed>, at: Vec2, meters_per_point: f32) -> Vec2 {
    let (pos, rot) = player.pose(fixed.overstep_fraction_f64());
    let yaw = route::yaw_of(rot * DVec3::NEG_Z) as f32;
    let v = Vec2::from_angle(-yaw).rotate(at - flat(pos)) / meters_per_point;
    Vec2::new((WIDTH - 4.0) / 2.0, (HEIGHT - 4.0) * (1.0 - CAR_AT)) + Vec2::new(v.x, -v.y)
}

/// Meters of map from top to bottom at a speed in m/s.
fn zoom(speed: f32) -> f32 {
    let t = (speed / FAST).clamp(0.0, 1.0);
    NEAR_VIEW + (FAR_VIEW - NEAR_VIEW) * t * t * (3.0 - 2.0 * t)
}

/// Where a marker `size` points across goes so it sits on the edge of the
/// map between the strips, in direction `dir` from the car on screen (x
/// right, y down), as left and top inside the frame. North lies at
/// `(sin yaw, -cos yaw)`: yaw 0 faces north and positive yaw turns left.
fn edge(dir: Vec2, size: f32) -> [f32; 2] {
    let (inner_w, inner_h) = (WIDTH - 4.0, HEIGHT - 4.0);
    let car = Vec2::new(inner_w / 2.0, inner_h * (1.0 - CAR_AT));
    let inset = size / 2.0 + 4.0;
    let reach = |d: f32, lo: f32, hi: f32| {
        if d > 1e-6 {
            (hi - inset) / d
        } else if d < -1e-6 {
            (lo + inset) / d
        } else {
            f32::INFINITY
        }
    };
    let (top, bottom) = (TOP_STRIP, inner_h - BOTTOM_STRIP);
    let t = reach(dir.x, -car.x, inner_w - car.x).min(reach(dir.y, top - car.y, bottom - car.y));
    let at = car + dir * t - Vec2::splat(size / 2.0);
    [at.x, at.y]
}

/// A world point on the map plane: east is +X, north is +Y.
pub(crate) fn flat(p: DVec3) -> Vec2 {
    Vec2::new(p.x as f32, -p.z as f32)
}

/// Flat triangles with a color per vertex, on the map plane.
#[derive(Default)]
pub(crate) struct Shapes {
    /// How far out they are seen from (see `roads::level`).
    level: u8,
    positions: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
    indices: Vec<u32>,
}

impl Shapes {
    fn vertex(&mut self, p: Vec2, z: f32, color: Color) -> u32 {
        self.positions.push([p.x, p.y, z]);
        self.colors.push(color.to_linear().to_f32_array());
        (self.positions.len() - 1) as u32
    }

    /// A fan from `middle` round `rim`, which must be star-shaped about it.
    fn fan(&mut self, middle: Vec2, rim: &[Vec2], z: f32, color: Color) {
        let first = self.vertex(middle, z, color);
        for p in rim {
            self.vertex(*p, z, color);
        }
        let n = rim.len() as u32;
        for k in 0..n {
            self.indices
                .extend([first, first + 1 + k, first + 1 + (k + 1) % n]);
        }
    }

    /// A simple polygon of world `(x, z)` points.
    fn polygon(&mut self, outline: &[DVec2], z: f32, color: Color) {
        let first = self.positions.len() as u32;
        for p in outline {
            self.vertex(Vec2::new(p.x as f32, -p.y as f32), z, color);
        }
        for [a, b, c] in triangulate(outline) {
            self.indices
                .extend([first + a as u32, first + b as u32, first + c as u32]);
        }
    }

    /// A band `half` wide on each side of `line`, with mitred bends.
    pub(crate) fn band(&mut self, line: &[Vec2], half: f32, z: f32, color: Color) {
        let mut points: Vec<Vec2> = Vec::with_capacity(line.len());
        for &p in line {
            if points.last().is_none_or(|q| q.distance(p) > 0.05) {
                points.push(p);
            }
        }
        if points.len() < 2 {
            return;
        }
        let n = points.len();
        let first = self.positions.len() as u32;
        for k in 0..n {
            let into = (points[k] - points[k.saturating_sub(1)]).normalize_or_zero();
            let out = (points[(k + 1).min(n - 1)] - points[k]).normalize_or_zero();
            // The ends have one piece; bends average their two.
            let along = if out == Vec2::ZERO { into } else { out };
            let side = (into + out).normalize_or(along).perp();
            // Long mitres on sharp bends are cut short.
            let mitre = half / side.dot(along.perp()).max(0.5);
            self.vertex(points[k] + side * mitre, z, color);
            self.vertex(points[k] - side * mitre, z, color);
        }
        for k in 0..n as u32 - 1 {
            let (a, b) = (first + 2 * k, first + 2 * k + 2);
            self.indices.extend([a, a + 1, b + 1, a, b + 1, b]);
        }
    }

    pub(crate) fn into_mesh(self) -> Option<Mesh> {
        (!self.indices.is_empty()).then(|| {
            // Only the graphics card keeps it.
            Mesh::new(
                PrimitiveTopology::TriangleList,
                RenderAssetUsages::RENDER_WORLD,
            )
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
            .with_inserted_indices(Indices::U32(self.indices))
        })
    }
}

/// A road as a band at its real width, carried on level with the middle of
/// the nodes at both ends so it meets the roads there without a gap.
fn road(shapes: &mut Shapes, graph: &RoadGraph, segment: &Segment) {
    let (color, mut z, narrowest) = style(segment.class);
    if segment.bridge {
        z += Z_BRIDGE;
    }
    let mut line: Vec<Vec2> = segment.centerline.iter().map(|&p| flat(p)).collect();
    if line.len() < 2 {
        return;
    }
    // Straight on as far as the node, never sideways toward it: on a road
    // split in two, the node lies between the halves.
    let reach = |end: Vec2, before: Vec2, node: u32| {
        let dir = (end - before).normalize_or_zero();
        let ahead = (flat(graph.nodes[node as usize].pos) - end).dot(dir);
        (ahead > 0.05).then(|| end + dir * ahead)
    };
    if let Some(p) = reach(line[0], line[1], segment.from) {
        line.insert(0, p);
    }
    let n = line.len();
    if let Some(p) = reach(line[n - 1], line[n - 2], segment.to) {
        line.push(p);
    }
    if shapes.level > 0 {
        thin(&mut line, f32::from(shapes.level).exp2() * 2.0);
    }
    let narrowest = narrowest * roads::widened(segment.class, shapes.level);
    shapes.band(&line, segment.width.max(narrowest) / 2.0, z, color);
}

/// Leaves out the points of `line` less than `apart` from the last one kept,
/// but not its ends.
fn thin(line: &mut Vec<Vec2>, apart: f32) {
    let (mut k, end) = (0, line.len() - 1);
    let mut kept = line[0];
    line.retain(|&p| {
        let keep = k == 0 || k == end || p.distance(kept) >= apart;
        if keep {
            kept = p;
        }
        k += 1;
        keep
    });
}

/// The paved area of an intersection, in the color of the most important
/// street through it: freeways only when nothing else meets there, since a
/// ramp's end belongs to the street it joins.
fn junction(shapes: &mut Shapes, graph: &RoadGraph, id: usize) {
    let node = &graph.nodes[id];
    if node.outline.len() < 3 {
        return;
    }
    let classes = node
        .segments
        .iter()
        .map(|&s| graph.segments[s as usize].class);
    let freeway = |c: &RoadClass| matches!(c, RoadClass::Motorway | RoadClass::Ramp);
    let rank = |c: &RoadClass| (!freeway(c), style(*c).1.to_bits());
    let Some(class) = classes.max_by_key(rank) else {
        return;
    };
    let (color, z, _) = style(class);
    shapes.polygon(&node.outline, z, color);
}

/// Points round a circle.
fn circle(at: Vec2, r: f32) -> Vec<Vec2> {
    (0..16)
        .map(|k| at + Vec2::from_angle(k as f32 / 16.0 * TAU) * r)
        .collect()
}

/// A signal: a yellow dot in a dark ring.
fn signal(shapes: &mut Shapes, at: Vec2) {
    shapes.fan(
        at,
        &circle(at, 4.2),
        Z_SIGNAL,
        Color::srgb(0.06, 0.06, 0.07),
    );
    shapes.fan(
        at,
        &circle(at, 2.6),
        Z_SIGNAL + 0.1,
        Color::srgb(1.0, 0.8, 0.25),
    );
}

/// An arrow one unit tall pointing up the map, its middle at the origin.
pub(crate) fn arrow_mesh() -> Mesh {
    let mut shapes = Shapes::default();
    let tip = [(0.0, 0.5), (0.38, -0.5), (0.0, -0.26), (-0.38, -0.5)].map(Vec2::from);
    for p in tip {
        shapes.vertex(p, 0.0, Color::WHITE);
    }
    shapes.indices.extend([0, 1, 2, 0, 2, 3]);
    shapes.into_mesh().expect("the arrow has triangles")
}

/// The shapes of the map tiles near the car, made on a thread of their own
/// and drawn one mesh per tile.
#[derive(Resource)]
struct MapTiles {
    requests: mpsc::Sender<(TileId, Arc<Tile>)>,
    results: Mutex<mpsc::Receiver<(TileId, Option<Mesh>)>>,
    wanted: HashSet<TileId>,
    spawned: HashMap<TileId, Entity>,
    material: Option<Handle<ColorMaterial>>,
}

impl MapTiles {
    fn new() -> Self {
        let (requests, jobs) = mpsc::channel::<(TileId, Arc<Tile>)>();
        let (done, results) = mpsc::channel();
        std::thread::Builder::new()
            .name("minimap shapes".into())
            .spawn(move || {
                for (id, tile) in jobs {
                    if done.send((id, tile_mesh(&tile))).is_err() {
                        break;
                    }
                }
            })
            .expect("the minimap shapes thread starts");
        Self {
            requests,
            results: Mutex::new(results),
            wanted: HashSet::new(),
            spawned: HashMap::new(),
            material: None,
        }
    }
}

/// The flat shapes of one tile's ground cover, rails and buildings.
fn tile_mesh(tile: &Tile) -> Option<Mesh> {
    let mut shapes = Shapes::default();
    for area in &tile.areas {
        let (color, z) = cover(area.kind);
        shapes.polygon(&area.outline, z, color);
    }
    for rail in &tile.rails {
        let (color, z, half) = track(rail.kind);
        let line: Vec<Vec2> = rail
            .path
            .iter()
            .map(|p| Vec2::new(p.x as f32, -p.y as f32))
            .collect();
        shapes.band(&line, half, z, color);
    }
    for b in &tile.buildings {
        shapes.polygon(&b.footprint, Z_BUILDING, building());
    }
    shapes.into_mesh()
}

fn load_tiles(
    mut commands: Commands,
    player: Res<Player>,
    loaded: Res<Tiles>,
    mut tiles: ResMut<MapTiles>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let (x, z) = (player.now.pos.x, player.now.pos.z);
    let MapTiles {
        requests,
        results,
        wanted,
        spawned,
        material,
        ..
    } = &mut *tiles;
    for (&id, tile) in &loaded.0 {
        if distance(id, x, z) <= LOAD && wanted.insert(id) {
            // A failed worker just leaves the map with only its roads.
            let _ = requests.send((id, tile.clone()));
        }
    }
    wanted.retain(|&id| {
        let keep = distance(id, x, z) <= UNLOAD && loaded.0.contains_key(&id);
        if !keep {
            if let Some(entity) = spawned.remove(&id) {
                commands.entity(entity).despawn();
            }
        }
        keep
    });
    let material = material.get_or_insert_with(|| materials.add(Color::WHITE));
    while let Ok((id, mesh)) = results.get_mut().unwrap().try_recv() {
        if !wanted.contains(&id) || spawned.contains_key(&id) {
            continue;
        }
        if let Some(mesh) = mesh {
            let entity = commands
                .spawn((
                    Mesh2d(meshes.add(mesh)),
                    MeshMaterial2d(material.clone()),
                    RenderLayers::layer(OWN),
                ))
                .id();
            spawned.insert(id, entity);
        }
    }
}

/// Meters from `(x, z)` to the nearest point of a tile.
fn distance((tx, tz): TileId, x: f64, z: f64) -> f64 {
    let gap = |p: f64, t: i32| {
        let start = f64::from(t) * TILE_SIZE;
        (start - p).max(p - start - TILE_SIZE).max(0.0)
    };
    gap(x, tx).hypot(gap(z, tz))
}

/// Splits a simple polygon into triangles by ear clipping. A self-touching
/// outline keeps the triangles found before it got stuck.
fn triangulate(points: &[DVec2]) -> Vec<[usize; 3]> {
    let n = points.len();
    if n < 3 {
        return Vec::new();
    }
    let turn =
        |a: usize, b: usize, c: usize| (points[b] - points[a]).perp_dot(points[c] - points[a]);
    let area: f64 = (0..n)
        .map(|i| points[i].perp_dot(points[(i + 1) % n]))
        .sum();
    // Counter-clockwise, so an ear turns left.
    let mut left: Vec<usize> = if area > 0.0 {
        (0..n).collect()
    } else {
        (0..n).rev().collect()
    };
    let mut triangles = Vec::with_capacity(n - 2);
    while left.len() > 3 {
        let m = left.len();
        let corner = |k: usize| (left[(k + m - 1) % m], left[k], left[(k + 1) % m]);
        let ear = (0..m).find(|&k| {
            let (a, b, c) = corner(k);
            turn(a, b, c) > 0.0
                && !left.iter().any(|&p| {
                    ![a, b, c].contains(&p)
                        && turn(a, b, p) >= 0.0
                        && turn(b, c, p) >= 0.0
                        && turn(c, a, p) >= 0.0
                })
        });
        let Some(k) = ear else { return triangles };
        let (a, b, c) = corner(k);
        triangles.push([a, b, c]);
        left.remove(k);
    }
    triangles.push([left[0], left[1], left[2]]);
    triangles
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn freeways_go_by_their_numbers() {
        let of = |name, z| number(name, z).map(|(n, _)| n);
        assert_eq!(of("Sinclair Freeway", 1_000.0), Some("280"));
        assert_eq!(of("Sinclair Freeway", -4_400.0), Some("680"));
        assert_eq!(of("Bayshore Freeway", 0.0), Some("101"));
        assert_eq!(
            (of("I 880", 0.0), of("CA 17", 0.0)),
            (Some("880"), Some("17"))
        );
        assert_eq!((of("Story Road", 0.0), of("", 0.0)), (None, None));
    }

    #[test]
    fn triangulates_an_l_shape_exactly() {
        // An L of three unit squares, wound both ways.
        let l: Vec<DVec2> = [(0., 0.), (2., 0.), (2., 1.), (1., 1.), (1., 2.), (0., 2.)]
            .map(DVec2::from)
            .to_vec();
        for outline in [l.clone(), l.into_iter().rev().collect()] {
            let triangles = triangulate(&outline);
            assert_eq!(triangles.len(), 4);
            let area: f64 = triangles
                .iter()
                .map(|&[a, b, c]| (outline[b] - outline[a]).perp_dot(outline[c] - outline[a]) / 2.0)
                .sum();
            assert!((area - 3.0).abs() < 1e-9, "{area}");
        }
    }

    #[test]
    fn ground_cover_lies_under_buildings_and_light_rail_over_roads() {
        let square = [(0., 0.), (20., 0.), (20., 20.), (0., 20.)].map(DVec2::from);
        let tile = Tile {
            tx: 0,
            tz: 0,
            terrain: pitstop_map::tile::HeightGrid {
                n: 2,
                cell: 512.0,
                heights: vec![0.0; 4],
            },
            buildings: vec![pitstop_map::tile::Building {
                footprint: square.to_vec(),
                base_y: 0.0,
                height: 10.0,
                kind: Default::default(),
                name: None,
            }],
            trees: Vec::new(),
            lights: Vec::new(),
            areas: vec![pitstop_map::tile::Area {
                kind: AreaKind::Park,
                outline: square.map(|p| p + 30.0).to_vec(),
                name: None,
            }],
            rails: vec![pitstop_map::tile::Rail {
                kind: RailKind::LightRail,
                path: vec![DVec2::ZERO, DVec2::new(100.0, 0.0)],
            }],
        };
        let mesh = tile_mesh(&tile).unwrap();
        let Some(bevy::mesh::VertexAttributeValues::Float32x3(points)) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("no positions");
        };
        let depths: HashSet<u32> = points.iter().map(|p| p[2].to_bits()).collect();
        let park = cover(AreaKind::Park).1;
        assert!(park < Z_BUILDING && Z_BUILDING < style(RoadClass::Residential).1);
        assert!(Z_LIGHT_RAIL > style(RoadClass::Arterial).1);
        for z in [park, Z_BUILDING, Z_LIGHT_RAIL] {
            assert!(depths.contains(&z.to_bits()), "{z}");
        }
    }

    #[test]
    fn zooms_out_with_speed() {
        assert_eq!(zoom(0.0), NEAR_VIEW);
        assert_eq!(zoom(100.0), FAR_VIEW);
        assert!(zoom(10.0) < zoom(20.0));
    }

    #[test]
    fn north_marker_sits_on_the_edge_toward_north() {
        let size = 22.0;
        let middle =
            |yaw: f32| Vec2::from(edge(Vec2::new(yaw.sin(), -yaw.cos()), size)) + size / 2.0;
        // Facing north, north is straight up from the car, under the top strip.
        let up = middle(0.0);
        assert!((up.x - (WIDTH - 4.0) / 2.0).abs() < 0.01);
        assert!(up.y > TOP_STRIP + size / 2.0 && up.y < TOP_STRIP + size);
        // Facing west, north is to the right; facing east, to the left.
        assert!(middle(std::f32::consts::FRAC_PI_2).x > WIDTH - 30.0);
        assert!(middle(-std::f32::consts::FRAC_PI_2).x < 30.0);
        // Facing south, north is below the car, over the bottom strip.
        let down = middle(std::f32::consts::PI).y;
        assert!(
            down < HEIGHT - BOTTOM_STRIP - size / 2.0 && down > HEIGHT - BOTTOM_STRIP - 2.0 * size
        );
    }

    #[test]
    fn roads_reach_their_nodes() {
        let graph = pitstop_map::fixtures::grid_city(2);
        let mut shapes = Shapes::default();
        road(&mut shapes, &graph, &graph.segments[0]);
        // Two points each for the two nodes and the two centerline ends.
        assert_eq!(shapes.positions.len(), 8);
        let node = flat(graph.nodes[graph.segments[0].from as usize].pos);
        let start = Vec2::new(shapes.positions[0][0], shapes.positions[0][1]);
        assert!(start.distance(node) <= 7.0 / 2.0 + 0.01);

        // A node off to the side, as between the halves of a split road:
        // the band runs on straight and keeps its width.
        let mut graph = graph;
        graph.nodes[graph.segments[0].from as usize].pos.z += 5.0;
        let mut shapes = Shapes::default();
        road(&mut shapes, &graph, &graph.segments[0]);
        let y = -graph.segments[0].centerline[0].z as f32;
        assert!(shapes
            .positions
            .iter()
            .all(|p| (p[1] - y).abs() <= 3.5 + 0.01));
    }
}
