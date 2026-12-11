//! Signal heads: one per signalized approach, on a mast arm across the
//! intersection, lit from `Signal::light` at the current time.

use super::{Palette, Roads};
use bevy::{math::DVec3, prelude::*};
use pitstop_map::graph::{
    ConnId, Control, LaneId, Light, NodeId, RoadGraph, SegId, SignalId, Turn,
};

const POLE: f32 = 6.5;
const HEAD: f32 = 5.6;
const LAMP_SPACING: f32 = 0.38;

/// A head over the arriving lanes, on a pole at the far right corner.
pub struct Head {
    /// The foot of the pole, relative to the tile corner.
    pub base: Vec3,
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

/// Where a signalized approach's mast arm stands: its pole past the
/// intersection on the arriving drivers' right, its arm reaching left over
/// their lanes.
pub struct Mast {
    /// The foot of the pole.
    pub pole: DVec3,
    /// The way arriving drivers face, level, and their right.
    pub ahead: DVec3,
    pub right: DVec3,
    /// From the pole to over the lane nearest the centerline, m.
    pub reach: f64,
    /// That lane.
    pub lane: LaneId,
}

/// The mast arm for traffic arriving at `node` on `segment`, if it has a
/// lane that goes on.
pub fn mast(graph: &RoadGraph, node: NodeId, segment: SegId) -> Option<Mast> {
    let id = node;
    let node = &graph.nodes[id as usize];
    let segment = &graph.segments[segment as usize];
    let (arriving, end) = if segment.to == id {
        (
            &segment.lanes_fwd,
            segment.centerline[segment.centerline.len() - 1],
        )
    } else {
        (&segment.lanes_back, segment.centerline[0])
    };
    let lane = *arriving.first()?;
    let path = &graph.lanes[lane as usize].path;
    if graph.lanes[lane as usize].outgoing.is_empty() {
        return None;
    }
    let (last, before) = (path[path.len() - 1], path[path.len() - 2]);
    let ahead = (last - before).with_y(0.0).normalize();
    let right = DVec3::new(-ahead.z, 0.0, ahead.x);
    let across = 2.0 * (node.pos - end).dot(ahead);
    let pole =
        (end + ahead * across + right * (f64::from(segment.width) / 2.0 + 1.0)).with_y(node.pos.y);
    Some(Mast {
        pole,
        ahead,
        right,
        reach: (pole - (last + ahead * across)).dot(right),
        lane,
    })
}

pub fn heads(graph: &RoadGraph, nodes: &[NodeId], corner: DVec3) -> Vec<Head> {
    let mut heads = Vec::new();
    for &id in nodes {
        let node = &graph.nodes[id as usize];
        let Control::Signal(signal) = node.control else {
            continue;
        };
        for &s in &node.segments {
            let Some(mast) = mast(graph, id, s) else {
                continue;
            };
            let lane = &graph.lanes[mast.lane as usize];
            let Some(conn) = lane
                .outgoing
                .iter()
                .find(|&&c| graph.connections[c as usize].turn == Turn::Straight)
                .or(lane.outgoing.first())
            else {
                continue;
            };
            heads.push(Head {
                base: (mast.pole - corner).as_vec3(),
                toward: -mast.ahead.as_vec3(),
                reach: mast.reach as f32,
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
pub fn light(
    clock: Res<crate::clock::WorldClock>,
    roads: Res<Roads>,
    palette: Res<Palette>,
    mut lamps: Query<(&Lamp, &mut MeshMaterial3d<StandardMaterial>)>,
) {
    let t = clock.0;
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
