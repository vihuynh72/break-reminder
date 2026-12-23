//! Guidance in the world, where the driver already looks: the route as a
//! band of chevrons on the road ahead, and over the middle of the next turn
//! a sign with its arrow, kept large enough to read from a block and a half
//! away.

use super::guide::Move;
use super::panel::arrow;
use super::{Nav, RoadWays, Shaft, ROUTE};
use crate::car::{Lanes, Player};
use crate::origin::{OriginFocus, WorldPos};
use crate::route::{Course, Leg};
use crate::world::Roads;
use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::RenderLayers,
    image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor},
    light::{NotShadowCaster, NotShadowReceiver},
    math::{DVec3, Vec2},
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use std::collections::HashMap;

/// Meters of route drawn ahead of the car, the stretch over which it fades
/// in after the car's nose and out at the far end, and the spacing of the
/// points it is drawn through.
const AHEAD: f64 = 320.0;
const FADE_IN: (f64, f64) = (4.0, 14.0);
const FADE_OUT: f64 = 70.0;
const STEP: f64 = 1.5;
/// Half the band's width, and its height over the lane, m: narrower than a
/// lane, so its markings still show.
const HALF: f64 = 0.85;
const LIFT: f64 = 0.1;
/// Meters of road per chevron.
const CHEVRON: f64 = 4.5;
/// The band is drawn again after the car has come this far along it, m.
const REDRAW: f64 = 3.0;
/// A turn this far past the band's end still sets the lanes it leads to, m:
/// a freeway's width of changes at speed.
const LOOK: f64 = 900.0;
/// The turn sign shows within this many meters of the turn; it is never
/// smaller than `SIGN.0` m, takes up `SIGN.1` radians of the view at least,
/// and its lower edge stays `SIGN.2` m over the road, above the traffic.
const SIGN_FROM: f64 = 450.0;
const SIGN: (f64, f64, f64) = (3.5, 0.045, 3.2);

#[derive(Component)]
pub(super) struct Band;

#[derive(Component)]
pub(super) struct Sign;

/// The sign's face for each move.
#[derive(Resource)]
pub(super) struct Faces(HashMap<Move, Handle<StandardMaterial>>);

pub(super) fn spawn(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let band = materials.add(StandardMaterial {
        base_color_texture: Some(images.add(chevrons(64))),
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        cull_mode: None,
        ..default()
    });
    commands.spawn((
        Band,
        Mesh3d(meshes.add(strip(&[], 0.0, 0.0))),
        MeshMaterial3d(band),
        WorldPos::default(),
        Transform::default(),
        Visibility::Hidden,
        // Not in the mirrors: the road behind is not the way to go.
        RenderLayers::layer(0),
        NotShadowCaster,
        NotShadowReceiver,
    ));
    let faces = Faces(
        [
            Move::Straight,
            Move::SlightLeft,
            Move::Left,
            Move::SharpLeft,
            Move::SlightRight,
            Move::Right,
            Move::SharpRight,
            Move::UTurn,
        ]
        .into_iter()
        .map(|m| {
            let face = materials.add(StandardMaterial {
                base_color_texture: Some(images.add(face(m, 192))),
                unlit: true,
                alpha_mode: AlphaMode::Blend,
                // Seen down a long street, through the haze.
                fog_enabled: false,
                ..default()
            });
            (m, face)
        })
        .collect(),
    );
    commands.spawn((
        Sign,
        Mesh3d(meshes.add(Rectangle::new(1.0, 1.0))),
        MeshMaterial3d(faces.0[&Move::Right].clone()),
        WorldPos::default(),
        Transform::default(),
        Visibility::Hidden,
        RenderLayers::layer(0),
        NotShadowCaster,
        NotShadowReceiver,
    ));
    commands.insert_resource(faces);
}

/// For `firsts`: a piece of the band, the turn sign and the beam over the
/// destination, which nothing draws before the first route.
pub(super) fn sample(world: &mut World, stands: [Entity; 2]) -> bool {
    let ends = [0.0, 1.0].map(|s| (s, DVec3::NEG_Z * s, DVec3::NEG_Z, 1.0));
    let mut meshes = world.resource_mut::<Assets<Mesh>>();
    let band = meshes.add(strip(&ends, HALF, CHEVRON));
    let pane = meshes.add(Rectangle::new(1.0, 1.0));
    let looks: Vec<_> = world
        .query_filtered::<(
            &MeshMaterial3d<StandardMaterial>,
            Option<&RenderLayers>,
            Has<Band>,
        ), Or<(With<Band>, With<Sign>, With<Shaft>)>>()
        .iter(world)
        .map(|(look, layers, is_band)| {
            let mesh = if is_band { &band } else { &pane };
            (mesh.clone(), look.clone(), layers.cloned())
        })
        .collect();
    for stand in stands {
        for (mesh, look, layers) in &looks {
            let parts = (Mesh3d(mesh.clone()), look.clone(), NotShadowCaster);
            let mut piece = world.spawn((parts, ChildOf(stand)));
            if let Some(layers) = layers {
                piece.insert(layers.clone());
            }
        }
    }
    true
}

/// What the band was last drawn from: the route's version, meters along it,
/// and the lanes it keeps to.
type Drawn = (u32, f64, Course);

/// Draws the band along the route ahead again as the car comes along it or
/// changes lanes: on in the lane the car is in, then over to one that goes
/// the route's way.
pub(super) fn band(
    nav: Res<Nav>,
    player: Res<Player>,
    (roads, lanes, ways): (Res<Roads>, Res<Lanes>, Res<RoadWays>),
    band: Single<(&Mesh3d, &mut WorldPos, &mut Visibility), With<Band>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut drawn: Local<Option<Drawn>>,
) {
    let (mesh, mut pos, mut shown) = band.into_inner();
    let Some(plan) = nav.trip.as_ref().and_then(|t| t.plan.as_ref()) else {
        shown.set_if_neq(Visibility::Hidden);
        *drawn = None;
        return;
    };
    shown.set_if_neq(Visibility::Inherited);
    let from = plan.done;
    let to = (from + AHEAD).min(plan.drawn_to()).max(from);
    let leg = plan.line.legs.iter().position(|l| l.1 >= from);
    let leg = leg.unwrap_or(plan.line.legs.len() - 1);
    let Leg { way, lane, .. } = plan.route.legs[leg];
    let on = lanes.0.nearest(player.now.pos, player.yaw()).map(|n| n.0);
    // Between two roads it is in no lane of the route's: on as it was.
    let there = from >= plan.line.legs[leg].0;
    let on = on.filter(|&l| there && ways.0.of_lane[l as usize] == Some(way));
    let whole = (&plan.route, &plan.line);
    let course = match (on, drawn.take().filter(|(v, ..)| *v == nav.version)) {
        (on, Some((v, done, course)))
            if on.is_none_or(|l| l == course.lane()) && (from - done).abs() < REDRAW =>
        {
            *drawn = Some((v, done, course));
            return;
        }
        (None, Some((.., course))) => course,
        (on, _) => {
            let start = (leg, on.unwrap_or(lane));
            Course::new(&roads.0, &ways.0, whole, start, (from, to + LOOK))
        }
    };
    let at = |s: f64| course.at(&roads.0, whole, s.clamp(from, to));
    let n = ((to - from) / STEP).ceil().max(1.0) as usize;
    let points: Vec<(f64, DVec3)> = (0..=n)
        .map(|k| {
            let s = from + (to - from) * k as f64 / n as f64;
            (s, at(s))
        })
        .collect();
    let anchor = points[0].1 + DVec3::Y * LIFT;
    pos.set_if_neq(WorldPos(anchor));
    let ribbon: Vec<(f64, DVec3, DVec3, f32)> = points
        .iter()
        .map(|&(s, p)| {
            let dir = (at(s + 1.0) - at(s - 1.0))
                .with_y(0.0)
                .normalize_or(DVec3::NEG_Z);
            let ahead = s - from;
            let fade_in = ((ahead - FADE_IN.0) / (FADE_IN.1 - FADE_IN.0)).clamp(0.0, 1.0);
            let fade_out = ((to - s) / FADE_OUT).clamp(0.0, 1.0);
            // The last stretch to the destination stays bright.
            let fade_out = if to < from + AHEAD { 1.0 } else { fade_out };
            (
                s,
                p - anchor + DVec3::Y * LIFT,
                dir,
                (fade_in * fade_out) as f32,
            )
        })
        .collect();
    if let Some(mut m) = meshes.get_mut(&mesh.0) {
        *m = strip(&ribbon, HALF, CHEVRON);
    }
    *drawn = Some((nav.version, from, course));
}

/// A flat band `half` meters each side of points, each with meters along
/// the route, its place, its direction and how opaque it is. The texture
/// repeats every `every` meters along, from the route's start, so it stays
/// put on the road as the band is drawn again.
fn strip(points: &[(f64, DVec3, DVec3, f32)], half: f64, every: f64) -> Mesh {
    let mut positions = Vec::with_capacity(points.len() * 2);
    let mut uvs = Vec::with_capacity(points.len() * 2);
    let mut colors = Vec::with_capacity(points.len() * 2);
    for &(s, p, dir, alpha) in points {
        let right = DVec3::new(-dir.z, 0.0, dir.x);
        let v = (s / every) as f32;
        for (side, u) in [(-1.0, 0.0), (1.0, 1.0)] {
            positions.push((p + right * half * side).as_vec3().to_array());
            uvs.push([u, v]);
            colors.push([1.0, 1.0, 1.0, alpha]);
        }
    }
    let mut indices = Vec::new();
    for k in 0..points.len().saturating_sub(1) as u32 {
        let (a, b) = (2 * k, 2 * k + 2);
        indices.extend([a, b, a + 1, a + 1, b, b + 1]);
    }
    let normals = vec![[0.0, 1.0, 0.0]; positions.len()];
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    .with_inserted_indices(Indices::U32(indices))
}

/// Stands the sign over the next turn, facing the eye, sized for its
/// distance, with that turn's arrow.
#[allow(clippy::type_complexity)]
pub(super) fn sign(
    nav: Res<Nav>,
    faces: Res<Faces>,
    eye: Single<&WorldPos, (With<Camera3d>, With<OriginFocus>)>,
    sign: Single<
        (
            &mut WorldPos,
            &mut Transform,
            &mut Visibility,
            &mut MeshMaterial3d<StandardMaterial>,
        ),
        (With<Sign>, Without<Camera3d>),
    >,
) {
    let (mut pos, mut transform, mut shown, mut face) = sign.into_inner();
    let plan = nav.trip.as_ref().and_then(|t| t.plan.as_ref());
    let turn = plan
        .map(|p| (p, p.next()))
        .filter(|(p, m)| m.act != Move::Arrive && m.at - p.done < SIGN_FROM);
    let Some((plan, next)) = turn else {
        shown.set_if_neq(Visibility::Hidden);
        return;
    };
    shown.set_if_neq(Visibility::Inherited);
    if face.0 != faces.0[&next.act] {
        face.0 = faces.0[&next.act].clone();
    }
    let ground = plan.line.at(next.at);
    let away = (ground - eye.0).with_y(0.0);
    let (min, angle, clear) = SIGN;
    let size = min.max(away.length() * angle);
    pos.set_if_neq(WorldPos(ground + DVec3::Y * (clear + size / 2.0)));
    // Turned about the upright only, so it stands like a sign.
    let yaw = (-away.x).atan2(-away.z) as f32;
    transform.rotation = Quat::from_rotation_y(yaw);
    transform.scale = Vec3::splat(size as f32);
}

/// The band's texture: chevrons pointing along it, the way to go, on a
/// faint band of the route's blue. Rows run along the route.
fn chevrons(size: u32) -> Image {
    let n = size as f32;
    let [r, g, b, _] = ROUTE.to_srgba().to_u8_array();
    let mut data = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            let (u, v) = ((x as f32 + 0.5) / n, (y as f32 + 0.5) / n);
            // A V whose point lies further along the route: rows grow along it.
            let across = (u - 0.5).abs();
            let d = (v - 0.8 + across * 1.1).abs() - 0.13;
            let inside = across < 0.42;
            let ink = (0.5 - d * n).clamp(0.0, 1.0) * f32::from(u8::from(inside));
            let mix = |band: u8, chevron: u8| {
                (f32::from(band) + (f32::from(chevron) - f32::from(band)) * ink) as u8
            };
            let alpha = 0.32 + 0.63 * ink;
            data.extend([mix(r, 150), mix(g, 215), mix(b, 255), (alpha * 255.0) as u8]);
        }
    }
    let mut image = Image::new(
        Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_v: ImageAddressMode::Repeat,
        ..ImageSamplerDescriptor::linear()
    });
    image
}

/// The sign's face: the turn's white arrow on a rounded square of the
/// route's blue, ringed in white and then in a dark line, so it stands out
/// against sky and wall alike.
fn face(m: Move, size: u32) -> Image {
    let mark_size = size * 7 / 10;
    let mark = arrow(m, mark_size);
    let mark = mark.data.as_deref().unwrap_or_default();
    let n = size as f32;
    let blue = ROUTE.to_srgba();
    let mut data = Vec::with_capacity((size * size * 4) as usize);
    let inset = (size - mark_size) / 2;
    for y in 0..size {
        for x in 0..size {
            let p = (Vec2::new(x as f32, y as f32) + 0.5) / n - 0.5;
            // Distance to a rounded square's edge, inside negative, in pixels.
            let q = p.abs() - Vec2::splat(0.5 - 0.16);
            let edge = (q.max(Vec2::ZERO).length() + q.max_element().min(0.0) - 0.16) * n;
            let cover = |d: f32| (0.5 - d).clamp(0.0, 1.0);
            let (outer, ring, fill) =
                (cover(edge), cover(edge + 0.03 * n), cover(edge + 0.075 * n));
            let (mx, my) = (x.wrapping_sub(inset), y.wrapping_sub(inset));
            let ink = if mx < mark_size && my < mark_size {
                f32::from(mark[((my * mark_size + mx) * 4 + 3) as usize]) / 255.0
            } else {
                0.0
            };
            // Dark edge, then white ring, then blue, then the white arrow.
            let mut c = [0.03, 0.05, 0.1];
            for (k, v) in c.iter_mut().enumerate() {
                *v += (1.0 - *v) * ring;
                let b = [blue.red, blue.green, blue.blue][k];
                *v += (b - *v) * fill;
                *v += (1.0 - *v) * ink * fill;
            }
            data.extend(c.map(|v| (v * 255.0) as u8));
            data.push((outer * 255.0) as u8);
        }
    }
    Image::new(
        Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::mesh::VertexAttributeValues;

    #[test]
    fn the_band_lies_along_the_route_and_its_chevrons_point_ahead() {
        // North along -Z for 3 m, from 10 m along the route.
        let points: Vec<_> = (0..4)
            .map(|k| {
                let s = f64::from(k);
                (10.0 + s, DVec3::NEG_Z * s, DVec3::NEG_Z, k as f32 / 3.0)
            })
            .collect();
        let mesh = strip(&points, 1.0, 4.0);
        let Some(VertexAttributeValues::Float32x3(at)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("no positions");
        };
        assert_eq!(at.len(), 8);
        // Facing north, the first corner is on the left, west, the second east.
        assert_eq!((at[0][0], at[1][0]), (-1.0, 1.0));
        assert_eq!(mesh.indices().unwrap().len(), 18);
        let Some(VertexAttributeValues::Float32x2(uv)) = mesh.attribute(Mesh::ATTRIBUTE_UV_0)
        else {
            panic!("no texture coordinates");
        };
        // The texture counts meters from the route's start.
        assert_eq!((uv[0][1], uv[6][1]), (2.5, 3.25));

        // Down the middle of the texture the chevron's point comes later
        // along the route than its arms do at the sides.
        let size = 64;
        let data = chevrons(size).data.unwrap();
        let inked = |x: u32| {
            (0..size)
                .max_by_key(|&y| data[((y * size + x) * 4 + 3) as usize])
                .unwrap()
        };
        assert!(inked(size / 2) > inked(size / 4) + 10);
    }
}
