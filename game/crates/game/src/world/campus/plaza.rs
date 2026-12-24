//! Plaza de San José, the long oval park between the two halves of South
//! Market Street, called Plaza de César Chávez until 2026: lawns under old
//! trees and a few tall date palms, concrete walks between them lined with
//! lanterns and benches, the fountain a walker crosses, a fan of dark paving
//! in light bands with stone bollards along its edge, and the Plumed
//! Serpent, Robert Graham's coiled Quetzalcoatl of 1994, on a round concrete
//! base at the south end.
//!
//! `osm.py` writes `plaza/data.rs` and `plants.py` `plaza/trees.rs`; their
//! headers give the sources and how to run them. The ground between the
//! lawns, which OpenStreetMap maps as narrow paths, is concrete throughout
//! on the USGS aerial imagery (NAIP). The lanterns and benches stand along
//! the walks, as photographs show them, at an even spacing, not surveyed.
//! The fountain's jets are left out: drawn solid they read as a field of
//! posts.
//!
//! Looks and sizes are by eye from photographs on Flickr, for shape and
//! color only: "Plaza de Cesar Chavez Fountain", "San Jose - Plaza de Cesar
//! Chavez" and "Plumed Serpent". The sculpture is drawn as a stand-in of its
//! size and outline, not a copy. It faces north-west: in "Plumed Serpent"
//! its head is in profile to the left, before the car park across Market
//! Street, San Carlos Street and the hotel at their corner, which puts the
//! camera south-west of it.

#[rustfmt::skip]
mod data;
// It lists no shrubs.
#[allow(dead_code)]
#[rustfmt::skip]
mod trees;

use super::plan::{self, Area, Cover};
use super::plants::{Kind, Plant};
use super::{cut, ground, lamps, park, point, Finish as Paved, Lot, Paving, Precinct};
use crate::world::landmarks::kit::{circle, dir, rect, Finish, Kit};
use bevy::math::DVec2;
use pitstop_map::tile::TreeKind;

pub const PRECINCT: Precinct = Precinct {
    outline: data::PRECINCT,
    areas: data::AREAS,
    lines: data::LINES,
    points: data::POINTS,
    trees: trees::TREES,
    seen: &[&[Area {
        cover: Cover::Grounds,
        name: "",
        outline: data::PRECINCT,
    }]],
    landings: &[],
    aprons: &[],
    walks: &[],
    base: None,
    layers: &[
        ground::build,
        bands,
        lamps::build,
        lanterns,
        benches,
        plant,
        bollards,
        serpent,
    ],
};

/// The lanterns the map lacks, beside the walks.
const LANTERNS: &[[f32; 2]] = &[
    [-12.7, 238.7],
    [12.0, 279.8],
    [28.7, 300.2],
    [36.8, 321.0],
    [44.2, 333.2],
    [58.1, 349.3],
    [67.1, 371.9],
    [82.6, 390.6],
    [56.9, 307.2],
    [66.2, 329.6],
    [71.0, 355.3],
    [82.3, 374.6],
    [48.0, 294.0],
    [0.3, 298.2],
    [-10.4, 224.2],
];

/// The benches, each with the bearing it faces: across its walk.
const BENCHES: &[([f32; 2], f64)] = &[
    ([-9.1, 244.7], 59.0),
    ([-5.9, 242.8], 239.0),
    ([1.2, 261.8], 59.0),
    ([4.4, 259.9], 239.0),
    ([13.1, 281.5], 59.0),
    ([14.7, 277.1], 239.0),
    ([21.9, 296.1], 59.0),
    ([25.0, 294.2], 239.0),
    ([32.2, 313.2], 59.0),
    ([46.2, 336.6], 59.0),
    ([49.4, 334.7], 239.0),
    ([56.4, 353.8], 59.0),
    ([59.6, 351.9], 239.0),
    ([66.1, 370.2], 59.0),
    ([69.8, 369.1], 239.0),
    ([76.8, 388.2], 59.0),
    ([80.0, 386.4], 239.0),
    ([87.0, 405.4], 59.0),
    ([58.6, 314.0], 77.0),
    ([62.0, 312.1], 257.0),
    ([63.2, 333.4], 77.0),
    ([66.8, 332.6], 257.0),
    ([70.0, 352.5], 69.0),
    ([73.5, 351.2], 249.0),
    ([77.0, 371.2], 69.0),
    ([80.5, 369.9], 249.0),
    ([84.4, 390.9], 69.0),
    ([87.5, 388.6], 249.0),
];

/// The bearing of the fountain's bands, the middle walk's; how far apart
/// they lie, their width, and their lift over the dark paving, m.
const ALONG: f64 = 149.0;
const APART: f64 = 3.5;
const BAND: f64 = 0.35;
const LIFT: f64 = 0.05;
/// How far apart the bollards stand round the fountain, m.
const BOLLARDS: f64 = 3.0;

/// The sculpture's middle, and the bearing it looks, up the park.
const SERPENT: [f32; 2] = [123.3, 428.1];
const LOOKS: f64 = 320.0;

const GRANITE: Finish = Finish::Paint(0x5B5D5E, 0.35, 0.0);
/// The sculpture's dark cast stone, and its pale base.
const CAST: Finish = Finish::Paint(0x595450, 0.95, 0.0);
const BASE: Finish = Finish::Paint(0xB9B2A2, 0.9, 0.0);

/// The outline of the fountain's paving, the plan's one dark area.
fn fan() -> Vec<DVec2> {
    let fan = data::AREAS.iter().find(|a| a.cover == Cover::Asphalt);
    fan.map_or(Vec::new(), |a| {
        a.outline.iter().map(|&p| point(p)).collect()
    })
}

/// Light bands both ways across the fountain's paving, cut to it, of slabs
/// a meter long and as wide as the band.
fn bands(lot: &mut Lot) {
    for (band, origin, bearing) in grid(&fan()) {
        let paved = Paved {
            paving: Paving::Concrete,
            bearing,
            origin,
            size: [1.0, BAND],
        };
        lot.lay(&band, LIFT, paved);
    }
}

/// Each band's outline, the corner its slabs are counted from, and its
/// bearing.
fn grid(fan: &[DVec2]) -> Vec<(Vec<DVec2>, DVec2, f64)> {
    let middle = fan.iter().sum::<DVec2>() / fan.len() as f64;
    let mut bands = Vec::new();
    for bearing in [ALONG, ALONG + 90.0] {
        for k in -3..=3 {
            let at = middle + dir(bearing + 90.0) * APART * f64::from(k);
            let whole = rect(at.to_array(), [40.0, BAND], bearing);
            let whole: Vec<DVec2> = whole.into_iter().map(DVec2::from).collect();
            let corner = whole[0];
            let band = (0..fan.len()).fold(whole, |band, j| {
                let (a, b) = (fan[j], fan[(j + 1) % fan.len()]);
                cut(band, |p| (b - a).perp_dot(p - a))
            });
            bands.push((band, corner, bearing));
        }
    }
    bands
}

fn lanterns(lot: &mut Lot) {
    for &at in LANTERNS {
        lot.lamp(at, 4.2);
    }
}

fn benches(lot: &mut Lot) {
    for &(at, facing) in BENCHES {
        if lot.owns(at) {
            let mut kit = lot.kit(at);
            park::bench(&mut kit, facing);
            lot.keep(kit);
        }
    }
}

fn plant(lot: &mut Lot) {
    for &Plant(kind, at, height, crown) in trees::TREES {
        let kind = match kind {
            Kind::FanPalm | Kind::DatePalm => TreeKind::Palm,
            Kind::Clump => TreeKind::ClumpPalm,
            Kind::Conifer => TreeKind::Conifer,
            _ => TreeKind::Broadleaf,
        };
        lot.tree(at, height, crown, kind);
    }
}

/// The places of the stone bollards round the fountain, just inside the
/// edge of its paving.
fn posts() -> Vec<[f32; 2]> {
    let fan = fan();
    let middle = fan.iter().sum::<DVec2>() / fan.len() as f64;
    let mut posts = Vec::new();
    for (k, &a) in fan.iter().enumerate() {
        let b = fan[(k + 1) % fan.len()];
        let count = (a.distance(b) / BOLLARDS).round().max(1.0) as usize;
        posts.extend((0..count).map(|j| {
            let edge = a.lerp(b, j as f64 / count as f64);
            edge.lerp(middle, 0.03).as_vec2().to_array()
        }));
    }
    posts
}

fn bollards(lot: &mut Lot) {
    for at in posts() {
        if lot.owns(at) {
            let mut kit = lot.kit(at);
            let middle = [0.0, 0.0];
            (kit.fine).cylinder(middle, 0.2, 0.0, 0.65, GRANITE, GRANITE);
            kit.posts(&[middle], 0.2);
            lot.keep(kit);
        }
    }
}

fn serpent(lot: &mut Lot) {
    if lot.owns(SERPENT) {
        let mut kit = lot.kit(SERPENT);
        sculpture(&mut kit);
        lot.keep(kit);
    }
}

/// The serpent: two fat coils, the upper a little narrower, and a blunt
/// head with its jaws apart lying across them.
fn sculpture(kit: &mut Kit) {
    let b = &mut kit.body;
    b.frustum([0.0, 0.0], [2.1, 2.0], [0.0, 0.75], 24, [BASE, BASE]);
    let ahead = dir(LOOKS);
    // Each coil is round from the side: how far in it is at each height.
    const ROUND: [[f64; 2]; 5] = [
        [0.0, 0.22],
        [0.22, 0.04],
        [0.5, 0.0],
        [0.78, 0.04],
        [1.0, 0.22],
    ];
    for (foot, tall, radius, lean) in [(0.75, 0.88, 1.43, 0.0), (1.55, 0.74, 1.17, 0.08)] {
        let center = (ahead * lean).to_array();
        for w in ROUND.windows(2) {
            let radii = [radius - w[0][1], radius - w[1][1]];
            let span = [foot + tall * w[0][0], foot + tall * w[1][0]];
            b.frustum(center, radii, span, 18, [CAST, CAST]);
        }
    }
    // The head from the side: the lower jaw, the open mouth, the snout and
    // brow, and the plumes falling behind; the skull is narrower above.
    let jaw = [
        [-0.9, 0.0],
        [0.85, 0.0],
        [1.0, 0.2],
        [0.1, 0.32],
        [-0.9, 0.3],
    ];
    let skull = [
        [-1.15, 0.0],
        [0.1, 0.3],
        [0.95, 0.38],
        [1.12, 0.62],
        [0.95, 0.95],
        [0.45, 1.0],
        [-0.2, 0.82],
        [-1.2, 0.35],
    ];
    let foot = [0.0, 2.2, 0.0];
    b.upright(&jaw, foot, LOOKS + 90.0, 1.25, CAST);
    b.upright(&skull, foot, LOOKS + 90.0, 1.1, CAST);
    // The brows over the eyes, and the dark of the mouth.
    for side in [-0.5, 0.5] {
        let across = dir(LOOKS + 90.0) * side;
        let from = ahead * 0.75 + across;
        let to = ahead * -0.5 + across * 1.15;
        b.bar([from.x, 3.08, from.y], [to.x, 2.88, to.y], 0.24, CAST);
    }
    kit.solid(&circle([0.0, 0.0], 2.1, 12));
}

#[cfg(test)]
mod tests {
    use super::super::plan::Stroke;
    use super::*;
    use pitstop_map::tile::inside;

    /// Every tree, lantern, bench and bollard stands in the plaza and off its
    /// walks.
    #[test]
    fn what_stands_in_the_plaza_keeps_off_its_walks() {
        let ring: Vec<_> = data::PRECINCT.iter().map(|&p| point(p)).collect();
        let trees = trees::TREES.iter().map(|t| t.1);
        let benches = BENCHES.iter().map(|b| b.0);
        let lanterns = LANTERNS.iter().copied();
        for at in trees.chain(benches).chain(lanterns).chain(posts()) {
            let p = point(at);
            assert!(inside(std::slice::from_ref(&ring), p), "{at:?}");
            for walk in data::LINES.iter().filter(|l| l.stroke == Stroke::Path) {
                for w in walk.path.windows(2) {
                    let (a, d) = (point(w[0]), point(w[1]) - point(w[0]));
                    let t = ((p - a).dot(d) / d.length_squared().max(1e-9)).clamp(0.0, 1.0);
                    let off = p.distance(a + d * t) - f64::from(walk.width) / 2.0;
                    assert!(off > 0.3, "{at:?} is {off:.1} m off a walk");
                }
            }
        }
        assert!((60..100).contains(&trees::TREES.len()));
    }

    /// The bands lie on the fountain's paving, most of them right across it.
    #[test]
    fn the_bands_keep_to_the_fountain() {
        let fan = fan();
        let middle = fan.iter().sum::<DVec2>() / fan.len() as f64;
        let bands = grid(&fan);
        for p in bands.iter().flat_map(|b| &b.0) {
            let inward = *p + (middle - *p) * 1e-6;
            assert!(inside(std::slice::from_ref(&fan), inward), "{p}");
        }
        assert!(bands.iter().filter(|b| b.0.len() >= 4).count() >= 8);
    }
}
