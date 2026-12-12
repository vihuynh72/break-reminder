//! The campus ground: paving over the whole of the grounds, and on it the
//! lawns, beds, paved courts, water and paths of the ground plan.
//!
//! shortcut: plain colors on the vertices; switch to the ground textures
//! once the world has a texture loader.

use super::osm::{AREAS, LINES, PRECINCT};
use super::plan::{Cover, Stroke};
use super::{point, Lot};
use bevy::{math::DVec2, prelude::*};

/// Heights over the ground, so each surface covers those laid before it.
const BASE: f64 = 0.02;
const PLANTED: f64 = 0.03;
const PAVED: f64 = 0.04;
const PATH: f64 = 0.05;

fn color(cover: Cover) -> Color {
    match cover {
        Cover::Concrete => Color::srgb(0.56, 0.56, 0.54),
        Cover::Pavers => Color::srgb(0.53, 0.5, 0.46),
        Cover::Brick => Color::srgb(0.52, 0.29, 0.22),
        Cover::Asphalt => super::super::landcover::ASPHALT,
        Cover::Lawn => Color::srgb(0.25, 0.35, 0.15),
        Cover::Bed => Color::srgb(0.27, 0.24, 0.17),
        Cover::Court => Color::srgb(0.32, 0.42, 0.5),
        Cover::Pool => Color::srgb(0.14, 0.42, 0.52),
        Cover::Fountain => Color::srgb(0.2, 0.33, 0.36),
        Cover::Gatepost => Color::srgb(0.55, 0.3, 0.23),
    }
}

fn lift(cover: Cover) -> f64 {
    match cover {
        Cover::Lawn | Cover::Bed => PLANTED,
        _ => PAVED,
    }
}

pub fn build(lot: &mut Lot) {
    let precinct: Vec<DVec2> = PRECINCT.iter().map(|&p| point(p)).collect();
    lot.lay(&precinct, BASE, color(Cover::Concrete));
    // Planted areas first, so paved ones over them show.
    let mut areas: Vec<_> = AREAS.iter().collect();
    areas.sort_by(|a, b| lift(a.cover).total_cmp(&lift(b.cover)));
    for area in areas {
        let outline: Vec<DVec2> = area.outline.iter().map(|&p| point(p)).collect();
        lot.lay(&outline, lift(area.cover), color(area.cover));
    }
    for line in LINES.iter().filter(|l| l.stroke == Stroke::Path) {
        let path: Vec<DVec2> = line.path.iter().map(|&p| point(p)).collect();
        for piece in band(&path, f64::from(line.width)) {
            lot.lay(&piece, PATH, color(line.cover));
        }
    }
}

/// A path `width` wide along `path`: a rectangle along each piece, and a
/// polygon round each bend to fill the gap between them.
fn band(path: &[DVec2], width: f64) -> Vec<Vec<DVec2>> {
    let half = width / 2.0;
    let mut pieces = Vec::new();
    for w in path.windows(2) {
        let along = (w[1] - w[0]).normalize_or_zero();
        let side = along.perp() * half;
        if along != DVec2::ZERO {
            pieces.push(vec![w[0] - side, w[1] - side, w[1] + side, w[0] + side]);
        }
    }
    for &p in &path[1..path.len().saturating_sub(1)] {
        pieces.push(
            (0..8)
                .map(|k| p + DVec2::from_angle(f64::from(k) * std::f64::consts::TAU / 8.0) * half)
                .collect(),
        );
    }
    pieces
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::shape::triangulate;

    #[test]
    fn every_area_of_the_plan_is_covered_whole() {
        let area = |p: &[DVec2]| {
            (0..p.len())
                .map(|k| p[k].perp_dot(p[(k + 1) % p.len()]))
                .sum::<f64>()
                .abs()
                / 2.0
        };
        let mut bad = Vec::new();
        for (k, a) in AREAS.iter().enumerate() {
            let outline: Vec<DVec2> = a.outline.iter().map(|&p| point(p)).collect();
            let laid: f64 = triangulate(&outline)
                .iter()
                .map(|t| area(&t.map(|i| outline[i])))
                .sum();
            if (laid - area(&outline)).abs() > 0.01 * area(&outline) + 0.1 {
                bad.push((k, a.cover, laid, area(&outline)));
            }
        }
        assert!(bad.is_empty(), "{bad:?}");
    }

    #[test]
    fn a_band_covers_its_path_and_bends() {
        let path = [DVec2::ZERO, DVec2::new(10.0, 0.0), DVec2::new(10.0, 10.0)];
        let pieces = band(&path, 3.0);
        assert_eq!(pieces.len(), 3);
        let covered = |p: DVec2| {
            pieces
                .iter()
                .any(|piece| pitstop_map::tile::inside(std::slice::from_ref(piece), p))
        };
        for p in [
            (5.0, 1.4),
            (5.0, -1.4),
            (11.4, 5.0),
            (10.9, -0.9),
            (0.1, 0.0),
        ] {
            assert!(covered(DVec2::new(p.0, p.1)), "{p:?}");
        }
        assert!(!covered(DVec2::new(5.0, 1.6)));
    }
}
