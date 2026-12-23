//! Signal heads: one per signalized approach, on a mast arm across the
//! intersection, lit from `Signal::light` at the current time. Each head
//! hangs in a backplate with a yellow border, its unlit lenses tinted
//! glass in round doors under tunnel visors; the pole stands on a footing
//! and carries a walk signal. One lens per head shows the lit color, where
//! that lamp is, and casts no shadow. All of it is drawn as far as the
//! quality level says (see `props::Band`), not to the edge of the loaded
//! tiles.

use super::decks::Decks;
use super::furniture::{block, join};
use super::props::Band;
use super::sky::Graphics;
use super::thin::{self, Thins};
use super::trees::paint_mesh;
use super::{Palette, Roads};
use crate::ground::SIGNAL_POLE;
use bevy::{
    light::NotShadowCaster,
    math::{DVec2, DVec3},
    prelude::*,
};
use pitstop_map::graph::{
    ConnId, Control, LaneId, Light, NodeId, RoadGraph, SegId, SignalId, Turn,
};
use pitstop_map::street;

const POLE: f32 = 6.5;
const HEAD: f32 = 5.6;
const LAMP_SPACING: f32 = 0.38;
/// How far in front of the head's middle the dark lenses sit, and the lit
/// one, just over them.
const LENS: f32 = 0.15;
const LIT: f32 = 0.16;
/// A pole stands this far behind the curb, at least this far from the
/// middle of a turning car's path.
const BEHIND_CURB: f64 = 0.6;
const TURNING: f64 = 2.5;
/// The farthest a pole stands past the edge of its road, to keep out of the
/// lanes of another, m.
const FARTHER: u32 = 12;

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

/// A signal's pole, arm or head.
#[derive(Component)]
pub struct Post;

/// The lit lens of a head: which signal and connection it shows, and where
/// its middle lamp is.
#[derive(Component)]
pub struct Lamp {
    signal: SignalId,
    conn: ConnId,
    middle: Vec3,
}

/// Where the lamp of each color sits, up from the middle one, m.
fn lamp_height(color: Light) -> f32 {
    match color {
        Light::Red => LAMP_SPACING,
        Light::Yellow => 0.0,
        Light::Green => -LAMP_SPACING,
    }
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

impl Mast {
    /// Whether it would stand up through one of `decks`.
    pub fn pierces(&self, decks: &Decks) -> bool {
        decks.pierced(self.pole, SIGNAL_POLE.1)
    }
}

/// The mast arm for traffic arriving at `node` on `segment`, if it has a
/// lane that goes on. It keeps out of the lanes `decks` knows.
pub fn mast(graph: &RoadGraph, node: NodeId, segment: SegId, decks: &Decks) -> Option<Mast> {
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
    // On the walk round the corner past the intersection on the drivers'
    // right, as the street rule lays the curbs, a little behind the curb and
    // clear of the roads there and of cars turning.
    let flat = |p: DVec3| DVec2::new(p.x, p.z);
    let near = |p: DVec2, line: &[DVec3]| {
        line.windows(2)
            .map(|w| {
                let (a, b) = (flat(w[0]), flat(w[1]));
                let t = ((p - a).dot(b - a) / (b - a).length_squared().max(1e-9)).clamp(0.0, 1.0);
                p.distance(a + (b - a) * t)
            })
            .fold(f64::INFINITY, f64::min)
    };
    let turns: Vec<&[DVec3]> = node
        .segments
        .iter()
        .map(|&s| &graph.segments[s as usize])
        .flat_map(|s| s.lanes_fwd.iter().chain(&s.lanes_back))
        .flat_map(|&l| &graph.lanes[l as usize].outgoing)
        .map(|&c| &graph.connections[c as usize])
        .filter(|c| c.node == id)
        .map(|c| c.path.as_slice())
        .collect();
    let clear = |p: DVec2| {
        node.segments.iter().all(|&s| {
            let s = &graph.segments[s as usize];
            near(p, &s.centerline) > f64::from(s.width) / 2.0 + BEHIND_CURB / 2.0
        }) && turns.iter().all(|path| near(p, path) > TURNING)
    };
    let corner = ahead + right;
    let mut best: Option<(f64, DVec3)> = None;
    for (curb, width) in street::corners(graph, id, &graph.walks()) {
        let Some(stations) = street::stations(&curb) else {
            continue;
        };
        for (p, out) in stations {
            let foot = p + out * BEHIND_CURB.min(width / 2.0);
            let past = foot - end;
            let score = (foot - node.pos).with_y(0.0).dot(corner);
            let ahead_right = past.dot(ahead) > 0.0 && past.dot(right) > 0.0;
            let open = || clear(flat(foot)) && !decks.in_lane(foot, SIGNAL_POLE.0, SIGNAL_POLE.1);
            if ahead_right && best.is_none_or(|b| score > b.0) && open() {
                best = Some((score, foot));
            }
        }
    }
    // Where no walk turns that corner, just past the road's edge, or the least
    // way off to the right, ahead or back where another road runs there.
    let across = 2.0 * (node.pos - end).dot(ahead);
    let edge = end + ahead * across + right * (f64::from(segment.width) / 2.0 + 1.0);
    let ways = [right, right + ahead, right - ahead, ahead];
    let out = (0..=FARTHER).flat_map(|m| ways.map(|way| edge + way * f64::from(m)));
    let mut out = out.filter(|&p| !decks.in_lane(p, SIGNAL_POLE.0, SIGNAL_POLE.1));
    let pole = best.map(|b| b.1).or_else(|| out.next()).unwrap_or(edge);
    Some(Mast {
        pole,
        ahead,
        right,
        reach: (pole - last).dot(right),
        lane,
    })
}

pub fn heads(graph: &RoadGraph, nodes: &[NodeId], corner: DVec3) -> Vec<Head> {
    let decks = Decks::around(graph, nodes);
    let mut heads = Vec::new();
    for &id in nodes {
        let node = &graph.nodes[id as usize];
        let Control::Signal(signal) = node.control else {
            continue;
        };
        for &s in &node.segments {
            let Some(mast) = mast(graph, id, s, &decks).filter(|m| !m.pierces(&decks)) else {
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
    let (lens, off) = (palette.sphere.clone(), palette.lamp_off.clone());
    commands.queue(move |world: &mut World| {
        let kit = SignalKit::get(world);
        let q = world.resource::<Graphics>().0;
        for head in heads {
            let turn = Quat::from_rotation_y(head.toward.x.atan2(head.toward.z));
            // The turned +X runs along the arm, from the head to the pole.
            let along = turn * Vec3::X;
            let face = head.base + Vec3::Y * HEAD - along * head.reach;
            let at_pole = Transform::from_translation(head.base).with_rotation(turn);
            for (mesh, transform) in [
                (&kit.mast, at_pole),
                (
                    &kit.arm,
                    at_pole.with_scale(Vec3::new(head.reach, 1.0, 1.0)),
                ),
                (
                    &kit.head,
                    Transform::from_translation(face).with_rotation(turn),
                ),
            ] {
                world.spawn((
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(kit.painted.clone()),
                    transform,
                    Band::Signal,
                    Band::Signal.range(q),
                    ChildOf(root),
                    Post,
                ));
            }
            // The lit lens, flat toward the drivers, over the dark one;
            // `light` moves it to the color shown.
            let middle = face + head.toward * LIT;
            world.spawn((
                Mesh3d(lens.clone()),
                MeshMaterial3d(off.clone()),
                Transform::from_translation(middle)
                    .with_rotation(turn)
                    .with_scale(Vec3::new(0.27, 0.27, 0.1)),
                Band::Signal,
                Band::Signal.range(q),
                NotShadowCaster,
                ChildOf(root),
                Lamp {
                    signal: head.signal,
                    conn: head.conn,
                    middle,
                },
            ));
        }
    });
}

/// The meshes signals share, colored by vertex, made on first use.
#[derive(Resource, Clone)]
struct SignalKit {
    /// The pole on its footing, with a walk signal facing across the road.
    mast: Handle<Mesh>,
    /// The mast arm, a meter long along −x from the pole, stretched.
    arm: Handle<Mesh>,
    /// The housing with a tunnel visor round each lamp, on a backplate
    /// with a yellow border.
    head: Handle<Mesh>,
    painted: Handle<StandardMaterial>,
}

impl SignalKit {
    fn get(world: &mut World) -> SignalKit {
        if let Some(kit) = world.get_resource::<SignalKit>() {
            return kit.clone();
        }
        let mut meshes = world.resource_mut::<Assets<Mesh>>();
        let (mast, arm, head) = (
            meshes.add(pole_model()),
            meshes.add(arm_model()),
            meshes.add(head_model()),
        );
        let painted = world
            .resource_mut::<Assets<StandardMaterial>>()
            .add(StandardMaterial {
                base_color: Color::WHITE,
                perceptual_roughness: 0.55,
                reflectance: 0.35,
                ..default()
            });
        let mut thins = world.get_resource_or_init::<Thins>();
        thins.add([&painted], thin::POST);
        let kit = SignalKit {
            mast,
            arm,
            head,
            painted,
        };
        world.insert_resource(kit.clone());
        kit
    }
}

const GALVANIZED: [f32; 3] = [0.36, 0.37, 0.38];
const BLACK: [f32; 3] = [0.06, 0.06, 0.06];

fn pole_model() -> Mesh {
    let pole = ConicalFrustum {
        radius_bottom: 0.16,
        radius_top: 0.11,
        height: POLE,
    }
    .mesh()
    .resolution(8)
    .build()
    .translated_by(Vec3::Y * POLE / 2.0);
    join(vec![
        paint_mesh(pole, |_| {
            Color::srgb(GALVANIZED[0], GALVANIZED[1], GALVANIZED[2])
        }),
        block(
            Vec3::new(0.5, 0.25, 0.5),
            Vec3::Y * 0.12,
            [0.55, 0.55, 0.53],
        ),
        block(Vec3::new(0.24, 0.12, 0.24), Vec3::Y * POLE, GALVANIZED),
        // The walk signal, facing people across the road the arm spans,
        // its hand lit orange.
        block(
            Vec3::new(0.24, 0.4, 0.38),
            Vec3::new(-0.27, 2.9, 0.0),
            BLACK,
        ),
        block(
            Vec3::new(0.02, 0.24, 0.24),
            Vec3::new(-0.4, 2.9, 0.0),
            [0.9, 0.45, 0.1],
        ),
    ])
}

fn arm_model() -> Mesh {
    // Thick at the pole, thin at the tip, at the height it leaves the pole.
    let mesh = ConicalFrustum {
        radius_bottom: 0.1,
        radius_top: 0.055,
        height: 1.0,
    }
    .mesh()
    .resolution(6)
    .build()
    .rotated_by(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2))
    .translated_by(Vec3::new(-0.5, POLE - 0.2, 0.0));
    paint_mesh(mesh, |_| {
        Color::srgb(GALVANIZED[0], GALVANIZED[1], GALVANIZED[2])
    })
}

fn head_model() -> Mesh {
    let mut parts = vec![
        block(Vec3::new(0.42, 1.18, 0.28), Vec3::ZERO, BLACK),
        block(Vec3::new(0.76, 1.5, 0.03), Vec3::Z * -0.15, BLACK),
        block(
            Vec3::new(0.84, 1.58, 0.02),
            Vec3::Z * -0.17,
            [0.86, 0.7, 0.1],
        ),
    ];
    // Unlit lenses are tinted glass, red over yellow over green, each in a
    // round door under a tunnel visor open below.
    let tints = [[0.2, 0.03, 0.03], [0.22, 0.15, 0.03], [0.03, 0.14, 0.1]];
    for (k, tint) in tints.into_iter().enumerate() {
        let y = LAMP_SPACING * (1.0 - k as f32);
        let door = Cylinder::new(0.175, 0.02)
            .mesh()
            .resolution(16)
            .build()
            .rotated_by(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
            .translated_by(Vec3::new(0.0, y, 0.145));
        parts.push(paint_mesh(door, |_| Color::srgb(0.11, 0.11, 0.11)));
        // The dark lens, which the lit one covers.
        let lens = Sphere::new(0.5)
            .mesh()
            .uv(12, 8)
            .scaled_by(Vec3::new(0.27, 0.27, 0.1))
            .translated_by(Vec3::new(0.0, y, LENS));
        parts.push(paint_mesh(lens, |_| Color::srgb(tint[0], tint[1], tint[2])));
        parts.push(visor(Vec3::new(0.0, y, 0.15)));
    }
    join(parts)
}

/// A tunnel visor round a lens whose middle is `at`, reaching toward +z: a
/// tube 0.25 m long, its lowest quarter cut away, black outside and in.
fn visor(at: Vec3) -> Mesh {
    const SIDES: usize = 12;
    let (r, long) = (0.165f32, 0.25f32);
    let (mut positions, mut normals, mut indices) = (Vec::new(), Vec::new(), Vec::new());
    // From below on the right, over the top, to below on the left.
    let open = 0.25 * std::f32::consts::PI;
    for side in [1.0f32, -1.0] {
        let first = positions.len() as u32;
        for k in 0..=SIDES {
            let a = -0.5 * std::f32::consts::PI
                + open
                + (std::f32::consts::TAU - 2.0 * open) * k as f32 / SIDES as f32;
            let out = Vec3::new(a.cos(), a.sin(), 0.0);
            for z in [0.0, long] {
                positions.push((at + out * r + Vec3::Z * z).to_array());
                normals.push((out * side).to_array());
            }
        }
        for k in 0..SIDES as u32 {
            let (a, b) = (first + 2 * k, first + 2 * k + 2);
            let quad = if side > 0.0 {
                [a, b, b + 1, a, b + 1, a + 1]
            } else {
                [a, b + 1, b, a, a + 1, b + 1]
            };
            indices.extend(quad);
        }
    }
    let n = positions.len();
    let mesh = Mesh::new(
        bevy::mesh::PrimitiveTopology::TriangleList,
        bevy::asset::RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0f32; 2]; n])
    .with_inserted_indices(bevy::mesh::Indices::U32(indices));
    paint_mesh(mesh, |_| Color::srgb(BLACK[0], BLACK[1], BLACK[2]))
}

/// Puts each head's lit lens on the lamp its signal shows now, in its color.
pub fn light(
    clock: Res<crate::clock::WorldClock>,
    roads: Res<Roads>,
    palette: Res<Palette>,
    mut lamps: Query<(&Lamp, &mut MeshMaterial3d<StandardMaterial>, &mut Transform)>,
) {
    let t = clock.0;
    for (lamp, mut material, mut at) in &mut lamps {
        let color = roads.0.signals[lamp.signal as usize].light(lamp.conn, t);
        let wanted = &palette.lamp_on[match color {
            Light::Red => 0,
            Light::Yellow => 1,
            Light::Green => 2,
        }];
        if material.0 != *wanted {
            material.0 = wanted.clone();
            at.translation = lamp.middle + Vec3::Y * lamp_height(color);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use pitstop_map::fixtures::shaped_city;

    #[test]
    fn poles_stand_on_the_walk_with_arms_over_their_lanes() {
        let graph = shaped_city(2);
        let flat = |p: DVec3| DVec2::new(p.x, p.z);
        let mut masts = 0;
        let decks = Decks::between(&graph, DVec2::NEG_INFINITY, DVec2::INFINITY);
        for (id, node) in graph.nodes.iter().enumerate() {
            if !matches!(node.control, Control::Signal(_)) {
                continue;
            }
            for &s in &node.segments {
                let Some(m) = mast(&graph, id as NodeId, s, &decks) else {
                    continue;
                };
                masts += 1;
                let p = flat(m.pole);
                // Off every road, behind its curb.
                for segment in &graph.segments {
                    let d = segment
                        .centerline
                        .windows(2)
                        .map(|w| {
                            let (a, b) = (flat(w[0]), flat(w[1]));
                            let t = ((p - a).dot(b - a) / (b - a).length_squared()).clamp(0.0, 1.0);
                            p.distance(a + (b - a) * t)
                        })
                        .fold(f64::INFINITY, f64::min);
                    let half = f64::from(segment.width) / 2.0;
                    assert!(d > half + 0.3, "pole {p} {d:.2} m from a road");
                }
                // Past the intersection on the drivers' right, the arm
                // reaching left out over their lane.
                let lane = &graph.lanes[m.lane as usize].path;
                let end = lane[lane.len() - 1];
                assert!((m.pole - end).dot(m.ahead) > 0.0 && m.reach > 0.0, "{p}");
                let head = m.pole - m.right * m.reach;
                assert!((head - end).dot(m.right).abs() < 0.01);
            }
        }
        assert_eq!(masts, 4);
    }
}
