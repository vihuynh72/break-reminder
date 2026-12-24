//! The car's model, `assets/cars/<id>/<id>.glb` (built by the Blender
//! scripts beside it, see `assets/cars/README.md`), placed from the
//! telemetry: the body from the car's pose, and the wheels where the
//! suspension holds them, steered and turning. It is built again when the
//! player chooses another car or paint: the new model loads while the old
//! one stays, and takes its place once its scene is ready, so a car is
//! always drawn and is only taken away in the frame its successor arrives.

use super::{cockpit, glass, lights, mirrors, paint, Player};
use crate::origin::WorldPos;
use bevy::{math::DVec3, prelude::*, world_serialization::WorldInstanceReady};
use pitstop_vehicle::CarSpec;

/// Wheel nodes in the telemetry's order.
const WHEELS: [&str; 4] = ["wheel_fl", "wheel_fr", "wheel_rl", "wheel_rr"];

/// The model of the car `id`, under the assets folder.
pub fn path(id: &str) -> String {
    format!("cars/{id}/{id}.glb")
}

/// Where the driver sits, from the model's `driver_eye` node and the cube of
/// its `head_room` node: x right, y up, z back from the model's origin.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cabin {
    pub eye: Vec3,
    /// Corners of the box the eye can move in, at least 5 cm clear of the
    /// cabin.
    pub head_room: [Vec3; 2],
}

impl Default for Cabin {
    /// A seat for the moment before the model says where its seat is.
    fn default() -> Self {
        let eye = Vec3::new(-0.37, 1.1, 0.6);
        Self {
            eye,
            head_room: [eye; 2],
        }
    }
}

/// The model's root, on the ground under the middle of the wheelbase, and the
/// car and paint it shows.
#[derive(Component)]
pub struct Body {
    car: &'static str,
    paint: usize,
}

/// A body whose scene has not loaded yet: it holds nothing but its root.
#[derive(Component)]
pub struct Loading;

#[derive(Component)]
pub struct Wheel(usize);

/// The model's origin in the car's frame, where the telemetry's origin is
/// under the center of mass.
pub fn origin(spec: &CarSpec) -> DVec3 {
    DVec3::Z * (spec.front.z + spec.rear.z) / 2.0
}

/// Builds the model of the player's car, and builds it again, saving the
/// choice, once the car or its paint changes. A newer choice replaces a
/// model still loading; the one shown stays until [`take_place`].
pub fn build(
    mut commands: Commands,
    assets: Res<AssetServer>,
    player: Res<Player>,
    bodies: Query<(Entity, &Body, Has<Loading>)>,
) {
    let (car, paint) = (player.entry.id.as_str(), player.paint);
    let shows = |body: &Body| (body.car, body.paint) == (car, paint);
    // The newest: the one loading, else the one shown.
    let newest = bodies.iter().max_by_key(|&(.., loading)| loading);
    if newest.is_some_and(|(_, body, _)| shows(body)) {
        return;
    }
    if newest.is_some() {
        crate::save::store(&player);
    }
    for (loading, ..) in bodies.iter().filter(|&(.., loading)| loading) {
        commands.entity(loading).despawn();
    }
    // Chosen again before the newer one loaded.
    if bodies
        .iter()
        .any(|(_, body, loading)| !loading && shows(body))
    {
        return;
    }
    commands
        .spawn((
            Body { car, paint },
            Loading,
            WorldPos(player.now.pos),
            WorldAssetRoot(assets.load(GltfAssetLabel::Scene(0).from_asset(path(car)))),
        ))
        .observe(take_place)
        .observe(tag)
        .observe(cockpit::tag)
        .observe(lights::tag)
        .observe(lights::popups)
        .observe(paint::tag)
        .observe(glass::tag)
        .observe(mirrors::fit);
}

/// Shows a model whose scene is ready in place of the one shown. Its scene
/// is ready during the scene spawner's own schedule, after every system of
/// `Update` has applied its commands, so none still aims at the old model.
fn take_place(
    ready: On<WorldInstanceReady>,
    shown: Query<Entity, (With<Body>, Without<Loading>)>,
    bodies: Query<&Body>,
    mut commands: Commands,
) {
    // `first-use.sh` reads this to know that each car was drawn.
    if let Ok(body) = bodies.get(ready.entity) {
        info!("showing {} in paint {}", body.car, body.paint);
    }
    for old in shown.iter().filter(|&old| old != ready.entity) {
        commands.entity(old).despawn();
    }
    commands.entity(ready.entity).remove::<Loading>();
}

/// The cabin of the model under `root`, if it has one.
pub fn cabin(
    root: Entity,
    children: &Query<&Children>,
    nodes: &Query<(&Name, &Transform)>,
) -> Option<Cabin> {
    let node = |name: &str| {
        children.iter_descendants(root).find_map(|e| {
            let (n, t) = nodes.get(e).ok()?;
            (n.as_str() == name).then_some(*t)
        })
    };
    let (eye, room) = (node("driver_eye")?, node("head_room")?);
    let half = room.scale.abs();
    Some(Cabin {
        eye: eye.translation,
        head_room: [room.translation - half, room.translation + half],
    })
}

fn tag(
    ready: On<WorldInstanceReady>,
    children: Query<&Children>,
    nodes: Query<(&Name, &Transform)>,
    mut player: ResMut<Player>,
    mut commands: Commands,
) {
    for node in children.iter_descendants(ready.entity) {
        let wheel = nodes
            .get(node)
            .ok()
            .and_then(|(n, _)| WHEELS.iter().position(|w| n.as_str() == *w));
        if let Some(i) = wheel {
            commands.entity(node).insert(Wheel(i));
        }
    }
    match cabin(ready.entity, &children, &nodes) {
        Some(cabin) => player.cabin = cabin,
        None => error!("{} has no driver_eye or head_room", path(&player.entry.id)),
    }
}

/// Places the model between the last two steps.
pub fn place(
    player: Res<Player>,
    time: Res<Time<Fixed>>,
    mut bodies: Query<(&mut WorldPos, &mut Transform), With<Body>>,
    mut wheels: Query<(&Wheel, &mut Transform), Without<Body>>,
) {
    let a = time.overstep_fraction_f64();
    let (pos, rot) = player.pose(a);
    let at = pos + rot * origin(&player.spec);
    for (mut world_pos, mut transform) in &mut bodies {
        world_pos.0 = at;
        transform.rotation = rot.as_quat();
    }
    let step = time.timestep().as_secs_f64();
    for (wheel, mut transform) in &mut wheels {
        let (before, now) = (&player.before.wheels[wheel.0], &player.now.wheels[wheel.0]);
        let center = before.center.lerp(now.center, a);
        transform.translation = (rot.inverse() * (center - at)).as_vec3();
        // Rolling forward turns the top of the wheel towards -z.
        let spin = before.spin + now.omega * step * a;
        transform.rotation =
            Quat::from_rotation_y(now.steer as f32) * Quat::from_rotation_x(-spin as f32);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pitstop_vehicle::cars::catalogue;
    use serde_json::Value;

    /// A model's JSON chunk and binary chunk.
    fn glb(id: &str) -> (Value, Vec<u8>) {
        let assets = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets/");
        let glb = std::fs::read(format!("{assets}{}", path(id))).unwrap();
        let len = u32::from_le_bytes(glb[12..16].try_into().unwrap()) as usize;
        let json = serde_json::from_slice(&glb[20..20 + len]).unwrap();
        (json, glb[28 + len..].to_vec())
    }

    fn transform(node: &Value) -> Transform {
        let get = |key: &str, or: [f32; 4]| -> [f32; 4] {
            let v: Vec<f32> = serde_json::from_value(node[key].clone()).unwrap_or_default();
            std::array::from_fn(|i| v.get(i).copied().unwrap_or(or[i]))
        };
        let (t, r) = (
            get("translation", [0.0; 4]),
            get("rotation", [0.0, 0.0, 0.0, 1.0]),
        );
        let s = get("scale", [1.0; 4]);
        Transform {
            translation: Vec3::from_slice(&t),
            rotation: Quat::from_array(r),
            scale: Vec3::from_slice(&s),
        }
    }

    /// Each mesh node's name and vertices, in the model's frame.
    /// Each mesh's node name, material name and triangles, corners in the
    /// model's frame in the order that makes their front face.
    fn triangles(json: &Value, bin: &[u8]) -> Vec<(String, String, Vec<[Vec3; 3]>)> {
        let at = |v: &Value| v.as_u64().unwrap_or(0) as usize;
        let data = |accessor: &Value| {
            let view = &json["bufferViews"][at(&accessor["bufferView"])];
            &bin[at(&view["byteOffset"]) + at(&accessor["byteOffset"])..]
        };
        let mut out = Vec::new();
        for node in json["nodes"].as_array().unwrap() {
            let Some(mesh) = node.get("mesh") else {
                continue;
            };
            let place = transform(node);
            for p in json["meshes"][at(mesh)]["primitives"].as_array().unwrap() {
                let positions = &json["accessors"][at(&p["attributes"]["POSITION"])];
                let f = |b: &[u8]| f32::from_le_bytes(b.try_into().unwrap());
                let corners: Vec<Vec3> = data(positions)
                    .chunks_exact(12)
                    .take(at(&positions["count"]))
                    .map(|v| place.transform_point(Vec3::new(f(&v[..4]), f(&v[4..8]), f(&v[8..]))))
                    .collect();
                let indices = &json["accessors"][at(&p["indices"])];
                let wide = indices["componentType"] == 5125;
                let index: Vec<usize> = data(indices)
                    .chunks_exact(if wide { 4 } else { 2 })
                    .take(at(&indices["count"]))
                    .map(|b| match b.len() {
                        4 => u32::from_le_bytes(b.try_into().unwrap()) as usize,
                        _ => usize::from(u16::from_le_bytes(b.try_into().unwrap())),
                    })
                    .collect();
                let tris = index
                    .chunks_exact(3)
                    .map(|t| [corners[t[0]], corners[t[1]], corners[t[2]]])
                    .collect();
                let material = json["materials"][at(&p["material"])]["name"].as_str();
                out.push((
                    node["name"].as_str().unwrap_or_default().to_string(),
                    material.unwrap_or_default().to_string(),
                    tris,
                ));
            }
        }
        out
    }

    #[test]
    fn every_model_has_what_the_game_reads() {
        for car in catalogue() {
            let id = &car.id;
            let (json, bin) = glb(id);
            let nodes = json["nodes"].as_array().unwrap();
            let top: Vec<&Value> = json["scenes"][0]["nodes"]
                .as_array()
                .unwrap()
                .iter()
                .map(|i| &nodes[i.as_u64().unwrap() as usize])
                .collect();
            let node = |name: &str| top.iter().copied().find(|n| n["name"] == name);
            let lamps =
                ["head", "tail", "brake", "turn_left", "turn_right"].map(|l| format!("lights_{l}"));
            let required = ["driver_eye", "head_room", "steering_wheel"]
                .into_iter()
                .chain(WHEELS)
                .chain(lamps.iter().map(String::as_str));
            for name in required {
                assert!(
                    node(name).is_some(),
                    "{id}: no {name} at the top of the scene"
                );
            }

            // The wheels where the simulation has them, turned only by the game.
            let spec = car.spec();
            let z = origin(&spec).z;
            for (i, name) in WHEELS.iter().enumerate() {
                let axle = if i < 2 { &spec.front } else { &spec.rear };
                let side = if i % 2 == 0 { -1.0 } else { 1.0 };
                let sim = DVec3::new(side * axle.half_track, axle.tire.radius, axle.z - z);
                let at = transform(node(name).unwrap());
                let off = at.translation.distance(sim.as_vec3());
                assert!(off < 0.01, "{id}: {name} {off} m from the simulation's");
                assert!(
                    at.rotation.angle_between(Quat::IDENTITY) < 1e-4,
                    "{id}: {name}"
                );
                assert!(at.scale.distance(Vec3::ONE) < 1e-4, "{id}: {name}");
            }

            // Glass is warmed up in two kinds, plain with the first car and
            // colored by vertex in `glass::sample`; another would freeze the
            // frame it is first drawn in.
            let materials = &json["materials"];
            let primitives = json["meshes"].as_array().unwrap().iter();
            for p in primitives.flat_map(|m| m["primitives"].as_array().unwrap()) {
                if materials[p["material"].as_u64().unwrap() as usize]["name"] != "glass" {
                    continue;
                }
                let has: Vec<&str> = p["attributes"]
                    .as_object()
                    .unwrap()
                    .keys()
                    .map(String::as_str)
                    .collect();
                assert!(
                    has == ["NORMAL", "POSITION"]
                        || has == ["COLOR_0", "NORMAL", "POSITION", "TEXCOORD_0"],
                    "{id}: glass with {has:?}"
                );
            }

            // The eye in a head room clear of every part of the car.
            let eye = transform(node("driver_eye").unwrap()).translation;
            let room = transform(node("head_room").unwrap());
            let (lo, hi) = (room.translation - room.scale, room.translation + room.scale);
            assert!(
                eye.cmpgt(lo).all() && eye.cmplt(hi).all(),
                "{id}: eye out of its room"
            );
            let meshes = triangles(&json, &bin);
            for (name, _, tris) in &meshes {
                for &v in tris.iter().flatten() {
                    let gap = (lo - v).max(v - hi).max(Vec3::ZERO).length();
                    assert!(
                        gap > 0.05,
                        "{id}: {name} at {v} is {gap} m from the head room"
                    );
                }
            }
            // Glass is drawn from outside on its front faces and from inside
            // on its back faces, so every pane must face away from the eye.
            let glass = meshes.iter().filter(|(_, material, _)| material == "glass");
            for [a, b, c] in glass.flat_map(|(_, _, tris)| tris) {
                let out = (b - a).cross(c - a).dot((a + b + c) / 3.0 - eye);
                assert!(out >= 0.0, "{id}: glass at {a} faces the driver");
            }

            for name in ["popup_left", "popup_right"] {
                let open = node(name).map(|p| p["extras"]["open_deg"].as_f64());
                assert!(
                    open.is_none_or(|o| o > Some(0.0)),
                    "{id}: {name} has no open_deg"
                );
            }
            for name in ["needle_tach", "needle_speed", "needle_boost"] {
                let Some(needle) = node(name) else { continue };
                let dial = &needle["extras"];
                assert!(dial["max"].as_f64() > dial["min"].as_f64(), "{id}: {name}");
                assert!(dial["sweep_deg"].as_f64() > Some(0.0), "{id}: {name}");
            }
            let materials: Vec<&str> = json["materials"]
                .as_array()
                .unwrap()
                .iter()
                .filter_map(|m| m["name"].as_str())
                .collect();
            for name in [
                "paint",
                "glass",
                "lamp_head",
                "lamp_tail",
                "lamp_brake",
                "lamp_turn",
            ] {
                assert!(materials.contains(&name), "{id}: no {name} material");
            }

            // Seen from outside, a window lets through at most 60% of the
            // cabin behind it, and the glass bonded in carries its black
            // band, a rear window its heater lines too.
            if car.fixture {
                continue;
            }
            let glass = json["materials"].as_array().unwrap().iter();
            let tint = glass
                .filter(|m| m["name"] == "glass")
                .map(|m| m["pbrMetallicRoughness"]["baseColorFactor"][3].as_f64())
                .next()
                .flatten()
                .unwrap_or(1.0);
            assert!(tint >= 0.4, "{id}: glass lets {} through", 1.0 - tint);
            assert!(materials.contains(&"frit"), "{id}: no band round its glass");
            let rear: f32 = meshes
                .iter()
                .filter(|(_, material, _)| material == "glass")
                .flat_map(|(_, _, tris)| tris)
                .map(|[a, b, c]| (b - a).cross(c - a))
                .filter(|n| n.z > 0.2 * n.length() && n.x.abs() < 0.3 * n.length())
                .map(|n| n.length() / 2.0)
                .sum();
            let lines = materials.contains(&"heater_line");
            assert_eq!(lines, rear > 0.4, "{id}: {rear} m² of rear glass");
        }
    }

    /// Stands in for the mirrors' camera, which each model brings.
    #[derive(Component)]
    struct View;

    /// Stands in for a system that finishes setting up each camera the frame
    /// after it appears, as the sky's does.
    fn set_up(added: Query<Entity, Added<View>>, mut commands: Commands) {
        for view in &added {
            commands.entity(view).insert(Name::new("set up"));
        }
    }

    /// Frames a model takes to load.
    #[derive(Resource)]
    struct Delay(u32);

    /// Readies each model `Delay` frames after it was asked for, in the
    /// schedule the scene spawner readies scenes in.
    fn load(
        mut commands: Commands,
        delay: Res<Delay>,
        loading: Query<Entity, With<Loading>>,
        mut waited: Local<bevy::platform::collections::HashMap<Entity, u32>>,
    ) {
        use bevy::world_serialization::{WorldAsset, WorldInstanceSpawner};
        for body in &loading {
            let frames = waited.entry(body).or_default();
            if *frames >= delay.0 {
                let instance_id =
                    WorldInstanceSpawner::default().spawn(Handle::<WorldAsset>::default());
                commands.trigger(WorldInstanceReady {
                    entity: body,
                    instance_id,
                });
            }
            *frames += 1;
        }
    }

    #[test]
    fn choices_made_while_a_model_loads_end_in_the_last_one_alone() {
        use bevy::{app::SpawnScene, ecs::schedule::ScheduleBuildSettings};
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<bevy::world_serialization::WorldAsset>()
            .init_asset::<StandardMaterial>()
            .init_asset::<Mesh>()
            .init_asset::<Image>()
            .init_resource::<mirrors::MirrorQuality>()
            .init_resource::<crate::world::lamps::Takes>()
            .insert_resource(Player::new(DVec3::ZERO, 0.0))
            .insert_resource(Delay(0))
            // The worst order the executor may take: a system that read the
            // world before the model's commands applied has its own applied after.
            .edit_schedule(Update, |s| {
                s.set_build_settings(ScheduleBuildSettings {
                    auto_insert_apply_deferred: false,
                    ..default()
                });
            })
            .add_systems(Update, (build, set_up.after(build)))
            .add_systems(SpawnScene, load)
            .add_observer(|ready: On<WorldInstanceReady>, mut commands: Commands| {
                commands.spawn((View, ChildOf(ready.entity)));
            });
        let cars: Vec<_> = catalogue().iter().filter(|e| !e.fixture).collect();
        let shown = |app: &mut App| {
            let mut bodies = app.world_mut().query::<(&Body, Has<Loading>)>();
            let world = app.world();
            let shown: Vec<_> = bodies.iter(world).filter(|(_, l)| !l).collect();
            assert_eq!(shown.len(), 1, "{} models drawn", shown.len());
            (shown[0].0.car, shown[0].0.paint)
        };
        app.update();
        // Each car and paint in turn, a choice every frame or every few,
        // with models that load at once or take a few frames.
        let mut last = ("", 0);
        for (k, delay) in [0, 1, 3, 0, 2, 1, 0, 4].into_iter().enumerate() {
            app.world_mut().resource_mut::<Delay>().0 = delay;
            for every in 1..4 {
                let entry = cars[(k + every) % cars.len()];
                let paint = every % entry.paints.len();
                let mut player = app.world_mut().resource_mut::<Player>();
                assert!(player.choose(&entry.id, paint));
                last = (entry.id.as_str(), paint);
                for _ in 0..every {
                    app.update();
                    shown(&mut app);
                }
            }
        }
        for _ in 0..5 {
            app.update();
        }
        assert_eq!(shown(&mut app), last);
        let world = app.world_mut();
        assert_eq!(world.query::<&Body>().iter(world).count(), 1);
        assert_eq!(world.query::<&View>().iter(world).count(), 1);
    }
}
