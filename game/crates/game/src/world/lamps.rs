//! The streetlights' light. It is painted, as a real light for each lamp
//! would be hundreds: a map of the streets round the car, seen from above,
//! holds the pool under every lamp, and the ground and the walls near it
//! read their light from there (`lamplight.wesl`). A worker thread paints
//! it, afresh when the car enters another tile and as the dusk goes on. The
//! lamps themselves glow by `glow`.

use super::{
    glow::{self, Spot},
    props::WALK_LIGHT,
    Palette,
};
use crate::clock::Daytime;
use crate::origin::{OriginFocus, WorldPos};
use bevy::{
    asset::RenderAssetUsages,
    image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor},
    math::DVec3,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat, TextureUsages},
    shader::load_shader_library,
    tasks::{block_on, poll_once, AsyncComputeTaskPool, Task},
};
use pitstop_map::tile::tile_of;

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
    });
    glow::hang(world, root, spots.collect::<Vec<_>>());
    if let Ok(mut tile) = world.get_entity_mut(root) {
        tile.insert(Lamps(lamps));
    }
}

/// The painted light: in red the lamps over the roads, in green the lanterns
/// on the walks, in blue the height of the ground they stand on, m.
// shortcut: heights to 255 m, enough for the valley floor; wrap them once
// the map climbs the hills round it.
#[derive(Resource)]
pub struct LampMap {
    pub image: Handle<Image>,
    painting: Option<Task<Vec<u8>>>,
    /// The tile, the step of the dusk and the number of lamps last painted.
    holds: ((i32, i32), u8, usize),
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
        }
    }
}

pub struct LampsPlugin;

impl Plugin for LampsPlugin {
    fn build(&self, app: &mut App) {
        load_shader_library!(app, "lamplight.wesl");
        app.init_resource::<LampMap>()
            .add_systems(Update, (repaint, dim_fences));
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
