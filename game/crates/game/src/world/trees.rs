//! Street trees: palms and conifers take models of their own and broadleaf
//! trees one of three crowns, at the height and spread the city records,
//! with size, shade and lean varied by a hash of where they stand. All of
//! them share a few meshes and materials, so Bevy draws each kind as one
//! instanced batch.

use super::foliage;
use super::props::{frustum, shown, Part};
use super::roads::hash;
use bevy::{math::DVec3, mesh::VertexAttributeValues, prelude::*};
use pitstop_map::tile::{Tree, TreeKind};
use std::f32::consts::TAU;

/// The city's records list a few trees far taller than any street tree,
/// up to 585 m; they are drawn at this height, with crowns in proportion.
pub const TALLEST_TREE: f32 = 30.0;
pub const CROWN_PER_HEIGHT: f32 = 0.6;
/// How far from the camera trees are drawn, and the distance over which
/// they fade out.
const SHOWN: f32 = 450.0;
const FADE: f32 = 60.0;

/// Crown shapes, each one mesh one meter wide and one meter tall.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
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
pub struct Plant {
    pub base: Vec3,
    pub height: f32,
    pub crown: f32,
    pub shape: Shape,
    pub seed: u64,
}

impl Plant {
    pub fn new(tree: &Tree, corner: DVec3) -> Self {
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
    pub fn trunk(&self) -> f32 {
        if self.shape == Shape::Palm {
            0.22
        } else {
            0.1 + 0.012 * self.height
        }
    }

    /// The tree's trunk and crown, or a palm's head, under `root`;
    /// `leaves` are the palette's.
    pub fn parts(
        &self,
        kit: &TreeKit,
        leaves: &Handle<StandardMaterial>,
        root: Entity,
        parts: &mut Vec<Part>,
    ) {
        let tree = self;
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
                &kit.bark,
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
            shown(SHOWN, FADE),
            ChildOf(root),
        ));
        let leaves = kit
            .leaves
            .get((h(4) * (kit.leaves.len() + 1) as f32) as usize)
            .unwrap_or(leaves);
        parts.push((
            Mesh3d(crown_mesh.clone()),
            MeshMaterial3d(leaves.clone()),
            Transform::from_translation(tree.base + lean * Vec3::Y * crown_at)
                .with_rotation(lean * spin)
                .with_scale(crown_scale),
            shown(SHOWN, FADE),
            ChildOf(root),
        ));
    }
}

/// The meshes and materials trees share beyond the palette's, made on
/// first use.
#[derive(Resource, Clone)]
pub struct TreeKit {
    /// Flared at the foot, with bark.
    trunk: Handle<Mesh>,
    bark: Handle<StandardMaterial>,
    /// One per shape before `Shape::Palm`.
    crowns: [Handle<Mesh>; 4],
    palm_trunk: Handle<Mesh>,
    palm_crown: Handle<Mesh>,
    palm_bark: Handle<StandardMaterial>,
    /// Shades of green beside the palette's own.
    leaves: [Handle<StandardMaterial>; 4],
}

impl TreeKit {
    pub fn get(world: &mut World) -> TreeKit {
        if let Some(kit) = world.get_resource::<TreeKit>() {
            return kit.clone();
        }
        let bark_image = world
            .resource_mut::<Assets<Image>>()
            .add(foliage::textures().bark);
        let mut meshes = world.resource_mut::<Assets<Mesh>>();
        let bole = meshes.add(trunk(
            &[
                (0.0, 1.6),
                (0.03, 1.3),
                (0.08, 1.12),
                (0.2, 1.02),
                (0.6, 0.92),
                (1.0, 0.8),
            ],
            4.0,
        ));
        let crowns = [
            Shape::Round,
            Shape::Upright,
            Shape::Spreading,
            Shape::Conifer,
        ]
        .map(|shape| meshes.add(crown(shape)));
        let palm_trunk = meshes.add(frustum(0.5, 0.42, Color::WHITE));
        let palm_crown = meshes.add(palm());
        let mut materials = world.resource_mut::<Assets<StandardMaterial>>();
        let bark = materials.add(StandardMaterial {
            base_color_texture: Some(bark_image),
            perceptual_roughness: 0.9,
            reflectance: 0.25,
            ..default()
        });
        let mut matte = |color: Color, roughness: f32| {
            materials.add(StandardMaterial {
                base_color: color,
                perceptual_roughness: roughness,
                reflectance: 0.3,
                ..default()
            })
        };
        let leaves = [
            (0.24, 0.34, 0.17),
            (0.29, 0.37, 0.17),
            (0.21, 0.31, 0.19),
            (0.33, 0.36, 0.18),
        ]
        .map(|(r, g, b)| matte(Color::srgb(r, g, b), 0.85));
        let kit = TreeKit {
            trunk: bole,
            bark,
            crowns,
            palm_trunk,
            palm_crown,
            palm_bark: matte(Color::srgb(0.5, 0.45, 0.38), 0.95),
            leaves,
        };
        world.insert_resource(kit.clone());
        kit
    }
}

/// Triangles with every attribute a tree's materials read.
#[derive(Default)]
struct Build {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
    colors: Vec<[f32; 4]>,
    indices: Vec<u32>,
}

impl Build {
    fn vertex(&mut self, p: Vec3, n: Vec3, uv: [f32; 2], shade: f32) -> u32 {
        self.positions.push(p.to_array());
        self.normals.push(n.normalize_or(Vec3::Y).to_array());
        self.uvs.push(uv);
        let s = Color::linear_rgb(shade, shade, shade)
            .to_linear()
            .to_f32_array();
        self.colors.push(s);
        self.positions.len() as u32 - 1
    }

    fn mesh(self) -> Mesh {
        Mesh::new(
            bevy::mesh::PrimitiveTopology::TriangleList,
            bevy::asset::RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
        .with_inserted_indices(bevy::mesh::Indices::U32(self.indices))
    }
}

/// A trunk one meter wide and tall standing on the origin, as rings of
/// (height, width), its bark repeating `repeat` times up it and twice round.
fn trunk(rings: &[(f32, f32)], repeat: f32) -> Mesh {
    const SIDES: u32 = 8;
    let mut b = Build::default();
    for &(y, w) in rings {
        for k in 0..=SIDES {
            let a = (k % SIDES) as f32 / SIDES as f32 * TAU;
            // Buttresses at the foot: some sides flare further than others.
            let foot = 1.0 + (1.0 - y / 0.1).max(0.0) * 0.25 * (3.0 * a).cos();
            let out = Vec3::new(a.cos(), 0.0, a.sin());
            let p = out * 0.5 * w * foot + Vec3::Y * y;
            let shade = 0.8 + 0.2 * y.min(1.0);
            b.vertex(p, out, [2.0 * k as f32 / SIDES as f32, -repeat * y], shade);
        }
    }
    let ring = SIDES + 1;
    for j in 0..rings.len() as u32 - 1 {
        for k in 0..SIDES {
            let a = j * ring + k;
            b.indices
                .extend([a, a + ring, a + 1, a + 1, a + ring, a + ring + 1]);
        }
    }
    b.mesh()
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

/// Sets each vertex's color from its position.
pub fn paint_mesh(mut mesh: Mesh, color: impl Fn(Vec3) -> Color) -> Mesh {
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
        assert!(palm().count_vertices() > 0);
    }
}
