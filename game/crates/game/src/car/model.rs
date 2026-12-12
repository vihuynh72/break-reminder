//! The car's model, `assets/cars/<id>/<id>.glb` (built by the Blender
//! scripts beside it, see `assets/cars/README.md`), placed from the
//! telemetry: the body from the car's pose, and the wheels where the
//! suspension holds them, steered and turning. It is built again when the
//! player chooses another car or paint.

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

#[derive(Component)]
pub struct Wheel(usize);

/// The model's origin in the car's frame, where the telemetry's origin is
/// under the center of mass.
pub fn origin(spec: &CarSpec) -> DVec3 {
    DVec3::Z * (spec.front.z + spec.rear.z) / 2.0
}

/// Builds the model of the player's car, and builds it again, saving the
/// choice, once the car or its paint changes.
pub fn build(
    mut commands: Commands,
    assets: Res<AssetServer>,
    player: Res<Player>,
    body: Option<Single<(Entity, &Body)>>,
) {
    let (car, paint) = (player.entry.id.as_str(), player.paint);
    if let Some((old, shown)) = body.as_deref() {
        if (shown.car, shown.paint) == (car, paint) {
            return;
        }
        commands.entity(*old).despawn();
        crate::save::store(&player);
    }
    commands
        .spawn((
            Body { car, paint },
            WorldPos(player.now.pos),
            WorldAssetRoot(assets.load(GltfAssetLabel::Scene(0).from_asset(path(car)))),
        ))
        .observe(tag)
        .observe(cockpit::tag)
        .observe(lights::tag)
        .observe(lights::popups)
        .observe(paint::tag)
        .observe(glass::tag)
        .observe(mirrors::fit);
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
    mut body: Single<(&mut WorldPos, &mut Transform), With<Body>>,
    mut wheels: Query<(&Wheel, &mut Transform), Without<Body>>,
) {
    let a = time.overstep_fraction_f64();
    let (pos, rot) = player.pose(a);
    let at = pos + rot * origin(&player.spec);
    body.0 .0 = at;
    body.1.rotation = rot.as_quat();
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
}
