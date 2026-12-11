//! Street trees and light poles, and the ground colors of a tile.
//!
//! Palms and conifers take models of their own and broadleaf trees one of
//! three crowns, at the height and spread the city records, with size,
//! shade and lean varied by a hash of where they stand. Tall light poles
//! carry an arm and a lamp over the nearest lane, short ones a globe. All of
//! them share a few meshes and materials, so Bevy draws each kind as one
//! instanced batch.

use super::landcover::{self, on_ground, Cover};
use super::roads::hash;
use super::{terrain, Geometry, Palette, Roads};
use bevy::{
    camera::visibility::VisibilityRange,
    light::NotShadowCaster,
    math::{DVec2, DVec3},
    mesh::VertexAttributeValues,
    prelude::*,
};
use pitstop_map::tile::{Tile, Tree, TreeKind};
use std::f32::consts::TAU;

/// The city's records list a few trees far taller than any street tree,
/// up to 585 m; they are drawn at this height, with crowns in proportion.
const TALLEST_TREE: f32 = 30.0;
const CROWN_PER_HEIGHT: f32 = 0.6;
/// How far from the camera trees and poles are drawn, and the distance over
/// which they fade out.
const TREES_SHOWN: f32 = 450.0;
const POLES_SHOWN: f32 = 260.0;
const FADE: f32 = 60.0;
/// A light pole's arm reaches toward lanes within this distance.
const ARM_REACH: f64 = 30.0;
/// Poles shorter than this light the walk, with a globe on top.
const WALK_LIGHT: f32 = 6.5;

/// Crown shapes, each one mesh one meter wide and one meter tall.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    Round,
    Upright,
    Spreading,
    Conifer,
    Palm,
}

impl Shape {
    /// Crown height for each meter of crown width.
    fn depth(self) -> f32 {
        match self {
            Shape::Round => 0.85,
            Shape::Upright => 1.35,
            Shape::Spreading => 0.6,
            Shape::Conifer => 2.0,
            Shape::Palm => 1.0,
        }
    }
}

/// The shape of a tree: palms and conifers as the city records them, and
/// broadleaf trees one of three crowns by a hash of where they stand.
fn shape(kind: TreeKind, seed: u64) -> Shape {
    match kind {
        TreeKind::Palm => Shape::Palm,
        TreeKind::Conifer => Shape::Conifer,
        TreeKind::Broadleaf => match (hash(seed ^ 0x7ee) * 9.0) as u32 {
            0..=3 => Shape::Round,
            4..=6 => Shape::Upright,
            _ => Shape::Spreading,
        },
    }
}

/// One tree as drawn, relative to the tile corner.
#[derive(Clone, Debug)]
struct Plant {
    base: Vec3,
    height: f32,
    crown: f32,
    shape: Shape,
    seed: u64,
}

impl Plant {
    fn new(tree: &Tree, corner: DVec3) -> Self {
        let seed = (tree.pos.x * 10.0) as i64 as u64 ^ ((tree.pos.z * 10.0) as i64 as u64) << 20;
        // A tenth either way, so rows of one size do not look stamped.
        let scale = 0.9 + 0.2 * hash(seed ^ 0x51e) as f32;
        let height = tree.height.min(TALLEST_TREE).max(3.0) * scale;
        let crown = tree.crown.min(height * CROWN_PER_HEIGHT).max(1.5) * scale;
        Self {
            base: (tree.pos - corner).as_vec3(),
            height,
            crown,
            shape: shape(tree.kind, seed),
            seed,
        }
    }

    /// The trunk's radius at the ground.
    fn trunk(&self) -> f32 {
        if self.shape == Shape::Palm {
            0.22
        } else {
            0.1 + 0.012 * self.height
        }
    }
}

/// Trees, poles as (base, height), the ground's vertex colors for the near
/// and far terrain meshes, and the tracks, relative to the tile corner.
pub struct Props {
    corner: DVec3,
    trees: Vec<Plant>,
    poles: Vec<(Vec3, f32)>,
    ground: [Vec<[f32; 4]>; 2],
    rails: Option<Mesh>,
}

impl Props {
    pub fn new(tile: &Tile, corner: DVec3) -> Self {
        let cover = Cover::new(tile, corner);
        let ground = [1, terrain::FAR_STEP].map(|step| {
            terrain::colors(&tile.terrain, corner, step, |p| on_ground(cover.color(p)))
        });
        let mut rails = Geometry::new(corner);
        landcover::rails(&mut rails, tile, corner);
        Self {
            rails: rails.into_mesh(),
            corner,
            trees: tile.trees.iter().map(|t| Plant::new(t, corner)).collect(),
            poles: tile
                .lights
                .iter()
                .map(|l| ((l.pos - corner).as_vec3(), l.height))
                .collect(),
            ground,
        }
    }

    /// Spawns under `root` once the tile's meshes exist, after this frame's
    /// earlier commands.
    pub fn spawn(self, commands: &mut Commands, root: Entity, palette: &Palette) {
        let shared = Shared {
            terrain: palette.terrain.clone(),
            bark: palette.bark.clone(),
            leaves: palette.leaves.clone(),
            metal: palette.metal.clone(),
            sphere: palette.sphere.clone(),
            globe: palette.globe.clone(),
        };
        commands.queue(move |world: &mut World| self.place(world, root, &shared));
    }

    fn place(self, world: &mut World, root: Entity, palette: &Shared) {
        paint(world, root, &palette.terrain, &self.ground);
        let kit = Kit::get(world);
        if let Some(rails) = self.rails {
            let mesh = world.resource_mut::<Assets<Mesh>>().add(rails);
            world.spawn((
                Mesh3d(mesh),
                MeshMaterial3d(kit.painted.clone()),
                Transform::default(),
                NotShadowCaster,
                ChildOf(root),
            ));
        }
        let arms: Vec<f32> = self
            .poles
            .iter()
            .map(|&(base, _)| arm_yaw(world, self.corner + base.as_dvec3()))
            .collect();
        let shown = |end: f32| VisibilityRange {
            start_margin: 0.0..0.0,
            end_margin: end - FADE..end,
            use_aabb: false,
        };
        let mut parts = Vec::new();
        for tree in &self.trees {
            let h = |salt: u64| hash(tree.seed ^ salt) as f32;
            let lean = Quat::from_axis_angle(
                Vec3::new((h(1) * TAU).cos(), 0.0, (h(1) * TAU).sin()),
                h(2) * if tree.shape == Shape::Palm { 0.1 } else { 0.05 },
            );
            let spin = Quat::from_rotation_y(h(3) * TAU);
            let crown_h = (tree.crown * tree.shape.depth()).min(tree.height * 0.8);
            let is_palm = tree.shape == Shape::Palm;
            let trunk_h = tree.height - if is_palm { 0.0 } else { crown_h * 0.5 };
            let r = tree.trunk();
            let (trunk_mesh, trunk_mat, crown_mesh, crown_scale) = match tree.shape {
                Shape::Palm => {
                    let s = (tree.crown / 4.5).clamp(0.7, 1.3);
                    (
                        &kit.palm_trunk,
                        &kit.palm_bark,
                        &kit.palm_crown,
                        Vec3::splat(s),
                    )
                }
                shape => (
                    &kit.trunk,
                    &palette.bark,
                    &kit.crowns[shape as usize],
                    Vec3::new(tree.crown, crown_h, tree.crown),
                ),
            };
            let crown_at = if is_palm {
                tree.height
            } else {
                tree.height - crown_h
            };
            parts.push((
                Mesh3d(trunk_mesh.clone()),
                MeshMaterial3d(trunk_mat.clone()),
                Transform::from_translation(tree.base)
                    .with_rotation(lean)
                    .with_scale(Vec3::new(2.0 * r, trunk_h, 2.0 * r)),
                shown(TREES_SHOWN),
                ChildOf(root),
            ));
            let leaves = kit
                .leaves
                .get((h(4) * (kit.leaves.len() + 1) as f32) as usize)
                .unwrap_or(&palette.leaves);
            parts.push((
                Mesh3d(crown_mesh.clone()),
                MeshMaterial3d(leaves.clone()),
                Transform::from_translation(tree.base + lean * Vec3::Y * crown_at)
                    .with_rotation(lean * spin)
                    .with_scale(crown_scale),
                shown(TREES_SHOWN),
                ChildOf(root),
            ));
        }
        for (&(base, height), &yaw) in self.poles.iter().zip(&arms) {
            parts.push((
                Mesh3d(kit.trunk.clone()),
                MeshMaterial3d(palette.metal.clone()),
                Transform::from_translation(base).with_scale(Vec3::new(0.24, height, 0.24)),
                shown(POLES_SHOWN),
                ChildOf(root),
            ));
            // Short poles light the walk with a globe on top; tall ones the
            // road from an arm.
            let (mesh, material, transform) = if height < WALK_LIGHT {
                (
                    &palette.sphere,
                    &palette.globe,
                    Transform::from_translation(base + Vec3::Y * (height + 0.25))
                        .with_scale(Vec3::new(0.5, 0.65, 0.5)),
                )
            } else {
                (
                    &kit.lamp,
                    &kit.painted,
                    Transform::from_translation(base + Vec3::Y * height)
                        .with_rotation(Quat::from_rotation_y(yaw)),
                )
            };
            parts.push((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                transform,
                shown(POLES_SHOWN),
                ChildOf(root),
            ));
        }
        world.spawn_batch(parts);
    }
}

/// Where trees and poles stand in world meters on the ground plane, with
/// their trunk radius, for posts the car can hit.
// Read once the car collides with them.
#[allow(dead_code)]
pub fn posts(tile: &Tile) -> Vec<(DVec2, f32)> {
    let flat = |p: DVec3| DVec2::new(p.x, p.z);
    let trees = tile
        .trees
        .iter()
        .map(|t| (flat(t.pos), Plant::new(t, DVec3::ZERO).trunk()));
    let poles = tile.lights.iter().map(|l| (flat(l.pos), 0.12));
    trees.chain(poles).collect()
}

/// Gives the terrain meshes under `root` the ground's colors, matching
/// each mesh by its vertex count.
// shortcut: the world module builds terrain before it reads the tile's
// buildings, so the colors arrive here; pass the tile to `terrain::build`
// and paint them there instead.
fn paint(
    world: &mut World,
    root: Entity,
    terrain: &Handle<StandardMaterial>,
    ground: &[Vec<[f32; 4]>],
) {
    let Some(children) = world.get::<Children>(root) else {
        return;
    };
    let meshes: Vec<Handle<Mesh>> = children
        .iter()
        .filter(|&c| {
            world
                .get::<MeshMaterial3d<StandardMaterial>>(c)
                .is_some_and(|m| m.0 == *terrain)
        })
        .filter_map(|c| world.get::<Mesh3d>(c).map(|m| m.0.clone()))
        .collect();
    let mut assets = world.resource_mut::<Assets<Mesh>>();
    for handle in meshes {
        let Some(mut mesh) = assets.get_mut(&handle) else {
            continue;
        };
        let count = mesh.count_vertices();
        if let Some(colors) = ground.iter().find(|c| c.len() == count) {
            mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors.clone());
        }
    }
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

/// The palette's handles that trees and poles use.
struct Shared {
    terrain: Handle<StandardMaterial>,
    bark: Handle<StandardMaterial>,
    leaves: Handle<StandardMaterial>,
    metal: Handle<StandardMaterial>,
    sphere: Handle<Mesh>,
    globe: Handle<StandardMaterial>,
}

/// The meshes and materials trees and poles share beyond the palette's,
/// made on first use.
#[derive(Resource, Clone)]
struct Kit {
    trunk: Handle<Mesh>,
    /// One per shape before `Shape::Palm`.
    crowns: [Handle<Mesh>; 4],
    palm_trunk: Handle<Mesh>,
    palm_crown: Handle<Mesh>,
    lamp: Handle<Mesh>,
    palm_bark: Handle<StandardMaterial>,
    /// Shades of green beside the palette's own.
    leaves: [Handle<StandardMaterial>; 4],
    /// Takes its colors from the vertices.
    painted: Handle<StandardMaterial>,
}

impl Kit {
    fn get(world: &mut World) -> Kit {
        if let Some(kit) = world.get_resource::<Kit>() {
            return kit.clone();
        }
        let mut meshes = world.resource_mut::<Assets<Mesh>>();
        let trunk = meshes.add(frustum(0.5, 0.32, Color::WHITE));
        let crowns = [
            Shape::Round,
            Shape::Upright,
            Shape::Spreading,
            Shape::Conifer,
        ]
        .map(|shape| meshes.add(crown(shape)));
        let palm_trunk = meshes.add(frustum(0.5, 0.42, Color::WHITE));
        let palm_crown = meshes.add(palm());
        let lamp = meshes.add(lamp());
        let mut materials = world.resource_mut::<Assets<StandardMaterial>>();
        let mut matte = |color: Color, roughness: f32| {
            materials.add(StandardMaterial {
                base_color: color,
                perceptual_roughness: roughness,
                reflectance: 0.3,
                ..default()
            })
        };
        let leaves = [
            (0.3, 0.45, 0.2),
            (0.36, 0.48, 0.2),
            (0.25, 0.4, 0.24),
            (0.42, 0.46, 0.22),
        ]
        .map(|(r, g, b)| matte(Color::srgb(r, g, b), 0.85));
        let kit = Kit {
            trunk,
            crowns,
            palm_trunk,
            palm_crown,
            lamp,
            palm_bark: matte(Color::srgb(0.5, 0.45, 0.38), 0.95),
            leaves,
            painted: matte(Color::WHITE, 0.55),
        };
        world.insert_resource(kit.clone());
        kit
    }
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

/// A crown of leaf clumps, one meter wide and tall, standing on the origin,
/// darker underneath where the sky does not reach.
fn crown(shape: Shape) -> Mesh {
    // Clumps as (middle, radius), across and up.
    let clumps: Vec<(Vec3, f32)> = match shape {
        Shape::Round => vec![
            (Vec3::new(0.0, 0.55, 0.0), 0.36),
            (Vec3::new(0.2, 0.42, 0.12), 0.26),
            (Vec3::new(-0.2, 0.45, 0.1), 0.26),
            (Vec3::new(0.05, 0.42, -0.22), 0.26),
            (Vec3::new(-0.08, 0.75, 0.05), 0.24),
        ],
        Shape::Upright => vec![
            (Vec3::new(0.0, 0.3, 0.0), 0.34),
            (Vec3::new(0.06, 0.55, -0.04), 0.4),
            (Vec3::new(-0.04, 0.8, 0.04), 0.3),
        ],
        Shape::Spreading => (0..6)
            .map(|k| {
                let a = k as f32 / 6.0 * TAU;
                (Vec3::new(0.3 * a.cos(), 0.5, 0.3 * a.sin()), 0.22)
            })
            .chain([(Vec3::new(0.0, 0.6, 0.0), 0.32)])
            .collect(),
        Shape::Conifer => return conifer(),
        Shape::Palm => unreachable!("palms have their own model"),
    };
    let mut mesh: Option<Mesh> = None;
    for (k, &(middle, radius)) in clumps.iter().enumerate() {
        let clump = lumpy(
            Sphere::new(1.0).mesh().ico(1).expect("a small icosphere"),
            k as u64,
        )
        .scaled_by(Vec3::new(radius, radius * 0.85, radius))
        .translated_by(middle);
        match &mut mesh {
            Some(m) => m.merge(&clump).expect("clumps share attributes"),
            None => mesh = Some(clump),
        }
    }
    let mesh = mesh.expect("a crown has clumps");
    paint_mesh(mesh, |p| sky_shade(p.y))
}

/// Three stacked cones.
fn conifer() -> Mesh {
    let mut mesh = Cone {
        radius: 0.5,
        height: 0.55,
    }
    .mesh()
    .resolution(8)
    .build()
    .translated_by(Vec3::Y * 0.3);
    for (radius, height, y) in [(0.38, 0.45, 0.55), (0.24, 0.4, 0.8)] {
        let cone = Cone { radius, height }
            .mesh()
            .resolution(8)
            .build()
            .translated_by(Vec3::Y * y);
        mesh.merge(&cone).expect("cones share attributes");
    }
    paint_mesh(mesh, |p| sky_shade(p.y))
}

/// Darker low in a crown, as leaves shade each other from the sky.
fn sky_shade(y: f32) -> Color {
    let v = 0.55 + 0.45 * y.clamp(0.0, 1.0);
    Color::linear_rgb(v, v, v)
}

/// Pushes each vertex of a ball in or out a little, the same for vertices
/// at the same place, so a clump is not a perfect ball.
fn lumpy(mut mesh: Mesh, seed: u64) -> Mesh {
    if let Some(VertexAttributeValues::Float32x3(positions)) =
        mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION)
    {
        for p in positions.iter_mut() {
            let key = p
                .iter()
                .fold(seed, |h, c| h.wrapping_mul(31) ^ (c * 1e4) as i64 as u64);
            *p = (Vec3::from(*p) * (0.85 + 0.3 * hash(key) as f32)).to_array();
        }
    }
    mesh
}

/// A fan palm's head, about 4.5 m across, from the top of its trunk: a skirt
/// of dead fronds hanging below and three tiers of fronds.
fn palm() -> Mesh {
    let skirt = paint_mesh(
        ConicalFrustum {
            radius_top: 0.5,
            radius_bottom: 0.7,
            height: 2.0,
        }
        .mesh()
        .resolution(9)
        .build()
        .translated_by(Vec3::Y * -1.1),
        |_| Color::srgb(0.48, 0.4, 0.29),
    );
    let mut fronds = Fronds::default();
    for (count, lift, droop, offset) in [
        (6, 0.7, 0.2, 0.0),
        (7, 0.25, 0.7, 0.5),
        (7, -0.2, 1.1, 0.25),
    ] {
        for k in 0..count {
            let a = (k as f32 + offset) / count as f32 * TAU;
            fronds.add(a, lift, droop);
        }
    }
    let mut mesh = fronds.mesh();
    mesh.merge(&skirt).expect("the skirt shares attributes");
    mesh
}

/// Leaf blades as flat two-sided strips.
#[derive(Default)]
struct Fronds {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
    indices: Vec<u32>,
}

impl Fronds {
    /// A frond leaving the head toward `angle`, rising `lift` meters at its
    /// stalk's end and then falling `droop` meters to its tip.
    fn add(&mut self, angle: f32, lift: f32, droop: f32) {
        let out = Vec3::new(angle.cos(), 0.0, angle.sin());
        let side = Vec3::new(-out.z, 0.0, out.x);
        // Along the frond: (distance out, height, half width).
        let sections = [
            (0.0, 0.1, 0.06),
            (0.9, 0.1 + lift, 0.08),
            (1.4, 0.1 + lift * 0.9, 0.55),
            (1.9, 0.1 + lift * 0.6 - droop * 0.4, 0.62),
            (2.3, 0.1 + lift * 0.3 - droop, 0.35),
        ];
        for facing in [1.0f32, -1.0] {
            let first = self.positions.len() as u32;
            for (k, &(r, y, w)) in sections.iter().enumerate() {
                let middle = out * r + Vec3::Y * y;
                let v = 0.45 + 0.55 * k as f32 / (sections.len() - 1) as f32;
                for s in [-1.0, 1.0] {
                    self.positions.push((middle + side * s * w).to_array());
                    self.normals.push((Vec3::Y * facing).to_array());
                    self.colors.push([0.2 * v, 0.33 * v, 0.1 * v, 1.0]);
                }
            }
            for k in 0..sections.len() as u32 - 1 {
                let (a, b, c, d) = (
                    first + 2 * k,
                    first + 2 * k + 1,
                    first + 2 * k + 3,
                    first + 2 * k + 2,
                );
                if facing > 0.0 {
                    self.indices.extend([a, b, c, a, c, d]);
                } else {
                    self.indices.extend([a, d, c, a, c, b]);
                }
            }
        }
    }

    fn mesh(self) -> Mesh {
        let n = self.positions.len();
        Mesh::new(
            bevy::mesh::PrimitiveTopology::TriangleList,
            bevy::asset::RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0f32; 2]; n])
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
        .with_inserted_indices(bevy::mesh::Indices::U32(self.indices))
    }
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

/// Sets each vertex's color from its position.
fn paint_mesh(mut mesh: Mesh, color: impl Fn(Vec3) -> Color) -> Mesh {
    let colors: Vec<[f32; 4]> = match mesh.attribute(Mesh::ATTRIBUTE_POSITION) {
        Some(VertexAttributeValues::Float32x3(p)) => p
            .iter()
            .map(|&p| color(Vec3::from(p)).to_linear().to_f32_array())
            .collect(),
        _ => return mesh,
    };
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;
    use pitstop_map::tile::{HeightGrid, LightPole};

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

    fn tree(height: f32, crown: f32) -> Tree {
        Tree {
            pos: DVec3::new(10.0, 20.0, 30.0),
            height,
            crown,
            kind: TreeKind::Broadleaf,
        }
    }

    #[test]
    fn implausible_trees_are_drawn_at_street_tree_size() {
        let props = Props::new(&tile(vec![tree(585.2, 351.1), tree(8.0, 4.8)]), DVec3::ZERO);
        let tall = &props.trees[0];
        assert!(
            tall.height <= TALLEST_TREE * 1.1 && tall.crown <= tall.height * CROWN_PER_HEIGHT * 1.1
        );
        let small = &props.trees[1];
        assert!((small.height - 8.0).abs() <= 0.8 && (small.crown - 4.8).abs() <= 0.5);
    }

    #[test]
    fn trees_vary_but_each_stays_the_same() {
        let kinds = [TreeKind::Broadleaf, TreeKind::Palm, TreeKind::Conifer];
        let trees: Vec<Tree> = (0..200)
            .map(|k| Tree {
                pos: DVec3::new(f64::from(k) * 7.3, 0.0, f64::from(k % 13) * 11.0),
                height: 10.0,
                crown: 6.0,
                kind: kinds[k as usize % 10 / 4],
            })
            .collect();
        let a = Props::new(&tile(trees.clone()), DVec3::ZERO);
        let b = Props::new(&tile(trees.clone()), DVec3::ZERO);
        // Palms and conifers as recorded; broadleaf trees in three shapes.
        for (plant, tree) in a.trees.iter().zip(&trees) {
            let recorded = match tree.kind {
                TreeKind::Palm => Some(Shape::Palm),
                TreeKind::Conifer => Some(Shape::Conifer),
                TreeKind::Broadleaf => None,
            };
            assert!(recorded.is_none_or(|s| s == plant.shape));
        }
        let shapes: std::collections::HashSet<_> =
            a.trees.iter().map(|t| t.shape as usize).collect();
        assert_eq!(shapes.len(), 5, "{shapes:?}");
        let heights: Vec<f32> = a.trees.iter().map(|t| t.height).collect();
        assert!(heights.iter().any(|&h| h < 9.7) && heights.iter().any(|&h| h > 10.3));
        assert_eq!(
            heights,
            b.trees.iter().map(|t| t.height).collect::<Vec<_>>()
        );
    }

    #[test]
    fn posts_stand_where_trees_and_poles_do() {
        let posts = posts(&tile(vec![tree(8.0, 4.8)]));
        assert_eq!(posts.len(), 2);
        assert_eq!(posts[0].0, DVec2::new(10.0, 30.0));
        assert!(posts[0].1 > 0.1 && posts[0].1 < 0.4);
        assert_eq!(posts[1].0, DVec2::new(5.0, 6.0));
    }

    #[test]
    fn models_are_upright_and_sized() {
        for shape in [
            Shape::Round,
            Shape::Upright,
            Shape::Spreading,
            Shape::Conifer,
        ] {
            let mesh = crown(shape);
            let Some(VertexAttributeValues::Float32x3(p)) =
                mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            else {
                panic!("a crown has positions");
            };
            let (lo, hi) = p.iter().fold((Vec3::MAX, Vec3::MIN), |(lo, hi), &q| {
                (lo.min(Vec3::from(q)), hi.max(Vec3::from(q)))
            });
            assert!(lo.y > -0.05 && hi.y < 1.1, "{shape:?} spans {lo} to {hi}");
            assert!(
                hi.x - lo.x > 0.7 && hi.x - lo.x < 1.2,
                "{shape:?} is {} wide",
                hi.x - lo.x
            );
        }
        assert!(palm().count_vertices() > 0 && lamp().count_vertices() > 0);
    }
}
