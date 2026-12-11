//! The shapes landmarks are built from, in meters from the landmark's
//! point: x east, y up from the ground there, z south. Outlines are lists
//! of `[x, z]` in either winding; directions are compass bearings in
//! degrees (0 north, 90 east). Every solid is closed and faces out, and
//! takes its look from a [`Finish`] through the facade material, so a
//! landmark stands in the same light as the buildings around it.

use crate::world::buildings::{self, Kind, Wall};
use crate::world::facade::{tag, Surface};
use crate::world::shape::triangulate;
use crate::world::Geometry;
use bevy::{
    math::{DVec2, DVec3},
    prelude::*,
};
use std::f64::consts::TAU;

/// Solids that start at the ground reach this far below it, to meet
/// sloping ground.
pub const SINK: f64 = 1.0;
/// How a surface looks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Finish {
    /// One color as it looks, sRGB `0xRRGGBB`, then roughness and
    /// metalness from 0 to 1. Glass is dark, smooth and metallic.
    Paint(u32, f32, f32),
    /// Paint cut into horizontal blades with dark glass between, as on
    /// louvres and sunscreens.
    Slats(u32, f32, f32),
    /// Windows as the facade shader lays them out on a `kind` of building:
    /// floors `floor` m apart over a ground floor `ground` m tall. `look`
    /// (0 to 255) picks the variant it would pick for a building with that
    /// hash: wall material, color, window style and glass tint.
    Windows {
        kind: Kind,
        look: u8,
        floor: f32,
        ground: f32,
    },
    /// A kind's wall material without windows.
    Wall(Kind, u8),
    /// A pitched roof: shingles, or clay tile for some looks.
    Roof(u8),
    /// A flat roof.
    Deck(u8),
}

impl Finish {
    /// The vertex tag for a surface `top` m tall: windows stop at the last
    /// whole floor below it.
    fn tag(self, top: f64) -> Color {
        match self {
            Finish::Paint(rgb, rough, metal) | Finish::Slats(rgb, rough, metal) => {
                let slats = matches!(self, Finish::Slats(..));
                let surface = Surface::Paint {
                    rgb,
                    rough,
                    metal,
                    slats,
                };
                tag(0, 0, surface)
            }
            Finish::Windows {
                kind,
                look,
                floor,
                ground,
            } => {
                let floors = ((top as f32 - ground) / floor).floor().max(0.0);
                let top = ground + floors * floor;
                let surface = Surface::Wall { floor, ground, top };
                tag(kind as u32, look.into(), surface)
            }
            Finish::Wall(kind, look) => tag(kind as u32, look.into(), Surface::Plain),
            Finish::Roof(look) => tag(Kind::House as u32, look.into(), Surface::Roof),
            Finish::Deck(look) => tag(Kind::Office as u32, look.into(), Surface::Deck),
        }
    }

    /// The tag for a wall too narrow for a window.
    fn plain(self) -> Color {
        match self {
            Finish::Windows { kind, look, .. } => Finish::Wall(kind, look).tag(0.0),
            other => other.tag(0.0),
        }
    }

    fn bay(self) -> f64 {
        match self {
            Finish::Windows { kind, .. } => kind.bay(),
            _ => 3.0,
        }
    }
}

/// What a landmark is built into: `body` shows as far as the buildings
/// around it, `fine` only within [`super::DETAIL`] of the camera.
pub struct Kit {
    pub body: Shapes,
    pub fine: Shapes,
}

impl Kit {
    /// For a landmark whose point is `origin`, with meshes relative to `corner`.
    pub(super) fn new(origin: DVec3, corner: DVec3) -> Self {
        let shapes = || Shapes {
            geometry: Geometry::new(corner),
            origin,
        };
        Self {
            body: shapes(),
            fine: shapes(),
        }
    }
}

/// Triangles under construction, measured from a landmark's point.
pub struct Shapes {
    pub(super) geometry: Geometry,
    origin: DVec3,
}

impl Shapes {
    /// A prism over `outline` from `from` to `to` m up, with walls in
    /// `walls` and its top in `top`.
    pub fn extrude(
        &mut self,
        outline: &[[f64; 2]],
        from: f64,
        to: f64,
        walls: Finish,
        top: Finish,
    ) {
        let o = self.origin;
        let world: Vec<DVec2> = outline
            .iter()
            .map(|&[x, z]| DVec2::new(o.x + x, o.z + z))
            .collect();
        let outline = buildings::clean(&world);
        if outline.len() < 3 || to <= from {
            return;
        }
        let bottom = o.y + if from <= 0.0 { -SINK } else { from };
        let wall = Wall {
            bottom,
            base: o.y,
            bay: walls.bay(),
            color: walls.tag(to),
            plain: walls.plain(),
        };
        buildings::walls(
            &mut self.geometry,
            &outline,
            &wall,
            |_| o.y + to,
            |_, _| Vec::new(),
        );
        self.cap(&outline, o.y + to, top.tag(to), true);
        self.cap(&outline, bottom, walls.plain(), false);
    }

    /// An upright cylinder, with a side for every 3 m or so of its edge.
    pub fn cylinder(
        &mut self,
        center: [f64; 2],
        radius: f64,
        from: f64,
        to: f64,
        walls: Finish,
        top: Finish,
    ) {
        self.extrude(&circle(center, radius, sides(radius)), from, to, walls, top);
    }

    /// A band between two circles from `from` to `to` m up, such as a beam
    /// round a drum.
    pub fn ring(
        &mut self,
        center: [f64; 2],
        [inner, outer]: [f64; 2],
        from: f64,
        to: f64,
        finish: Finish,
    ) {
        let o = self.origin;
        let n = sides(outer);
        let world = |r| -> Vec<DVec2> {
            circle(center, r, n)
                .iter()
                .map(|&[x, z]| DVec2::new(o.x + x, o.z + z))
                .collect()
        };
        // `circle` runs clockwise seen from above: reversed, the outer walls
        // face out; as it is, the inner ones face into the hole.
        let (outer, inner) = (world(outer), world(inner));
        let bottom = o.y + if from <= 0.0 { -SINK } else { from };
        let wall = Wall {
            bottom,
            base: o.y,
            bay: finish.bay(),
            color: finish.tag(to),
            plain: finish.plain(),
        };
        let reversed: Vec<DVec2> = outer.iter().rev().copied().collect();
        for side in [&reversed, &inner] {
            buildings::walls(
                &mut self.geometry,
                side,
                &wall,
                |_| o.y + to,
                |_, _| Vec::new(),
            );
        }
        let at = |p: DVec2, y| DVec3::new(p.x, y, p.y);
        for (y, up) in [(o.y + to, true), (bottom, false)] {
            let color = if up { finish.tag(to) } else { finish.plain() };
            for j in 0..n {
                let k = (j + 1) % n;
                let mut sector = vec![
                    at(outer[k], y),
                    at(outer[j], y),
                    at(inner[j], y),
                    at(inner[k], y),
                ];
                if !up {
                    sector.reverse();
                }
                self.face(&sector, color);
            }
        }
    }

    /// Round columns `size` m across at each point, from `from` to `to` m up.
    pub fn columns(&mut self, points: &[[f64; 2]], size: f64, from: f64, to: f64, finish: Finish) {
        for &p in points {
            self.extrude(&circle(p, size / 2.0, 8), from, to, finish, finish);
        }
    }

    /// A corner whose uv is meters out from the landmark's point and up from
    /// its ground, as walls have them.
    fn vertex(&mut self, p: DVec3, normal: Vec3, color: Color) -> u32 {
        let d = p - self.origin;
        let uv = Vec2::new(d.xz().length() as f32, d.y as f32);
        self.geometry.vertex(p, normal, uv, color)
    }

    /// A flat polygon, counter-clockwise seen from the front, shaded flat.
    fn face(&mut self, points: &[DVec3], color: Color) {
        let normal = (1..points.len() - 1)
            .map(|k| (points[k] - points[0]).cross(points[k + 1] - points[0]))
            .sum::<DVec3>()
            .normalize_or_zero()
            .as_vec3();
        let first = self.geometry.vertex_count();
        for &p in points {
            self.vertex(p, normal, color);
        }
        for k in 1..points.len() as u32 - 1 {
            self.geometry.triangle(first, first + k, first + k + 1);
        }
    }

    /// A flat face over a counter-clockwise outline at world height `y`,
    /// facing up or down.
    fn cap(&mut self, outline: &[DVec2], y: f64, color: Color, up: bool) {
        let first = self.geometry.vertex_count();
        let normal = if up { Vec3::Y } else { Vec3::NEG_Y };
        for p in outline {
            // A flat roof's seams run in meters east and south.
            let uv = (*p - self.origin.xz()).as_vec2();
            self.geometry
                .vertex(DVec3::new(p.x, y, p.y), normal, uv, color);
        }
        for [a, b, c] in triangulate(outline) {
            let [a, b, c] = [a, b, c].map(|k| first + k as u32);
            if up {
                self.geometry.triangle(a, b, c);
            } else {
                self.geometry.triangle(a, c, b);
            }
        }
    }
}

/// The horizontal unit vector toward a compass bearing in degrees.
pub fn dir(bearing: f64) -> DVec2 {
    let b = bearing.to_radians();
    DVec2::new(b.sin(), -b.cos())
}

fn point(center: [f64; 2], radius: f64, bearing: f64) -> [f64; 2] {
    let d = dir(bearing) * radius;
    [center[0] + d.x, center[1] + d.y]
}

/// A side for every 3 m or so of a circle's edge.
fn sides(radius: f64) -> usize {
    ((TAU * radius / 3.0).ceil() as usize).clamp(8, 32)
}

/// A rectangle `size` = [length, width] centered on `center` with its
/// length along `bearing`.
pub fn rect(center: [f64; 2], [length, width]: [f64; 2], bearing: f64) -> Vec<[f64; 2]> {
    let (a, b) = (
        dir(bearing) * length / 2.0,
        dir(bearing + 90.0) * width / 2.0,
    );
    let c = DVec2::from(center);
    [c - a - b, c + a - b, c + a + b, c - a + b]
        .map(|p| p.to_array())
        .to_vec()
}

/// `sides` points round a circle, clockwise seen from above from north.
pub fn circle(center: [f64; 2], radius: f64, sides: usize) -> Vec<[f64; 2]> {
    (0..sides)
        .map(|j| point(center, radius, 360.0 * j as f64 / sides as f64))
        .collect()
}

/// Points on a circle from bearing `from` to bearing `to`, `steps` pieces.
pub fn arc(center: [f64; 2], radius: f64, [from, to]: [f64; 2], steps: usize) -> Vec<[f64; 2]> {
    (0..=steps)
        .map(|k| point(center, radius, from + (to - from) * k as f64 / steps as f64))
        .collect()
}

/// The outline of a strip `width` m wide along an open path, mitred at
/// its bends.
pub fn band(path: &[[f64; 2]], width: f64) -> Vec<[f64; 2]> {
    let p: Vec<DVec2> = path.iter().map(|&q| DVec2::from(q)).collect();
    let n = p.len();
    // The left of each piece, and at each point the mitre between them.
    let normal = |k: usize| (p[k + 1] - p[k]).normalize_or_zero().perp();
    let side = |k: usize| {
        let (a, b) = (normal(k.min(n - 1).max(1) - 1), normal(k.min(n - 2)));
        let mitre = (a + b).normalize_or_zero();
        mitre / mitre.dot(a).max(0.5) * width / 2.0
    };
    let left: Vec<DVec2> = (0..n).map(|k| p[k] + side(k)).collect();
    let right = (0..n).rev().map(|k| p[k] - side(k));
    left.into_iter()
        .chain(right)
        .map(|q| q.to_array())
        .collect()
}

/// Points about `spacing` m apart along an open path, both ends included.
pub fn stations(path: &[[f64; 2]], spacing: f64) -> Vec<[f64; 2]> {
    let p: Vec<DVec2> = path.iter().map(|&q| DVec2::from(q)).collect();
    let length: f64 = p.windows(2).map(|w| w[0].distance(w[1])).sum();
    let n = (length / spacing).round().max(1.0) as usize;
    (0..=n)
        .map(|k| {
            let mut s = length * k as f64 / n as f64;
            for w in p.windows(2) {
                let d = w[0].distance(w[1]);
                if s <= d + 1e-9 {
                    return w[0].lerp(w[1], s / d.max(1e-9)).to_array();
                }
                s -= d;
            }
            p[p.len() - 1].to_array()
        })
        .collect()
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use std::collections::HashMap;

    const PAINT: Finish = Finish::Paint(0xFFFFFF, 0.5, 0.0);
    const WINDOWS: Finish = Finish::Windows {
        kind: Kind::Office,
        look: 0,
        floor: 3.5,
        ground: 4.5,
    };

    fn shapes() -> Shapes {
        // Off the origin and above the ground, as in a tile.
        Kit::new(
            DVec3::new(300.0, 25.0, -200.0),
            DVec3::new(256.0, 0.0, -256.0),
        )
        .body
    }

    /// Checks that triangles make closed solids facing out: every edge is
    /// crossed once each way, the volume is positive, and each corner's
    /// normal leans the way its triangle faces.
    pub(in crate::world::landmarks) fn closed_and_outward(name: &str, s: &Shapes) {
        let g = &s.geometry;
        assert!(!g.indices.is_empty(), "{name}: nothing drawn");
        let weld = |i: u32| g.positions[i as usize].map(|c| (c * 1_000.0).round() as i64);
        let mut edges: HashMap<([i64; 3], [i64; 3]), i32> = HashMap::new();
        let mut volume = 0.0;
        for t in g.indices.chunks(3) {
            let [a, b, c] = [0, 1, 2].map(|k| Vec3::from(g.positions[t[k] as usize]));
            volume += f64::from(a.dot(b.cross(c)));
            let normal = (b - a).cross(c - a);
            for &k in t {
                let n = Vec3::from(g.normals[k as usize]);
                assert!(n.dot(normal) > 0.0, "{name}: a normal faces in at {a}");
            }
            for (p, q) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                *edges.entry((weld(p), weld(q))).or_default() += 1;
                *edges.entry((weld(q), weld(p))).or_default() -= 1;
            }
        }
        let open: Vec<_> = edges.iter().filter(|(_, &n)| n != 0).collect();
        assert!(open.is_empty(), "{name}: edges are open: {open:?}");
        assert!(volume > 0.0, "{name}: faces in");
    }

    #[test]
    fn shapes_are_closed_and_face_out() {
        let l = [
            [0.0, 0.0],
            [20.0, 0.0],
            [20.0, 10.0],
            [10.0, 10.0],
            [10.0, 20.0],
            [0.0, 20.0],
        ];
        let reversed: Vec<[f64; 2]> = l.iter().rev().copied().collect();
        let arch = arc([0.0, 0.0], 30.0, [200.0, 340.0], 7);
        let o = [0.0, 0.0];
        let check = |name: &str, build: &dyn Fn(&mut Shapes)| {
            let mut s = shapes();
            build(&mut s);
            closed_and_outward(name, &s);
        };
        check("extrude", &|s| s.extrude(&l, 0.0, 30.0, WINDOWS, PAINT));
        check("reversed", &|s| {
            s.extrude(&reversed, 4.0, 9.0, PAINT, PAINT)
        });
        check("cylinder", &|s| {
            s.cylinder(o, 15.0, 0.0, 12.0, WINDOWS, PAINT)
        });
        check("ring", &|s| s.ring(o, [16.0, 17.5], 10.0, 12.0, PAINT));
        check("fin", &|s| {
            s.extrude(&band(&arch, 0.3), 20.0, 20.25, PAINT, PAINT)
        });
    }

    #[test]
    fn windows_stop_at_the_last_whole_floor() {
        let top = |height| WINDOWS.tag(height).to_linear().alpha;
        assert_eq!(top(30.0), 4.5 + 7.0 * 3.5);
        assert_eq!(top(4.0), 4.5);
    }

    #[test]
    fn bands_keep_their_width_round_bends() {
        let path = [[0.0, 0.0], [10.0, 0.0], [10.0, 10.0]];
        let b = band(&path, 2.0);
        assert_eq!(b.len(), 6);
        // The outer corner of the bend is a mitre, √2 from the path.
        let corner = DVec2::from(b[1]).distance(DVec2::new(10.0, 0.0));
        assert!((corner - 2f64.sqrt()).abs() < 1e-9, "{corner}");
        assert_eq!(stations(&path, 5.0).len(), 5);
    }
}
