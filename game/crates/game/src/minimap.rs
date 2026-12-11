//! The mini-map in the bottom-right corner: a second camera looks straight
//! down on flat shapes of the roads and draws them into an image shown in
//! the corner. The map turns so the car points up, puts the car below the
//! middle to show more road ahead, and zooms out as the car speeds up.
//! Roads come from the road graph once at startup.

use crate::car::Player;
use crate::route;
use crate::world::{Roads, TileId};
use bevy::{
    asset::RenderAssetUsages,
    camera::{visibility::RenderLayers, RenderTarget, ScalingMode},
    math::DVec3,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
    render::{
        render_resource::TextureFormat,
        view::{DebandDither, Msaa, Tonemapping},
    },
};
use pitstop_map::{
    graph::{RoadClass, RoadGraph, Segment},
    tile::tile_of,
};
use std::collections::HashMap;

/// The frame on screen, in UI pixels, and its gap from the screen's corner.
pub const WIDTH: f32 = 340.0;
pub const HEIGHT: f32 = 300.0;
pub const MARGIN: f32 = 24.0;
/// The strips along the top and bottom of the frame that carry street names.
pub const TOP_STRIP: f32 = 32.0;
pub const BOTTOM_STRIP: f32 = 38.0;
/// The image is drawn at twice the frame's size, so edges stay smooth.
const SHARPNESS: f32 = 2.0;
/// The car sits this share of the height up from the bottom of the map.
const CAR_AT: f32 = 0.36;
/// Meters of map from top to bottom when stopped and at full speed, and the
/// speed that counts as full, m/s.
const NEAR_VIEW: f32 = 240.0;
const FAR_VIEW: f32 = 760.0;
const FAST: f32 = 31.0;
/// Seconds for the zoom to settle after the speed changes.
const ZOOM_EASE: f32 = 1.2;
/// The car arrow is this tall on screen, UI pixels.
const ARROW: f32 = 15.0;
/// Minimap shapes live on their own render layer.
const LAYER: usize = 1;

/// Depth of each kind of shape: higher draws on top.
const Z_ARROW: f32 = 8.0;
/// Bridges lift this far above the roads they cross.
const Z_BRIDGE: f32 = 1.0;

pub fn background() -> Color {
    Color::srgb(0.115, 0.125, 0.14)
}

/// Color, depth and narrowest drawn width in meters of each road class.
fn style(class: RoadClass) -> (Color, f32, f32) {
    match class {
        RoadClass::Motorway => (Color::srgb(0.96, 0.7, 0.27), 2.5, 12.0),
        RoadClass::Ramp => (Color::srgb(0.84, 0.6, 0.25), 2.4, 6.0),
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

/// The car arrow's size against the one set by `ARROW`.
#[derive(Component)]
struct Arrow(f32);

#[derive(Component)]
struct North;

pub struct MinimapPlugin;

impl Plugin for MinimapPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, (spawn, roads))
            .add_systems(Update, follow);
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
        RenderLayers::layer(LAYER),
    ));

    // The car: a white arrow on a dark one a little larger.
    let arrow = meshes.add(arrow_mesh());
    for (color, scale, z) in [
        (Color::srgb(0.05, 0.05, 0.06), 1.35, 0.0),
        (Color::WHITE, 1.0, 0.1),
    ] {
        commands.spawn((
            Arrow(scale),
            Mesh2d(arrow.clone()),
            MeshMaterial2d(materials.add(color)),
            Transform::from_xyz(0.0, 0.0, Z_ARROW + z),
            RenderLayers::layer(LAYER),
        ));
    }

    let px = Val::Px;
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
                    TextFont::from_font_size(14.0),
                    TextColor(Color::srgb(1.0, 0.82, 0.3)),
                ));
        });
}

/// Builds the road shapes, one mesh per tile so the map camera skips those
/// out of view.
fn roads(
    mut commands: Commands,
    roads: Res<Roads>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let graph = &roads.0;
    let white = materials.add(Color::WHITE);
    let mut tiles: HashMap<TileId, Shapes> = HashMap::new();
    for segment in &graph.segments {
        let p = segment.centerline[0];
        road(tiles.entry(tile_of(p.x, p.z)).or_default(), graph, segment);
    }
    for roads in tiles.into_values() {
        if let Some(mesh) = roads.into_mesh() {
            commands.spawn((
                Mesh2d(meshes.add(mesh)),
                MeshMaterial2d(white.clone()),
                RenderLayers::layer(LAYER),
            ));
        }
    }
}

/// Keeps the map on the car, turned to its heading and zoomed for its speed,
/// and the north marker on the edge of the frame toward north.
#[allow(clippy::type_complexity)]
fn follow(
    player: Res<Player>,
    fixed: Res<Time<Fixed>>,
    time: Res<Time>,
    mut view: Local<Option<f32>>,
    mut camera: Single<(&mut Transform, &mut Projection), With<MapCamera>>,
    mut arrows: Query<(&Arrow, &mut Transform), Without<MapCamera>>,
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
    for (&Arrow(size), mut arrow) in &mut arrows {
        arrow.translation = at.extend(arrow.translation.z);
        arrow.rotation = Quat::from_rotation_z(yaw);
        arrow.scale = Vec3::splat(size * ARROW * meters_per_pixel);
    }
    let [left, top] = north_marker(yaw, 22.0);
    north.left = Val::Px(left);
    north.top = Val::Px(top);
}

/// Meters of map from top to bottom at a speed in m/s.
fn zoom(speed: f32) -> f32 {
    let t = (speed / FAST).clamp(0.0, 1.0);
    NEAR_VIEW + (FAR_VIEW - NEAR_VIEW) * t * t * (3.0 - 2.0 * t)
}

/// Where a marker `size` pixels across goes so it sits on the edge of the
/// map between the strips, in the direction of north from the car, as left
/// and top inside the frame. Yaw 0 faces north; positive yaw turns left,
/// which turns north to the right.
fn north_marker(yaw: f32, size: f32) -> [f32; 2] {
    let (inner_w, inner_h) = (WIDTH - 4.0, HEIGHT - 4.0);
    let car = Vec2::new(inner_w / 2.0, inner_h * (1.0 - CAR_AT));
    let dir = Vec2::new(yaw.sin(), -yaw.cos());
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
fn flat(p: DVec3) -> Vec2 {
    Vec2::new(p.x as f32, -p.z as f32)
}

/// Flat triangles with a color per vertex, on the map plane.
#[derive(Default)]
struct Shapes {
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

    /// A band `half` wide on each side of `line`, with mitred bends.
    fn band(&mut self, line: &[Vec2], half: f32, z: f32, color: Color) {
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

    fn into_mesh(self) -> Option<Mesh> {
        (!self.indices.is_empty()).then(|| {
            Mesh::new(
                PrimitiveTopology::TriangleList,
                RenderAssetUsages::default(),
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
    shapes.band(&line, segment.width.max(narrowest) / 2.0, z, color);
}

/// An arrow one unit tall pointing up the map, its middle at the origin.
fn arrow_mesh() -> Mesh {
    let mut shapes = Shapes::default();
    let tip = [(0.0, 0.5), (0.38, -0.5), (0.0, -0.26), (-0.38, -0.5)].map(Vec2::from);
    for p in tip {
        shapes.vertex(p, 0.0, Color::WHITE);
    }
    shapes.indices.extend([0, 1, 2, 0, 2, 3]);
    shapes.into_mesh().expect("the arrow has triangles")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zooms_out_with_speed() {
        assert_eq!(zoom(0.0), NEAR_VIEW);
        assert_eq!(zoom(100.0), FAR_VIEW);
        assert!(zoom(10.0) < zoom(20.0));
    }

    #[test]
    fn north_marker_sits_on_the_edge_toward_north() {
        let size = 22.0;
        let middle = |yaw: f32| Vec2::from(north_marker(yaw, size)) + size / 2.0;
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
