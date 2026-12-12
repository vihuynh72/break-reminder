//! The ground under the wheels. On a road or in an intersection it is the
//! road surface; just past the road edge it blends into the terrain of the
//! loaded tiles. Bridge decks are levels of their own above that ground.
//! Paved, it is the street as drawn: the pavement, and walks behind curbs.

use crate::graph::RoadGraph;
use crate::index::{flat, Grid};
use crate::street::{Paving, LIFT};
use crate::tile::{tile_of, HeightGrid, Tile, TILE_SIZE};
use glam::{DVec2, DVec3};
use pitstop_core::ground::{Contact, Ground, Surface};
use std::{collections::HashMap, sync::Arc};

/// A tile's share of a paved ground: its heights and its walks.
#[derive(Debug, PartialEq)]
pub struct TilePart {
    id: (i32, i32),
    terrain: HeightGrid,
    walks: Option<crate::street::TileWalks>,
}

fn part_of(graph: &RoadGraph, paving: Option<&Paving>, tile: &Tile) -> TilePart {
    TilePart {
        id: (tile.tx, tile.tz),
        terrain: tile.terrain.clone(),
        walks: paving.and_then(|p| p.walks(graph, tile.tx, tile.tz)),
    }
}

/// Works out tiles' parts of a paved ground apart from it, so a tile's
/// loader thread can, and the ground only files them
/// ([`MapGround::insert_tile`]).
pub struct TilePlanner {
    graph: Arc<RoadGraph>,
    paving: Paving,
}

impl TilePlanner {
    pub fn new(graph: Arc<RoadGraph>) -> TilePlanner {
        TilePlanner {
            paving: Paving::new(&graph),
            graph,
        }
    }

    pub fn part(&self, tile: &Tile) -> TilePart {
        part_of(&self.graph, Some(&self.paving), tile)
    }
}

/// Meters past a road edge over which the road surface blends into the terrain.
pub const SKIRT: f64 = 3.0;
/// The farthest past a road edge that [`MapGround::road_near`] looks.
pub const REACH: f64 = 10.0;
/// Meters between the points used to measure a slope.
const PROBE: f64 = 0.5;
/// Road surfaces closer in height than this are one level, not stacked roads.
const SAME_LEVEL: f64 = 1.0;
/// A level up to this far above the height asked about is still the one
/// under a wheel: a tire that has dipped a few centimeters into a deck at a
/// seam keeps it rather than dropping to the ground just under it, m.
const CLIMB: f64 = 0.5;

pub struct MapGround {
    graph: Arc<RoadGraph>,
    terrain: HashMap<(i32, i32), HeightGrid>,
    pieces: Vec<Piece>,
    /// Pieces, by their boxes widened by half the road width and `REACH`.
    roads: Grid,
    /// One per node; the arms of node `n` are `arms[junctions[n].arms]`.
    junctions: Vec<Junction>,
    arms: Vec<Arm>,
    /// Nodes with an outline, by its box widened by `REACH`.
    junction_grid: Grid,
    /// The walks, on ground that is paved.
    paving: Option<Paving>,
}

/// One straight piece of a segment's centerline. The road is level across.
struct Piece {
    a: DVec3,
    b: DVec3,
    half: f64,
    bridge: bool,
}

impl Piece {
    /// The road height beside `p`, and how far `p` lies from the centerline.
    fn at(&self, p: DVec2) -> (f64, f64) {
        let (a, d) = (flat(self.a), flat(self.b) - flat(self.a));
        let t = ((p - a).dot(d) / d.length_squared().max(1e-9)).clamp(0.0, 1.0);
        (self.a.y + (self.b.y - self.a.y) * t, p.distance(a + d * t))
    }

    fn normal(&self) -> DVec3 {
        let along = self.b - self.a;
        DVec3::new(-along.z, 0.0, along.x)
            .cross(along)
            .normalize_or(DVec3::Y)
    }
}

/// The end of a road where it meets an intersection: the middle of the cut,
/// the vector from there to the road edge, and the road height.
struct Arm {
    end: DVec2,
    edge: DVec2,
    y: f64,
}

struct Junction {
    arms: (usize, usize),
    /// Every road meeting here is a bridge, so this is a deck too.
    elevated: bool,
}

#[derive(Clone, Copy)]
enum Road {
    Piece(u32),
    Junction(u32),
}

/// A ground-level road surface near a point.
#[derive(Clone, Copy)]
struct Near {
    road: Road,
    height: f64,
    /// Meters past its edge; 0 inside.
    outside: f64,
    /// Meters from its centerline; 0 for an intersection.
    center: f64,
}

impl MapGround {
    /// The street as it is drawn and driven on, with no tiles loaded yet:
    /// the pavement `LIFT` above the road's base, and the walks of
    /// [`crate::street`] behind their curbs, felt through a wheel.
    pub fn paved(graph: Arc<RoadGraph>) -> MapGround {
        let paving = Paving::new(&graph);
        MapGround {
            paving: Some(paving),
            ..MapGround::new(graph)
        }
    }

    /// The road's base, which the terrain is fitted to, with no tiles
    /// loaded yet, so no height anywhere.
    pub fn new(graph: Arc<RoadGraph>) -> MapGround {
        let mut pieces = Vec::new();
        for segment in &graph.segments {
            for w in segment.centerline.windows(2) {
                pieces.push(Piece {
                    a: w[0],
                    b: w[1],
                    half: f64::from(segment.width) / 2.0,
                    bridge: segment.bridge,
                });
            }
        }
        let boxes: Vec<_> = pieces
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let grow = DVec2::splat(p.half + REACH);
                (
                    i as u32,
                    flat(p.a.min(p.b)) - grow,
                    flat(p.a.max(p.b)) + grow,
                )
            })
            .collect();

        let (mut junctions, mut arms, mut outlines) = (Vec::new(), Vec::new(), Vec::new());
        for (n, node) in graph.nodes.iter().enumerate() {
            let first = arms.len();
            let mut bridges = 0;
            for (k, &s) in node.segments.iter().enumerate() {
                let segment = &graph.segments[s as usize];
                let c = &segment.centerline;
                if node.segments[..k].contains(&s) || c.len() < 2 {
                    continue;
                }
                let ends = [
                    (segment.from, c[0], c[1]),
                    (segment.to, c[c.len() - 1], c[c.len() - 2]),
                ];
                for (at, end, next) in ends {
                    if at as usize == n {
                        let along = (flat(next) - flat(end)).normalize_or_zero();
                        arms.push(Arm {
                            end: flat(end),
                            edge: along.perp() * f64::from(segment.width) / 2.0,
                            y: end.y,
                        });
                        bridges += usize::from(segment.bridge);
                    }
                }
            }
            let count = arms.len() - first;
            junctions.push(Junction {
                arms: (first, arms.len()),
                elevated: count > 0 && bridges == count,
            });
            if !node.outline.is_empty() {
                let lo = node
                    .outline
                    .iter()
                    .fold(DVec2::INFINITY, |lo, &p| lo.min(p));
                let hi = node
                    .outline
                    .iter()
                    .fold(DVec2::NEG_INFINITY, |hi, &p| hi.max(p));
                outlines.push((n as u32, lo - REACH, hi + REACH));
            }
        }
        MapGround {
            roads: Grid::new(16.0, &boxes),
            junction_grid: Grid::new(32.0, &outlines),
            pieces,
            junctions,
            arms,
            graph,
            terrain: HashMap::new(),
            paving: None,
        }
    }

    /// Height of the drawn road above its base.
    fn lift(&self) -> f64 {
        if self.paving.is_some() {
            LIFT
        } else {
            0.0
        }
    }

    pub fn add_tile(&mut self, tile: &Tile) {
        let part = self.tile_part(tile);
        self.insert_tile(part);
    }

    pub fn graph(&self) -> &RoadGraph {
        &self.graph
    }

    /// `tile`'s part of this ground, worked out without changing it.
    pub fn tile_part(&self, tile: &Tile) -> TilePart {
        part_of(&self.graph, self.paving.as_ref(), tile)
    }

    /// Joins a tile's part worked out by [`Self::tile_part`] or a
    /// [`TilePlanner`], as [`Self::add_tile`] would have.
    pub fn insert_tile(&mut self, part: TilePart) {
        self.terrain.insert(part.id, part.terrain);
        if let (Some(paving), Some(walks)) = (&mut self.paving, part.walks) {
            paving.insert(walks);
        }
    }

    pub fn remove_tile(&mut self, tx: i32, tz: i32) {
        self.terrain.remove(&(tx, tz));
        if let Some(paving) = &mut self.paving {
            paving.remove(tx, tz);
        }
    }

    /// The ground-level road or intersection surface at or near `(x, z)`,
    /// leaving out bridges: among the surfaces covering the point, the one
    /// with height nearest `near_y`, otherwise the one whose edge is nearest,
    /// within `reach` meters (at most [`REACH`]). Returns its height there and
    /// how many meters past its edge the point lies, 0 inside.
    pub fn road_near(&self, x: f64, z: f64, near_y: f64, reach: f64) -> Option<(f64, f64)> {
        self.near(x, z, near_y, reach)
            .map(|near| (near.height, near.outside))
    }

    fn near(&self, x: f64, z: f64, near_y: f64, reach: f64) -> Option<Near> {
        let p = DVec2::new(x, z);
        let mut best: Option<Near> = None;
        let mut consider = |c: Near| {
            let better = best.is_none_or(|b| match (c.outside <= 0.0, b.outside <= 0.0) {
                // On one level, such as where a piece's end overlaps the next
                // piece or an intersection, the nearest centerline wins.
                (true, true) if (c.height - b.height).abs() < SAME_LEVEL => c.center < b.center,
                (true, true) => (c.height - near_y).abs() < (b.height - near_y).abs(),
                _ => c.outside < b.outside,
            });
            if better {
                best = Some(c);
            }
        };
        for &i in self.roads.at(x, z) {
            let piece = &self.pieces[i as usize];
            let (height, center) = piece.at(p);
            if !piece.bridge && center - piece.half < reach {
                consider(Near {
                    road: Road::Piece(i),
                    height,
                    outside: (center - piece.half).max(0.0),
                    center,
                });
            }
        }
        for &n in self.junction_grid.at(x, z) {
            if self.junctions[n as usize].elevated {
                continue;
            }
            let outside = outline_distance(&self.graph.nodes[n as usize].outline, p);
            if outside < reach {
                consider(Near {
                    road: Road::Junction(n),
                    height: self.junction_height(n, p),
                    outside,
                    center: 0.0,
                });
            }
        }
        best
    }

    /// Heights blended from the roads meeting at node `n`, each weighted by
    /// the inverse square of the distance to its cut end, so the surface
    /// meets every road exactly.
    fn junction_height(&self, n: u32, p: DVec2) -> f64 {
        let (first, end) = self.junctions[n as usize].arms;
        let (mut sum, mut weight) = (0.0, 0.0);
        for arm in &self.arms[first..end] {
            let d = segment_distance(arm.end - arm.edge, arm.end + arm.edge, p);
            if d < 1e-6 {
                return arm.y;
            }
            let w = 1.0 / (d * d);
            (sum, weight) = (sum + w * arm.y, weight + w);
        }
        if weight > 0.0 {
            sum / weight
        } else {
            self.graph.nodes[n as usize].pos.y
        }
    }

    fn terrain(&self, x: f64, z: f64) -> Option<f64> {
        let (tx, tz) = tile_of(x, z);
        let grid = self.terrain.get(&(tx, tz))?;
        Some(grid.sample(x - f64::from(tx) * TILE_SIZE, z - f64::from(tz) * TILE_SIZE))
    }

    /// The height of the ground level: road surface, the blend past a road
    /// edge, or terrain.
    fn ground_height(&self, x: f64, z: f64, near_y: f64) -> Option<f64> {
        let terrain = self.terrain(x, z)?;
        Some(match self.near(x, z, near_y, SKIRT) {
            Some(near) => self.blend(near, terrain),
            None => terrain,
        })
    }

    /// Past a road's edge, from the road's surface into the terrain.
    fn blend(&self, near: Near, terrain: f64) -> f64 {
        let road = near.height + self.lift();
        road + (terrain - road) * near.outside / SKIRT
    }
}

/// The upward normal of a surface from its heights `PROBE` meters to each side.
fn slope_normal(h: impl Fn(f64, f64) -> f64) -> DVec3 {
    DVec3::new(
        h(-PROBE, 0.0) - h(PROBE, 0.0),
        2.0 * PROBE,
        h(0.0, -PROBE) - h(0.0, PROBE),
    )
    .normalize()
}

impl Ground for MapGround {
    fn contact(&self, x: f64, z: f64, near_y: f64) -> Option<Contact> {
        let terrain = self.terrain(x, z)?;
        let p = DVec2::new(x, z);
        let lift = self.lift();
        let mut best = match self.near(x, z, near_y, SKIRT) {
            Some(near) if near.outside <= 0.0 => Contact {
                height: near.height + lift,
                normal: match near.road {
                    Road::Piece(i) => self.pieces[i as usize].normal(),
                    Road::Junction(n) => {
                        slope_normal(|dx, dz| self.junction_height(n, p + DVec2::new(dx, dz)))
                    }
                },
                surface: Surface::Asphalt,
            },
            Some(near) => {
                let height = self.blend(near, terrain);
                Contact {
                    height,
                    normal: slope_normal(|dx, dz| {
                        self.ground_height(x + dx, z + dz, height).unwrap_or(height)
                    }),
                    surface: Surface::Grass,
                }
            }
            None => Contact {
                height: terrain,
                normal: slope_normal(|dx, dz| self.terrain(x + dx, z + dz).unwrap_or(terrain)),
                surface: Surface::Grass,
            },
        };
        if let Some(paving) = &self.paving {
            best = paving.felt(p, best, SAME_LEVEL);
        }
        // The highest level no more than `CLIMB` above `near_y`; with none
        // that low, the nearest.
        let better =
            |height: f64, best: f64| match (height <= near_y + CLIMB, best <= near_y + CLIMB) {
                (true, true) => height > best,
                (ok, best_ok) if ok != best_ok => ok,
                _ => (height - near_y).abs() < (best - near_y).abs(),
            };
        for &i in self.roads.at(x, z) {
            let piece = &self.pieces[i as usize];
            if !piece.bridge {
                continue;
            }
            let (height, center) = piece.at(p);
            let height = height + lift;
            if center <= piece.half && better(height, best.height) {
                best = Contact {
                    height,
                    normal: piece.normal(),
                    surface: Surface::Asphalt,
                };
            }
        }
        for &n in self.junction_grid.at(x, z) {
            if !self.junctions[n as usize].elevated
                || !inside(&self.graph.nodes[n as usize].outline, p)
            {
                continue;
            }
            let height = self.junction_height(n, p) + lift;
            if better(height, best.height) {
                best = Contact {
                    height,
                    normal: slope_normal(|dx, dz| self.junction_height(n, p + DVec2::new(dx, dz))),
                    surface: Surface::Asphalt,
                };
            }
        }
        Some(best)
    }
}

fn segment_distance(a: DVec2, b: DVec2, p: DVec2) -> f64 {
    let d = b - a;
    let t = ((p - a).dot(d) / d.length_squared().max(1e-12)).clamp(0.0, 1.0);
    p.distance(a + d * t)
}

/// How far `p` lies outside the polygon; 0 inside.
fn outline_distance(polygon: &[DVec2], p: DVec2) -> f64 {
    if inside(polygon, p) {
        return 0.0;
    }
    (0..polygon.len())
        .map(|i| segment_distance(polygon[i], polygon[(i + 1) % polygon.len()], p))
        .fold(f64::INFINITY, f64::min)
}

/// Whether `p` lies inside the polygon, by counting edge crossings.
pub(crate) fn inside(polygon: &[DVec2], p: DVec2) -> bool {
    let mut inside = false;
    for (i, &a) in polygon.iter().enumerate() {
        let b = polygon[(i + 1) % polygon.len()];
        if (a.y > p.y) != (b.y > p.y) && p.x < a.x + (b.x - a.x) * (p.y - a.y) / (b.y - a.y) {
            inside = !inside;
        }
    }
    inside
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::grid_city;

    fn flat_tile(tx: i32, tz: i32) -> Tile {
        Tile {
            tx,
            tz,
            terrain: HeightGrid {
                n: 2,
                cell: 512.0,
                heights: vec![0.0; 4],
            },
            buildings: Vec::new(),
            trees: Vec::new(),
            lights: Vec::new(),
            areas: Vec::new(),
            rails: Vec::new(),
        }
    }

    #[test]
    fn a_tile_worked_out_apart_joins_the_ground_as_if_added() {
        let graph = Arc::new(crate::fixtures::shaped_city(3));
        let planner = TilePlanner::new(graph.clone());
        let (mut added, mut joined) = (
            MapGround::paved(graph.clone()),
            MapGround::paved(graph.clone()),
        );
        let ids = [(-1, -1), (-1, 0), (0, -1), (0, 0)];
        for (tx, tz) in ids {
            let tile = flat_tile(tx, tz);
            let part = planner.part(&tile);
            // The same heights and the same walks, piece for piece.
            assert_eq!(part, added.tile_part(&tile));
            added.add_tile(&tile);
            joined.insert_tile(part);
        }
        let walks = |g: &MapGround| ids.map(|(tx, tz)| g.tile_part(&flat_tile(tx, tz)));
        assert!(walks(&added).iter().any(|p| p.walks.is_some()));
        // And the same ground under a wheel everywhere on a 2 m grid.
        for x in (-300..300).step_by(2) {
            for z in (-300..300).step_by(2) {
                let (x, z) = (f64::from(x), f64::from(z));
                assert_eq!(
                    added.contact(x, z, 0.0),
                    joined.contact(x, z, 0.0),
                    "{x},{z}"
                );
            }
        }
    }

    #[test]
    fn ground_on_bridge_picks_near_level() {
        // The first street of a one-block city runs east along z = −60; lift it onto a 6 m deck.
        let mut graph = grid_city(1);
        graph.segments[0].bridge = true;
        for p in &mut graph.segments[0].centerline {
            p.y = 6.0;
        }
        let mut ground = MapGround::new(Arc::new(graph));
        ground.add_tile(&flat_tile(0, -1));

        let deck = ground.contact(10.0, -60.0, 6.5).unwrap();
        assert_eq!(deck.height, 6.0);
        assert_eq!(deck.normal, DVec3::Y);
        assert_eq!(deck.surface, Surface::Asphalt);
        let terrain = ground.contact(10.0, -60.0, 0.5).unwrap();
        assert_eq!(terrain.height, 0.0);
        assert_eq!(terrain.normal, DVec3::Y);
        assert_eq!(terrain.surface, Surface::Grass);
    }

    #[test]
    fn a_wheel_dipped_into_a_low_deck_keeps_it() {
        // The deck 37 cm over the ground, as where a ramp's bridge starts
        // on its embankment. A wheel's bottom read 20 cm under the deck lies
        // nearer the ground, but the deck is what it rolls on.
        let mut graph = grid_city(1);
        graph.segments[0].bridge = true;
        for p in &mut graph.segments[0].centerline {
            p.y = 0.37;
        }
        let mut ground = MapGround::new(Arc::new(graph));
        ground.add_tile(&flat_tile(0, -1));
        assert_eq!(ground.contact(10.0, -60.0, 0.17).unwrap().height, 0.37);
        // Well under it, the ground.
        assert_eq!(ground.contact(10.0, -60.0, -0.4).unwrap().height, 0.0);
    }

    #[test]
    fn contact_on_sloped_bridge_comes_from_one_level() {
        let mut graph = grid_city(1);
        graph.segments[0].bridge = true;
        graph.segments[0].centerline[0].y = 6.0;
        graph.segments[0].centerline[1].y = 18.0;
        let (a, b) = (
            graph.segments[0].centerline[0],
            graph.segments[0].centerline[1],
        );
        let mut ground = MapGround::new(Arc::new(graph));
        ground.add_tile(&flat_tile(0, -1));

        let (x, z) = (10.0, a.z);
        let deck_y = a.y + (b.y - a.y) * (x - a.x) / (b.x - a.x);
        let deck = ground.contact(x, z, deck_y).unwrap();
        assert!((deck.height - deck_y).abs() < 1e-9);
        let up = DVec3::new(a.y - b.y, b.x - a.x, 0.0).normalize();
        assert!(deck.normal.abs_diff_eq(up, 1e-9));
        assert_eq!(deck.surface, Surface::Asphalt);

        let terrain = ground.contact(x, z, 0.0).unwrap();
        assert_eq!(terrain.height, 0.0);
        assert_eq!(terrain.normal, DVec3::Y);
        assert_eq!(terrain.surface, Surface::Grass);
    }

    #[test]
    fn no_ground_outside_pack() {
        let mut ground = MapGround::new(Arc::new(grid_city(3)));
        ground.add_tile(&flat_tile(0, 0));
        assert_eq!(ground.contact(10.0, 10.0, 0.0).map(|c| c.height), Some(0.0));
        assert!(ground.contact(10_000.0, 0.0, 0.0).is_none());
    }

    #[test]
    fn surface_is_asphalt_on_roads_and_junctions() {
        // Node 1 sits at (60, −60), where the street gaps meet.
        let mut ground = MapGround::new(Arc::new(grid_city(1)));
        ground.add_tile(&flat_tile(0, -1));
        assert_eq!(
            ground.contact(60.0, -30.0, 0.0).unwrap().surface,
            Surface::Asphalt
        );
        assert_eq!(
            ground.contact(60.0, -60.0, 0.0).unwrap().surface,
            Surface::Asphalt
        );
        assert_eq!(
            ground.contact(30.0, -30.0, 0.0).unwrap().surface,
            Surface::Grass
        );
    }

    /// The point halfway along `path`.
    fn halfway(path: &[DVec3]) -> DVec3 {
        let mut left = path.windows(2).map(|w| w[0].distance(w[1])).sum::<f64>() / 2.0;
        for w in path.windows(2) {
            let step = w[0].distance(w[1]);
            if left <= step {
                return w[0].lerp(w[1], left / step);
            }
            left -= step;
        }
        path[path.len() - 1]
    }

    #[test]
    fn grid_city_junctions_are_asphalt() {
        let graph = Arc::new(grid_city(2));
        let mut ground = MapGround::new(graph.clone());
        for (tx, tz) in [(-1, -1), (0, -1), (-1, 0), (0, 0)] {
            ground.add_tile(&flat_tile(tx, tz));
        }
        let surface = |p: DVec3| ground.contact(p.x, p.z, 0.0).unwrap().surface;
        for node in &graph.nodes {
            assert_eq!(surface(node.pos), Surface::Asphalt, "at {}", node.pos);
        }
        for c in &graph.connections {
            let p = halfway(&c.path);
            assert_eq!(surface(p), Surface::Asphalt, "{:?} turn at {p}", c.turn);
        }
    }

    #[test]
    fn terrain_normal_follows_slope() {
        let mut tile = flat_tile(0, 0);
        // Rises 512 m over the tile from west to east: a 45 degree slope.
        tile.terrain.heights = vec![0.0, 512.0, 0.0, 512.0];
        let mut ground = MapGround::new(Arc::new(grid_city(1)));
        ground.add_tile(&tile);
        let normal = ground.contact(100.0, 100.0, 0.0).unwrap().normal;
        assert!(normal.abs_diff_eq(DVec3::new(-1.0, 1.0, 0.0).normalize(), 1e-9));
    }

    /// The street's height at `x`: 5% up to the middle, then 2%.
    fn climb(x: f64) -> f64 {
        if x < 0.0 {
            2.0 + 0.05 * (x + 52.0)
        } else {
            4.6 + 0.02 * x
        }
    }

    /// A one-block city whose first street, along z = −60, climbs from 2 m to
    /// 5.64 m over ground at 0 m, with its lanes at the same heights.
    fn climbing_street() -> MapGround {
        let mut graph = grid_city(1);
        let lift = |p: &[DVec3]| -> Vec<DVec3> {
            let (a, b) = (p[0], p[p.len() - 1]);
            [a, a.lerp(b, 0.5), b]
                .map(|q| DVec3::new(q.x, climb(q.x), q.z))
                .to_vec()
        };
        graph.segments[0].centerline = lift(&graph.segments[0].centerline);
        for lane in [
            graph.segments[0].lanes_fwd[0],
            graph.segments[0].lanes_back[0],
        ] {
            let lane = &mut graph.lanes[lane as usize];
            lane.path = lift(&lane.path);
        }
        let mut ground = MapGround::new(Arc::new(graph));
        ground.add_tile(&flat_tile(0, -1));
        ground.add_tile(&flat_tile(-1, -1));
        ground
    }

    #[test]
    fn road_surface_carries_the_car() {
        let ground = climbing_street();
        // Car-sized grids of contact points, 4.5 m by 1.8 m, centred on the east lane.
        let lane_z = -60.0 + 1.65;
        for cx in [-40.0, -10.0, 0.0, 5.0, 30.0] {
            for i in 0..7 {
                for j in 0..7 {
                    let (x, z) = (
                        cx - 2.25 + 0.75 * f64::from(i),
                        lane_z - 0.9 + 0.3 * f64::from(j),
                    );
                    let c = ground.contact(x, z, climb(cx)).unwrap();
                    assert!(
                        (c.height - climb(x)).abs() < 0.02,
                        "{} at ({x}, {z})",
                        c.height
                    );
                    assert_eq!(c.surface, Surface::Asphalt);
                }
            }
        }
        let slope = DVec3::new(-0.02, 1.0, 0.0).normalize();
        assert!(ground
            .contact(20.0, -60.0, 5.0)
            .unwrap()
            .normal
            .abs_diff_eq(slope, 1e-9));
    }

    #[test]
    fn road_edge_blends_into_terrain() {
        let ground = climbing_street();
        // Walk south from the middle of the street at x = 20, where it stands 5 m up.
        let edge = -60.0 + 3.3;
        let mut last = ground.contact(20.0, -60.0, 5.0).unwrap().height;
        assert!((last - 5.0).abs() < 1e-9);
        for k in 1..=200 {
            let z = -60.0 + 0.05 * f64::from(k);
            let h = ground.contact(20.0, z, last).unwrap().height;
            assert!(
                (h - last).abs() <= 5.0 / SKIRT * 0.05 + 1e-9,
                "step at z = {z}"
            );
            last = h;
        }
        let at = |z: f64| ground.contact(20.0, z, 5.0).unwrap();
        // Road widths are stored in single precision.
        assert!((at(edge + SKIRT / 2.0).height - 2.5).abs() < 1e-6);
        assert_eq!(at(edge + SKIRT / 2.0).surface, Surface::Grass);
        assert_eq!(at(edge + SKIRT + 0.1).height, 0.0);
    }
}
