//! What stands on the campus ground: gates, lamps, bollards, benches, signs.
//!
//! shortcut: stand-ins where OpenStreetMap maps them (globe lamps, plain
//! bollards), until each is built as it looks.

use super::osm::POINTS;
use super::plan::Thing;
use super::Lot;
use crate::world::landmarks::kit::Finish;

/// Dark bronze, as the campus's bollards and lamp posts are.
const BRONZE: Finish = Finish::Paint(0x2b2824, 0.5, 0.6);

pub fn build(lot: &mut Lot) {
    for p in POINTS {
        match p.thing {
            Thing::Lamp => lot.lamp(p.at, 4.2),
            Thing::Bollard if lot.owns(p.at) => {
                let mut kit = lot.kit(p.at);
                kit.fine
                    .cylinder([0.0, 0.0], 0.11, 0.0, 0.9, BRONZE, BRONZE);
                kit.posts(&[[0.0, 0.0]], 0.11);
                lot.keep(kit);
            }
            _ => {}
        }
    }
}
