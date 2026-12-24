//! The car's paint: the catalogue's color in a base coat, under a clear one.
//! How both take the light is the shader's, the same for this car as for
//! every other (see `shine.wesl`); here is only which colors have flake.

use super::Player;
use bevy::{
    gltf::GltfMaterialName, mesh::MeshTag, prelude::*, world_serialization::WorldInstanceReady,
};

/// The bit in a part's tag that says it is on the outside of the player's
/// car, as in `lamplit.wesl`.
const OUTSIDE: u32 = 1 << 16;
/// What the names of the cabin's parts start with.
const CABIN: [&str; 4] = ["interior", "steering_wheel", "gear_lever", "needle"];

/// Paint of a color: the shader knows it by its coat, and takes how metallic
/// it is for its share of flake.
fn paint(color: Srgba) -> StandardMaterial {
    StandardMaterial {
        base_color: color.into(),
        metallic: if metallic(color.into()) { 1.0 } else { 0.0 },
        clearcoat: 1.0,
        clearcoat_perceptual_roughness: 0.04,
        double_sided: true,
        cull_mode: None,
        ..default()
    }
}

/// Whether a color has metal flake in it, as most have: white, black and the
/// warm ones are plain.
fn metallic(color: LinearRgba) -> bool {
    let [r, g, b] = [color.red, color.green, color.blue];
    let (black, white) = (r.max(g).max(b) < 0.01, r.min(g).min(b) > 0.5);
    !black && !white && r < 1.6 * b
}

/// Paints the model in the player's chosen color: in a material of its own,
/// as the lamplit one in the model's place keeps the color it was made in
/// (see `lamps::Takes`). Tells the shader which parts are outside, and how
/// high each one's origin is over the car's, mm: a wheel's is at its hub and
/// a lamp door's on its hinge.
pub fn tag(
    ready: On<WorldInstanceReady>,
    children: Query<&Children>,
    parts: Query<(&GltfMaterialName, &Name, &ChildOf)>,
    nodes: Query<&Transform>,
    player: Res<Player>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut commands: Commands,
) {
    let chosen = &player.entry.paints[player.paint].color;
    let color = Srgba::hex(chosen).unwrap_or_else(|err| {
        error!("the paint {chosen}: {err}");
        Srgba::WHITE
    });
    let paint = materials.add(paint(color));
    for part in children.iter_descendants(ready.entity) {
        let Ok((material, name, node)) = parts.get(part) else {
            continue;
        };
        let inside = CABIN.iter().any(|start| name.starts_with(start));
        let outside = if inside { 0 } else { OUTSIDE };
        let high = nodes.get(node.parent()).map_or(0.0, |n| n.translation.y);
        let mut part = commands.entity(part);
        part.insert(MeshTag::new(outside | (high * 1000.0) as u32));
        if material.0 == "paint" {
            part.insert(MeshMaterial3d(paint.clone()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::{
        math::DVec3,
        world_serialization::{WorldAsset, WorldInstanceSpawner},
    };
    use pitstop_vehicle::cars::{self, catalogue};

    #[test]
    fn a_model_wears_each_color_chosen_and_its_parts_know_where_they_are() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<StandardMaterial>()
            .insert_resource(Player::new(DVec3::ZERO, 0.0));
        let world = app.world_mut();
        let car = world.spawn_empty().observe(tag).id();
        let hinge = (Transform::from_xyz(0.5, 0.67, -1.0), ChildOf(car));
        let hinge = world.spawn(hinge).id();
        // The model's own material, which every model of the car shares.
        let own = MeshMaterial3d(Handle::<StandardMaterial>::default());
        let part = |name: &str| (GltfMaterialName("paint".into()), Name::new(name.to_owned()));
        let door = world.spawn((part("popup_left.paint"), own, ChildOf(hinge)));
        let door = door.id();
        let trim = world.spawn((part("interior.001.paint"), ChildOf(hinge)));
        let trim = trim.id();
        for (k, chosen) in cars::first().paints.iter().enumerate() {
            world.resource_mut::<Player>().paint = k;
            let instance_id =
                WorldInstanceSpawner::default().spawn(Handle::<WorldAsset>::default());
            world.trigger(WorldInstanceReady {
                entity: car,
                instance_id,
            });
            world.flush();
            let tag = |part| world.get::<MeshTag>(part).map(|tag| tag.value);
            assert_eq!((tag(door), tag(trim)), (Some(OUTSIDE | 670), Some(670)));
            let worn = world.get::<MeshMaterial3d<StandardMaterial>>(door).unwrap();
            let worn = world.resource::<Assets<StandardMaterial>>().get(&worn.0);
            let worn = worn.unwrap();
            let color: Color = Srgba::hex(&chosen.color).unwrap().into();
            assert!(worn.clearcoat > 0.0 && worn.base_color == color, "{k}");
        }
    }

    #[test]
    fn base_coat_takes_little_of_the_fill_lights_reflection() {
        // The renderer scales the fill light's reflection by 50 times the
        // reflectance head-on, so a paint below 0.02 there fades it out.
        let shader = include_str!("../traffic_view/shine.wesl");
        let after = shader.split("const BASE_REFLECTANCE: f32 = ").nth(1);
        let reflectance = after.and_then(|s| s.split(';').next()).unwrap();
        let reflectance: f32 = reflectance.parse().unwrap();
        let head_on = 0.16 * reflectance * reflectance;
        assert!(head_on * 50.0 < 0.2, "{head_on}");
    }

    #[test]
    fn whites_blacks_and_reds_are_plain_and_the_rest_metallic() {
        for paint in catalogue().iter().flat_map(|car| &car.paints) {
            let plain = ["White", "Black", "Red", "Yellow"];
            let plain = plain.iter().any(|name| paint.name.ends_with(name));
            let color = Srgba::hex(&paint.color).unwrap();
            assert_eq!(metallic(color.into()), !plain, "{}", paint.name);
        }
    }
}
