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
//! [`LAYERS`]: `ground.rs` lays the paving, lawns, paths, water, steps and
//! low walls; `plants.rs` the trees, hedges and beds; `objects.rs` what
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

mod gates;
mod ground;
mod objects;
// Generated: one feature a line.
#[rustfmt::skip]
mod osm;
mod plan;
mod plants;

use super::landmarks::kit::Kit;
use super::shape::triangulate;
use super::{corner, Geometry, Part, WorldSource};
use bevy::{
    math::{DVec2, DVec3},
    prelude::*,
};
use pitstop_map::{
    graph::RoadGraph,
    tile::{tile_of, LightPole, Neighborhood, Tile, Tree, TreeKind, TILE_SIZE},
};
use std::collections::HashMap;
use std::sync::Arc;

/// Every layer, in the order they draw.
const LAYERS: &[fn(&mut Lot)] = &[ground::build, plants::build, objects::build, gates::build];

/// A map with the campus on it.
pub struct Grounds<S>(pub S);

impl<S: WorldSource> WorldSource for Grounds<S> {
    fn graph(&self) -> Arc<RoadGraph> {
        self.0.graph()
    }

    fn tile(&self, tx: i32, tz: i32) -> Option<Tile> {
        let mut tile = self.0.tile(tx, tz)?;
        let added = Lot::run(&tile, Want::Data).map(|lot| (lot.trees, lot.lights));
        if let Some((trees, lights)) = added {
            tile.trees.extend(trees);
            tile.lights.extend(lights);
        }
        Some(tile)
    }

    fn neighborhoods(&self) -> Arc<Vec<Neighborhood>> {
        self.0.neighborhoods()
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
        if !matches!(self.want, Want::Meshes(_)) || outline.len() < 3 {
            return;
        }
        let lo = DVec2::new(self.corner.x, self.corner.z);
        let hi = lo + TILE_SIZE;
        let (a, b) = bounds(outline.iter().copied());
        if b.x < lo.x || b.y < lo.y || a.x > hi.x || a.y > hi.y {
            return;
        }
        let grid = &self.tile.terrain;
        let (cell, last) = (f64::from(grid.cell), i64::from(grid.n) - 2);
        let at = |v: f64| ((v / cell).floor() as i64).clamp(0, last);
        let mut shared = HashMap::new();
        for [i, j, k] in triangulate(outline) {
            let triangle = [outline[i], outline[j], outline[k]];
            let (a, b) = bounds(triangle.into_iter());
            let (a, b) = (a - lo, b - lo);
            for cj in at(a.y)..=at(b.y) {
                for ci in at(a.x)..=at(b.x) {
                    let near = lo + DVec2::new(ci as f64, cj as f64) * cell;
                    let piece = clip(triangle.to_vec(), near, near + cell);
                    // The terrain's two triangles in this cell, either side
                    // of the diagonal from its north-west corner.
                    for side in [1.0, -1.0] {
                        let half = cut(piece.clone(), |p| side * ((p.y - near.y) - (p.x - near.x)));
                        for n in 1..half.len().saturating_sub(1) {
                            let [p, q, r] = [half[0], half[n], half[n + 1]]
                                .map(|p| self.vertex(&mut shared, p, (ci, cj), side, lift, color));
                            self.ground.triangle(p, q, r);
                        }
                    }
                }
            }
        }
    }

    /// The vertex of a surface at `p`, on the terrain's triangle in cell
    /// `(i, j)` on `side` of its diagonal, shared with the surface's other
    /// triangles there.
    fn vertex(
        &mut self,
        shared: &mut HashMap<[i64; 2], u32>,
        p: DVec2,
        (i, j): (i64, i64),
        side: f64,
        lift: f64,
        color: Color,
    ) -> u32 {
        let key = [(p.x * 1e3).round() as i64, (p.y * 1e3).round() as i64];
        if let Some(&v) = shared.get(&key) {
            return v;
        }
        let grid = &self.tile.terrain;
        let n = usize::from(grid.n);
        let h =
            |di: usize, dj: usize| f64::from(grid.heights[(j as usize + dj) * n + i as usize + di]);
        let cell = f64::from(grid.cell);
        let u = (p.x - self.corner.x) / cell - i as f64;
        let v = (p.y - self.corner.z) / cell - j as f64;
        // As the terrain mesh splits its cells, so surfaces lie a constant
        // `lift` over it however far they reach.
        let y = if side > 0.0 {
            h(0, 0) + (h(1, 1) - h(0, 1)) * u + (h(0, 1) - h(0, 0)) * v
        } else {
            h(0, 0) + (h(1, 0) - h(0, 0)) * u + (h(1, 1) - h(1, 0)) * v
        };
        let at = DVec3::new(p.x, y + lift, p.y);
        let tone = 0.93 + 0.14 * super::landcover::noise(at, 2.5);
        let shaded = super::landcover::shade(color, tone);
        let v = self.ground.vertex(at, Vec3::Y, p.as_vec2(), shaded);
        shared.insert(key, v);
        v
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
        if (da >= 0.0) != (db >= 0.0) {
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
        let grounds = Grounds(Flat);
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
