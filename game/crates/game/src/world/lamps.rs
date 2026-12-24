//! The streetlights' light. It is painted, as a real light for each lamp
//! would be hundreds: a map of the streets round the car, seen from above,
//! holds the pool under every lamp, and the ground and the walls near it
//! read their light from there (`lamplight.wesl`). A worker thread paints
//! it, afresh when the car enters another tile and as the dusk goes on. The
//! lamps themselves glow by `glow`. Cars and people wear [`Lamplit`], which
//! reads the map too, so they pass from pool to pool as the road does.

use super::{
    glow::{self, Spot},
    props::WALK_LIGHT,
    Palette,
};
use crate::clock::Daytime;
use crate::firsts::{nothing_to_hide, AddSample, Sample};
use crate::origin::{OriginFocus, RenderOrigin, WorldPos};
use crate::traffic_view::body::paint_material;
use bevy::{
    asset::{embedded_asset, RenderAssetUsages},
    camera::visibility::VisibilityRange,
    image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor},
    math::DVec3,
    mesh::{Indices, PrimitiveTopology},
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::{
        AsBindGroup, Extent3d, TextureDimension, TextureFormat, TextureUsages,
    },
    shader::{load_shader_library, ShaderRef},
    tasks::{block_on, poll_once, AsyncComputeTaskPool, Task},
};
use pitstop_map::tile::{tile_of, TILE_SIZE};
use std::collections::HashMap;

/// Pixels a side of the map, and meters a pixel. It repeats after four
/// tiles and holds the car's tile and those round it.
const SIDE: usize = 1024;
const PIXEL: f32 = 2.0;
/// A pool reaches this many times its lamp's height, and is this much
/// longer along the road than across it, as streetlights throw it.
const REACH: f32 = 2.6;
const LONG: f32 = 1.4;
/// The light right under one lamp, as a share of the brightest the map
/// holds, which a lit crossing comes near.
const UNDER: f32 = 0.45;
/// How far in front of its pole a streetlight hangs over the road, m.
const ARM: f32 = 2.55;

/// One streetlight, in its tile's frame or the world's.
#[derive(Clone, Copy, Debug)]
pub struct Lamp {
    /// On the ground it lights.
    pub foot: Vec3,
    pub height: f32,
    /// How far over the road it hangs from its pole, or none for a lantern.
    pub arm: Option<Vec2>,
}

impl Lamp {
    /// A pole of the street's, its arm turned by `yaw`.
    pub fn street(foot: Vec3, height: f32, yaw: f32) -> Self {
        let arm = Vec2::new(-yaw.sin(), -yaw.cos()) * ARM;
        Self {
            foot,
            height,
            arm: (height >= WALK_LIGHT).then_some(arm),
        }
    }

    fn light(&self) -> Vec3 {
        let over = self.arm.unwrap_or_default();
        // A lantern's glass stands on top of its pole.
        let up = self.height + if self.arm.is_none() { 0.35 } else { 0.05 };
        self.foot + Vec3::new(over.x, up, over.y)
    }
}

/// A tile's streetlights, on its root.
#[derive(Component)]
struct Lamps(Vec<Lamp>);

/// Lights the lamps of a tile, given in its frame.
pub fn hang(world: &mut World, root: Entity, lamps: Vec<Lamp>) {
    let spots = lamps.iter().map(|lamp| Spot {
        at: lamp.light(),
        facing: Vec3::ZERO,
        color: match lamp.arm {
            Some(_) => [2.9, 2.2, 1.4],
            None => [2.2, 1.4, 0.7],
        },
        radius: 1.3,
        foot: lamp.arm.map(|_| lamp.foot),
    });
    glow::hang(world, root, spots.collect::<Vec<_>>());
    if let Ok(mut tile) = world.get_entity_mut(root) {
        tile.insert(Lamps(lamps));
    }
}

/// The painted light: in red the lamps over the roads, in green the lanterns
/// on the walks, in blue the height of the ground they stand on, m. The first
/// pixel's alpha says which of the map's tiles is drawn at zero and, in
/// sixteens, how far the lamps are up.
// shortcut: heights to 255 m, enough for the valley floor; wrap them once
// the map climbs the hills round it.
#[derive(Resource)]
pub struct LampMap {
    pub image: Handle<Image>,
    painting: Option<Task<Vec<u8>>>,
    /// The tile, the step of the dusk and the number of lamps last painted.
    holds: ((i32, i32), u8, usize),
    /// Whether it says what is drawn at zero.
    marked: bool,
}

impl FromWorld for LampMap {
    fn from_world(world: &mut World) -> Self {
        let side = SIDE as u32;
        let mut image = Image::new_fill(
            Extent3d {
                width: side,
                height: side,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            &[0; 4],
            TextureFormat::Rgba8Unorm,
            RenderAssetUsages::all(),
        );
        // Written again in place, so what shows it need not be bound again.
        image.texture_descriptor.usage = TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST;
        image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
            address_mode_u: ImageAddressMode::Repeat,
            address_mode_v: ImageAddressMode::Repeat,
            ..ImageSamplerDescriptor::linear()
        });
        Self {
            image: world.resource_mut::<Assets<Image>>().add(image),
            painting: None,
            holds: default(),
            marked: false,
        }
    }
}

pub struct LampsPlugin;

impl Plugin for LampsPlugin {
    fn build(&self, app: &mut App) {
        load_shader_library!(app, "lamplight.wesl");
        embedded_asset!(app, "lamplit.wesl");
        app.init_resource::<LampMap>()
            .init_resource::<Takes>()
            .add_plugins(MaterialPlugin::<Lamplit>::default())
            .add_observer(dress)
            .add_sample(Sample {
                show: sample,
                hide: nothing_to_hide,
            })
            .add_systems(Update, (repaint, dim_fences))
            .add_systems(PostUpdate, mark.after(TransformSystems::Propagate));
    }
}

/// Paints the map again once what it should hold has changed.
fn repaint(
    daytime: Res<Daytime>,
    camera: Option<Single<&WorldPos, With<OriginFocus>>>,
    tiles: Query<(&WorldPos, &Lamps)>,
    mut map: ResMut<LampMap>,
    mut images: ResMut<Assets<Image>>,
) {
    if let Some(painting) = &mut map.painting {
        let Some(painted) = block_on(poll_once(painting)) else {
            return;
        };
        if let Some(mut image) = images.get_mut(&map.image) {
            image.data = Some(painted);
        }
        map.painting = None;
        map.marked = false;
    }
    let Some(camera) = camera else {
        return;
    };
    let up = (daytime.lamps() * 16.0).round() as u8;
    if up == 0 && map.holds.1 == 0 {
        return;
    }
    let (x, z) = tile_of(camera.0.x, camera.0.z);
    let near = |at: &WorldPos| {
        // A corner is on the border; the middle of the tile is not.
        let (tx, tz) = tile_of(at.0.x + 1.0, at.0.z + 1.0);
        (tx - x).abs() <= 1 && (tz - z).abs() <= 1
    };
    let round = || tiles.iter().filter(|(at, _)| near(at));
    let holds = (
        (x, z),
        up,
        round().map(|(_, lamps)| lamps.0.len()).sum::<usize>(),
    );
    if holds == map.holds {
        return;
    }
    map.holds = holds;
    let lamps: Vec<Lamp> = round()
        .flat_map(|(at, lamps)| lamps.0.iter().map(|lamp| moved(lamp, at.0)))
        .collect();
    let strength = f32::from(up) / 16.0;
    map.painting = Some(AsyncComputeTaskPool::get().spawn(async move { paint(&lamps, strength) }));
}

/// Notes in the map which tile is drawn at zero, for those that do not know
/// where in the world they are drawn: once the origin has moved, and in each
/// new painting. By day there is no light to look up.
fn mark(origin: Res<RenderOrigin>, mut map: ResMut<LampMap>, mut images: ResMut<Assets<Image>>) {
    if map.holds.1 == 0 || (map.marked && !origin.is_changed()) {
        return;
    }
    let mut image = images.get_mut(&map.image);
    if let Some(data) = image.as_mut().and_then(|image| image.data.as_mut()) {
        let tiles = (SIDE as f64 * f64::from(PIXEL) / TILE_SIZE) as i32;
        let (x, z) = tile_of(origin.0.x + 1.0, origin.0.z + 1.0);
        let up = map.holds.1.min(15);
        data[3] = (x.rem_euclid(tiles) + tiles * z.rem_euclid(tiles)) as u8 + 16 * up;
        map.marked = true;
    }
}

/// A plain material that takes the streetlights' light too.
pub type Lamplit = ExtendedMaterial<StandardMaterial, UnderLamps>;

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
#[bindless(index_table(range(50..52), binding(100)))]
pub struct UnderLamps {
    #[texture(50)]
    #[sampler(51)]
    map: Handle<Image>,
}

impl MaterialExtension for UnderLamps {
    fn fragment_shader() -> ShaderRef {
        "embedded://pitstop_game/world/lamplit.wesl".into()
    }
}

/// The plain materials of cars, people and street furniture, each with the lamplit one drawn in
/// its place, once one is.
#[derive(Resource, Default)]
pub struct Takes(HashMap<AssetId<StandardMaterial>, Option<Handle<Lamplit>>>);

impl Takes {
    /// Has whatever is dressed in `materials` from now on take the lamps'
    /// light, as the materials are when the first of it is.
    pub fn add<'a>(&mut self, materials: impl IntoIterator<Item = &'a Handle<StandardMaterial>>) {
        for material in materials {
            self.0.entry(material.id()).or_default();
        }
    }

    /// The same for one that may have changed since it was added.
    pub fn renew(&mut self, material: &Handle<StandardMaterial>) {
        self.0.insert(material.id(), None);
    }
}

/// Puts the lamplit material on what is dressed in one of [`Takes`].
fn dress(
    add: On<Add<MeshMaterial3d<StandardMaterial>>>,
    added: Query<&MeshMaterial3d<StandardMaterial>>,
    map: Res<LampMap>,
    plain: Res<Assets<StandardMaterial>>,
    mut takes: ResMut<Takes>,
    mut lamplit: ResMut<Assets<Lamplit>>,
    mut commands: Commands,
) {
    let Ok(material) = added.get(add.entity) else {
        return;
    };
    let (Some(slot), Some(base)) = (takes.0.get_mut(&material.id()), plain.get(&material.0)) else {
        return;
    };
    let wears = slot.get_or_insert_with(|| {
        lamplit.add(Lamplit {
            base: base.clone(),
            extension: UnderLamps {
                map: map.image.clone(),
            },
        })
    });
    commands
        .entity(add.entity)
        .remove::<MeshMaterial3d<StandardMaterial>>()
        .insert(MeshMaterial3d(wears.clone()));
}

/// A speck in the lamplit material on each stand, plain and under the clear
/// coat of a car's paint, once as what fades with distance is drawn and once
/// as what does not. The engine passes over a mesh
/// that has not reached the graphics card the frame it is first seen, as the
/// cars' large ones at times have not, and a speck has.
fn sample(world: &mut World, stands: [Entity; 2]) -> bool {
    let corners = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    let speck = Mesh::new(PrimitiveTopology::TriangleList, default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, corners.to_vec())
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 0.0, 1.0]; 3])
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vec![[1.0; 4]; 3])
        .with_inserted_indices(Indices::U32(vec![0, 1, 2]));
    let speck = world.resource_mut::<Assets<Mesh>>().add(speck);
    let mut materials = world.resource_mut::<Assets<StandardMaterial>>();
    let looks = [Color::WHITE.into(), paint_material(0)].map(|look| materials.add(look));
    world.resource_mut::<Takes>().add(&looks);
    for stand in stands {
        for (look, fade) in looks.iter().flat_map(|look| [(look, 0.0), (look, 5.0)]) {
            let range = VisibilityRange {
                start_margin: 0.0..0.0,
                end_margin: 50.0 - fade..50.0,
                use_aabb: false,
            };
            let speck = (Mesh3d(speck.clone()), MeshMaterial3d(look.clone()));
            world.spawn((speck, range, ChildOf(stand)));
        }
    }
    true
}

/// Chain link is drawn unlit (see [`Palette`]), so it is darkened with the
/// dusk here, or it would shine at night.
fn dim_fences(
    daytime: Res<Daytime>,
    palette: Option<Res<Palette>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut by_day: Local<Option<LinearRgba>>,
    mut was: Local<f32>,
) {
    let up = (daytime.lamps() * 32.0).round() / 32.0;
    let Some(palette) = palette.filter(|_| up != *was) else {
        return;
    };
    if let Some(mut mesh) = materials.get_mut(&palette.mesh) {
        let color = *by_day.get_or_insert(mesh.base_color.to_linear());
        mesh.base_color = (color * (1.0 - 0.96 * up)).with_alpha(color.alpha).into();
        *was = up;
    }
}

fn moved(lamp: &Lamp, by: DVec3) -> Lamp {
    Lamp {
        foot: (lamp.foot.as_dvec3() + by).as_vec3(),
        ..*lamp
    }
}

/// The map of some lamps, given in the world's meters.
fn paint(lamps: &[Lamp], strength: f32) -> Vec<u8> {
    let mut map = vec![0u8; SIDE * SIDE * 4];
    // The strongest light on each pixel yet, whose lamp's ground it holds.
    let mut strongest = vec![0.0f32; SIDE * SIDE];
    for lamp in lamps {
        let light = lamp.light();
        let reach = REACH * lamp.height;
        let pixels = |c: f32| ((c - reach) / PIXEL).floor() as i32..=((c + reach) / PIXEL) as i32;
        for pz in pixels(light.z) {
            for px in pixels(light.x) {
                let to = (Vec2::new(px as f32, pz as f32) + 0.5) * PIXEL - light.xz();
                let falls = lamp.falls(to);
                if falls <= 0.0 {
                    continue;
                }
                let wrap = |p: i32| p.rem_euclid(SIDE as i32) as usize;
                let at = wrap(pz) * SIDE + wrap(px);
                let pixel = &mut map[4 * at..4 * at + 4];
                let channel = &mut pixel[usize::from(lamp.arm.is_none())];
                *channel = channel.saturating_add((falls * UNDER * strength * 255.0) as u8);
                if falls > strongest[at] {
                    strongest[at] = falls;
                    pixel[2] = lamp.foot.y.round().clamp(0.0, 255.0) as u8;
                }
            }
        }
    }
    map
}

impl Lamp {
    /// How much of the light right under it falls on the ground `to` away.
    fn falls(&self, to: Vec2) -> f32 {
        let near = 1.0 - to.length() / (REACH * self.height);
        if near <= 0.0 {
            return 0.0;
        }
        // Along the road, which its arm reaches across, it goes further.
        let arm = self.arm.map(Vec2::normalize_or_zero);
        let across = arm.map_or(to.length(), |arm| arm.dot(to));
        let along = arm.map_or(0.0, |arm| arm.perp_dot(to) / LONG);
        let tan = Vec2::new(across, along).length() / self.height;
        // Little of it goes back past the pole.
        let back = self.arm.map_or(0.0, |arm| -across - arm.length());
        let back = 1.0 - 0.85 * (back / (0.7 * self.height)).clamp(0.0, 1.0);
        (1.0 + tan * tan).powf(-1.5) * (near / 0.4).min(1.0) * back
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lamp_lights_the_road_under_its_arm_and_no_further_than_it_reaches() {
        // Round the corner of the map, which goes on at its other side.
        let lamp = Lamp {
            foot: Vec3::new(2.0, 27.0, -1.0),
            height: 9.0,
            arm: Some(Vec2::NEG_X * ARM),
        };
        let map = paint(&[lamp], 1.0);
        let at = |x: f32, z: f32| {
            let p = |c: f32| (c / PIXEL).floor().rem_euclid(SIDE as f32) as usize;
            let i = 4 * (p(z) * SIDE + p(x));
            [map[i], map[i + 1], map[i + 2]]
        };
        let under = at(-1.0, -1.0);
        assert!(
            under[0] > 100 && under[1] == 0 && under[2] == 27,
            "{under:?}"
        );
        // Further along the road than across it, and dark past its reach.
        assert!(at(-1.0, 13.0)[0] > at(-15.0, -1.0)[0]);
        assert_eq!(at(-1.0, 40.0), [0; 3]);
        // Two lamps on one spot add up, and half the dusk halves them.
        assert!(paint(&[lamp; 2], 1.0)[4 * (SIDE * SIDE - 1)] > map[4 * (SIDE * SIDE - 1)]);
        let half = paint(&[lamp], 0.5)[4 * (SIDE * SIDE - 1)];
        assert!(half.abs_diff(map[4 * (SIDE * SIDE - 1)] / 2) <= 1);
    }
}
