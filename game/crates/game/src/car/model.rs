//! The car's model, `assets/cars/coupe90/coupe90.glb` (built by the Blender
//! scripts beside it), placed from the telemetry: the body from the car's
//! pose, and the wheels where the suspension holds them, steered and turning.

use super::{cockpit, lights, mirrors, paint, Player};
use crate::origin::WorldPos;
use bevy::{math::DVec3, prelude::*, world_serialization::WorldInstanceReady};
use pitstop_vehicle::CarSpec;

pub const PATH: &str = "cars/coupe90/coupe90.glb";
/// The model's `driver_eye` node: x right, y up, z back from its origin.
pub const EYE: Vec3 = Vec3::new(-0.37, 1.07, 0.7);
/// The box the eye can move in, corners in the model's frame: at least 5 cm
/// clear of the seats, roof lining and glass.
pub const HEAD_ROOM: [Vec3; 2] = [Vec3::new(-0.52, 1.0, 0.45), Vec3::new(0.25, 1.13, 0.82)];
/// Wheel nodes in the telemetry's order.
const WHEELS: [&str; 4] = ["wheel_fl", "wheel_fr", "wheel_rl", "wheel_rr"];

/// The model's root, on the ground under the middle of the wheelbase.
#[derive(Component)]
pub struct Body;

#[derive(Component)]
pub struct Wheel(usize);

/// The model's origin in the car's frame, where the telemetry's origin is
/// under the center of mass.
pub fn origin(spec: &CarSpec) -> DVec3 {
    DVec3::Z * (spec.front.z + spec.rear.z) / 2.0
}

pub fn spawn(mut commands: Commands, assets: Res<AssetServer>, player: Res<Player>) {
    commands
        .spawn((
            Body,
            WorldPos(player.now.pos),
            WorldAssetRoot(assets.load(GltfAssetLabel::Scene(0).from_asset(PATH))),
        ))
        .observe(tag)
        .observe(cockpit::tag)
        .observe(lights::tag)
        .observe(paint::tag)
        .observe(mirrors::fit);
}

fn tag(
    ready: On<WorldInstanceReady>,
    children: Query<&Children>,
    names: Query<&Name>,
    mut commands: Commands,
) {
    for node in children.iter_descendants(ready.entity) {
        let wheel = names
            .get(node)
            .ok()
            .and_then(|n| WHEELS.iter().position(|w| n.as_str() == *w));
        if let Some(i) = wheel {
            commands.entity(node).insert(Wheel(i));
        }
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
pub(super) mod tests {
    use super::*;
    use pitstop_vehicle::coupe90;

    /// The model file's JSON chunk and binary chunk.
    fn glb() -> (serde_json::Value, Vec<u8>) {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets/");
        let glb = std::fs::read(format!("{path}{PATH}")).unwrap();
        let len = u32::from_le_bytes(glb[12..16].try_into().unwrap()) as usize;
        let json = serde_json::from_slice(&glb[20..20 + len]).unwrap();
        (json, glb[28 + len..].to_vec())
    }

    pub fn nodes() -> Vec<serde_json::Value> {
        glb().0["nodes"].as_array().unwrap().clone()
    }

    /// The vertices of a mesh, in its node's frame.
    fn vertices(name: &str) -> Vec<Vec3> {
        let (json, bin) = glb();
        let meshes = json["meshes"].as_array().unwrap();
        let mesh = meshes.iter().find(|m| m["name"] == name).unwrap();
        let at = |v: &serde_json::Value| v.as_u64().unwrap_or(0) as usize;
        let mut out = Vec::new();
        for p in mesh["primitives"].as_array().unwrap() {
            let accessor = &json["accessors"][at(&p["attributes"]["POSITION"])];
            let view = &json["bufferViews"][at(&accessor["bufferView"])];
            let start = at(&view["byteOffset"]) + at(&accessor["byteOffset"]);
            for v in bin[start..].chunks_exact(12).take(at(&accessor["count"])) {
                let f = |k: usize| f32::from_le_bytes(v[k * 4..k * 4 + 4].try_into().unwrap());
                out.push(Vec3::new(f(0), f(1), f(2)));
            }
        }
        out
    }

    pub fn translation(nodes: &[serde_json::Value], name: &str) -> Vec3 {
        let node = nodes.iter().find(|n| n["name"] == name);
        let t = &node.unwrap_or_else(|| panic!("no node {name}"))["translation"];
        serde_json::from_value::<[f32; 3]>(t.clone()).map_or(Vec3::ZERO, Vec3::from)
    }

    #[test]
    fn model_matches_the_simulation() {
        let nodes = nodes();
        assert!(translation(&nodes, "driver_eye").distance(EYE) < 1e-4);
        let spec = coupe90();
        let z = origin(&spec).z;
        for (i, name) in WHEELS.iter().enumerate() {
            let axle = if i < 2 { &spec.front } else { &spec.rear };
            let side = if i % 2 == 0 { -1.0 } else { 1.0 };
            let sim = Vec3::new((side * axle.half_track) as f32, 0.0, (axle.z - z) as f32);
            let at = translation(&nodes, name).with_y(0.0);
            assert!(
                at.distance(sim) < 0.01,
                "{name} at {at}, simulated at {sim}"
            );
        }
    }

    #[test]
    fn head_room_is_clear_of_the_cabin() {
        let [lo, hi] = HEAD_ROOM;
        assert!(EYE.cmpge(lo).all() && EYE.cmple(hi).all());
        for name in ["interior", "glass"] {
            for v in vertices(name) {
                let gap = (lo - v).max(v - hi).max(Vec3::ZERO).length();
                assert!(gap > 0.05, "{name} at {v} is {gap} m from the head room");
            }
        }
    }
}
