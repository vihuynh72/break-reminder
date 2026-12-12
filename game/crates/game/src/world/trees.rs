//! Street trees as a driver sees them. A broadleaf crown is clusters of
//! leaf cards round limbs from the trunk, lit as one rounded mass and
//! letting light through; its leaf texture keeps its coverage with
//! distance (see `foliage`). Below High quality, three crossed cards stand
//! in for it further out, and at Low the near crown has fewer, larger
//! cards (see `props::Band`). Trunks flare at the ground and carry bark.
//! Palms come in the two shapes the city's streets are known for: tall thin
//! fan palms with a small head of fans, trimmed or over a skirt of dead
//! fronds, and stout feather palms with a full head of arching fronds.
//! Every model is one shared mesh, so each kind draws as a batch.

use super::foliage::{self, Region, CLUSTERS, DEAD, FAN, FROND, LIMB};
use super::props::{Band, Part};
use super::roads::hash;
use bevy::{
    math::{DVec2, DVec3},
    prelude::*,
};
use pitstop_core::ipc::Quality;
use pitstop_map::tile::{inside, Tile, Tree, TreeKind};
use std::f32::consts::{PI, TAU};

/// The city's records list a few trees far taller than any street tree,
/// up to 585 m; they are drawn at this height, with crowns in proportion.
pub const TALLEST_TREE: f32 = 30.0;
/// Measured crowns run to about 1.2 times their tree's height and 20 m
/// across; records past either are the inventory's mistakes.
pub const CROWN_PER_HEIGHT: f32 = 1.2;
pub const WIDEST_CROWN: f32 = 20.0;

/// Crown shapes. Broadleaf crowns are one meter wide and tall.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Shape {
    Round,
    Upright,
    Spreading,
    Conifer,
    FanPalm,
    FeatherPalm,
}

impl Shape {
    /// Crown height for each meter of crown width.
    fn depth(self) -> f32 {
        match self {
            Shape::Round => 0.85,
            Shape::Upright => 1.35,
            Shape::Spreading => 0.6,
            Shape::Conifer => 2.0,
            Shape::FanPalm | Shape::FeatherPalm => 1.0,
        }
    }

    fn is_palm(self) -> bool {
        matches!(self, Shape::FanPalm | Shape::FeatherPalm)
    }
}

/// The shape of a tree: conifers as the city records them; palms with a
/// crown wide for their height (date and queen palms) as feather palms and
/// the rest as fan palms; broadleaf trees one of three crowns by a hash of
/// where they stand.
fn shape(tree: &Tree, seed: u64) -> Shape {
    match tree.kind {
        TreeKind::Conifer => Shape::Conifer,
        TreeKind::Palm if tree.crown >= 0.45 * tree.height || tree.crown >= 7.0 => {
            Shape::FeatherPalm
        }
        TreeKind::Palm => Shape::FanPalm,
        TreeKind::Broadleaf => match (hash(seed ^ 0x7ee) * 9.0) as u32 {
            0..=3 => Shape::Round,
            4..=6 => Shape::Upright,
            _ => Shape::Spreading,
        },
    }
}

/// The tile's trees that stand clear of its buildings: the records put a
/// few inside a building's outline or against its wall, where only a crown
/// would show, sticking out of the wall.
pub fn standing(tile: &Tile) -> impl Iterator<Item = &Tree> {
    const WALL: f64 = 0.5;
    let boxes: Vec<(DVec2, DVec2)> = tile
        .buildings
        .iter()
        .map(|b| {
            b.footprint
                .iter()
                .fold((DVec2::INFINITY, DVec2::NEG_INFINITY), |(lo, hi), p| {
                    (lo.min(*p), hi.max(*p))
                })
        })
        .collect();
    tile.trees.iter().filter(move |t| {
        let p = DVec2::new(t.pos.x, t.pos.z);
        let against = |f: &[DVec2]| {
            (0..f.len()).any(|k| {
                let (a, b) = (f[k], f[(k + 1) % f.len()]);
                let t = ((p - a).dot(b - a) / (b - a).length_squared().max(1e-9)).clamp(0.0, 1.0);
                p.distance(a + (b - a) * t) < WALL
            })
        };
        !tile.buildings.iter().zip(&boxes).any(|(b, &(lo, hi))| {
            p.cmpge(lo - WALL).all()
                && p.cmple(hi + WALL).all()
                && (inside(std::slice::from_ref(&b.footprint), p) || against(&b.footprint))
        })
    })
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
        let crown = tree
            .crown
            .min(height * CROWN_PER_HEIGHT)
            .min(WIDEST_CROWN)
            .max(1.5)
            * scale;
        Self {
            base: (tree.pos - corner).as_vec3(),
            height,
            crown,
            shape: shape(tree, seed),
            seed,
        }
    }

    /// The trunk's radius at the ground, above its flare.
    pub fn trunk(&self) -> f32 {
        match self.shape {
            Shape::FanPalm => 0.22,
            Shape::FeatherPalm if self.crown >= 7.0 => 0.45,
            Shape::FeatherPalm => 0.26,
            _ => 0.1 + 0.012 * self.height,
        }
    }

    /// The tree's parts: a trunk, and a crown near and far or a palm's head.
    pub fn parts(&self, kit: &TreeKit, root: Entity, parts: &mut Vec<Part>) {
        let h = |salt: u64| hash(self.seed ^ salt) as f32;
        let lean = Quat::from_axis_angle(
            Vec3::new((h(1) * TAU).cos(), 0.0, (h(1) * TAU).sin()),
            h(2) * if self.shape.is_palm() { 0.1 } else { 0.05 },
        );
        let spin = Quat::from_rotation_y(h(3) * TAU);
        // Street trees are pruned clear of the walk and the road, and grow
        // their crowns down to there: a tall tree recorded with a narrow
        // crown is a tall crown, not a crown on a long pole.
        let clear = 2.8 + 2.0 * h(6);
        let crown_h = (self.crown * self.shape.depth())
            .max((self.height - clear) * 0.8)
            .min(self.height * 0.8);
        let trunk_h = self.height
            - if self.shape.is_palm() {
                0.0
            } else {
                crown_h * 0.5
            };
        let r = self.trunk();
        let (trunk, bark) = match self.shape {
            Shape::FanPalm => (&kit.fan_trunk, &kit.palm_bark),
            Shape::FeatherPalm => (&kit.feather_trunk, &kit.palm_bark),
            _ => (&kit.trunk, &kit.bark),
        };
        let part = |mesh: &Handle<Mesh>, material: &Handle<StandardMaterial>, transform, band| {
            (
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                transform,
                band,
                ChildOf(root),
            )
        };
        parts.push(part(
            trunk,
            bark,
            Transform::from_translation(self.base)
                .with_rotation(lean * spin)
                .with_scale(Vec3::new(2.0 * r, trunk_h, 2.0 * r)),
            Band::Tree,
        ));
        let tint = (h(4) * TINTS.len() as f32) as usize % TINTS.len();
        if self.shape.is_palm() {
            let (head, scale) = match self.shape {
                Shape::FanPalm => (
                    &kit.fan[usize::from(h(5) < 0.35)],
                    (self.crown / 4.0).clamp(0.75, 1.35),
                ),
                _ => (&kit.feather, (self.crown / 9.0).clamp(0.6, 1.3)),
            };
            parts.push(part(
                head,
                &kit.palm_leaves[tint % 2],
                Transform::from_translation(self.base + lean * Vec3::Y * self.height)
                    .with_rotation(lean * spin)
                    .with_scale(Vec3::splat(scale)),
                Band::Tree,
            ));
            return;
        }
        let crown =
            Transform::from_translation(self.base + lean * Vec3::Y * (self.height - crown_h))
                .with_rotation(lean * spin)
                .with_scale(Vec3::new(self.crown, crown_h, self.crown));
        if self.shape == Shape::Conifer {
            parts.push(part(&kit.cones, &kit.conifer, crown, Band::Tree));
            return;
        }
        let k = self.shape as u8;
        let leaves = &kit.leaves[tint];
        parts.push(part(
            &kit.cards[0][k as usize],
            leaves,
            crown,
            Band::Crown(k),
        ));
        parts.push(part(&kit.far, leaves, crown, Band::FarCrown));
    }
}

/// The meshes and materials every tree shares, made on first use.
#[derive(Resource, Clone)]
pub struct TreeKit {
    trunk: Handle<Mesh>,
    fan_trunk: Handle<Mesh>,
    feather_trunk: Handle<Mesh>,
    /// Leaf-card crowns, full and with fewer cards, by broadleaf shape.
    cards: [[Handle<Mesh>; 3]; 2],
    /// The few crossed cards that stand in for a crown further out.
    far: Handle<Mesh>,
    cones: Handle<Mesh>,
    /// A fan palm's head with and without its skirt of dead fronds.
    fan: [Handle<Mesh>; 2],
    feather: Handle<Mesh>,
    bark: Handle<StandardMaterial>,
    palm_bark: Handle<StandardMaterial>,
    /// Leaves in a few greens.
    leaves: [Handle<StandardMaterial>; 4],
    palm_leaves: [Handle<StandardMaterial>; 2],
    conifer: Handle<StandardMaterial>,
}

/// Greens a crown's leaves are tinted, as sRGB multipliers.
const TINTS: [(f32, f32, f32); 4] = [
    (1.0, 1.0, 1.0),
    (0.9, 0.97, 0.85),
    (1.08, 1.0, 0.78),
    (0.82, 0.9, 0.92),
];

impl TreeKit {
    pub fn get(world: &mut World) -> TreeKit {
        if let Some(kit) = world.get_resource::<TreeKit>() {
            return kit.clone();
        }
        let textures = foliage::textures();
        let mut images = world.resource_mut::<Assets<Image>>();
        let atlas = images.add(textures.atlas);
        let bark_image = images.add(textures.bark);
        let palm_image = images.add(textures.palm_bark);
        let mut meshes = world.resource_mut::<Assets<Mesh>>();
        let broadleaf = [Shape::Round, Shape::Upright, Shape::Spreading];
        let cards = [FULL, LIGHT].map(|cards| broadleaf.map(|s| meshes.add(card_crown(s, cards))));
        let far = meshes.add(far_crown());
        let cones = meshes.add(conifer());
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
        let fan_trunk = meshes.add(trunk(
            &[
                (0.0, 1.7),
                (0.02, 1.3),
                (0.05, 1.08),
                (0.2, 1.0),
                (1.0, 0.82),
            ],
            14.0,
        ));
        let feather_trunk = meshes.add(trunk(
            &[(0.0, 1.3), (0.04, 1.08), (0.3, 1.0), (1.0, 0.95)],
            5.0,
        ));
        let fan = [false, true].map(|skirt| meshes.add(fan_palm(skirt)));
        let feather = meshes.add(feather_palm());
        let mut materials = world.resource_mut::<Assets<StandardMaterial>>();
        let mut leaves = |tint: (f32, f32, f32)| {
            materials.add(StandardMaterial {
                base_color: Color::srgb(tint.0, tint.1, tint.2),
                base_color_texture: Some(atlas.clone()),
                alpha_mode: AlphaMode::Mask(0.5),
                // Lit from both sides as one rounded mass, by the normals.
                cull_mode: None,
                perceptual_roughness: 0.92,
                reflectance: 0.08,
                diffuse_transmission: 0.2,
                ..default()
            })
        };
        let greens = TINTS.map(&mut leaves);
        let palm_leaves = [(1.0, 1.0, 1.0), (0.92, 0.98, 0.86)].map(&mut leaves);
        let mut matte = |color: Color, texture: Option<Handle<Image>>| {
            materials.add(StandardMaterial {
                base_color: color,
                base_color_texture: texture,
                perceptual_roughness: 0.9,
                reflectance: 0.25,
                ..default()
            })
        };
        let kit = TreeKit {
            trunk: bole,
            fan_trunk,
            feather_trunk,
            cards,
            far,
            cones,
            fan,
            feather,
            bark: matte(Color::WHITE, Some(bark_image)),
            palm_bark: matte(Color::WHITE, Some(palm_image)),
            leaves: greens,
            palm_leaves,
            conifer: matte(Color::srgb(0.16, 0.25, 0.16), None),
        };
        world.insert_resource(kit.clone());
        kit
    }

    /// The leaf-card crown of broadleaf shape `k` drawn at quality `q`.
    pub fn crown(&self, k: u8, q: Quality) -> Handle<Mesh> {
        let light = usize::from(q == Quality::Low);
        self.cards[light][usize::from(k)].clone()
    }
}

/// How many leaf clusters a crown has round its edge and in its core, and
/// how many crossed cards each.
#[derive(Clone, Copy)]
struct Cards {
    outer: u64,
    core: u64,
    crossed: u64,
}

const FULL: Cards = Cards {
    outer: 28,
    core: 8,
    crossed: 3,
};
const LIGHT: Cards = Cards {
    outer: 16,
    core: 4,
    crossed: 2,
};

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

    /// A quad from corners counter-clockwise from the bottom left of its
    /// picture, with the picture's corners and a normal and shade at each.
    fn quad(
        &mut self,
        corners: [Vec3; 4],
        region: Region,
        normal: impl Fn(Vec3) -> Vec3,
        shade: impl Fn(Vec3) -> f32,
    ) {
        let uv = [(0.0, 1.0), (1.0, 1.0), (1.0, 0.0), (0.0, 0.0)];
        let k: Vec<u32> = corners
            .iter()
            .zip(uv)
            .map(|(&p, (u, v))| self.vertex(p, normal(p), region.uv(u, v), shade(p)))
            .collect();
        self.indices.extend([k[0], k[1], k[2], k[0], k[2], k[3]]);
    }

    /// A tube along `path`, `sides` round, its radius at each point, its
    /// bark from the limb region.
    fn tube(&mut self, path: &[(Vec3, f32)], sides: u32, shade: f32) {
        for (j, &(p, r)) in path.iter().enumerate() {
            let next = path[(j + 1).min(path.len() - 1)].0;
            let prev = path[j.saturating_sub(1)].0;
            let along = (next - prev).normalize_or(Vec3::Y);
            let side = along.any_orthonormal_vector();
            let other = along.cross(side);
            for k in 0..=sides {
                let a = k as f32 / sides as f32 * TAU;
                let out = side * a.cos() + other * a.sin();
                let v = j as f32 / (path.len() - 1) as f32;
                self.vertex(p + out * r, out, LIMB.uv(k as f32 / sides as f32, v), shade);
            }
        }
        let ring = sides + 1;
        let first = self.positions.len() as u32 - ring * path.len() as u32;
        for j in 0..path.len() as u32 - 1 {
            for k in 0..sides {
                let a = first + j * ring + k;
                let b = a + ring;
                self.indices.extend([a, b, a + 1, a + 1, b, b + 1]);
            }
        }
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

/// The widest a broadleaf crown is, across, at each height of its unit box.
fn profile(shape: Shape, y: f32) -> f32 {
    let y = y.clamp(0.0, 1.0);
    match shape {
        Shape::Upright => 0.47 * (PI * y).sin().powf(0.7) * (0.55 + 0.45 * y),
        Shape::Spreading => 0.5 * (PI * (0.15 + 0.85 * y)).sin().powf(0.45),
        _ => 0.48 * (PI * y).sin().powf(0.6),
    }
}

/// A crown of leaf clusters of crossed cards, round limbs rising from its
/// foot, standing on the origin in a unit box. Normals point out from the
/// crown's middle, so it is lit as one mass, and leaves deep inside are
/// darker. With fewer cards each is larger, so the crown stays as full.
fn card_crown(shape: Shape, cards: Cards) -> Mesh {
    let seed = shape as u64 * 977 + 13;
    let r = |k: u64| hash(seed ^ k.wrapping_mul(0x9e37)) as f32;
    let middle = Vec3::new(0.0, 0.55, 0.0);
    let normal = |p: Vec3| {
        let out = (p - middle) * Vec3::new(1.0, 0.8, 1.0);
        out.normalize_or(Vec3::Y) + Vec3::Y * 0.3
    };
    let depth = |p: Vec3| {
        let reach = profile(shape, p.y).max(0.05);
        (p.with_y(0.0).length() / reach).min(1.0)
    };
    let mut b = Build::default();
    let mut clusters = Vec::new();
    let grow = (FULL.outer as f32 / cards.outer as f32).powf(0.3);
    for k in 0..cards.outer {
        let y = 0.18 + 0.72 * r(4 * k);
        let a = (k as f32 * 2.4) + r(4 * k + 1);
        let out = profile(shape, y) * (0.55 + 0.4 * r(4 * k + 2).sqrt());
        clusters.push(Vec3::new(a.cos() * out, y, a.sin() * out));
    }
    // Limbs from the trunk out to the lower clusters, under the leaves.
    for (k, &end) in clusters.iter().take(cards.outer as usize / 5).enumerate() {
        let start = Vec3::new(0.0, 0.08 + 0.05 * k as f32, 0.0);
        let mid = start.lerp(end, 0.55) + Vec3::Y * 0.06;
        b.tube(&[(start, 0.03), (mid, 0.02), (end * 0.9, 0.01)], 5, 0.7);
    }
    let core = (0..cards.core).map(|k| {
        let a = k as f32 * TAU / cards.core as f32;
        Vec3::new(a.cos() * 0.16, 0.42 + 0.25 * r(200 + k), a.sin() * 0.16)
    });
    for (k, c) in clusters.into_iter().chain(core).enumerate() {
        let k = k as u64;
        let inner = depth(c) < 0.5;
        let size = grow * if inner { 0.3 } else { 0.2 + 0.07 * r(100 + k) };
        let out = normal(c).normalize();
        for j in 0..cards.crossed {
            let wild = Vec3::new(
                r(300 + 7 * k + j) - 0.5,
                r(400 + 7 * k + j) - 0.5,
                r(500 + 7 * k + j) - 0.5,
            );
            let facing = (out * 0.5 + wild * 1.2).normalize_or(out);
            let u = facing.any_orthonormal_vector();
            let turn = Quat::from_axis_angle(facing, j as f32 * PI / 3.0 + r(600 + k) * TAU);
            let (u, v) = (turn * u * size, turn * facing.cross(u) * size);
            let corners = [c - u - v, c + u - v, c + u + v, c - u + v];
            let region = CLUSTERS[((k + j) % 2) as usize];
            b.quad(corners, region, normal, |p| {
                0.45 + 0.55 * depth(p) * (0.75 + 0.25 * p.y)
            });
        }
    }
    b.mesh()
}

/// What a broadleaf crown is from further than its clusters can be told
/// apart: three upright cards crossing at its middle and one across it,
/// lit as one mass like the near crown.
fn far_crown() -> Mesh {
    let middle = Vec3::new(0.0, 0.55, 0.0);
    let normal = |p: Vec3| (p - middle).normalize_or(Vec3::Y) + Vec3::Y * 0.3;
    let shade = |p: Vec3| 0.6 + 0.35 * p.y;
    let mut b = Build::default();
    for k in 0..3 {
        let a = k as f32 * PI / 3.0;
        let side = Vec3::new(a.cos(), 0.0, a.sin()) * 0.52;
        let (lo, hi) = (Vec3::Y * 0.02, Vec3::Y * 1.02);
        b.quad(
            [lo - side, lo + side, hi + side, hi - side],
            CLUSTERS[1],
            normal,
            shade,
        );
    }
    let (x, z) = (Vec3::X * 0.45, Vec3::Z * 0.45);
    let y = Vec3::Y * 0.62;
    b.quad(
        [y - x - z, y + x - z, y + x + z, y - x + z],
        CLUSTERS[0],
        normal,
        shade,
    );
    b.mesh()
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

/// Sets each vertex's color from its position.
pub fn paint_mesh(mut mesh: Mesh, color: impl Fn(Vec3) -> Color) -> Mesh {
    let colors: Vec<[f32; 4]> = match mesh.attribute(Mesh::ATTRIBUTE_POSITION) {
        Some(bevy::mesh::VertexAttributeValues::Float32x3(p)) => p
            .iter()
            .map(|&p| color(Vec3::from(p)).to_linear().to_f32_array())
            .collect(),
        _ => return mesh,
    };
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh
}

/// A fan palm's head, about 4 m across, from the top of its trunk: a boot
/// of old leaf bases, fans on long stalks, young ones upright and old ones
/// hanging, and, unless trimmed, a skirt of dead fronds.
fn fan_palm(skirt: bool) -> Mesh {
    let mut b = Build::default();
    let middle = Vec3::Y * 0.2;
    let normal = |p: Vec3| (p - middle).normalize_or(Vec3::Y) + Vec3::Y * 0.4;
    b.tube(
        &[
            (Vec3::Y * -1.1, 0.13),
            (Vec3::Y * -0.3, 0.2),
            (Vec3::Y * 0.25, 0.17),
        ],
        7,
        0.75,
    );
    if skirt {
        for k in 0..14 {
            let a = k as f32 / 14.0 * TAU;
            let out = Vec3::new(a.cos(), 0.0, a.sin());
            let side = Vec3::new(-out.z, 0.0, out.x) * 0.4;
            let (top, bottom) = (out * 0.18 + Vec3::Y * -0.2, out * 0.32 + Vec3::Y * -1.9);
            b.quad(
                [bottom - side, bottom + side, top + side, top - side],
                DEAD,
                |_| out + Vec3::Y * 0.2,
                |p| 0.6 + 0.25 * (p.y + 2.0) / 2.0,
            );
        }
    }
    let n = 22;
    for k in 0..n {
        let t = k as f32 / (n - 1) as f32;
        let a = k as f32 * 2.4;
        let rise = (70.0 - 105.0 * t).to_radians();
        let dir = Vec3::new(a.cos() * rise.cos(), rise.sin(), a.sin() * rise.cos());
        let start = Vec3::Y * 0.15 + dir * 0.1;
        let tip = start + dir * 1.0;
        b.tube(&[(start, 0.03), (tip, 0.018)], 3, 0.8);
        // The blade carries on from the stalk, tipping down, cupped.
        let ahead = (dir - Vec3::Y * 0.35).normalize();
        let side = ahead.cross(Vec3::Y).normalize_or(Vec3::X) * 0.85;
        let up = side.cross(ahead).normalize() * 0.22;
        let far = tip + ahead * 1.7;
        let shade = |p: Vec3| 0.7 + 0.3 * ((p.y + 1.5) / 3.0).clamp(0.0, 1.0);
        let half = |u0: f32, u1: f32, a: Vec3, b2: Vec3, c: Vec3, d: Vec3, b: &mut Build| {
            let region = Region::sub(FAN, u0, u1);
            b.quad([a, b2, c, d], region, normal, shade);
        };
        half(0.0, 0.5, tip - side - up, tip, far, far - side - up, &mut b);
        half(0.5, 1.0, tip, tip + side - up, far + side - up, far, &mut b);
    }
    b.mesh()
}

/// A feather palm's head, about 9 m across: a knob of cut leaf bases and
/// three tiers of long fronds arching out and down, each folded along its
/// stalk.
fn feather_palm() -> Mesh {
    let mut b = Build::default();
    let middle = Vec3::Y * 0.8;
    let normal = |p: Vec3| (p - middle).normalize_or(Vec3::Y) + Vec3::Y * 0.5;
    b.tube(
        &[
            (Vec3::Y * -1.3, 0.48),
            (Vec3::Y * -0.7, 0.62),
            (Vec3::Y * 0.0, 0.62),
            (Vec3::Y * 0.5, 0.4),
            (Vec3::Y * 0.7, 0.15),
        ],
        9,
        0.85,
    );
    for (tier, (count, rise, length, droop)) in [
        (12, 62.0f32, 4.0, 0.22),
        (14, 35.0, 4.8, 0.42),
        (12, 8.0, 4.4, 0.6),
    ]
    .into_iter()
    .enumerate()
    {
        for k in 0..count {
            let a = (k as f32 + 0.5 * tier as f32) / count as f32 * TAU
                + 0.3 * hash(k as u64 * 31 + tier as u64) as f32;
            let flat = Vec3::new(a.cos(), 0.0, a.sin());
            let rise = rise.to_radians();
            let start = Vec3::Y * 0.55 + flat * 0.3;
            let at = |t: f32| {
                start
                    + flat * (length * t * rise.cos())
                    + Vec3::Y * (length * t * rise.sin() - droop * length * t * t)
            };
            const STEPS: usize = 6;
            let shade = |p: Vec3| 0.65 + 0.35 * ((p.y + 2.0) / 4.0).clamp(0.0, 1.0);
            for s in 0..STEPS {
                let (t0, t1) = (s as f32 / STEPS as f32, (s + 1) as f32 / STEPS as f32);
                let (p0, p1) = (at(t0), at(t1));
                let side = flat.cross(Vec3::Y) * -0.48;
                // Leaflets droop from the stalk, so the frond is a ridge.
                let down = Vec3::Y * -0.15;
                for (u0, u1, dir) in [(0.0, 0.5, -1.0), (0.5, 1.0, 1.0)] {
                    let w0 = 0.4 + 0.6 * (PI * t0.max(0.05)).sin();
                    let w1 = 0.4 + 0.6 * (PI * t1).sin();
                    let e0 = p0 + (side * dir + down) * w0;
                    let e1 = p1 + (side * dir + down) * w1;
                    let region = Region::sub(FROND, u0, u1).band(1.0 - t1, 1.0 - t0);
                    let corners = if dir < 0.0 {
                        [e0, p0, p1, e1]
                    } else {
                        [p0, e0, e1, p1]
                    };
                    b.quad(corners, region, normal, shade);
                }
            }
        }
    }
    b.mesh()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree(height: f32, crown: f32, kind: TreeKind) -> Tree {
        Tree {
            pos: DVec3::new(10.0, 20.0, 30.0),
            height,
            crown,
            kind,
        }
    }

    #[test]
    fn implausible_trees_are_drawn_at_street_tree_size() {
        let tall = Plant::new(&tree(585.2, 351.1, TreeKind::Broadleaf), DVec3::ZERO);
        assert!(tall.height <= TALLEST_TREE * 1.1 && tall.crown <= WIDEST_CROWN * 1.1);
        let small = Plant::new(&tree(8.0, 4.8, TreeKind::Broadleaf), DVec3::ZERO);
        assert!((small.height - 8.0).abs() <= 0.8 && (small.crown - 4.8).abs() <= 0.5);
        // A crown wider than its tree is tall, as many measured ones are,
        // keeps its width; one far wider is cut to 1.2 times the height.
        let wide = Plant::new(&tree(10.0, 11.0, TreeKind::Broadleaf), DVec3::ZERO);
        assert!((wide.crown / wide.height - 1.1).abs() < 0.15, "{wide:?}");
        let flat = Plant::new(&tree(6.0, 18.0, TreeKind::Broadleaf), DVec3::ZERO);
        assert!(
            flat.crown <= flat.height * CROWN_PER_HEIGHT * 1.15,
            "{flat:?}"
        );
    }

    #[test]
    fn trees_inside_or_against_a_building_are_left_out() {
        let at = |x: f64, z: f64| Tree {
            pos: DVec3::new(x, 0.0, z),
            ..tree(8.0, 4.0, TreeKind::Broadleaf)
        };
        let tile = Tile {
            tx: 0,
            tz: 0,
            terrain: pitstop_map::tile::HeightGrid {
                n: 2,
                cell: 512.0,
                heights: vec![0.0; 4],
            },
            buildings: vec![pitstop_map::tile::Building {
                footprint: [(10.0, 10.0), (30.0, 10.0), (30.0, 30.0), (10.0, 30.0)]
                    .map(|(x, z)| DVec2::new(x, z))
                    .to_vec(),
                base_y: 0.0,
                height: 12.0,
                kind: Default::default(),
                name: None,
            }],
            trees: vec![at(20.0, 20.0), at(30.2, 20.0), at(31.0, 20.0), at(5.0, 5.0)],
            lights: Vec::new(),
            areas: Vec::new(),
            rails: Vec::new(),
        };
        let kept: Vec<f64> = standing(&tile).map(|t| t.pos.x).collect();
        assert_eq!(kept, [31.0, 5.0]);
    }

    #[test]
    fn palms_take_the_shape_their_size_suggests() {
        let fan = Plant::new(&tree(20.0, 3.5, TreeKind::Palm), DVec3::ZERO);
        let date = Plant::new(&tree(12.0, 9.0, TreeKind::Palm), DVec3::ZERO);
        assert_eq!(
            (fan.shape, date.shape),
            (Shape::FanPalm, Shape::FeatherPalm)
        );
        assert!(date.trunk() > 2.0 * fan.trunk());
    }

    #[test]
    fn models_are_upright_and_sized() {
        let span = |mesh: &Mesh| {
            let Some(bevy::mesh::VertexAttributeValues::Float32x3(p)) =
                mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            else {
                panic!("a model has positions");
            };
            p.iter().fold((Vec3::MAX, Vec3::MIN), |(lo, hi), &q| {
                (lo.min(Vec3::from(q)), hi.max(Vec3::from(q)))
            })
        };
        // The outer cards reach a little past the crown's box, as twigs do.
        for (shape, cards) in [Shape::Round, Shape::Upright, Shape::Spreading]
            .into_iter()
            .flat_map(|s| [(s, FULL), (s, LIGHT)])
        {
            let (lo, hi) = span(&card_crown(shape, cards));
            assert!(lo.y > -0.2 && hi.y < 1.3, "{shape:?} spans {lo} to {hi}");
            assert!(
                hi.x - lo.x > 0.9 && hi.x - lo.x < 1.6,
                "{shape:?} is {} wide",
                hi.x - lo.x
            );
        }
        // A fan palm's head is a few meters across, a feather palm's about nine.
        let (lo, hi) = span(&fan_palm(true));
        assert!(
            (3.0..6.0).contains(&(hi.x - lo.x)) && lo.y < -1.5,
            "{lo} {hi}"
        );
        let (lo, hi) = span(&feather_palm());
        assert!((7.0..11.0).contains(&(hi.x - lo.x)), "{lo} {hi}");
    }
}
