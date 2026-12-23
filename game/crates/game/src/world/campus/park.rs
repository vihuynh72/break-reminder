//! St. James Park, two blocks of lawn under old trees either side of North
//! 2nd Street: dark oaks, tall sycamores and a few conifers. The
//! lawns are the map's own ground, the fan palms along 1st Street the map's
//! own trees, and the monuments landmarks (`st_james_monuments.rs`).
//!
//! `park.py` writes `park/data.rs`; its header gives the sources and how to
//! run it.

#[rustfmt::skip]
mod data;

use super::plants::{Kind, Plant};
use super::{Lot, Precinct};
use pitstop_map::tile::TreeKind;

pub const PRECINCT: Precinct = Precinct {
    outline: data::OUTLINE,
    areas: &[],
    lines: &[],
    points: &[],
    trees: data::TREES,
    seen: &[],
    landings: &[],
    aprons: &[],
    walks: &[],
    base: None,
    layers: &[trees],
};

fn trees(lot: &mut Lot) {
    for &Plant(kind, at, height, crown) in data::TREES {
        let kind = match kind {
            Kind::Conifer => TreeKind::Conifer,
            _ => TreeKind::Broadleaf,
        };
        lot.tree(at, height, crown, kind);
    }
}

#[cfg(test)]
mod tests {
    use super::super::point;
    use super::*;
    use pitstop_map::tile::inside;

    /// Every tree stands in the park, of a tree's size, its trunk 3 m or
    /// more from the middle of every walk (a decimeter for rounding).
    #[test]
    fn the_trees_stand_clear_of_the_walks() {
        let ring: Vec<_> = data::OUTLINE.iter().map(|&p| point(p)).collect();
        for &Plant(kind, at, height, crown) in data::TREES {
            let p = point(at);
            assert!(inside(std::slice::from_ref(&ring), p), "{at:?}");
            assert!((6.0..40.0).contains(&height) && (5.0..30.0).contains(&crown));
            for w in data::WALKS.iter().flat_map(|l| l.path.windows(2)) {
                let (a, d) = (point(w[0]), point(w[1]) - point(w[0]));
                let t = ((p - a).dot(d) / d.length_squared().max(1e-9)).clamp(0.0, 1.0);
                assert!(p.distance(a + d * t) > 2.9, "{kind:?} at {at:?} on a walk");
            }
        }
        assert!((60..=90).contains(&data::TREES.len()));
    }
}
