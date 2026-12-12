//! The campus planting: every tree on the grounds where it stands, as tall
//! and as wide as it is, and the shrubs, roses and hedges between them,
//! from the lidar survey and aerial imagery (`plants.py` writes
//! `plants/data.rs` for the main campus and `plants/south.rs` for the South
//! Campus; its header says how), and the hedges OpenStreetMap maps.
//!
//! All of it joins the map's trees, so it is drawn as the city's is (see
//! `world::trees`): trunks stop the car, while crowns and shrubs do not.

#[rustfmt::skip]
pub(super) mod data;
#[rustfmt::skip]
pub(super) mod south;

use super::plan::Stroke;
use super::planted::BARE_SHRUBS;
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

/// The main campus's planting, less the shrubs the lidar found on paving
/// where the imagery shows none (`planted.py`).
pub fn build(lot: &mut Lot) {
    plant(lot, data::TREES, [data::SHRUBS, data::ROSES], BARE_SHRUBS);
}

/// The South Campus's planting.
pub fn build_south(lot: &mut Lot) {
    plant(lot, south::TREES, [south::SHRUBS, south::ROSES], &[]);
}

/// Whether the shrub at `[x, z]` is one of `bare`, not planted.
fn bare_at(bare: &[[f32; 2]], x: f32, z: f32) -> bool {
    bare.iter()
        .any(|b| (b[0] - x).abs() < 0.05 && (b[1] - z).abs() < 0.05)
}

/// Plants `trees`, beds of shrubs and of roses as mounds, `[x, z]`, radius
/// and height, but for those at `bare`, and the precinct's hedges.
fn plant(lot: &mut Lot, trees: &[Plant], beds: [&[[f32; 4]]; 2], bare: &[[f32; 2]]) {
    for &Plant(kind, at, height, crown) in trees {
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
    for (bed, kind) in beds
        .into_iter()
        .zip([TreeKind::Shrub, TreeKind::FloweringShrub])
    {
        for &[x, z, radius, height] in bed {
            if !bare_at(bare, x, z) {
                lot.tree([x, z], height, 2.0 * radius, kind);
            }
        }
    }
    let [tall, wide, apart] = HEDGE;
    let lines = lot.precinct().lines;
    for line in lines.iter().filter(|l| l.stroke == Stroke::Hedge) {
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

    /// Each of `trees` and `shrubs` stands inside `outline` and is of a
    /// plausible size.
    fn plausible(outline: &[[f32; 2]], trees: &[Plant], shrubs: &[[f32; 4]]) {
        let ring: Vec<_> = outline.iter().map(|&p| point(p)).collect();
        let inside = |at| pitstop_map::tile::inside(std::slice::from_ref(&ring), point(at));
        for &Plant(kind, at, height, crown) in trees {
            assert!(inside(at), "{kind:?} at {at:?}");
            assert!((3.0..60.0).contains(&height), "{kind:?} at {at:?}");
            assert!((0.5..30.0).contains(&crown), "{kind:?} at {at:?}");
        }
        for &[x, z, radius, height] in shrubs {
            assert!(inside([x, z]) && radius < 2.0 && height <= 2.0);
        }
    }

    #[test]
    fn every_plant_stands_on_the_campus_and_is_plausible() {
        plausible(super::super::osm::PRECINCT, data::TREES, data::SHRUBS);
        let count = |k| data::TREES.iter().filter(|t| t.0 == k).count();
        // The campus's character: hundreds of trees, rows of palms, a few
        // cypresses, conifers and weeping peppers.
        assert!(data::TREES.len() > 800 && data::SHRUBS.len() > 500 && !data::ROSES.is_empty());
        assert!(count(Kind::FanPalm) + count(Kind::DatePalm) > 100);
        assert!(count(Kind::Cypress) > 0 && count(Kind::Conifer) > 20 && count(Kind::Pepper) > 3);
    }

    #[test]
    fn the_south_campus_has_its_tree_belt() {
        plausible(super::super::south::PRECINCT, south::TREES, south::SHRUBS);
        assert!(south::TREES.len() > 150 && !south::SHRUBS.is_empty());
    }

    /// Every tree and shrub the data lists is planted, but for the shrubs
    /// left bare: run over the real map, the street module's building
    /// check leaves none out, as the script leaves out those it would.
    /// `PITSTOP_PACK=<pack> cargo test
    /// -p pitstop-game every_listed_plant -- --ignored`.
    #[test]
    #[ignore = "needs the downtown pack"]
    fn every_listed_plant_is_planted() {
        use crate::world::WorldSource;
        use bevy::math::{DVec2, DVec3};
        use std::collections::BTreeSet;
        let pack = pitstop_map::pack::Pack::open(std::env::var("PITSTOP_PACK").unwrap()).unwrap();
        let grounds = super::super::Grounds::new(pack);
        let listed: Vec<[f32; 2]> = data::TREES
            .iter()
            .chain(south::TREES)
            .map(|t| t.1)
            .chain(
                [data::SHRUBS, data::ROSES, south::SHRUBS, south::ROSES]
                    .concat()
                    .iter()
                    .filter(|&&[x, z, ..]| !bare_at(BARE_SHRUBS, x, z))
                    .map(|&[x, z, ..]| [x, z]),
            )
            .collect();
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

    /// Writes, for `plants.py --walls`, the walls the street module tests
    /// each tile's trees against over both campuses: a JSON object from
    /// `"tx,tz"` to outlines of `[x, z]` in world meters. `PITSTOP_PACK=<pack>
    /// PITSTOP_WALLS=<file> cargo test -p pitstop-game write_the_walls --
    /// --ignored`.
    #[test]
    #[ignore = "needs the downtown pack, and writes a file"]
    fn write_the_walls() {
        use crate::world::WorldSource;
        use pitstop_map::tile::tile_of;
        let pack = pitstop_map::pack::Pack::open(std::env::var("PITSTOP_PACK").unwrap()).unwrap();
        let grounds = super::super::Grounds::new(pack);
        let mut walls = serde_json::Map::new();
        for outline in [super::super::osm::PRECINCT, super::super::south::PRECINCT] {
            let (lo, hi) = super::super::bounds(outline.iter().map(|&p| point(p)));
            let ((x0, z0), (x1, z1)) = (tile_of(lo.x, lo.y), tile_of(hi.x, hi.y));
            for (tx, tz) in (x0..=x1).flat_map(|x| (z0..=z1).map(move |z| (x, z))) {
                let Some(tile) = grounds.tile(tx, tz) else {
                    continue;
                };
                let (outlines, _) = crate::world::landmarks::solids(&tile);
                let outlines: Vec<Vec<[f64; 2]>> = outlines
                    .iter()
                    .map(|f| f.iter().map(|p| [p.x, p.y]).collect())
                    .collect();
                walls.insert(format!("{tx},{tz}"), serde_json::json!(outlines));
            }
        }
        let text = serde_json::to_string(&walls).unwrap();
        std::fs::write(std::env::var("PITSTOP_WALLS").unwrap(), text).unwrap();
    }
}
