//! The campus planting: every tree on the grounds where it stands, as tall
//! and as wide as it is, from the lidar survey and aerial imagery
//! (`plants.py` writes `plants/data.rs`; its header says how).
//!
//! Trees, palms and conifers join the map's, so the street props draw
//! them as they draw the city's and their trunks stop the car while their
//! crowns do not. Clumping fan palms stand as a few short palms of falling
//! heights close together. What only the campus has is drawn here: the
//! Italian cypresses, as dark green spindles.

#[rustfmt::skip]
mod data;

use super::Lot;
use crate::world::landmarks::kit::Finish;
use pitstop_map::tile::TreeKind;

/// What a tree is, as far as its drawing goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Broadleaf,
    /// A tall thin Mexican or California fan palm.
    FanPalm,
    /// A Canary Island date palm: a thick trunk under a big head of
    /// arching feathery fronds.
    DatePalm,
    /// A Mediterranean fan palm: several short trunks from one root.
    Clump,
    /// A redwood, cedar or pine.
    Conifer,
    /// An Italian cypress: a narrow dark column.
    Cypress,
}

/// A tree: its kind, its trunk at `[x, z]` in world meters, its height and
/// its crown's width in meters.
pub struct Plant(pub Kind, pub [f32; 2], pub f32, pub f32);

/// The dark, slightly blue green of an Italian cypress in sun.
const CYPRESS: Finish = Finish::Paint(0x2E4A2C, 0.95, 0.0);
const BARK: Finish = Finish::Paint(0x4A3B30, 0.95, 0.0);

pub fn build(lot: &mut Lot) {
    for &Plant(kind, at, height, crown) in data::TREES {
        match kind {
            Kind::Broadleaf => lot.tree(at, height, crown, TreeKind::Broadleaf),
            Kind::FanPalm | Kind::DatePalm => lot.tree(at, height, crown, TreeKind::Palm),
            Kind::Conifer => lot.tree(at, height, crown, TreeKind::Conifer),
            Kind::Clump => clump(lot, at, height, crown),
            Kind::Cypress if lot.owns(at) => cypress(lot, at, height, crown),
            Kind::Cypress => {}
        }
    }
}

/// Three to five palms of falling heights round the clump's middle, each
/// as a fan palm of its own.
fn clump(lot: &mut Lot, [x, z]: [f32; 2], height: f32, crown: f32) {
    let stems = 3 + (x * 7.0 + z * 13.0).rem_euclid(3.0) as usize;
    let spread = (crown / 4.0).clamp(0.4, 1.0);
    for k in 0..stems {
        let a = k as f32 / stems as f32 * std::f32::consts::TAU + x;
        let tall = height * (1.0 - 0.12 * k as f32);
        let at = [x + spread * a.cos(), z + spread * a.sin()];
        lot.tree(at, tall, 2.0, TreeKind::Palm);
    }
}

/// An Italian cypress: a short trunk under a column of foliage that
/// swells a little a third of the way up and closes to a point.
fn cypress(lot: &mut Lot, at: [f32; 2], height: f32, crown: f32) {
    let (h, r) = (f64::from(height), f64::from(crown / 2.0).clamp(0.6, 1.6));
    let mut kit = lot.kit(at);
    let fine = &mut kit.fine;
    fine.cylinder([0.0, 0.0], 0.15, 0.0, 0.6, BARK, BARK);
    let sides = 10;
    let spindle = [(0.4, 0.8), (0.35 * h, 1.0), (0.75 * h, 0.7)];
    for w in spindle.windows(2) {
        let [(from, a), (to, b)] = [w[0], w[1]];
        fine.frustum([0.0, 0.0], [a * r, b * r], [from, to], sides, [CYPRESS; 2]);
    }
    fine.cone([0.0, 0.0], 0.7 * r, 0.75 * h, 0.25 * h, sides, CYPRESS);
    kit.posts(&[[0.0, 0.0]], 0.2);
    lot.keep(kit);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_plant_stands_on_the_campus_and_is_plausible() {
        let campus: Vec<_> = super::super::osm::PRECINCT
            .iter()
            .map(|&p| super::super::point(p))
            .collect();
        for &Plant(kind, at, height, crown) in data::TREES {
            let p = super::super::point(at);
            assert!(
                pitstop_map::tile::inside(std::slice::from_ref(&campus), p),
                "{kind:?} at {at:?}"
            );
            assert!((3.0..60.0).contains(&height), "{kind:?} at {at:?}");
            assert!((0.5..30.0).contains(&crown), "{kind:?} at {at:?}");
        }
        let count = |k| data::TREES.iter().filter(|t| t.0 == k).count();
        // The campus's character: hundreds of trees, rows of palms, a few
        // cypresses and conifers.
        assert!(data::TREES.len() > 800);
        assert!(count(Kind::FanPalm) + count(Kind::DatePalm) > 100);
        assert!(count(Kind::Cypress) > 0 && count(Kind::Conifer) > 20);
    }
}
