//! The campus planting: trees, hedges and beds.
//!
//! shortcut: stand-in broadleaf trees where OpenStreetMap maps one, until
//! every tree is placed by kind.

use super::osm::POINTS;
use super::plan::Thing;
use super::Lot;
use pitstop_map::tile::TreeKind;

pub fn build(lot: &mut Lot) {
    for p in POINTS.iter().filter(|p| p.thing == Thing::Tree) {
        lot.tree(p.at, 9.0, 7.0, TreeKind::Broadleaf);
    }
}
