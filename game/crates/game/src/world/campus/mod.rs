//! The university campus: its grounds drawn to about a meter, and what
//! stands on them. Its buildings are landmarks (`super::landmarks`);
//! everything else between them is here.
//!
//! # Where things are
//!
//! Positions are world meters `[x, z]`, x east and z south of latitude
//! 37.3350, longitude -121.8900, as [`pitstop_core::geo::to_local`] gives
//! them, so the numbers match `--fly --at` and the car's save. Heights are
//! meters above the ground under the thing. The grounds are in precincts
//! ([`PRECINCTS`]): the main campus, whose ground plan from OpenStreetMap
//! is `osm.rs`, and the South Campus, `south.rs`, both written by `osm.py`
//! (their headers say how), and two downtown parks, `park.rs` and
//! `plaza.rs`; things placed by hand from the aerial imagery
//! go in the file of the layer that draws them, in the same meters, each
//! with a comment saying what it is. To measure a spot, take a picture from
//! the air with the fly camera, or read it off the USGS aerial imagery
//! (NAIP) through `to_local`.
//!
//! # How it draws
//!
//! The map streams in 512 m tiles. For each tile a precinct touches, each
//! of its layers is run on a [`Lot`], the part of the grounds in that
//! tile, three times: when the tile is read, for the trees and lamps it
//! adds to the tile (drawn by the street props and hit by the car like the
//! street's); when the tile's meshes are built; and when the tile is added
//! to the car's world, for what stops the car. A layer does the same each
//! time; the lot keeps what is wanted then.
//!
//! - Surfaces laid on the ground (`lot.lay`) show as far as the near
//!   terrain, 700 m from the tile's middle; beyond, the map's own ground
//!   cover stands in for them. The ground shader (`world/ground.wesl`)
//!   draws each in its [`Finish`]: the paving, and the slabs it is laid in.
//! - Solid things (`lot.kit`, then `lot.keep`) show within 350 m, as a
//!   landmark's small parts do, and cast shadows.
//! - Trees and lamps (`lot.tree`, `lot.lamp`) join the map's.
//!
//! # Adding to it
//!
//! A layer is a file with `pub fn build(lot: &mut Lot)`, listed in a
//! precinct's layers: `ground.rs` lays the paving, lawns, paths and water;
//! `steps.rs` raises the steps and low walls; `fences.rs` the fences, open
//! at their gates; `plants.rs` the trees,
//! hedges and beds; `objects.rs` what
//! stands on the ground: gates, lamps, benches, signs. Add a file rather
//! than growing another's. A layer that serves more than one precinct reads
//! the plan of the one running from `lot.precinct()`. A new precinct is a
//! plan written by `osm.py` and an entry in [`PRECINCTS`]. Make a thing
//! that stands at one point only in the lot that [`Lot::owns`] it, so one
//! on a tile's edge is not made twice; lay areas and lines whole, and the
//! lot cuts them to its tile.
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
//! Gate, `--fly --at 552,28.2,198,-60,0`. The South Campus from the air:
//! `--fly --at 1990,420,1560,0,-89.9`. Plaza de San José from the air:
//! `--fly --at 40,300,310,0,-89.9`.

mod banks;
mod entrances;
mod fences;
mod gates;
mod goals;
mod ground;
mod lamps;
mod margin;
mod monuments;
mod objects;
// Generated: one feature a line.
#[rustfmt::skip]
mod osm;
mod park;
mod paseo;
pub mod people;
mod plan;
#[rustfmt::skip]
mod planted;
#[rustfmt::skip]
mod planted_south;
mod planters;
mod plants;
mod plaza;
#[rustfmt::skip]
mod south;
mod steps;

pub use fences::chain_link;
pub use objects::{lots, placed, sample as sample_object, spawn, Placed};

use super::decks::Decks;
use super::ground::Paving;
use super::landmarks::kit::Kit;
use super::props::POLE;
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
use plan::{Area, Cover, Line, Point};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

/// A part of the university's grounds: its ground plan, and the layers
/// that draw it, in order.
pub struct Precinct {
    pub outline: &'static [[f32; 2]],
    pub areas: &'static [Area],
    pub lines: &'static [Line],
    pub points: &'static [Point],
    /// The trees the planting plants there.
    pub trees: &'static [plants::Plant],
    /// Planted ground seen from the air that the plan lacks, in layers
    /// laid each over the last and under the plan's own areas.
    pub seen: &'static [&'static [Area]],
    /// The landings of pavers before its buildings' doors, and the walks of
    /// them out to paving (`planted.py`): each one's middle, its length and
    /// width, and the bearing of its length.
    pub landings: &'static [([f32; 2], [f32; 2], f32)],
    /// Plain concrete laid as the landings are: aprons before service doors,
    /// each its length along its wall, and walks straight out from those
    /// and from doors that face ground the map does not pave.
    pub aprons: &'static [([f32; 2], [f32; 2], f32)],
    pub walks: &'static [([f32; 2], [f32; 2], f32)],
    /// What covers the grounds between the plan's areas, if not the map's
    /// own ground cover.
    pub base: Option<Cover>,
    layers: &'static [fn(&mut Lot)],
}

/// Every precinct; the main campus first.
const PRECINCTS: &[Precinct] = &[
    Precinct {
        outline: osm::PRECINCT,
        areas: osm::AREAS,
        lines: osm::LINES,
        points: osm::POINTS,
        trees: plants::data::TREES,
        seen: planted::LAYERS,
        landings: planted::LANDINGS,
        aprons: planted::APRONS,
        walks: planted::WALKS,
        base: Some(Cover::Concrete),
        layers: &[
            ground::build,
            steps::build,
            planters::build,
            banks::build,
            entrances::build,
            plants::build,
            objects::build,
            lamps::build,
            gates::build,
            monuments::build,
        ],
    },
    // The South Campus: fields, courts, lots and paths round the stadium
    // and the garage, which are landmarks, on the map's own ground.
    Precinct {
        outline: south::PRECINCT,
        areas: south::AREAS,
        lines: south::LINES,
        points: south::POINTS,
        trees: plants::south::TREES,
        seen: &[],
        landings: planted_south::LANDINGS,
        aprons: planted_south::APRONS,
        walks: planted_south::WALKS,
        base: None,
        layers: &[
            ground::build,
            steps::build,
            fences::build,
            goals::build,
            lamps::build,
            plants::build_south,
        ],
    },
    park::PRECINCT,
    plaza::PRECINCT,
];

/// A map with the campus on it: its tiles with the campus's trees and
/// lamps, and without the trees and poles that would reach up through a
/// bridge, and its streets with the campus's driveways, so their walks
/// leave gaps where the malls and drives meet them.
pub struct Grounds<S> {
    map: S,
    graph: Arc<RoadGraph>,
}

impl<S: WorldSource> Grounds<S> {
    pub fn new(mut map: S) -> Self {
        let mut graph = (*map.graph()).clone().file();
        graph.driveways = entrances::driveways(&graph);
        ground::read_walks(&graph);
        let graph = Arc::new(graph);
        map.keep(graph.clone());
        Self { map, graph }
    }
}

impl<S: WorldSource> WorldSource for Grounds<S> {
    fn graph(&self) -> Arc<RoadGraph> {
        self.graph.clone()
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
        let graph = self.graph();
        let decks = Decks::over(&graph, (tx, tz));
        // The trunks of trees are about as thick as a pole.
        let block = |foot, height: f32| decks.block(foot, POLE.into(), height.into());
        (tile.trees).retain(|t| !block(t.pos, t.height));
        (tile.lights).retain(|l| !block(l.pos, l.height));
        Some(tile)
    }

    fn plain_tile(&self, tx: i32, tz: i32) -> Option<Tile> {
        self.map.tile(tx, tz)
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
        add(Part::Mesh, lot.mesh);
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

/// Whether the ground point `p` lies on the university's grounds: inside
/// the outline of one of its precincts.
pub fn on_grounds(p: DVec2) -> bool {
    PRECINCTS.iter().any(|precinct| {
        let ring: Vec<DVec2> = precinct.outline.iter().map(|&q| point(q)).collect();
        inside(&[ring], p)
    })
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
    precinct: &'static Precinct,
    ground: Geometry,
    detail: Geometry,
    /// The chain link of fences, seen through.
    mesh: Geometry,
    outlines: Vec<Vec<DVec2>>,
    posts: Vec<(DVec2, f64)>,
    trees: Vec<Tree>,
    lights: Vec<LightPole>,
}

impl<'a> Lot<'a> {
    /// Runs the layers of each precinct that reaches `tile`, if any does.
    fn run(tile: &'a Tile, want: Want) -> Option<Lot<'a>> {
        let corner = corner((tile.tx, tile.tz));
        let far = DVec2::new(corner.x, corner.z) + TILE_SIZE;
        let middle = match want {
            Want::Meshes(middle) => middle,
            _ => corner,
        };
        let mut lot = None;
        for precinct in PRECINCTS {
            let (lo, hi) = bounds(precinct.outline.iter().map(|&p| point(p)));
            if hi.x < corner.x || hi.y < corner.z || lo.x > far.x || lo.y > far.y {
                continue;
            }
            let lot = lot.get_or_insert_with(|| Lot {
                tile,
                corner,
                want,
                precinct,
                ground: Geometry::new(middle),
                detail: Geometry::new(middle),
                mesh: Geometry::new(middle),
                outlines: Vec::new(),
                posts: Vec::new(),
                trees: Vec::new(),
                lights: Vec::new(),
            });
            lot.precinct = precinct;
            for layer in precinct.layers {
                layer(lot);
            }
        }
        lot
    }

    /// Hangs a panel of see-through mesh, chain link or a net, with four
    /// corners, each a ground point and a height in world meters, its
    /// diamonds counted along its first edge and across it, its wire the
    /// chain link's grey times `shade`.
    pub fn net(&mut self, corners: [(DVec2, f64); 4], shade: Color) {
        if !matches!(self.want, Want::Meshes(_)) {
            return;
        }
        const LINK: f64 = 0.05;
        let at = corners.map(|(p, y)| DVec3::new(p.x, y, p.y));
        let e1 = (at[1] - at[0]).normalize_or_zero();
        let e2 = (at[3] - at[0] - e1 * (at[3] - at[0]).dot(e1)).normalize_or_zero();
        let normal = e1.cross(e2).as_vec3();
        let quad = at.map(|p| {
            let d = p - at[0];
            let uv = Vec2::new((d.dot(e1) / LINK) as f32, (d.dot(e2) / LINK) as f32);
            self.mesh.vertex(p, normal, uv, shade)
        });
        self.mesh.quad(quad);
    }

    /// The precinct whose layers are running.
    pub fn precinct(&self) -> &'static Precinct {
        self.precinct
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
    /// meters over the ground, in `finish`, cut to this lot's tile. Later
    /// surfaces should lie higher than those they cover. A bed's or lawn's
    /// corners carry its edges, for the margin the shader draws inside them.
    pub fn lay(&mut self, outline: &[DVec2], lift: f64, finish: Finish) {
        self.lay_edged(outline, lift, finish, || vec![true; outline.len()]);
    }

    /// Lays a surface as [`Lot::lay`] does, a bed's or lawn's margin running
    /// along only the edges `edged` gives (the `k`th from the `k`th corner),
    /// worked out only if the surface reaches this lot's tile.
    pub fn lay_edged(
        &mut self,
        outline: &[DVec2],
        lift: f64,
        finish: Finish,
        edged: impl FnOnce() -> Vec<bool>,
    ) {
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
        let edges = matches!(finish.paving, Paving::Bed | Paving::Lawn)
            .then(|| margin::Edges::new(outline, edged()));
        let mut shared = HashMap::new();
        for piece in self.terrain_pieces(outline, &triangles) {
            for n in 1..piece.len().saturating_sub(1) {
                let corners = [piece[0], piece[n], piece[n + 1]];
                let edges = edges.as_ref().map(|e| (e, e.near(corners)));
                let [p, q, r] = corners.map(|p| self.vertex(&mut shared, p, lift, finish, edges));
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
    /// with the surface's other triangles that read the same bed edges, if
    /// it is a bed's.
    fn vertex(
        &mut self,
        shared: &mut HashMap<([i64; 2], Option<margin::Near>), u32>,
        p: DVec2,
        lift: f64,
        finish: Finish,
        edges: Option<(&margin::Edges, margin::Near)>,
    ) -> u32 {
        let key = (
            [(p.x * 1e3).round() as i64, (p.y * 1e3).round() as i64],
            edges.map(|e| e.1),
        );
        if let Some(&v) = shared.get(&key) {
            return v;
        }
        let at = DVec3::new(p.x, self.mesh_height(p) + lift, p.y);
        let (uv, color) = match edges {
            Some((edges, near)) => {
                let [l1, s1, l2, s2, l3] = edges.at(p, near);
                let uv = DVec2::new(l1, s1).as_vec2();
                (uv, super::ground::campus(finish.paving, [l2, s2], l3))
            }
            None => (finish.frame(p), finish.color()),
        };
        let v = self.ground.vertex(at, Vec3::Y, uv, color);
        shared.insert(key, v);
        v
    }
}

/// How a surface is finished: in the ground shader's `paving`, laid in
/// slabs `size` m long and wide (none at zero), their length along
/// `bearing` (degrees clockwise from north), counted from `origin`; for
/// rings, `origin` is the plaza's middle.
#[derive(Clone, Copy, Debug)]
pub struct Finish {
    pub paving: Paving,
    pub bearing: f64,
    pub origin: DVec2,
    pub size: [f64; 2],
}

impl Finish {
    /// Meters from `origin` to `p`, along the slabs and across them, which
    /// the shader lays the paving in.
    fn frame(&self, p: DVec2) -> Vec2 {
        let b = self.bearing.to_radians();
        let along = DVec2::new(b.sin(), -b.cos());
        let d = p - self.origin;
        DVec2::new(d.dot(along), d.dot(along.perp())).as_vec2()
    }

    /// What the shader reads from a vertex's color: the paving, the slabs'
    /// size, and a number from `origin` that varies their tones.
    fn color(&self) -> Color {
        let o = self.origin;
        let seed =
            (o.x.to_bits() ^ o.y.to_bits().rotate_left(29)).wrapping_mul(0x2545_f491_4f6c_dd1d);
        super::ground::campus(self.paving, self.size, (seed >> 52) as f64)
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
            precinct: &PRECINCTS[0],
            ground: Geometry::new(DVec3::ZERO),
            detail: Geometry::new(DVec3::ZERO),
            mesh: Geometry::new(DVec3::ZERO),
            outlines: Vec::new(),
            posts: Vec::new(),
            trees: Vec::new(),
            lights: Vec::new(),
        }
    }

    fn plain() -> Finish {
        Finish {
            paving: Paving::Concrete,
            bearing: 0.0,
            origin: DVec2::ZERO,
            size: [0.0; 2],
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
            lot.lay(&square, 0.03, plain());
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
        lot.lay(&square, 0.02, plain());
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
    fn paving_is_laid_in_its_slabs_frame() {
        let tile = sloping(0, 0);
        let mut lot = lot(&tile);
        let square =
            [(10.0, 10.0), (20.0, 10.0), (20.0, 20.0), (10.0, 20.0)].map(|(x, z)| DVec2::new(x, z));
        // Slabs running east from x = 3.
        let finish = Finish {
            paving: Paving::Brick,
            bearing: 90.0,
            origin: DVec2::new(3.0, 1.0),
            size: [0.2, 0.1],
        };
        lot.lay(&square, 0.04, finish);
        let g = &lot.ground;
        assert!((area(g) - 100.0).abs() < 1e-3, "{}", area(g));
        for ((p, uv), color) in g.positions.iter().zip(&g.uvs).zip(&g.colors) {
            // Along east, across south.
            assert!((uv[0] - (p[0] - 3.0)).abs() < 1e-4, "{p:?} {uv:?}");
            assert!((uv[1] - (p[2] - 1.0)).abs() < 1e-4, "{p:?} {uv:?}");
            assert_eq!(color[..3], [2.0, 0.2, 0.1]);
            assert!((f64::from(p[1]) - (25.04 + f64::from(p[0]) / 100.0)).abs() < 1e-3);
        }
    }

    #[test]
    fn a_bed_carries_its_distance_to_its_edge_across_every_triangle() {
        // An L of a bed 2 m wide, its inside corner turning into it.
        let outline = [
            (10.0, 10.0),
            (30.0, 10.0),
            (30.0, 12.0),
            (12.0, 12.0),
            (12.0, 26.0),
            (10.0, 26.0),
        ]
        .map(|(x, z)| DVec2::new(x, z));
        let tile = sloping(0, 0);
        let mut lot = lot(&tile);
        let bed = Finish {
            paving: Paving::Bed,
            ..plain()
        };
        lot.lay(&outline, 0.03, bed);
        let g = &lot.ground;
        let to_edge = |p: DVec2| {
            (0..outline.len())
                .map(|k| {
                    let (a, d) = (outline[k], outline[(k + 1) % outline.len()] - outline[k]);
                    p.distance(a + d * ((p - a).dot(d) / d.length_squared()).clamp(0.0, 1.0))
                })
                .fold(f64::INFINITY, f64::min)
        };
        let mut checked = 0;
        for t in g.indices.chunks(3) {
            let corner = |k: usize| {
                let i = t[k] as usize;
                let (p, uv, c) = (g.positions[i], g.uvs[i], g.colors[i]);
                (
                    DVec2::new(f64::from(p[0]), f64::from(p[2])),
                    [uv[0], uv[1], c[1], c[2], c[3]].map(f64::from),
                )
            };
            let corners = [corner(0), corner(1), corner(2)];
            // Points spread over the triangle, read as the shader reads them.
            for (a, b) in (1..6).flat_map(|a| (1..6 - a).map(move |b| (a, b))) {
                let w = [6 - a - b, a, b].map(|w| f64::from(w) / 6.0);
                let p: DVec2 = (0..3).map(|k| corners[k].0 * w[k]).sum();
                let v: Vec<f64> = (0..5)
                    .map(|j| (0..3).map(|k| corners[k].1[j] * w[k]).sum())
                    .collect();
                let read = v[0]
                    .hypot(v[1].max(0.0))
                    .min(v[2].hypot(v[3].max(0.0)))
                    .min(v[4].abs());
                let want = to_edge(p);
                if want < margin::MARGIN * 1.5 {
                    assert!((read - want).abs() < 0.02, "{p}: {read} for {want}");
                } else {
                    assert!(read > margin::MARGIN, "{p}: {read} for {want}");
                }
                checked += 1;
            }
        }
        assert!(checked > 100);
    }

    #[test]
    fn the_south_campus_ground_is_drawn_in_its_tiles() {
        let mut triangles = 0;
        for (tx, tz) in [(3, 2), (4, 2), (3, 3), (4, 3)] {
            build(&sloping(tx, tz), DVec3::ZERO, &mut |part, g: Geometry| {
                if part == Part::Campus {
                    triangles += g.indices.len() / 3;
                }
            });
        }
        println!("south campus: {triangles} ground triangles");
        assert!(triangles > 0 && triangles < 60_000);
    }

    #[test]
    fn the_campus_ground_keeps_to_its_budget() {
        let (mut triangles, mut corners) = ([0; 2], 0);
        for (tx, tz) in [(0, -1), (1, -1), (2, -1), (0, 0), (1, 0), (2, 0)] {
            build(&sloping(tx, tz), DVec3::ZERO, &mut |part, g: Geometry| {
                triangles[usize::from(part == Part::Detail)] += g.indices.len() / 3;
                if part == Part::Campus {
                    corners += g.vertex_count();
                }
            });
        }
        println!("campus: {triangles:?} ground and solid triangles, {corners} ground vertices");
        assert!(triangles[0] < 200_000 && triangles[1] < 50_000);
    }

    /// Writes, for `planted.py --doors`, the doors the landmarks of every
    /// precinct draw at ground level: a JSON list of `[x, z, facing,
    /// width, service]`, world meters and degrees, `service` 1 for a
    /// loading, roll-up or plant door and 0 for an entrance. `PITSTOP_PACK=<pack>
    /// PITSTOP_DOORS=<file> cargo test -p pitstop-game write_the_doors --
    /// --ignored`.
    #[test]
    #[ignore = "needs the downtown pack, and writes a file"]
    fn write_the_doors() {
        let pack = pitstop_map::pack::Pack::open(std::env::var("PITSTOP_PACK").unwrap()).unwrap();
        let grounds = Grounds::new(pack);
        let tiles: std::collections::BTreeSet<(i32, i32)> = PRECINCTS
            .iter()
            .flat_map(|precinct| {
                let (lo, hi) = bounds(precinct.outline.iter().map(|&p| point(p)));
                let ((x0, z0), (x1, z1)) = (tile_of(lo.x, lo.y), tile_of(hi.x, hi.y));
                (x0..=x1).flat_map(move |x| (z0..=z1).map(move |z| (x, z)))
            })
            .collect();
        use crate::world::landmarks::kit::Door;
        let doors: Vec<[f64; 5]> = tiles
            .into_iter()
            .filter_map(|(tx, tz)| grounds.tile(tx, tz))
            .flat_map(|tile| crate::world::landmarks::doors(&tile))
            .map(|(p, facing, width, kind)| {
                let service = f64::from(u8::from(kind == Door::Service));
                [p.x, p.y, facing, width, service]
            })
            .collect();
        println!("{} doors", doors.len());
        let text = serde_json::to_string(&doors).unwrap();
        std::fs::write(std::env::var("PITSTOP_DOORS").unwrap(), text).unwrap();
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
