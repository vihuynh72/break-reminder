//! What stands on the campus ground many times over: lamps and bollards.
//! Each kind is one mesh, made once with the landmark kit and shared, so
//! each draws as one instanced batch; each shows only near the camera, the
//! small ones nearer. Lamps and bollards stop the car.
//!
//! The paseo lamps are the campus's own: a black fluted post with a bell
//! lantern on an arm over the walk and a gold banner on the other side.
//! Globe lamps stand round the paseo fountain; where OpenStreetMap maps a
//! lamp, the map's light pole stands.
//!
//! Sources: bollards and lamps where OpenStreetMap maps them (©
//! OpenStreetMap contributors, ODbL), leaving out those inside buildings;
//! the paseo lamps along the south edge of Paseo de San Carlos's main walk
//! and the globe lamps at the fountain from the photographs "San José State
//! University - DSC03954.JPG", "- DSC03944.JPG", "Fountain (San José State
//! University) - DSC03933.JPG" and "Las esculturas logo de SJSU -
//! panoramio.jpg" on Wikimedia Commons. Looks are by eye from those
//! photographs and "Sjsu gate way.JPG", for shape and color only.

use super::osm::POINTS;
use super::plan::Thing;
use super::{point, Lot, Want};
use crate::world::landmarks::{
    self,
    kit::{bearing, dir, Dome, Finish, Kit},
};
use crate::world::{corner, Geometry, Palette, Part};
use bevy::{
    camera::visibility::VisibilityRange,
    math::{DVec2, DVec3},
    prelude::*,
};
use pitstop_map::tile::{inside, tile_of, Tile};

const IRON: Finish = Finish::Paint(0x1D1D1C, 0.45, 0.4);
const GOLD: Finish = Finish::Paint(0xE2A72A, 0.7, 0.0);
const BLUE: Finish = Finish::Paint(0x0E55A0, 0.6, 0.0);
const PALE: Finish = Finish::Paint(0xF1E6C8, 0.6, 0.0);
/// The lanterns' and globes' glass.
const LIGHT: Finish = Finish::Paint(0xF4EEDC, 0.3, 0.0);

/// The kinds of thing, each one mesh.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Model {
    /// A paseo lamp: its lantern hangs toward its front.
    Lantern,
    Globe,
    Bollard,
}

const MODELS: [Model; 3] = [Model::Lantern, Model::Globe, Model::Bollard];

impl Model {
    /// The post that stops the car, m across, for those that do.
    fn post(self) -> Option<f64> {
        match self {
            Model::Lantern | Model::Globe => Some(0.13),
            Model::Bollard => Some(0.11),
        }
    }

    /// How far from the camera it shows, m.
    fn shown(self) -> f32 {
        match self {
            Model::Lantern | Model::Globe => 240.0,
            _ => 110.0,
        }
    }
}

/// The paseo lamps' spacing along the walk, and how far they stand from
/// its middle.
const LAMP_SPACING: f64 = 12.0;
const LAMP_OUT: f64 = 3.6;

/// Paseo de San Carlos's main walk, west to east, in pieces: the lamps
/// stand along its south edge, clear of the gates and the fountain.
const PASEO: &[&[[f64; 2]]] = &[
    &[
        [562.0, 191.7],
        [585.2, 178.2],
        [618.9, 158.1],
        [630.8, 150.6],
        [710.9, 103.1],
        [731.4, 91.6],
        [769.3, 68.1],
        [802.7, 48.2],
    ],
    &[
        [831.0, 43.6],
        [995.1, -54.1],
        [997.7, -61.0],
        [1009.7, -68.8],
        [1070.0, -104.0],
    ],
];

/// The paseo fountain, where four globe lamps stand round it.
const FOUNTAIN: [f64; 2] = [816.2, 46.4];

/// Calls `f` with every thing: its kind, where it stands and the bearing
/// its front faces, in degrees.
fn each(buildings: &[Vec<DVec2>], mut f: impl FnMut(Model, DVec2, f64)) {
    for piece in PASEO {
        let path: Vec<[f64; 2]> = piece.to_vec();
        for (at, along) in stations_along(&path, LAMP_SPACING) {
            // On the south side, the lantern over the walk.
            let out = dir(along + 90.0);
            let p = DVec2::from(at) + out * LAMP_OUT;
            f(Model::Lantern, p, along - 90.0);
        }
    }
    for k in 0..4 {
        let bearing = 58.6 + 45.0 + 90.0 * f64::from(k);
        f(
            Model::Globe,
            DVec2::from(FOUNTAIN) + dir(bearing) * 7.0,
            0.0,
        );
    }
    for p in POINTS {
        let at = point(p.at);
        if buildings
            .iter()
            .any(|b| inside(std::slice::from_ref(b), at))
        {
            continue;
        }
        if p.thing == Thing::Bollard {
            f(Model::Bollard, at, 0.0);
        }
    }
}

/// Points `spacing` m apart along `path`, from half a space in, each with
/// the bearing the path runs there.
fn stations_along(path: &[[f64; 2]], spacing: f64) -> Vec<([f64; 2], f64)> {
    let mut out = Vec::new();
    let mut next = spacing / 2.0;
    let mut gone = 0.0;
    for w in path.windows(2) {
        let (a, b) = (DVec2::from(w[0]), DVec2::from(w[1]));
        let length = a.distance(b);
        while next <= gone + length {
            let p = a + (b - a) * ((next - gone) / length);
            out.push(([p.x, p.y], bearing(w[0], w[1])));
            next += spacing;
        }
        gone += length;
    }
    out
}

/// The campus's buildings' outlines in `tile`.
fn outlines(tile: &Tile) -> Vec<Vec<DVec2>> {
    tile.buildings.iter().map(|b| b.footprint.clone()).collect()
}

/// Adds OpenStreetMap's lamps to the map's light poles, which draw them,
/// and declares the posts of the things here that stop the car.
pub fn build(lot: &mut Lot) {
    let buildings = outlines(lot.tile);
    for p in POINTS.iter().filter(|p| p.thing == Thing::Lamp) {
        if !buildings
            .iter()
            .any(|b| inside(std::slice::from_ref(b), point(p.at)))
        {
            lot.lamp(p.at, 4.2);
        }
    }
    if lot.want != Want::Solids {
        return;
    }
    let mut posts = Vec::new();
    each(&buildings, |model, at, _| {
        if let Some(r) = model.post() {
            posts.push(([at.x as f32, at.y as f32], r));
        }
    });
    for (at, r) in posts {
        if lot.owns(at) {
            let mut kit = lot.kit(at);
            kit.posts(&[[0.0, 0.0]], r);
            lot.keep(kit);
        }
    }
}

/// One thing in a tile: its foot relative to the tile's north-west corner,
/// and the bearing its front faces.
pub struct Placed {
    model: Model,
    at: Vec3,
    facing: f64,
}

/// The things standing in `tile`.
pub fn placed(tile: &Tile) -> Vec<Placed> {
    let c = corner((tile.tx, tile.tz));
    let mut out = Vec::new();
    each(&outlines(tile), |model, at, facing| {
        if tile_of(at.x, at.y) == (tile.tx, tile.tz) {
            let y = tile.terrain.sample(at.x - c.x, at.y - c.z);
            let at = DVec3::new(at.x - c.x, y, at.y - c.z).as_vec3();
            out.push(Placed { model, at, facing });
        }
    });
    out
}

/// Spawns `placed` under the tile's `root` once its meshes exist.
pub fn spawn(placed: Vec<Placed>, commands: &mut Commands, root: Entity, palette: &Palette) {
    if placed.is_empty() {
        return;
    }
    let material = palette.material(Part::Detail);
    commands.queue(move |world: &mut World| {
        let meshes = Meshes::get(world);
        let parts: Vec<_> = placed
            .into_iter()
            .map(|p| {
                let k = MODELS.iter().position(|&m| m == p.model).unwrap_or(0);
                let end = p.model.shown();
                (
                    Mesh3d(meshes.0[k].clone()),
                    MeshMaterial3d(material.clone()),
                    Transform::from_translation(p.at)
                        .with_rotation(Quat::from_rotation_y(-(p.facing.to_radians() as f32))),
                    VisibilityRange {
                        start_margin: 0.0..0.0,
                        end_margin: end - 20.0..end,
                        use_aabb: false,
                    },
                    ChildOf(root),
                )
            })
            .collect();
        world.spawn_batch(parts);
    });
}

/// One mesh per model, in the order of [`MODELS`].
#[derive(Resource, Clone)]
struct Meshes(Vec<Handle<Mesh>>);

impl Meshes {
    fn get(world: &mut World) -> Meshes {
        if let Some(meshes) = world.get_resource::<Meshes>() {
            return meshes.clone();
        }
        let mut assets = world.resource_mut::<Assets<Mesh>>();
        let meshes = Meshes(
            MODELS
                .iter()
                .map(|&m| assets.add(model(m).into_mesh().expect("every model has triangles")))
                .collect(),
        );
        world.insert_resource(meshes.clone());
        meshes
    }
}

/// A model's triangles, its foot at the origin, its front toward north.
fn model(m: Model) -> Geometry {
    let mut kit = Kit::new(DVec3::ZERO, DVec3::ZERO, None);
    match m {
        Model::Lantern => lantern(&mut kit),
        Model::Globe => globe(&mut kit),
        Model::Bollard => kit.body.cylinder([0.0, 0.0], 0.11, 0.0, 0.95, IRON, IRON),
    }
    let mut g = Geometry::new(DVec3::ZERO);
    for shapes in [kit.body, kit.fine, kit.signature] {
        landmarks::merge(&mut g, shapes.geometry);
    }
    g
}

/// A black fluted post with a bell lantern on an arm to the north and a
/// gold banner with blue and white discs on brackets to the south.
fn lantern(kit: &mut Kit) {
    let s = &mut kit.body;
    s.frustum([0.0, 0.0], [0.17, 0.12], [0.0, 0.25], 12, [IRON, IRON]);
    s.frustum([0.0, 0.0], [0.12, 0.085], [0.25, 1.1], 12, [IRON, IRON]);
    s.frustum([0.0, 0.0], [0.07, 0.055], [1.1, 4.7], 8, [IRON, IRON]);
    s.cone([0.0, 0.0], 0.06, 4.7, 0.25, 8, IRON);
    let f = &mut kit.fine;
    f.bar([0.0, 4.2, 0.0], [0.0, 4.2, -0.85], 0.045, IRON);
    f.bar([0.0, 3.85, 0.0], [0.0, 4.18, -0.55], 0.035, IRON);
    f.cylinder([0.0, -0.85], 0.025, 4.05, 4.2, IRON, IRON);
    f.frustum([0.0, -0.85], [0.3, 0.08], [3.75, 4.05], 10, [IRON, IRON]);
    f.cylinder([0.0, -0.85], 0.14, 3.66, 3.76, LIGHT, LIGHT);
    for y in [3.05, 4.35] {
        f.bar([0.0, y, 0.0], [0.0, y, 0.68], 0.03, IRON);
    }
    // The banner hangs across the walk, seen from along it.
    let middle = [0.0, 0.0, 0.38];
    let cloth = [[-0.28, 3.1], [0.28, 3.1], [0.28, 4.3], [-0.28, 4.3]];
    f.upright(&cloth, middle, 90.0, 0.02, GOLD);
    for (u, v, r, ink) in [
        (0.12, 4.08, 0.1, BLUE),
        (0.0, 3.7, 0.15, PALE),
        (-0.13, 3.3, 0.09, BLUE),
    ] {
        f.disc([0.0, v, 0.38 - u], 90.0, r, 0.03, ink);
    }
}

/// A black post with a white globe under a dark cap.
fn globe(kit: &mut Kit) {
    let s = &mut kit.body;
    s.frustum([0.0, 0.0], [0.15, 0.1], [0.0, 0.5], 10, [IRON, IRON]);
    s.frustum([0.0, 0.0], [0.065, 0.055], [0.5, 3.4], 8, [IRON, IRON]);
    s.frustum([0.0, 0.0], [0.07, 0.13], [3.4, 3.55], 8, [IRON, IRON]);
    let (r, foot) = (0.24, 0.12);
    let ball = Dome {
        center: [0.0, 0.0],
        radius: foot,
        base: 3.55,
        rise: r + (r * r - foot * foot).sqrt(),
    };
    kit.fine.dome(&ball, LIGHT);
    kit.fine
        .cone([0.0, 0.0], 0.16, 3.55 + ball.rise - 0.06, 0.1, 8, IRON);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_model_has_triangles_and_stands_on_its_foot() {
        for m in MODELS {
            let g = model(m);
            assert!(!g.indices.is_empty(), "{m:?}");
            let top = g.positions.iter().map(|p| p[1]).fold(f32::MIN, f32::max);
            assert!((0.4..6.0).contains(&top), "{m:?} {top}");
        }
    }

    #[test]
    fn paseo_lamps_stand_in_rows() {
        let mut lamps = Vec::new();
        each(&[], |m, at, _| {
            if m == Model::Lantern {
                lamps.push(at);
            }
        });
        assert!(lamps.len() > 40, "{}", lamps.len());
        for w in lamps.windows(2) {
            let d = w[0].distance(w[1]);
            assert!(d > 8.0, "{d}");
        }
    }
}
