//! What stands on the land beside freeways and ramps. `Edges` has the edges
//! of all their pavement, worked out once for a map. `Verge` says for one
//! tile where along them there is land and what lies past it, for the files
//! under `roadside/` to say what stands there. `plan` puts that together
//! once a tile, for drawing it and for the car to meet.

mod banks;
mod cover;
mod edges;
mod plants;
#[cfg(test)]
mod proof;
mod walls;

use super::rail::flat;
use crate::world::{corner, roads, Geometry, TileId, MIDDLE};
use banks::Held;
use bevy::math::{DVec2, DVec3};
pub use edges::Edges;
use edges::{Place, View};
use pitstop_map::{
    graph::{NodeId, RoadClass, RoadGraph},
    tile::{inside, tile_of, AreaKind, BuildingKind, Tile, TILE_SIZE},
};
use pitstop_vehicle::collide::Wall;
use std::collections::{HashMap, HashSet};
use walls::{End, Panel};

/// How far past a tile its edges are followed, m: what stands at one place
/// depends on those this near.
const PAST: f64 = 75.0;
/// How far off an edge one looks for what comes first there, m.
const FAR: f64 = 160.0;
/// The side of a square of the land, and how far around a point `Land::room`
/// measures, m.
const CELL: f64 = 32.0;
const SEE: f64 = 40.0;
/// How far off an edge the land beside it is taken to lie, m.
const LAND: f64 = 6.0;
/// How far under what a driver must see everything stays, m.
const UNDER: f64 = 0.3;

/// What there is beside a road.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum What {
    /// A freeway or a ramp.
    Fast,
    /// A street with homes along it, and any other, with their walks.
    Homes,
    Street,
    House,
    /// Any other building, and water, car parks and tracks.
    Other,
}

/// A thing on the land: a strip along a line, or all that a ring holds.
enum Shape {
    Strip(DVec3, DVec3, f64),
    Ring(Vec<DVec2>, f64),
}

/// How far off the nearest of each is, m, up to `SEE`: less than 0 inside it.
#[derive(Clone, Copy, Debug)]
struct Room {
    fast: f64,
    street: f64,
    house: f64,
    other: f64,
}

impl Room {
    /// To the nearest that is no freeway or ramp.
    fn others(&self) -> f64 {
        self.street.min(self.house).min(self.other)
    }
}

/// What comes first going straight off an edge.
#[derive(Clone, Copy, Debug)]
struct Past {
    /// The first road, how far off it is, m, and how high over the edge a
    /// street is.
    road: Option<(What, f64, f64)>,
    /// How far off the first thing of any kind is, m.
    free: f64,
}

/// What lies around a tile: the roads, and the tile's own buildings.
#[derive(Default)]
struct Land {
    /// Each with whether it is a bridge.
    shapes: Vec<(What, bool, Shape)>,
    cells: HashMap<(i32, i32), Vec<u32>>,
    /// The squares with a freeway or a ramp near.
    fast: HashSet<(i32, i32)>,
}

/// How far `p` is from the line from `a` to `b`, and how far along it is the
/// nearest point, 0 to 1.
fn off(a: DVec2, b: DVec2, p: DVec2) -> (f64, f64) {
    let d = b - a;
    let t = ((p - a).dot(d) / d.length_squared().max(1e-9)).clamp(0.0, 1.0);
    (p.distance(a + d * t), t)
}

impl Land {
    fn new(graph: &RoadGraph, tile: &Tile) -> Self {
        let past = PAST + FAR + SEE;
        let lo = flat(corner((tile.tx, tile.tz))) - past;
        let hi = lo + TILE_SIZE + 2.0 * past;
        let mut land = Self::default();
        let walks = graph.walks();
        for id in graph.segments_near(lo, hi) {
            let segment = &graph.segments[id as usize];
            let what = match segment.class {
                RoadClass::Motorway | RoadClass::Ramp => What::Fast,
                RoadClass::Residential => What::Homes,
                _ => What::Street,
            };
            let walk = walks.of(segment).map_or(0.0, |(grass, walk)| grass + walk);
            let half = f64::from(segment.width) / 2.0 + walk;
            for w in segment.centerline.windows(2) {
                land.add(what, segment.bridge, Shape::Strip(w[0], w[1], half));
            }
        }
        for id in graph.nodes_near(lo, hi) {
            let what = match edges::joint(graph, id) {
                true => What::Fast,
                false => What::Street,
            };
            let mut arms = graph.nodes[id as usize].segments.iter();
            let bridge = arms.all(|&s| graph.segments[s as usize].bridge);
            let outline = roads::outline(graph, id as NodeId);
            land.add(
                what,
                bridge,
                Shape::Ring(outline, graph.nodes[id as usize].pos.y),
            );
        }
        for building in &tile.buildings {
            let what = match building.kind {
                BuildingKind::House | BuildingKind::Apartments => What::House,
                _ => What::Other,
            };
            land.add(what, false, Shape::Ring(building.footprint.clone(), 0.0));
        }
        for area in &tile.areas {
            if matches!(area.kind, AreaKind::Water | AreaKind::Parking) {
                land.add(What::Other, false, Shape::Ring(area.outline.clone(), 0.0));
            }
        }
        let on = |p: DVec2| DVec3::new(p.x, 0.0, p.y);
        for w in tile.rails.iter().flat_map(|r| r.path.windows(2)) {
            land.add(What::Other, false, Shape::Strip(on(w[0]), on(w[1]), 2.0));
        }
        land
    }

    fn add(&mut self, what: What, bridge: bool, shape: Shape) {
        let (lo, hi) = match &shape {
            Shape::Strip(a, b, half) => {
                let (a, b) = (flat(*a), flat(*b));
                (a.min(b) - *half, a.max(b) + *half)
            }
            Shape::Ring(ring, _) => ring
                .iter()
                .fold((DVec2::INFINITY, DVec2::NEG_INFINITY), |(lo, hi), &p| {
                    (lo.min(p), hi.max(p))
                }),
        };
        let cell = |p: DVec2| (p / CELL).floor().as_ivec2();
        let (lo, hi) = (cell(lo - SEE), cell(hi + SEE));
        let id = self.shapes.len() as u32;
        for at in (lo.x..=hi.x).flat_map(|x| (lo.y..=hi.y).map(move |z| (x, z))) {
            self.cells.entry(at).or_default().push(id);
            if what == What::Fast {
                self.fast.insert(at);
            }
        }
        self.shapes.push((what, bridge, shape));
    }

    /// Whether a freeway or a ramp may be within `SEE` of `p`.
    fn fast_near(&self, p: DVec2) -> bool {
        let cell = (p / CELL).floor().as_ivec2();
        self.fast.contains(&(cell.x, cell.y))
    }

    /// What is near `p`: what it is, whether a bridge, how far off, m, less
    /// than 0 inside it, and how high.
    fn near(&self, p: DVec2) -> impl Iterator<Item = (What, bool, f64, f64)> + '_ {
        let cell = (p / CELL).floor().as_ivec2();
        let ids = self.cells.get(&(cell.x, cell.y)).into_iter().flatten();
        ids.map(move |&id| {
            let (what, bridge, shape) = &self.shapes[id as usize];
            let (far, y) = match shape {
                Shape::Strip(a, b, half) => {
                    let (far, t) = off(flat(*a), flat(*b), p);
                    (far - half, a.y + (b.y - a.y) * t)
                }
                Shape::Ring(ring, y) => {
                    let sides = (0..ring.len()).map(|k| (ring[k], ring[(k + 1) % ring.len()]));
                    let edge = sides.map(|(a, b)| off(a, b, p).0).fold(SEE, f64::min);
                    let within = inside(std::slice::from_ref(ring), p);
                    (if within { -edge } else { edge }, *y)
                }
            };
            (*what, *bridge, far, y)
        })
    }

    /// The room there is at `p`, and the nearest street: whether homes are
    /// along it, and its height.
    fn look(&self, p: DVec2) -> (Room, (bool, f64)) {
        let mut room = Room {
            fast: SEE,
            street: SEE,
            house: SEE,
            other: SEE,
        };
        let mut street = (false, 0.0);
        for (what, _, far, y) in self.near(p) {
            let least = match what {
                What::Fast => &mut room.fast,
                What::Homes | What::Street => {
                    if far < room.street {
                        street = (what == What::Homes, y);
                    }
                    &mut room.street
                }
                What::House => &mut room.house,
                What::Other => &mut room.other,
            };
            *least = least.min(far);
        }
        (room, street)
    }

    fn room(&self, p: DVec2) -> Room {
        self.look(p).0
    }

    /// How far off the freeway or ramp nearest `p` is, and how high.
    fn road(&self, p: DVec2) -> (f64, f64) {
        let roads = self.near(p).filter(|(what, ..)| *what == What::Fast);
        let roads = roads.map(|(_, _, far, y)| (far, y));
        let nearest = roads.min_by(|a, b| a.0.total_cmp(&b.0));
        nearest.unwrap_or((SEE, f64::NEG_INFINITY))
    }

    /// How far off `p` the nearest bridge is, and the nearest road that is
    /// none.
    fn under(&self, p: DVec2) -> (f64, f64) {
        let (mut over, mut road) = (SEE, SEE);
        for (what, bridge, far, _) in self.near(p) {
            match (what, bridge) {
                (What::House | What::Other, _) => {}
                (_, true) => over = over.min(far),
                (_, false) => road = road.min(far),
            }
        }
        (over, road)
    }

    /// What comes first straight off the edge at `place`, within `FAR`.
    fn past(&self, place: &Place) -> Past {
        let (mut x, mut free) = (1.0, FAR);
        while x < FAR {
            let (room, (homes, y)) = self.look(flat(place.at) + place.out * x);
            if room.house.min(room.other) < 0.1 {
                free = free.min(x);
            }
            let found = match (room.fast < 0.1, room.street < 0.1, homes) {
                (true, ..) => Some(What::Fast),
                (_, true, true) => Some(What::Homes),
                (_, true, false) => Some(What::Street),
                _ => None,
            };
            if let Some(what) = found {
                return Past {
                    road: Some((what, x, y - place.at.y)),
                    free: free.min(x),
                };
            }
            // Past the first thing only the roads count.
            let next = match free < FAR {
                true => room.fast.min(room.street),
                false => room.fast.min(room.others()),
            };
            x += next.max(0.3);
        }
        Past { road: None, free }
    }
}

/// The edges of the freeways and ramps in and near a tile, the land past
/// them, and what stands there that keeps its place.
struct Verge<'a> {
    tile: &'a Tile,
    land: Land,
    /// Places in a row along each edge.
    runs: Vec<Vec<Place>>,
    posts: &'a [DVec2],
    views: &'a [View],
}

impl Verge<'_> {
    /// The height of the ground at `p`.
    fn ground(&self, p: DVec2) -> f64 {
        let corner = corner(self.id());
        let terrain = &self.tile.terrain;
        terrain.sample(p.x - corner.x, p.y - corner.z)
    }

    fn id(&self) -> TileId {
        (self.tile.tx, self.tile.tz)
    }

    /// Whether what stands beside the way on from `place` is this tile's: the
    /// tile where the land there lies has it, as its ground is known there.
    fn owns(&self, place: &Place) -> bool {
        let land = flat(place.at) + place.out * LAND;
        tile_of(land.x, land.y) == self.id()
    }

    /// Whether something that reaches up to `top` is in the way of what a
    /// driver must see. `meets` says how far along a view it is, 0 to 1, if it
    /// stands on it.
    fn hides(&self, top: f64, meets: impl Fn(DVec2, DVec2) -> Option<f64>) -> bool {
        self.views.iter().any(|View { eye, to }| {
            let up = meets(flat(*eye), flat(*to)).map(|t| eye.y + (to.y - eye.y) * t);
            up.is_some_and(|up| up < top + UNDER)
        })
    }

    /// How far off `p` the nearest post of a sign or lamp is, m.
    fn post(&self, p: DVec2) -> f64 {
        let far = self.posts.iter().map(|q| q.distance(p));
        far.fold(f64::INFINITY, f64::min)
    }
}

/// What stands beside the freeways in one tile.
pub struct Roadside {
    panels: Vec<Panel>,
    held: Vec<Held>,
    cover: Geometry,
}

/// Works out what stands beside the freeways in `tile`, clear of `posts`:
/// where those of the signs and lamps in it stand. Its trees join the tile's.
pub fn plan(graph: &RoadGraph, edges: &Edges, posts: &[DVec2], tile: &mut Tile) -> Roadside {
    let id = (tile.tx, tile.tz);
    let lo = flat(corner(id));
    let mut side = Roadside {
        panels: Vec::new(),
        held: Vec::new(),
        cover: Geometry::new(corner(id) + MIDDLE),
    };
    let runs = edges.runs(graph, lo - PAST, lo + TILE_SIZE + PAST);
    if runs.is_empty() {
        return side;
    }
    let verge = Verge {
        land: Land::new(graph, tile),
        tile,
        runs,
        posts,
        views: edges.views(id),
    };
    let runs = verge.runs.iter();
    let banks: Vec<_> = runs.clone().map(|r| banks::banks(&verge, r)).collect();
    side.held = banks::walls(&verge, &banks);
    let ends = runs.zip(&banks).map(|(r, b)| End::new(&verge, r, b));
    let ends: Vec<End> = ends.collect();
    side.panels = walls::walls(&verge, &ends);
    cover::build(&mut side.cover, &verge);
    let plants = plants::plants(&verge, &ends, &side.panels);
    plants::prune(&mut tile.trees, &side.panels);
    tile.trees.extend(plants);
    side
}

impl Roadside {
    /// What the car meets of it, but for the trees.
    pub fn solids(&self) -> Vec<Wall> {
        let panels = self.panels.iter().map(Panel::wall);
        panels
            .chain(self.held.iter().flat_map(Held::walls))
            .collect()
    }

    /// Draws it: the walls with the buildings, the posts of the fences with
    /// what shows only from near, and their chain link; and gives what lies on
    /// the ground.
    pub fn build(
        mut self,
        walls: &mut Geometry,
        posts: &mut Geometry,
        links: &mut Geometry,
    ) -> Geometry {
        for panel in &self.panels {
            panel.build(walls, posts, links);
        }
        for held in &self.held {
            held.build(walls, &mut self.cover);
        }
        self.cover
    }
}
