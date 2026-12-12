//! The university campus: its grounds drawn to about a meter, and what
//! stands on them. Its buildings are landmarks (`super::landmarks`);
//! everything else between them is here.
//!
//! # Where things are
//!
//! Positions are world meters `[x, z]`, x east and z south of latitude
//! 37.3350, longitude -121.8900, as [`pitstop_core::geo::to_local`] gives
//! them, so the numbers match `--fly --at` and the car's save. Heights are
//! meters above the ground under the thing. The ground plan from
//! OpenStreetMap is `osm.rs`, written by `osm.py` (its header says how);
//! things placed by hand from the aerial imagery go in the file of the
//! layer that draws them, in the same meters, each with a comment saying
//! what it is. To measure a spot, take a picture from the air with the fly
//! camera, or read it off the USGS aerial imagery (NAIP) through `to_local`.
//!
//! # How it draws
//!
//! The map streams in 512 m tiles. For each tile the campus touches, every
//! layer in [`LAYERS`] is run on a [`Lot`], the part of the campus in that
//! tile, three times: when the tile is read, for the trees and lamps it
//! adds to the tile (drawn by the street props and hit by the car like the
//! street's); when the tile's meshes are built; and when the tile is added
//! to the car's world, for what stops the car. A layer does the same each
//! time; the lot keeps what is wanted then.
//!
//! - Surfaces laid on the ground (`lot.lay`) show as far as the near
//!   terrain, 700 m from the tile's middle; beyond, the map's own ground
//!   cover stands in for them.
//! - Solid things (`lot.kit`, then `lot.keep`) show within 350 m, as a
//!   landmark's small parts do, and cast shadows.
//! - Trees and lamps (`lot.tree`, `lot.lamp`) join the map's.
//!
//! # Adding to it
//!
//! A layer is a file with `pub fn build(lot: &mut Lot)`, listed in
//! [`LAYERS`]: `ground.rs` lays the paving, lawns, paths and water;
//! `steps.rs` raises the steps and low walls; `plants.rs` the trees,
//! hedges and beds; `objects.rs` what
//! stands on the ground: gates, lamps, benches, signs. Add a file rather
//! than growing another's. Make a thing that stands at one point only in
//! the lot that [`Lot::owns`] it, so one on a tile's edge is not made
//! twice; lay areas and lines whole, and the lot cuts them to its tile.
//! Build solid things with the landmark kit (`lot.kit` gives one standing
//! on the ground at a point) and declare what stops the car with
//! `kit.solid` and `kit.posts`, as landmarks do.
//!
//! # Checking it
//!
//! `cargo test -p pitstop-game campus`, then pictures (from `game/`): one
//! from the air, `--fly --at 780,800,-10,0,-89.9`, beside the aerial
//! imagery; and from a driver's eye, 1.1 m over the ground (about 27 m
//! here), along the malls: Paseo de San Carlos looking east from Boccardo
//! Gate, `--fly --at 552,28.2,198,-60,0`.

mod entrances;
mod gates;
mod ground;
mod monuments;
mod objects;
// Generated: one feature a line.
#[rustfmt::skip]
mod osm;
pub mod people;
mod plan;
mod plants;
mod steps;

pub use objects::{placed, spawn, Placed};

use super::landmarks::kit::Kit;
use super::shape::triangulate;
use super::{corner, Geometry, Part, WorldSource};
use bevy::{
    math::{DVec2, DVec3},
    prelude::*,
};
use pitstop_map::{
    graph::RoadGraph,
    tile::{inside, tile_of, AreaKind, LightPole, Neighborhood, Tile, Tree, TreeKind, TILE_SIZE},
};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, OnceLock};

/// Every layer, in the order they draw.
const LAYERS: &[fn(&mut Lot)] = &[
    ground::build,
    steps::build,
    entrances::build,
    plants::build,
    objects::build,
    gates::build,
    monuments::build,
];

/// A map with the campus on it: its tiles with the campus's trees and
/// lamps, and its streets with the campus's driveways, so their walks
/// leave gaps where the malls and drives meet them.
pub struct Grounds<S> {
    map: S,
    graph: OnceLock<Arc<RoadGraph>>,
}

impl<S: WorldSource> Grounds<S> {
    pub fn new(map: S) -> Self {
        Self {
            map,
            graph: OnceLock::new(),
        }
    }
}

impl<S: WorldSource> WorldSource for Grounds<S> {
    fn graph(&self) -> Arc<RoadGraph> {
        self.graph
            .get_or_init(|| {
                let mut graph = (*self.map.graph()).clone();
                graph.driveways = entrances::driveways(&graph);
                Arc::new(graph)
            })
            .clone()
    }

    fn tile(&self, tx: i32, tz: i32) -> Option<Tile> {
        let mut tile = self.map.tile(tx, tz)?;
        entrances::shape(&mut tile, &self.graph());
        // The fountains stand on dry paving, not in the map's basins.
        tile.areas.retain(|a| {
            let middle = a.outline.iter().sum::<DVec2>() / a.outline.len().max(1) as f64;
            a.kind != AreaKind::Water || !ground::in_fountain(middle)
        });
        let added = Lot::run(&tile, Want::Data).map(|lot| (lot.trees, lot.lights));
        if let Some((trees, lights)) = added {
            tile.trees.extend(trees);
            tile.lights.extend(lights);
        }
        Some(tile)
    }

    fn neighborhoods(&self) -> Arc<Vec<Neighborhood>> {
        self.map.neighborhoods()
    }
}

/// Adds the campus meshes of `tile`, relative to its `middle`.
pub fn build(tile: &Tile, middle: DVec3, add: &mut impl FnMut(Part, Geometry)) {
    if let Some(lot) = Lot::run(tile, Want::Meshes(middle)) {
        add(Part::Campus, lot.ground);
        add(Part::Detail, lot.detail);
    }
}

/// What stops the car on the campus in `tile`, in world meters: closed
/// outlines, and posts with their radius.
pub fn solids(tile: &Tile) -> (Vec<Vec<DVec2>>, Vec<(DVec2, f64)>) {
    Lot::run(tile, Want::Solids)
        .map(|lot| (lot.outlines, lot.posts))
        .unwrap_or_default()
}

/// Where a route to the ground point `p` should end when `p` lies on the
/// grounds away from their streets: at the street mouth of the mall
/// nearest it, from which the place is driven to at walking pace.
pub fn way_in(p: DVec2) -> Option<DVec2> {
    let ring: Vec<DVec2> = osm::PRECINCT.iter().map(|&q| point(q)).collect();
    let n = ring.len();
    let to_edge = (0..n)
        .map(|k| {
            let (a, d) = (ring[k], ring[(k + 1) % n] - ring[k]);
            let t = ((p - a).dot(d) / d.length_squared().max(1e-9)).clamp(0.0, 1.0);
            p.distance(a + d * t)
        })
        .fold(f64::INFINITY, f64::min);
    // Places near a street are reached from it.
    const NEAR_STREET: f64 = 40.0;
    (inside(&[ring], p) && to_edge > NEAR_STREET).then(|| entrances::nearest(p))
}

#[derive(Clone, Copy, PartialEq)]
enum Want {
    Data,
    /// Meshes relative to this point.
    Meshes(DVec3),
    Solids,
}

/// The part of the campus in one map tile, as the layers make it.
pub struct Lot<'a> {
    tile: &'a Tile,
    corner: DVec3,
    want: Want,
    ground: Geometry,
    detail: Geometry,
    outlines: Vec<Vec<DVec2>>,
    posts: Vec<(DVec2, f64)>,
    trees: Vec<Tree>,
    lights: Vec<LightPole>,
}

impl<'a> Lot<'a> {
    /// Runs every layer on `tile`, if the campus reaches it.
    fn run(tile: &'a Tile, want: Want) -> Option<Lot<'a>> {
        let corner = corner((tile.tx, tile.tz));
        let (lo, hi) = bounds(osm::PRECINCT.iter().map(|&p| point(p)));
        let far = DVec2::new(corner.x, corner.z) + TILE_SIZE;
        if hi.x < corner.x || hi.y < corner.z || lo.x > far.x || lo.y > far.y {
            return None;
        }
        let middle = match want {
            Want::Meshes(middle) => middle,
            _ => corner,
        };
        let mut lot = Lot {
            tile,
            corner,
            want,
            ground: Geometry::new(middle),
            detail: Geometry::new(middle),
            outlines: Vec::new(),
            posts: Vec::new(),
            trees: Vec::new(),
            lights: Vec::new(),
        };
        for layer in LAYERS {
            layer(&mut lot);
        }
        Some(lot)
    }

    /// Whether a thing standing at `p` is this lot's to make.
    pub fn owns(&self, p: [f32; 2]) -> bool {
        let p = point(p);
        tile_of(p.x, p.y) == (self.tile.tx, self.tile.tz)
    }

    /// Whether `p` lies within `reach` m of one of the tile's buildings.
    pub fn at_building(&self, p: DVec2, reach: f64) -> bool {
        self.tile.buildings.iter().any(|b| {
            let f = &b.footprint;
            inside(std::slice::from_ref(f), p)
                || (0..f.len()).any(|k| {
                    let (a, d) = (f[k], f[(k + 1) % f.len()] - f[k]);
                    let t = ((p - a).dot(d) / d.length_squared().max(1e-9)).clamp(0.0, 1.0);
                    p.distance(a + d * t) < reach
                })
        })
    }

    /// The height of the ground at `p`, in world meters.
    pub fn ground_at(&self, p: DVec2) -> f64 {
        let c = self.corner;
        self.tile.terrain.sample(p.x - c.x, p.y - c.z)
    }

    /// Adds a tree to the map's, if this lot owns its point.
    pub fn tree(&mut self, at: [f32; 2], height: f32, crown: f32, kind: TreeKind) {
        if self.want == Want::Data && self.owns(at) {
            let p = point(at);
            self.trees.push(Tree {
                pos: DVec3::new(p.x, self.ground_at(p), p.y),
                height,
                crown,
                kind,
            });
        }
    }

    /// Adds a light pole to the map's, if this lot owns its point. Poles
    /// under 6 m carry a globe; taller ones an arm over the nearest lane.
    pub fn lamp(&mut self, at: [f32; 2], height: f32) {
        if self.want == Want::Data && self.owns(at) {
            let p = point(at);
            self.lights.push(LightPole {
                pos: DVec3::new(p.x, self.ground_at(p), p.y),
                height,
            });
        }
    }

    /// The landmark kit, measuring from the ground at `at`; give it back
    /// with [`Lot::keep`].
    pub fn kit(&self, at: [f32; 2]) -> Kit {
        let p = point(at);
        let origin = DVec3::new(p.x, self.ground_at(p), p.y);
        Kit::new(origin, self.detail.corner, None)
    }

    /// Keeps what was built with a kit from [`Lot::kit`]: its shapes, all
    /// shown within 350 m, and what it declares stops the car.
    pub fn keep(&mut self, kit: Kit) {
        let o = kit.origin();
        let world = |[x, z]: [f64; 2]| DVec2::new(o.x + x, o.z + z);
        let solids = kit.solids;
        self.outlines.extend(
            solids
                .outlines
                .iter()
                .map(|outline| outline.iter().map(|&p| world(p)).collect()),
        );
        self.posts
            .extend(solids.posts.iter().map(|&(p, radius)| (world(p), radius)));
        if matches!(self.want, Want::Meshes(_)) {
            for shapes in [kit.body, kit.signature, kit.fine] {
                super::landmarks::merge(&mut self.detail, shapes.geometry);
            }
        }
    }

    /// Lays a surface over the polygon `outline` (either winding), `lift`
    /// meters over the ground, in `color` mottled a little, cut to this
    /// lot's tile. Later surfaces should lie higher than those they cover.
    pub fn lay(&mut self, outline: &[DVec2], lift: f64, color: Color) {
        self.surface(outline, lift, color, None);
    }

    /// Lays a surface as [`Lot::lay`] does, jointed into `slabs`.
    pub fn pave(&mut self, outline: &[DVec2], lift: f64, color: Color, slabs: Slabs) {
        self.surface(outline, lift, color, Some(slabs));
    }

    fn surface(&mut self, outline: &[DVec2], lift: f64, color: Color, slabs: Option<Slabs>) {
        if !matches!(self.want, Want::Meshes(_)) || outline.len() < 3 {
            return;
        }
        let lo = DVec2::new(self.corner.x, self.corner.z);
        let hi = lo + TILE_SIZE;
        let (a, b) = bounds(outline.iter().copied());
        if b.x < lo.x || b.y < lo.y || a.x > hi.x || a.y > hi.y {
            return;
        }
        let triangles: Vec<Vec<DVec2>> = triangulate(outline)
            .into_iter()
            .map(|t| t.map(|i| outline[i]).to_vec())
            .collect();
        // Slabs are small enough to lie flat between corners on the
        // terrain; larger pieces follow its every triangle.
        let pieces = match slabs {
            Some(slabs) => slabs.pieces(outline, &triangles, [lo, hi], color),
            None => self
                .terrain_pieces(outline, &triangles)
                .into_iter()
                .map(|piece| (piece, [0, 0], color))
                .collect::<Vec<_>>(),
        };
        let mut shared = HashMap::new();
        for (piece, slab, color) in pieces {
            for n in 1..piece.len().saturating_sub(1) {
                let [p, q, r] = [piece[0], piece[n], piece[n + 1]]
                    .map(|p| self.vertex(&mut shared, p, slab, lift, color));
                self.ground.triangle(p, q, r);
            }
        }
    }

    /// The parts of the polygon `outline`, split into `triangles`, on each
    /// of the terrain mesh's triangles in this lot's tile. A cell wholly
    /// inside takes the terrain's two triangles as they are; only cells
    /// its edges cross are cut, so long thin triangles cost little.
    fn terrain_pieces(&self, outline: &[DVec2], triangles: &[Vec<DVec2>]) -> Vec<Vec<DVec2>> {
        let grid = &self.tile.terrain;
        let (cell, last) = (f64::from(grid.cell), i64::from(grid.n) - 2);
        let lo = DVec2::new(self.corner.x, self.corner.z);
        let index = |p: DVec2| {
            let c = ((p - lo) / cell).floor();
            (c.x as i64, c.y as i64)
        };
        // Cells within a cell of an edge, sampled every half cell.
        let mut edge = HashSet::new();
        for k in 0..outline.len() {
            let (a, b) = (outline[k], outline[(k + 1) % outline.len()]);
            let steps = (a.distance(b) / (cell / 2.0)).ceil().max(1.0) as usize;
            for s in 0..=steps {
                let (i, j) = index(a.lerp(b, s as f64 / steps as f64));
                for (di, dj) in [
                    (-1, -1),
                    (0, -1),
                    (1, -1),
                    (-1, 0),
                    (0, 0),
                    (1, 0),
                    (-1, 1),
                    (0, 1),
                    (1, 1),
                ] {
                    edge.insert((i + di, j + dj));
                }
            }
        }
        let (a, b) = bounds(outline.iter().copied());
        let (i0, j0) = index(a.max(lo));
        let (i1, j1) = index(b.min(lo + TILE_SIZE));
        let ring = [outline.to_vec()];
        let mut pieces = Vec::new();
        for cj in j0.max(0)..=j1.min(last) {
            for ci in i0.max(0)..=i1.min(last) {
                let near = lo + DVec2::new(ci as f64, cj as f64) * cell;
                let far = near + cell;
                let parts: Vec<Vec<DVec2>> = if edge.contains(&(ci, cj)) {
                    triangles
                        .iter()
                        .map(|t| clip(t.clone(), near, far))
                        .filter(|p| !p.is_empty())
                        .collect()
                } else if inside(&ring, near + cell / 2.0) {
                    // Counter-clockwise seen from above, as triangles are.
                    vec![vec![
                        near,
                        DVec2::new(near.x, far.y),
                        far,
                        DVec2::new(far.x, near.y),
                    ]]
                } else {
                    continue;
                };
                // Either side of the diagonal from the cell's north-west corner.
                for part in parts {
                    for side in [1.0, -1.0] {
                        let diagonal = |p: DVec2| side * ((p.y - near.y) - (p.x - near.x));
                        pieces.push(cut(part.clone(), diagonal));
                    }
                }
            }
        }
        pieces
    }

    /// The height of the terrain mesh at `p`: a plane over each half of a
    /// cell, split as the terrain splits it, so surfaces lie a constant
    /// lift over it however far they reach.
    fn mesh_height(&self, p: DVec2) -> f64 {
        let grid = &self.tile.terrain;
        let n = usize::from(grid.n);
        let cell = f64::from(grid.cell);
        let (fu, fv) = ((p.x - self.corner.x) / cell, (p.y - self.corner.z) / cell);
        let (i, j) = [fu, fv]
            .map(|f| (f.floor().max(0.0) as usize).min(n - 2))
            .into();
        let (u, v) = (fu - i as f64, fv - j as f64);
        let h = |di: usize, dj: usize| f64::from(grid.heights[(j + dj) * n + i + di]);
        if v >= u {
            h(0, 0) + (h(1, 1) - h(0, 1)) * u + (h(0, 1) - h(0, 0)) * v
        } else {
            h(0, 0) + (h(1, 0) - h(0, 0)) * u + (h(1, 1) - h(1, 0)) * v
        }
    }

    /// The vertex of a surface at `p`, `lift` m over the terrain, shared
    /// with the surface's other triangles in the same slab.
    fn vertex(
        &mut self,
        shared: &mut HashMap<[i64; 4], u32>,
        p: DVec2,
        [si, sj]: [i64; 2],
        lift: f64,
        color: Color,
    ) -> u32 {
        let key = [
            (p.x * 1e3).round() as i64,
            (p.y * 1e3).round() as i64,
            si,
            sj,
        ];
        if let Some(&v) = shared.get(&key) {
            return v;
        }
        let at = DVec3::new(p.x, self.mesh_height(p) + lift, p.y);
        let tone = 0.93 + 0.14 * super::landcover::noise(at, 2.5);
        let shaded = super::landcover::shade(color, tone);
        let v = self.ground.vertex(at, Vec3::Y, p.as_vec2(), shaded);
        shared.insert(key, v);
        v
    }
}

/// Paving in slabs `size` m long and wide, their length along `bearing`
/// (degrees clockwise from north) and their rows starting at `origin`,
/// each a tone of its own up to `vary` lighter or darker. With `bond`,
/// every other row is set half a slab along, as bricks are.
#[derive(Clone, Copy, Debug)]
pub struct Slabs {
    pub bearing: f64,
    pub origin: DVec2,
    pub size: [f64; 2],
    pub vary: f64,
    pub bond: bool,
}

impl Slabs {
    /// The parts of the polygon `outline`, split into `triangles`, in each
    /// slab and in the box from `lo` to `hi`, with the slab's place and
    /// color. A slab wholly inside is laid whole; only slabs the outline's
    /// edges cross are cut. Slabs are counted from `origin`, so they line
    /// up across tiles.
    fn pieces(
        &self,
        outline: &[DVec2],
        triangles: &[Vec<DVec2>],
        [lo, hi]: [DVec2; 2],
        color: Color,
    ) -> Vec<(Vec<DVec2>, [i64; 2], Color)> {
        let b = self.bearing.to_radians();
        let along = DVec2::new(b.sin(), -b.cos());
        let across = along.perp();
        let [length, width] = self.size;
        let o = self.origin;
        let salt =
            (o.x.to_bits() ^ o.y.to_bits().rotate_left(29)).wrapping_mul(0x2545_f491_4f6c_dd1d);
        let shift = |row: i64| if self.bond && row % 2 != 0 { 0.5 } else { 0.0 };
        // Slab coordinates: along in slab lengths, across in rows.
        let s = |p: DVec2| (p - o).dot(along) / length;
        let t = |p: DVec2| (p - o).dot(across) / width;
        let slab_of = |p: DVec2, row: i64| (s(p) - shift(row)).floor() as i64;
        let mut edge = HashSet::new();
        for k in 0..outline.len() {
            let (a, b) = (outline[k], outline[(k + 1) % outline.len()]);
            let steps = (a.distance(b) / (length.min(width) / 2.0)).ceil().max(1.0) as usize;
            for n in 0..=steps {
                let p = a.lerp(b, n as f64 / steps as f64);
                let row = t(p).floor() as i64;
                for r in row - 1..=row + 1 {
                    let slab = slab_of(p, r);
                    edge.extend((slab - 1..=slab + 1).map(|k| (k, r)));
                }
            }
        }
        let range = |f: &dyn Fn(DVec2) -> f64| {
            let (a, b) = outline.iter().fold((f64::MAX, f64::MIN), |(a, b), &p| {
                (a.min(f(p)), b.max(f(p)))
            });
            a.floor() as i64 - 1..=b.floor() as i64
        };
        let ring = [outline.to_vec()];
        // A convex outline cuts a slab once, not once for each triangle.
        let n = outline.len();
        let turns: Vec<f64> = (0..n)
            .map(|k| {
                let (a, b, c) = (outline[k], outline[(k + 1) % n], outline[(k + 2) % n]);
                (b - a).perp_dot(c - b)
            })
            .collect();
        let convex = turns.iter().all(|&t| t <= 0.0) || turns.iter().all(|&t| t >= 0.0);
        let winding = turns.iter().sum::<f64>().signum();
        let whole = |mut p: Vec<DVec2>| {
            for k in 0..n {
                let (a, b) = (outline[k], outline[(k + 1) % n]);
                p = cut(p, |q| winding * (b - a).perp_dot(q - a));
            }
            p
        };
        let mut pieces = Vec::new();
        for row in range(&t) {
            for k in range(&s) {
                let u0 = (k as f64 + shift(row)) * length;
                let v0 = row as f64 * width;
                let at = |u: f64, v: f64| o + along * u + across * v;
                let mut quad = vec![
                    at(u0, v0),
                    at(u0 + length, v0),
                    at(u0 + length, v0 + width),
                    at(u0, v0 + width),
                ];
                // Counter-clockwise seen from above, as triangles are.
                if (quad[1] - quad[0]).perp_dot(quad[2] - quad[0]) > 0.0 {
                    quad.reverse();
                }
                let parts: Vec<Vec<DVec2>> = if !edge.contains(&(k, row)) {
                    if !inside(&ring, at(u0 + length / 2.0, v0 + width / 2.0)) {
                        continue;
                    }
                    vec![quad]
                } else if convex {
                    vec![whole(quad)]
                } else {
                    let within = |p: Vec<DVec2>| {
                        let p = cut(p, |q| (q - o).dot(along) - u0);
                        let p = cut(p, |q| u0 + length - (q - o).dot(along));
                        let p = cut(p, |q| (q - o).dot(across) - v0);
                        cut(p, |q| v0 + width - (q - o).dot(across))
                    };
                    triangles.iter().map(|tri| within(tri.clone())).collect()
                };
                let seed = (k as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ row as u64 ^ salt;
                let tone = 1.0 + self.vary * (2.0 * super::roads::hash(seed) - 1.0);
                let color = super::landcover::shade(color, tone);
                for part in parts {
                    let part = clip(part, lo, hi);
                    if !part.is_empty() {
                        pieces.push((part, [k, row], color));
                    }
                }
            }
        }
        pieces
    }
}

/// A point of the plan in world meters.
pub fn point([x, z]: [f32; 2]) -> DVec2 {
    DVec2::new(f64::from(x), f64::from(z))
}

fn bounds(points: impl Iterator<Item = DVec2>) -> (DVec2, DVec2) {
    points.fold((DVec2::INFINITY, DVec2::NEG_INFINITY), |(lo, hi), p| {
        (lo.min(p), hi.max(p))
    })
}

/// The part of a convex polygon inside the box from `lo` to `hi`, in the
/// same order.
fn clip(polygon: Vec<DVec2>, lo: DVec2, hi: DVec2) -> Vec<DVec2> {
    let polygon = cut(polygon, |p| p.x - lo.x);
    let polygon = cut(polygon, |p| hi.x - p.x);
    let polygon = cut(polygon, |p| p.y - lo.y);
    cut(polygon, |p| hi.y - p.y)
}

/// The part of a convex polygon where `side` is not negative, in the same
/// order; empty if that has no area.
fn cut(polygon: Vec<DVec2>, side: impl Fn(DVec2) -> f64) -> Vec<DVec2> {
    let n = polygon.len();
    let mut kept = Vec::with_capacity(n + 1);
    for k in 0..n {
        let (a, b) = (polygon[k], polygon[(k + 1) % n]);
        let (da, db) = (side(a), side(b));
        if da >= 0.0 {
            kept.push(a);
        }
        // Points on the line are kept as they are, not again as crossings.
        if (da > 0.0 && db < 0.0) || (da < 0.0 && db > 0.0) {
            kept.push(a + (b - a) * (da / (da - db)));
        }
    }
    if kept.len() < 3 {
        kept.clear();
    }
    kept
}

#[cfg(test)]
mod tests {
    use super::*;
    use pitstop_map::tile::HeightGrid;

    /// A tile of the campus on ground sloping up to the east, 1 m in 100.
    fn sloping(tx: i32, tz: i32) -> Tile {
        let n = 129;
        let x0 = f64::from(tx) * TILE_SIZE;
        Tile {
            tx,
            tz,
            terrain: HeightGrid {
                n: n as u16,
                cell: 4.0,
                heights: (0..n * n)
                    .map(|k| (25.0 + (x0 + (k % n) as f64 * 4.0) / 100.0) as f32)
                    .collect(),
            },
            buildings: Vec::new(),
            trees: Vec::new(),
            lights: Vec::new(),
            areas: Vec::new(),
            rails: Vec::new(),
        }
    }

    fn lot(tile: &Tile) -> Lot<'_> {
        Lot {
            tile,
            corner: corner((tile.tx, tile.tz)),
            want: Want::Meshes(DVec3::ZERO),
            ground: Geometry::new(DVec3::ZERO),
            detail: Geometry::new(DVec3::ZERO),
            outlines: Vec::new(),
            posts: Vec::new(),
            trees: Vec::new(),
            lights: Vec::new(),
        }
    }

    /// The area of the ground's triangles seen from above.
    fn area(g: &Geometry) -> f64 {
        g.indices
            .chunks(3)
            .map(|t| {
                let [a, b, c] = [0, 1, 2].map(|k| {
                    let p = g.positions[t[k] as usize];
                    DVec2::new(f64::from(p[0]), f64::from(p[2]))
                });
                -(b - a).perp_dot(c - a) / 2.0
            })
            .sum()
    }

    #[test]
    fn a_surface_is_cut_at_the_tile_edge_and_follows_the_ground() {
        // A 40 by 20 m square across the edge between tiles 1 and 2.
        let square = [
            (1004.0, 10.0),
            (1044.0, 10.0),
            (1044.0, 30.0),
            (1004.0, 30.0),
        ]
        .map(|(x, z)| DVec2::new(x, z));
        for (tx, inside) in [(1, 20.0 * 20.0), (2, 20.0 * 20.0)] {
            let tile = sloping(tx, 0);
            let mut lot = lot(&tile);
            lot.lay(&square, 0.03, Color::WHITE);
            let g = &lot.ground;
            // Counter-clockwise seen from above, so facing up.
            assert!((area(g) - inside).abs() < 1e-3, "{}", area(g));
            for p in &g.positions {
                let (x, y) = (f64::from(p[0]), f64::from(p[1]));
                let edge = 1024.0;
                assert!(if tx == 1 {
                    x <= edge + 1e-3
                } else {
                    x >= edge - 1e-3
                });
                assert!((y - (25.03 + x / 100.0)).abs() < 1e-3, "{p:?}");
            }
            // Each triangle lies on one of the terrain's.
            for t in g.indices.chunks(3) {
                for k in 0..3 {
                    let [a, b] =
                        [t[k], t[(k + 1) % 3]].map(|i| Vec3::from(g.positions[i as usize]));
                    assert!(a.distance(b) <= 4.0 * 2f32.sqrt() + 1e-3);
                }
            }
        }
    }

    #[test]
    fn surfaces_lie_on_the_terrain_mesh_however_bumpy() {
        let mut tile = sloping(0, 0);
        for (k, h) in tile.terrain.heights.iter_mut().enumerate() {
            *h += ((k * 7919) % 13) as f32 * 0.07;
        }
        let mut lot = lot(&tile);
        let square =
            [(3.0, 5.0), (61.0, 2.0), (55.0, 47.0), (1.0, 50.0)].map(|(x, z)| DVec2::new(x, z));
        lot.lay(&square, 0.02, Color::WHITE);
        // Along the cells' edges the mesh is the samples blended.
        let on_edges = lot.ground.positions.iter().filter(|p| {
            [p[0], p[2]]
                .iter()
                .any(|&c| (c / 4.0 - (c / 4.0).round()).abs() < 1e-4)
        });
        let mut checked = 0;
        for p in on_edges {
            let (x, z) = (f64::from(p[0]), f64::from(p[2]));
            let want = tile.terrain.sample(x, z) + 0.02;
            assert!((f64::from(p[1]) - want).abs() < 1e-3, "{p:?} {want}");
            checked += 1;
        }
        assert!(checked > 100);
    }

    #[test]
    fn slabs_pave_the_whole_area_each_in_a_tone_of_its_own() {
        let tile = sloping(0, 0);
        let mut lot = lot(&tile);
        let square =
            [(10.0, 10.0), (20.0, 10.0), (20.0, 20.0), (10.0, 20.0)].map(|(x, z)| DVec2::new(x, z));
        let slabs = Slabs {
            bearing: 30.0,
            origin: DVec2::new(3.0, 1.0),
            size: [1.5, 1.5],
            vary: 0.05,
            bond: true,
        };
        lot.pave(&square, 0.04, Color::WHITE, slabs);
        assert!(
            (area(&lot.ground) - 100.0).abs() < 1e-3,
            "{}",
            area(&lot.ground)
        );
        let mut tones: Vec<u32> = lot
            .ground
            .colors
            .iter()
            .map(|c| (c[0] * 1e4) as u32)
            .collect();
        tones.sort_unstable();
        tones.dedup();
        assert!(tones.len() > 40, "{}", tones.len());
        for p in &lot.ground.positions {
            let want = 25.04 + f64::from(p[0]) / 100.0;
            assert!((f64::from(p[1]) - want).abs() < 1e-3);
        }
    }

    #[test]
    fn the_campus_ground_keeps_to_its_budget() {
        let mut triangles = [0; 3];
        for (tx, tz) in [(0, -1), (1, -1), (2, -1), (0, 0), (1, 0), (2, 0)] {
            let tile = sloping(tx, tz);
            build(&tile, DVec3::ZERO, &mut |part, g: Geometry| {
                triangles[usize::from(part == Part::Detail)] += g.indices.len() / 3
            });
            // The shrubs, roses and hedges share the detail mesh and have a
            // budget of their own; the trees are drawn with the street's.
            let mut planting = lot(&tile);
            plants::build(&mut planting);
            triangles[1] -= planting.detail.indices.len() / 3;
            triangles[2] += planting.detail.indices.len() / 3;
        }
        println!("campus: {triangles:?} ground, solid and planting triangles");
        assert!(triangles[0] < 200_000 && triangles[1] < 50_000 && triangles[2] < 40_000);
    }

    #[test]
    fn a_thing_belongs_to_one_lot() {
        let (a, b) = (sloping(1, 0), sloping(2, 0));
        let owners = |p| [lot(&a).owns(p), lot(&b).owns(p)];
        assert_eq!(owners([1023.9, 5.0]), [true, false]);
        assert_eq!(owners([1024.1, 5.0]), [false, true]);
    }

    #[test]
    fn the_campus_adds_to_its_tiles_only() {
        struct Flat;
        impl WorldSource for Flat {
            fn graph(&self) -> Arc<RoadGraph> {
                Arc::default()
            }
            fn tile(&self, tx: i32, tz: i32) -> Option<Tile> {
                Some(sloping(tx, tz))
            }
        }
        let grounds = Grounds::new(Flat);
        // The campus spans tiles 0 to 2 east and -1 to 0 south.
        let campus: Vec<Tile> = [(0, -1), (1, -1), (2, -1), (0, 0), (1, 0), (2, 0)]
            .iter()
            .map(|&(tx, tz)| grounds.tile(tx, tz).unwrap())
            .collect();
        assert!(campus.iter().any(|t| !t.trees.is_empty()));
        assert!(campus.iter().any(|t| !t.lights.is_empty()));
        let far = grounds.tile(-3, 2).unwrap();
        assert!(far.trees.is_empty() && far.lights.is_empty());
        let (tx, tz) = tile_of(606.0, -33.0);
        let tower_hall = grounds.tile(tx, tz).unwrap();
        let mut meshes = Vec::new();
        build(&tower_hall, DVec3::ZERO, &mut |part, g: Geometry| {
            meshes.push((part, g.indices.len()))
        });
        assert!(meshes.iter().any(|&(p, n)| p == Part::Campus && n > 0));
    }
}
