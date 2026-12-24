//! The drawn world. Tiles stream in around the camera from a [`WorldSource`];
//! a worker thread builds their meshes.

pub mod aircraft;
mod buildings;
pub mod campus;
pub(crate) mod decks;
pub mod demo;
mod facade;
pub(crate) mod foliage;
pub mod freeway;
mod fronts;
mod furniture;
pub mod glow;
mod ground;
mod horizon;
pub mod lamps;
mod landcover;
pub mod landmarks;
mod markings;
mod materials;
pub(crate) mod parked;
pub(crate) mod props;
pub(crate) mod prune;
mod roads;
mod roofs;
mod shape;
pub mod signals;
pub mod sky;
pub mod streaming;
mod terrain;
pub(crate) mod thin;
pub(crate) mod trees;

use crate::firsts::{nothing_to_hide, AddSample, Sample};
use crate::origin::WorldPos;
use crate::street_names::signs as street_signs;
use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::VisibilityRange,
    light::{NotShadowCaster, SimulationLightSystems},
    math::DVec3,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
    shape::Aabb3d,
};
use freeway::lamps::Masts;
use freeway::roadside::{self, Edges, Roadside};
use freeway::signs::{self, letters::LETTERS};
use pitstop_map::{
    graph::{NodeId, RoadGraph, SegId, Segment},
    pack::Pack,
    street::middle,
    tile::{tile_of, Neighborhood, Tile, TILE_SIZE},
};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Where the drawn world comes from: a map pack, or the demo city.
pub trait WorldSource: Send + Sync + 'static {
    fn graph(&self) -> Arc<RoadGraph>;
    /// Takes `graph` in place of its own, so that only one is kept.
    fn keep(&mut self, _graph: Arc<RoadGraph>) {}
    /// `None` outside the mapped area.
    fn tile(&self, tx: i32, tz: i32) -> Option<Tile>;
    /// The tile as the map has it, for its names: without what the game
    /// shapes on it, which takes most of the time.
    fn plain_tile(&self, tx: i32, tz: i32) -> Option<Tile> {
        self.tile(tx, tz)
    }
    /// None unless the source has them, as the demo city does not.
    fn neighborhoods(&self) -> Arc<Vec<Neighborhood>> {
        Arc::default()
    }
}

impl WorldSource for Pack {
    fn graph(&self) -> Arc<RoadGraph> {
        Pack::graph(self)
    }

    fn keep(&mut self, graph: Arc<RoadGraph>) {
        self.graph = graph;
    }

    fn tile(&self, tx: i32, tz: i32) -> Option<Tile> {
        Pack::tile(self, tx, tz)
    }

    fn neighborhoods(&self) -> Arc<Vec<Neighborhood>> {
        Pack::neighborhoods(self)
    }
}

/// The pack in `dir` if given, else the installed downtown pack if there is
/// one, else the one in the app bundle's Contents/Resources, else the demo
/// city. An installed pack made for another version of the game is passed over
/// for the bundled one.
pub fn source(dir: Option<&Path>) -> Result<Arc<dyn WorldSource>, String> {
    let installed = std::env::var_os("HOME")
        .map(|home| Path::new(&home).join("Library/Application Support/Pit Stop/packs/downtown"));
    let bundled = std::env::current_exe()
        .ok()
        .map(|exe| exe.with_file_name("../Resources/packs/downtown"));
    let dirs = match dir {
        Some(dir) => vec![dir.to_path_buf()],
        None => (installed.into_iter().chain(bundled))
            .filter(|d| d.is_dir())
            .collect(),
    };
    if dirs.is_empty() {
        return Ok(Arc::new(demo::DemoWorld::new()));
    }
    let (dir, pack) = first_pack(&dirs)?;
    // Logging starts with the app, after this.
    eprintln!("pitstop-game: drawing the map pack at {}", dir.display());
    Ok(Arc::new(campus::Grounds::new(pack)))
}

/// The first of `dirs` whose pack opens; what is wrong with the last if none does.
fn first_pack(dirs: &[PathBuf]) -> Result<(&Path, Pack), String> {
    let mut wrong = String::new();
    for dir in dirs {
        match Pack::open(dir) {
            Ok(pack) => return Ok((dir, pack)),
            Err(err) => {
                wrong = format!("cannot open the map pack at {}: {err}", dir.display());
                eprintln!("pitstop-game: {wrong}");
            }
        }
    }
    Err(wrong)
}

pub type TileId = (i32, i32);

pub struct WorldPlugin(pub Arc<dyn WorldSource>);

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        let quality = app.world().resource::<crate::Args>().quality;
        app.insert_resource(streaming::Streaming::new(self.0.clone()))
            .insert_resource(Roads(self.0.graph()))
            .insert_resource(Neighborhoods(self.0.neighborhoods()))
            .init_resource::<Tiles>()
            .init_resource::<props::Unplaced>()
            .insert_resource(sky::Graphics(quality))
            .add_plugins((
                aircraft::AircraftPlugin,
                (glow::GlowPlugin, lamps::LampsPlugin),
                facade::FacadePlugin,
                ground::GroundPlugin,
                (trees::TreePlugin, thin::ThinPlugin),
                horizon::HorizonPlugin,
                materials::MaterialsPlugin,
                bevy::post_process::auto_exposure::AutoExposurePlugin,
            ))
            .add_systems(Startup, (Palette::setup, sky::setup))
            .add_sample(Sample {
                show: sample_parts,
                hide: nothing_to_hide,
            })
            .add_sample(Sample {
                show: sample_props,
                hide: nothing_to_hide,
            })
            .add_sample(Sample {
                show: campus::sample_object,
                hide: nothing_to_hide,
            })
            .add_sample(Sample {
                show: trees::sample,
                hide: nothing_to_hide,
            })
            .add_systems(
                Update,
                (
                    (streaming::stream, props::shelve, props::place_some).chain(),
                    props::warm_up,
                    props::follow_quality.after(sky::settings),
                    trees::follow_camera.after(sky::settings),
                    signals::light,
                ),
            )
            .add_systems(
                Update,
                (sky::settings, sky::apply, sky::keep_sky_light, sky::follow).chain(),
            )
            .add_systems(
                PostUpdate,
                (
                    sky::lend_sky_light,
                    sky::keep_own_cascades
                        .after(SimulationLightSystems::UpdateDirectionalLightCascades)
                        .before(SimulationLightSystems::UpdateLightFrusta),
                ),
            );
    }
}

/// The road graph being drawn.
#[derive(Resource)]
pub struct Roads(pub Arc<RoadGraph>);

/// The map's neighborhoods.
#[derive(Resource)]
pub struct Neighborhoods(pub Arc<Vec<Neighborhood>>);

/// The map tiles drawn now, as the map has them.
#[derive(Resource, Default)]
pub struct Tiles(pub HashMap<TileId, Arc<Tile>>);

/// The materials of each part of a tile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// The ground from every height sample, near the camera.
    Terrain,
    /// The ground from fewer samples, further out.
    FarTerrain,
    Road,
    /// Bridge decks, which shade the streets under them.
    Deck,
    Marking,
    /// The guide signs of freeways, with their posts.
    Sign,
    /// The street names at the junctions, with their posts.
    StreetSign,
    Building,
    /// A landmark's small parts, drawn only near it.
    Detail,
    /// The campus's paving, lawns and paths, drawn where the near terrain is.
    Campus,
    /// The campus fences' chain link, seen through, drawn as a landmark's
    /// small parts are.
    Mesh,
}

/// Tiles whose middle is nearer the camera than this draw their near
/// terrain, so the ground within about 350 m always has every sample.
const NEAR_TERRAIN: f32 = 700.0;
/// The same for street signs, which so show from 440 m on at least.
const STREET_SIGNS: f32 = 800.0;

impl Part {
    const ALL: [Part; 11] = [
        Part::Terrain,
        Part::FarTerrain,
        Part::Road,
        Part::Deck,
        Part::Marking,
        Part::Sign,
        Part::StreetSign,
        Part::Building,
        Part::Detail,
        Part::Campus,
        Part::Mesh,
    ];

    /// Whether it casts no shadow: flat on the ground, or seen through.
    fn shadeless(self) -> bool {
        !matches!(
            self,
            Part::Deck | Part::Sign | Part::StreetSign | Part::Building | Part::Detail
        )
    }

    /// How far from the camera this part shows, measured to the tile's middle.
    fn range(self) -> Option<VisibilityRange> {
        match self {
            Part::Terrain | Part::Campus => Some(VisibilityRange::abrupt(0.0, NEAR_TERRAIN)),
            Part::FarTerrain => Some(VisibilityRange::abrupt(NEAR_TERRAIN, f32::INFINITY)),
            Part::StreetSign => Some(VisibilityRange::abrupt(0.0, STREET_SIGNS)),
            Part::Detail | Part::Mesh => Some(landmarks::DETAIL),
            _ => None,
        }
    }
}

#[derive(Resource)]
pub struct Palette {
    terrain: Handle<StandardMaterial>,
    /// The campus's ground, which the ground shader draws from what its
    /// vertices hold (`ground::campus`).
    campus: Handle<StandardMaterial>,
    road: Handle<StandardMaterial>,
    marking: Handle<StandardMaterial>,
    sign: Handle<StandardMaterial>,
    street_sign: Handle<StandardMaterial>,
    building: Handle<StandardMaterial>,
    /// Chain link: unlit, so though it is blended over what lies behind it
    /// it is never shaded as that is.
    mesh: Handle<StandardMaterial>,
    /// A unit ball for signal lenses.
    sphere: Handle<Mesh>,
    metal: Handle<StandardMaterial>,
    lamp_off: Handle<StandardMaterial>,
    /// Red, yellow, green.
    lamp_on: [Handle<StandardMaterial>; 3],
}

impl Palette {
    fn setup(
        mut commands: Commands,
        mut materials: ResMut<Assets<StandardMaterial>>,
        mut images: ResMut<Assets<Image>>,
        mut meshes: ResMut<Assets<Mesh>>,
        mut reflective: ResMut<glow::Reflective>,
        mut thins: ResMut<thin::Thins>,
    ) {
        let street_sign = materials.add(street_signs::material(&mut images));
        reflective.0.push(street_sign.clone());
        let building = materials.add(StandardMaterial {
            base_color_texture: Some(images.add(buildings::window_texture())),
            perceptual_roughness: 0.7,
            ..default()
        });
        let sign = materials.add(StandardMaterial {
            base_color_texture: Some(images.add(LETTERS.image.clone())),
            perceptual_roughness: 0.95,
            reflectance: 0.3,
            ..default()
        });
        thins.add([&sign, &street_sign], thin::SIGN);
        let mut lamp = |r: f32, g: f32, b: f32| {
            materials.add(StandardMaterial {
                base_color: Color::BLACK,
                // Emissive ignores camera exposure, so this is close to screen brightness.
                emissive: LinearRgba::rgb(r, g, b) * 1.5,
                ..default()
            })
        };
        let lamp_on = [
            lamp(1.0, 0.05, 0.02),
            lamp(1.0, 0.45, 0.0),
            lamp(0.05, 1.0, 0.45),
        ];
        let mesh = materials.add(StandardMaterial {
            base_color: Color::srgb(0.62, 0.64, 0.65),
            base_color_texture: Some(images.add(campus::chain_link())),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            cull_mode: None,
            ..default()
        });
        let mut matte = |color: Color| {
            materials.add(StandardMaterial {
                base_color: color,
                perceptual_roughness: 0.95,
                reflectance: 0.3,
                ..default()
            })
        };
        // Ground, road and paint colors come from the vertices.
        commands.insert_resource(Palette {
            mesh,
            terrain: matte(Color::WHITE),
            campus: matte(Color::WHITE),
            road: matte(Color::WHITE),
            marking: matte(Color::WHITE),
            sign,
            street_sign,
            building,
            sphere: meshes.add(Sphere::new(0.5).mesh().uv(12, 8)),
            metal: matte(Color::srgb(0.25, 0.26, 0.27)),
            lamp_off: matte(Color::srgb(0.08, 0.08, 0.07)),
            lamp_on,
        });
    }

    fn material(&self, part: Part) -> Handle<StandardMaterial> {
        match part {
            Part::Terrain | Part::FarTerrain => self.terrain.clone(),
            Part::Campus => self.campus.clone(),
            Part::Road | Part::Deck => self.road.clone(),
            Part::Marking => self.marking.clone(),
            Part::Sign => self.sign.clone(),
            Part::StreetSign => self.street_sign.clone(),
            Part::Building | Part::Detail => self.building.clone(),
            Part::Mesh => self.mesh.clone(),
        }
    }
}

/// A tile's meshes, built on the worker thread. Its meshes are relative to
/// its middle, where their distance from the camera is measured; its props
/// and signals to its north-west corner.
pub struct BuiltTile {
    meshes: Vec<(Part, Mesh)>,
    props: props::Props,
    signals: Vec<signals::Head>,
    /// The posts of its street signs.
    sign_posts: Vec<street_signs::Post>,
    campus: Vec<campus::Placed>,
}

/// The segments and nodes each tile draws, those whose middle is in it, and
/// the freeway signs and lamps that stand in it; and the edges of the freeways.
#[derive(Default)]
pub struct TileIndex(
    HashMap<TileId, (Vec<SegId>, Vec<NodeId>)>,
    HashMap<TileId, Vec<signs::Sign>>,
    Masts,
    Edges,
);

/// The tile that draws `segment`. By its middle, as a freeway can run on for
/// over 2 km: from its start it would be gone before a car is at its end.
pub(crate) fn home(segment: &Segment) -> TileId {
    let p = middle(&segment.centerline);
    tile_of(p.x, p.z)
}

impl TileIndex {
    pub fn new(graph: &RoadGraph) -> Self {
        let signs = signs::signs(graph);
        let masts = Masts::new(graph, &signs);
        let edges = Edges::new(graph, signs.values().flatten());
        let mut index = Self(HashMap::new(), signs, masts, edges);
        for (id, segment) in graph.segments.iter().enumerate() {
            index
                .0
                .entry(home(segment))
                .or_default()
                .0
                .push(id as SegId);
        }
        for (id, node) in graph.nodes.iter().enumerate() {
            let p = node.pos;
            index
                .0
                .entry(tile_of(p.x, p.z))
                .or_default()
                .1
                .push(id as NodeId);
        }
        index
    }

    fn signs(&self, id: TileId) -> &[signs::Sign] {
        self.1.get(&id).map_or(&[], Vec::as_slice)
    }

    /// What stands beside the freeways in `tile`, once its trees are in it.
    pub fn roadside(&self, graph: &RoadGraph, tile: &mut Tile) -> Roadside {
        let id = (tile.tx, tile.tz);
        let signs = self.signs(id).iter().flat_map(|s| s.posts());
        let masts = self.2.beside(id).iter().filter_map(|m| m.post());
        let posts: Vec<_> = signs.chain(masts).map(|p| p.at).collect();
        roadside::plan(graph, &self.3, &posts, tile)
    }
}

pub fn corner((tx, tz): TileId) -> DVec3 {
    DVec3::new(f64::from(tx), 0.0, f64::from(tz)) * TILE_SIZE
}

/// From a tile's north-west corner to its middle.
const MIDDLE: DVec3 = DVec3::new(TILE_SIZE / 2.0, 0.0, TILE_SIZE / 2.0);

/// Builds one tile's meshes. Runs on the worker thread.
fn build(
    tile: &Tile,
    graph: &RoadGraph,
    index: &TileIndex,
    id: TileId,
    side: Roadside,
) -> BuiltTile {
    let corner = corner(id);
    let (segments, nodes) = index.0.get(&id).map_or((&[][..], &[][..]), |(s, n)| (s, n));
    let mut meshes = Vec::new();
    let mut add = |part, geometry: Geometry| {
        if let Some(mesh) = geometry.into_mesh() {
            meshes.push((part, mesh));
        }
    };
    let middle = corner + MIDDLE;
    for (part, step) in [(Part::Terrain, 1), (Part::FarTerrain, terrain::FAR_STEP)] {
        let mut ground = Geometry::new(middle);
        // A joint may reach over from a tile beside this one. The far ground
        // lies low enough without.
        let around = (-1..=1).flat_map(|x| (-1..=1).map(move |z| (id.0 + x, id.1 + z)));
        let around = around.filter(|_| part == Part::Terrain);
        let joints = around.filter_map(|id| index.0.get(&id)).flat_map(|t| &t.1);
        let outlines = joints.map(|&n| &graph.nodes[n as usize].outline);
        terrain::build(&mut ground, tile, corner, step, outlines);
        add(part, ground);
    }
    let (mut road, mut decks) = (Geometry::new(middle), Geometry::new(middle));
    roads::build(&mut road, &mut decks, graph, segments, nodes);
    let ground = |x: f64, z: f64| tile.terrain.sample(x - corner.x, z - corner.z);
    // A bridge may cross into tiles it is not filed in: each draws the piers
    // that stand on its own ground, and leaves the others as if buried.
    let over = graph.segments_near(corner.xz(), corner.xz() + TILE_SIZE);
    roads::piers(&mut decks, graph, &over, |x, z| {
        if tile_of(x, z) == id {
            ground(x, z)
        } else {
            f64::INFINITY
        }
    });
    roads::parapets(&mut decks, &crate::ground::deck_edges(graph, id));
    freeway::rail::build(&mut decks, &freeway::rail::rails(graph, id));
    let barrier = freeway::median::barriers(graph, id);
    freeway::median::build(&mut decks, &barrier);
    landcover::rails(&mut road, tile, corner, graph);
    add(Part::Road, road);
    add(Part::Deck, decks);
    let mut paint = Geometry::new(middle);
    markings::build(&mut paint, graph, segments, nodes);
    add(Part::Marking, paint);
    let mut over = Geometry::new(middle);
    signs::build(&mut over, index.signs(id), ground);
    let mut masts = index.2.between(graph, id, &barrier, index.signs(id));
    masts.extend_from_slice(index.2.beside(id));
    freeway::lamps::build(&mut over, &masts, ground);
    add(Part::Sign, over);
    let (mut walls, mut links) = (Geometry::new(middle), Geometry::new(middle));
    let mut fine = buildings::build(&mut walls, &tile.buildings, &tile.terrain, corner);
    let cover = side.build(&mut walls, &mut fine, &mut links);
    add(Part::Building, walls);
    add(Part::Detail, fine);
    add(Part::Mesh, links);
    add(Part::Campus, cover);
    landmarks::build(tile, middle, &mut add);
    campus::build(tile, middle, &mut add);
    let (names, sign_posts) = street_signs::of_tile(graph, id);
    let names = street_signs::build(&names, &sign_posts);
    let names = names.map(|mesh| mesh.translated_by(-MIDDLE.as_vec3()));
    meshes.extend(names.map(|mesh| (Part::StreetSign, mesh)));
    let mut props = props::Props::new(tile, graph, segments, nodes, corner);
    props.masts = masts;
    BuiltTile {
        meshes,
        sign_posts,
        props,
        campus: campus::placed(tile),
        signals: signals::heads(graph, nodes, corner),
    }
}

/// The parked cars, street furniture, signals, signs and freeway lamps of
/// `tile` as the car meets them.
#[cfg(test)]
pub fn posts(
    tile: &Tile,
    graph: &RoadGraph,
    index: &TileIndex,
) -> Vec<pitstop_vehicle::collide::Post> {
    let id = (tile.tx, tile.tz);
    let (segments, nodes) = index.0.get(&id).map_or((&[][..], &[][..]), |(s, n)| (s, n));
    let mut posts = props::Props::new(tile, graph, segments, nodes, corner(id)).posts();
    posts.extend(index.signs(id).iter().flat_map(|s| s.posts()));
    posts.extend(index.2.beside(id).iter().filter_map(|m| m.post()));
    posts.extend(crate::ground::street_posts_of(graph, id));
    posts
}

/// The entity a tile's meshes and props hang from.
#[derive(Component)]
pub struct TileRoot;

/// Spawns a built tile under one root entity placed at its corner, but for
/// its meshes, which are handed back for `put_up`.
fn spawn(
    commands: &mut Commands,
    palette: &Palette,
    id: TileId,
    built: BuiltTile,
) -> (Entity, Vec<(Part, Mesh)>) {
    let root = commands
        .spawn((
            TileRoot,
            WorldPos(corner(id)),
            Transform::default(),
            Visibility::default(),
        ))
        .id();
    built.props.spawn(commands, root, palette);
    campus::spawn(built.campus, commands, root, palette);
    signals::spawn(built.signals, commands, root, palette);
    (root, built.meshes)
}

/// Puts up one mesh of the tile that hangs from `root`.
fn put_up(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    palette: &Palette,
    (root, part, mesh): (Entity, Part, Mesh),
) {
    let mut entity = commands.spawn((
        Mesh3d(meshes.add(mesh)),
        MeshMaterial3d(palette.material(part)),
        Transform::from_translation(MIDDLE.as_vec3()),
        ChildOf(root),
    ));
    if let Some(range) = part.range() {
        entity.insert(range);
    }
    if part.shadeless() {
        entity.insert(NotShadowCaster);
    }
}

/// For `firsts`: on each stand, a square of each part of a tile, made and
/// drawn as [`spawn`] draws them. Few tiles have a deck or chain link.
fn sample_parts(world: &mut World, stands: [Entity; 2]) -> bool {
    let mut square = Geometry::new(DVec3::ZERO);
    let corners = [(0.0, 0.0), (0.0, 1.0), (1.0, 1.0), (1.0, 0.0)].map(|(x, z)| {
        let at = DVec3::new(x, 0.0, z);
        square.vertex(at, Vec3::Y, Vec2::ZERO, Color::WHITE)
    });
    square.quad(corners);
    let mesh = square.into_mesh().expect("a square has triangles");
    let mesh = world.resource_mut::<Assets<Mesh>>().add(mesh);
    for stand in stands {
        for part in Part::ALL {
            let material = world.resource::<Palette>().material(part);
            let square = (Mesh3d(mesh.clone()), MeshMaterial3d(material));
            let mut square = world.spawn((square, ChildOf(stand)));
            if part.shadeless() {
                square.insert(NotShadowCaster);
            }
        }
    }
    true
}

/// For `firsts`: what is colored by vertex, has a picture's coordinates, or
/// both, fading out with the distance, as signals do, and not, as the wheels of
/// cars. A start by a freeway or in a small town may have none in sight.
fn sample_props(world: &mut World, stands: [Entity; 2]) -> bool {
    let plain = Mesh::from(Cuboid::default());
    let white = vec![[1.0f32; 4]; plain.count_vertices()];
    let both = (plain.clone()).with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, white);
    let colored = both.clone().with_removed_attribute(Mesh::ATTRIBUTE_UV_0);
    let mut meshes = world.resource_mut::<Assets<Mesh>>();
    let cubes = [plain, colored, both].map(|mesh| meshes.add(mesh));
    let mut materials = world.resource_mut::<Assets<StandardMaterial>>();
    let material = materials.add(StandardMaterial::default());
    for stand in stands {
        for cube in &cubes {
            let cube = (Mesh3d(cube.clone()), MeshMaterial3d(material.clone()));
            world.spawn((cube.clone(), ChildOf(stand)));
            let range = props::Band::Signal.range(pitstop_core::ipc::Quality::High);
            world.spawn((cube, range, ChildOf(stand)));
        }
    }
    true
}

/// Triangles under construction, stored relative to a point of the tile.
pub struct Geometry {
    corner: DVec3,
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
    colors: Vec<[f32; 4]>,
    indices: Vec<u32>,
}

impl Geometry {
    pub fn new(corner: DVec3) -> Self {
        Self {
            corner,
            positions: Vec::new(),
            normals: Vec::new(),
            uvs: Vec::new(),
            colors: Vec::new(),
            indices: Vec::new(),
        }
    }

    /// Adds a vertex at a world position and returns its index.
    pub fn vertex(&mut self, p: DVec3, normal: Vec3, uv: Vec2, color: Color) -> u32 {
        self.positions.push((p - self.corner).as_vec3().to_array());
        self.normals.push(normal.to_array());
        self.uvs.push(uv.to_array());
        self.colors.push(color.to_linear().to_f32_array());
        (self.positions.len() - 1) as u32
    }

    pub fn vertex_count(&self) -> u32 {
        self.positions.len() as u32
    }

    /// The corners go counter-clockwise seen from the front.
    pub fn triangle(&mut self, a: u32, b: u32, c: u32) {
        self.indices.extend([a, b, c]);
    }

    /// Two triangles; the corners go counter-clockwise seen from the front.
    pub fn quad(&mut self, [a, b, c, d]: [u32; 4]) {
        self.indices.extend([a, b, c, a, c, d]);
    }

    fn into_mesh(self) -> Option<Mesh> {
        (!self.indices.is_empty()).then(|| {
            // Its bounds, worked out here on the loader thread, so the main
            // thread need not go through every vertex for them in the frame
            // the tile arrives.
            let (min, max) = self
                .positions
                .iter()
                .map(|&p| Vec3::from_array(p))
                .fold((Vec3::MAX, Vec3::MIN), |(lo, hi), p| (lo.min(p), hi.max(p)));
            // Only the GPU needs them: a copy kept here would also be cloned
            // on the main thread to hand to the render world.
            let mut mesh = Mesh::new(
                PrimitiveTopology::TriangleList,
                RenderAssetUsages::RENDER_WORLD,
            )
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
            .with_inserted_indices(Indices::U32(self.indices));
            mesh.final_aabb = Some(Aabb3d {
                min: min.into(),
                max: max.into(),
            });
            mesh
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::camera::primitives::MeshAabb;

    #[test]
    fn a_map_for_another_version_is_passed_over() {
        use pitstop_map::pack::{self, Manifest, PACK_VERSION};
        let root = std::env::temp_dir().join(format!("pitstop-packs-{}", std::process::id()));
        let dirs = [PACK_VERSION - 1, PACK_VERSION].map(|version| {
            let dir = root.join(version.to_string());
            let area = "test".into();
            pack::write_manifest(&dir, &Manifest { version, area }).unwrap();
            pack::write_graph(&dir, &RoadGraph::default()).unwrap();
            pack::write_neighborhoods(&dir, &[]).unwrap();
            dir
        });
        assert_eq!(first_pack(&dirs).ok().unwrap().0, dirs[1]);
        let wrong = first_pack(&dirs[..1]).err().unwrap();
        assert!(wrong.contains("version"), "{wrong}");
        std::fs::remove_dir_all(root).unwrap();
    }

    /// The lowest a part of a built tile reaches, m, if it has that part.
    fn lowest(built: &BuiltTile, part: Part) -> Option<f32> {
        let (_, mesh) = built.meshes.iter().find(|(p, _)| *p == part)?;
        let places = mesh.attribute(Mesh::ATTRIBUTE_POSITION)?.as_float3()?;
        places.iter().map(|p| p[1]).reduce(f32::min)
    }

    #[test]
    fn a_tile_brings_its_street_signs() {
        let city = demo::DemoWorld::new();
        let graph = city.graph();
        let mut tile = city.tile(0, 0).unwrap();
        let index = TileIndex::new(&graph);
        let side = index.roadside(&graph, &mut tile);
        let built = build(&tile, &graph, &index, (0, 0), side);
        // Their posts stand at the feet the car's ground is given.
        let foot = built.sign_posts.iter().map(|p| p.0.y).reduce(f32::min);
        assert!(foot.is_some());
        assert_eq!(lowest(&built, Part::StreetSign), foot);
    }

    #[test]
    fn a_road_is_drawn_as_long_as_the_car_is_on_it() {
        // The longest piece of freeway on the map is a little shorter.
        let mut graph = pitstop_map::fixtures::grid_city(1);
        let line: Vec<DVec3> = (0..=24)
            .map(|k| DVec3::X * (100.0 * f64::from(k) + 10.0))
            .collect();
        graph.segments[0].centerline = line.clone();
        let index = TileIndex::new(&graph);
        let of = |id: &&TileId| index.0[*id].0.contains(&0);
        let tile = *index.0.keys().find(of).unwrap();
        let mut ring = streaming::Ring::default();
        for p in line {
            ring.update(p.x, p.z);
            let left = (1_000.0..1_400.0).contains(&p.x);
            assert!(!left || ring.wanted.contains(&tile), "not there at {p}");
        }
        for p in [10.0, 2_410.0] {
            let mut ring = streaming::Ring::default();
            ring.update(1_200.0, 0.0);
            ring.update(p, 0.0);
            assert!(ring.wanted.contains(&tile), "gone at {p} m");
        }
    }

    #[test]
    fn a_bridges_piers_stand_on_the_ground_of_their_own_tile() {
        // One bridge from tile (0, 0) into (1, 0), 10 m over ground that is
        // 6 m lower in the second.
        let mut graph = RoadGraph::default();
        let line = [TILE_SIZE - 200.0, TILE_SIZE + 200.0];
        let line = line.map(|x| DVec3::new(x, 10.0, 200.0)).to_vec();
        let city = pitstop_map::fixtures::grid_city(1);
        graph.nodes = line
            .iter()
            .map(|&pos| pitstop_map::graph::Node {
                pos,
                outline: Vec::new(),
                segments: vec![0],
                ..city.nodes[0].clone()
            })
            .collect();
        graph.segments = vec![pitstop_map::graph::Segment {
            centerline: line,
            bridge: true,
            lanes_fwd: Vec::new(),
            lanes_back: Vec::new(),
            ..city.segments[0].clone()
        }];
        let index = TileIndex::new(&graph);
        let foot = |tx: i32, height: f32| {
            let mut tile = Tile {
                tx,
                tz: 0,
                terrain: pitstop_map::tile::HeightGrid {
                    n: 2,
                    cell: TILE_SIZE as f32,
                    heights: vec![height; 4],
                },
                buildings: Vec::new(),
                trees: Vec::new(),
                lights: Vec::new(),
                areas: Vec::new(),
                rails: Vec::new(),
            };
            let side = index.roadside(&graph, &mut tile);
            lowest(&build(&tile, &graph, &index, (tx, 0), side), Part::Deck)
        };
        // A meter into the ground each.
        assert_eq!((foot(0, 0.0), foot(1, -6.0)), (Some(-1.0), Some(-7.0)));
    }

    #[test]
    fn a_tile_mesh_comes_with_the_bounds_the_engine_would_find() {
        let corner = DVec3::new(1000.0, 30.0, -2000.0);
        let mut geometry = Geometry::new(corner);
        for p in [(-3.0, 1.5, 7.25), (4.5, -0.75, 2.0), (0.1, 9.0, -6.5)] {
            let at = corner + DVec3::new(p.0, p.1, p.2);
            geometry.vertex(at, Vec3::Y, Vec2::ZERO, Color::WHITE);
        }
        geometry.triangle(0, 1, 2);
        let mesh = geometry.into_mesh().unwrap();
        let mut found = mesh.clone();
        found.final_aabb = None;
        assert_eq!(mesh.get_aabb().unwrap(), found.get_aabb().unwrap());
    }
}
