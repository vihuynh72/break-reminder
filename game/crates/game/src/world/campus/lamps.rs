//! The grounds' lamps where the plan maps them: globes 4.2 m up along the
//! walks, and in a car park 9 m poles with an arm over the lane, joined to
//! the map's own light poles.

use super::plan::{Cover, Thing};
use super::{point, Lot};
use bevy::math::DVec2;
use pitstop_map::tile::inside;

pub fn build(lot: &mut Lot) {
    let plan = lot.precinct();
    for p in plan.points.iter().filter(|p| p.thing == Thing::Lamp) {
        let at = point(p.at);
        if lot.at_building(at, 0.0) {
            continue;
        }
        let in_lot = plan.areas.iter().any(|a| {
            let ring: Vec<DVec2> = a.outline.iter().map(|&q| point(q)).collect();
            a.cover == Cover::Lot && inside(&[ring], at)
        });
        lot.lamp(p.at, if in_lot { 9.0 } else { 4.2 });
    }
}
