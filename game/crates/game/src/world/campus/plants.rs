//! The campus planting: every tree on the grounds where it stands, as tall
//! and as wide as it is, and the shrubs, roses and hedges between them,
//! from the lidar survey and aerial imagery (`plants.py` writes
//! `plants/data.rs`; its header says how), and the hedges OpenStreetMap
//! maps.
//!
//! All of it joins the map's trees, so it is drawn as the city's is (see
//! `world::trees`): trunks stop the car, while crowns and shrubs do not.

#[rustfmt::skip]
pub(super) mod data;

use super::osm::LINES;
use super::plan::Stroke;
use super::{point, Lot};
use pitstop_map::tile::TreeKind;

/// What a tree is, as far as its drawing goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Broadleaf,
    /// A weeping California pepper.
    Pepper,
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

/// A clipped hedge's height and width, and how far apart the shrubs that
/// make it stand, m.
const HEDGE: [f32; 3] = [1.2, 1.0, 0.5];

pub fn build(lot: &mut Lot) {
    for &Plant(kind, at, height, crown) in data::TREES {
        let (kind, crown) = match kind {
            Kind::Broadleaf => (TreeKind::Broadleaf, crown),
            Kind::Pepper => (TreeKind::Weeping, crown),
            // Drawn as a fan palm while its head is narrow for its height.
            Kind::FanPalm => (TreeKind::Palm, crown.min(0.4 * height)),
            Kind::DatePalm => (TreeKind::Palm, crown),
            Kind::Clump => (TreeKind::ClumpPalm, crown),
            Kind::Conifer => (TreeKind::Conifer, crown),
            Kind::Cypress => (TreeKind::Cypress, crown),
        };
        lot.tree(at, height, crown, kind);
    }
    for (bed, kind) in [
        (data::SHRUBS, TreeKind::Shrub),
        (data::ROSES, TreeKind::FloweringShrub),
    ] {
        for &[x, z, radius, height] in bed {
            lot.tree([x, z], height, 2.0 * radius, kind);
        }
    }
    let [tall, wide, apart] = HEDGE;
    for line in LINES.iter().filter(|l| l.stroke == Stroke::Hedge) {
        for w in line.path.windows(2) {
            let (a, b) = (point(w[0]), point(w[1]));
            let steps = (a.distance(b) / f64::from(apart)).ceil().max(1.0) as usize;
            for k in 0..steps {
                let p = a.lerp(b, (k as f64 + 0.5) / steps as f64);
                lot.tree([p.x as f32, p.y as f32], tall, wide, TreeKind::Hedge);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_plant_stands_on_the_campus_and_is_plausible() {
        let campus: Vec<_> = super::super::osm::PRECINCT
            .iter()
            .map(|&p| point(p))
            .collect();
        let on_campus = |at| pitstop_map::tile::inside(std::slice::from_ref(&campus), point(at));
        for &Plant(kind, at, height, crown) in data::TREES {
            assert!(on_campus(at), "{kind:?} at {at:?}");
            assert!((3.0..60.0).contains(&height), "{kind:?} at {at:?}");
            assert!((0.5..30.0).contains(&crown), "{kind:?} at {at:?}");
        }
        for &[x, z, radius, height] in data::SHRUBS {
            assert!(on_campus([x, z]) && radius < 2.0 && height <= 2.0);
        }
        let count = |k| data::TREES.iter().filter(|t| t.0 == k).count();
        // The campus's character: hundreds of trees, rows of palms, a few
        // cypresses, conifers and weeping peppers.
        assert!(data::TREES.len() > 800 && data::SHRUBS.len() > 500 && !data::ROSES.is_empty());
        assert!(count(Kind::FanPalm) + count(Kind::DatePalm) > 100);
        assert!(count(Kind::Cypress) > 0 && count(Kind::Conifer) > 20 && count(Kind::Pepper) > 3);
    }
}
