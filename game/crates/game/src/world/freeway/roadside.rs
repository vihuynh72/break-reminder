//! The land beside freeways and ramps. `Edges` has the edges of all their
//! pavement, worked out once for a map. `Land` says what lies past them in one
//! tile.

mod edges;
#[cfg(test)]
mod proof;

use super::rail::flat;
use crate::world::{corner, roads};
use bevy::math::{DVec2, DVec3};
pub use edges::Edges;
use edges::Place;
use pitstop_map::{
    graph::{NodeId, RoadClass, RoadGraph},
    tile::{inside, AreaKind, BuildingKind, Tile, TILE_SIZE},
};
use std::collections::HashMap;

/// How far past a tile its edges are followed, m: what stands at one place
/// depends on those this near.
const PAST: f64 = 75.0;
/// How far off an edge one looks for what comes first there, m.
const FAR: f64 = 160.0;
/// The side of a square of the land, and how far around a point `Land::room`
/// measures, m.
const CELL: f64 = 32.0;
const SEE: f64 = 40.0;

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
    shapes: Vec<(What, Shape)>,
    cells: HashMap<(i32, i32), Vec<u32>>,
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
                land.add(what, Shape::Strip(w[0], w[1], half));
            }
        }
        for id in graph.nodes_near(lo, hi) {
            let what = match edges::joint(graph, id) {
                true => What::Fast,
                false => What::Street,
            };
            let outline = roads::outline(graph, id as NodeId);
            land.add(what, Shape::Ring(outline, graph.nodes[id as usize].pos.y));
        }
        for building in &tile.buildings {
            let what = match building.kind {
                BuildingKind::House | BuildingKind::Apartments => What::House,
                _ => What::Other,
            };
            land.add(what, Shape::Ring(building.footprint.clone(), 0.0));
        }
        for area in &tile.areas {
            if matches!(area.kind, AreaKind::Water | AreaKind::Parking) {
                land.add(What::Other, Shape::Ring(area.outline.clone(), 0.0));
            }
        }
        let on = |p: DVec2| DVec3::new(p.x, 0.0, p.y);
        for w in tile.rails.iter().flat_map(|r| r.path.windows(2)) {
            land.add(What::Other, Shape::Strip(on(w[0]), on(w[1]), 2.0));
        }
        land
    }

    fn add(&mut self, what: What, shape: Shape) {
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
        }
        self.shapes.push((what, shape));
    }

    /// What is near `p`: what it is, how far off, m, less than 0 inside it, and
    /// how high.
    fn near(&self, p: DVec2) -> impl Iterator<Item = (What, f64, f64)> + '_ {
        let cell = (p / CELL).floor().as_ivec2();
        let ids = self.cells.get(&(cell.x, cell.y)).into_iter().flatten();
        ids.map(move |&id| {
            let (what, shape) = &self.shapes[id as usize];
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
            (*what, far, y)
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
        for (what, far, y) in self.near(p) {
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
