//! St. James Park, two blocks of lawn under old trees either side of North
//! 2nd Street: red brick walks curving to the middle, where the fountain
//! was, plain paths round the lawns, lamps and benches beside them, and the
//! trees themselves, dark oaks, tall sycamores and a few conifers. The
//! lawns are the map's own ground, the fan palms along 1st Street the map's
//! own trees, and the monuments landmarks (`st_james_monuments.rs`).
//!
//! `park.py` writes `park/data.rs`; its header gives the sources and how to
//! run it. Lamps stand along the walks at an even spacing, not surveyed.

#[rustfmt::skip]
mod data;

use super::plants::{Kind, Plant};
use super::{ground, lamps, Lot, Precinct};
use crate::world::landmarks::kit::{dir, rect, Finish, Kit};
use pitstop_map::tile::TreeKind;

pub const PRECINCT: Precinct = Precinct {
    outline: data::OUTLINE,
    areas: &[],
    lines: data::WALKS,
    points: data::LAMPS,
    trees: data::TREES,
    seen: &[],
    landings: &[],
    aprons: &[],
    walks: &[],
    base: None,
    layers: &[ground::build, lamps::build, trees, benches],
};

const IRON: Finish = Finish::Paint(0x1F2A25, 0.5, 0.4);
const WOOD: Finish = Finish::Paint(0x6E523A, 0.8, 0.0);

fn trees(lot: &mut Lot) {
    for &Plant(kind, at, height, crown) in data::TREES {
        let kind = match kind {
            Kind::Conifer => TreeKind::Conifer,
            _ => TreeKind::Broadleaf,
        };
        lot.tree(at, height, crown, kind);
    }
}

fn benches(lot: &mut Lot) {
    for &(at, facing) in data::BENCHES {
        if lot.owns(at) {
            let mut kit = lot.kit(at);
            bench(&mut kit, f64::from(facing));
            lot.keep(kit);
        }
    }
}

/// A bench with a back, its iron ends to the ground, facing `facing`.
pub(super) fn bench(kit: &mut Kit, facing: f64) {
    let along = facing + 90.0;
    let seat = rect([0.0, 0.0], [1.8, 0.44], along);
    let b = &mut kit.body;
    b.extrude(&seat, 0.42, 0.48, WOOD, WOOD);
    let behind = dir(facing) * -0.24;
    let back = [[-0.9, 0.56], [0.9, 0.56], [0.9, 0.88], [-0.9, 0.88]];
    b.upright(&back, [behind.x, 0.0, behind.y], facing, 0.05, WOOD);
    for side in [-0.84, 0.84] {
        let end = dir(along) * side + behind * 0.1;
        b.extrude(
            &rect([end.x, end.y], [0.06, 0.52], along),
            0.0,
            0.64,
            IRON,
            IRON,
        );
    }
    kit.solid(&seat);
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
