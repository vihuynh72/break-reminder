//! What stands by the road thins out before the camera behind the car as the
//! trees do, and in their material (see `foliage.wesl`): signs, signals,
//! light poles and street furniture.

use super::{
    lamps::LampMap,
    props::Band,
    trees::{Thin, TreeMaterial, THIN},
};
use crate::firsts::{nothing_to_hide, AddSample, Sample};
use bevy::prelude::*;
use pitstop_core::ipc::Quality;
use std::collections::HashMap;

/// How near a post is gone and from where on it is whole, as a tree is, m,
/// and the same for a sign, whose letters fill the view from further off.
pub const POST: [f32; 2] = [2.0, 5.0];
pub const SIGN: [f32; 2] = [3.5, 7.0];

/// How what is gone nearer than `gone` and whole from `whole` on thins out.
pub fn by_the_road([gone, whole]: [f32; 2], lamps: Option<Handle<Image>>) -> Thin {
    Thin {
        off: Vec4::new(THIN.off.x, gone, whole, THIN.off.w),
        car: THIN.car.with_w(1.0),
        lamps,
    }
}

type Slot = ([f32; 2], Option<Handle<TreeMaterial>>);

/// The plain materials of what stands by the road, each with how near it is
/// whole and the material drawn in its place, once one is.
#[derive(Resource, Default)]
pub struct Thins(HashMap<AssetId<StandardMaterial>, Slot>);

impl Thins {
    /// Has whatever is dressed in `materials` from now on thin out, and take
    /// the lamps' light.
    pub fn add<'a>(
        &mut self,
        materials: impl IntoIterator<Item = &'a Handle<StandardMaterial>>,
        near: [f32; 2],
    ) {
        for material in materials {
            self.0.entry(material.id()).or_insert((near, None));
        }
    }
}

pub struct ThinPlugin;

impl Plugin for ThinPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Thins>()
            .add_observer(dress)
            .add_sample(Sample {
                show: sample,
                hide: nothing_to_hide,
            })
            .add_systems(Update, follow);
    }
}

/// Puts the material that thins out on what is dressed in one of [`Thins`].
fn dress(
    add: On<Add<MeshMaterial3d<StandardMaterial>>>,
    added: Query<&MeshMaterial3d<StandardMaterial>>,
    map: Res<LampMap>,
    plain: Res<Assets<StandardMaterial>>,
    mut thins: ResMut<Thins>,
    mut drawn: ResMut<Assets<TreeMaterial>>,
    mut commands: Commands,
) {
    let Ok(material) = added.get(add.entity) else {
        return;
    };
    let (Some((near, slot)), Some(base)) =
        (thins.0.get_mut(&material.id()), plain.get(&material.0))
    else {
        return;
    };
    let wears = slot.get_or_insert_with(|| {
        drawn.add(TreeMaterial {
            base: base.clone(),
            extension: by_the_road(*near, Some(map.image.clone())),
        })
    });
    commands
        .entity(add.entity)
        .remove::<MeshMaterial3d<StandardMaterial>>()
        .insert(MeshMaterial3d(wears.clone()));
}

/// Keeps what is drawn like the plain material as that changes, as the signs'
/// does with the dusk.
fn follow(
    mut events: MessageReader<AssetEvent<StandardMaterial>>,
    plain: Res<Assets<StandardMaterial>>,
    thins: Res<Thins>,
    mut drawn: ResMut<Assets<TreeMaterial>>,
) {
    for event in events.read() {
        let AssetEvent::Modified { id } = event else {
            continue;
        };
        let (Some((_, Some(wears))), Some(base)) = (thins.0.get(id), plain.get(*id)) else {
            continue;
        };
        if let Some(mut own) = drawn.get_mut(wears) {
            own.base = base.clone();
        }
    }
}

/// For `firsts`: a street sign's kind of mesh, and what is colored by vertex
/// and fades out far off, as poles, signals and furniture are. A start out of
/// town has none in sight.
fn sample(world: &mut World, stands: [Entity; 2]) -> bool {
    let sign = Mesh::from(Cuboid::default());
    let mut post = sign.clone();
    post.remove_attribute(Mesh::ATTRIBUTE_UV_0);
    let white = vec![[1.0f32; 4]; post.count_vertices()];
    post.insert_attribute(Mesh::ATTRIBUTE_COLOR, white);
    let mut meshes = world.resource_mut::<Assets<Mesh>>();
    let [sign, post] = [sign, post].map(|mesh| Mesh3d(meshes.add(mesh)));
    let plain = world
        .resource_mut::<Assets<StandardMaterial>>()
        .add(Color::WHITE);
    world.resource_mut::<Thins>().add([&plain], POST);
    let fades = Band::Signal.range(Quality::High);
    for stand in stands {
        let wears = MeshMaterial3d(plain.clone());
        world.spawn((sign.clone(), wears.clone(), ChildOf(stand)));
        world.spawn((post.clone(), wears, fades.clone(), ChildOf(stand)));
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roadside_things_wear_what_thins_out_and_follow_their_own_material() {
        let mut app = App::new();
        app.add_plugins(AssetPlugin::default())
            .init_asset::<Image>()
            .init_asset::<StandardMaterial>()
            .init_asset::<TreeMaterial>()
            .init_resource::<LampMap>()
            .add_plugins(ThinPlugin);
        let world = app.world_mut();
        let mut plain = world.resource_mut::<Assets<StandardMaterial>>();
        let [sign, car] = [plain.add(Color::WHITE), plain.add(Color::WHITE)];
        world.resource_mut::<Thins>().add([&sign], SIGN);
        let [a, b, c] = [&sign, &sign, &car].map(|m| world.spawn(MeshMaterial3d(m.clone())).id());
        world.flush();
        let wears = |world: &World, e| world.get::<MeshMaterial3d<TreeMaterial>>(e).cloned();
        let own = wears(world, a).unwrap();
        assert!(wears(world, b).unwrap() == own && wears(world, c).is_none());
        // The sign's own material changes, and what is drawn with it.
        let mut plain = world.resource_mut::<Assets<StandardMaterial>>();
        plain.get_mut(&sign).unwrap().emissive = LinearRgba::RED;
        app.update();
        app.update();
        let drawn = app.world().resource::<Assets<TreeMaterial>>();
        let drawn = drawn.get(&own).unwrap();
        assert_eq!(drawn.base.emissive, LinearRgba::RED);
        assert_eq!(drawn.extension.off.yz().to_array(), SIGN);
    }
}
