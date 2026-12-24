//! The ground under the wheels. On a road or in an intersection it is the
//! road surface; just past the road edge it blends into the terrain of the
//! loaded tiles. Bridge decks are levels of their own above that ground.
//! Paved, it is the street as drawn: the pavement, and walks behind curbs.

use crate::graph::{NodeId, RoadClass, RoadGraph, SegId, Segment};
use crate::index::{flat, Grid};
use crate::street::{Paving, LIFT};
use crate::tile::{tile_of, HeightGrid, Tile, TILE_SIZE};
use glam::{DVec2, DVec3, Vec2};
use pitstop_core::ground::{Contact, Ground, Surface};
use std::{collections::HashMap, sync::Arc};

mod land;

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
pub const REACH: f64 = 14.0;
/// Meters between the points used to measure a slope.
const PROBE: f64 = 0.5;
/// Road surfaces closer in height than this are one level, not stacked roads.
const SAME_LEVEL: f64 = 1.0;
/// A level up to this far above the height asked about is still the one
/// under a wheel: a tire that has dipped a few centimeters into a deck at a
/// seam keeps it rather than dropping to the ground just under it, m.
const CLIMB: f64 = 0.5;
/// How far a road goes on past its cut end as if it was not cut: the outline
/// of the intersection there may start that much late, m.
const SEAM: f64 = 0.25;
/// How far past such an end it holds a wheel where nothing else does, m.
const HOLD: f64 = 1.0;
/// What is drawn this far over a wheel or more passes over the car, m.
const HEADROOM: f64 = 2.0;
/// Added to the distance from a road's centerline past its cut end: more than
/// any road is wide.
const PAST_END: f64 = 1e3;

pub struct MapGround {
    graph: Arc<RoadGraph>,
    terrain: HashMap<(i32, i32), HeightGrid>,
    pieces: Arc<Vec<Piece>>,
    /// Pieces, by their boxes widened by half the road width and `REACH`.
    roads: Arc<Grid>,
    /// One per node.
    patches: Arc<Vec<Patch>>,
    /// Nodes with an outline, by its box widened by `REACH`.
    junction_grid: Arc<Grid>,
    /// The walks, on ground that is paved.
    paving: Option<Paving>,
}

/// One straight piece of a segment's centerline. The road is level across.
struct Piece {
    segment: SegId,
    a: DVec3,
    b: DVec3,
    half: f64,
    bridge: bool,
    fast: bool,
    /// The way the road goes on from `a` and from `b`: along its next piece, or
    /// straight on where it is cut off square.
    onward: [Vec2; 2],
}

impl Piece {
    /// The road height beside `p`, how far past the road's edge `p` lies, 0
    /// inside, and how far from the centerline. Past an end the piece still
    /// holds a wheel where nothing else does, half its width on, but the
    /// road's next piece and any other pavement are nearer.
    fn at(&self, p: DVec2) -> (f64, f64, f64) {
        let (a, d) = (flat(self.a), flat(self.b) - flat(self.a));
        let t = (p - a).dot(d) / d.length_squared().max(1e-9);
        let on = t.clamp(0.0, 1.0);
        let center = p.distance(a + d * on);
        let past = |end: DVec3, k: usize| (p - flat(end)).dot(self.onward[k].as_dvec2()) > SEAM;
        let past = t < 0.0 && past(self.a, 0) || t > 1.0 && past(self.b, 1);
        (
            self.a.y + (self.b.y - self.a.y) * on,
            (center - self.half).max(0.0),
            if past { center + PAST_END } else { center },
        )
    }

    /// The same, but past an end the road is cut off square, `HOLD` further on.
    fn beside(&self, p: DVec2) -> (f64, f64, f64) {
        let (y, outside, center) = self.at(p);
        if center < PAST_END {
            return (y, outside, center);
        }
        let (a, b) = (flat(self.a), flat(self.b));
        let first = p.distance_squared(a) < p.distance_squared(b);
        let (end, onward) = if first {
            (a, self.onward[0])
        } else {
            (b, self.onward[1])
        };
        let (off, onward) = (p - end, onward.as_dvec2());
        let across = off.perp_dot(onward).abs() - self.half;
        let past = DVec2::new(off.dot(onward) - HOLD, across).max(DVec2::ZERO);
        (y, past.length(), center)
    }

    fn normal(&self) -> DVec3 {
        let along = self.b - self.a;
        DVec3::new(-along.z, 0.0, along.x)
            .cross(along)
            .normalize_or(DVec3::Y)
    }
}

/// The end of a road where it meets an intersection: the middle of the cut,
/// the vector from there to the road edge, and the road height. Where only
/// freeways and ramps meet, each goes on at the slope it comes in with: how
/// much the road rises for each meter east and south.
struct Arm {
    end: DVec2,
    edge: DVec2,
    y: f64,
    rise: DVec2,
}

/// The pavement of an intersection, or of a joint between two pieces of road.
pub struct Patch {
    arms: Vec<Arm>,
    y: f64,
    /// Every road meeting here is a bridge, so this is a deck too.
    pub elevated: bool,
    fast: bool,
}

impl Patch {
    pub fn new(graph: &RoadGraph, n: NodeId) -> Patch {
        let node = &graph.nodes[n as usize];
        let (mut arms, mut bridges, mut fast) = (Vec::new(), 0, true);
        let laid = |&s: &SegId| {
            let segment = &graph.segments[s as usize];
            segment.oneway && self::fast(segment)
        };
        // An intersection with a street is level, not a run of slopes.
        let joint = node.segments.iter().all(laid);
        for (k, &s) in node.segments.iter().enumerate() {
            let segment = &graph.segments[s as usize];
            let c = &segment.centerline;
            if node.segments[..k].contains(&s) || c.len() < 2 {
                continue;
            }
            fast &= self::fast(segment);
            for (at, out) in [(segment.from, true), (segment.to, false)] {
                if at != n {
                    continue;
                }
                let from = |k: usize| if out { c[k] } else { c[c.len() - 1 - k] };
                let (end, next) = (from(0), from(1));
                let along = (flat(next) - flat(end)).normalize_or_zero();
                // Its slope over a few meters, as pieces may be short.
                let far = (1..c.len()).map(from).find(|p| p.distance(end) > 2.0);
                let far = far.unwrap_or(from(c.len() - 1));
                let run = flat(far).distance(flat(end)).max(0.5);
                arms.push(Arm {
                    end: flat(end),
                    edge: along.perp() * f64::from(segment.width) / 2.0,
                    y: end.y,
                    rise: if joint {
                        along * (far.y - end.y) / run
                    } else {
                        DVec2::ZERO
                    },
                });
                bridges += usize::from(segment.bridge);
            }
        }
        Patch {
            elevated: bridges > 0 && bridges == arms.len(),
            arms,
            y: node.pos.y,
            fast,
        }
    }

    /// The height at `p`, blended from the roads meeting here, each weighted
    /// by the inverse square of the distance to its cut end, so the surface
    /// meets every road exactly. Between two roads it curves from the slope
    /// of one to that of the other.
    pub fn height(&self, p: DVec2) -> f64 {
        let across = |arm: &Arm| segment_distance(arm.end - arm.edge, arm.end + arm.edge, p);
        if let [a, b] = &self.arms[..] {
            let (from, to) = (across(a), across(b));
            let t = from / (from + to).max(1e-9);
            let (u, way) = (1.0 - t, b.end - a.end);
            return u * u * ((1.0 + 2.0 * t) * a.y + t * a.rise.dot(way))
                + t * t * ((1.0 + 2.0 * u) * b.y - u * b.rise.dot(way));
        }
        let (mut sum, mut weight) = (0.0, 0.0);
        for arm in &self.arms {
            let d = across(arm);
            let y = arm.y + arm.rise.dot(p - arm.end);
            if d < 1e-6 {
                return y;
            }
            let w = 1.0 / (d * d);
            (sum, weight) = (sum + w * y, weight + w);
        }
        if weight > 0.0 {
            sum / weight
        } else {
            self.y
        }
    }
}

fn fast(segment: &Segment) -> bool {
    matches!(segment.class, RoadClass::Motorway | RoadClass::Ramp)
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
    /// Meters from its centerline, as [`Piece::at`] has them; 0 for an
    /// intersection.
    center: f64,
}

impl Near {
    /// The better of two for a point about `near_y` high.
    fn or(self, c: Near, near_y: f64) -> Near {
        let b = self;
        let better = match (c.outside <= 0.0, b.outside <= 0.0) {
            // On one level, such as where a piece's end overlaps the next
            // piece or an intersection, the nearest centerline wins.
            (true, true) if (c.height - b.height).abs() < SAME_LEVEL => c.center < b.center,
            (true, true) => (c.height - near_y).abs() < (b.height - near_y).abs(),
            _ => c.outside < b.outside,
        };
        if better {
            c
        } else {
            b
        }
    }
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
        MapGround::reaching(graph, REACH)
    }

    /// The same, for laying the terrain with [`MapGround::land`].
    pub fn for_land(graph: Arc<RoadGraph>) -> MapGround {
        MapGround::reaching(graph, land::LAND)
    }

    fn reaching(graph: Arc<RoadGraph>, reach: f64) -> MapGround {
        let mut pieces = Vec::new();
        for (id, segment) in graph.segments.iter().enumerate() {
            let line = &segment.centerline;
            // From point `k` toward its neighbour `to`, or away from `back`.
            let onward = |k: usize, to: Option<usize>, back: usize| {
                let way = to.and_then(|to| line.get(to)).map(|&to| to - line[k]);
                let way = flat(way.unwrap_or(line[k] - line[back]));
                way.normalize_or_zero().as_vec2()
            };
            for (k, w) in line.windows(2).enumerate() {
                pieces.push(Piece {
                    segment: id as SegId,
                    a: w[0],
                    b: w[1],
                    half: f64::from(segment.width) / 2.0,
                    bridge: segment.bridge,
                    fast: fast(segment),
                    onward: [
                        onward(k, k.checked_sub(1), k + 1),
                        onward(k + 1, Some(k + 2), k),
                    ],
                });
            }
        }
        let boxes: Vec<_> = pieces
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let grow = DVec2::splat(p.half + reach);
                (
                    i as u32,
                    flat(p.a.min(p.b)) - grow,
                    flat(p.a.max(p.b)) + grow,
                )
            })
            .collect();

        let patches = (0..graph.nodes.len())
            .map(|n| Patch::new(&graph, n as NodeId))
            .collect();
        let mut outlines = Vec::new();
        for (n, node) in graph.nodes.iter().enumerate() {
            if !node.outline.is_empty() {
                let lo = node
                    .outline
                    .iter()
                    .fold(DVec2::INFINITY, |lo, &p| lo.min(p));
                let hi = node
                    .outline
                    .iter()
                    .fold(DVec2::NEG_INFINITY, |hi, &p| hi.max(p));
                outlines.push((n as u32, lo - reach, hi + reach));
            }
        }
        MapGround {
            roads: Arc::new(Grid::new(16.0, &boxes)),
            junction_grid: Arc::new(Grid::new(32.0, &outlines)),
            pieces: Arc::new(pieces),
            patches: Arc::new(patches),
            graph,
            terrain: HashMap::new(),
            paving: None,
        }
    }

    /// Another ground of the same roads, which it shares with this one, with
    /// no tiles loaded yet.
    pub fn another(&self) -> MapGround {
        MapGround {
            graph: self.graph.clone(),
            terrain: HashMap::new(),
            pieces: self.pieces.clone(),
            roads: self.roads.clone(),
            patches: self.patches.clone(),
            junction_grid: self.junction_grid.clone(),
            paving: self.paving.as_ref().map(Paving::another),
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
        self.beside(DVec2::new(x, z), reach)
            .reduce(|a, b| a.or(b, near_y))
    }

    /// Every road surface at ground level within `reach` meters of `p`.
    fn beside(&self, p: DVec2, reach: f64) -> impl Iterator<Item = Near> + '_ {
        let pieces = (self.roads.at(p.x, p.y).iter())
            .filter(|&&i| !self.pieces[i as usize].bridge)
            .filter_map(move |&i| {
                let (height, outside, center) = self.pieces[i as usize].beside(p);
                (outside < reach).then_some(Near {
                    road: Road::Piece(i),
                    height,
                    outside,
                    center,
                })
            });
        let patches = (self.junction_grid.at(p.x, p.y).iter())
            .filter(|&&n| !self.patches[n as usize].elevated)
            .filter_map(move |&n| {
                let outside = self.past_joint(n, p);
                (outside < reach).then(|| Near {
                    road: Road::Junction(n),
                    height: self.patches[n as usize].height(p),
                    outside,
                    center: 0.0,
                })
            });
        pieces.chain(patches)
    }

    /// How far `p` lies outside the pavement of node `n`; 0 inside.
    fn past_joint(&self, n: NodeId, p: DVec2) -> f64 {
        outline_distance(&self.graph.nodes[n as usize].outline, p)
    }

    fn terrain(&self, x: f64, z: f64) -> Option<f64> {
        let (tx, tz) = tile_of(x, z);
        let grid = self.terrain.get(&(tx, tz))?;
        Some(grid.sample(x - f64::from(tx) * TILE_SIZE, z - f64::from(tz) * TILE_SIZE))
    }

    /// What is drawn at `(x, z)` where a wheel stands at `felt`, and its
    /// height: the highest road, intersection, walk or land there, but for
    /// what passes over a car.
    pub fn drawn(&self, x: f64, z: f64, felt: f64) -> Option<(Surface, f64)> {
        let p = DVec2::new(x, z);
        // Of each road the piece that `p` lies beside, as it is one strip.
        let mut roads: Vec<(SegId, f64, f64)> = (self.roads.at(x, z).iter())
            .map(|&i| &self.pieces[i as usize])
            .map(|piece| (piece.segment, piece.at(p), piece.half))
            .filter(|(_, (_, _, center), half)| center <= half)
            .map(|(segment, (height, _, center), _)| (segment, center, height))
            .collect();
        roads.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
        roads.dedup_by_key(|road| road.0);
        let roads = (roads.into_iter()).map(|(_, _, y)| (Surface::Asphalt, y + self.lift()));
        let patches = self.junction_grid.at(x, z).iter().filter_map(|&n| {
            let on = inside(&self.graph.nodes[n as usize].outline, p);
            on.then(|| {
                (
                    Surface::Asphalt,
                    self.patches[n as usize].height(p) + self.lift(),
                )
            })
        });
        let walks = self.paving.iter().flat_map(|paving| paving.drawn(p));
        roads
            .chain(patches)
            .chain(walks)
            .chain(self.terrain(x, z).map(|y| (Surface::Grass, y)))
            .filter(|&(_, y)| y < felt + HEADROOM)
            .max_by(|a, b| a.1.total_cmp(&b.1))
    }

    /// How far over `y` the lowest bridge that passes over a car standing
    /// there at `(x, z)` is.
    pub fn overhead(&self, x: f64, z: f64, y: f64) -> Option<f64> {
        let p = DVec2::new(x, z);
        let pieces = self.roads.at(x, z).iter().filter_map(|&i| {
            let piece = &self.pieces[i as usize];
            let (height, outside, _) = piece.at(p);
            (piece.bridge && outside <= 0.0).then_some(height)
        });
        let joints = self.junction_grid.at(x, z).iter().filter_map(|&n| {
            let patch = &self.patches[n as usize];
            let on = patch.elevated && inside(&self.graph.nodes[n as usize].outline, p);
            on.then(|| patch.height(p))
        });
        (pieces.chain(joints).map(|height| height - y))
            .filter(|&over| over > HEADROOM)
            .min_by(f64::total_cmp)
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
        let near = self.near(x, z, near_y, SKIRT);
        // Meters from the middle of the road the best level belongs to.
        let mut middle = match near {
            Some(near) if near.outside <= 0.0 => near.center,
            _ => f64::INFINITY,
        };
        let mut best = match near {
            Some(near) if near.outside <= 0.0 => Contact {
                height: near.height + lift,
                normal: match near.road {
                    Road::Piece(i) => self.pieces[i as usize].normal(),
                    Road::Junction(n) => slope_normal(|dx, dz| {
                        self.patches[n as usize].height(p + DVec2::new(dx, dz))
                    }),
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
        // that low, the nearest. Of roads on one level, such as where a piece's
        // end overlaps the next, the nearest centerline wins, and a deck lies
        // over the grass of a slope it runs into. A deck is on one level with
        // the ground only where it meets it: some pass less than a meter over.
        // Past its end a deck gives way to the road that leads on from it.
        let mut deck = false;
        let better = |height: f64, center: f64, best: f64, middle: f64, deck: bool| {
            let level = if deck { SAME_LEVEL } else { CLIMB };
            let low = [height, best].map(|y| y <= near_y + CLIMB);
            let past = [center, middle].map(|c| c.is_finite() && c >= PAST_END);
            match low {
                _ if past[0] != past[1]
                    && middle.is_finite()
                    && (height - best).abs() < HEADROOM =>
                {
                    past[1]
                }
                [true, true] if middle.is_infinite() => height > best - CLIMB,
                _ if middle.is_finite() && (height - best).abs() < level => center < middle,
                [true, true] => height > best,
                [ok, best_ok] if ok != best_ok => ok,
                _ => (height - near_y).abs() < (best - near_y).abs(),
            }
        };
        for &i in self.roads.at(x, z) {
            let piece = &self.pieces[i as usize];
            if !piece.bridge {
                continue;
            }
            let (height, outside, center) = piece.at(p);
            let height = height + lift;
            if outside <= 0.0 && better(height, center, best.height, middle, deck) {
                (middle, deck) = (center, true);
                best = Contact {
                    height,
                    normal: piece.normal(),
                    surface: Surface::Asphalt,
                };
            }
        }
        for &n in self.junction_grid.at(x, z) {
            if !self.patches[n as usize].elevated
                || !inside(&self.graph.nodes[n as usize].outline, p)
            {
                continue;
            }
            let height = self.patches[n as usize].height(p) + lift;
            if better(height, 0.0, best.height, middle, deck) {
                (middle, deck) = (0.0, true);
                best = Contact {
                    height,
                    normal: slope_normal(|dx, dz| {
                        self.patches[n as usize].height(p + DVec2::new(dx, dz))
                    }),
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
pub fn inside(polygon: &[DVec2], p: DVec2) -> bool {
    let mut inside = false;
    for (i, &a) in polygon.iter().enumerate() {
        let b = polygon[(i + 1) % polygon.len()];
        if (a.y > p.y) != (b.y > p.y) && p.x < a.x + (b.x - a.x) * (p.y - a.y) / (b.y - a.y) {
            inside = !inside;
        }
    }
    inside
}

/// The convex hull of (x, z) points.
pub fn hull(mut points: Vec<DVec2>) -> Vec<DVec2> {
    points.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    points.dedup();
    if points.len() < 3 {
        return points;
    }
    let mut chain: Vec<DVec2> = Vec::new();
    for pass in [points.clone(), points.into_iter().rev().collect()] {
        let start = chain.len();
        for p in pass {
            while chain.len() >= start + 2 {
                let (a, b) = (chain[chain.len() - 2], chain[chain.len() - 1]);
                if (b - a).perp_dot(p - a) > 0.0 {
                    break;
                }
                chain.pop();
            }
            chain.push(p);
        }
        chain.pop();
    }
    chain
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::grid_city;
    use crate::graph::{RoadClass, Segment};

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
    fn a_joint_carries_a_freeway_on_from_one_slope_to_the_next() {
        // Up at 4% to a joint 40 m long, then on level.
        let mut graph = RoadGraph::default();
        let piece = |from: u32, x0: f64, x1: f64, y: f64| Segment {
            from,
            to: from + 1,
            class: RoadClass::Motorway,
            oneway: true,
            centerline: vec![DVec3::new(x0, y, 0.0), DVec3::new(x1, 10.0, 0.0)],
            width: 12.0,
            ..grid_city(2).segments[0].clone()
        };
        graph.segments = vec![piece(0, -120.0, -20.0, 6.0), piece(1, 20.0, 120.0, 10.0)];
        graph.nodes = grid_city(2).nodes[..3].to_vec();
        graph.nodes[1].segments = vec![0, 1];
        let patch = Patch::new(&graph, 1);
        let height = |x: f64, z: f64| patch.height(DVec2::new(x, z));
        assert_eq!((height(-20.0, 3.0), height(20.0, 3.0)), (10.0, 10.0));
        let slope = |x: f64| (height(x + 0.05, 0.0) - height(x - 0.05, 0.0)) / 0.1;
        assert!((slope(-19.9) - 0.04).abs() < 0.001, "{}", slope(-19.9));
        assert!(slope(19.9).abs() < 0.001, "{}", slope(19.9));
        // Level across, and higher in the middle, as a road over a crest is.
        assert!((height(0.0, 5.0) - height(0.0, -5.0)).abs() < 1e-9);
        assert!(height(0.0, 0.0) > 10.1 && height(0.0, 0.0) < 10.3);
    }

    #[test]
    fn a_wide_sloping_deck_is_smooth_where_its_pieces_meet() {
        // The first street, 20 m wide, as a bridge up at 8% in 10 m pieces.
        let mut graph = grid_city(1);
        let street = &mut graph.segments[0];
        (street.bridge, street.width) = (true, 20.0);
        street.centerline = (-5..=5)
            .map(|k| DVec3::new(f64::from(k) * 10.0, 10.0 + 0.8 * f64::from(k), -60.0))
            .collect();
        let mut ground = MapGround::new(Arc::new(graph));
        for (tx, tz) in [(-1, -1), (0, -1)] {
            ground.add_tile(&flat_tile(tx, tz));
        }
        for k in 0..=160 {
            let x = -40.0 + 0.5 * f64::from(k);
            let y = 10.0 + 0.08 * x;
            let c = ground.contact(x, -53.0, y).unwrap();
            assert!((c.height - y).abs() < 1e-9, "{} at {x}, not {y}", c.height);
        }
    }

    #[test]
    fn a_deck_just_over_a_street_keeps_the_car_on_it() {
        // A bridge 70 cm over the first street, straight across it.
        let mut graph = grid_city(1);
        let deck = Segment {
            bridge: true,
            width: 10.0,
            centerline: vec![DVec3::new(0.0, 0.7, -100.0), DVec3::new(0.0, 0.7, -20.0)],
            ..graph.segments[0].clone()
        };
        graph.segments.push(deck);
        let mut ground = MapGround::new(Arc::new(graph));
        ground.add_tile(&flat_tile(0, -1));
        for k in 0..=60 {
            let z = -75.0 + 0.5 * f64::from(k);
            assert_eq!(ground.contact(3.0, z, 0.7).unwrap().height, 0.7, "at {z}");
        }
        assert_eq!(ground.contact(3.0, -60.0, 0.0).unwrap().height, 0.0);
    }

    #[test]
    fn a_bridge_is_overhead_only_under_it() {
        // A bridge 6 m over the first street, 10 m wide, straight across it.
        let mut graph = grid_city(1);
        let deck = Segment {
            bridge: true,
            width: 10.0,
            centerline: vec![DVec3::new(0.0, 6.0, -100.0), DVec3::new(0.0, 6.0, -20.0)],
            ..graph.segments[0].clone()
        };
        graph.segments.push(deck);
        let ground = MapGround::new(Arc::new(graph));
        assert_eq!(ground.overhead(3.0, -60.0, 0.5), Some(5.5));
        assert_eq!(ground.overhead(6.0, -60.0, 0.5), None);
        // On the bridge itself there is only sky.
        assert_eq!(ground.overhead(3.0, -60.0, 6.0), None);
    }

    #[test]
    fn a_road_past_its_cut_end_gives_way_to_the_road_there() {
        // The first street, 6.6 m wide, ends at x = 52, z = -60. A ramp 30 cm
        // lower passes 1 m from that end, from x = 53 on.
        let mut graph = grid_city(1);
        let ramp = Segment {
            class: RoadClass::Ramp,
            width: 5.0,
            centerline: vec![
                DVec3::new(55.5, -0.3, -100.0),
                DVec3::new(55.5, -0.3, -20.0),
            ],
            ..graph.segments[0].clone()
        };
        graph.segments.push(ramp);
        // Only the two roads, with no intersection over them.
        graph.nodes.iter_mut().for_each(|n| n.outline.clear());
        let mut ground = MapGround::new(Arc::new(graph));
        ground.add_tile(&flat_tile(0, -1));
        let at = |x: f64| ground.contact(x, -60.0, 0.0).unwrap();
        assert_eq!((at(51.9).height, at(53.5).height), (0.0, -0.3));
        // Between them, where nothing else does, the street holds a wheel.
        assert_eq!(at(52.6).surface, Surface::Asphalt);
    }

    #[test]
    fn a_wide_road_ends_at_the_height_of_its_end() {
        // 24 m wide, down to its cut end over a last piece of 8 m.
        let mut graph = grid_city(1);
        graph.nodes.iter_mut().for_each(|n| n.outline.clear());
        graph.segments[0].width = 24.0;
        graph.segments[0].centerline = [(0.0, 0.5), (44.0, 0.5), (52.0, 0.0)]
            .map(|(x, y)| DVec3::new(x, y, -60.0))
            .to_vec();
        let mut ground = MapGround::new(Arc::new(graph));
        ground.add_tile(&flat_tile(0, -1));
        for (x, y) in [(43.0, 0.5), (48.0, 0.25), (53.0, 0.0), (55.0, 0.0)] {
            assert_eq!(ground.contact(x, -60.0, 0.5).unwrap().height, y);
        }
    }

    #[test]
    fn a_deck_past_its_end_gives_way_to_the_road_leading_on() {
        // 24 m wide up to x = 52, and from there a road falls 10% to x = 72.
        let mut graph = grid_city(1);
        graph.nodes.iter_mut().for_each(|n| n.outline.clear());
        graph.segments[0].bridge = true;
        graph.segments[0].width = 24.0;
        let on = Segment {
            bridge: false,
            centerline: [(52.0, 0.0), (72.0, -2.0)]
                .map(|(x, y)| DVec3::new(x, y, -60.0))
                .to_vec(),
            ..graph.segments[0].clone()
        };
        graph.segments.push(on);
        let mut ground = MapGround::new(Arc::new(graph));
        ground.add_tile(&flat_tile(0, -1));
        for (x, y) in [(51.0, 0.0), (54.0, -0.2), (59.0, -0.7), (63.0, -1.1)] {
            let felt = ground.contact(x, -60.0, y + 0.1).unwrap().height;
            assert!((felt - y).abs() < 1e-9, "{felt} at {x}");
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
    fn another_ground_answers_the_same_from_tiles_of_its_own() {
        // Every third street a bridge, 6 m up.
        let mut graph = crate::fixtures::shaped_city(3);
        for street in graph.segments.iter_mut().step_by(3) {
            street.bridge = true;
            street.centerline.iter_mut().for_each(|p| p.y = 6.0);
        }
        let ids = [(-1, -1), (-1, 0), (0, -1), (0, 0)];
        let mut first = MapGround::paved(Arc::new(graph));
        ids.map(|(tx, tz)| first.add_tile(&flat_tile(tx, tz)));
        let mut another = first.another();
        assert!(Arc::ptr_eq(&first.pieces, &another.pieces));
        assert_eq!(another.contact(0.0, 0.0, 0.0), None);
        ids.map(|(tx, tz)| another.add_tile(&flat_tile(tx, tz)));
        let (mut decks, mut curbs) = (0, 0);
        for k in 0..10_000 {
            // Every 4 m, now from the street, now from the bridges.
            let (x, z) = (f64::from(k % 100) - 50.0, f64::from(k / 100) - 50.0);
            let (x, z, y) = (4.0 * x + 0.3, 4.0 * z + 0.7, f64::from(k % 2) * 6.0);
            let felt = first.contact(x, z, y).unwrap();
            assert_eq!(another.contact(x, z, y), Some(felt), "{x},{z}");
            assert_eq!(another.drawn(x, z, y), first.drawn(x, z, y), "{x},{z}");
            decks += u32::from(felt.height > 5.0);
            curbs += u32::from(felt.surface == Surface::Sidewalk);
        }
        assert!(decks > 100 && curbs > 100, "{decks} and {curbs}");
        // What one lets go the other keeps.
        another.remove_tile(0, 0);
        assert_eq!(another.contact(9.0, 9.0, 0.0), None);
        assert!(first.contact(9.0, 9.0, 0.0).is_some());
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

    #[test]
    fn hull_drops_inner_points() {
        let points = vec![
            DVec2::new(0.0, 0.0),
            DVec2::new(1.0, 1.0),
            DVec2::new(2.0, 0.0),
            DVec2::new(2.0, 2.0),
            DVec2::new(0.0, 2.0),
        ];
        assert_eq!(hull(points).len(), 4);
    }
}
