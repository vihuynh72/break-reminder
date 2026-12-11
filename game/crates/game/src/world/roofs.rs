//! Roof shapes for buildings: flat roofs with a parapet and rooftop units.
//! Outlines run counter-clockwise seen from above, as the walls draw them.

use super::facade::{tag, Surface};
use super::shape::{hull, triangulate};
use super::Geometry;
use bevy::{
    math::{DVec2, DVec3},
    prelude::*,
};

/// A footprint's smallest rotated bounding box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub center: DVec2,
    /// Unit direction of the long side.
    pub along: DVec2,
    pub half_length: f64,
    pub half_width: f64,
}

impl Frame {
    /// The box with the least area among those lined up with a side of the
    /// footprint's hull, which is the smallest one.
    pub fn of(outline: &[DVec2]) -> Frame {
        let points = hull(outline.to_vec());
        let mut best: Option<(f64, Frame)> = None;
        for k in 0..points.len() {
            let d = (points[(k + 1) % points.len()] - points[k]).normalize_or_zero();
            if d == DVec2::ZERO {
                continue;
            }
            let (mut lo, mut hi) = (DVec2::MAX, DVec2::MIN);
            for &p in &points {
                let l = DVec2::new(p.dot(d), p.dot(d.perp()));
                (lo, hi) = (lo.min(l), hi.max(l));
            }
            let (size, mid) = (hi - lo, (lo + hi) / 2.0);
            if best.is_some_and(|(area, _)| area <= size.x * size.y) {
                continue;
            }
            let center = d * mid.x + d.perp() * mid.y;
            let (along, size) = if size.x >= size.y {
                (d, size)
            } else {
                (d.perp(), size.yx())
            };
            let frame = Frame {
                center,
                along,
                half_length: size.x / 2.0,
                half_width: size.y / 2.0,
            };
            best = Some((size.x * size.y, frame));
        }
        best.map_or(
            Frame {
                center: outline.first().copied().unwrap_or_default(),
                along: DVec2::X,
                half_length: 0.0,
                half_width: 0.0,
            },
            |(_, frame)| frame,
        )
    }

    /// How far a point lies along and across the box, from its middle.
    pub fn local(&self, p: DVec2) -> DVec2 {
        let d = p - self.center;
        DVec2::new(d.dot(self.along), d.dot(self.along.perp()))
    }

    pub fn area(&self) -> f64 {
        4.0 * self.half_length * self.half_width
    }
}

/// A flat roof: the deck at `deck`, inside a parapet whose top is at `top`.
pub struct Flat {
    pub deck: f64,
    pub top: f64,
}

/// How far the parapet's inner face stands in from the outer wall.
const PARAPET: f64 = 0.3;

/// Adds a flat roof: its deck, the inside and top of its parapet, and up to
/// three rooftop units placed by `hash`. A `penthouse` is a large box for
/// lifts and stairs, drawn in the wall's material.
#[allow(clippy::too_many_arguments)]
pub fn flat(
    geometry: &mut Geometry,
    roof: &Flat,
    outline: &[DVec2],
    frame: &Frame,
    style: (u32, u32),
    units: usize,
    penthouse: bool,
) {
    let (kind, hash) = style;
    let deck = tag(kind, hash, Surface::Deck);
    let first = geometry.vertex_count();
    for &p in outline {
        let uv = frame.local(p).as_vec2();
        geometry.vertex(DVec3::new(p.x, roof.deck, p.y), Vec3::Y, uv, deck);
    }
    for [a, b, c] in triangulate(outline) {
        geometry.triangle(first + a as u32, first + b as u32, first + c as u32);
    }

    let plain = tag(kind, hash, Surface::Plain);
    if roof.top - roof.deck > 0.05 && frame.half_width > 2.0 * PARAPET {
        let inner = inset(outline, PARAPET);
        for k in 0..outline.len() {
            let j = (k + 1) % outline.len();
            let (p0, p1, q0, q1) = (outline[k], outline[j], inner[k], inner[j]);
            let d = (q1 - q0).normalize_or_zero();
            // Facing into the roof.
            let normal = Vec3::new(d.y as f32, 0.0, -d.x as f32);
            let along = q0.distance(q1) as f32;
            let at = |p: DVec2, y: f64| DVec3::new(p.x, y, p.y);
            let rise = (roof.top - roof.deck) as f32;
            let inner_face = [
                geometry.vertex(at(q1, roof.deck), normal, Vec2::new(along, 0.0), plain),
                geometry.vertex(at(q0, roof.deck), normal, Vec2::ZERO, plain),
                geometry.vertex(at(q0, roof.top), normal, Vec2::new(0.0, rise), plain),
                geometry.vertex(at(q1, roof.top), normal, Vec2::new(along, rise), plain),
            ];
            geometry.quad(inner_face);
            let cap = [p0, p1, q1, q0].map(|p| {
                geometry.vertex(at(p, roof.top), Vec3::Y, frame.local(p).as_vec2(), plain)
            });
            geometry.quad(cap);
        }
    }

    // Boxes on the deck, clear of the parapet.
    let mut boxes = Vec::new();
    if penthouse {
        let size = DVec2::new(frame.half_length, frame.half_width) * 0.45;
        boxes.push((DVec2::ZERO, size.min(DVec2::splat(9.0)), 4.5, plain));
    }
    let unit = tag(kind, hash, Surface::Unit);
    for k in 0..units as u32 {
        let r = |bits: u32| f64::from((hash.rotate_left(k * 11 + bits) >> 24) & 255) / 255.0;
        let size = DVec2::new(1.0 + 2.5 * r(3), 1.0 + 1.5 * r(7));
        let spot = DVec2::new(
            (r(13) - 0.5) * 1.4 * frame.half_length,
            (r(17) - 0.5) * 1.4 * frame.half_width,
        );
        boxes.push((spot, size / 2.0, 1.0 + 1.2 * r(19), unit));
    }
    for (spot, half, height, color) in boxes {
        let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(a, b)| {
            frame.center
                + frame.along * (spot.x + a * half.x)
                + frame.along.perp() * (spot.y + b * half.y)
        });
        // Every point of a 5 by 5 grid over the box, so it cannot bridge a
        // notch in the outline.
        let clear = (0..25).all(|k| {
            let (a, b) = (f64::from(k % 5) / 2.0 - 1.0, f64::from(k / 5) / 2.0 - 1.0);
            let c = frame.center
                + frame.along * (spot.x + a * half.x)
                + frame.along.perp() * (spot.y + b * half.y);
            inside(outline, c) && clearance(outline, c) > PARAPET * 2.0
        });
        if clear {
            block(geometry, &corners, roof.deck, roof.deck + height, color);
        }
    }
}

/// Moves each corner of an outline `by` meters inwards along both walls.
fn inset(outline: &[DVec2], by: f64) -> Vec<DVec2> {
    let n = outline.len();
    let inward = |k: usize| {
        let d = (outline[(k + 1) % n] - outline[k]).normalize_or_zero();
        DVec2::new(d.y, -d.x)
    };
    (0..n)
        .map(|k| {
            let (a, b) = (inward((k + n - 1) % n), inward(k));
            // Mitred, but no further than twice the depth at sharp corners.
            outline[k] + (a + b) / (1.0 + a.dot(b)).max(0.5) * by
        })
        .collect()
}

/// Whether `p` lies inside the outline.
pub fn inside(outline: &[DVec2], p: DVec2) -> bool {
    let mut inside = false;
    for (k, &a) in outline.iter().enumerate() {
        let b = outline[(k + 1) % outline.len()];
        if (a.y > p.y) != (b.y > p.y) && p.x < a.x + (p.y - a.y) / (b.y - a.y) * (b.x - a.x) {
            inside = !inside;
        }
    }
    inside
}

/// How far `p` is from the nearest wall of the outline.
fn clearance(outline: &[DVec2], p: DVec2) -> f64 {
    (0..outline.len())
        .map(|k| {
            let (a, b) = (outline[k], outline[(k + 1) % outline.len()]);
            let t = ((p - a).dot(b - a) / (b - a).length_squared().max(1e-12)).clamp(0.0, 1.0);
            p.distance(a + (b - a) * t)
        })
        .fold(f64::MAX, f64::min)
}

/// A box standing on `bottom` over four corners given counter-clockwise
/// seen from above, with its sides and top.
fn block(geometry: &mut Geometry, corners: &[DVec2; 4], bottom: f64, top: f64, color: Color) {
    let at = |p: DVec2, y: f64| DVec3::new(p.x, y, p.y);
    let rise = (top - bottom) as f32;
    let mut corners = *corners;
    // Counter-clockwise seen from above has a negative signed area.
    let twice_area: f64 = (0..4)
        .map(|k| corners[k].perp_dot(corners[(k + 1) % 4]))
        .sum();
    if twice_area > 0.0 {
        corners.reverse();
    }
    for k in 0..4 {
        let (p0, p1) = (corners[k], corners[(k + 1) % 4]);
        let d = (p1 - p0).normalize_or_zero();
        let normal = Vec3::new(-d.y as f32, 0.0, d.x as f32);
        let along = p0.distance(p1) as f32;
        let side = [
            geometry.vertex(at(p0, bottom), normal, Vec2::ZERO, color),
            geometry.vertex(at(p1, bottom), normal, Vec2::new(along, 0.0), color),
            geometry.vertex(at(p1, top), normal, Vec2::new(along, rise), color),
            geometry.vertex(at(p0, top), normal, Vec2::new(0.0, rise), color),
        ];
        geometry.quad(side);
    }
    let lid =
        corners.map(|p| geometry.vertex(at(p, top), Vec3::Y, (p - corners[0]).as_vec2(), color));
    geometry.quad(lid);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Counter-clockwise seen from above, as buildings hand outlines over.
    fn rectangle(angle: f64, length: f64, width: f64) -> Vec<DVec2> {
        let (along, across) = (DVec2::from_angle(angle), DVec2::from_angle(angle).perp());
        [(-1.0, -1.0), (-1.0, 1.0), (1.0, 1.0), (1.0, -1.0)]
            .map(|(a, b)| {
                DVec2::new(100.0, 50.0) + along * a * length / 2.0 + across * b * width / 2.0
            })
            .to_vec()
    }

    #[test]
    fn frame_lines_up_with_a_turned_rectangle() {
        let frame = Frame::of(&rectangle(0.4, 20.0, 8.0));
        assert!((frame.half_length - 10.0).abs() < 1e-9 && (frame.half_width - 4.0).abs() < 1e-9);
        assert!(frame.along.dot(DVec2::from_angle(0.4)).abs() > 1.0 - 1e-9);
        assert!(frame.center.distance(DVec2::new(100.0, 50.0)) < 1e-9);
    }

    #[test]
    fn insets_stay_inside() {
        // Counter-clockwise seen from above: south first, then east.
        let l = [
            (0.0, 0.0),
            (0.0, 20.0),
            (10.0, 20.0),
            (10.0, 10.0),
            (20.0, 10.0),
            (20.0, 0.0),
        ]
        .map(|(x, z)| DVec2::new(x, z));
        let inner = inset(&l, 0.3);
        for (&p, &q) in l.iter().zip(&inner) {
            assert!(inside(&l, q), "{q} is outside");
            assert!(p.distance(q) < 0.3 * 2.0f64.sqrt() + 1e-9);
        }
        assert!(clearance(&l, DVec2::new(5.0, 5.0)) > 4.9);
        assert!(clearance(&l, DVec2::new(9.8, 15.0)) < 0.25);
    }
}
