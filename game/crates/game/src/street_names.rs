//! Street names on screen, on the mini-map's frame: the street the car is
//! on with the way it faces and its neighborhood, and the next cross street
//! ahead, with a banner on entering a neighborhood. And street
//! signs in the world, the way San José has them: a green sign on the
//! signal mast arm at signalized intersections, and elsewhere green blades
//! on posts at the corners, each naming a street.

use crate::car::{Lanes, Player};
use crate::gps::NextTurn;
use crate::hud::{tabular, BOLD};
use crate::minimap::{Above, Frame, BOTTOM_STRIP, TOP_STRIP};
use crate::origin::{OriginFocus, WorldPos};
use crate::route;
use crate::world::{Neighborhoods, Roads, TileId};
use bevy::{
    asset::RenderAssetUsages,
    image::{ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    math::{DVec2, DVec3},
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use pitstop_map::{
    graph::{Control, LaneId, NodeId, RoadClass, RoadGraph, SegId},
    index::LaneIndex,
    tile::{tile_of, Neighborhood, TILE_SIZE},
};
use std::collections::HashMap;

pub struct StreetNamesPlugin;

impl Plugin for StreetNamesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Whereabouts>()
            .add_systems(Startup, (strips.after(crate::minimap::spawn), signs::setup))
            .add_systems(Update, (locate, show, banner).chain())
            .add_systems(Update, signs::stream);
    }
}

/// Where the car is: the street under it, the next cross street ahead and
/// how far, the way it faces and the neighborhood.
#[derive(Resource, Default, Clone, PartialEq, Debug)]
pub struct Whereabouts {
    pub street: String,
    pub neighborhood: String,
    /// The cross street and meters to it.
    pub cross: Option<(String, f64)>,
    pub heading: &'static str,
    /// The street's speed limit, mph.
    pub limit: u32,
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
    neighborhoods: Res<Neighborhoods>,
    mut looked: Local<Option<DVec2>>,
    mut whereabouts: ResMut<Whereabouts>,
) {
    let (pos, yaw) = (player.now.pos, player.yaw());
    let mut now = whereabouts.clone();
    now.heading = compass(yaw);
    // Neighborhoods are large: looking again every few meters is plenty.
    let at = DVec2::new(pos.x, pos.z);
    if looked.is_none_or(|p| p.distance(at) > NEIGHBORHOOD_STEP) {
        *looked = Some(at);
        now.neighborhood = neighborhood(&neighborhoods.0, at).unwrap_or_default();
    }
    let graph = &roads.0;
    if let Some((lane, along)) = on_lane(graph, &lanes.0, pos, yaw) {
        let segment = &graph.segments[graph.lanes[lane as usize].segment as usize];
        now.street = match abbreviate(&segment.name) {
            name if !name.is_empty() => name,
            _ if segment.class == RoadClass::Ramp => "Ramp".into(),
            _ => String::new(),
        };
        now.cross = next_cross(graph, lane, along, 1_600.0);
        now.limit = (segment.speed_limit / 0.44704).round() as u32;
    }
    whereabouts.set_if_neq(now);
}

/// Meters the car moves before its neighborhood is looked up again.
const NEIGHBORHOOD_STEP: f64 = 10.0;
/// A turn this close to the cross street is at the same corner, m: the
/// halves of a divided road meet a few meters apart.
const SAME_CORNER: f64 = 25.0;
/// Seconds the banner shows on entering a neighborhood, and to fade in and out.
const BANNER: f64 = 4.0;
const BANNER_FADE: f64 = 0.5;

/// The name of the neighborhood holding a point on the ground plane. Names
/// the city gives to more than one place, such as "Commercial", say nothing
/// about where the car is and count as none.
pub fn neighborhood(list: &[Neighborhood], p: DVec2) -> Option<String> {
    let found = list.iter().find(|n| n.contains(p))?;
    let shared = list.iter().filter(|n| n.name == found.name).count() > 1;
    (!shared).then(|| found.name.clone())
}

#[derive(Component)]
enum Label {
    Heading,
    Street,
    Neighborhood,
    Cross,
    Distance,
}

/// The neighborhood's name above the mini-map, shown for a while on entering
/// it, from the time given.
#[derive(Component, Default)]
struct Banner(Option<f64>);

#[derive(Component)]
struct CrossStrip;

/// The two strips on the mini-map: the cross street ahead along the top,
/// and the heading, street and neighborhood along the bottom.
fn strips(
    mut commands: Commands,
    frame: Single<Entity, With<Frame>>,
    above: Single<Entity, With<Above>>,
) {
    let px = Val::Px;
    let shade = BackgroundColor(Color::srgba(0.02, 0.02, 0.03, 0.86));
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
    let text = |label: Label, size: f32, color: Color, bold: bool| {
        (
            label,
            Text::new(""),
            TextFont {
                font: if bold { BOLD } else { default() }.into(),
                font_size: size.into(),
                font_features: tabular(),
                ..default()
            },
            TextColor(color),
            TextLayout::no_wrap(),
        )
    };
    let grey = Color::srgb(0.78, 0.8, 0.83);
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
                        row.spawn(text(Label::Cross, 17.0, Color::WHITE, true));
                    });
                strip.spawn(text(Label::Distance, 15.0, grey, false));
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
                    .with_child(text(
                        Label::Heading,
                        16.0,
                        Color::srgb(0.08, 0.08, 0.09),
                        true,
                    ));
                strip
                    .spawn(text(Label::Street, STREET_SIZE, Color::WHITE, true))
                    .with_child((
                        Label::Neighborhood,
                        TextSpan::default(),
                        TextFont::from_font_size(NEIGHBORHOOD_SIZE),
                        TextColor(grey),
                    ));
            });
    });
    commands.entity(*above).with_child((
        Banner::default(),
        Text::new(""),
        TextFont {
            font: BOLD.into(),
            font_size: 30.0.into(),
            ..default()
        },
        TextColor(Color::NONE),
        TextShadow {
            offset: Vec2::splat(2.0),
            color: Color::NONE,
        },
        TextLayout::no_wrap(),
    ));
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

/// Font sizes of the street and of its neighborhood beside or under it, points.
const STREET_SIZE: f32 = 18.0;
const NEIGHBORHOOD_SIZE: f32 = 15.0;
/// Room for them beside the heading, points, and the most the typeface's
/// letters take on average, in font sizes.
const NAMES_ROOM: f32 = 270.0;
const LETTER: f32 = 0.44;

/// What follows the street name: the neighborhood on the same line when
/// both fit, else on the line under it.
fn after_street(street: &str, neighborhood: &str) -> String {
    if neighborhood.is_empty() {
        return String::new();
    }
    let joined = format!(" · {neighborhood}");
    let width = LETTER
        * (street.chars().count() as f32 * STREET_SIZE
            + joined.chars().count() as f32 * NEIGHBORHOOD_SIZE);
    if street.is_empty() {
        neighborhood.to_string()
    } else if width <= NAMES_ROOM {
        joined
    } else {
        format!("\n{neighborhood}")
    }
}

fn show(
    whereabouts: Res<Whereabouts>,
    time: Res<Time<Real>>,
    mut labels: Query<(&Label, &mut Text), Without<Banner>>,
    mut neighborhood: Single<&mut TextSpan, With<Label>>,
    mut strip: Single<&mut Visibility, With<CrossStrip>>,
    mut banner: Single<(&mut Banner, &mut Text)>,
    mut was_in: Local<String>,
    turn: Res<NextTurn>,
) {
    let w = &*whereabouts;
    // Not while the world loads, out of sight.
    if w.neighborhood != *was_in && crate::ipc::READY.load(std::sync::atomic::Ordering::Relaxed) {
        was_in.clone_from(&w.neighborhood);
        if !w.neighborhood.is_empty() {
            let (since, text) = &mut *banner;
            since.0 = Some(time.elapsed_secs_f64());
            text.0 = w.neighborhood.clone();
        }
    }
    if !whereabouts.is_changed() && !turn.is_changed() {
        return;
    }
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
    let after = after_street(&w.street, &w.neighborhood);
    if neighborhood.0 != after {
        neighborhood.0 = after;
    }
    // The turn panel already shows a turn at this cross street.
    let turning = |meters: f64| turn.0.is_some_and(|t| (t - meters).abs() < SAME_CORNER);
    strip.set_if_neq(match &w.cross {
        Some((_, meters)) if !turning(*meters) => Visibility::Inherited,
        _ => Visibility::Hidden,
    });
}

/// Fades the banner in, holds it and fades it out.
fn banner(
    time: Res<Time<Real>>,
    mut banner: Single<(&mut Banner, &mut TextColor, &mut TextShadow)>,
) {
    let (since, color, shadow) = &mut *banner;
    let Some(start) = since.0 else {
        return;
    };
    let t = time.elapsed_secs_f64() - start;
    let alpha = (t / BANNER_FADE)
        .min((BANNER - t) / BANNER_FADE)
        .clamp(0.0, 1.0) as f32;
    color.0 = Color::WHITE.with_alpha(alpha);
    shadow.color = Color::BLACK.with_alpha(alpha * 0.8);
    if t > BANNER {
        since.0 = None;
    }
}

pub(crate) mod signs {
    //! Street-name signs: lettering from a stroke font drawn into one texture
    //! in code, and per tile one mesh of every sign, blade and post in it.

    use super::*;
    use crate::ground::SIGN_POST;
    use crate::world::decks::Decks;
    use crate::world::glow::Reflective;
    use crate::world::signals::{mast, Mast};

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
        /// None for a tile with no signs.
        spawned: HashMap<TileId, Option<Entity>>,
        material: Handle<StandardMaterial>,
    }

    pub fn setup(
        mut commands: Commands,
        mut images: ResMut<Assets<Image>>,
        mut materials: ResMut<Assets<StandardMaterial>>,
        mut reflective: ResMut<Reflective>,
    ) {
        let atlas = images.add(atlas());
        let material = materials.add(StandardMaterial {
            base_color_texture: Some(atlas.clone()),
            emissive_texture: Some(atlas),
            perceptual_roughness: 0.5,
            ..default()
        });
        reflective.0.push(material.clone());
        commands.insert_resource(Signs {
            spawned: HashMap::new(),
            material,
        });
    }

    /// Spawns the signs of tiles coming near the camera, one tile a frame,
    /// and drops those of tiles left behind.
    pub fn stream(
        mut commands: Commands,
        focus: Single<&WorldPos, With<OriginFocus>>,
        roads: Res<Roads>,
        mut signs: ResMut<Signs>,
        mut meshes: ResMut<Assets<Mesh>>,
    ) {
        let (x, z) = (focus.0.x, focus.0.z);
        let Signs { spawned, material } = &mut *signs;
        spawned.retain(|&id, entity| {
            let keep = gap(id, x, z) <= HIDE;
            if let Some(entity) = entity.take_if(|_| !keep) {
                commands.entity(entity).despawn();
            }
            keep
        });
        let (cx, cz) = tile_of(x, z);
        let reach = (SHOW / TILE_SIZE).ceil() as i32;
        let mut built = false;
        for tx in cx - reach..=cx + reach {
            for tz in cz - reach..=cz + reach {
                let id = (tx, tz);
                if built || spawned.contains_key(&id) || gap(id, x, z) > SHOW {
                    continue;
                }
                let (list, posts) = of_tile(&roads.0, id);
                if list.is_empty() && posts.is_empty() {
                    spawned.insert(id, None);
                    continue;
                }
                built = true;
                let mesh = meshes.add(build(&list, &posts));
                let corner = DVec3::new(f64::from(tx), 0.0, f64::from(tz)) * TILE_SIZE;
                let entity = commands
                    .spawn((
                        WorldPos(corner),
                        Transform::default(),
                        Mesh3d(mesh),
                        MeshMaterial3d(material.clone()),
                    ))
                    .id();
                spawned.insert(id, Some(entity));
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

    /// The junctions in a tile.
    pub fn junctions(graph: &RoadGraph, tile: TileId) -> Vec<NodeId> {
        let lo = DVec2::new(f64::from(tile.0), f64::from(tile.1)) * TILE_SIZE;
        let mut nodes = graph.nodes_near(lo, lo + TILE_SIZE);
        let at = |n: &NodeId| graph.nodes[*n as usize].pos;
        nodes.retain(|n| tile_of(at(n).x, at(n).z) == tile);
        nodes
    }

    /// The signs and posts of a tile, relative to its corner.
    pub fn of_tile(graph: &RoadGraph, tile: TileId) -> (Vec<Sign>, Vec<Post>) {
        let (mut signs, mut posts) = (Vec::new(), Vec::new());
        let decks = Decks::over(graph, tile);
        let corner = DVec3::new(f64::from(tile.0), 0.0, f64::from(tile.1)) * TILE_SIZE;
        for id in junctions(graph, tile) {
            match graph.nodes[id as usize].control {
                Control::Signal(_) => signs.extend(mast_signs(graph, id, corner, &decks)),
                Control::Closure => {}
                _ => {
                    for (post, blades) in blades(graph, id, corner) {
                        let foot = corner + post.0.as_dvec3();
                        if decks.block(foot, SIGN_POST.0, SIGN_POST.1) {
                            continue;
                        }
                        posts.push(post);
                        signs.extend(blades);
                    }
                }
            }
        }
        (signs, posts)
    }

    /// Every sign and post of the map, by tile.
    #[cfg(test)]
    pub fn place(graph: &RoadGraph) -> HashMap<TileId, (Vec<Sign>, Vec<Post>)> {
        let tiles = graph.nodes.iter().map(|n| tile_of(n.pos.x, n.pos.z));
        let tiles: std::collections::HashSet<TileId> = tiles.collect();
        tiles.into_iter().map(|t| (t, of_tile(graph, t))).collect()
    }

    /// One sign per signalized approach, on the mast arm between the pole
    /// and the signal head, naming the street crossing ahead.
    fn mast_signs(graph: &RoadGraph, id: NodeId, corner: DVec3, decks: &Decks) -> Vec<Sign> {
        let node = &graph.nodes[id as usize];
        let mut signs = Vec::new();
        for &s in &node.segments {
            let Some(Mast {
                pole,
                ahead,
                right,
                reach,
                ..
            }) = mast(graph, id, s, decks).filter(|m| !m.pierces(decks))
            else {
                continue;
            };
            let Some(name) = cross_at(graph, id, s, ahead) else {
                continue;
            };
            let reach = reach as f32;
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
        let patch = pitstop_map::ground::Patch::new(graph, id);
        [Some(first), across]
            .into_iter()
            .flatten()
            .map(|(sin, i, j)| {
                let ((a, da, ha), (b, db, hb)) = (&arms[i], &arms[j]);
                let at = node.pos + *da * ((hb + SIDEWALK) / sin) + *db * ((ha + SIDEWALK) / sin);
                let at = at.with_y(patch.height(DVec2::new(at.x, at.z)));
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
        let (fit, w, h) = squeeze(sign);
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
        let pad = PAD * cap;
        shapes.quad(inner, right * pad, face, slot(GREEN));
        let mut x = pad;
        for c in sign.text.chars() {
            let width = advance(c) * cap * fit;
            shapes.quad(inner + right * x, right * width, face, glyph_uv(c));
            x += width;
        }
        shapes.quad(inner + right * x, right * pad, face, slot(GREEN));
    }

    /// The atlas: 64-pixel slots, eight to a row. Each letter's slot holds
    /// it white on sign green, its cap 40 pixels tall; the last slots hold
    /// plain green, white and metal.
    const ATLAS: usize = 512;
    const SLOT: usize = 64;
    const CAP_PX: f32 = 40.0;
    /// From a slot's left edge to where a letter's advance starts, and from
    /// its top to the top of the face, px.
    const INSET: f32 = 4.0;
    const CHARS: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789'./- ";
    const GREEN: usize = CHARS.len();
    const WHITE: usize = GREEN + 1;
    const METAL: usize = GREEN + 2;
    /// Stroke width and the space each side of a letter, in cap heights.
    const STROKE: f32 = 0.17;
    const BEARING: f32 = STROKE / 2.0 + 0.06;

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

    fn index(c: char) -> usize {
        let c = if c == '’' {
            '\''
        } else {
            c.to_ascii_uppercase()
        };
        CHARS.find(c).unwrap_or(CHARS.len() - 1)
    }

    /// The width a letter takes on a sign, in cap heights.
    pub fn advance(c: char) -> f32 {
        let (width, _) = strokes(CHARS.as_bytes()[index(c)] as char);
        width + 2.0 * BEARING
    }

    fn glyph_uv(c: char) -> Rect {
        let corner = slot_corner(index(c));
        let min = corner + Vec2::new(INSET, INSET);
        let max = min + Vec2::new(advance(c) * CAP_PX, FACE * CAP_PX);
        Rect::from_corners(min / ATLAS as f32, max / ATLAS as f32)
    }

    /// The lettering texture, with mipmaps so far signs do not shimmer.
    pub fn atlas() -> Image {
        let [green, white, metal] = colors();
        let mut level = vec![green; ATLAS * ATLAS];
        let face_top = INSET + (FACE - 1.0) / 2.0 * CAP_PX;
        for (k, c) in CHARS.chars().enumerate() {
            let corner = slot_corner(k);
            let (_, lines) = strokes(c);
            // Strokes in pixels: cap height maps to `CAP_PX`, y downward.
            let to_px = |p: Vec2| {
                let x = BEARING + p.x;
                let y = STROKE / 2.0 + p.y * (1.0 - STROKE);
                corner + Vec2::new(INSET + x * CAP_PX, face_top + (1.0 - y) * CAP_PX)
            };
            let mut pieces: Vec<(Vec2, Vec2)> = Vec::new();
            for line in &lines {
                let line: Vec<Vec2> = line.iter().map(|&p| to_px(p)).collect();
                pieces.push((line[0], line[0]));
                pieces.extend(line.windows(2).map(|w| (w[0], w[1])));
            }
            for y in 0..SLOT {
                for x in 0..SLOT {
                    let p = corner + Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                    let d = pieces
                        .iter()
                        .map(|&(a, b)| {
                            let ab = b - a;
                            let t =
                                ((p - a).dot(ab) / ab.length_squared().max(1e-6)).clamp(0.0, 1.0);
                            p.distance(a + ab * t)
                        })
                        .fold(f32::INFINITY, f32::min);
                    let ink = (STROKE * CAP_PX / 2.0 - d + 0.5).clamp(0.0, 1.0);
                    let texel = &mut level[(corner.y as usize + y) * ATLAS + corner.x as usize + x];
                    *texel = std::array::from_fn(|i| {
                        (f32::from(green[i]) + (f32::from(white[i]) - f32::from(green[i])) * ink)
                            as u8
                    });
                }
            }
        }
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

    /// A capital, digit or mark as strokes through points in units of the
    /// cap height, y up from the baseline, and its width. The letters are
    /// narrow and even in weight, after the lettering on US street signs.
    pub fn strokes(c: char) -> (f32, Vec<Vec<Vec2>>) {
        let l = |points: &[(f32, f32)]| points.iter().map(|&p| Vec2::from(p)).collect::<Vec<_>>();
        // An arc of an ellipse from one angle to another, in degrees.
        let arc = |c: (f32, f32), r: (f32, f32), from: f32, to: f32| -> Vec<Vec2> {
            let steps = ((to - from).abs() / 15.0).ceil().max(2.0) as usize;
            (0..=steps)
                .map(|k| {
                    let a = (from + (to - from) * k as f32 / steps as f32).to_radians();
                    Vec2::new(c.0 + r.0 * a.cos(), c.1 + r.1 * a.sin())
                })
                .collect()
        };
        let ring = |c, r| arc(c, r, 0.0, 360.0);
        let join = |parts: &[Vec<Vec2>]| parts.concat();
        match c {
            'A' => (
                0.62,
                vec![
                    l(&[(0.0, 0.0), (0.31, 1.0), (0.62, 0.0)]),
                    l(&[(0.1, 0.32), (0.52, 0.32)]),
                ],
            ),
            'B' => (
                0.56,
                vec![
                    join(&[
                        l(&[(0.0, 0.53), (0.0, 1.0), (0.3, 1.0)]),
                        arc((0.3, 0.765), (0.235, 0.235), 90.0, -90.0),
                        l(&[(0.0, 0.53)]),
                    ]),
                    join(&[
                        l(&[(0.0, 0.53), (0.0, 0.0), (0.32, 0.0)]),
                        arc((0.32, 0.265), (0.24, 0.265), -90.0, 90.0),
                        l(&[(0.0, 0.53)]),
                    ]),
                ],
            ),
            'C' => (0.56, vec![arc((0.29, 0.5), (0.29, 0.5), 45.0, 315.0)]),
            'D' => (
                0.58,
                vec![join(&[
                    l(&[(0.24, 0.0), (0.0, 0.0), (0.0, 1.0), (0.24, 1.0)]),
                    arc((0.24, 0.5), (0.34, 0.5), 90.0, -90.0),
                ])],
            ),
            'E' => (
                0.5,
                vec![
                    l(&[(0.5, 1.0), (0.0, 1.0), (0.0, 0.0), (0.5, 0.0)]),
                    l(&[(0.0, 0.52), (0.42, 0.52)]),
                ],
            ),
            'F' => (
                0.48,
                vec![
                    l(&[(0.48, 1.0), (0.0, 1.0), (0.0, 0.0)]),
                    l(&[(0.0, 0.52), (0.4, 0.52)]),
                ],
            ),
            'G' => (
                0.6,
                vec![
                    join(&[arc((0.3, 0.5), (0.3, 0.5), 45.0, 360.0), l(&[(0.6, 0.45)])]),
                    l(&[(0.6, 0.45), (0.34, 0.45)]),
                ],
            ),
            'H' => (
                0.56,
                vec![
                    l(&[(0.0, 0.0), (0.0, 1.0)]),
                    l(&[(0.56, 0.0), (0.56, 1.0)]),
                    l(&[(0.0, 0.52), (0.56, 0.52)]),
                ],
            ),
            'I' => (0.0, vec![l(&[(0.0, 0.0), (0.0, 1.0)])]),
            'J' => (
                0.44,
                vec![join(&[
                    l(&[(0.44, 1.0)]),
                    arc((0.22, 0.28), (0.22, 0.28), 0.0, -180.0),
                ])],
            ),
            'K' => (
                0.56,
                vec![
                    l(&[(0.0, 0.0), (0.0, 1.0)]),
                    l(&[(0.55, 1.0), (0.0, 0.36)]),
                    l(&[(0.2, 0.59), (0.56, 0.0)]),
                ],
            ),
            'L' => (0.48, vec![l(&[(0.0, 1.0), (0.0, 0.0), (0.48, 0.0)])]),
            'M' => (
                0.72,
                vec![l(&[
                    (0.0, 0.0),
                    (0.0, 1.0),
                    (0.36, 0.3),
                    (0.72, 1.0),
                    (0.72, 0.0),
                ])],
            ),
            'N' => (
                0.58,
                vec![l(&[(0.0, 0.0), (0.0, 1.0), (0.58, 0.0), (0.58, 1.0)])],
            ),
            'O' => (0.62, vec![ring((0.31, 0.5), (0.31, 0.5))]),
            'P' => (
                0.54,
                vec![join(&[
                    l(&[(0.0, 0.0), (0.0, 1.0), (0.28, 1.0)]),
                    arc((0.28, 0.74), (0.26, 0.26), 90.0, -90.0),
                    l(&[(0.0, 0.48)]),
                ])],
            ),
            'Q' => (
                0.62,
                vec![
                    ring((0.31, 0.5), (0.31, 0.5)),
                    l(&[(0.36, 0.25), (0.64, -0.02)]),
                ],
            ),
            'R' => {
                let (_, mut p) = strokes('P');
                p.push(l(&[(0.26, 0.48), (0.56, 0.0)]));
                (0.56, p)
            }
            'S' => (
                0.54,
                vec![join(&[
                    arc((0.27, 0.75), (0.25, 0.25), 20.0, 270.0),
                    arc((0.27, 0.25), (0.27, 0.25), 90.0, -160.0),
                ])],
            ),
            'T' => (
                0.56,
                vec![
                    l(&[(0.0, 1.0), (0.56, 1.0)]),
                    l(&[(0.28, 1.0), (0.28, 0.0)]),
                ],
            ),
            'U' => (
                0.56,
                vec![join(&[
                    l(&[(0.0, 1.0)]),
                    arc((0.28, 0.3), (0.28, 0.3), 180.0, 360.0),
                    l(&[(0.56, 1.0)]),
                ])],
            ),
            'V' => (0.6, vec![l(&[(0.0, 1.0), (0.3, 0.0), (0.6, 1.0)])]),
            'W' => (
                0.84,
                vec![l(&[
                    (0.0, 1.0),
                    (0.2, 0.0),
                    (0.42, 0.72),
                    (0.64, 0.0),
                    (0.84, 1.0),
                ])],
            ),
            'X' => (
                0.58,
                vec![l(&[(0.0, 0.0), (0.58, 1.0)]), l(&[(0.0, 1.0), (0.58, 0.0)])],
            ),
            'Y' => (
                0.6,
                vec![
                    l(&[(0.0, 1.0), (0.3, 0.48), (0.6, 1.0)]),
                    l(&[(0.3, 0.48), (0.3, 0.0)]),
                ],
            ),
            'Z' => (
                0.54,
                vec![l(&[(0.02, 1.0), (0.54, 1.0), (0.0, 0.0), (0.54, 0.0)])],
            ),
            '0' => (0.54, vec![ring((0.27, 0.5), (0.27, 0.5))]),
            '1' => (0.26, vec![l(&[(0.0, 0.8), (0.26, 1.0), (0.26, 0.0)])]),
            '2' => (
                0.54,
                vec![join(&[
                    arc((0.27, 0.73), (0.26, 0.27), 165.0, -10.0),
                    l(&[(0.0, 0.0), (0.54, 0.0)]),
                ])],
            ),
            '3' => (
                0.54,
                vec![join(&[
                    arc((0.26, 0.76), (0.24, 0.24), 155.0, -90.0),
                    arc((0.26, 0.26), (0.28, 0.26), 90.0, -155.0),
                ])],
            ),
            '4' => (
                0.58,
                vec![l(&[(0.44, 0.0), (0.44, 1.0), (0.0, 0.3), (0.58, 0.3)])],
            ),
            '5' => (
                0.54,
                vec![join(&[
                    l(&[(0.5, 1.0), (0.1, 1.0)]),
                    arc((0.27, 0.33), (0.27, 0.33), 130.0, -150.0),
                ])],
            ),
            '6' => (
                0.54,
                vec![
                    join(&[arc((0.27, 0.5), (0.27, 0.5), 55.0, 180.0), l(&[(0.0, 0.3)])]),
                    ring((0.27, 0.3), (0.27, 0.3)),
                ],
            ),
            '7' => (0.54, vec![l(&[(0.0, 1.0), (0.54, 1.0), (0.16, 0.0)])]),
            '8' => (
                0.54,
                vec![
                    ring((0.27, 0.76), (0.23, 0.24)),
                    ring((0.27, 0.26), (0.27, 0.26)),
                ],
            ),
            '9' => (
                0.54,
                vec![
                    join(&[
                        arc((0.27, 0.5), (0.27, 0.5), 235.0, 360.0),
                        l(&[(0.54, 0.7)]),
                    ]),
                    ring((0.27, 0.7), (0.27, 0.3)),
                ],
            ),
            '\'' => (0.0, vec![l(&[(0.0, 1.0), (0.0, 0.74)])]),
            '.' => (0.0, vec![l(&[(0.0, 0.0), (0.0, 0.01)])]),
            '/' => (0.4, vec![l(&[(0.0, 0.0), (0.4, 1.0)])]),
            '-' => (0.32, vec![l(&[(0.0, 0.45), (0.32, 0.45)])]),
            _ => (0.2, Vec::new()),
        }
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
    fn names_the_neighborhood_unless_the_name_is_shared() {
        let square = |x: f64, name: &str| Neighborhood {
            name: name.into(),
            rings: vec![[(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)]
                .map(|(dx, z)| DVec2::new(x + dx, z))
                .to_vec()],
        };
        let list = [
            square(0.0, "Japantown"),
            square(20.0, "Commercial"),
            square(40.0, "Commercial"),
        ];
        let at = |x: f64| neighborhood(&list, DVec2::new(x, 5.0));
        assert_eq!(at(5.0).as_deref(), Some("Japantown"));
        assert_eq!(at(25.0), None);
        assert_eq!(at(15.0), None);
    }

    #[test]
    fn neighborhood_shares_the_line_when_it_fits() {
        assert_eq!(after_street("S 14th St", "Naglee"), " · Naglee");
        assert_eq!(
            after_street("W Santa Clara St", "Downtown and SOFA"),
            " · Downtown and SOFA"
        );
        let long = "Mount Alban and Sunshadow and Olinder Industrial";
        assert_eq!(after_street("S 14th St", long), format!("\n{long}"));
        assert_eq!(after_street("", "Naglee"), "Naglee");
        assert_eq!(after_street("S 14th St", ""), "");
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
    fn every_sign_letter_has_ink_and_width() {
        for c in "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789'./-".chars() {
            let (width, lines) = signs::strokes(c);
            assert!(!lines.is_empty(), "{c}");
            assert!(signs::advance(c) > width, "{c}");
            for p in lines.iter().flatten() {
                assert!(
                    (-0.05..=width + 0.11).contains(&p.x) && (-0.05..=1.01).contains(&p.y),
                    "{c} {p}"
                );
            }
        }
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
