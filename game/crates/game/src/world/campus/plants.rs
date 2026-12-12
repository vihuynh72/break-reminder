//! The campus planting: every tree on the grounds where it stands, as tall
//! and as wide as it is, and the shrubs and hedges between them, from the
//! lidar survey and aerial imagery (`plants.py` writes `plants/data.rs`;
//! its header says how), and the hedges OpenStreetMap maps.
//!
//! The trees join the map's, so they are drawn as the city's are (see
//! `world::trees`) and their trunks stop the car while their crowns do not.
//! The shrubs, roses and hedges are built into the tile's detail mesh
//! (`forms`), and stop nothing.

#[rustfmt::skip]
mod data;
mod forms;

use super::osm::LINES;
use super::plan::Stroke;
use super::{point, Lot, Want};
use crate::world::Geometry;
use bevy::math::DVec3;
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
    if !matches!(lot.want, Want::Meshes(_)) {
        return;
    }
    let mut kit = lot.kit([lot.corner.x as f32, lot.corner.z as f32]);
    let ground = |lot: &Lot, at: [f32; 2]| {
        let p = point(at);
        DVec3::new(p.x, lot.ground_at(p), p.y)
    };
    type Draw = fn(&mut Geometry, DVec3, f64, f64);
    let beds = [
        (data::SHRUBS, forms::mound as Draw),
        (data::ROSES, forms::roses),
    ];
    for (bed, draw) in beds {
        for &[x, z, radius, height] in bed {
            if lot.owns([x, z]) {
                let base = ground(lot, [x, z]);
                draw(&mut kit.fine.geometry, base, radius.into(), height.into());
            }
        }
    }
    for line in LINES.iter().filter(|l| l.stroke == Stroke::Hedge) {
        if lot.owns(line.path[0]) {
            for w in line.path.windows(2) {
                let (a, b) = (ground(lot, w[0]), ground(lot, w[1]));
                forms::hedge(&mut kit.fine.geometry, a, b, 0.9, 1.2);
            }
        }
    }
    lot.keep(kit);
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
            assert!(on_campus([x, z]) && radius < 2.0 && height <= 2.5);
        }
        let count = |k| data::TREES.iter().filter(|t| t.0 == k).count();
        // The campus's character: hundreds of trees, rows of palms, a few
        // cypresses, conifers and weeping peppers.
        assert!(data::TREES.len() > 800 && data::SHRUBS.len() > 500 && !data::ROSES.is_empty());
        assert!(count(Kind::FanPalm) + count(Kind::DatePalm) > 100);
        assert!(count(Kind::Cypress) > 0 && count(Kind::Conifer) > 20 && count(Kind::Pepper) > 3);
    }
}
