//! The hills on the horizon: the Diablo Range to the east and the Santa Cruz
//! Mountains to the south-west, as far as the ridges one sees from the
//! valley, in one mesh that is always there. `assets/horizon/build.py` makes
//! it from USGS elevation and land cover and says how its files are packed.
//!
//! Under the streets the land lies a few meters below the ground there, so
//! whatever part of the valley the map holds is drawn over it, and the rest
//! runs on to the hills from the map's edge. The shader hazes it by the fog
//! the camera carries (`sky::view`), and the engine's sky lays the blue of
//! the miles over it, so the hills follow the sun by themselves.

use super::{Geometry, IntoMesh};
use crate::origin::WorldPos;
use bevy::{
    asset::embedded_asset,
    light::{NotShadowCaster, NotShadowReceiver},
    math::{DVec2, DVec3},
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};
use pitstop_core::geo::to_local;
use std::collections::HashMap;
use std::f64::consts::TAU;

/// The land's shape, as build.py packs it.
const SHAPE: &[u8] = include_bytes!("../../../../../assets/horizon/horizon.bin");
/// The square it covers: its cells a side, their size and its north-west
/// corner, m; the unit of its heights and the lowest, m.
const SIDE: i32 = 2048;
const CELL: f64 = 45.0;
const CORNER: DVec3 = DVec3::new(-48_780.0, 0.0, -46_080.0);
const STEP: f64 = 0.05;
const BASE: f64 = -400.0;

type HillsMaterial = ExtendedMaterial<StandardMaterial, Hills>;

/// The shader's part of the material: the land's relief and woods.
#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
struct Hills {
    #[texture(100)]
    #[sampler(101)]
    relief: Handle<Image>,
}

impl MaterialExtension for Hills {
    fn fragment_shader() -> ShaderRef {
        "embedded://pitstop_game/world/horizon.wesl".into()
    }
}

pub struct HorizonPlugin;

impl Plugin for HorizonPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "horizon.wesl");
        app.add_plugins(MaterialPlugin::<HillsMaterial>::default())
            .add_systems(Startup, spawn);
    }
}

fn spawn(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<HillsMaterial>>,
) {
    let mut hills = Geometry::new(DVec3::ZERO);
    let (points, triangles) = land(SHAPE);
    for p in points {
        let uv = ((p - CORNER) / (f64::from(SIDE) * CELL)).as_vec3().xz();
        hills.vertex(p, Vec3::Y, uv, Color::NONE);
    }
    for [a, b, c] in triangles {
        hills.triangle(a, b, c);
    }
    summits(&mut hills);
    commands.spawn((
        Mesh3d(meshes.add(hills.into_mesh().expect("the hills have triangles"))),
        MeshMaterial3d(materials.add(ExtendedMaterial {
            base: StandardMaterial {
                perceptual_roughness: 1.0,
                reflectance: 0.1,
                // The shader hazes it its own way.
                fog_enabled: false,
                ..default()
            },
            extension: Hills {
                relief: assets.load("horizon/horizon.surface.jpg"),
            },
        })),
        WorldPos(DVec3::ZERO),
        Transform::default(),
        NotShadowCaster,
        NotShadowReceiver,
    ));
}

/// What shows white or square on a summit from the valley floor, placed by
/// hand in its true size: Mount Hamilton's two great observatory domes and
/// Mount Umunhum's radar tower. Heights are the land's as drawn, the earth's
/// fall taken off; each is footed some way into it.
fn summits(hills: &mut Geometry) {
    let white = Color::linear_rgba(0.8, 0.8, 0.78, 1.0);
    let concrete = Color::linear_rgba(0.42, 0.4, 0.37, 1.0);
    for (lat, lon, radius, foot, top) in [
        (37.3414, -121.6428, 11.5, 1_260.0, 1_295.0),
        (37.3431, -121.6372, 15.0, 1_250.0, 1_290.0),
    ] {
        let mut rings = vec![[radius, foot]];
        rings.extend([0.0, 0.5, 1.0, 1.5].map(|t: f64| {
            let round = [t.cos(), t.sin() - 1.0].map(|v| v * radius);
            [round[0], top + round[1]]
        }));
        solid(hills, to_local(lat, lon), 12, white, &rings);
    }
    // 17 m square, its corners half a diagonal out.
    let tower = [[12.0, 1_030.0], [12.0, 1_072.0], [0.0, 1_072.0]];
    solid(hills, to_local(37.16048, -121.89755), 4, concrete, &tower);
}

/// Adds a solid of flat faces round an upright axis, through `rings` of a
/// radius and a height from the foot up.
fn solid(hills: &mut Geometry, axis: DVec2, sides: u32, color: Color, rings: &[[f64; 2]]) {
    let at = |[radius, y]: [f64; 2], k: u32| {
        let turn = (f64::from(k) + 0.5) / f64::from(sides) * TAU;
        DVec3::new(
            axis.x + radius * turn.sin(),
            y,
            axis.y - radius * turn.cos(),
        )
    };
    for pair in rings.windows(2) {
        for k in 0..sides {
            let face = [
                at(pair[0], k),
                at(pair[1], k),
                at(pair[1], k + 1),
                at(pair[0], k + 1),
            ];
            let normal = (face[2] - face[0])
                .cross(face[3] - face[1])
                .normalize()
                .as_vec3();
            let corners = face.map(|p| hills.vertex(p, normal, Vec2::ZERO, color));
            hills.quad(corners);
        }
    }
}

/// The vertices and triangles packed in `shape`.
fn land(shape: &[u8]) -> (Vec<DVec3>, Vec<[u32; 3]>) {
    let (count, rest) = shape.split_at(4);
    let count = u32::from_le_bytes(count.try_into().expect("four bytes")) as usize;
    let (heights, bits) = rest.split_at(2 * count);
    let mut split = (0..).map(|k| bits[k / 8] >> (k % 8) & 1 == 1);
    let corners = [[0, 0], [SIDE, 0], [0, SIDE], [SIDE, SIDE]];
    let mut at: HashMap<[i32; 2], u32> = corners.into_iter().zip(0..).collect();
    let mut order = corners.to_vec();
    let mut triangles = Vec::new();
    // Each by the ends of its longest side, then the corner across.
    let [nw, ne, sw, se] = corners;
    let mut todo = vec![[se, nw, sw], [nw, se, ne]];
    while let Some([a, b, c]) = todo.pop() {
        let long = (a[0] - c[0]).abs() + (a[1] - c[1]).abs() > 1;
        if long && split.next() == Some(true) {
            let middle = [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2];
            at.entry(middle).or_insert_with(|| {
                order.push(middle);
                order.len() as u32 - 1
            });
            todo.extend([[b, c, middle], [c, a, middle]]);
        } else {
            triangles.push([at[&a], at[&b], at[&c]]);
        }
    }
    let points = order.iter().zip(heights.chunks_exact(2));
    let points = points.map(|(&[x, z], h)| {
        let y = BASE + STEP * f64::from(u16::from_le_bytes([h[0], h[1]]));
        CORNER + DVec3::new(f64::from(x) * CELL, y, f64::from(z) * CELL)
    });
    (points.collect(), triangles)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The height of the land at `(x, z)`.
    fn height(points: &[DVec3], triangles: &[[u32; 3]], x: f64, z: f64) -> f64 {
        triangles
            .iter()
            .find_map(|t| {
                let [a, b, c] = t.map(|k| points[k as usize]);
                let n = (b - a).cross(c - a);
                let side = |p: DVec3, q: DVec3| (q.x - p.x) * (z - p.z) - (q.z - p.z) * (x - p.x);
                let inside = side(a, b) <= 0.0 && side(b, c) <= 0.0 && side(c, a) <= 0.0;
                inside.then(|| a.y - (n.x * (x - a.x) + n.z * (z - a.z)) / n.y)
            })
            .expect("the land covers it")
    }

    #[test]
    fn the_peaks_stand_where_they_are() {
        let (points, triangles) = land(SHAPE);
        assert!(triangles.len() < 40_000, "{} triangles", triangles.len());
        for t in &triangles {
            let [a, b, c] = t.map(|k| points[k as usize]);
            assert!((b - a).cross(c - a).y > 0.0, "a triangle faces down at {a}");
        }
        // Mount Hamilton, Mount Umunhum, Loma Prieta, Mission Peak and
        // downtown, their elevations less the earth's fall.
        for (lat, lon, tall, fall) in [
            (37.3414, -121.6428, 1279.0, 13.0),
            (37.1605, -121.8985, 1060.0, 9.0),
            (37.1108, -121.8436, 1155.0, 20.0),
            (37.5125, -121.8805, 767.0, 9.0),
            (37.3350, -121.8900, 25.0, 0.0),
        ] {
            let p = to_local(lat, lon);
            let y = height(&points, &triangles, p.x, p.y);
            assert!((y - (tall - fall)).abs() < 30.0, "{y} m at {lat}, {lon}");
        }
    }
}
