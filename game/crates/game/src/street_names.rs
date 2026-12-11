//! Street names on screen, on the mini-map's frame: the street the car is
//! on with the way it faces, and the next cross street ahead. And street
//! signs in the world, the way San José has them: a green sign on the
//! signal mast arm at signalized intersections, and elsewhere green blades
//! on posts at the corners, each naming a street.

use crate::car::{Lanes, Player};
use crate::minimap::{Frame, BOTTOM_STRIP, TOP_STRIP};
use crate::origin::{OriginFocus, WorldPos};
use crate::route;
use crate::world::{Roads, TileId};
use bevy::{
    asset::RenderAssetUsages,
    image::{ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    math::DVec3,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use pitstop_map::{
    graph::{Control, LaneId, NodeId, RoadClass, RoadGraph, SegId},
    index::LaneIndex,
    tile::{tile_of, TILE_SIZE},
};
use std::collections::HashMap;

pub struct StreetNamesPlugin;

impl Plugin for StreetNamesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Whereabouts>()
            .add_systems(Startup, (strips.after(crate::minimap::spawn), signs::setup))
            .add_systems(Update, (locate, show).chain())
            .add_systems(Update, signs::stream);
    }
}

/// Where the car is: the street under it, the next cross street ahead and
/// how far, and the way it faces.
#[derive(Resource, Default, Clone, PartialEq, Debug)]
pub struct Whereabouts {
    pub street: String,
    /// The cross street and meters to it.
    pub cross: Option<(String, f64)>,
    pub heading: &'static str,
}

/// The way a yaw faces, to the nearest of eight. Yaw 0 faces north and
/// positive yaw turns left.
pub fn compass(yaw: f64) -> &'static str {
    const POINTS: [&str; 8] = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"];
    let bearing = (-yaw).to_degrees().rem_euclid(360.0);
    POINTS[((bearing + 22.5) / 45.0) as usize % 8]
}

/// A street name the way signs write it: "West San Carlos Street" becomes
/// "W San Carlos St".
pub fn abbreviate(name: &str) -> String {
    const SUFFIXES: [(&str, &str); 17] = [
        ("Street", "St"),
        ("Avenue", "Ave"),
        ("Boulevard", "Blvd"),
        ("Road", "Rd"),
        ("Drive", "Dr"),
        ("Lane", "Ln"),
        ("Court", "Ct"),
        ("Place", "Pl"),
        ("Parkway", "Pkwy"),
        ("Expressway", "Expy"),
        ("Freeway", "Fwy"),
        ("Highway", "Hwy"),
        ("Circle", "Cir"),
        ("Terrace", "Ter"),
        ("Square", "Sq"),
        ("Alley", "Aly"),
        ("Plaza", "Plz"),
    ];
    let part = |part: &str| {
        let mut words: Vec<&str> = part.split_whitespace().collect();
        if words.len() >= 3 {
            if let Some(d) = ["North", "South", "East", "West"]
                .iter()
                .position(|&w| w == words[0])
            {
                words[0] = ["N", "S", "E", "W"][d];
            }
        }
        if words.len() >= 2 {
            if words[0] == "Mount" {
                words[0] = "Mt";
            }
            let last = words.len() - 1;
            if let Some(&(_, short)) = SUFFIXES.iter().find(|(long, _)| *long == words[last]) {
                words[last] = short;
            }
        }
        words.join(" ")
    };
    name.split('/')
        .map(part)
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join(" / ")
}

/// The drive lane under the car and how far along it, when the car is on it
/// and faces its way; `None` in the middle of an intersection or off the road.
fn on_lane(graph: &RoadGraph, lanes: &LaneIndex, pos: DVec3, yaw: f64) -> Option<(LaneId, f64)> {
    let (lane, along) = lanes.nearest(pos, yaw)?;
    let (at, dir) = route::at(&graph.lanes[lane as usize].path, f64::from(along));
    let facing = DVec3::new(-yaw.sin(), 0.0, -yaw.cos());
    let near = at.with_y(0.0).distance(pos.with_y(0.0)) < 12.0;
    (near && dir.dot(facing) > 0.8).then_some((lane, f64::from(along)))
}

/// The direction a segment leaves a node in, on the ground plane.
fn leaving(graph: &RoadGraph, segment: SegId, node: NodeId) -> DVec3 {
    let line = &graph.segments[segment as usize].centerline;
    let (a, b) = if graph.segments[segment as usize].from == node {
        (line[0], line[1])
    } else {
        (line[line.len() - 1], line[line.len() - 2])
    };
    (b - a).with_y(0.0).normalize_or_zero()
}

/// The street crossing at a node for traffic arriving on `from` heading
/// `ahead`: the named street meeting it most squarely, never a freeway or
/// the street itself, nor one that runs on nearly straight.
fn cross_at(graph: &RoadGraph, node: NodeId, from: SegId, ahead: DVec3) -> Option<String> {
    let street = abbreviate(&graph.segments[from as usize].name);
    graph.nodes[node as usize]
        .segments
        .iter()
        .filter(|&&s| s != from)
        .filter_map(|&s| {
            let segment = &graph.segments[s as usize];
            let name = abbreviate(&segment.name);
            let freeway = matches!(segment.class, RoadClass::Motorway | RoadClass::Ramp);
            let along = leaving(graph, s, node).dot(ahead).abs();
            (!name.is_empty() && name != street && !freeway && along < 0.8).then_some((along, name))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, name)| name)
}

/// The next cross street going straight on from `along` meters into `lane`,
/// and meters to the middle of its intersection, within `range` meters.
fn next_cross(
    graph: &RoadGraph,
    mut lane: LaneId,
    along: f64,
    range: f64,
) -> Option<(String, f64)> {
    let mut gone = -along;
    loop {
        let l = &graph.lanes[lane as usize];
        gone += f64::from(l.length);
        let segment = &graph.segments[l.segment as usize];
        let node = if l.forward { segment.to } else { segment.from };
        let (end, before) = (l.path[l.path.len() - 1], l.path[l.path.len() - 2]);
        let middle = gone
            + end
                .with_y(0.0)
                .distance(graph.nodes[node as usize].pos.with_y(0.0));
        if middle > range {
            return None;
        }
        let ahead = (end - before).with_y(0.0).normalize_or_zero();
        if let Some(name) = cross_at(graph, node, l.segment, ahead) {
            return Some((name, middle));
        }
        let way = route::next(graph, lane, 0)?;
        gone += f64::from(way.length);
        lane = way.to;
    }
}

/// Updates the whereabouts from the car. Between lanes, in the middle of an
/// intersection, the street and cross street stay as they were.
fn locate(
    player: Res<Player>,
    roads: Res<Roads>,
    lanes: Res<Lanes>,
    mut whereabouts: ResMut<Whereabouts>,
) {
    let (pos, yaw) = (player.now.pos, player.yaw());
    let mut now = whereabouts.clone();
    now.heading = compass(yaw);
    let graph = &roads.0;
    if let Some((lane, along)) = on_lane(graph, &lanes.0, pos, yaw) {
        let segment = &graph.segments[graph.lanes[lane as usize].segment as usize];
        now.street = match abbreviate(&segment.name) {
            name if !name.is_empty() => name,
            _ if segment.class == RoadClass::Ramp => "Ramp".into(),
            _ => String::new(),
        };
        now.cross = next_cross(graph, lane, along, 1_600.0);
    }
    whereabouts.set_if_neq(now);
}

#[derive(Component)]
enum Label {
    Heading,
    Street,
    Cross,
    Distance,
}

#[derive(Component)]
struct CrossStrip;

/// The two strips on the mini-map: the cross street ahead along the top,
/// and the heading and street along the bottom.
fn strips(mut commands: Commands, frame: Single<Entity, With<Frame>>) {
    let px = Val::Px;
    let shade = BackgroundColor(Color::srgba(0.02, 0.02, 0.03, 0.72));
    let strip = |top: bool, height: f32| Node {
        position_type: PositionType::Absolute,
        top: if top { px(0.0) } else { Val::Auto },
        bottom: if top { Val::Auto } else { px(0.0) },
        width: Val::Percent(100.0),
        height: px(height),
        padding: UiRect::horizontal(px(10.0)),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::SpaceBetween,
        column_gap: px(8.0),
        ..default()
    };
    let text = |label: Label, size: f32, color: Color| {
        (
            label,
            Text::new(""),
            TextFont::from_font_size(size),
            TextColor(color),
            TextLayout::no_wrap(),
        )
    };
    let grey = Color::srgb(0.7, 0.72, 0.75);
    commands.entity(*frame).with_children(|frame| {
        frame
            .spawn((CrossStrip, strip(true, TOP_STRIP), shade))
            .with_children(|strip| {
                strip
                    .spawn(Node {
                        align_items: AlignItems::Center,
                        column_gap: px(8.0),
                        ..default()
                    })
                    .with_children(|row| {
                        row.spawn((
                            Text::new("NEXT"),
                            TextFont::from_font_size(12.0),
                            TextColor(grey),
                        ));
                        row.spawn(text(Label::Cross, 17.0, Color::WHITE));
                    });
                strip.spawn(text(Label::Distance, 15.0, grey));
            });
        frame
            .spawn((
                Node {
                    justify_content: JustifyContent::FlexStart,
                    ..strip(false, BOTTOM_STRIP)
                },
                shade,
            ))
            .with_children(|strip| {
                strip
                    .spawn((
                        Node {
                            min_width: px(34.0),
                            padding: UiRect::axes(px(5.0), px(2.0)),
                            justify_content: JustifyContent::Center,
                            border_radius: BorderRadius::all(px(4.0)),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(1.0, 0.82, 0.3)),
                    ))
                    .with_child(text(Label::Heading, 16.0, Color::srgb(0.08, 0.08, 0.09)));
                strip.spawn(text(Label::Street, 19.0, Color::WHITE));
            });
    });
}

/// Meters as a driver in the US reads them: feet up to 1,000, then miles.
pub fn distance(meters: f64) -> String {
    let feet = meters / 0.3048;
    if feet < 1_000.0 {
        format!("{} ft", ((feet / 50.0).round() * 50.0).max(50.0))
    } else {
        format!("{:.1} mi", meters / 1_609.344)
    }
}

fn show(
    whereabouts: Res<Whereabouts>,
    mut labels: Query<(&Label, &mut Text)>,
    mut strip: Single<&mut Visibility, With<CrossStrip>>,
) {
    if !whereabouts.is_changed() {
        return;
    }
    let w = &*whereabouts;
    for (label, mut text) in &mut labels {
        let wanted = match (label, &w.cross) {
            (Label::Heading, _) => w.heading.to_string(),
            (Label::Street, _) => w.street.clone(),
            (Label::Cross, Some((name, _))) => name.clone(),
            (Label::Distance, Some((_, meters))) => distance(*meters),
            _ => String::new(),
        };
        if text.0 != wanted {
            text.0 = wanted;
        }
    }
    strip.set_if_neq(if w.cross.is_some() {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    });
}

mod signs {
    //! Street-name signs: per tile one mesh of every sign, blade and post in
    //! it, all drawn from one small texture.

    use super::*;

    /// Cap height of the lettering on mast arms and on blades, m.
    const MAST_CAP: f32 = 0.42;
    const BLADE_CAP: f32 = 0.3;
    /// Height of the underside of the mast arm, m; matches the signal heads.
    const ARM: f32 = 6.22;
    /// Blades sit this high on a post this tall, m.
    const POST: f32 = 3.3;
    const UPPER_BLADE: f32 = 3.05;
    /// Walk from the curb to the post, m.
    const SIDEWALK: f64 = 1.6;
    /// Tiles whose nearest point is this close to the camera show their
    /// signs; beyond the second distance they go, m.
    const SHOW: f64 = 450.0;
    const HIDE: f64 = 650.0;

    /// One sign: lettering centered at `center`, reading along `right` for
    /// someone facing it; its front faces `right` turned a quarter clockwise
    /// seen from above.
    pub struct Sign {
        pub center: Vec3,
        pub right: Vec3,
        pub cap: f32,
        pub text: String,
        /// Lettered on both faces; otherwise the back is bare metal.
        pub both_sides: bool,
        /// Wider signs squeeze their letters, m.
        pub widest: f32,
    }

    /// A post from the ground up, `POST` meters tall.
    pub struct Post(pub Vec3);

    #[derive(Resource)]
    pub struct Signs {
        tiles: HashMap<TileId, (Vec<Sign>, Vec<Post>)>,
        spawned: HashMap<TileId, Entity>,
        material: Handle<StandardMaterial>,
    }

    pub fn setup(
        mut commands: Commands,
        roads: Res<Roads>,
        mut images: ResMut<Assets<Image>>,
        mut materials: ResMut<Assets<StandardMaterial>>,
    ) {
        let material = materials.add(StandardMaterial {
            base_color_texture: Some(images.add(atlas())),
            perceptual_roughness: 0.5,
            ..default()
        });
        commands.insert_resource(Signs {
            tiles: place(&roads.0),
            spawned: HashMap::new(),
            material,
        });
    }

    /// Spawns the signs of tiles coming near the camera, a few per frame,
    /// and drops those of tiles left behind.
    pub fn stream(
        mut commands: Commands,
        focus: Single<&WorldPos, With<OriginFocus>>,
        mut signs: ResMut<Signs>,
        mut meshes: ResMut<Assets<Mesh>>,
    ) {
        let (x, z) = (focus.0.x, focus.0.z);
        let Signs {
            tiles,
            spawned,
            material,
        } = &mut *signs;
        spawned.retain(|&id, entity| {
            let keep = gap(id, x, z) <= HIDE;
            if !keep {
                commands.entity(*entity).despawn();
            }
            keep
        });
        let (cx, cz) = tile_of(x, z);
        let reach = (SHOW / TILE_SIZE).ceil() as i32;
        let mut built = 0;
        for tx in cx - reach..=cx + reach {
            for tz in cz - reach..=cz + reach {
                let id = (tx, tz);
                if built >= 4 || spawned.contains_key(&id) || gap(id, x, z) > SHOW {
                    continue;
                }
                let Some((list, posts)) = tiles.get(&id) else {
                    continue;
                };
                built += 1;
                let mesh = meshes.add(build(list, posts));
                let corner = DVec3::new(f64::from(tx), 0.0, f64::from(tz)) * TILE_SIZE;
                let entity = commands
                    .spawn((
                        WorldPos(corner),
                        Transform::default(),
                        Mesh3d(mesh),
                        MeshMaterial3d(material.clone()),
                    ))
                    .id();
                spawned.insert(id, entity);
            }
        }
    }

    /// Meters from `(x, z)` to the nearest point of a tile.
    fn gap((tx, tz): TileId, x: f64, z: f64) -> f64 {
        let gap = |p: f64, t: i32| {
            let start = f64::from(t) * TILE_SIZE;
            (start - p).max(p - start - TILE_SIZE).max(0.0)
        };
        gap(x, tx).hypot(gap(z, tz))
    }

    /// Every sign and post of the map, by tile, relative to the tile's corner.
    pub fn place(graph: &RoadGraph) -> HashMap<TileId, (Vec<Sign>, Vec<Post>)> {
        let mut tiles: HashMap<TileId, (Vec<Sign>, Vec<Post>)> = HashMap::new();
        for (id, node) in graph.nodes.iter().enumerate() {
            let id = id as NodeId;
            let tile = tile_of(node.pos.x, node.pos.z);
            let corner = DVec3::new(f64::from(tile.0), 0.0, f64::from(tile.1)) * TILE_SIZE;
            let entry = tiles.entry(tile).or_default();
            match node.control {
                Control::Signal(_) => entry.0.extend(mast_signs(graph, id, corner)),
                Control::Closure => {}
                _ => {
                    for (post, signs) in blades(graph, id, corner) {
                        entry.1.push(post);
                        entry.0.extend(signs);
                    }
                }
            }
        }
        tiles.retain(|_, (signs, posts)| !signs.is_empty() || !posts.is_empty());
        tiles
    }

    /// One sign per signalized approach, on the mast arm between the pole
    /// and the signal head, naming the street crossing ahead. The arm's
    /// place follows `world::signals`.
    fn mast_signs(graph: &RoadGraph, id: NodeId, corner: DVec3) -> Vec<Sign> {
        let node = &graph.nodes[id as usize];
        let mut signs = Vec::new();
        for &s in &node.segments {
            let segment = &graph.segments[s as usize];
            let (arriving, end) = if segment.to == id {
                (
                    &segment.lanes_fwd,
                    segment.centerline[segment.centerline.len() - 1],
                )
            } else {
                (&segment.lanes_back, segment.centerline[0])
            };
            let Some(&lane) = arriving.first() else {
                continue;
            };
            let lane = &graph.lanes[lane as usize];
            if lane.outgoing.is_empty() {
                continue;
            }
            let (last, before) = (
                lane.path[lane.path.len() - 1],
                lane.path[lane.path.len() - 2],
            );
            let ahead = (last - before).with_y(0.0).normalize();
            let Some(name) = cross_at(graph, id, s, ahead) else {
                continue;
            };
            let right = DVec3::new(-ahead.z, 0.0, ahead.x);
            let across = 2.0 * (node.pos - end).dot(ahead);
            let pole = (end + ahead * across + right * (f64::from(segment.width) / 2.0 + 1.0))
                .with_y(node.pos.y);
            let reach = (pole - (last + ahead * across)).dot(right) as f32;
            // Clear of the pole and of the signal head at the arm's end.
            let (from, to) = (0.45, reach - 0.4);
            if to - from < 1.5 {
                continue;
            }
            let height = MAST_CAP * FACE + 2.0 * BORDER * MAST_CAP;
            signs.push(Sign {
                center: (pole - corner).as_vec3() - right.as_vec3() * (from + to) / 2.0
                    + Vec3::Y * (ARM - height / 2.0)
                    - ahead.as_vec3() * 0.12,
                right: right.as_vec3(),
                cap: MAST_CAP,
                text: name.to_uppercase(),
                both_sides: false,
                widest: to - from,
            });
        }
        signs
    }

    /// Posts at the corners of a junction of two named streets, each with a
    /// blade along each street naming it: at the corner between the streets
    /// that meet most squarely, past both curbs, and at the corner across
    /// from it where there is one, so every approach sees a sign ahead.
    fn blades(graph: &RoadGraph, id: NodeId, corner: DVec3) -> Vec<(Post, [Sign; 2])> {
        let node = &graph.nodes[id as usize];
        let arms: Vec<(String, DVec3, f64)> = node
            .segments
            .iter()
            .filter_map(|&s| {
                let segment = &graph.segments[s as usize];
                let name = abbreviate(&segment.name);
                let freeway = matches!(segment.class, RoadClass::Motorway | RoadClass::Ramp);
                let dir = leaving(graph, s, id);
                (!name.is_empty() && !freeway && dir != DVec3::ZERO)
                    .then(|| (name, dir, f64::from(segment.width) / 2.0))
            })
            .collect();
        // Corners between two streets, counter-clockwise from `i` to `j` seen
        // from above, squarest first.
        let mut wedges: Vec<(f64, usize, usize)> = Vec::new();
        for i in 0..arms.len() {
            for j in 0..arms.len() {
                let sin = arms[i].1.cross(arms[j].1).y;
                if arms[i].0 != arms[j].0 && sin > 0.45 {
                    wedges.push((sin, i, j));
                }
            }
        }
        wedges.sort_by(|a, b| b.0.total_cmp(&a.0));
        let Some(&first) = wedges.first() else {
            return Vec::new();
        };
        let middle = |&(_, i, j): &(f64, usize, usize)| (arms[i].1 + arms[j].1).normalize();
        let across = wedges
            .iter()
            .find(|w| middle(w).dot(middle(&first)) < -0.5)
            .copied();
        let step = BLADE_CAP * (FACE + 2.0 * BORDER) + 0.04;
        [Some(first), across]
            .into_iter()
            .flatten()
            .map(|(sin, i, j)| {
                let ((a, da, ha), (b, db, hb)) = (&arms[i], &arms[j]);
                let at = node.pos + *da * ((hb + SIDEWALK) / sin) + *db * ((ha + SIDEWALK) / sin);
                let foot = (at - corner).as_vec3();
                let blade = |name: &str, along: DVec3, y: f32| Sign {
                    center: foot + Vec3::Y * y,
                    right: along.as_vec3(),
                    cap: BLADE_CAP,
                    text: name.to_uppercase(),
                    both_sides: true,
                    widest: f32::INFINITY,
                };
                (
                    Post(foot),
                    [
                        blade(a, *da, UPPER_BLADE),
                        blade(b, *db, UPPER_BLADE - step),
                    ],
                )
            })
            .collect()
    }

    /// The face of a sign is this many cap heights tall, plus the border.
    const FACE: f32 = 1.4;
    const BORDER: f32 = 0.08;
    /// Space before and after the lettering, in cap heights.
    const PAD: f32 = 0.35;
    /// Letters squeeze to no less than this share of their width.
    const SQUEEZE: f32 = 0.72;

    #[derive(Default)]
    struct Shapes {
        positions: Vec<[f32; 3]>,
        normals: Vec<[f32; 3]>,
        uvs: Vec<[f32; 2]>,
        indices: Vec<u32>,
    }

    impl Shapes {
        /// A rectangle facing `normal`: `origin` is its bottom-left corner
        /// seen from the front, `right` and `up` its sides.
        fn quad(&mut self, origin: Vec3, right: Vec3, up: Vec3, uv: Rect) {
            let first = self.positions.len() as u32;
            let normal = right.cross(up).normalize();
            for (p, [u, v]) in [
                (origin, [uv.min.x, uv.max.y]),
                (origin + right, [uv.max.x, uv.max.y]),
                (origin + right + up, [uv.max.x, uv.min.y]),
                (origin + up, [uv.min.x, uv.min.y]),
            ] {
                self.positions.push(p.to_array());
                self.normals.push(normal.to_array());
                self.uvs.push([u, v]);
            }
            self.indices
                .extend([first, first + 1, first + 2, first, first + 2, first + 3]);
        }
    }

    /// One mesh of a tile's signs and posts.
    fn build(signs: &[Sign], posts: &[Post]) -> Mesh {
        let mut shapes = Shapes::default();
        for sign in signs {
            face(&mut shapes, sign, false);
            if sign.both_sides {
                face(&mut shapes, sign, true);
            } else {
                let (w, h) = size(sign);
                let back = sign.center - sign.right.cross(Vec3::Y) * 0.015;
                let r = -sign.right;
                shapes.quad(
                    back - r * w / 2.0 - Vec3::Y * h / 2.0,
                    r * w,
                    Vec3::Y * h,
                    slot(METAL),
                );
            }
        }
        for &Post(foot) in posts {
            let half = 0.04;
            for k in 0..4 {
                let turn = Quat::from_rotation_y(k as f32 * std::f32::consts::FRAC_PI_2);
                let (out, along) = (turn * Vec3::Z * half, turn * Vec3::X * half * 2.0);
                shapes.quad(foot + out - along / 2.0, along, Vec3::Y * POST, slot(METAL));
            }
        }
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, shapes.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, shapes.normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, shapes.uvs)
        .with_inserted_indices(Indices::U32(shapes.indices))
    }

    /// How much the letters of a sign squeeze to fit, and its outer width
    /// and height, m.
    fn squeeze(sign: &Sign) -> (f32, f32, f32) {
        let text: f32 = sign.text.chars().map(advance).sum::<f32>() * sign.cap;
        let pad = 2.0 * PAD * sign.cap;
        let border = 2.0 * BORDER * sign.cap;
        let fit = ((sign.widest - pad - border) / text).clamp(SQUEEZE, 1.0);
        (fit, text * fit + pad + border, sign.cap * FACE + border)
    }

    fn size(sign: &Sign) -> (f32, f32) {
        let (_, w, h) = squeeze(sign);
        (w, h)
    }

    /// The front of a sign, or with `back` its back, lettered to read from
    /// that side.
    fn face(shapes: &mut Shapes, sign: &Sign, back: bool) {
        let (_, w, h) = squeeze(sign);
        let right = if back { -sign.right } else { sign.right };
        let up = Vec3::Y;
        let normal = right.cross(up);
        let (cap, border) = (sign.cap, BORDER * sign.cap);
        let origin = sign.center + normal * 0.015 - right * w / 2.0 - up * h / 2.0;
        // The white border round the green face.
        shapes.quad(origin, right * w, up * border, slot(WHITE));
        shapes.quad(
            origin + up * (h - border),
            right * w,
            up * border,
            slot(WHITE),
        );
        shapes.quad(
            origin + up * border,
            right * border,
            up * (h - 2.0 * border),
            slot(WHITE),
        );
        shapes.quad(
            origin + up * border + right * (w - border),
            right * border,
            up * (h - 2.0 * border),
            slot(WHITE),
        );
        let inner = origin + up * border + right * border;
        let face = up * cap * FACE;
        shapes.quad(inner, right * (w - 2.0 * border), face, slot(GREEN));
    }

    /// The texture: 64-pixel slots, eight to a row, of plain green, white
    /// and metal.
    const ATLAS: usize = 512;
    const SLOT: usize = 64;
    const GREEN: usize = 0;
    const WHITE: usize = 1;
    const METAL: usize = 2;

    fn colors() -> [[u8; 4]; 3] {
        let srgb = |c: Color| c.to_srgba().to_u8_array();
        [
            srgb(Color::srgb(0.0, 0.4, 0.25)),
            srgb(Color::srgb(0.95, 0.95, 0.93)),
            srgb(Color::srgb(0.42, 0.43, 0.45)),
        ]
    }

    fn slot_corner(index: usize) -> Vec2 {
        Vec2::new((index % 8 * SLOT) as f32, (index / 8 * SLOT) as f32)
    }

    /// The middle of a plain slot, clear of its neighbors even in the
    /// smallest mipmaps the signs use.
    fn slot(index: usize) -> Rect {
        let c = slot_corner(index);
        Rect::from_corners((c + 16.0) / ATLAS as f32, (c + 48.0) / ATLAS as f32)
    }

    /// The width a letter takes on a sign, in cap heights.
    pub fn advance(c: char) -> f32 {
        if c == ' ' {
            0.32
        } else {
            0.72
        }
    }

    /// The sign texture, with mipmaps so far signs do not shimmer.
    pub fn atlas() -> Image {
        let [green, white, metal] = colors();
        let mut level = vec![green; ATLAS * ATLAS];
        for (k, color) in [(WHITE, white), (METAL, metal)] {
            let corner = slot_corner(k);
            for y in 0..SLOT {
                for x in 0..SLOT {
                    level[(corner.y as usize + y) * ATLAS + corner.x as usize + x] = color;
                }
            }
        }
        let mut data: Vec<u8> = level.iter().flatten().copied().collect();
        let (mut size, mut levels) = (ATLAS, 1);
        while size > 1 {
            let half = size / 2;
            level = (0..half * half)
                .map(|k| {
                    let (x, y) = (k % half * 2, k / half * 2);
                    let texels = [(x, y), (x + 1, y), (x, y + 1), (x + 1, y + 1)];
                    std::array::from_fn(|c| {
                        (texels
                            .iter()
                            .map(|&(x, y)| u32::from(level[y * size + x][c]))
                            .sum::<u32>()
                            / 4) as u8
                    })
                })
                .collect();
            data.extend(level.iter().flatten());
            (size, levels) = (half, levels + 1);
        }
        let mut image = Image::new_fill(
            Extent3d {
                width: ATLAS as u32,
                height: ATLAS as u32,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            &green,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::default(),
        );
        image.data = Some(data);
        image.texture_descriptor.mip_level_count = levels;
        image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
            mag_filter: ImageFilterMode::Linear,
            min_filter: ImageFilterMode::Linear,
            mipmap_filter: ImageFilterMode::Linear,
            anisotropy_clamp: 16,
            ..default()
        });
        image
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pitstop_map::fixtures::grid_city;
    use std::f64::consts::{FRAC_PI_2, PI};

    #[test]
    fn abbreviates_like_street_signs() {
        assert_eq!(abbreviate("West San Carlos Street"), "W San Carlos St");
        assert_eq!(abbreviate("North 1st Street"), "N 1st St");
        assert_eq!(abbreviate("The Alameda"), "The Alameda");
        assert_eq!(abbreviate("West Street"), "West St");
        assert_eq!(abbreviate("Street 3"), "Street 3");
        assert_eq!(
            abbreviate("Mount Hamilton View Drive"),
            "Mt Hamilton View Dr"
        );
        assert_eq!(
            abbreviate("McKee Road  / East Julian Street"),
            "McKee Rd / E Julian St"
        );
        assert_eq!(abbreviate(""), "");
    }

    #[test]
    fn compass_points() {
        assert_eq!(compass(0.0), "N");
        assert_eq!(compass(-FRAC_PI_2), "E");
        assert_eq!(compass(FRAC_PI_2), "W");
        assert_eq!(compass(PI), "S");
        assert_eq!(compass(-PI / 4.0), "NE");
        assert_eq!(compass(3.0 * PI / 4.0), "SW");
        assert_eq!(compass(-0.3), "N");
    }

    #[test]
    fn distances_read_in_feet_then_miles() {
        assert_eq!(distance(5.0), "50 ft");
        assert_eq!(distance(100.0), "350 ft");
        assert_eq!(distance(800.0), "0.5 mi");
    }

    #[test]
    fn finds_the_street_and_the_next_cross_street() {
        let graph = grid_city(3);
        let lanes = LaneIndex::new(&graph);
        // Halfway along the first street, heading east.
        let street = &graph.segments[0];
        let mid = street.centerline[0].lerp(street.centerline[1], 0.5) + DVec3::Z * 1.6;
        let (lane, along) = on_lane(&graph, &lanes, mid, -FRAC_PI_2).unwrap();
        assert_eq!(graph.lanes[lane as usize].segment, 0);
        let (name, meters) = next_cross(&graph, lane, along, 1_000.0).unwrap();
        // The street heading south from the next node; that node's other
        // street runs straight on.
        assert_eq!(name, graph.segments[3].name);
        assert!((meters - 60.0).abs() < 2.0, "{meters}");
        // Facing across the street, the car is on no lane.
        assert_eq!(on_lane(&graph, &lanes, mid, 0.0), None);
        // Nothing within 30 m.
        assert_eq!(next_cross(&graph, lane, along, 30.0), None);
    }

    #[test]
    fn blades_stand_past_both_curbs() {
        let mut graph = grid_city(3);
        // One crossing of four streets with stop signs instead of a signal.
        graph.nodes[5].control = Control::AllWayStop;
        let tiles = signs::place(&graph);
        let (mut signs, mut posts) = (0, 0);
        for ((tx, tz), (list, feet)) in &tiles {
            let corner = Vec3::new(*tx as f32, 0.0, *tz as f32) * TILE_SIZE as f32;
            signs += list.len();
            for signs::Post(foot) in feet {
                posts += 1;
                // Grid streets run along x and z every 120 m from -180 m.
                let p = *foot + corner;
                let off = |v: f32| {
                    ((v + 180.0).rem_euclid(120.0)).min(120.0 - (v + 180.0).rem_euclid(120.0))
                };
                assert!(off(p.x) > 3.3 + 1.0 && off(p.z) > 3.3 + 1.0, "{p}");
                assert!(off(p.x) < 8.0 && off(p.z) < 8.0, "{p}");
            }
        }
        // Corners and ends of streets have one post, the four-way stop two;
        // three signalized nodes have four approaches.
        assert_eq!(posts, 12 + 2);
        assert_eq!(signs, 14 * 2 + 3 * 4);
    }
}
