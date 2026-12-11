//! Signal heads: one per signalized approach, on a mast arm across the
//! intersection, lit from `Signal::light` at the current time.

use super::{Palette, Roads};
use bevy::{math::DVec3, prelude::*};
use pitstop_map::graph::{ConnId, Control, Light, NodeId, RoadGraph, SignalId, Turn};

const POLE: f32 = 6.5;
const HEAD: f32 = 5.6;
const LAMP_SPACING: f32 = 0.38;

/// A head over the arriving lanes, on a pole at the far right corner.
pub struct Head {
    /// The foot of the pole, relative to the tile corner.
    base: Vec3,
    /// From the head toward the drivers it faces.
    toward: Vec3,
    /// Length of the mast arm, out to the left of the pole as drivers see it.
    reach: f32,
    signal: SignalId,
    conn: ConnId,
}

/// Which signal and connection a lamp shows, and its color when lit.
#[derive(Component)]
pub struct Lamp {
    signal: SignalId,
    conn: ConnId,
    color: Light,
}

pub fn heads(graph: &RoadGraph, nodes: &[NodeId], corner: DVec3) -> Vec<Head> {
    let mut heads = Vec::new();
    for &id in nodes {
        let node = &graph.nodes[id as usize];
        let Control::Signal(signal) = node.control else {
            continue;
        };
        for &s in &node.segments {
            let segment = &graph.segments[s as usize];
            let (arriving, end) = if segment.to == id {
                (
                    &segment.lanes_fwd,
                    segment.centerline[segment.centerline.len() - 1],
                )
            } else {
                (&segment.lanes_back, segment.centerline[0])
            };
            let Some(&lane) = arriving.first() else {
                continue;
            };
            let lane = &graph.lanes[lane as usize];
            let Some(conn) = lane
                .outgoing
                .iter()
                .find(|&&c| graph.connections[c as usize].turn == Turn::Straight)
                .or(lane.outgoing.first())
            else {
                continue;
            };
            let (last, before) = (
                lane.path[lane.path.len() - 1],
                lane.path[lane.path.len() - 2],
            );
            let ahead = (last - before).with_y(0.0).normalize();
            let right = DVec3::new(-ahead.z, 0.0, ahead.x);
            let across = 2.0 * (node.pos - end).dot(ahead);
            let base = (end + ahead * across + right * (f64::from(segment.width) / 2.0 + 1.0))
                .with_y(node.pos.y);
            heads.push(Head {
                base: (base - corner).as_vec3(),
                toward: -ahead.as_vec3(),
                reach: (base - (last + ahead * across)).dot(right) as f32,
                signal,
                conn: *conn,
            });
        }
    }
    heads
}

pub fn spawn(heads: Vec<Head>, commands: &mut Commands, root: Entity, palette: &Palette) {
    for head in heads {
        let turn = Quat::from_rotation_y(head.toward.x.atan2(head.toward.z));
        // The turned +X runs along the arm, from the head to the pole.
        let along = turn * Vec3::X;
        let face = head.base + Vec3::Y * HEAD - along * head.reach;
        let mut part =
            |mesh: &Handle<Mesh>, material: &Handle<StandardMaterial>, transform: Transform| {
                commands
                    .spawn((
                        Mesh3d(mesh.clone()),
                        MeshMaterial3d(material.clone()),
                        transform,
                        ChildOf(root),
                    ))
                    .id()
            };
        part(
            &palette.cylinder,
            &palette.metal,
            Transform::from_translation(head.base + Vec3::Y * POLE / 2.0)
                .with_scale(Vec3::new(0.25, POLE, 0.25)),
        );
        part(
            &palette.cube,
            &palette.metal,
            Transform::from_translation(
                head.base + Vec3::Y * (POLE - 0.2) - along * head.reach / 2.0,
            )
            .with_rotation(turn)
            .with_scale(Vec3::new(head.reach + 0.2, 0.15, 0.15)),
        );
        part(
            &palette.cube,
            &palette.housing,
            Transform::from_translation(face)
                .with_rotation(turn)
                .with_scale(Vec3::new(0.45, 1.2, 0.3)),
        );
        let lamps: Vec<(Entity, Light)> = [Light::Red, Light::Yellow, Light::Green]
            .into_iter()
            .enumerate()
            .map(|(k, color)| {
                let at = face + head.toward * 0.16 + Vec3::Y * LAMP_SPACING * (1.0 - k as f32);
                let transform = Transform::from_translation(at).with_scale(Vec3::splat(0.26));
                (part(&palette.sphere, &palette.lamp_off, transform), color)
            })
            .collect();
        for (lamp, color) in lamps {
            commands.entity(lamp).insert(Lamp {
                signal: head.signal,
                conn: head.conn,
                color,
            });
        }
    }
}

/// Lights each lamp whose color its signal shows now.
// shortcut: lit by the app clock, not a shared world clock; switch when traffic is drawn so both read one time.
pub fn light(
    time: Res<Time>,
    roads: Res<Roads>,
    palette: Res<Palette>,
    mut lamps: Query<(&Lamp, &mut MeshMaterial3d<StandardMaterial>)>,
) {
    let t = time.elapsed_secs_f64();
    for (lamp, mut material) in &mut lamps {
        let on = roads.0.signals[lamp.signal as usize].light(lamp.conn, t) == lamp.color;
        let wanted = match (on, lamp.color) {
            (false, _) => &palette.lamp_off,
            (true, Light::Red) => &palette.lamp_on[0],
            (true, Light::Yellow) => &palette.lamp_on[1],
            (true, Light::Green) => &palette.lamp_on[2],
        };
        if material.0 != *wanted {
            material.0 = wanted.clone();
        }
    }
}
