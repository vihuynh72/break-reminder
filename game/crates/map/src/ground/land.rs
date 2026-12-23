//! The land along the roads: the elevation, cut and filled so that it meets
//! every road at ground level and stays under every bridge.

use super::{MapGround, Near, Road, PAST_END};
use glam::DVec2;

/// The farthest past its edge that a road shapes the land, m.
pub(super) const LAND: f64 = 24.0;
/// Meters past the edge of any road where the land still takes its height.
const SHOULDER: f64 = 1.0;
/// Meters more where it does beside a freeway or ramp, and over the walk of a
/// street under a bank.
const VERGE: f64 = 4.7;
/// How far past the edge of a street a bank over it is cut back, m: its walk
/// and most of a cell of the terrain, so it does not slope up over the walk.
const FOOT: f64 = 7.5;
/// Meters over which the land runs from a road's height out to the elevation,
/// and beside a freeway or ramp the steepest it does, unless the ground there
/// is so far up or down that it would not get there by `LAND`.
const BLEND: f64 = 8.0;
const CUT: f64 = 0.5;
/// Ground this far over the edge of a street, and this much more for each meter
/// away from it, is a bank and not the slope the street lies on, m.
const BANK: f64 = 0.1;

/// A road: whether it is an intersection, and the number of its node or else
/// of its segment.
pub type RoadName = (bool, u32);

/// Whether ground `over` a street's edge, `outside` meters from it, is a bank.
fn bank(over: f64, outside: f64) -> bool {
    over > BANK * (1.0 + outside)
}

impl MapGround {
    /// The land at `(x, z)`, `ground` high before the roads, and how far past
    /// the edge of the nearest road at ground level that is. Made for a ground
    /// from [`MapGround::for_land`].
    pub fn land(&self, x: f64, z: f64, ground: f64) -> (f64, f64) {
        let p = DVec2::new(x, z);
        let near: Vec<Near> = self.beside(p, LAND).collect();
        let nearest = near.iter().copied().reduce(|a, b| a.or(b, ground));
        let (land, past) = match nearest {
            Some(on) if on.outside <= 0.0 => (on.height, 0.0),
            Some(nearest) => (self.between(&near, nearest, ground), nearest.outside),
            None => (ground, f64::INFINITY),
        };
        (
            self.ceiling(p, land).map_or(land, |top| land.min(top)),
            past,
        )
    }

    /// Off the road, beside a freeway or ramp, the land runs from the edge of
    /// one road straight to the edge of the next, whatever their heights.
    /// Elsewhere it has the height of the nearest road. Further off both run
    /// out to the elevation.
    fn between(&self, near: &[Near], nearest: Near, ground: f64) -> f64 {
        // The nearest part of each road.
        let mut roads: Vec<Near> = Vec::new();
        for part in near {
            match roads
                .iter_mut()
                .find(|road| self.name(road) == self.name(part))
            {
                Some(road) if part.outside < road.outside => *road = *part,
                Some(_) => {}
                None => roads.push(*part),
            }
        }
        if !roads.iter().any(|road| self.fast(road)) {
            let free = ((nearest.outside - SHOULDER) / BLEND).clamp(0.0, 1.0);
            return nearest.height + (ground - nearest.height) * free;
        }
        let (mut sum, mut all, mut free) = (0.0, 0.0, 1.0);
        for road in &roads {
            let (fast, over) = (self.fast(road), ground - road.height);
            let edge = road.outside - SHOULDER;
            let off = if fast { edge } else { edge - VERGE };
            let weight = 1.0 / off.max(0.01) - 1.0 / (LAND - SHOULDER);
            (sum, all) = (sum + weight * road.height, all + weight);
            let level = fast || bank(over, road.outside);
            let past = if level { edge - VERGE } else { edge };
            let run = (over.abs() / CUT).clamp(BLEND, LAND - SHOULDER - VERGE);
            free *= (past / run).clamp(0.0, 1.0);
        }
        let roads = sum / all;
        roads + (ground - roads) * free
    }

    /// The lowest pavement at ground level within `reach` meters of `p`: which
    /// road's it is, and its height.
    pub fn lowest(&self, p: DVec2, reach: f64) -> Option<(RoadName, f64)> {
        self.beside(p, reach)
            .min_by(|a, b| a.height.total_cmp(&b.height))
            .map(|near| (self.name(&near), near.height))
    }

    /// The height of `road` where it passes nearest `p`, if it does within
    /// `LAND`.
    pub fn height_beside(&self, road: RoadName, p: DVec2) -> Option<f64> {
        self.beside(p, LAND)
            .filter(|near| self.name(near) == road)
            .min_by(|a, b| a.outside.total_cmp(&b.outside))
            .map(|near| near.height)
    }

    fn name(&self, near: &Near) -> RoadName {
        match near.road {
            Road::Piece(i) => (false, self.pieces[i as usize].segment),
            Road::Junction(n) => (true, n),
        }
    }

    /// The height that `land` at `p` stays under so none of it shows on a road
    /// or its walk: a little less than that of a bridge, inside its deck, and
    /// that of a street with a bank over it.
    fn ceiling(&self, p: DVec2, land: f64) -> Option<f64> {
        const REACH: f64 = SHOULDER + VERGE;
        let decks = (self.roads.at(p.x, p.y).iter())
            .map(|&i| &self.pieces[i as usize])
            .filter(|piece| piece.bridge)
            .map(|piece| piece.beside(p))
            .filter(|&(_, outside, _)| outside < REACH)
            .map(|(height, ..)| height);
        let joints = (self.junction_grid.at(p.x, p.y).iter())
            .filter(|&&n| self.patches[n as usize].elevated)
            .filter(|&&n| self.past_joint(n, p) < REACH)
            .map(|&n| self.patches[n as usize].height(p));
        let streets = (self.beside(p, FOOT))
            .filter(|c| c.center < PAST_END && !self.fast(c))
            .filter(|c| bank(land - c.height, c.outside))
            .map(|c| c.height);
        (decks.chain(joints).map(|y| y - 0.3))
            .chain(streets)
            .reduce(f64::min)
    }

    /// Whether a freeway or ramp, or where only those meet.
    fn fast(&self, near: &Near) -> bool {
        match near.road {
            Road::Piece(i) => self.pieces[i as usize].fast,
            Road::Junction(n) => self.patches[n as usize].fast,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::grid_city;
    use crate::graph::{RoadClass, RoadGraph, Segment};
    use glam::DVec3;
    use std::sync::Arc;

    /// Roads 12 m wide from west to east: each its class, its height, how far
    /// south it lies, and where it starts and ends.
    fn roads(of: &[(RoadClass, f64, f64, [f64; 2])]) -> MapGround {
        let city = grid_city(2);
        let segments = of.iter().map(|&(class, y, z, ends)| Segment {
            class,
            centerline: ends.map(|x| DVec3::new(x, y, z)).to_vec(),
            width: 12.0,
            ..city.segments[0].clone()
        });
        MapGround::for_land(Arc::new(RoadGraph {
            segments: segments.collect(),
            ..Default::default()
        }))
    }

    #[test]
    fn land_between_two_roads_runs_from_edge_to_edge() {
        // A freeway 4 m over a ramp, with 12 m of land between them, higher
        // than both before.
        let far = [-100.0, 100.0];
        let ground = roads(&[
            (RoadClass::Motorway, 24.0, 0.0, far),
            (RoadClass::Ramp, 20.0, 24.0, far),
        ]);
        let land = |z: f64| ground.land(0.0, z, 26.0).0;
        assert!((land(7.0) - 24.0).abs() < 0.01 && (land(17.0) - 20.0).abs() < 0.01);
        for k in 0..120 {
            let z = 6.0 + f64::from(k) * 0.1;
            let drop = land(z) - land(z + 0.1);
            assert!((-1e-9..0.07).contains(&drop), "{drop} m down at {z}");
        }
    }

    #[test]
    fn a_high_bank_meets_the_hill_without_a_step() {
        // The hill beside a freeway climbs one in one to 25 m over it.
        let ground = roads(&[(RoadClass::Motorway, 20.0, 0.0, [-100.0, 100.0])]);
        let land = |z: f64| ground.land(0.0, z, 20.0 + (z - 6.0).min(25.0)).0;
        assert_eq!(land(35.0), 45.0);
        for k in 0..300 {
            let z = 6.0 + f64::from(k) * 0.1;
            let up = land(z + 0.1) - land(z);
            assert!((-1e-9..0.25).contains(&up), "{up} m up at {z}");
        }
    }

    #[test]
    fn a_bank_stands_back_from_the_walk_of_a_street() {
        // A freeway on a bank 8 m over a street, with 12 m between them.
        let far = [-100.0, 100.0];
        let ground = roads(&[
            (RoadClass::Motorway, 28.0, 0.0, far),
            (RoadClass::Residential, 20.0, 24.0, far),
        ]);
        let land = |z: f64| ground.land(0.0, z, 28.0).0;
        assert_eq!(land(10.6), 20.0);
        assert!(land(10.4) > 22.0, "{}", land(10.4));
    }

    #[test]
    fn land_falls_away_past_the_end_of_a_freeway() {
        // A freeway ends at a bridge, 8 m over a street that crosses past it.
        let ground = roads(&[(RoadClass::Motorway, 28.0, 0.0, [-100.0, 0.0])]);
        assert!(ground.land(-1.0, 0.0, 20.0).0 > 27.99);
        let ahead = ground.land(12.0, 0.0, 20.0).0;
        assert!(
            (ahead - ground.land(-5.0, 18.0, 20.0).0).abs() < 1.0,
            "{ahead}"
        );
        assert!(ahead < 26.0, "{ahead}");
    }
}
