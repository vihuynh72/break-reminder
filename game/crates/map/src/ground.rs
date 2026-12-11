//! The ground under the wheels: terrain from the loaded tiles, plus bridge decks.

use crate::graph::{RoadGraph, Segment};
use crate::index::{flat, Grid};
use crate::tile::{tile_of, HeightGrid, Tile, TILE_SIZE};
use glam::{DVec2, DVec3};
use pitstop_core::ground::{Contact, Ground, Surface};
use std::{collections::HashMap, sync::Arc};

pub struct MapGround {
    graph: Arc<RoadGraph>,
    terrain: HashMap<(i32, i32), HeightGrid>,
    /// Segments, by their centerline pieces widened to the road edges.
    roads: Grid,
    /// Nodes, by their intersection outlines.
    junctions: Grid,
}

enum Level {
    Terrain(f64),
    Deck(f64, DVec3),
}

impl MapGround {
    /// Ground with no tiles loaded yet, so no height anywhere.
    pub fn new(graph: Arc<RoadGraph>) -> MapGround {
        let mut roads = Vec::new();
        for (id, segment) in graph.segments.iter().enumerate() {
            let half = DVec2::splat(f64::from(segment.width) / 2.0);
            for w in segment.centerline.windows(2) {
                roads.push((
                    id as u32,
                    flat(w[0].min(w[1])) - half,
                    flat(w[0].max(w[1])) + half,
                ));
            }
        }
        let junctions: Vec<_> = graph
            .nodes
            .iter()
            .enumerate()
            .filter(|(_, node)| !node.outline.is_empty())
            .map(|(id, node)| {
                let lo = node
                    .outline
                    .iter()
                    .fold(DVec2::INFINITY, |lo, &p| lo.min(p));
                let hi = node
                    .outline
                    .iter()
                    .fold(DVec2::NEG_INFINITY, |hi, &p| hi.max(p));
                (id as u32, lo, hi)
            })
            .collect();
        MapGround {
            roads: Grid::new(32.0, &roads),
            junctions: Grid::new(32.0, &junctions),
            graph,
            terrain: HashMap::new(),
        }
    }

    pub fn add_tile(&mut self, tile: &Tile) {
        self.terrain
            .insert((tile.tx, tile.tz), tile.terrain.clone());
    }

    pub fn remove_tile(&mut self, tx: i32, tz: i32) {
        self.terrain.remove(&(tx, tz));
    }

    fn terrain(&self, x: f64, z: f64) -> Option<f64> {
        let (tx, tz) = tile_of(x, z);
        let grid = self.terrain.get(&(tx, tz))?;
        Some(grid.sample(x - f64::from(tx) * TILE_SIZE, z - f64::from(tz) * TILE_SIZE))
    }

    /// The terrain or bridge deck closest to `near_y`.
    fn level(&self, x: f64, z: f64, near_y: f64) -> Option<Level> {
        let y = self.terrain(x, z)?;
        let (mut best, mut gap) = (Level::Terrain(y), (y - near_y).abs());
        for &s in self.roads.at(x, z) {
            let segment = &self.graph.segments[s as usize];
            if !segment.bridge {
                continue;
            }
            if let Some((a, b, t)) = nearest_piece(segment, DVec2::new(x, z)) {
                let y = a.y + (b.y - a.y) * t;
                if (y - near_y).abs() < gap {
                    let along = b - a;
                    let across = DVec3::new(-along.z, 0.0, along.x);
                    (best, gap) = (
                        Level::Deck(y, across.cross(along).normalize_or(DVec3::Y)),
                        (y - near_y).abs(),
                    );
                }
            }
        }
        Some(best)
    }

    /// On a road at ground level or inside an intersection.
    fn on_road(&self, x: f64, z: f64) -> bool {
        let p = DVec2::new(x, z);
        self.roads.at(x, z).iter().any(|&s| {
            let segment = &self.graph.segments[s as usize];
            !segment.bridge && nearest_piece(segment, p).is_some()
        }) || self
            .junctions
            .at(x, z)
            .iter()
            .any(|&n| inside(&self.graph.nodes[n as usize].outline, p))
    }
}

impl Ground for MapGround {
    fn contact(&self, x: f64, z: f64, near_y: f64) -> Option<Contact> {
        Some(match self.level(x, z, near_y)? {
            Level::Deck(height, normal) => Contact {
                height,
                normal,
                surface: Surface::Asphalt,
            },
            Level::Terrain(height) => {
                const E: f64 = 0.5;
                let h = |dx: f64, dz: f64| self.terrain(x + dx, z + dz).unwrap_or(height);
                Contact {
                    height,
                    normal: DVec3::new(h(-E, 0.0) - h(E, 0.0), 2.0 * E, h(0.0, -E) - h(0.0, E))
                        .normalize(),
                    surface: if self.on_road(x, z) {
                        Surface::Asphalt
                    } else {
                        Surface::Grass
                    },
                }
            }
        })
    }
}

/// The centerline piece nearest `p`, if `p` is within half the road width of
/// it: the piece's ends and the fraction of the way along it.
fn nearest_piece(segment: &Segment, p: DVec2) -> Option<(DVec3, DVec3, f64)> {
    let mut best = None;
    let mut reach = f64::from(segment.width) / 2.0;
    for w in segment.centerline.windows(2) {
        let (a, d) = (flat(w[0]), flat(w[1]) - flat(w[0]));
        let t = ((p - a).dot(d) / d.length_squared().max(1e-9)).clamp(0.0, 1.0);
        let dist = p.distance(a + d * t);
        if dist <= reach {
            (best, reach) = (Some((w[0], w[1], t)), dist);
        }
    }
    best
}

/// Whether `p` lies inside the polygon, by counting edge crossings.
fn inside(polygon: &[DVec2], p: DVec2) -> bool {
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
        let mut graph = grid_city(1);
        // Node 1 sits at (60, −60), where the street gaps meet.
        graph.nodes[1].outline = vec![
            DVec2::new(52.0, -68.0),
            DVec2::new(68.0, -68.0),
            DVec2::new(68.0, -52.0),
            DVec2::new(52.0, -52.0),
        ];
        let mut ground = MapGround::new(Arc::new(graph));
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
}
