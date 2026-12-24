//! What stands along a tile's streets: trees (see `trees`, which draws
//! them by the square), parked cars (`parked`), street furniture
//! (`furniture`), and light poles.
//!
//! Tall light poles carry an arm and a lamp over the nearest lane, short
//! ones an acorn lantern, both on a footing. Everything but the trees
//! shares a few meshes and materials, so Bevy draws each kind as one
//! instanced batch. How far each kind is drawn, and in how much detail,
//! follows the quality level (see [`Band`]), also when it changes.
//!
//! A tile holds thousands of these, but each kind is drawn only within a
//! few hundred meters, and every entity costs each view's culling every
//! frame however far it is. So a tile keeps its props by the square and
//! kind (see [`Shelf`]), and a square's are spawned, a few hundred a frame,
//! as the camera comes within their draw distance, and dropped once it is
//! well past. Whether the car can hit them is the ground's business, which
//! has their posts from the start.

use super::decks::Decks;
use super::freeway::lamps::Mast;
use super::furniture::{self, FurnitureKit, Placed};
use super::lamps::Lamp;
use super::parked::{self, CarKit, Parked};
use super::prune;
use super::roads::hash;
use super::sky::Graphics;
use super::thin::{self, Thins};
pub(crate) use super::trees::Grove;
use super::trees::{self, paint_mesh};
use super::{Palette, Roads};
use crate::origin::{OriginFocus, WorldPos};
use bevy::{camera::visibility::VisibilityRange, math::DVec3, prelude::*};
use pitstop_core::ipc::Quality;
use pitstop_map::graph::{NodeId, RoadGraph, SegId};
use pitstop_map::tile::Tile;
use pitstop_vehicle::collide::Post;
use std::collections::{HashMap, VecDeque};
use std::f32::consts::TAU;

/// One drawn piece of a pole or other prop, placed relative to its tile's
/// corner.
pub type Part = (Mesh3d, MeshMaterial3d<StandardMaterial>, Transform, Band);

/// A campus object, drawn as far as the street's props of its size, and
/// counted apart from them.
#[derive(Component)]
pub struct CampusObject;

/// What a prop's part is, for how far from the camera it is drawn at each
/// quality level. Low draws parked cars plainer from 25 m and none past
/// 90 m, and furniture only near the car; Medium sits between.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Band {
    /// A parked car's body and its glass, lamps and wheels.
    CarNear,
    /// A parked car in one plainer mesh, further out.
    CarFar,
    /// Meters, hydrants, bins, benches and racks.
    Small,
    /// Shelters, utility poles and wires, hedges and fences.
    Large,
    /// Light poles.
    Pole,
    /// Signals, whose lit lamps a driver must see well ahead.
    Signal,
}

impl Band {
    /// How far this part is drawn at quality `q`, and over what distance
    /// it fades in and out.
    pub fn range(self, q: Quality) -> VisibilityRange {
        let at = |levels: [f32; 3]| match q {
            Quality::Low => levels[0],
            Quality::Medium => levels[1],
            Quality::High => levels[2],
        };
        // From `start`, fading in over `swap`, to `end`, fading out over `fade`.
        let between = |start: f32, swap: f32, end: f32, fade: f32| VisibilityRange {
            start_margin: start - swap..start,
            end_margin: end - fade..end,
            use_aabb: false,
        };
        match self {
            Band::CarNear => shown(at([25.0, 40.0, 55.0]), at([4.0, 6.0, 6.0])),
            Band::CarFar => between(
                at([25.0, 40.0, 55.0]),
                at([4.0, 6.0, 6.0]),
                at([90.0, 140.0, 170.0]),
                at([25.0, 35.0, 40.0]),
            ),
            Band::Small => shown(at([60.0, 100.0, 140.0]), at([15.0, 25.0, 30.0])),
            Band::Large => shown(at([150.0, 220.0, 320.0]), 30.0),
            Band::Pole => shown(at([160.0, 220.0, 260.0]), at([40.0, 50.0, 60.0])),
            Band::Signal => shown(at([290.0, 480.0, 600.0]), 40.0),
        }
    }
}

/// How tall a parked car stands, m, for the car to hit on its own level only.
pub const PARKED: f64 = 1.6;

/// Parts placed a frame once the game is shown: a square can bring a few
/// hundred, which in one frame would stall it.
const PER_FRAME: usize = 200;
/// The side of the squares props are kept by, m.
const SQUARE: f32 = 64.0;
/// A square's props are placed when the camera comes this much nearer than
/// their draw distance, so they are there before they show, and dropped
/// when it is this much further again, so they do not come and go.
const AHEAD: f32 = 20.0;
const LEAVE: f32 = 20.0;

/// One square's props of one band, placed while the camera is within their
/// draw distance of the square.
pub struct Shelf {
    band: Band,
    /// The square's corners on the ground, relative to the tile's corner.
    min: Vec2,
    max: Vec2,
    parts: Vec<(Mesh3d, MeshMaterial3d<StandardMaterial>, Transform)>,
    /// The parts placed now, or waiting to be: those of an earlier visit
    /// are left waiting.
    placed: Vec<Entity>,
    visit: u32,
    wanted: bool,
}

/// A tile's props, by the square and band, on the tile's root.
#[derive(Component, Default)]
pub struct Shelves(Vec<Shelf>);

impl Shelves {
    /// Sorts `parts`, relative to the tile's corner, onto shelves.
    fn new(parts: Vec<Part>) -> Self {
        let mut shelves: HashMap<(Band, i32, i32), Shelf> = HashMap::new();
        for (mesh, material, transform, band) in parts {
            let at = (transform.translation.xz() / SQUARE).floor();
            let shelf = shelves
                .entry((band, at.x as i32, at.y as i32))
                .or_insert_with(|| Shelf {
                    band,
                    min: at * SQUARE,
                    max: (at + 1.0) * SQUARE,
                    parts: Vec::new(),
                    placed: Vec::new(),
                    visit: 0,
                    wanted: false,
                });
            shelf.parts.push((mesh, material, transform));
        }
        Shelves(shelves.into_values().collect())
    }
}

/// Parts waiting to be placed: their tile's root, shelf, the shelf's visit
/// they were asked for in, and which part.
#[derive(Resource, Default)]
pub struct Unplaced(VecDeque<(Entity, usize, u32, usize)>);

/// Asks for the parts of the shelves the camera has come near, nearest
/// first, and drops those of the shelves it has left.
pub fn shelve(
    mut commands: Commands,
    camera: Option<Single<&WorldPos, With<OriginFocus>>>,
    graphics: Res<Graphics>,
    mut tiles: Query<(Entity, &WorldPos, &mut Shelves)>,
    mut unplaced: ResMut<Unplaced>,
) {
    let Some(camera) = camera else {
        return;
    };
    let mut asked = Vec::new();
    for (root, corner, mut shelves) in &mut tiles {
        let p = (camera.0 - corner.0).as_vec3().xz();
        for (k, shelf) in shelves.0.iter_mut().enumerate() {
            let gap = (shelf.min - p).max(p - shelf.max).max(Vec2::ZERO).length();
            let reach = shelf.band.range(graphics.0).end_margin.end + AHEAD;
            if !shelf.wanted && gap < reach {
                shelf.wanted = true;
                shelf.visit += 1;
                asked.push((gap, root, k, shelf.visit, shelf.parts.len()));
            } else if shelf.wanted && gap > reach + LEAVE {
                shelf.wanted = false;
                shelf.visit += 1;
                for part in shelf.placed.drain(..) {
                    commands.entity(part).despawn();
                }
            }
        }
    }
    asked.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (_, root, k, visit, n) in asked {
        unplaced.0.extend((0..n).map(|i| (root, k, visit, i)));
    }
}

/// Places the next waiting parts whose tile is still there and whose shelf
/// still wants them, drawn as the quality level is now.
pub fn place_some(
    mut commands: Commands,
    mut unplaced: ResMut<Unplaced>,
    mut tiles: Query<&mut Shelves>,
    graphics: Res<Graphics>,
    rescue: Res<crate::rescue::Rescue>,
) {
    let ready = crate::ipc::READY.load(std::sync::atomic::Ordering::Relaxed);
    let shown = ready && !rescue.busy();
    let mut budget = if shown { PER_FRAME } else { usize::MAX };
    while budget > 0 {
        let Some((root, k, visit, i)) = unplaced.0.pop_front() else {
            return;
        };
        let Ok(mut shelves) = tiles.get_mut(root) else {
            continue;
        };
        let shelf = &mut shelves.0[k];
        if shelf.visit != visit {
            continue;
        }
        let (mesh, material, transform) = shelf.parts[i].clone();
        let range = shelf.band.range(graphics.0);
        let part = (mesh, material, transform, shelf.band, range, ChildOf(root));
        shelf.placed.push(commands.spawn(part).id());
        budget -= 1;
    }
}

/// While the game loads, one of each kind of prop the loaded tiles hold,
/// and one of each other mesh that fades in and out with distance, stands
/// just before and behind the camera, so the pipelines that draw them are
/// made before `ready`. Otherwise each is made in the frame a first one
/// comes into range, which on macOS freezes that frame, for seconds on a
/// cold start: near parked cars, for instance, are often out of range of
/// where the car starts. Skinned meshes are left to their own plugins.
pub fn warm_up(world: &mut World, mut standing: Local<Option<Vec<Entity>>>) {
    use crate::ipc::{READY, WORLD_LOADED};
    use std::sync::atomic::Ordering::Relaxed;
    if READY.load(Relaxed) {
        for part in standing.take().unwrap_or_default() {
            if let Ok(part) = world.get_entity_mut(part) {
                part.despawn();
            }
        }
        return;
    }
    if standing.is_some() || !WORLD_LOADED.load(Relaxed) {
        return;
    }
    let Some(camera) = world
        .query_filtered::<Entity, With<OriginFocus>>()
        .iter(world)
        .next()
    else {
        return;
    };
    let q = world.resource::<Graphics>().0;
    // Props by mesh and material, as their kits share both; everything else
    // by material alone, as trees' squares each have a mesh of their own.
    let mut kinds = HashMap::new();
    for shelves in world.query::<&Shelves>().iter(world) {
        for shelf in &shelves.0 {
            for (mesh, material, _) in &shelf.parts {
                let range = shelf.band.range(q);
                let kind = (Some(mesh.id()), material.id());
                kinds.insert(kind, (mesh.clone(), material.clone(), range));
            }
        }
    }
    let mut fading = world.query_filtered::<(
        &Mesh3d,
        &MeshMaterial3d<StandardMaterial>,
        &VisibilityRange,
    ), Without<bevy::mesh::skinning::SkinnedMesh>>();
    for (mesh, material, range) in fading.iter(world) {
        if !range.is_abrupt() {
            let kind = (None, material.id());
            kinds.insert(kind, (mesh.clone(), material.clone(), range.clone()));
        }
    }
    let mut parts = Vec::new();
    for (mesh, material, range) in kinds.into_values() {
        // Ahead of the main view and behind it, where the mirrors look, and
        // a thousandth of their size: far less than a pixel, and below the
        // dashboard's edge from the seat, should a frame of them show.
        for z in [-6.0, 6.0] {
            let at = Transform::from_xyz(0.0, -1.0, z).with_scale(Vec3::splat(0.001));
            let shown = VisibilityRange {
                start_margin: 0.0..0.0,
                end_margin: range.end_margin.start.max(1.0) - 1.0..range.end_margin.end.max(1.0),
                use_aabb: false,
            };
            let part = (mesh.clone(), material.clone(), at, shown, ChildOf(camera));
            parts.push(world.spawn(part).id());
        }
    }
    *standing = Some(parts);
}

/// Draws the placed parts as far as the quality level says when it changes.
pub fn follow_quality(graphics: Res<Graphics>, mut parts: Query<(&Band, &mut VisibilityRange)>) {
    if graphics.is_changed() {
        for (&band, mut range) in &mut parts {
            *range = band.range(graphics.0);
        }
    }
}

/// Shown out to `end` meters from the camera, fading over the last `fade`.
fn shown(end: f32, fade: f32) -> VisibilityRange {
    VisibilityRange {
        start_margin: 0.0..0.0,
        end_margin: end - fade..end,
        use_aabb: false,
    }
}

/// A light pole's arm reaches toward lanes within this distance.
const ARM_REACH: f64 = 30.0;
/// Poles shorter than this light the walk, with a lantern on top.
pub const WALK_LIGHT: f32 = 6.5;

/// Trees and poles as (base, height), relative to the tile corner; parked
/// cars and street furniture in world meters.
pub struct Props {
    corner: DVec3,
    /// The trees by the square they stand on, each with its far mesh.
    groves: Vec<(Grove, Mesh)>,
    poles: Vec<(Vec3, f32)>,
    cars: Vec<Parked>,
    furniture: Vec<Placed>,
    /// The lamps along the freeways, in world meters.
    pub masts: Vec<Mast>,
}

impl Props {
    /// The props of `tile` and of the `segments` and `nodes` it draws.
    pub fn new(
        tile: &Tile,
        graph: &RoadGraph,
        segments: &[SegId],
        nodes: &[NodeId],
        corner: DVec3,
    ) -> Self {
        let decks = Decks::along(graph, (tile.tx, tile.tz), segments);
        let mut cars = parked::cars(tile, graph, segments);
        cars.retain(|c| {
            !c.posts()
                .into_iter()
                .any(|(p, r)| decks.block(DVec3::new(p.x, c.pos.y, p.y), r.into(), PARKED))
        });
        let mut furniture = furniture::place(tile, graph, segments, nodes);
        furniture.retain(|p| {
            let height = p.item.height();
            let mut posts = furniture::posts(std::slice::from_ref(p)).into_iter();
            !p.feet().any(|foot| decks.pierced(foot, height))
                && !posts
                    .any(|(q, r)| decks.in_lane(DVec3::new(q.x, p.at.y, q.y), r.into(), height))
        });
        let mut plants = trees::plants(tile, corner);
        prune::over_lanes(&mut plants, graph, corner);
        Self {
            corner,
            groves: trees::groves(plants),
            poles: tile
                .lights
                .iter()
                .map(|l| ((l.pos - corner).as_vec3(), l.height))
                .collect(),
            cars,
            furniture,
            masts: Vec::new(),
        }
    }

    /// The parked cars, the sturdy street furniture and the freeways' lamps
    /// as posts the car can hit, in world meters.
    pub fn posts(&self) -> Vec<Post> {
        let cars = self
            .cars
            .iter()
            .flat_map(|c| c.posts().map(|p| (p, c.pos.y, PARKED)));
        let furniture = self.furniture.iter().flat_map(|p| {
            let posts = furniture::posts(std::slice::from_ref(p));
            posts.into_iter().map(|q| (q, p.at.y, p.item.height()))
        });
        cars.chain(furniture)
            .map(|((p, r), y, height)| {
                Post::standing(DVec3::new(p.x, y, p.y), f64::from(r), height)
            })
            .chain(self.masts.iter().filter_map(Mast::post))
            .collect()
    }

    /// Spawns under `root` once the tile's meshes exist, after this frame's
    /// earlier commands.
    pub fn spawn(self, commands: &mut Commands, root: Entity, palette: &Palette) {
        let shared = Shared {
            metal: palette.metal.clone(),
        };
        commands.queue(move |world: &mut World| self.place(world, root, &shared));
    }

    fn place(self, world: &mut World, root: Entity, palette: &Shared) {
        let kit = Kit::get(world);
        trees::plant(world, root, self.groves);
        let arms: Vec<f32> = self
            .poles
            .iter()
            .map(|&(base, _)| arm_yaw(world, self.corner + base.as_dvec3()))
            .collect();
        let street = self.poles.iter().zip(&arms);
        let street = street.map(|(&(foot, height), &yaw)| Lamp::street(foot, height, yaw));
        let tall = self.masts.iter().flat_map(|m| m.lamps(self.corner));
        super::lamps::hang(world, root, street.chain(tall).collect());
        let mut thins = world.get_resource_or_init::<Thins>();
        thins.add([&kit.painted, &palette.metal], thin::POST);
        let mut parts = Vec::new();
        let cars = CarKit::get(world);
        for car in &self.cars {
            let at = Transform::from_translation((car.pos - self.corner).as_vec3())
                .with_rotation(Quat::from_rotation_y(car.yaw as f32));
            cars.parts(car, at, &mut parts);
        }
        let furniture = FurnitureKit::get(world);
        parts.extend(
            self.furniture
                .iter()
                .map(|p| furniture.part(p, self.corner)),
        );
        for (&(base, height), &yaw) in self.poles.iter().zip(&arms) {
            // Short poles light the walk with a lantern on top; tall ones
            // the road from an arm. Both stand on a footing.
            let walk = height < WALK_LIGHT;
            let width = if walk { 0.16 } else { 0.24 };
            let top = Transform::from_translation(base + Vec3::Y * height)
                .with_rotation(Quat::from_rotation_y(yaw));
            for (mesh, material, transform) in [
                (
                    &kit.pole,
                    &palette.metal,
                    Transform::from_translation(base).with_scale(Vec3::new(width, height, width)),
                ),
                (&kit.foot, &kit.painted, Transform::from_translation(base)),
                (
                    if walk { &kit.lantern } else { &kit.lamp },
                    &kit.painted,
                    top,
                ),
            ] {
                parts.push((
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(material.clone()),
                    transform,
                    Band::Pole,
                ));
            }
        }
        if let Ok(mut tile) = world.get_entity_mut(root) {
            tile.insert(Shelves::new(parts));
        }
    }
}

/// How thick a light pole is, as a radius, m.
pub const POLE: f32 = 0.12;

/// The trees, by their trunks, and the light poles as posts the car can
/// hit, in world meters.
pub fn posts(tile: &Tile) -> Vec<Post> {
    let trees = trees::plants(tile, DVec3::ZERO)
        .into_iter()
        .filter(|p| p.trunk() > 0.0)
        .map(|p| (p.base.as_dvec3(), p.trunk(), p.height));
    let poles = tile.lights.iter().map(|l| (l.pos, POLE, l.height));
    trees
        .chain(poles)
        .map(|(foot, r, height)| Post::standing(foot, f64::from(r), f64::from(height)))
        .collect()
}

/// The turn about the vertical that points a lamp arm (built along −Z)
/// from `pole` toward the nearest lane, or a turn from a hash of the
/// position when no lane is near.
fn arm_yaw(world: &World, pole: DVec3) -> f32 {
    let fallback = hash((pole.x * 10.0) as i64 as u64) as f32 * TAU;
    let (Some(lanes), Some(roads)) = (
        world.get_resource::<crate::car::Lanes>(),
        world.get_resource::<Roads>(),
    ) else {
        return fallback;
    };
    let nearest = [0.0, std::f64::consts::PI]
        .into_iter()
        .filter_map(|yaw| lanes.0.nearest(pole, yaw))
        .map(|(lane, along)| point_at(&roads.0.lanes[lane as usize].path, f64::from(along)))
        .min_by(|a, b| a.distance(pole).total_cmp(&b.distance(pole)));
    match nearest {
        Some(p) if p.distance(pole) < ARM_REACH => {
            let d = (p - pole).with_y(0.0);
            // −Z turned by yaw y points at (−sin y, −cos y).
            (-d.x).atan2(-d.z) as f32
        }
        _ => fallback,
    }
}

fn point_at(path: &[DVec3], s: f64) -> DVec3 {
    let mut left = s;
    for w in path.windows(2) {
        let len = w[0].distance(w[1]);
        if left <= len && len > 0.0 {
            return w[0].lerp(w[1], left / len);
        }
        left -= len;
    }
    path[path.len() - 1]
}

/// The palette's handles that poles use.
struct Shared {
    metal: Handle<StandardMaterial>,
}

/// The meshes and materials poles share beyond the palette's, made on
/// first use.
#[derive(Resource, Clone)]
struct Kit {
    pole: Handle<Mesh>,
    /// A concrete plinth and the pole's wider base on it.
    foot: Handle<Mesh>,
    lamp: Handle<Mesh>,
    /// An acorn lantern on a short pole's top.
    lantern: Handle<Mesh>,
    /// Takes its colors from the vertices.
    painted: Handle<StandardMaterial>,
}

impl Kit {
    fn get(world: &mut World) -> Kit {
        if let Some(kit) = world.get_resource::<Kit>() {
            return kit.clone();
        }
        let mut meshes = world.resource_mut::<Assets<Mesh>>();
        let pole = meshes.add(frustum(0.5, 0.32, Color::WHITE));
        let foot = meshes.add(foot());
        let lamp = meshes.add(lamp());
        let lantern = meshes.add(lantern());
        let painted = world
            .resource_mut::<Assets<StandardMaterial>>()
            .add(StandardMaterial {
                base_color: Color::WHITE,
                perceptual_roughness: 0.55,
                reflectance: 0.3,
                ..default()
            });
        let kit = Kit {
            pole,
            foot,
            lamp,
            lantern,
            painted,
        };
        world.insert_resource(kit.clone());
        kit
    }
}

/// A round part from `y` up `height`, `bottom` and `top` in radius.
fn round(bottom: f32, top: f32, y: f32, height: f32, color: Color) -> Mesh {
    let mesh = ConicalFrustum {
        radius_top: top,
        radius_bottom: bottom,
        height,
    }
    .mesh()
    .resolution(10)
    .build()
    .translated_by(Vec3::Y * (y + height / 2.0));
    paint_mesh(mesh, |_| color)
}

/// A concrete plinth with the pole's base sleeve on it.
fn foot() -> Mesh {
    let mut plinth = paint_mesh(
        Cuboid::new(0.5, 0.14, 0.5)
            .mesh()
            .build()
            .translated_by(Vec3::Y * 0.05),
        |_| Color::srgb(0.56, 0.55, 0.52),
    );
    plinth
        .merge(&round(
            0.17,
            0.13,
            0.12,
            0.65,
            Color::srgb(0.22, 0.23, 0.24),
        ))
        .expect("parts share attributes");
    plinth
}

/// An acorn lantern: a dark collar and cap over a pale glass globe.
fn lantern() -> Mesh {
    let dark = Color::srgb(0.12, 0.14, 0.13);
    let glass = Color::srgb(0.93, 0.9, 0.8);
    let mut mesh = round(0.12, 0.17, 0.0, 0.12, dark);
    for part in [
        round(0.16, 0.22, 0.12, 0.25, glass),
        round(0.22, 0.12, 0.37, 0.35, glass),
        round(0.15, 0.05, 0.68, 0.18, dark),
        round(0.03, 0.0, 0.86, 0.14, dark),
    ] {
        mesh.merge(&part).expect("parts share attributes");
    }
    mesh
}

/// A tapering post one meter tall standing on the origin, `bottom` and
/// `top` in radius per meter of width.
fn frustum(bottom: f32, top: f32, color: Color) -> Mesh {
    let mesh = ConicalFrustum {
        radius_top: top,
        radius_bottom: bottom,
        height: 1.0,
    }
    .mesh()
    .resolution(7)
    .build()
    .translated_by(Vec3::Y * 0.5);
    paint_mesh(mesh, |_| color)
}

/// A cobra-head street lamp on an arm reaching 2.4 m along −Z from the top
/// of its pole, painted grey with a pale lens underneath.
fn lamp() -> Mesh {
    let grey = Color::srgb(0.55, 0.56, 0.56);
    let arm = paint_mesh(
        Cuboid::new(0.09, 0.09, 2.3)
            .mesh()
            .build()
            .rotated_by(Quat::from_rotation_x(0.08))
            .translated_by(Vec3::new(0.0, 0.05, -1.15)),
        |_| grey,
    );
    let mut head = paint_mesh(
        Cuboid::new(0.34, 0.16, 0.72)
            .mesh()
            .build()
            .translated_by(Vec3::new(0.0, 0.17, -2.55)),
        |_| grey,
    );
    let lens = paint_mesh(
        Cuboid::new(0.26, 0.03, 0.52)
            .mesh()
            .build()
            .translated_by(Vec3::new(0.0, 0.08, -2.55)),
        |_| Color::srgb(0.92, 0.9, 0.82),
    );
    head.merge(&arm).expect("lamp parts share attributes");
    head.merge(&lens).expect("lamp parts share attributes");
    head
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::trees::Plant;
    use bevy::math::DVec2;
    use pitstop_map::tile::{HeightGrid, LightPole, Tree, TreeKind};

    fn tile(trees: Vec<Tree>) -> Tile {
        Tile {
            tx: 0,
            tz: 0,
            terrain: HeightGrid {
                n: 2,
                cell: 512.0,
                heights: vec![0.0; 4],
            },
            buildings: Vec::new(),
            trees,
            lights: vec![LightPole {
                pos: DVec3::new(5.0, 0.0, 6.0),
                height: 9.0,
            }],
            areas: Vec::new(),
            rails: Vec::new(),
        }
    }

    #[test]
    fn trees_vary_but_each_stays_the_same() {
        let kinds = [TreeKind::Broadleaf, TreeKind::Palm, TreeKind::Conifer];
        let trees: Vec<Tree> = (0..200)
            .map(|k| Tree {
                pos: DVec3::new(f64::from(k) * 7.3, 0.0, f64::from(k % 13) * 11.0),
                height: 10.0 + (k % 3) as f32 * 4.0,
                crown: 4.0 + (k % 5) as f32,
                kind: kinds[k as usize % 10 / 4],
            })
            .collect();
        let none = RoadGraph::default();
        let plants = |props: Props| -> Vec<Plant> {
            let groves = props.groves.into_iter();
            groves.flat_map(|(g, _)| g.plants).collect()
        };
        let a = plants(Props::new(
            &tile(trees.clone()),
            &none,
            &[],
            &[],
            DVec3::ZERO,
        ));
        let b = plants(Props::new(
            &tile(trees.clone()),
            &none,
            &[],
            &[],
            DVec3::ZERO,
        ));
        // Palms one of two shapes, conifers as recorded, broadleaf trees in
        // three shapes.
        let shapes: std::collections::HashSet<_> = a.iter().map(|t| t.shape).collect();
        assert_eq!(shapes.len(), 6, "{shapes:?}");
        let heights: Vec<f32> = a.iter().map(|t| t.height).collect();
        assert!(heights.iter().any(|&h| h < 9.7) && heights.iter().any(|&h| h > 10.3));
        assert_eq!(heights, b.iter().map(|t| t.height).collect::<Vec<_>>());
    }

    #[test]
    fn posts_stand_where_trees_and_poles_do() {
        let tree = Tree {
            pos: DVec3::new(10.0, 20.0, 30.0),
            height: 8.0,
            crown: 4.8,
            kind: TreeKind::Broadleaf,
        };
        let posts = posts(&tile(vec![tree]));
        assert_eq!(posts.len(), 2);
        assert_eq!(posts[0].at, DVec2::new(10.0, 30.0));
        assert!(posts[0].radius > 0.1 && posts[0].radius < 0.4);
        assert!(posts[0].meets(20.0) && !posts[0].meets(30.0) && !posts[0].meets(10.0));
        assert_eq!(posts[1].at, DVec2::new(5.0, 6.0));
    }

    #[test]
    fn lower_quality_draws_less_and_hands_cars_on_without_a_gap() {
        let levels = [Quality::Low, Quality::Medium, Quality::High];
        let bands = [
            Band::CarNear,
            Band::CarFar,
            Band::Small,
            Band::Large,
            Band::Pole,
            Band::Signal,
        ];
        for band in bands {
            let ends = levels.map(|q| band.range(q).end_margin.end);
            assert!(
                ends[0] < ends[2] && ends[0] <= ends[1] && ends[1] <= ends[2],
                "{band:?}"
            );
        }
        // A driver sees a lit signal from 250 m at every level, fully.
        for q in levels {
            assert!(Band::Signal.range(q).end_margin.start >= 250.0);
        }
        // Each level's far car takes over where the near one fades.
        for q in levels {
            assert_eq!(
                Band::CarNear.range(q).end_margin,
                Band::CarFar.range(q).start_margin
            );
        }
    }

    #[test]
    fn props_are_placed_only_while_the_camera_is_near_their_square() {
        let mut app = App::new();
        app.insert_resource(Graphics(Quality::Medium))
            .init_resource::<Unplaced>()
            .init_resource::<crate::rescue::Rescue>()
            .add_systems(Update, (shelve, place_some).chain());
        let part = |x: f32, band| {
            let at = Transform::from_xyz(x, 0.0, 10.0);
            (Mesh3d::default(), MeshMaterial3d::default(), at, band)
        };
        // Two meters in the first square, and a pole 256 m out, past the
        // 220 m poles are drawn to at Medium.
        let parts = vec![
            part(10.0, Band::Small),
            part(12.0, Band::Small),
            part(300.0, Band::Pole),
        ];
        let world = app.world_mut();
        world.spawn((WorldPos(DVec3::ZERO), Shelves::new(parts)));
        let camera = world.spawn((OriginFocus, WorldPos(DVec3::Y))).id();
        let placed = |app: &mut App, x: f64| {
            app.world_mut().get_mut::<WorldPos>(camera).unwrap().0.x = x;
            app.update();
            let mut bands = app.world_mut().query::<&Band>();
            bands.iter(app.world()).copied().collect::<Vec<_>>()
        };
        assert_eq!(placed(&mut app, 0.0), [Band::Small; 2]);
        assert_eq!(placed(&mut app, 2_000.0), []);
        // Back again, they are placed once; nearer the pole, it is too.
        assert_eq!(placed(&mut app, 0.0).len(), 2);
        assert_eq!(placed(&mut app, 60.0).len(), 3);
    }
}
