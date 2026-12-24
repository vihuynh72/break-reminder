//! The university campus as the game has it: the map with the campus on it,
//! the drawing of what stands there many times over, and its people. Its
//! shapes are `pitstop_landmarks::campus`, whose header says how to add to
//! them.

mod draw;
pub mod people;

pub use draw::{chain_link, sample as sample_object, spawn};
pub use pitstop_landmarks::campus::{build, lots, on_grounds, placed, solids, way_in, Placed};

use super::decks::Decks;
use super::props::POLE;
use super::WorldSource;
use pitstop_landmarks::campus::{bounds, furnish, objects, osm, plan, point, streets};
use pitstop_map::{
    graph::RoadGraph,
    tile::{Neighborhood, Tile},
};
use std::sync::Arc;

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
        let graph = Arc::new(streets(&map.graph()));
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
        let graph = self.graph();
        furnish(&mut tile, &graph);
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

#[cfg(test)]
mod tests {
    use super::*;
    use pitstop_landmarks::campus::plants::listed;

    /// Every tree and shrub the data lists is planted, but for the shrubs
    /// left bare: run over the real map, the street module's building
    /// check leaves none out, as the script leaves out those it would.
    /// `PITSTOP_PACK=<pack> cargo test
    /// -p pitstop-game every_listed_plant -- --ignored`.
    #[test]
    #[ignore = "needs the downtown pack"]
    fn every_listed_plant_is_planted() {
        use bevy::math::{DVec2, DVec3};
        use std::collections::BTreeSet;
        let pack = pitstop_map::pack::Pack::open(std::env::var("PITSTOP_PACK").unwrap()).unwrap();
        let grounds = Grounds::new(pack);
        let listed = listed();
        let tiles: BTreeSet<_> = listed
            .iter()
            .map(|&[x, z]| pitstop_map::tile::tile_of(f64::from(x), f64::from(z)))
            .collect();
        let planted: Vec<DVec2> = tiles
            .into_iter()
            .filter_map(|(tx, tz)| grounds.tile(tx, tz))
            .flat_map(|tile| crate::world::trees::plants(&tile, DVec3::ZERO))
            .map(|p| DVec2::new(f64::from(p.base.x), f64::from(p.base.z)))
            .collect();
        let missing: Vec<_> = listed
            .into_iter()
            .filter(|&at| !planted.iter().any(|p| p.distance(point(at)) < 0.01))
            .collect();
        assert!(missing.is_empty(), "left out: {missing:?}");
    }
}
