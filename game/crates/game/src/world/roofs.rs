//! Roof shapes for buildings: pitched roofs laid over the footprint's
//! rotated bounding box, and flat roofs with a parapet and rooftop units.
//!
//! A pitched roof is a height over the ground plan, highest along the long
//! axis of the bounding box, so it covers any footprint without a straight
//! skeleton. Outlines run counter-clockwise seen from above, as the walls
//! draw them.

use super::facade::{tag, Surface};
use super::shape::triangulate;
use super::Geometry;
use bevy::{
    math::{DVec2, DVec3},
    prelude::*,
};
use pitstop_map::ground::hull;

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

/// A gabled roof with its ridge along the long side of the frame, or a
/// hipped one that also slopes down to the short sides.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pitched {
    pub frame: Frame,
    /// Height of the eaves above the datum.
    pub eave: f64,
    /// Rise per meter of run.
    pub slope: f64,
    pub hipped: bool,
}

impl Pitched {
    /// The roof's height above a point of the footprint.
    pub fn height(&self, p: DVec2) -> f64 {
        let l = self.frame.local(p);
        let mut run = self.frame.half_width - l.y.abs();
        if self.hipped {
            run = run.min(self.frame.half_length - l.x.abs());
        }
        self.eave + self.slope * run
    }

    /// The lines where the slope changes, as a direction in the frame and
    /// an offset: the ridge, and for a hipped roof the four hips.
    fn creases(&self) -> Vec<(DVec2, f64)> {
        let mut lines = vec![(DVec2::Y, 0.0)];
        if self.hipped {
            let d = self.frame.half_length - self.frame.half_width;
            for (a, b) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
                lines.push((DVec2::new(a, b), d));
            }
        }
        lines
    }

    /// Where creases cross the wall from `p0` to `p1`, as fractions of the
    /// way along it, in order.
    pub fn breaks(&self, p0: DVec2, p1: DVec2) -> Vec<f64> {
        let (l0, l1) = (self.frame.local(p0), self.frame.local(p1));
        let mut at: Vec<f64> = self
            .creases()
            .into_iter()
            .filter_map(|(n, c)| {
                let (f0, f1) = (n.dot(l0) - c, n.dot(l1) - c);
                (f0 * f1 < 0.0).then(|| f0 / (f0 - f1))
            })
            .filter(|t| (1e-6..1.0 - 1e-6).contains(t))
            .collect();
        at.sort_by(f64::total_cmp);
        at
    }
}

/// How far eaves reach past the walls, and how deep the board along their edge is.
const EAVES: f64 = 0.45;
const FASCIA: f64 = 0.2;

/// Adds a pitched roof over `outline`, with eaves reaching past the walls,
/// cut along its creases so each piece is flat. `trim` paints the eaves'
/// underside and edge. A hip roof covers the whole bounding box, which the
/// footprint nearly fills, so it takes a handful of triangles.
pub fn pitched(
    geometry: &mut Geometry,
    roof: &Pitched,
    outline: &[DVec2],
    color: Color,
    trim: Color,
) {
    let center = roof.frame.center;
    let outer = if roof.hipped {
        let f = &roof.frame;
        let (along, across) = (
            f.along * (f.half_length + EAVES),
            f.along.perp() * (f.half_width + EAVES),
        );
        // Counter-clockwise seen from above.
        let corners = vec![
            center - along + across,
            center + along + across,
            center + along - across,
            center - along - across,
        ];
        for piece in cut(roof, vec![corners.clone()]) {
            face(geometry, &piece, center, color, false);
            face(geometry, &piece, center, trim, true);
        }
        corners
    } else {
        let n = outline.len();
        let outer = inset(outline, -EAVES);
        let over: Vec<Vec<DVec2>> = triangulate(outline)
            .into_iter()
            .map(|[a, b, c]| vec![outline[a], outline[b], outline[c]])
            .collect();
        let eaves: Vec<Vec<DVec2>> = (0..n)
            .flat_map(|k| {
                let j = (k + 1) % n;
                [
                    vec![outline[k], outline[j], outer[j]],
                    vec![outline[k], outer[j], outer[k]],
                ]
            })
            .collect();
        for piece in cut(roof, over) {
            face(geometry, &piece, center, color, false);
        }
        for piece in cut(roof, eaves) {
            face(geometry, &piece, center, color, false);
            face(geometry, &piece, center, trim, true);
        }
        outer
    };
    let n = outer.len();
    for k in 0..n {
        let (q0, q1) = (outer[k], outer[(k + 1) % n]);
        let d = (q1 - q0).normalize_or_zero();
        let normal = Vec3::new(-d.y as f32, 0.0, d.x as f32);
        let mut stops = vec![0.0];
        stops.extend(roof.breaks(q0, q1));
        stops.push(1.0);
        let length = q0.distance(q1);
        for w in stops.windows(2) {
            let corners = [w[0], w[1]].map(|t| {
                let p = q0.lerp(q1, t);
                (p, roof.height(p), (t * length) as f32)
            });
            let [(a, ha, ua), (b, hb, ub)] = corners;
            let at = |p: DVec2, y: f64| DVec3::new(p.x, y, p.y);
            let board = [
                geometry.vertex(at(a, ha - FASCIA), normal, Vec2::new(ua, 0.0), trim),
                geometry.vertex(at(b, hb - FASCIA), normal, Vec2::new(ub, 0.0), trim),
                geometry.vertex(at(b, hb), normal, Vec2::new(ub, FASCIA as f32), trim),
                geometry.vertex(at(a, ha), normal, Vec2::new(ua, FASCIA as f32), trim),
            ];
            geometry.quad(board);
        }
    }
}

/// Cuts convex polygons along a roof's creases and lifts them onto it.
fn cut(roof: &Pitched, polygons: Vec<Vec<DVec2>>) -> Vec<Vec<DVec3>> {
    let mut pieces = polygons;
    for (n, offset) in roof.creases() {
        let side = |p: DVec2| n.dot(roof.frame.local(p)) - offset;
        pieces = pieces
            .into_iter()
            .flat_map(|piece| {
                let (front, back) = split(&piece, side);
                [front, back]
            })
            .filter(|piece| piece.len() >= 3)
            .collect();
    }
    pieces
        .into_iter()
        .map(|piece| {
            piece
                .iter()
                .map(|p| DVec3::new(p.x, roof.height(*p), p.y))
                .collect()
        })
        .collect()
}

/// Splits a convex polygon where `side` changes sign, into the part where it
/// is positive and the part where it is negative.
fn split(polygon: &[DVec2], side: impl Fn(DVec2) -> f64) -> (Vec<DVec2>, Vec<DVec2>) {
    let (mut front, mut back) = (Vec::new(), Vec::new());
    for (k, &p) in polygon.iter().enumerate() {
        let q = polygon[(k + 1) % polygon.len()];
        let (sp, sq) = (side(p), side(q));
        if sp >= 0.0 {
            front.push(p);
        }
        if sp <= 0.0 {
            back.push(p);
        }
        if sp * sq < 0.0 {
            let x = p + (q - p) * (sp / (sp - sq));
            front.push(x);
            back.push(x);
        }
    }
    (front, back)
}

/// Adds a flat convex polygon facing up, or `down` for the underside of
/// eaves, with uv in meters along the eaves and up the slope.
fn face(geometry: &mut Geometry, points: &[DVec3], center: DVec2, color: Color, down: bool) {
    let mut normal = DVec3::ZERO;
    for (k, &p) in points.iter().enumerate() {
        normal += p.cross(points[(k + 1) % points.len()]);
    }
    // Slivers left by cutting have no trustworthy facing, nor any size.
    if normal.length() < 1e-4 {
        return;
    }
    let normal = normal.normalize();
    let up = if normal.y < 0.0 { -normal } else { normal };
    let uphill = (-up.xz()).try_normalize().unwrap_or(DVec2::Y);
    let facing = if down { -up } else { up };
    let first = geometry.vertex_count();
    for &p in points {
        let d = p.xz() - center;
        let uv = DVec2::new(d.dot(uphill.perp()), d.dot(uphill) / up.y.max(0.2));
        geometry.vertex(p, facing.as_vec3(), uv.as_vec2(), color);
    }
    for k in 1..points.len() - 1 {
        let (pa, pb, pc) = (points[0], points[k], points[k + 1]);
        let (b, c) = (first + k as u32, first + k as u32 + 1);
        if ((pb - pa).cross(pc - pa).y >= 0.0) != down {
            geometry.triangle(first, b, c);
        } else {
            geometry.triangle(first, c, b);
        }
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
/// lifts and stairs, a `stair` a small one for a stair to the roof, both
/// drawn in the wall's material.
#[allow(clippy::too_many_arguments)]
pub fn flat(
    geometry: &mut Geometry,
    roof: &Flat,
    outline: &[DVec2],
    frame: &Frame,
    style: (u32, u32),
    units: usize,
    [penthouse, stair]: [bool; 2],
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
    if stair {
        let r = |bits: u32| f64::from((hash.rotate_left(bits) >> 24) & 255) / 255.0;
        let spot = DVec2::new(
            (r(23) - 0.5) * frame.half_length,
            (r(29) - 0.5) * frame.half_width,
        );
        boxes.push((spot, DVec2::new(1.5, 1.2), 2.7, plain));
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
pub(super) fn inset(outline: &[DVec2], by: f64) -> Vec<DVec2> {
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

/// A box standing on `bottom` over four corners in either winding, with
/// its sides and top.
pub(super) fn block(
    geometry: &mut Geometry,
    corners: &[DVec2; 4],
    bottom: f64,
    top: f64,
    color: Color,
) {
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
    fn roofs_rise_to_the_ridge_and_cover_the_footprint() {
        let outline = rectangle(0.4, 20.0, 8.0);
        let frame = Frame::of(&outline);
        for hipped in [false, true] {
            let roof = Pitched {
                frame,
                eave: 3.0,
                slope: 0.5,
                hipped,
            };
            assert!((roof.height(frame.center) - 5.0).abs() < 1e-9);
            for &p in &outline {
                assert!((roof.height(p) - 3.0).abs() < 1e-9);
            }
            let mut g = Geometry::new(DVec3::ZERO);
            pitched(&mut g, &roof, &outline, Color::WHITE, Color::BLACK);
            let (mut up, mut down) = (0.0, 0.0);
            for t in g.indices.chunks(3) {
                let [a, b, c] =
                    [0, 1, 2].map(|k| DVec3::from(Vec3::from(g.positions[t[k] as usize])));
                let n = (b - a).cross(c - a);
                if n.y.abs() < 1e-6 {
                    // The board along the eaves.
                    continue;
                }
                for p in [a, b, c] {
                    let h = roof.height(p.xz());
                    assert!((p.y - h).abs() < 1e-3, "off the roof by {}", p.y - h);
                }
                if n.y > 0.0 {
                    up += n.y / 2.0;
                } else {
                    down -= n.y / 2.0;
                }
            }
            // The roof reaches past the walls, and the eaves have an underside.
            let wide = (20.0 + 2.0 * EAVES) * (8.0 + 2.0 * EAVES);
            assert!((up - wide).abs() < 1e-2, "covers {up}");
            // A hip roof's underside spans its box; a gable's only the eaves.
            let under = if hipped { wide } else { wide - 160.0 };
            assert!((down - under).abs() < 1e-2, "underside {down}");
            // A gable has two faces; a hip roof four.
            let mut distinct: Vec<Vec3> = Vec::new();
            for n in g
                .normals
                .iter()
                .map(|&n| Vec3::from(n))
                .filter(|n| n.y > 0.0)
            {
                if distinct.iter().all(|d| d.distance(n) > 0.02) {
                    distinct.push(n);
                }
            }
            assert_eq!(distinct.len(), if hipped { 4 } else { 2 }, "{distinct:?}");
        }
    }

    #[test]
    fn walls_break_where_they_cross_the_ridge() {
        let outline = rectangle(0.0, 20.0, 8.0);
        let roof = Pitched {
            frame: Frame::of(&outline),
            eave: 3.0,
            slope: 0.5,
            hipped: false,
        };
        // The short west side crosses the ridge halfway; the long north side never.
        assert_eq!(roof.breaks(outline[0], outline[1]), vec![0.5]);
        assert!(roof.breaks(outline[3], outline[0]).is_empty());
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
