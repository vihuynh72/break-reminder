//! The roads on the maps, square by square: only the squares in sight are
//! made, on a thread of their own, so a map of a whole region costs no more
//! than one of a few blocks. The further out a map is seen from, the larger
//! its squares, and the fewer and bolder the roads on them.

use super::{flat, junction, number, road, signal, Shapes, SignalLayer};
use bevy::{camera::visibility::RenderLayers, math::Vec2, prelude::*};
use pitstop_map::{
    graph::{Control, NodeId, RoadClass, RoadGraph, SegId},
    tile::TILE_SIZE,
};
use std::collections::{HashMap, HashSet};
use std::sync::{mpsc, Arc, Mutex};

/// The side of a square of the nearest level, m. Each level's are twice as
/// wide as the last's.
const SIDE: f64 = 2.0 * TILE_SIZE;
const LEVELS: usize = 6;
/// A map this many meters from top to bottom is the nearest level's, with
/// every road at its own width; each level's shows twice as many.
const NEAREST: f32 = 3_200.0;
/// The level from which on the small streets are left out.
const NO_STREETS: u8 = 3;
/// Squares asked for at once, so that a map moving on asks for what it shows
/// by then, and squares put up in a frame.
const ASKED: usize = 8;
const PUT_UP: usize = 4;
/// Roads this far past a view are still made for it, m: half the widest.
const EDGE: f32 = 40.0;
/// A freeway's number is noted about this often along it, m.
const SHIELD_EVERY: f32 = 700.0;

/// A square: how far out it is seen from, and its column and row.
type Square = (u8, i32, i32);

/// A freeway's number, its color and a place on the map plane where it goes.
pub struct Shield {
    pub number: String,
    pub color: Color,
    pub at: Vec2,
}

/// The road graph filed by where it is on the map.
#[derive(Resource, Clone)]
pub struct Filed(Arc<File>);

struct File {
    graph: Arc<RoadGraph>,
    /// The segments that start and the nodes that lie in each of the nearest
    /// level's squares.
    squares: HashMap<(i32, i32), (Vec<SegId>, Vec<NodeId>)>,
    /// Of each level's squares, those with roads and how far these reach.
    reach: [HashMap<(i32, i32), Rect>; LEVELS],
    shields: Vec<Shield>,
}

impl Filed {
    pub fn new(graph: Arc<RoadGraph>) -> Self {
        let mut squares: HashMap<(i32, i32), (Vec<SegId>, Vec<NodeId>)> = HashMap::new();
        let mut reach: [HashMap<(i32, i32), Rect>; LEVELS] = Default::default();
        let square = |p: bevy::math::DVec3| {
            let part = |v: f64| (v / SIDE).floor() as i32;
            (part(p.x), part(p.z))
        };
        let mut widen = |(x, z): (i32, i32), by: Rect| {
            for (level, reach) in reach.iter_mut().enumerate() {
                let all = reach.entry((x >> level, z >> level)).or_insert(by);
                *all = all.union(by);
            }
        };
        let mut shields: Vec<Shield> = Vec::new();
        for (id, segment) in graph.segments.iter().enumerate() {
            let line = &segment.centerline;
            let home = square(line[0]);
            squares.entry(home).or_default().0.push(id as SegId);
            let points = line.iter().map(|&p| flat(p));
            let all = points.fold(Rect::EMPTY, |r, p| r.union_point(p));
            widen(home, all.inflate(EDGE));
            if segment.class != RoadClass::Motorway {
                continue;
            }
            let middle = line[line.len() / 2];
            let Some((number, color)) = number(&segment.name, middle.z) else {
                continue;
            };
            let at = flat(middle);
            let near = |s: &Shield| s.number == number && s.at.distance(at) < SHIELD_EVERY;
            if !shields.iter().any(near) {
                shields.push(Shield {
                    number: number.to_string(),
                    color,
                    at,
                });
            }
        }
        for (id, node) in graph.nodes.iter().enumerate() {
            let home = square(node.pos);
            squares.entry(home).or_default().1.push(id as NodeId);
            widen(
                home,
                Rect::from_center_size(flat(node.pos), Vec2::splat(EDGE)),
            );
        }
        Filed(Arc::new(File {
            graph,
            squares,
            reach,
            shields,
        }))
    }

    pub fn shields(&self) -> &[Shield] {
        &self.0.shields
    }

    /// How many squares and corners a map round `at` is made of.
    #[cfg(test)]
    pub fn drawn(&self, at: Vec2, span: f32) -> (usize, usize) {
        let (level, view) = (
            level(span),
            Rect::from_center_size(at, Vec2::splat(1.4 * span)),
        );
        let reach = self.0.reach[usize::from(level)].iter();
        let seen = reach.filter(|(_, r)| !r.intersect(view).is_empty());
        let made: Vec<_> = seen
            .map(|(&(x, z), _)| self.0.draw((level, x, z)))
            .collect();
        let corners = made.iter().flatten().flatten().map(Mesh::count_vertices);
        (made.len(), corners.sum())
    }
}

impl File {
    /// The roads of a square, from freeways to collectors, then the small
    /// streets, then the signals.
    fn draw(&self, (level, x, z): Square) -> [Option<Mesh>; 3] {
        let mut shapes = [level; 3].map(|level| Shapes {
            level,
            ..Default::default()
        });
        let n = 1 << level;
        let homes = (x * n..(x + 1) * n).flat_map(|x| (z * n..(z + 1) * n).map(move |z| (x, z)));
        for (segments, nodes) in homes.filter_map(|home| self.squares.get(&home)) {
            for &id in segments {
                let segment = &self.graph.segments[id as usize];
                if shown(segment.class, level) {
                    let part = usize::from(small(segment.class));
                    road(&mut shapes[part], &self.graph, segment);
                }
            }
            for &id in nodes {
                let node = &self.graph.nodes[id as usize];
                // From further out the widened roads cover their joints.
                if level < 2 {
                    let classes = node.segments.iter();
                    let classes = classes.map(|&s| self.graph.segments[s as usize].class);
                    let part = usize::from(classes.map(small).all(|s| s));
                    junction(&mut shapes[part], &self.graph, id as usize);
                }
                if level == 0 && matches!(node.control, Control::Signal(_)) {
                    signal(&mut shapes[2], flat(node.pos));
                }
            }
        }
        shapes.map(Shapes::into_mesh)
    }
}

fn small(class: RoadClass) -> bool {
    matches!(class, RoadClass::Residential | RoadClass::Service)
}

/// Whether a kind of road shows from a level.
fn shown(class: RoadClass, level: u8) -> bool {
    let out = match class {
        RoadClass::Motorway | RoadClass::Arterial => return true,
        RoadClass::Collector | RoadClass::Ramp => NO_STREETS + 1,
        RoadClass::Residential => NO_STREETS,
        RoadClass::Service => NO_STREETS - 1,
    };
    level < out
}

/// How much wider than from near by the narrowest road of a kind is drawn
/// from a level: freeways as wide on the screen as ever, the others thinner
/// the further out, as they lie closer together there.
pub(super) fn widened(class: RoadClass, level: u8) -> f32 {
    let share = match class {
        RoadClass::Motorway => 1.0,
        RoadClass::Arterial => 0.8,
        RoadClass::Collector => 0.6,
        RoadClass::Ramp | RoadClass::Residential | RoadClass::Service => 0.5,
    };
    (share * f32::from(level)).exp2()
}

/// The level for a map with `span` meters from top to bottom.
pub fn level(span: f32) -> u8 {
    let level = (span / NEAREST).log2().ceil();
    level.clamp(0.0, LEVELS as f32 - 1.0) as u8
}

/// The squares put up for one of the maps.
pub struct Squares {
    roads: Filed,
    layer: usize,
    requests: mpsc::Sender<Square>,
    results: Mutex<mpsc::Receiver<(Square, [Option<Mesh>; 3])>>,
    asked: HashSet<Square>,
    drawn: HashMap<Square, Vec<Entity>>,
}

impl Squares {
    pub fn new(roads: Filed, layer: usize) -> Self {
        let (requests, jobs) = mpsc::channel::<Square>();
        let (done, results) = mpsc::channel();
        let file = roads.0.clone();
        std::thread::Builder::new()
            .name("map roads".into())
            .spawn(move || {
                for square in jobs {
                    if done.send((square, file.draw(square))).is_err() {
                        break;
                    }
                }
            })
            .expect("the map roads thread starts");
        Self {
            roads,
            layer,
            requests,
            results: Mutex::new(results),
            asked: HashSet::new(),
            drawn: HashMap::new(),
        }
    }

    /// Puts up the squares of `level` whose roads reach into `view`, nearest
    /// its middle first, and takes down those that do not reach into `keep`.
    /// Those of other levels stay until all of this one's are up. The
    /// materials are for the main roads and signals, and for small streets.
    pub fn show(
        &mut self,
        level: u8,
        (view, keep): (Rect, Rect),
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        materials: [&Handle<ColorMaterial>; 2],
    ) {
        for (square, made) in self.results.get_mut().unwrap().try_iter().take(PUT_UP) {
            self.asked.remove(&square);
            let [main, streets, signals] = made.map(|mesh| mesh.map(|m| Mesh2d(meshes.add(m))));
            let layer = RenderLayers::layer(self.layer);
            let mut up = Vec::new();
            for (mesh, material) in [main, streets].into_iter().zip(materials) {
                let Some(mesh) = mesh else { continue };
                let material = MeshMaterial2d(material.clone());
                up.push(commands.spawn((mesh, material, layer.clone())).id());
            }
            if let Some(mesh) = signals {
                let material = MeshMaterial2d(materials[0].clone());
                // Shown by how far in the map is.
                let signals = (SignalLayer, mesh, material, layer, Visibility::Hidden);
                up.push(commands.spawn(signals).id());
            }
            self.drawn.insert(square, up);
        }
        let reach = &self.roads.0.reach[usize::from(level)];
        let into = |r: &Rect, view: Rect| !r.intersect(view).is_empty();
        let mut wanted: Vec<(f32, Square)> = reach
            .iter()
            .filter(|(_, r)| into(r, view))
            .map(|(&(x, z), r)| (r.center().distance(view.center()), (level, x, z)))
            .filter(|(_, square)| !self.drawn.contains_key(square))
            .collect();
        wanted.sort_by(|a, b| a.0.total_cmp(&b.0));
        for &(_, square) in &wanted {
            if self.asked.len() < ASKED && self.asked.insert(square) {
                // Without its thread the map only goes without roads.
                let _ = self.requests.send(square);
            }
        }
        self.drawn.retain(|&(l, x, z), up| {
            let stays = if l == level {
                into(&reach[&(x, z)], keep)
            } else {
                !wanted.is_empty()
            };
            if !stays {
                for entity in up.drain(..) {
                    commands.entity(entity).despawn();
                }
            }
            stays
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pitstop_map::fixtures::grid_city;

    /// The corners of a mesh, and how many triangles are drawn from them.
    fn corners(mesh: &Option<Mesh>) -> (Vec<Vec2>, usize) {
        let Some(mesh) = mesh else {
            return (Vec::new(), 0);
        };
        let points = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
        let points = points.as_float3().unwrap().iter();
        (
            points.map(|p| Vec2::new(p[0], p[1])).collect(),
            mesh.indices().unwrap().len() / 3,
        )
    }

    #[test]
    fn every_road_is_in_one_square_of_each_level_within_its_reach() {
        let mut graph = grid_city(12);
        for (id, s) in graph.segments.iter_mut().enumerate() {
            s.class = [RoadClass::Arterial, RoadClass::Residential][id % 2];
        }
        let filed = Filed::new(Arc::new(graph)).0;
        // Every road there is, drawn in one piece.
        let whole = |level: u8, part: usize| -> usize {
            let mut shapes = Shapes {
                level,
                ..Default::default()
            };
            for s in &filed.graph.segments {
                if shown(s.class, level) && usize::from(small(s.class)) == part {
                    road(&mut shapes, &filed.graph, s);
                }
            }
            corners(&shapes.into_mesh()).1
        };
        for level in 2..LEVELS as u8 {
            let reach = &filed.reach[usize::from(level)];
            let mut drawn = [0, 0];
            for (&(x, z), r) in reach {
                let made = filed.draw((level, x, z));
                for part in [0, 1] {
                    let (points, triangles) = corners(&made[part]);
                    drawn[part] += triangles;
                    let wide = r.inflate(60.0 * widened(RoadClass::Arterial, level));
                    assert!(points.iter().all(|&p| wide.contains(p)));
                }
            }
            assert_eq!(drawn, [whole(level, 0), whole(level, 1)], "level {level}");
            assert_eq!(drawn[1] > 0, level < NO_STREETS, "level {level}");
        }
        assert!(filed.reach[0].len() > 1 && filed.reach[LEVELS - 1].len() <= 4);
    }

    #[test]
    fn a_map_seen_from_further_out_has_wider_squares() {
        assert_eq!([400.0, 3_200.0, 3_300.0].map(level), [0, 0, 1]);
        assert_eq!([12_000.0, 40_000.0, 1e9].map(level), [2, 4, 5]);
    }
}
