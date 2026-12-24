//! Signal heads, lit from `Signal::light` at the current time. Each
//! signalized approach has a mast arm across the intersection with a head
//! over its lanes for each light they go by, and one more on the pole (see
//! `stand`). A head hangs in a backplate with a yellow border, its unlit
//! lenses tinted glass in round doors under tunnel visors; the pole stands
//! on a footing and carries a walk signal. One lens per head shows the lit
//! color, where that lamp is, and casts no shadow. All of it is drawn as far
//! as the quality level says (see `props::Band`), not to the edge of the
//! loaded tiles.

#[cfg(test)]
mod seen;
mod stand;

use super::decks::Decks;
use super::furniture::{block, join};
use super::props::Band;
use super::sky::Graphics;
use super::thin::{self, Thins};
use super::trees::paint_mesh;
use super::Roads;
use crate::clock::Daytime;
use crate::ground::SIGNAL_POLE;
use crate::origin::OriginFocus;
use bevy::{light::NotShadowCaster, math::DVec3, prelude::*};
use pitstop_map::graph::{ConnId, Control, Light, NodeId, RoadGraph, SignalId, Turn};
pub use stand::{mast, Face, Mast};

const POLE: f32 = SIGNAL_POLE.1 as f32;
const LAMP_SPACING: f32 = 0.38;
/// How far in front of the head's middle the dark lenses sit, and the lit
/// one, just over them.
const LENS: f32 = 0.15;
const LIT: f32 = 0.16;
/// A lit lens is this wide, m. From this far off on it grows with the
/// distance, as bright things do to the eye, to so many times its size.
const WIDE: f32 = 0.29;
const GROWS: f32 = 40.0;
const GROWN: f32 = 3.0;
/// The light of a red, a yellow and a green lens by day, and the share of it
/// after dark, when the camera takes in over three times as much: brighter
/// than this they pale to orange and white.
const LIGHTS: [[f32; 3]; 3] = [[1.9, 0.0, 0.0], [1.7, 0.6, 0.0], [0.0, 0.85, 0.2]];
const AT_NIGHT: f32 = 0.3;

/// The heads of one approach, on a pole at the far right corner.
pub struct Head {
    /// The foot of the pole, relative to the tile corner, and its height.
    pub base: Vec3,
    pub height: f64,
    /// From the heads toward the drivers they face.
    toward: Vec3,
    /// Length of the mast arm, out to the left of the pole as drivers see
    /// it, or 0 for none.
    reach: f32,
    signal: SignalId,
    faces: Vec<Face>,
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
    /// How many times its size it is drawn.
    grown: f32,
}

/// Where the lamp of each color sits, up from the middle one, m.
fn lamp_height(color: Light) -> f32 {
    match color {
        Light::Red => LAMP_SPACING,
        Light::Yellow => 0.0,
        Light::Green => -LAMP_SPACING,
    }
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
            let over = mast.faces.iter().any(Face::over);
            heads.push(Head {
                base: (mast.pole - corner).as_vec3(),
                height: mast.height,
                toward: -mast.ahead.as_vec3(),
                reach: if over { mast.reach as f32 } else { 0.0 },
                signal,
                faces: mast.faces,
            });
        }
    }
    heads
}

pub fn spawn(heads: Vec<Head>, commands: &mut Commands, root: Entity) {
    commands.queue(move |world: &mut World| {
        let kit = SignalKit::get(world);
        let q = world.resource::<Graphics>().0;
        for head in heads {
            let turn = Quat::from_rotation_y(head.toward.x.atan2(head.toward.z));
            // The turned +X runs along the arm, from the heads to the pole.
            let along = turn * Vec3::X;
            let at_pole = Transform::from_translation(head.base).with_rotation(turn);
            let tall = head.height == SIGNAL_POLE.1;
            let mut parts = vec![(if tall { &kit.mast } else { &kit.short }, at_pole)];
            if head.reach > 0.0 {
                let arm = at_pole.with_scale(Vec3::new(head.reach, 1.0, 1.0));
                parts.push((&kit.arm, arm));
            }
            let hung = |f: &Face| head.base + Vec3::Y * f.up as f32 - along * f.out as f32;
            for face in &head.faces {
                let at = Transform::from_translation(hung(face)).with_rotation(turn);
                parts.push((&kit.head, at));
            }
            for (mesh, transform) in parts {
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
            for face in &head.faces {
                // The lit lens, flat toward the drivers, over the dark one;
                // `light` moves it to the color shown.
                let middle = hung(face) + head.toward * LIT;
                let lens = match face.arrow {
                    None => &kit.ball,
                    Some(Turn::Right) => &kit.arrows[1],
                    Some(_) => &kit.arrows[0],
                };
                world.spawn((
                    Mesh3d(lens.clone()),
                    MeshMaterial3d(kit.dark.clone()),
                    Transform::from_translation(middle)
                        .with_rotation(turn)
                        .with_scale(Vec3::new(WIDE, WIDE, 0.1)),
                    Band::Signal,
                    Band::Signal.range(q),
                    NotShadowCaster,
                    ChildOf(root),
                    Lamp {
                        signal: head.signal,
                        conn: face.conn,
                        middle,
                        grown: 1.0,
                    },
                ));
            }
        }
    });
}

/// The meshes signals share, colored by vertex, made on first use.
#[derive(Resource, Clone)]
pub struct SignalKit {
    /// The pole on its footing, with a walk signal facing across the road,
    /// and a short one without, for under a bridge.
    mast: Handle<Mesh>,
    short: Handle<Mesh>,
    /// The mast arm, a meter long along −x from the pole, stretched.
    arm: Handle<Mesh>,
    /// The housing with a tunnel visor round each lamp, on a backplate
    /// with a yellow border.
    head: Handle<Mesh>,
    /// Lit lenses, 1 m wide: a ball, and arrows to the left and right.
    ball: Handle<Mesh>,
    arrows: [Handle<Mesh>; 2],
    painted: Handle<StandardMaterial>,
    /// A lens before it is first lit, then red, yellow and green.
    dark: Handle<StandardMaterial>,
    lit: [Handle<StandardMaterial>; 3],
}

impl SignalKit {
    fn get(world: &mut World) -> SignalKit {
        if let Some(kit) = world.get_resource::<SignalKit>() {
            return kit.clone();
        }
        let mut meshes = world.resource_mut::<Assets<Mesh>>();
        let (mast, arm, head) = (
            meshes.add(pole_model(POLE)),
            meshes.add(arm_model()),
            meshes.add(head_model()),
        );
        let short = meshes.add(pole_model(stand::SHORT as f32));
        let ball = meshes.add(Sphere::new(0.5).mesh().uv(12, 8));
        let arrows = [-1.0, 1.0].map(|way| meshes.add(arrow(way)));
        // Black but for its own light, which `light` gives it, and without
        // gloss, or headlights right before it wash its color out.
        let mut materials = world.resource_mut::<Assets<StandardMaterial>>();
        let mut lens = || {
            materials.add(StandardMaterial {
                base_color: Color::BLACK,
                perceptual_roughness: 1.0,
                reflectance: 0.0,
                ..default()
            })
        };
        let (dark, lit) = (lens(), [lens(), lens(), lens()]);
        let painted = world
            .resource_mut::<Assets<StandardMaterial>>()
            .add(StandardMaterial {
                base_color: Color::WHITE,
                // Dull, as the headlights of a car waiting before it turn a
                // glossy black plate white.
                perceptual_roughness: 0.95,
                reflectance: 0.0,
                ..default()
            });
        let mut thins = world.get_resource_or_init::<Thins>();
        thins.add([&painted], thin::POST);
        let kit = SignalKit {
            mast,
            short,
            arm,
            head,
            ball,
            arrows,
            painted,
            dark,
            lit,
        };
        world.insert_resource(kit.clone());
        kit
    }
}

const GALVANIZED: [f32; 3] = [0.26, 0.27, 0.28];
const BLACK: [f32; 3] = [0.06, 0.06, 0.06];

fn pole_model(height: f32) -> Mesh {
    let pole = ConicalFrustum {
        radius_bottom: 0.16,
        radius_top: 0.11,
        height,
    }
    .mesh()
    .resolution(8)
    .build()
    .translated_by(Vec3::Y * height / 2.0);
    let mut parts = vec![
        paint_mesh(pole, |_| {
            Color::srgb(GALVANIZED[0], GALVANIZED[1], GALVANIZED[2])
        }),
        block(
            Vec3::new(0.5, 0.25, 0.5),
            Vec3::Y * 0.12,
            [0.55, 0.55, 0.53],
        ),
        block(Vec3::new(0.24, 0.12, 0.24), Vec3::Y * height, GALVANIZED),
    ];
    // On a short one the heads hang where it would be.
    if height == POLE {
        parts.extend([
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
        ]);
    }
    join(parts)
}

/// An arrow 1 m across and flat, facing +z and pointing along x by `way`,
/// -1 or 1.
fn arrow(way: f32) -> Mesh {
    // Its head's three corners, then its shaft's four, counterclockwise.
    let corners = [
        [0.5, 0.0],
        [0.02, 0.44],
        [0.02, -0.44],
        [0.04, 0.13],
        [-0.48, 0.13],
        [-0.48, -0.13],
        [0.04, -0.13],
    ];
    let mut indices = vec![0u32, 1, 2, 3, 4, 5, 3, 5, 6];
    if way < 0.0 {
        indices.reverse();
    }
    let at = corners.map(|[x, y]: [f32; 2]| [x * way, y, 0.5]);
    Mesh::new(
        bevy::mesh::PrimitiveTopology::TriangleList,
        bevy::asset::RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, at.to_vec())
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0f32, 0.0, 1.0]; 7])
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0f32; 2]; 7])
    .with_inserted_indices(bevy::mesh::Indices::U32(indices))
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
        // Black again behind, as those who meet it from the back see it.
        block(Vec3::new(0.84, 1.58, 0.01), Vec3::Z * -0.185, BLACK),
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

/// Puts each head's lit lens on the lamp its signal shows now, in its color,
/// as bright as the hour asks and as large as it shows from the camera.
#[allow(clippy::too_many_arguments)]
pub fn light(
    clock: Res<crate::clock::WorldClock>,
    roads: Res<Roads>,
    daytime: Res<Daytime>,
    kit: Option<Res<SignalKit>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut strength: Local<f32>,
    eye: Single<&GlobalTransform, With<OriginFocus>>,
    mut lamps: Query<(
        &mut Lamp,
        &GlobalTransform,
        &mut MeshMaterial3d<StandardMaterial>,
        &mut Transform,
    )>,
) {
    let Some(kit) = kit else {
        return;
    };
    // In steps, as a change to a material has all that wears it drawn afresh.
    let now = (1.0f32.lerp(AT_NIGHT, daytime.lamps()) * 32.0).round() / 32.0;
    if now != *strength {
        *strength = now;
        for (lens, [r, g, b]) in kit.lit.iter().zip(LIGHTS) {
            if let Some(mut lens) = materials.get_mut(lens) {
                lens.emissive = LinearRgba::rgb(r, g, b) * now;
            }
        }
    }
    let t = clock.0;
    for (mut lamp, place, mut material, mut at) in &mut lamps {
        let color = roads.0.signals[lamp.signal as usize].light(lamp.conn, t);
        let wanted = &kit.lit[match color {
            Light::Red => 0,
            Light::Yellow => 1,
            Light::Green => 2,
        }];
        if material.0 != *wanted {
            material.0 = wanted.clone();
            at.translation = lamp.middle + Vec3::Y * lamp_height(color);
        }
        let grown = grown(place.translation().distance(eye.translation()));
        if grown != lamp.grown {
            lamp.grown = grown;
            at.scale = Vec3::new(WIDE * grown, WIDE * grown, at.scale.z);
        }
    }
}

/// How many times its size a lit lens is drawn `far` m off, in steps, as each
/// change has it placed again.
fn grown(far: f32) -> f32 {
    ((far / GROWS).clamp(1.0, GROWN) * 8.0).round() / 8.0
}

#[cfg(test)]
mod tests {
    use super::*;

    use bevy::math::DVec2;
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

    #[test]
    fn a_turn_with_its_own_light_has_an_arrow_and_every_light_a_head() {
        let mut graph = shaped_city(2);
        let left = |graph: &RoadGraph, c: ConnId| graph.connections[c as usize].turn == Turn::Left;
        let mut own = graph.signals[0].phases[0].clone();
        own.connections.retain(|&c| left(&graph, c));
        let turns = own.connections.clone();
        assert!(!turns.is_empty());
        let phases = &mut graph.signals[0].phases;
        phases[0].connections.retain(|c| !turns.contains(c));
        phases.insert(0, own);
        let decks = Decks::between(&graph, DVec2::NEG_INFINITY, DVec2::INFINITY);
        let signal = &graph.signals[0];
        for &s in &graph.nodes[signal.node as usize].segments {
            let mast = mast(&graph, signal.node, s, &decks).unwrap();
            let shows = |c: ConnId| {
                let same = |f: &&Face| {
                    (0..60).all(|t| signal.light(f.conn, t.into()) == signal.light(c, t.into()))
                };
                mast.faces
                    .iter()
                    .find(same)
                    .unwrap_or_else(|| panic!("{c} has no head"))
            };
            for &c in &graph.lanes[mast.lane as usize].outgoing {
                let arrow = turns.contains(&c).then_some(Turn::Left);
                assert_eq!(shows(c).arrow, arrow, "{:?}", mast.faces);
            }
            // The way straight on is on the pole too.
            assert!(mast.faces.iter().any(|f| !f.over() && f.arrow.is_none()));
        }
    }

    #[test]
    fn a_lit_lens_grows_from_afar_and_no_further_than_its_plate() {
        assert_eq!([grown(5.0), grown(GROWS)], [1.0, 1.0]);
        assert!(grown(80.0) >= 2.0 && grown(2000.0) == GROWN);
        // As wide as the plate it hangs on, at most.
        assert!(WIDE * GROWN < 0.9);
    }
}
