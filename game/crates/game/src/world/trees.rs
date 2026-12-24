//! Street trees as a driver sees them. A broadleaf crown is clusters of
//! leaf cards round limbs from the trunk, lit as one rounded mass and
//! letting light through; its leaf texture keeps its coverage with
//! distance (see `foliage`). At Low the crown has fewer, larger cards.
//! Trunks flare at the ground and carry bark. Palms come in the two shapes
//! the city's streets are known for: tall thin fan palms with a small head
//! of fans, trimmed or over a skirt of dead fronds, and stout feather palms
//! with a full head of arching fronds.
//!
//! Trees are drawn by the square of ground they stand on (see [`Grove`]):
//! each square's trees are one mesh of a few cards a tree, until the camera
//! comes near and they are drawn one by one in full from shared meshes. So
//! a tile of hundreds of trees costs a few dozen entities, and only the
//! trees near the car cost two each.

use super::foliage::{self, Region, CLUSTERS, DEAD, FAN, FROND, LIMB};
use super::lamps::LampMap;
use super::roads::hash;
use super::sky::Graphics;
use crate::camera::CHASE_NEAR;
use crate::origin::OriginFocus;
use bevy::{
    asset::embedded_asset,
    camera::visibility::VisibilityRange,
    math::{DVec2, DVec3},
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};
use pitstop_core::ipc::Quality;
use pitstop_map::tile::{inside, Tile, Tree, TreeKind};
use std::collections::BTreeMap;
use std::f32::consts::{PI, TAU};
use std::sync::OnceLock;

/// The city's records list a few trees far taller than any street tree,
/// up to 585 m; they are drawn at this height, with crowns in proportion.
pub const TALLEST_TREE: f32 = 30.0;
/// Measured crowns run to about 1.2 times their tree's height and 20 m
/// across; records past either are the inventory's mistakes.
pub const CROWN_PER_HEIGHT: f32 = 1.2;
pub const WIDEST_CROWN: f32 = 20.0;

/// What trees are drawn with: see `foliage.wesl`.
pub type TreeMaterial = ExtendedMaterial<StandardMaterial, Thin>;

/// How a tree thins out before the camera behind the car.
#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct Thin {
    /// The near plane that view is known by, how near a tree is gone, from
    /// where on it is whole, and how far off the way to the car is kept
    /// clear, m.
    #[uniform(100)]
    pub off: Vec4,
    /// Where the car is in that view and how far round it is kept clear, as
    /// slopes from straight ahead; and 1 on what is no plant.
    #[uniform(100)]
    pub car: Vec4,
    /// The streetlights' light (see `lamps`).
    #[texture(101)]
    #[sampler(102)]
    pub lamps: Option<Handle<Image>>,
}

pub const THIN: Thin = Thin {
    off: Vec4::new(CHASE_NEAR, 2.0, 5.0, 7.0),
    car: Vec4::new(0.0, -0.2, 0.36, 0.0),
    lamps: None,
};

impl MaterialExtension for Thin {
    fn fragment_shader() -> ShaderRef {
        "embedded://pitstop_game/world/foliage.wesl".into()
    }

    fn prepass_fragment_shader() -> ShaderRef {
        Self::fragment_shader()
    }
}

pub struct TreePlugin;

impl Plugin for TreePlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "foliage.wesl");
        app.add_plugins(MaterialPlugin::<TreeMaterial>::default());
    }
}

/// Crown shapes. Broadleaf crowns are one meter wide and tall.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Shape {
    Round,
    Upright,
    Spreading,
    /// A broad crown whose outer twigs hang in curtains, such as a
    /// California pepper's.
    Weeping,
    /// A cone of needles widest near its foot.
    Conifer,
    /// An Italian cypress: a narrow column of foliage to the ground.
    Column,
    /// A shrub: a mound of leaf clusters to the ground, with no trunk.
    Shrub,
    /// A shrub dotted with pale flowers, such as a rose.
    Blooming,
    /// A length of clipped hedge: straight sides and a flat top.
    Hedge,
    FanPalm,
    FeatherPalm,
    /// Several short fan palms from one root.
    Clump,
}

/// The shapes whose crowns are leaf cards in a unit box, in the order of
/// [`Shape`].
const CARD_SHAPES: [Shape; 9] = [
    Shape::Round,
    Shape::Upright,
    Shape::Spreading,
    Shape::Weeping,
    Shape::Conifer,
    Shape::Column,
    Shape::Shrub,
    Shape::Blooming,
    Shape::Hedge,
];

impl Shape {
    /// Crown height for each meter of crown width.
    fn depth(self) -> f32 {
        match self {
            Shape::Round => 0.85,
            Shape::Upright => 1.35,
            Shape::Spreading => 0.6,
            Shape::Weeping => 0.75,
            Shape::Conifer => 4.0,
            Shape::Column => 5.0,
            Shape::Shrub | Shape::Blooming => 0.8,
            Shape::Hedge => 1.1,
            Shape::FanPalm | Shape::FeatherPalm | Shape::Clump => 1.0,
        }
    }

    fn is_palm(self) -> bool {
        matches!(self, Shape::FanPalm | Shape::FeatherPalm | Shape::Clump)
    }

    fn is_shrub(self) -> bool {
        matches!(self, Shape::Shrub | Shape::Blooming | Shape::Hedge)
    }
}

/// The shape of a tree: conifers, cypresses, weeping trees and clumping
/// palms as the records name them; palms with a crown wide for their height
/// (date and queen palms) as feather palms and the rest as fan palms;
/// broadleaf trees one of three crowns by a hash of where they stand.
fn shape(tree: &Tree, seed: u64) -> Shape {
    match tree.kind {
        TreeKind::Conifer => Shape::Conifer,
        TreeKind::Cypress => Shape::Column,
        TreeKind::Weeping => Shape::Weeping,
        TreeKind::ClumpPalm => Shape::Clump,
        TreeKind::Shrub => Shape::Shrub,
        TreeKind::FloweringShrub => Shape::Blooming,
        TreeKind::Hedge => Shape::Hedge,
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

/// Whether a record is a shrub's, low, with no trunk, and planted against
/// walls.
fn shrub(kind: TreeKind) -> bool {
    matches!(
        kind,
        TreeKind::Shrub | TreeKind::FloweringShrub | TreeKind::Hedge
    )
}

/// The tile's trees as drawn, relative to `corner`. The records put a few
/// inside a building or against its wall, where only a crown would show,
/// sticking out of the wall: those are left out. A building is what is
/// drawn there: a landmark's own walls where it stands in for a map
/// building, so a tree in its courtyard stands (see
/// [`super::landmarks::solids`]). Others stand
/// close to a wall with a crown wider than the room they have, which would
/// show through the wall with no trunk below it: those crowns grow away
/// from the wall, as trees by walls do, by up to a third of their width,
/// and are cut back to it beyond that, as pruning does. Shrubs are planted against walls, which
/// hide what of them reaches in, so all of them stand as recorded.
pub fn plants(tile: &Tile, corner: DVec3) -> Vec<Plant> {
    const WALL: f64 = 0.5;
    // How far a crown's leaves reach from its trunk, per meter across.
    const REACH: f32 = 0.6;
    let near = f64::from(WIDEST_CROWN * REACH);
    let (walls, _) = super::landmarks::solids(tile);
    let boxes: Vec<(DVec2, DVec2)> = walls
        .iter()
        .map(|f| {
            f.iter()
                .fold((DVec2::INFINITY, DVec2::NEG_INFINITY), |(lo, hi), p| {
                    (lo.min(*p), hi.max(*p))
                })
        })
        .collect();
    let mut plants = Vec::new();
    'trees: for tree in &tile.trees {
        if shrub(tree.kind) {
            plants.push(Plant::new(tree, corner));
            continue;
        }
        let p = DVec2::new(tree.pos.x, tree.pos.z);
        let (mut room, mut away) = (f64::INFINITY, DVec2::ZERO);
        for (f, &(lo, hi)) in walls.iter().zip(&boxes) {
            if !(p.cmpge(lo - near).all() && p.cmple(hi + near).all()) {
                continue;
            }
            if inside(std::slice::from_ref(f), p) {
                continue 'trees;
            }
            for k in 0..f.len() {
                let (a, b) = (f[k], f[(k + 1) % f.len()]);
                let t = ((p - a).dot(b - a) / (b - a).length_squared().max(1e-9)).clamp(0.0, 1.0);
                let on = a + (b - a) * t;
                if p.distance(on) < room {
                    (room, away) = (p.distance(on), (p - on).normalize_or_zero());
                }
            }
        }
        if room < WALL {
            continue;
        }
        let mut plant = Plant::new(tree, corner);
        // shortcut: it grows away from the nearest wall only, so a crown in
        // a narrow gap may still reach the wall behind; fine on the campus.
        let shift = (plant.crown * REACH - room as f32).clamp(0.0, plant.crown / 3.0);
        if matches!(plant.shape, Shape::Conifer | Shape::Column) {
            // A conifer's boughs come off its leader all the way up: those
            // on the wall's side are shortened to clear it instead.
            if room < f64::from(plant.crown * REACH) {
                let fits = room as f32 / plant.crown;
                let k = CLIPS.iter().rposition(|&c| c <= fits).unwrap_or(0);
                plant.clip = Some((k, -away.as_vec2()));
                plant.crown = plant.crown.min(room as f32 / CLIPS[k]).max(1.5);
            }
        } else if !plant.shape.is_palm() {
            plant.shift = away.as_vec2() * shift;
            plant.crown = plant.crown.min((room as f32 + shift) / REACH).max(1.5);
        } else {
            plant.crown = plant.crown.min(room as f32 / REACH).max(1.5);
        }
        plants.push(plant);
    }
    plants
}

/// One tree as drawn, relative to the tile corner.
#[derive(Clone, Debug)]
pub struct Plant {
    pub base: Vec3,
    pub height: f32,
    pub crown: f32,
    pub shape: Shape,
    pub seed: u64,
    /// The tallest its crown may be, m: over a lane it is cut (see `prune`).
    pub tallest: f32,
    /// How far its crown stands off its trunk, away from a wall, `[x, z]`.
    pub shift: Vec2,
    /// For a conifer by a wall: which of [`CLIPS`] its crown is cut to on
    /// the wall's side, and the way to the wall, `[x, z]`.
    pub clip: Option<(usize, Vec2)>,
}

impl Plant {
    pub fn new(tree: &Tree, corner: DVec3) -> Self {
        let seed = (tree.pos.x * 10.0) as i64 as u64 ^ ((tree.pos.z * 10.0) as i64 as u64) << 20;
        // A tenth either way, so rows of one size do not look stamped.
        let scale = 0.9 + 0.2 * hash(seed ^ 0x51e) as f32;
        let shrub = shrub(tree.kind);
        // A shrub may be low and much wider than it is tall.
        let (lowest, narrowest, per_height) = if shrub {
            (0.3, 0.5, 3.0)
        } else {
            (3.0, 1.5, CROWN_PER_HEIGHT)
        };
        let height = tree.height.min(TALLEST_TREE).max(lowest) * scale;
        let crown = tree
            .crown
            .min(height * per_height)
            .min(WIDEST_CROWN)
            .max(narrowest)
            * scale;
        // The lidar misses a conifer's bough tips: none is narrower than a
        // fifth of its height, as the campus's redwoods are in photographs.
        let crown = if tree.kind == TreeKind::Conifer {
            crown.max(0.2 * height)
        } else {
            crown
        };
        Self {
            base: (tree.pos - corner).as_vec3(),
            height,
            crown,
            shape: shape(tree, seed),
            seed,
            tallest: f32::INFINITY,
            shift: Vec2::ZERO,
            clip: None,
        }
    }

    /// The trunk's radius at the ground, above its flare.
    pub fn trunk(&self) -> f32 {
        match self.shape {
            Shape::FanPalm => 0.22,
            Shape::FeatherPalm if self.crown >= 7.0 => 0.45,
            Shape::FeatherPalm => 0.26,
            // Its trunks stand round a root about a meter across.
            Shape::Clump => 0.5,
            // Nothing that would stop a car.
            shape if shape.is_shrub() => 0.0,
            // A conifer's trunk is stouter for its crown than a broadleaf's:
            // a 27 m redwood with an 8 m crown stands on one 70 cm across.
            Shape::Conifer => (0.012 * self.height + 0.004 * self.crown).max(0.08),
            // The records give no trunk's diameter. A broadleaf trunk grows
            // with its height and its crown: a 15 m plane with a 10 m crown
            // stands on one 40 cm across.
            _ => (0.006 * self.height + 0.01 * self.crown).max(0.06),
        }
    }

    /// Where the tree's trunk and crown or head stand, and its shade.
    fn pose(&self) -> Pose {
        let h = |salt: u64| hash(self.seed ^ salt) as f32;
        // Palms are planted and kept straight; other trees lean a little.
        let lean = Quat::from_axis_angle(
            Vec3::new((h(1) * TAU).cos(), 0.0, (h(1) * TAU).sin()),
            h(2) * if self.shape.is_palm() { 0.0 } else { 0.05 },
        );
        let spin = match self.clip {
            // A clipped crown is cut on its +x side.
            Some((_, to)) => Quat::from_rotation_y(f32::atan2(-to.y, to.x)),
            None => Quat::from_rotation_y(h(3) * TAU),
        };
        // Street trees are pruned clear of the walk and the road, and grow
        // their crowns down to there: a tall tree recorded with a narrow
        // crown is a tall crown, not a crown on a long pole. A cypress keeps
        // its foliage to the ground.
        let clear = 2.8 + 2.0 * h(6);
        let crown_h = match self.shape {
            Shape::Column => self.height * 0.95,
            // A conifer in the open keeps its boughs from a fifth of the
            // way up.
            Shape::Conifer => self.height * 0.8,
            _ => (self.crown * self.shape.depth())
                .max((self.height - clear) * 0.8)
                .min(self.height * 0.8)
                .min(self.tallest),
        };
        let trunk_h = match self.shape {
            Shape::FanPalm | Shape::FeatherPalm => self.height,
            // Its leader runs up through its tiers nearly to its tip.
            Shape::Conifer => self.height * 0.95,
            // The middle trunk of a clump, under its heads.
            Shape::Clump => self.height * 0.4,
            _ => self.height - crown_h * 0.5,
        };
        let r = match self.shape {
            Shape::Clump => 0.12,
            _ => self.trunk(),
        };
        let turn = lean * spin;
        let crown = self.base
            + lean * Vec3::Y * (self.height - crown_h)
            + Vec3::new(self.shift.x, 0.0, self.shift.y);
        // A crown grown away from a wall is carried there: the trunk leans out
        // from the ground in a curve, upright again where the lowest limbs
        // leave the crown's middle, and goes on up into it.
        let mut trunk = Transform::from_translation(self.base)
            .with_rotation(turn)
            .with_scale(Vec3::new(2.0 * r, trunk_h, 2.0 * r));
        let mut boughs = Vec::new();
        if self.shift != Vec2::ZERO {
            let limbs = crown + turn * Vec3::Y * (LIMBS - 0.02) * crown_h;
            let bend = |t: f32| {
                let out = t * t * (3.0 - 2.0 * t);
                self.base + (limbs - self.base) * Vec3::new(out, t, out)
            };
            let mut stems: Vec<Transform> = (BENDS.windows(2).map(|t| (bend(t[0]), bend(t[1]))))
                .chain([(limbs, crown + turn * Vec3::Y * 0.5 * crown_h)])
                .enumerate()
                .map(|(k, (from, to))| {
                    let along = (to - from).normalize_or(Vec3::Y);
                    let wide = (2.0 - 0.13 * k as f32) * r;
                    // Each reaches into the next, so no gap opens at a bend.
                    let long = from.distance(to) + 0.3 * wide;
                    Transform::from_translation(from)
                        .with_rotation(Quat::from_rotation_arc(Vec3::Y, along))
                        .with_scale(Vec3::new(wide, long, wide))
                })
                .collect();
            trunk = stems.remove(0);
            boughs = stems;
        }
        let head = |scale: f32| {
            Transform::from_translation(self.base + lean * Vec3::Y * self.height)
                .with_rotation(turn)
                .with_scale(Vec3::splat(scale))
        };
        Pose {
            trunk,
            boughs,
            top: match self.shape {
                Shape::FanPalm => head((self.crown / 4.0).clamp(0.75, 1.35)),
                Shape::FeatherPalm => head((self.crown / 9.0).clamp(0.6, 1.3)),
                // Its trunks and heads fill a box from the ground.
                // About as wide as it is tall, as such clumps grow.
                Shape::Clump => {
                    let wide = self.crown.max(0.8 * self.height);
                    Transform::from_translation(self.base)
                        .with_rotation(spin)
                        .with_scale(Vec3::new(wide, self.height, wide))
                }
                // A shrub's leaves fill its box from the ground.
                shape if shape.is_shrub() => Transform::from_translation(self.base)
                    .with_rotation(spin)
                    .with_scale(Vec3::new(self.crown, self.height, self.crown)),
                _ => Transform::from_translation(crown)
                    .with_rotation(turn)
                    .with_scale(Vec3::new(self.crown, crown_h, self.crown)),
            },
            // A weeping pepper's fine leaves are a light yellow green.
            tint: match self.shape {
                Shape::Weeping => 2,
                _ => (h(4) * TINTS.len() as f32) as usize % TINTS.len(),
            },
            skirt: h(5) < 0.35,
        }
    }

    /// The tree in full at quality `q`: its trunk, but for a shrub, and its
    /// crown or head.
    pub fn near(
        &self,
        kit: &TreeKit,
        q: Quality,
    ) -> Vec<(Handle<Mesh>, Handle<TreeMaterial>, Transform)> {
        let pose = self.pose();
        let (trunk, bark) = match self.shape {
            Shape::FanPalm | Shape::Clump => (&kit.fan_trunk, &kit.palm_bark),
            Shape::FeatherPalm => (&kit.feather_trunk, &kit.palm_bark),
            Shape::Conifer => (&kit.spire, &kit.bark),
            // The trunk made for the nearest height.
            _ => {
                let tall = pose.trunk.scale.y;
                let k = TRUNK_HEIGHTS.iter().filter(|&&t| t * 1.4 < tall).count();
                (&kit.trunks[k.min(TRUNK_HEIGHTS.len() - 1)], &kit.bark)
            }
        };
        let palm = &kit.palm_leaves[pose.tint % PALM_TINTS.len()];
        let (top, leaves) = match self.shape {
            Shape::FanPalm => (kit.fan[usize::from(pose.skirt)].clone(), palm),
            Shape::FeatherPalm => (kit.feather.clone(), palm),
            Shape::Clump => (kit.clump.clone(), palm),
            Shape::Conifer | Shape::Column => {
                let crown = match self.clip {
                    Some((k, _)) => {
                        let light = usize::from(q == Quality::Low);
                        kit.clipped[usize::from(self.shape == Shape::Column)][light][k].clone()
                    }
                    None => kit.crown(self.shape, q),
                };
                (crown, &kit.needles)
            }
            shape => (kit.crown(shape, q), &kit.leaves[pose.tint]),
        };
        let crown = (top, leaves.clone(), pose.top);
        match self.shape {
            Shape::Blooming => vec![crown, (kit.blooms.clone(), kit.petals.clone(), pose.top)],
            shape if shape.is_shrub() => vec![crown],
            _ => {
                let boughs = pose.boughs.iter();
                let boughs = boughs.map(|&b| (kit.bough.clone(), bark.clone(), b));
                let mut parts = vec![(trunk.clone(), bark.clone(), pose.trunk), crown];
                parts.extend(boughs);
                parts
            }
        }
    }

    /// The tree as a few cards, as it is seen from further than its leaves
    /// can be told apart, added to `b`.
    fn far(&self, b: &mut Build) {
        let forms = forms();
        let pose = self.pose();
        let palm = linear(PALM_TINTS[pose.tint % PALM_TINTS.len()]);
        let (stem, top, tint) = match self.shape {
            Shape::FanPalm => (PALM_STEM, &forms.fan[usize::from(pose.skirt)], palm),
            Shape::FeatherPalm => (PALM_STEM, &forms.feather, palm),
            Shape::Clump => (PALM_STEM, &forms.crown, palm),
            Shape::Conifer | Shape::Column => ((1.0, 1.0, 1.0), &forms.cone, linear(CONIFER)),
            _ => ((1.0, 1.0, 1.0), &forms.crown, linear(TINTS[pose.tint])),
        };
        if !self.shape.is_shrub() {
            for &part in [pose.trunk].iter().chain(&pose.boughs) {
                b.add(&forms.stem, part, linear(stem));
            }
        }
        b.add(top, pose.top, tint);
    }
}

/// Where a tree's parts stand, the same near and far.
struct Pose {
    /// Scales a trunk one meter wide and tall.
    trunk: Transform,
    /// The same for what carries a crown that stands off its trunk.
    boughs: Vec<Transform>,
    /// Scales a crown's unit box, or places a palm's head.
    top: Transform,
    /// Which of the greens its leaves are.
    tint: usize,
    /// Whether a fan palm keeps its skirt of dead fronds.
    skirt: bool,
}

/// Trees are drawn by the square of ground they stand on, this wide, m.
const CELL: f32 = 64.0;

/// How near the camera the edge of a square comes before its trees are
/// drawn in full, by quality, and how much further it must go again before
/// they are drawn as cards.
fn near(q: Quality) -> f32 {
    match q {
        Quality::Low => 50.0,
        Quality::Medium => 120.0,
        Quality::High => 400.0,
    }
}
const LEAVE: f32 = 15.0;

/// How far a square's cards are drawn, to its middle, fading out over the
/// last stretch.
fn far_range(q: Quality) -> VisibilityRange {
    let (end, fade) = match q {
        Quality::Low => (300.0, 50.0),
        Quality::Medium => (450.0, 60.0),
        Quality::High => (600.0, 60.0),
    };
    VisibilityRange {
        start_margin: 0.0..0.0,
        end_margin: end - fade..end,
        use_aabb: true,
    }
}

/// The trees standing on one square of ground, drawn as one mesh of cards
/// (on the same entity) until the camera comes near; then each in full,
/// as the parts in `near`.
#[derive(Component)]
pub struct Grove {
    pub plants: Vec<Plant>,
    /// The square's middle, in the frame the plants stand in.
    middle: Vec3,
    near: Vec<Entity>,
}

/// Sorts `plants` by the square they stand on, each square with its mesh
/// of cards. Meant for a tile's worker thread.
pub fn groves(plants: impl IntoIterator<Item = Plant>) -> Vec<(Grove, Mesh)> {
    let mut squares: BTreeMap<(i32, i32), Vec<Plant>> = BTreeMap::new();
    for plant in plants {
        let at = (plant.base / CELL).floor();
        squares
            .entry((at.x as i32, at.z as i32))
            .or_default()
            .push(plant);
    }
    squares
        .into_iter()
        .map(|((x, z), plants)| {
            let mut cards = Build::default();
            for plant in &plants {
                plant.far(&mut cards);
            }
            let middle = Vec3::new(x as f32 + 0.5, 0.0, z as f32 + 0.5) * CELL;
            let grove = Grove {
                plants,
                middle,
                near: Vec::new(),
            };
            (grove, cards.mesh())
        })
        .collect()
}

/// For `firsts`: on each stand, a part of each kind a tree near the camera
/// is drawn with, as [`Plant::near`] pairs them: each family of meshes is
/// made alike, and each family of materials differs only in its color.
pub fn sample(world: &mut World, stands: [Entity; 2]) -> bool {
    let kit = TreeKit::get(world);
    let q = world.resource::<Graphics>().0;
    let light = usize::from(q == Quality::Low);
    let parts = [
        (&kit.trunks[0], &kit.bark),
        (&kit.spire, &kit.bark),
        (&kit.fan_trunk, &kit.palm_bark),
        (&kit.feather_trunk, &kit.palm_bark),
        (&kit.fan[0], &kit.palm_leaves[0]),
        (&kit.feather, &kit.palm_leaves[0]),
        (&kit.clump, &kit.palm_leaves[0]),
        (&kit.clipped[0][light][0], &kit.needles),
        (&kit.cards[light][Shape::Conifer as usize], &kit.needles),
        (&kit.cards[light][0], &kit.leaves[0]),
        (&kit.blooms, &kit.petals),
    ];
    for stand in stands {
        for (mesh, material) in parts {
            let part = (Mesh3d(mesh.clone()), MeshMaterial3d(material.clone()));
            world.spawn((part, ChildOf(stand)));
        }
        // And a square's cards, which fade out far off.
        let cards = (
            Mesh3d(kit.cards[light][0].clone()),
            MeshMaterial3d(kit.leaves[0].clone()),
        );
        world.spawn((cards, far_range(q), ChildOf(stand)));
    }
    true
}

/// Places `groves` under `root`, the frame their plants stand in.
pub fn plant(world: &mut World, root: Entity, groves: Vec<(Grove, Mesh)>) {
    let kit = TreeKit::get(world);
    let range = far_range(world.resource::<Graphics>().0);
    for (grove, cards) in groves {
        let mesh = world.resource_mut::<Assets<Mesh>>().add(cards);
        world.spawn((
            Mesh3d(mesh),
            // White: each tree's green is in its cards' colors.
            MeshMaterial3d(kit.leaves[0].clone()),
            Transform::default(),
            range.clone(),
            grove,
            ChildOf(root),
        ));
    }
}

/// Draws in full the trees of squares the camera has come near, a few
/// squares a frame, and as cards again those it has left; when the
/// quality changes, redraws them all.
pub fn follow_camera(
    mut commands: Commands,
    camera: Option<Single<&GlobalTransform, With<OriginFocus>>>,
    graphics: Res<Graphics>,
    kit: Option<Res<TreeKit>>,
    roots: Query<&GlobalTransform, Without<OriginFocus>>,
    mut groves: Query<(&mut Grove, &ChildOf, &mut Visibility, &mut VisibilityRange)>,
) {
    let (Some(camera), Some(kit)) = (camera, kit) else {
        return;
    };
    let q = graphics.0;
    let eye = camera.translation();
    let mut budget = 16;
    for (mut grove, parent, mut cards, mut range) in &mut groves {
        let drawn = !grove.near.is_empty();
        if graphics.is_changed() {
            *range = far_range(q);
        }
        let Ok(root) = roots.get(parent.parent()) else {
            continue;
        };
        let middle = root.transform_point(grove.middle);
        let off = Vec2::new(middle.x - eye.x, middle.z - eye.z).abs() - CELL / 2.0;
        let gap = off.max(Vec2::ZERO).length();
        let leave = gap > near(q) + LEAVE;
        if drawn && (leave || graphics.is_changed()) {
            for part in grove.near.drain(..) {
                commands.entity(part).despawn();
            }
            *cards = Visibility::Inherited;
        }
        if grove.near.is_empty() && gap < near(q) && budget > 0 {
            budget -= 1;
            let parts: Vec<Entity> = grove
                .plants
                .iter()
                .flat_map(|plant| plant.near(&kit, q))
                .map(|(mesh, material, transform)| {
                    let part = (Mesh3d(mesh), MeshMaterial3d(material), transform);
                    commands.spawn((part, ChildOf(parent.parent()))).id()
                })
                .collect();
            grove.near = parts;
            *cards = Visibility::Hidden;
        }
    }
}

/// The meshes and materials every tree shares, made on first use.
#[derive(Resource, Clone)]
pub struct TreeKit {
    /// Broadleaf trunks, by [`TRUNK_HEIGHTS`].
    trunks: [Handle<Mesh>; 3],
    /// A stretch of a trunk that leans.
    bough: Handle<Mesh>,
    /// A conifer's trunk, tapering to its tip.
    spire: Handle<Mesh>,
    fan_trunk: Handle<Mesh>,
    feather_trunk: Handle<Mesh>,
    /// Leaf-card crowns, full and with fewer cards, by [`CARD_SHAPES`].
    cards: [[Handle<Mesh>; 9]; 2],
    /// Conifers' and cypresses' crowns cut to each of [`CLIPS`] on their
    /// +x side, full and with fewer cards.
    clipped: [[[Handle<Mesh>; 3]; 2]; 2],
    /// A fan palm's head with and without its skirt of dead fronds.
    fan: [Handle<Mesh>; 2],
    feather: Handle<Mesh>,
    clump: Handle<Mesh>,
    bark: Handle<TreeMaterial>,
    palm_bark: Handle<TreeMaterial>,
    /// Leaves in a few greens.
    leaves: [Handle<TreeMaterial>; 4],
    palm_leaves: [Handle<TreeMaterial>; 2],
    /// A conifer's or cypress's darker, bluer needles.
    needles: Handle<TreeMaterial>,
    /// A flowering shrub's flowers, and their color.
    blooms: Handle<Mesh>,
    petals: Handle<TreeMaterial>,
}

/// Greens a crown's leaves are tinted, as sRGB multipliers.
const TINTS: [(f32, f32, f32); 4] = [
    (1.0, 1.0, 1.0),
    (0.9, 0.97, 0.85),
    (1.08, 1.0, 0.78),
    (0.82, 0.9, 0.92),
];
const PALM_TINTS: [(f32, f32, f32); 2] = [(1.0, 1.0, 1.0), (0.92, 0.98, 0.86)];
/// A conifer's darker needles, and a palm trunk's greyer bark, from far
/// off, as multipliers of the leaf and limb pictures.
const CONIFER: (f32, f32, f32) = (0.8, 0.85, 1.3);
const PALM_STEM: (f32, f32, f32) = (0.95, 0.92, 0.88);
/// A conifer's or cypress's needles near, as a tint of the leaf picture.
const NEEDLES: (f32, f32, f32) = (0.55, 0.68, 0.62);
/// A flowering shrub's flowers: the white of the campus's roses.
const PETALS: (f32, f32, f32) = (0.93, 0.92, 0.87);

/// An sRGB multiplier as a vertex color multiplier.
fn linear((r, g, b): (f32, f32, f32)) -> Vec3 {
    let c = Color::srgb(r, g, b).to_linear();
    Vec3::new(c.red, c.green, c.blue)
}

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
        let cards =
            [FULL, LIGHT].map(|cards| CARD_SHAPES.map(|s| meshes.add(card_crown(s, cards, 0.5))));
        let clipped = [Shape::Conifer, Shape::Column].map(|s| {
            [FULL, LIGHT].map(|cards| CLIPS.map(|clip| meshes.add(card_crown(s, cards, clip))))
        });
        let trunks = TRUNK_HEIGHTS.map(|tall| meshes.add(bole(tall)));
        let bough = meshes.add(trunk(&[(0.0, 1.0), (1.0, 0.94)], [3.0, 1.5], 0.0));
        // Made for a leader 15 m tall, flared in its lowest half meter.
        let spire = meshes.add(trunk(
            &[
                (0.0, 1.35),
                (0.01, 1.1),
                (0.033, 1.0),
                (0.4, 0.72),
                (0.8, 0.3),
                (1.0, 0.05),
            ],
            [3.0, 25.0],
            0.033,
        ));
        let fan_trunk = meshes.add(trunk(
            &[
                (0.0, 1.7),
                (0.02, 1.3),
                (0.05, 1.08),
                (0.2, 1.0),
                (1.0, 0.82),
            ],
            [2.0, 14.0],
            0.1,
        ));
        let feather_trunk = meshes.add(trunk(
            &[(0.0, 1.3), (0.04, 1.08), (0.3, 1.0), (1.0, 0.95)],
            [2.0, 5.0],
            0.1,
        ));
        let fan = [false, true].map(|skirt| meshes.add(fan_palm(skirt)));
        let feather = meshes.add(feather_palm());
        let clump = meshes.add(clump_palm());
        let blooms = meshes.add(blooms());
        let lamps = world.resource::<LampMap>().image.clone();
        let mut materials = world.resource_mut::<Assets<TreeMaterial>>();
        let mut add = |base| {
            let lamps = Some(lamps.clone());
            materials.add(TreeMaterial {
                base,
                extension: Thin { lamps, ..THIN },
            })
        };
        let mut leaves = |tint: (f32, f32, f32)| {
            add(StandardMaterial {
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
        let palm_leaves = PALM_TINTS.map(&mut leaves);
        let needles = leaves(NEEDLES);
        let mut matte = |color: Color, texture: Option<Handle<Image>>| {
            add(StandardMaterial {
                base_color: color,
                base_color_texture: texture,
                perceptual_roughness: 0.9,
                reflectance: 0.25,
                ..default()
            })
        };
        let kit = TreeKit {
            trunks,
            bough,
            spire,
            fan_trunk,
            feather_trunk,
            cards,
            clipped,
            fan,
            feather,
            clump,
            bark: matte(Color::WHITE, Some(bark_image)),
            palm_bark: matte(Color::WHITE, Some(palm_image)),
            leaves: greens,
            palm_leaves,
            needles,
            blooms,
            petals: matte(Color::srgb(PETALS.0, PETALS.1, PETALS.2), None),
        };
        world.insert_resource(kit.clone());
        kit
    }

    /// The leaf-card crown of a card `shape` drawn at quality `q`.
    fn crown(&self, shape: Shape, q: Quality) -> Handle<Mesh> {
        let light = usize::from(q == Quality::Low);
        self.cards[light][shape as usize].clone()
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

/// Where in its box a crown's lowest limb leaves the middle.
const LIMBS: f32 = 0.08;
/// Where a trunk that leans is bent, as shares of its height to there.
const BENDS: [f32; 6] = [0.0, 0.3, 0.48, 0.66, 0.84, 1.0];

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

    /// Adds `form` moved by `at`, its colors times `rgb`.
    fn add(&mut self, form: &Build, at: Transform, rgb: Vec3) {
        let first = self.positions.len() as u32;
        let moved = |p: &[f32; 3]| at.transform_point(Vec3::from(*p)).to_array();
        let turned = |n: &[f32; 3]| (at.rotation * Vec3::from(*n)).to_array();
        self.positions.extend(form.positions.iter().map(moved));
        self.normals.extend(form.normals.iter().map(turned));
        self.uvs.extend_from_slice(&form.uvs);
        self.colors.extend(
            form.colors
                .iter()
                .map(|c| [c[0] * rgb.x, c[1] * rgb.y, c[2] * rgb.z, c[3]]),
        );
        self.indices.extend(form.indices.iter().map(|i| i + first));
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
/// The heights broadleaf trunks are made for, m, so that each keeps its
/// flare to its lowest half meter and its bark the size bark is.
const TRUNK_HEIGHTS: [f32; 3] = [3.0, 6.0, 10.0];

/// A broadleaf trunk `tall` meters high in a box one meter tall: flared at
/// its lowest half meter, tapering above, its bark tiled three times round
/// and about every 60 cm up.
fn bole(tall: f32) -> Mesh {
    let f = 0.5 / tall;
    let rings = [
        (0.0, 1.4),
        (0.3 * f, 1.14),
        (0.7 * f, 1.04),
        (f, 1.0),
        (0.5, 0.92),
        (1.0, 0.8),
    ];
    trunk(&rings, [3.0, tall / 0.6], f)
}

/// A trunk through `rings`, (height, width) in a box one meter tall and
/// wide, its picture tiled `repeat` times round and up, with buttresses up
/// to the height `flare`, if to any.
fn trunk(rings: &[(f32, f32)], repeat: [f32; 2], flare: f32) -> Mesh {
    const SIDES: u32 = 10;
    let mut b = Build::default();
    for &(y, w) in rings {
        for k in 0..=SIDES {
            let a = (k % SIDES) as f32 / SIDES as f32 * TAU;
            // Buttresses at the foot: some sides flare further than others.
            let foot = if y < flare { 1.0 - y / flare } else { 0.0 };
            let foot = 1.0 + foot * 0.2 * (3.0 * a).cos();
            let out = Vec3::new(a.cos(), 0.0, a.sin());
            let p = out * 0.5 * w * foot + Vec3::Y * y;
            let shade = 0.8 + 0.2 * y.min(1.0);
            b.vertex(
                p,
                out,
                [repeat[0] * k as f32 / SIDES as f32, -repeat[1] * y],
                shade,
            );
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

/// The widest a crown is, across, at each height of its unit box.
fn profile(shape: Shape, y: f32) -> f32 {
    let y = y.clamp(0.0, 1.0);
    match shape {
        Shape::Upright => 0.47 * (PI * y).sin().powf(0.7) * (0.55 + 0.45 * y),
        Shape::Spreading | Shape::Weeping => 0.5 * (PI * (0.15 + 0.85 * y)).sin().powf(0.45),
        // Widest a fifth of the way up, closing to a point.
        Shape::Conifer => 0.5 * (1.0 - y).powf(0.9) * (y / 0.2).min(1.0).sqrt(),
        // Swelling a little a third of the way up, closing to a blunt tip.
        Shape::Column => 0.5 * (PI * y).sin().powf(0.3) * (1.0 - 0.4 * y),
        // A mound, wide at the ground and rounded over the top.
        Shape::Shrub | Shape::Blooming => 0.5 * (PI * (0.25 + 0.75 * y)).sin().powf(0.4),
        // Clipped straight up the sides and rounded off over the top.
        Shape::Hedge => 0.5 * ((1.0 - y) / 0.15).min(1.0).sqrt(),
        _ => 0.48 * (PI * y).sin().powf(0.6),
    }
}

/// A crown of leaf clusters of crossed cards, round limbs rising from its
/// foot, standing on the origin in a unit box. Normals point out from the
/// crown's middle, so it is lit as one mass, and leaves deep inside are
/// darker. With fewer cards each is larger, so the crown stays as full.
/// A conifer's or a cypress's box is drawn taller than wide, by its
/// [`Shape::depth`], so its cards are squat in the box to be square when
/// drawn, there are more of them, and they reach to its foot and its tip.
/// A weeping crown's outer clusters hang curtains of leaves.
/// How far a conifer's or cypress's crown cut back from a wall reaches
/// towards it, in widths of its crown; an uncut one reaches half.
const CLIPS: [f32; 3] = [0.1, 0.2, 0.33];

/// A crown reaching no further than `clip` on its +x side.
fn card_crown(shape: Shape, cards: Cards, clip: f32) -> Mesh {
    if shape == Shape::Conifer {
        return conifer_crown(cards, clip);
    }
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
    // A crown whose box is drawn not as tall as it is wide is stretched in
    // its box, so its cards are squat there to be square when drawn. A
    // conifer's or shrub's foliage reaches near the ground.
    let (tall, low, high) = if matches!(shape, Shape::Conifer | Shape::Column) {
        (shape.depth(), 0.03, 0.96)
    } else if shape.is_shrub() {
        (shape.depth(), 0.04, 0.92)
    } else {
        (1.0, 0.18, 0.9)
    };
    // A cypress is dense: as many clusters as its column is tall.
    let outer = (cards.outer as f32
        * if shape == Shape::Column {
            tall
        } else {
            tall.sqrt()
        }) as u64;
    let mut b = Build::default();
    let mut clusters = Vec::new();
    let grow = (FULL.outer as f32 / cards.outer as f32).powf(0.3);
    for k in 0..outer {
        let y = low + (high - low) * r(4 * k);
        let a = (k as f32 * 2.4) + r(4 * k + 1);
        // A clipped hedge's leaves are all at its faces.
        let out = profile(shape, y)
            * if shape == Shape::Hedge {
                0.82 + 0.14 * r(4 * k + 2)
            } else {
                0.55 + 0.4 * r(4 * k + 2).sqrt()
            };
        clusters.push(Vec3::new(a.cos() * out, y, a.sin() * out));
    }
    // Limbs from the trunk out to the lower clusters, under the leaves; a
    // shrub's stems are hidden in its leaves.
    let limbs = if shape.is_shrub() {
        0
    } else {
        cards.outer as usize / 5
    };
    for (k, &end) in clusters.iter().take(limbs).enumerate() {
        let start = Vec3::new(0.0, LIMBS + 0.05 * k as f32, 0.0);
        let mid = start.lerp(end, 0.55) + Vec3::Y * 0.06;
        b.tube(&[(start, 0.013), (mid, 0.008), (end * 0.9, 0.004)], 7, 0.7);
    }
    let core = (0..cards.core).map(|k| {
        let a = k as f32 * TAU / cards.core as f32;
        Vec3::new(a.cos() * 0.16, 0.42 + 0.25 * r(200 + k), a.sin() * 0.16)
    });
    for (k, c) in clusters.into_iter().chain(core).enumerate() {
        let k = k as u64;
        let inner = depth(c) < 0.5;
        let size = grow * if inner { 0.3 } else { 0.2 + 0.07 * r(100 + k) };
        let c = if clip < 0.5 {
            c.with_x(c.x.min(clip - size))
        } else {
            c
        };
        let out = normal(c).normalize();
        for j in 0..cards.crossed {
            let wild = Vec3::new(
                r(300 + 7 * k + j) - 0.5,
                r(400 + 7 * k + j) - 0.5,
                r(500 + 7 * k + j) - 0.5,
            );
            let wild = wild * if shape == Shape::Hedge { 0.5 } else { 1.2 };
            let facing = (out * 0.5 + wild).normalize_or(out);
            let u = facing.any_orthonormal_vector();
            let turn = Quat::from_axis_angle(facing, j as f32 * PI / 3.0 + r(600 + k) * TAU);
            let squat = Vec3::new(1.0, 1.0 / tall, 1.0);
            let (u, v) = (
                turn * u * size * squat,
                turn * facing.cross(u) * size * squat,
            );
            let mut corners = [c - u - v, c + u - v, c + u + v, c - u + v];
            if shape.is_shrub() {
                // A shrub's cards are kept between the ground and a little
                // over its top, moved whole so their leaves keep their shape.
                let (lo, hi) = corners.iter().fold((f32::MAX, f32::MIN), |(lo, hi), p| {
                    (lo.min(p.y), hi.max(p.y))
                });
                let lift = (-lo).max(0.0) - (hi - 1.1).max(0.0);
                corners = corners.map(|p| p + Vec3::Y * lift);
            }
            let region = CLUSTERS[((k + j) % 2) as usize];
            b.quad(corners, region, normal, |p| {
                0.45 + 0.55 * depth(p) * (0.75 + 0.25 * p.y)
            });
        }
        // Strands of twigs hanging from the outer clusters, four from
        // each, down past the foot of the crown's box, as a pepper's do.
        if shape == Shape::Weeping && depth(c) >= 0.5 && c.y < 0.9 {
            for j in 0..4 {
                let flat = c.with_y(0.0).normalize_or(Vec3::X);
                let along = Vec3::new(-flat.z, 0.0, flat.x);
                let side = along * (0.05 + 0.03 * r(700 + 4 * k + j));
                let top = c + Vec3::Y * 0.05 + along * (j as f32 - 1.5) * 0.09;
                let fall = (0.55 + 0.4 * r(800 + 4 * k + j)).min(c.y + 0.35);
                let bottom = top + flat * 0.08 - Vec3::Y * fall;
                let region = CLUSTERS[((k + j) % 2) as usize].sub(0.3, 0.7);
                b.quad(
                    [bottom - side, bottom + side, top + side, top - side],
                    region,
                    normal,
                    |p| 0.5 + 0.4 * depth(p),
                );
            }
        }
    }
    b.mesh()
}

/// A conifer's crown in a unit box about four times as tall as it is wide:
/// close tiers of boughs round the leader, each a drooping arc of broad
/// needle sprays reaching the cone of [`profile`], over a core of needle
/// clusters, so the crown is a dark mass with a ragged edge; fewer and
/// shorter up the tree so sky shows through its top.
fn conifer_crown(cards: Cards, clip: f32) -> Mesh {
    let tall = Shape::Conifer.depth();
    let r = |k: u64| hash(0xc0f1 ^ k.wrapping_mul(0x9e37)) as f32;
    let middle = Vec3::Y * 0.45;
    let normal = |p: Vec3| (p - middle).normalize_or(Vec3::Y) + Vec3::Y * 0.5;
    let (tiers, most, core) = if cards.outer >= FULL.outer {
        (14, 8.6, true)
    } else {
        (9, 6.0, false)
    };
    let steps = 2;
    let mut b = Build::default();
    for i in 0..tiers {
        let up = i as f32 / (tiers - 1) as f32;
        let y = 0.05 + 0.88 * up.powf(0.9);
        let length = 1.15 * profile(Shape::Conifer, y);
        let boughs = (most - 4.0 * up).max(3.0).round() as u32;
        // Needles round the leader, between the boughs' roots.
        if core {
            for j in 0..3u64 {
                let a = i as f32 * 1.3 + j as f32 * PI / 3.0;
                let across = Vec3::new(a.cos(), 0.0, a.sin()) * length * 0.75;
                let across = across * (clip / across.x.abs().max(1e-3)).min(1.0);
                let up = Vec3::Y * (0.9 * length / tall);
                let c = Vec3::Y * y;
                let region = CLUSTERS[((i as u64) + j) as usize % 2];
                b.quad(
                    [
                        c - across - up,
                        c + across - up,
                        c + across + up,
                        c - across + up,
                    ],
                    region,
                    normal,
                    |_| 0.45,
                );
            }
        }
        for k in 0..boughs {
            let key = u64::from(i * 16 + k);
            let a = k as f32 / boughs as f32 * TAU + i as f32 * 2.4 + 0.4 * r(key);
            let flat = Vec3::new(a.cos(), 0.0, a.sin());
            // Short enough, with its sprays, to keep inside `clip`.
            let length = if clip < 0.5 && flat.x > 0.0 {
                length.min(0.75 * (clip / flat.x - 0.02))
            } else {
                length
            };
            if length < 0.02 {
                continue;
            }
            let side = flat.cross(Vec3::Y) * -0.5;
            // Rising a little from the leader, then drooping to its tip;
            // heights in the box are over `tall`, to be meters as across.
            let at = |t: f32| {
                flat * (0.02 + length * t)
                    + Vec3::Y * (y + length * (0.1 * t - 0.55 * t * t) / tall)
            };
            let shade = |p: Vec3| 0.5 + 0.35 * (p.with_y(0.0).length() / 0.5) + 0.15 * p.y;
            for s in 0..steps as u64 {
                let (t0, t1) = (s as f32 / steps as f32, (s + 1) as f32 / steps as f32);
                let (p0, p1) = (at(t0), at(t1));
                // Its sprays hang from the bough either side, so it is a
                // ridge of a needle cluster split down its middle.
                let down = Vec3::Y * (-0.8 / tall);
                let spray = CLUSTERS[((key + s) % 2) as usize];
                for (u0, u1, dir) in [(0.0, 0.5, -1.0), (0.5, 1.0, 1.0)] {
                    let w0 = length * (0.6 - 0.25 * t0);
                    let w1 = length * (0.6 - 0.25 * t1);
                    let e0 = p0 + (side * dir + down) * w0;
                    let e1 = p1 + (side * dir + down) * w1;
                    let region = Region::sub(spray, u0, u1);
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

/// A flowering shrub's flowers over the outside of its unit box: small
/// five-petalled disks facing out, as a rose's are.
fn blooms() -> Mesh {
    let r = |k: u64| hash(0xb100 ^ k.wrapping_mul(0x9e37)) as f32;
    let mut b = Build::default();
    for k in 0..48 {
        let y = 0.3 + 0.62 * r(3 * k);
        let a = k as f32 * 2.4 + r(3 * k + 1);
        let out = profile(Shape::Blooming, y) * (0.9 + 0.12 * r(3 * k + 2));
        let at = Vec3::new(a.cos() * out, y, a.sin() * out);
        let facing = (at - Vec3::Y * 0.2).normalize();
        let (u, v) = (
            facing.any_orthonormal_vector(),
            facing.cross(facing.any_orthonormal_vector()),
        );
        let middle = b.vertex(at, facing, [0.5, 0.5], 1.0);
        let rim: Vec<u32> = (0..5)
            .map(|j| {
                let t = j as f32 * TAU / 5.0;
                let p = at + (u * t.cos() + v * t.sin()) * 0.03;
                b.vertex(p, facing, [0.5, 0.5], 0.9)
            })
            .collect();
        for j in 0..5 {
            b.indices.extend([middle, rim[j], rim[(j + 1) % 5]]);
        }
    }
    b.mesh()
}

/// Each kind of tree as it is seen from far off, in the frame its near
/// model is placed in: a few cards from the leaf picture.
struct Forms {
    stem: Build,
    crown: Build,
    cone: Build,
    /// A fan palm's head without and with its skirt of dead fronds.
    fan: [Build; 2],
    feather: Build,
}

fn forms() -> &'static Forms {
    static FORMS: OnceLock<Forms> = OnceLock::new();
    FORMS.get_or_init(|| Forms {
        stem: far_stem(),
        crown: far_crown(),
        cone: far_cone(),
        fan: [false, true].map(far_fan),
        feather: far_feather(),
    })
}

/// A trunk one meter wide and tall from far off: two crossed cards of bark.
fn far_stem() -> Build {
    let mut b = Build::default();
    for (side, facing) in [(Vec3::X, Vec3::Z), (Vec3::Z, Vec3::X)] {
        let side = side * 0.45;
        b.quad(
            [-side, side, side + Vec3::Y, Vec3::Y - side],
            LIMB,
            |p| p.with_y(0.0) + facing * 0.5,
            |p| 0.7 + 0.2 * p.y,
        );
    }
    b
}

/// A conifer from far off: three tiers of two crossed cards, each narrowing to
/// its top. On one card to the tip its leaves would thin out to nothing.
fn far_cone() -> Build {
    let middle = Vec3::Y * 0.45;
    let mut b = Build::default();
    for side in [Vec3::X, Vec3::Z] {
        for (low, high, wide) in [(0.03, 0.48, 0.5), (0.32, 0.75, 0.36), (0.6, 1.0, 0.21)] {
            let (foot, top, side) = (Vec3::Y * low, Vec3::Y * high, side * wide);
            b.quad(
                [foot - side, foot + side, top + side * 0.3, top - side * 0.3],
                CLUSTERS[0],
                |p| (p - middle).normalize_or(Vec3::Y) + Vec3::Y * 0.3,
                |p| 0.55 + 0.4 * p.y,
            );
        }
    }
    b
}

/// A fan palm's head from far off: a ring of fans on the near head's
/// stalks, rising and hanging, over its skirt if it keeps one.
fn far_fan(skirt: bool) -> Build {
    let middle = Vec3::Y * 0.2;
    let normal = |p: Vec3| (p - middle).normalize_or(Vec3::Y) + Vec3::Y * 0.4;
    let shade = |p: Vec3| 0.7 + 0.3 * ((p.y + 1.5) / 3.0).clamp(0.0, 1.0);
    let mut b = Build::default();
    if skirt {
        for k in 0..5 {
            let a = k as f32 / 5.0 * TAU;
            let out = Vec3::new(a.cos(), 0.0, a.sin());
            let side = Vec3::new(-out.z, 0.0, out.x) * 0.55;
            let (top, bottom) = (out * 0.2 - Vec3::Y * 0.2, out * 0.32 - Vec3::Y * 1.9);
            let n = |_: Vec3| out + Vec3::Y * 0.2;
            b.quad(
                [bottom - side, bottom + side, top + side, top - side],
                DEAD,
                n,
                |_| 0.7,
            );
        }
    }
    let n = 9;
    for k in 0..n {
        let t = k as f32 / (n - 1) as f32;
        let a = k as f32 * 2.4;
        let rise = (60.0 - 95.0 * t).to_radians();
        let dir = Vec3::new(a.cos() * rise.cos(), rise.sin(), a.sin() * rise.cos());
        let tip = Vec3::Y * 0.15 + dir * 1.1;
        let ahead = (dir - Vec3::Y * 0.35).normalize();
        let side = ahead.cross(Vec3::Y).normalize_or(Vec3::X) * 0.9;
        let end = tip + ahead * 1.7;
        b.quad(
            [tip - side, tip + side, end + side, end - side],
            FAN,
            normal,
            shade,
        );
    }
    b
}

/// A feather palm's head from far off: a ring of fronds arching out and
/// down, each two cards.
fn far_feather() -> Build {
    let middle = Vec3::Y * 0.8;
    let normal = |p: Vec3| (p - middle).normalize_or(Vec3::Y) + Vec3::Y * 0.5;
    let shade = |p: Vec3| 0.65 + 0.35 * ((p.y + 2.0) / 4.0).clamp(0.0, 1.0);
    let mut b = Build::default();
    for k in 0..14 {
        let a = k as f32 / 14.0 * TAU;
        let flat = Vec3::new(a.cos(), 0.0, a.sin());
        let side = flat.cross(Vec3::Y) * 0.8;
        let (rise, length) = if k % 2 == 0 { (0.75, 4.2) } else { (0.2, 4.6) };
        let at = |t: f32| {
            Vec3::Y * 0.55 + flat * (0.3 + length * t) + Vec3::Y * (length * t * rise - 2.0 * t * t)
        };
        for (t0, t1) in [(0.0, 0.5), (0.5, 1.0)] {
            let (p0, p1) = (at(t0), at(t1));
            let (w0, w1) = (0.5 + t0, 0.5 + t1.min(0.8));
            let region = FROND.band(1.0 - t1, 1.0 - t0);
            b.quad(
                [
                    p0 - side * w0,
                    p0 + side * w0,
                    p1 + side * w1,
                    p1 - side * w1,
                ],
                region,
                normal,
                shade,
            );
        }
    }
    b
}

/// What a broadleaf crown is from further than its clusters can be told
/// apart: three upright cards crossing at its middle and one across it,
/// lit as one mass like the near crown.
fn far_crown() -> Build {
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
    b
}

/// A clump of Mediterranean fan palms in a unit box standing on the
/// origin: five trunks of falling heights leaning out from one root, each
/// under a small round head of stiff fans, as a fan palm's head is built.
fn clump_palm() -> Mesh {
    let mut b = Build::default();
    let middle = Vec3::Y * 0.6;
    let normal = |p: Vec3| (p - middle).normalize_or(Vec3::Y) + Vec3::Y * 0.4;
    let shade = |p: Vec3| 0.7 + 0.3 * p.y.clamp(0.0, 1.0);
    for k in 0..5 {
        let a = k as f32 * 2.4;
        let out = Vec3::new(a.cos(), 0.0, a.sin());
        let head = out * 0.2 + Vec3::Y * (0.78 - 0.1 * k as f32);
        b.tube(&[(out * 0.03, 0.03), (head, 0.022)], 5, 0.75);
        for j in 0..16 {
            let t = j as f32 / 15.0;
            let a = j as f32 * 2.4 + k as f32;
            let rise = (70.0 - 110.0 * t).to_radians();
            let dir = Vec3::new(a.cos() * rise.cos(), rise.sin(), a.sin() * rise.cos());
            let start = head + dir * 0.04;
            let tip = start + dir * 0.1;
            b.tube(&[(start, 0.005), (tip, 0.004)], 3, 0.8);
            // The fan opens past its stalk, tipping down a little.
            let ahead = (dir - Vec3::Y * 0.25).normalize();
            let side = ahead.cross(Vec3::Y).normalize_or(Vec3::X) * 0.12;
            let far = tip + ahead * 0.2;
            b.quad(
                [tip - side * 0.4, tip + side * 0.4, far + side, far - side],
                FAN,
                normal,
                shade,
            );
        }
    }
    b.mesh()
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
            trees: vec![
                at(20.0, 20.0),
                at(30.2, 20.0),
                // A shrub planted against the wall, inside its outline.
                Tree {
                    kind: TreeKind::Shrub,
                    ..at(29.9, 25.0)
                },
                at(32.0, 20.0),
                at(0.0, 0.0),
            ],
            lights: Vec::new(),
            areas: Vec::new(),
            rails: Vec::new(),
        };
        let kept = plants(&tile, DVec3::ZERO);
        let xs: Vec<f32> = kept.iter().map(|p| p.base.x).collect();
        assert_eq!(xs, [29.9, 32.0, 0.0]);
        // The shrub stands with nothing a car would hit; the tree 2 m from
        // the wall keeps its crown out of it, grown away from it; the one in
        // the open keeps its own.
        assert!(kept[0].trunk() == 0.0 && kept[0].shape == Shape::Shrub);
        let by = &kept[1];
        assert!(
            by.shift.x > 0.0 && by.crown * 0.6 <= 2.0 + by.shift.x + 1e-3,
            "{by:?}"
        );
        assert!(kept[2].crown > 3.5, "{:?}", kept[2]);
    }

    #[test]
    fn a_conifer_by_a_wall_keeps_its_crown_on_its_leader_cut_on_the_walls_side() {
        for (shape, clip) in [Shape::Conifer, Shape::Column]
            .into_iter()
            .flat_map(|s| CLIPS.map(|c| (s, c)))
        {
            let Some(bevy::mesh::VertexAttributeValues::Float32x3(p)) =
                card_crown(shape, FULL, clip)
                    .attribute(Mesh::ATTRIBUTE_POSITION)
                    .cloned()
            else {
                panic!("a crown has positions");
            };
            let (lo, hi) = p.iter().fold((f32::MAX, f32::MIN), |(lo, hi), q| {
                (lo.min(q[0]), hi.max(q[0]))
            });
            assert!(
                hi <= clip + 0.12 && lo < -0.35,
                "{shape:?} {clip}: {lo} {hi}"
            );
        }
    }

    #[test]
    fn broadleaf_trunks_suit_their_trees_and_flare_only_at_the_foot() {
        let plane = Plant::new(&tree(15.0, 10.0, TreeKind::Broadleaf), DVec3::ZERO);
        assert!((0.3..0.55).contains(&(2.0 * plane.trunk())), "{plane:?}");
        for tall in TRUNK_HEIGHTS {
            let Some(bevy::mesh::VertexAttributeValues::Float32x3(p)) =
                bole(tall).attribute(Mesh::ATTRIBUTE_POSITION).cloned()
            else {
                panic!("a trunk has positions");
            };
            let out = |q: &[f32; 3]| Vec2::new(q[0], q[2]).length();
            let foot = p
                .iter()
                .filter(|q| q[1] == 0.0)
                .map(out)
                .fold(0.0, f32::max);
            let above = p
                .iter()
                .filter(|q| q[1] * tall > 0.5)
                .map(out)
                .fold(0.0, f32::max);
            assert!(foot > 0.6 && above <= 0.5 + 1e-4, "{tall}: {foot} {above}");
        }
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
        // Palms stand straight.
        for palm in [fan, date] {
            assert!((palm.pose().trunk.rotation * Vec3::Y).y > 0.9999);
        }
    }

    #[test]
    fn named_kinds_take_their_own_shapes() {
        let shapes = [TreeKind::Cypress, TreeKind::Weeping, TreeKind::ClumpPalm]
            .map(|kind| Plant::new(&tree(10.0, 3.0, kind), DVec3::ZERO).shape);
        assert_eq!(shapes, [Shape::Column, Shape::Weeping, Shape::Clump]);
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
        for (shape, cards) in CARD_SHAPES
            .into_iter()
            .flat_map(|s| [(s, FULL), (s, LIGHT)])
        {
            // A weeping crown's strands hang a little below it.
            let (lo, hi) = span(&card_crown(shape, cards, 0.5));
            let foot = if shape == Shape::Weeping { -0.4 } else { -0.2 };
            assert!(lo.y > foot && hi.y < 1.3, "{shape:?} spans {lo} to {hi}");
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
        // A clump fills its unit box from the ground.
        let (lo, hi) = span(&clump_palm());
        assert!(
            lo.y > -0.05 && hi.y < 1.1 && (0.6..1.3).contains(&(hi.x - lo.x)),
            "{lo} {hi}"
        );
        // Each far form fills about the box its near model does.
        let forms = forms();
        let far = |form: &Build| {
            let mut b = Build::default();
            b.add(form, Transform::IDENTITY, Vec3::ONE);
            span(&b.mesh())
        };
        for form in [&forms.stem, &forms.crown, &forms.cone] {
            let (lo, hi) = far(form);
            assert!(lo.y > -0.05 && hi.y < 1.1 && hi.x - lo.x > 0.8, "{lo} {hi}");
        }
        let (lo, hi) = far(&forms.fan[1]);
        assert!(
            (3.0..6.0).contains(&(hi.x - lo.x)) && lo.y < -1.5,
            "{lo} {hi}"
        );
        let (lo, hi) = far(&forms.feather);
        assert!((7.0..11.0).contains(&(hi.x - lo.x)), "{lo} {hi}");
    }

    #[test]
    fn a_tile_of_trees_is_a_few_dozen_squares_of_cards() {
        let kinds = [TreeKind::Broadleaf, TreeKind::Palm, TreeKind::Conifer];
        let plants: Vec<Plant> = (0..500u32)
            .map(|k| {
                let at = DVec3::new(f64::from(k * 37 % 512), 0.0, f64::from(k * 91 % 509));
                let tree = Tree {
                    pos: at,
                    ..tree(8.0 + (k % 4) as f32 * 3.0, 5.0, kinds[k as usize % 7 / 3])
                };
                Plant::new(&tree, DVec3::ZERO)
            })
            .collect();
        let groves = groves(plants);
        assert!(groves.len() <= 64, "{}", groves.len());
        let mut count = 0;
        let mut vertices = 0;
        for (grove, cards) in &groves {
            count += grove.plants.len();
            vertices += cards.count_vertices();
            for plant in &grove.plants {
                let off = (plant.base - grove.middle).abs();
                assert!(off.x <= CELL / 2.0 && off.z <= CELL / 2.0);
            }
        }
        assert_eq!(count, 500);
        assert!(vertices < 500 * 100, "{vertices} vertices");
    }

    #[test]
    fn trees_are_drawn_in_full_well_before_their_cards_fade() {
        let levels = [Quality::Low, Quality::Medium, Quality::High];
        for q in levels {
            // The furthest tree of a square drawn in full, against where
            // the cards of a square start to fade, measured to its middle.
            let furthest = near(q) + LEAVE + CELL * std::f32::consts::SQRT_2;
            assert!(furthest < far_range(q).end_margin.start, "{q:?}");
        }
        let ends = levels.map(|q| (near(q), far_range(q).end_margin.end));
        assert!(ends.windows(2).all(|w| w[0].0 < w[1].0 && w[0].1 < w[1].1));
    }
}
