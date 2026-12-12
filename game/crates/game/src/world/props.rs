//! What stands along a tile's streets: trees (see `trees`), parked cars
//! (`parked`), street furniture (`furniture`), and light poles.
//!
//! Tall light poles carry an arm and a lamp over the nearest lane, short
//! ones an acorn lantern, both on a footing. Everything shares a few meshes
//! and materials, so Bevy draws each kind as one instanced batch, and is
//! placed a few hundred a frame so a tile never stalls the game. How far
//! each kind is drawn, and in how much detail, follows the quality level
//! (see [`Band`]), also when it changes.

use super::furniture::{self, FurnitureKit, Placed};
use super::parked::{self, CarKit, Parked};
use super::roads::hash;
use super::sky::Graphics;
use super::trees::{self, paint_mesh, Plant, TreeKit};
use super::{Palette, Roads};
use bevy::{
    camera::visibility::VisibilityRange,
    math::{DVec2, DVec3},
    prelude::*,
};
use pitstop_core::ipc::Quality;
use pitstop_map::graph::{NodeId, RoadGraph, SegId};
use pitstop_map::tile::Tile;
use std::collections::VecDeque;
use std::f32::consts::TAU;

/// One drawn piece of a tree, pole or other prop, waiting to be placed.
pub type Part = (
    Mesh3d,
    MeshMaterial3d<StandardMaterial>,
    Transform,
    Band,
    ChildOf,
);

/// What a prop's part is, for how far from the camera it is drawn at each
/// quality level. Low draws trees in full only near the car and as a few
/// cards beyond, parked cars as boxes from 25 m and none past 90 m, and
/// furniture only near the car; Medium sits between; High draws every
/// crown in full to 450 m.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Band {
    /// Trunks, conifers and palm heads.
    Tree,
    /// A broadleaf crown of leaf cards, by shape: fewer cards at Low.
    Crown(u8),
    /// The few cards that stand in for a crown further out.
    FarCrown,
    /// A parked car's body and its glass, lamps and wheels.
    CarNear,
    /// The boxes that stand in for a parked car further out.
    CarFar,
    /// Meters, hydrants, bins, benches and racks.
    Small,
    /// Shelters, utility poles and wires, hedges and fences.
    Large,
    /// Light poles.
    Pole,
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
            Band::Tree => shown(at([300.0, 450.0, 450.0]), at([50.0, 60.0, 60.0])),
            Band::Crown(_) => shown(at([70.0, 160.0, 450.0]), at([15.0, 25.0, 60.0])),
            Band::FarCrown if q == Quality::High => NEVER,
            Band::FarCrown => between(
                at([70.0, 160.0, 0.0]),
                at([15.0, 25.0, 0.0]),
                at([300.0, 450.0, 0.0]),
                50.0,
            ),
            Band::CarNear => shown(at([25.0, 40.0, 55.0]), at([7.0, 10.0, 10.0])),
            Band::CarFar => between(
                at([25.0, 40.0, 55.0]),
                at([7.0, 10.0, 10.0]),
                at([90.0, 140.0, 170.0]),
                at([25.0, 35.0, 40.0]),
            ),
            Band::Small => shown(at([60.0, 100.0, 140.0]), at([15.0, 25.0, 30.0])),
            Band::Large => shown(at([150.0, 220.0, 320.0]), 30.0),
            Band::Pole => shown(at([160.0, 220.0, 260.0]), at([40.0, 50.0, 60.0])),
        }
    }
}

/// Never drawn.
const NEVER: VisibilityRange = VisibilityRange {
    start_margin: f32::MAX..f32::MAX,
    end_margin: f32::MAX..f32::MAX,
    use_aabb: false,
};

/// Parts placed a frame once the game is shown: a tile brings a thousand or
/// more, which in one frame stall it for tens of milliseconds. Tiles load
/// 1,000 m out and trees show within 450 m, so none is seen arriving.
const PER_FRAME: usize = 200;

/// Trees and poles waiting to be placed.
#[derive(Resource, Default)]
pub struct Unplaced(VecDeque<Part>);

/// Places the next waiting parts whose tile is still there, drawn as the
/// quality level is now.
pub fn place_some(
    mut commands: Commands,
    mut unplaced: ResMut<Unplaced>,
    tiles: Query<Entity>,
    graphics: Res<Graphics>,
    trees: Option<Res<TreeKit>>,
) {
    let shown = crate::ipc::READY.load(std::sync::atomic::Ordering::Relaxed);
    let take = if shown { PER_FRAME } else { usize::MAX }.min(unplaced.0.len());
    let q = graphics.0;
    let parts: Vec<_> = unplaced
        .0
        .drain(..take)
        .filter(|part| tiles.contains(part.4.parent()))
        .map(|(mesh, material, transform, band, parent)| {
            let mesh = match (band, &trees) {
                (Band::Crown(k), Some(kit)) => Mesh3d(kit.crown(k, q)),
                _ => mesh,
            };
            (mesh, material, transform, band, parent, band.range(q))
        })
        .collect();
    commands.spawn_batch(parts);
}

/// Draws the placed parts as the quality level says when it changes.
pub fn follow_quality(
    graphics: Res<Graphics>,
    trees: Option<Res<TreeKit>>,
    mut parts: Query<(&Band, &mut VisibilityRange, &mut Mesh3d)>,
) {
    if !graphics.is_changed() {
        return;
    }
    let q = graphics.0;
    for (&band, mut range, mut mesh) in &mut parts {
        *range = band.range(q);
        if let (Band::Crown(k), Some(kit)) = (band, &trees) {
            mesh.0 = kit.crown(k, q);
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
const WALK_LIGHT: f32 = 6.5;

/// Trees and poles as (base, height), relative to the tile corner; parked
/// cars and street furniture in world meters.
pub struct Props {
    corner: DVec3,
    trees: Vec<Plant>,
    poles: Vec<(Vec3, f32)>,
    cars: Vec<Parked>,
    furniture: Vec<Placed>,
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
        Self {
            corner,
            trees: trees::standing(tile)
                .map(|t| Plant::new(t, corner))
                .collect(),
            poles: tile
                .lights
                .iter()
                .map(|l| ((l.pos - corner).as_vec3(), l.height))
                .collect(),
            cars: parked::cars(tile, graph, segments),
            furniture: furniture::place(tile, graph, segments, nodes),
        }
    }

    /// Where the parked cars and the sturdy street furniture stand, in
    /// world meters on the ground plane, with their radius, for posts the
    /// car can hit.
    pub fn posts(&self) -> Vec<(DVec2, f32)> {
        self.cars
            .iter()
            .flat_map(Parked::posts)
            .chain(furniture::posts(&self.furniture))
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
        let trees = TreeKit::get(world);
        let arms: Vec<f32> = self
            .poles
            .iter()
            .map(|&(base, _)| arm_yaw(world, self.corner + base.as_dvec3()))
            .collect();
        let mut parts = Vec::new();
        for tree in &self.trees {
            tree.parts(&trees, root, &mut parts);
        }
        let cars = CarKit::get(world);
        for car in &self.cars {
            let at = Transform::from_translation((car.pos - self.corner).as_vec3())
                .with_rotation(Quat::from_rotation_y(car.yaw as f32));
            cars.parts(car, at, root, &mut parts);
        }
        let furniture = FurnitureKit::get(world);
        parts.extend(
            self.furniture
                .iter()
                .map(|p| furniture.part(p, self.corner, root)),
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
                    ChildOf(root),
                ));
            }
        }
        world.resource_mut::<Unplaced>().0.extend(parts);
    }
}

/// Where trees and poles stand in world meters on the ground plane, with
/// their trunk radius, for posts the car can hit.
pub fn posts(tile: &Tile) -> Vec<(DVec2, f32)> {
    let flat = |p: DVec3| DVec2::new(p.x, p.z);
    let trees = trees::standing(tile).map(|t| (flat(t.pos), Plant::new(t, DVec3::ZERO).trunk()));
    let poles = tile.lights.iter().map(|l| (flat(l.pos), 0.12));
    trees.chain(poles).collect()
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
        let a = Props::new(&tile(trees.clone()), &none, &[], &[], DVec3::ZERO);
        let b = Props::new(&tile(trees.clone()), &none, &[], &[], DVec3::ZERO);
        // Palms one of two shapes, conifers as recorded, broadleaf trees in
        // three shapes.
        let shapes: std::collections::HashSet<_> = a.trees.iter().map(|t| t.shape).collect();
        assert_eq!(shapes.len(), 6, "{shapes:?}");
        let heights: Vec<f32> = a.trees.iter().map(|t| t.height).collect();
        assert!(heights.iter().any(|&h| h < 9.7) && heights.iter().any(|&h| h > 10.3));
        assert_eq!(
            heights,
            b.trees.iter().map(|t| t.height).collect::<Vec<_>>()
        );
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
        assert_eq!(posts[0].0, DVec2::new(10.0, 30.0));
        assert!(posts[0].1 > 0.1 && posts[0].1 < 0.4);
        assert_eq!(posts[1].0, DVec2::new(5.0, 6.0));
    }

    #[test]
    fn lower_quality_draws_less_and_hands_crowns_on_without_a_gap() {
        let levels = [Quality::Low, Quality::Medium, Quality::High];
        let bands = [
            Band::Tree,
            Band::Crown(0),
            Band::CarNear,
            Band::CarFar,
            Band::Small,
            Band::Large,
            Band::Pole,
        ];
        for band in bands {
            let ends = levels.map(|q| band.range(q).end_margin.end);
            assert!(
                ends[0] < ends[2] && ends[0] <= ends[1] && ends[1] <= ends[2],
                "{band:?}"
            );
        }
        // Each level's far crown and far car take over where the near ones
        // fade, and High draws its crowns in full all the way.
        for q in [Quality::Low, Quality::Medium] {
            for (near, far) in [
                (Band::Crown(0), Band::FarCrown),
                (Band::CarNear, Band::CarFar),
            ] {
                assert_eq!(
                    near.range(q).end_margin,
                    far.range(q).start_margin,
                    "{near:?}"
                );
            }
        }
        assert!(Band::FarCrown.range(Quality::High) == NEVER);
        let high = Band::Crown(0).range(Quality::High).end_margin.end;
        assert_eq!(high, Band::Tree.range(Quality::High).end_margin.end);
    }
}
