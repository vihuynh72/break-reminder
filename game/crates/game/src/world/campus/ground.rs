//! The campus ground: paving over the whole of the grounds, and on it the
//! lawns, beds, paved courts, water and paths of the ground plan.
//!
//! shortcut: plain colors on the vertices; switch to the ground textures
//! once the world has a texture loader.

use super::osm::{AREAS, LINES, PRECINCT};
use super::plan::{Cover, Stroke};
use super::{point, Lot, Slabs};
use crate::world::landmarks::kit::inset;
use bevy::{math::DVec2, prelude::*};
use std::f64::consts::TAU;

/// Heights over the ground, so each surface covers those laid before it.
const BASE: f64 = 0.02;
const PLANTED: f64 = 0.03;
const PAVED: f64 = 0.04;
const PATH: f64 = 0.05;

fn color(cover: Cover) -> Color {
    match cover {
        Cover::Concrete => Color::srgb(0.51, 0.51, 0.5),
        Cover::Pavers => Color::srgb(0.53, 0.5, 0.46),
        Cover::Brick => Color::srgb(0.43, 0.28, 0.23),
        Cover::Asphalt => super::super::landcover::ASPHALT,
        Cover::Lawn => Color::srgb(0.25, 0.35, 0.15),
        Cover::Bed => Color::srgb(0.27, 0.24, 0.17),
        Cover::Court => Color::srgb(0.32, 0.42, 0.5),
        Cover::Pool => Color::srgb(0.14, 0.42, 0.52),
        Cover::Fountain => Color::srgb(0.53, 0.5, 0.46),
        Cover::Gatepost => Color::srgb(0.55, 0.3, 0.23),
    }
}

fn lift(cover: Cover) -> f64 {
    match cover {
        Cover::Lawn | Cover::Bed => PLANTED,
        _ => PAVED,
    }
}

/// Paved areas placed by hand, measured on the aerial imagery: what
/// OpenStreetMap does not map.
const PAVED_BY_HAND: &[(Cover, [f32; 2], [f32; 2], f32)] = &[
    // The brick forecourt of Boccardo Gate, at the west end of Paseo de
    // San Carlos: middle, [length along, width across], bearing.
    (Cover::Brick, [551.0, 213.0], [12.0, 16.0], 58.6),
];

pub fn build(lot: &mut Lot) {
    let precinct: Vec<DVec2> = PRECINCT.iter().map(|&p| point(p)).collect();
    lot.lay(&precinct, BASE, color(Cover::Concrete));
    // Planted areas first, so paved ones over them show.
    let mut areas: Vec<_> = AREAS.iter().collect();
    areas.sort_by(|a, b| lift(a.cover).total_cmp(&lift(b.cover)));
    for area in areas {
        let outline: Vec<DVec2> = area.outline.iter().map(|&p| point(p)).collect();
        match area.cover {
            Cover::Fountain => fountain(lot, &outline),
            Cover::Pool => pool(lot, &outline),
            cover => {
                let slabs = slabs(cover, bearing(&outline), outline[0], None);
                surface(lot, &outline, lift(cover), cover, slabs);
            }
        }
    }
    for line in LINES.iter().filter(|l| l.stroke == Stroke::Path) {
        let path: Vec<DVec2> = line.path.iter().map(|&p| point(p)).collect();
        let width = f64::from(line.width);
        // Walks are scored across their width; malls into squares.
        let across = (width < 3.0).then_some(width);
        for (piece, along) in band(&path, width) {
            match along {
                Some(along) => {
                    let slabs = slabs(line.cover, along, piece[0], across);
                    surface(lot, &piece, PATH, line.cover, slabs);
                }
                None => lot.lay(&piece, PATH, color(line.cover)),
            }
        }
    }
    for &(cover, middle, [length, width], along) in PAVED_BY_HAND {
        let b = f64::from(along).to_radians();
        let (l, w) = (
            DVec2::new(b.sin(), -b.cos()) * f64::from(length) / 2.0,
            DVec2::new(b.cos(), b.sin()) * f64::from(width) / 2.0,
        );
        let m = point(middle);
        let outline = [m - l - w, m + l - w, m + l + w, m - l + w];
        let slabs = slabs(cover, f64::from(along), outline[0], None);
        surface(lot, &outline, PATH + 0.01, cover, slabs);
    }
}

/// How each paved cover is jointed: laid along `bearing` from `origin`,
/// `across` m wide if given.
fn slabs(cover: Cover, bearing: f64, origin: DVec2, across: Option<f64>) -> Slabs {
    let (size, vary, bond) = match cover {
        Cover::Pavers => ([0.6, 0.3], 0.06, true),
        Cover::Brick => ([0.4, 0.2], 0.08, true),
        // Concrete scored into squares, as the malls are.
        _ => ([1.5, across.unwrap_or(1.5)], 0.035, false),
    };
    Slabs {
        bearing,
        origin,
        size,
        vary,
        bond,
    }
}

/// Lays an area of `cover`: paved ones in `slabs`.
fn surface(lot: &mut Lot, outline: &[DVec2], lift: f64, cover: Cover, slabs: Slabs) {
    match cover {
        Cover::Concrete | Cover::Pavers | Cover::Brick => {
            lot.pave(outline, lift, color(cover), slabs)
        }
        _ => lot.lay(outline, lift, color(cover)),
    }
}

/// The bearing of an outline's longest side, in degrees clockwise from north.
fn bearing(outline: &[DVec2]) -> f64 {
    let n = outline.len();
    let (a, b) = (0..n)
        .map(|k| (outline[k], outline[(k + 1) % n]))
        .max_by(|(a, b), (c, d)| a.distance(*b).total_cmp(&c.distance(*d)))
        .unwrap_or((DVec2::ZERO, DVec2::Y));
    let d = b - a;
    d.x.atan2(-d.y).to_degrees()
}

/// The middle and mean radius of a roughly round outline.
fn round(outline: &[DVec2]) -> (DVec2, f64) {
    let middle = outline.iter().sum::<DVec2>() / outline.len() as f64;
    let radius = outline.iter().map(|p| p.distance(middle)).sum::<f64>() / outline.len() as f64;
    (middle, radius)
}

/// Whether `p` lies in one of the campus's fountain plazas, which are dry
/// paving: the water is in the bowls and jets that stand on them.
pub fn in_fountain(p: DVec2) -> bool {
    AREAS
        .iter()
        .filter(|a| a.cover == Cover::Fountain)
        .any(|a| {
            let outline: Vec<DVec2> = a.outline.iter().map(|&q| point(q)).collect();
            let (middle, radius) = round(&outline);
            p.distance(middle) < radius
        })
}

/// A round fountain plaza flush with the ground: rings of pavers out to
/// the path that rings it.
fn fountain(lot: &mut Lot, outline: &[DVec2]) {
    const TO_PATH: f64 = 1.2;
    const RING: f64 = 0.6;
    let (middle, radius) = round(outline);
    let radius = radius + TO_PATH;
    let sides = 32;
    let at = |r: f64, k: usize| middle + DVec2::from_angle(k as f64 * TAU / sides as f64) * r;
    let rings = (radius / RING).ceil() as usize;
    for ring in 0..rings {
        let (inner, outer) = (ring as f64 * RING, ((ring + 1) as f64 * RING).min(radius));
        let tone = if ring % 2 == 0 { 1.04 } else { 0.95 };
        let paver = super::super::landcover::shade(color(Cover::Pavers), tone);
        for k in 0..sides {
            let quad = [
                at(inner, k),
                at(outer, k),
                at(outer, k + 1),
                at(inner, k + 1),
            ];
            // The middle ring meets at a point.
            let piece: Vec<DVec2> = if ring == 0 {
                quad[1..].to_vec()
            } else {
                quad.to_vec()
            };
            lot.lay(&piece, PAVED, paver);
        }
    }
}

/// A pool: water inside a light coping half a meter wide.
fn pool(lot: &mut Lot, outline: &[DVec2]) {
    lot.lay(outline, PAVED, Color::srgb(0.72, 0.71, 0.68));
    let plan: Vec<[f64; 2]> = outline.iter().map(|p| [p.x, p.y]).collect();
    let water: Vec<DVec2> = inset(&plan, 0.5)
        .iter()
        .map(|&[x, z]| DVec2::new(x, z))
        .collect();
    lot.lay(&water, PAVED + 0.005, color(Cover::Pool));
}

/// A path `width` wide along `path`: a rectangle along each piece, with its
/// bearing, and at each bend a wedge rounding the gap the rectangles leave
/// on its outside.
fn band(path: &[DVec2], width: f64) -> Vec<(Vec<DVec2>, Option<f64>)> {
    let half = width / 2.0;
    let mut pieces = Vec::new();
    let mut sides = Vec::new();
    for w in path.windows(2) {
        let along = (w[1] - w[0]).normalize_or_zero();
        if along != DVec2::ZERO {
            let side = along.perp() * half;
            let rectangle = vec![w[0] - side, w[1] - side, w[1] + side, w[0] + side];
            pieces.push((rectangle, Some(along.x.atan2(-along.y).to_degrees())));
            sides.push((w[1], side));
        }
    }
    for pair in sides.windows(2) {
        let ((p, a), (_, b)) = (pair[0], pair[1]);
        let turn = a.perp_dot(b);
        if turn.abs() < 1e-9 {
            continue;
        }
        // The outside of the bend is where the two sides part.
        let (a, b) = if turn > 0.0 { (-a, -b) } else { (a, b) };
        let middle = (a + b).normalize_or_zero() * half;
        pieces.push((vec![p, p + a, p + middle, p + b], None));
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
        // Along east, then south.
        assert_eq!(pieces[0].1, Some(90.0));
        assert_eq!(pieces[1].1, Some(180.0));
        let covered = |p: DVec2| {
            pieces
                .iter()
                .any(|(piece, _)| pitstop_map::tile::inside(std::slice::from_ref(piece), p))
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
