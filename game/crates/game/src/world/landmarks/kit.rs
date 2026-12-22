//! The shapes landmarks are built from, in meters from the landmark's
//! point: x east, y up from the ground there, z south. Outlines are lists
//! of `[x, z]` in either winding; directions are compass bearings in
//! degrees (0 north, 90 east). Shapes that stand upright in a wall, such as
//! arches and round windows, take outlines of `[u, v]`: u to the right and
//! v up, as seen from in front. Every solid is closed and faces out, and
//! takes its look from a [`Finish`] through the facade material, so a
//! landmark stands in the same light as the buildings around it.

use crate::street_names::signs;
use crate::world::buildings::{self, Kind, Wall};
use crate::world::facade::{tag, with_render, Pattern, Surface};
pub use crate::world::facade::{Render, Room};
use crate::world::shape::triangulate;
use crate::world::Geometry;
use bevy::{
    math::{DVec2, DVec3},
    prelude::*,
};
use pitstop_map::tile::HeightGrid;
use std::f64::consts::{PI, TAU};
use std::sync::Arc;

/// Solids that start at the ground reach this far below the lowest ground
/// under them, to meet sloping ground.
pub const SINK: f64 = 1.0;
/// Width of a letter's strokes, in letter heights: cut letters are finer
/// than a street sign's.
const STROKE: f64 = 0.12;

/// How a surface looks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Finish {
    /// One color as it looks, sRGB `0xRRGGBB`, then roughness and
    /// metalness from 0 to 1. Not for glass: see [`Finish::Glass`].
    Paint(u32, f32, f32),
    /// Glass of a color, sRGB `0xRRGGBB`, reflecting the sky, with the
    /// `room` a person there knows is behind it on each floor: floors
    /// `floor` m apart over a ground floor `ground` m tall, the rooms as
    /// wide and deep as their kind. Every window, glazed wall and glass
    /// door takes it, so a classroom reads from a lobby or the stacks.
    Glass {
        room: Room,
        tint: u32,
        floor: f32,
        ground: f32,
    },
    /// Paint cut into horizontal blades with dark glass between, as on
    /// louvres and sunscreens.
    Slats(u32, f32, f32),
    /// Clay tile in barrel courses of a color, for pitched roofs.
    Tile(u32),
    /// Stucco or render of a color, mottled: walls without windows in any
    /// color, such as a dusty rose (0xC9A09A) or a cool white (0xE8ECEE).
    Stucco(u32),
    /// Brick of a color in running bond: courses the shader draws, at no
    /// cost in triangles, on walls (a prism's sides), from their foot.
    Brick(u32),
    /// Precast or stone panels of a color, sRGB `0xRRGGBB`, `size` =
    /// [width, height] m, with joints both ways `joint` m wide and `tone`
    /// (0 to 1) darker than the panels, each panel a shade off its
    /// neighbours: joints the shader draws, at no cost in triangles, on
    /// walls (a prism's sides), from their foot.
    Panels {
        rgb: u32,
        size: [f32; 2],
        joint: f32,
        tone: f32,
    },
    /// Ink for [`Shapes::strokes`] and [`Shapes::letters`] only: a color,
    /// sRGB `0xRRGGBB`, with a roughness and a metalness, that fades into
    /// `under`, the color of the surface the strokes lie on, as they
    /// narrow on screen, from full at 2 pixels wide to gone at one,
    /// instead of breaking into dashes that crawl as the car moves.
    Ink {
        rgb: u32,
        under: u32,
        rough: f32,
        metal: f32,
    },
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
    /// Windows as [`Finish::Windows`] lays them out, in a landmark's own
    /// `render` rather than the kind's palette.
    Rendered {
        kind: Kind,
        look: u8,
        floor: f32,
        ground: f32,
        render: Render,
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
        let paint = |rgb, rough, metal, pattern| {
            let surface = Surface::Paint {
                rgb,
                rough,
                metal,
                pattern,
            };
            tag(0, 0, surface)
        };
        match self {
            Finish::Paint(rgb, rough, metal) => paint(rgb, rough, metal, Pattern::Flat),
            Finish::Glass {
                room,
                tint,
                floor,
                ground,
            } => {
                let surface = Surface::Glass {
                    room,
                    tint,
                    floor,
                    ground,
                };
                tag(0, 0, surface)
            }
            Finish::Slats(rgb, rough, metal) => paint(rgb, rough, metal, Pattern::Slats),
            Finish::Tile(rgb) => paint(rgb, 0.75, 0.0, Pattern::Tile),
            Finish::Stucco(rgb) => paint(rgb, 0.9, 0.0, Pattern::Stucco),
            Finish::Brick(rgb) => paint(rgb, 0.85, 0.0, Pattern::Brick),
            Finish::Panels {
                rgb,
                size,
                joint,
                tone,
            } => {
                let surface = Surface::Panels {
                    rgb,
                    size,
                    joint,
                    tone,
                };
                tag(0, 0, surface)
            }
            Finish::Ink {
                rgb,
                under,
                rough,
                metal,
            } => {
                let surface = Surface::Ink {
                    rgb,
                    under,
                    rough,
                    metal,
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
            Finish::Rendered {
                kind,
                look,
                floor,
                ground,
                render,
            } => with_render(
                Finish::Windows {
                    kind,
                    look,
                    floor,
                    ground,
                }
                .tag(top),
                render,
            ),
            Finish::Wall(kind, look) => tag(kind as u32, look.into(), Surface::Plain),
            Finish::Roof(look) => tag(Kind::House as u32, look.into(), Surface::Roof),
            Finish::Deck(look) => tag(Kind::Office as u32, look.into(), Surface::Deck),
        }
    }

    /// The tag for a wall too narrow for a window.
    fn plain(self) -> Color {
        match self {
            Finish::Windows { kind, look, .. } => Finish::Wall(kind, look).tag(0.0),
            Finish::Rendered {
                kind, look, render, ..
            } => with_render(Finish::Wall(kind, look).tag(0.0), render),
            other => other.tag(0.0),
        }
    }

    fn bay(self) -> f64 {
        match self {
            Finish::Windows { kind, .. } | Finish::Rendered { kind, .. } => kind.bay(),
            // The shader lays its courses out in meters along the wall.
            Finish::Brick(_) => 1.0,
            _ => 3.0,
        }
    }
}

/// The ground a landmark stands on: a tile's heights, from its north-west
/// corner.
pub(in crate::world) struct Ground {
    pub grid: HeightGrid,
    pub corner: DVec3,
}

impl Ground {
    fn at(&self, p: DVec2) -> f64 {
        self.grid.sample(p.x - self.corner.x, p.y - self.corner.z)
    }
}

/// Where a landmark stops the car and the camera: outlines on the ground
/// and posts, as `[x, z]` m from its point.
#[derive(Clone, Debug, Default)]
pub(in crate::world) struct Solid {
    pub outlines: Vec<Vec<[f64; 2]>>,
    /// Each post's middle and radius.
    pub posts: Vec<([f64; 2], f64)>,
}

/// What a landmark is built into: `body` shows as far as the buildings
/// around it, `fine` only within [`super::DETAIL`] of the camera, and
/// `signature` as far as the body. Put on it the few small parts the
/// building is known by from afar, such as a rooftop sign; the tests keep
/// it within [`SIGNATURE`] triangles.
pub struct Kit {
    pub body: Shapes,
    pub fine: Shapes,
    pub signature: Shapes,
    pub(in crate::world) solids: Solid,
}

/// The most triangles a landmark's signature parts may take.
pub const SIGNATURE: usize = 1_500;

impl Kit {
    /// For a landmark whose point is `origin`, with meshes relative to
    /// `corner`, standing on `ground` where it is known.
    pub(in crate::world) fn new(origin: DVec3, corner: DVec3, ground: Option<Ground>) -> Self {
        let ground = ground.map(Arc::new);
        let shapes = || Shapes {
            geometry: Geometry::new(corner),
            origin,
            ground: ground.clone(),
            dropped: Vec::new(),
            doors: Vec::new(),
        };
        Self {
            body: shapes(),
            fine: shapes(),
            signature: shapes(),
            solids: Solid::default(),
        }
    }

    /// Where the landmark's point is, in world meters: its latitude and
    /// longitude, and the height of the ground there.
    pub fn origin(&self) -> DVec3 {
        self.body.origin
    }

    /// Makes an outline on the ground solid to the car and the camera.
    /// Declare the ground floor's outlines; a landmark that declares none
    /// stops the car at the outlines of the map buildings it replaces.
    pub fn solid(&mut self, outline: &[[f64; 2]]) {
        self.solids.outlines.push(outline.to_vec());
    }

    /// Makes posts of `radius` m at `points` solid to the car, such as
    /// columns standing clear of the walls.
    pub fn posts(&mut self, points: &[[f64; 2]], radius: f64) {
        self.solids
            .posts
            .extend(points.iter().map(|&p| (p, radius)));
    }
}

/// Triangles under construction, measured from a landmark's point.
pub struct Shapes {
    pub(in crate::world) geometry: Geometry,
    origin: DVec3,
    ground: Option<Arc<Ground>>,
    /// The parts not drawn because cleaning their outlines, which merges
    /// corners 5 cm apart or less, left fewer than three corners: which
    /// shape, how long and thin, and where.
    pub(in crate::world) dropped: Vec<String>,
    /// The doors drawn: each pair's sill middle [x, y, z] m from the
    /// landmark's point, the bearing it faces out toward, its width, m, and
    /// its kind, so the ground before it can be laid to meet it.
    pub(in crate::world) doors: Vec<([f64; 3], f64, f64, Door)>,
}

/// What a recorded door is, and so what the ground before it is laid as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Door {
    /// A way in for people: glass pairs, entrances, the foot of steps.
    Entrance,
    /// A loading, roll-up, plant-room or equipment door.
    Service,
}

impl Shapes {
    /// Where the landmark's point is, in world meters.
    pub fn origin(&self) -> DVec3 {
        self.origin
    }

    /// A point in meters from the landmark's point, in world meters.
    pub fn world(&self, [x, y, z]: [f64; 3]) -> DVec3 {
        self.origin + DVec3::new(x, y, z)
    }

    /// An outline in world meters, without repeated or collinear corners,
    /// counter-clockwise seen from above.
    fn plan(&self, outline: &[[f64; 2]]) -> Vec<DVec2> {
        let o = self.origin;
        let world: Vec<DVec2> = outline
            .iter()
            .map(|&[x, z]| DVec2::new(o.x + x, o.z + z))
            .collect();
        straight(buildings::clean(&world))
    }

    /// As [`Shapes::plan`] for a part `what` draws, noting the part in
    /// `dropped` when its outline cleans to fewer than three corners.
    fn drawn(&mut self, outline: &[[f64; 2]], what: &str) -> Vec<DVec2> {
        let plan = self.plan(outline);
        if plan.len() < 3 && outline.len() >= 3 {
            let p: Vec<DVec2> = outline.iter().map(|&q| DVec2::from(q)).collect();
            let n = p.len();
            let (a, b) = (0..n)
                .map(|k| (p[k], p[(k + 1) % n]))
                .max_by(|x, y| x.0.distance(x.1).total_cmp(&y.0.distance(y.1)))
                .expect("three corners");
            let along = (b - a).normalize_or_zero();
            let thick = p
                .iter()
                .map(|&q| along.perp_dot(q - a).abs())
                .fold(0.0, f64::max);
            let middle = p.iter().sum::<DVec2>() / n as f64;
            self.dropped.push(format!(
                "{what} {:.2} m long, {thick:.3} m thin, at [{:.1}, {:.1}]",
                a.distance(b),
                middle.x,
                middle.y
            ));
        }
        plan
    }

    /// The world height a solid starting `from` m up begins at: below the
    /// lowest ground under `outline` when it starts at the ground.
    fn foot(&self, outline: &[DVec2], from: f64) -> f64 {
        if from > 0.0 {
            return self.origin.y + from;
        }
        let low = self.ground.as_ref().map_or(self.origin.y, |g| {
            outline
                .iter()
                .map(|&p| g.at(p))
                .fold(self.origin.y, f64::min)
        });
        low.min(self.origin.y + from) - SINK
    }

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
        let outline = self.drawn(outline, "extrude");
        if outline.len() < 3 || to <= from {
            return;
        }
        let o = self.origin;
        let bottom = self.foot(&outline, from);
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
        self.cap(&outline, |_| o.y + to, top.tag(to), true);
        self.cap(&outline, |_| bottom, walls.plain(), false);
    }

    /// A prism over `outline` from `from` m up to a flat top that slopes:
    /// `low` m up at its side away from `bearing`, `high` m at its side
    /// toward it. Its windows run up to the high side, cut by the slope as
    /// a curtain wall's are.
    #[allow(clippy::too_many_arguments)]
    pub fn sloped(
        &mut self,
        outline: &[[f64; 2]],
        from: f64,
        [low, high]: [f64; 2],
        bearing: f64,
        walls: Finish,
        top: Finish,
    ) {
        let outline = self.drawn(outline, "sloped");
        if outline.len() < 3 {
            return;
        }
        let o = self.origin;
        let height = slope(&outline, o.y + low, o.y + high, bearing);
        let bottom = self.foot(&outline, from);
        let wall = Wall {
            bottom,
            base: o.y,
            bay: walls.bay(),
            color: walls.tag(low.max(high)),
            plain: walls.plain(),
        };
        buildings::walls(&mut self.geometry, &outline, &wall, &height, |_, _| {
            Vec::new()
        });
        self.cap(&outline, &height, top.tag(high), true);
        self.cap(&outline, |_| bottom, walls.plain(), false);
    }

    /// A slab `thickness` m thick over `outline` whose top slopes as
    /// [`Shapes::sloped`]'s does: a pent roof, or with a second one falling
    /// the other way, a butterfly roof.
    pub fn slab(
        &mut self,
        outline: &[[f64; 2]],
        [low, high]: [f64; 2],
        bearing: f64,
        thickness: f64,
        finish: Finish,
    ) {
        let outline = self.drawn(outline, "slab");
        if outline.len() < 3 {
            return;
        }
        let o = self.origin;
        let top = slope(&outline, o.y + low, o.y + high, bearing);
        let bottom = |p: DVec2| top(p) - thickness;
        let color = finish.tag(high);
        let n = outline.len();
        for k in 0..n {
            let (a, b) = (outline[k], outline[(k + 1) % n]);
            let at = |p: DVec2, y: f64| DVec3::new(p.x, y, p.y);
            self.face(
                &[
                    at(a, bottom(a)),
                    at(b, bottom(b)),
                    at(b, top(b)),
                    at(a, top(a)),
                ],
                color,
            );
        }
        self.cap(&outline, &top, color, true);
        self.cap(&outline, bottom, color, false);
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
        let bottom = self.foot(&outer, from);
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

    /// A dome over its circle, closed underneath.
    pub fn dome(&mut self, dome: &Dome, finish: Finish) {
        // A lamp's globe or a finial, smooth shaded, reads round in five
        // sides and three rings.
        let (n, rings) = if dome.radius < 0.5 {
            (5, 3)
        } else {
            let n = sides(dome.radius);
            (n, (n / 4).max(3))
        };
        let sphere = Sphere::new(self.origin, dome);
        let color = finish.tag(dome.base + dome.rise);
        let crown = self.vertex(sphere.at(0.0, 0.0), Vec3::Y, color);
        let mut above: Vec<u32> = Vec::new();
        for k in 1..=rings {
            let polar = sphere.lowest * k as f64 / rings as f64;
            let row: Vec<u32> = (0..n)
                .map(|j| {
                    let p = sphere.at(polar, TAU * j as f64 / n as f64);
                    let normal = (p - sphere.center).normalize().as_vec3();
                    self.vertex(p, normal, color)
                })
                .collect();
            for j in 0..n {
                let next = (j + 1) % n;
                if k == 1 {
                    self.geometry.triangle(crown, row[next], row[j]);
                } else {
                    self.geometry
                        .quad([row[next], row[j], above[j], above[next]]);
                }
            }
            above = row;
        }
        self.disk(dome.center, dome.radius, dome.base, n, finish.plain());
    }

    /// `count` ribs `width` m wide standing `depth` m proud of a dome, from
    /// its foot to near its crown.
    pub fn ribs(&mut self, dome: &Dome, count: usize, [width, depth]: [f64; 2], finish: Finish) {
        let sphere = Sphere::new(self.origin, dome);
        let rings = (sides(dome.radius) / 4).max(3);
        // Ribs stop where they would crowd each other at the crown.
        let top = (width * count as f64 / TAU / sphere.radius).min(sphere.lowest / 2.0);
        for r in 0..count {
            let bearing = TAU * r as f64 / count as f64;
            let sections: Vec<[DVec3; 4]> = (0..=rings)
                .map(|k| {
                    let polar = top + (sphere.lowest - top) * k as f64 / rings as f64;
                    let half = width / 2.0 / (sphere.radius * polar.sin());
                    let p = |d: f64, b: f64| {
                        let q = sphere.at(polar, bearing + b);
                        sphere.center + (q - sphere.center) * (1.0 + d / sphere.radius)
                    };
                    [
                        p(-0.05, -half),
                        p(depth, -half),
                        p(depth, half),
                        p(-0.05, half),
                    ]
                })
                .collect();
            self.loft(&sections, finish.tag(dome.base + dome.rise));
        }
    }

    /// A cone or a spire of `sides` faces on a circle at `base` m, rising
    /// `rise` m to a point.
    pub fn cone(
        &mut self,
        center: [f64; 2],
        radius: f64,
        base: f64,
        rise: f64,
        sides: usize,
        finish: Finish,
    ) {
        let (sides, o) = (sides.max(3), self.origin);
        let apex = o + DVec3::new(center[0], base + rise, center[1]);
        let rim = |j: usize| {
            let [x, z] = point(center, radius, 360.0 * j as f64 / sides as f64);
            o + DVec3::new(x, base, z)
        };
        let color = finish.tag(base + rise);
        for j in 0..sides {
            self.face(&[apex, rim(j + 1), rim(j)], color);
        }
        self.disk(center, radius, base, sides, finish.plain());
    }

    /// A cone cut flat: radius `lower` at `from` m going to `upper` at `to`
    /// m, with `sides` faces in `walls` (round past a dozen) and its top in
    /// `lid`.
    pub fn frustum(
        &mut self,
        center: [f64; 2],
        [lower, upper]: [f64; 2],
        [from, to]: [f64; 2],
        sides: usize,
        [walls, lid]: [Finish; 2],
    ) {
        let (n, o) = (sides.max(3), self.origin);
        let ring = |r: f64| -> Vec<DVec2> {
            circle(center, r, n)
                .iter()
                .map(|&[x, z]| DVec2::new(o.x + x, o.z + z))
                .collect()
        };
        let (bottom_ring, top_ring) = (ring(lower), ring(upper));
        let bottom = self.foot(&bottom_ring, from);
        let top = o.y + to;
        let color = walls.tag(to);
        let at = |p: DVec2, y: f64| DVec3::new(p.x, y, p.y);
        let middle = DVec2::new(o.x + center[0], o.z + center[1]);
        for j in 0..n {
            let k = (j + 1) % n;
            // Clockwise rings: next, this, up, and the next up faces out.
            let quad = [
                at(bottom_ring[k], bottom),
                at(bottom_ring[j], bottom),
                at(top_ring[j], top),
                at(top_ring[k], top),
            ];
            if n <= 12 {
                self.face(&quad, color);
                continue;
            }
            let normal = |p: DVec2| {
                let out = (p - middle).normalize_or_zero();
                DVec3::new(
                    out.x * (top - bottom),
                    lower - upper,
                    out.y * (top - bottom),
                )
                .normalize_or_zero()
                .as_vec3()
            };
            let corners = [k, j, j, k];
            let ids =
                [0, 1, 2, 3].map(|i| self.vertex(quad[i], normal(bottom_ring[corners[i]]), color));
            self.geometry.quad(ids);
        }
        let flat = |r: &[DVec2]| r.iter().rev().copied().collect::<Vec<DVec2>>();
        self.cap(&flat(&top_ring), |_| top, lid.tag(to), true);
        self.cap(&flat(&bottom_ring), |_| bottom, walls.plain(), false);
    }

    /// A round shape turned about an upright axis: `profile` is its
    /// [radius, height] from the foot up, a radius of 0 at either end
    /// closing it in a point, with `sides` faces (round past a dozen), one
    /// of them toward `facing`. A cone or a frustum squared to its tower,
    /// a bell or a saucer of a dome, a flared eave, an urn.
    pub fn turned(
        &mut self,
        center: [f64; 2],
        profile: &[[f64; 2]],
        sides: usize,
        facing: f64,
        finish: Finish,
    ) {
        let (n, o) = (sides.max(3), self.origin);
        let (Some(&[foot, from]), Some(&[lid, to])) = (profile.first(), profile.last()) else {
            return;
        };
        let middle = DVec2::new(o.x + center[0], o.z + center[1]);
        let out: Vec<DVec2> = (0..n)
            .map(|j| dir(facing + 360.0 * (j as f64 + 0.5) / n as f64))
            .collect();
        let ring = |r: f64| -> Vec<DVec2> { out.iter().map(|&d| middle + d * r).collect() };
        let bottom = self.foot(&ring(foot), from);
        let color = finish.tag(profile.iter().map(|p| p[1]).fold(f64::MIN, f64::max));
        let height = |k: usize| if k == 0 { bottom } else { o.y + profile[k][1] };
        for k in 1..profile.len() {
            let ([lower, _], [upper, _]) = (profile[k - 1], profile[k]);
            let (low, high) = (height(k - 1), height(k));
            let at = |j: usize, r: f64, y: f64| {
                let p = middle + out[j % n] * r;
                DVec3::new(p.x, y, p.y)
            };
            for j in 0..n {
                // Clockwise rings: next, this, up, and the next up face out.
                let mut points = vec![(j + 1, at(j + 1, lower, low))];
                if lower > 0.0 {
                    points.push((j, at(j, lower, low)));
                }
                points.push((j, at(j, upper, high)));
                if upper > 0.0 {
                    points.push((j + 1, at(j + 1, upper, high)));
                }
                if points.len() < 3 {
                    continue;
                }
                if n <= 12 {
                    let face: Vec<DVec3> = points.iter().map(|p| p.1).collect();
                    self.face(&face, color);
                    continue;
                }
                let ids: Vec<u32> = points
                    .iter()
                    .map(|&(j, p)| {
                        let d = out[j % n] * (high - low);
                        let normal = DVec3::new(d.x, lower - upper, d.y).normalize_or_zero();
                        self.vertex(p, normal.as_vec3(), color)
                    })
                    .collect();
                for t in 1..ids.len() - 1 {
                    self.geometry.triangle(ids[0], ids[t], ids[t + 1]);
                }
            }
        }
        let cap = |r: f64| ring(r).into_iter().rev().collect::<Vec<DVec2>>();
        if lid > 0.0 {
            self.cap(&cap(lid), |_| o.y + to, color, true);
        }
        if foot > 0.0 {
            self.cap(&cap(foot), |_| bottom, finish.plain(), false);
        }
    }

    /// A block `size` = [length, width] m centered on `center` with its
    /// ridge along `bearing`, the way its length runs, walls up to `eave` m
    /// under a roof whose ridge is `ridge` m up, gabled at its ends.
    pub fn gabled(
        &mut self,
        center: [f64; 2],
        size: [f64; 2],
        bearing: f64,
        [eave, ridge]: [f64; 2],
        walls: Finish,
        roof: Finish,
    ) {
        self.pitched(center, size, bearing, [eave, ridge], [walls, roof], false);
    }

    /// As [`Shapes::gabled`], with the roof also sloping down to the ends
    /// and its ridge along the longer side.
    pub fn hipped(
        &mut self,
        center: [f64; 2],
        size: [f64; 2],
        bearing: f64,
        [eave, ridge]: [f64; 2],
        walls: Finish,
        roof: Finish,
    ) {
        self.pitched(center, size, bearing, [eave, ridge], [walls, roof], true);
    }

    /// A roof alone, to sit on walls: over a rectangle `size` = [along the
    /// ridge, across] centered on `center` with its ridge along `bearing`,
    /// from eaves `eave` m up to a ridge `ridge` m up. Hipped, it slopes to
    /// every side; gabled, its ends are upright in `ends`. Make it larger
    /// than the walls under it for eaves that overhang.
    #[allow(clippy::too_many_arguments)]
    pub fn roof(
        &mut self,
        center: [f64; 2],
        size: [f64; 2],
        bearing: f64,
        [eave, ridge]: [f64; 2],
        hipped: bool,
        [slopes, ends]: [Finish; 2],
    ) {
        let corners = self.drawn(&rect(center, size, bearing), "roof");
        let o = self.origin;
        self.cap(&corners, |_| o.y + eave, ends.plain(), false);
        self.pitch(center, size, bearing, [eave, ridge], hipped, [slopes, ends]);
    }

    fn pitched(
        &mut self,
        center: [f64; 2],
        [length, width]: [f64; 2],
        bearing: f64,
        [eave, ridge]: [f64; 2],
        [walls, roof]: [Finish; 2],
        hipped: bool,
    ) {
        // A hip roof's ridge runs the longer way.
        let (size, bearing) = if hipped && length < width {
            ([width, length], bearing + 90.0)
        } else {
            ([length, width], bearing)
        };
        let corners = self.drawn(&rect(center, size, bearing), "pitched roof");
        let o = self.origin;
        let bottom = self.foot(&corners, 0.0);
        let wall = Wall {
            bottom,
            base: o.y,
            bay: walls.bay(),
            color: walls.tag(eave),
            plain: walls.plain(),
        };
        buildings::walls(
            &mut self.geometry,
            &corners,
            &wall,
            |_| o.y + eave,
            |_, _| Vec::new(),
        );
        self.pitch(center, size, bearing, [eave, ridge], hipped, [roof, walls]);
        self.cap(&corners, |_| bottom, walls.plain(), false);
    }

    /// The slopes and ends of a roof whose eaves run round a rectangle:
    /// each eave rises to the nearer end of the ridge, or to both.
    fn pitch(
        &mut self,
        center: [f64; 2],
        [length, width]: [f64; 2],
        bearing: f64,
        [eave, ridge]: [f64; 2],
        hipped: bool,
        [slopes, ends]: [Finish; 2],
    ) {
        let o = self.origin;
        let corners = self.plan(&rect(center, [length, width], bearing));
        let run = if hipped {
            (length - width).max(0.0)
        } else {
            length
        } / 2.0;
        let ridge_ends = [-run, run].map(|s| {
            let p = DVec2::from(center) + dir(bearing) * s;
            o + DVec3::new(p.x, ridge, p.y)
        });
        let near = |p: DVec2| {
            *ridge_ends
                .iter()
                .min_by(|a, b| a.xz().distance(p).total_cmp(&b.xz().distance(p)))
                .expect("two ends")
        };
        let n = corners.len();
        for k in 0..n {
            let (a, b) = (corners[k], corners[(k + 1) % n]);
            let (ra, rb) = (near(a), near(b));
            let at = |p: DVec2| DVec3::new(p.x, o.y + eave, p.y);
            if ra != rb {
                self.slope_face(&[at(a), at(b), rb, ra], slopes.tag(ridge));
            } else if hipped {
                self.slope_face(&[at(a), at(b), ra], slopes.tag(ridge));
            } else {
                self.face(&[at(a), at(b), ra], ends.tag(eave));
            }
        }
    }

    /// A tower of stacked blocks centered on `center` with sides along
    /// `bearing`: each tier, [length, width, top], rises from the last.
    pub fn setback(
        &mut self,
        center: [f64; 2],
        bearing: f64,
        tiers: &[[f64; 3]],
        walls: Finish,
        top: Finish,
    ) {
        let mut from = 0.0;
        for &[length, width, to] in tiers {
            self.extrude(
                &rect(center, [length, width], bearing),
                from,
                to,
                walls,
                top,
            );
            from = to;
        }
    }

    /// Round columns `size` m across at each point, from `from` to `to` m up.
    pub fn columns(&mut self, points: &[[f64; 2]], size: f64, from: f64, to: f64, finish: Finish) {
        for &p in points {
            self.extrude(&circle(p, size / 2.0, 8), from, to, finish, finish);
        }
    }

    /// Columns `size` m across about `spacing` m apart along an open
    /// `path`, carrying a beam `beam` m deep whose top is `height` m up.
    pub fn colonnade(
        &mut self,
        path: &[[f64; 2]],
        spacing: f64,
        size: f64,
        [height, beam]: [f64; 2],
        finish: Finish,
    ) {
        self.columns(&stations(path, spacing), size, 0.0, height - beam, finish);
        self.extrude(&band(path, size), height - beam, height, finish, finish);
    }

    /// A straight bar `size` m square from `from` to `to`, each [x, y, z]:
    /// a strut, a brace, a frame's member.
    pub fn bar(&mut self, from: [f64; 3], to: [f64; 3], size: f64, finish: Finish) {
        let (a, b) = (self.world(from), self.world(to));
        let along = (b - a).normalize_or(DVec3::Y);
        let side = if along.y.abs() < 0.99 {
            along.cross(DVec3::Y).normalize()
        } else {
            DVec3::X
        };
        let up = side.cross(along);
        let h = size / 2.0;
        let section = |c: DVec3| {
            [
                c - side * h - up * h,
                c + side * h - up * h,
                c + side * h + up * h,
                c - side * h + up * h,
            ]
        };
        self.loft(&[section(a), section(b)], finish.tag(from[1].max(to[1])));
    }

    /// Boards `size` m square up both slopes of a gable facing `facing`:
    /// `at` [x, y, z] is the middle between the eaves, `half` m from it to
    /// each, and the ridge `rise` m above it.
    pub fn barge(
        &mut self,
        [x, y, z]: [f64; 3],
        facing: f64,
        [half, rise]: [f64; 2],
        size: f64,
        finish: Finish,
    ) {
        let right = dir(facing - 90.0) * half;
        for side in [-1.0, 1.0] {
            let eave = [x + right.x * side, y, z + right.y * side];
            self.bar(eave, [x, y + rise, z], size, finish);
        }
    }

    /// A flat shape standing upright: `outline` of `[u, v]` (u to the right
    /// and v up, as seen from in front) about `at` [x, y, z], its face
    /// toward `facing`, `depth` m thick about `at`. Arches, round windows,
    /// clock faces and panels standing out of a wall.
    pub fn upright(
        &mut self,
        outline: &[[f64; 2]],
        at: [f64; 3],
        facing: f64,
        depth: f64,
        finish: Finish,
    ) {
        let mut flat: Vec<DVec2> = Vec::new();
        for &[u, v] in outline {
            let q = DVec2::new(u, v);
            if flat.last().is_none_or(|p| p.distance(q) > 1e-4) {
                flat.push(q);
            }
        }
        while flat.len() > 2 && flat[0].distance(flat[flat.len() - 1]) <= 1e-4 {
            flat.pop();
        }
        // Counter-clockwise seen from in front: a positive area in (u, v).
        let area: f64 = (0..flat.len())
            .map(|k| flat[k].perp_dot(flat[(k + 1) % flat.len()]))
            .sum();
        if area < 0.0 {
            flat.reverse();
        }
        let flat = straight(flat);
        if flat.len() < 3 {
            return;
        }
        let (right, out) = (dir(facing - 90.0), dir(facing));
        let base = self.world(at);
        let place = |q: DVec2, w: f64| {
            base + DVec3::new(right.x * q.x + out.x * w, q.y, right.y * q.x + out.y * w)
        };
        let top = at[1] + flat.iter().map(|q| q.y).fold(f64::MIN, f64::max);
        let color = finish.tag(top);
        let h = depth / 2.0;
        // `triangulate` winds clockwise in (u, -v): counter-clockwise from in front.
        let mirrored: Vec<DVec2> = flat.iter().map(|q| DVec2::new(q.x, -q.y)).collect();
        for [a, b, c] in triangulate(&mirrored) {
            self.face(
                &[place(flat[a], h), place(flat[b], h), place(flat[c], h)],
                color,
            );
            self.face(
                &[place(flat[a], -h), place(flat[c], -h), place(flat[b], -h)],
                color,
            );
        }
        let n = flat.len();
        for k in 0..n {
            let (p, q) = (flat[k], flat[(k + 1) % n]);
            self.face(
                &[place(q, h), place(p, h), place(p, -h), place(q, -h)],
                color,
            );
        }
    }

    /// A round shape standing upright, `radius` m across its middle `at`,
    /// facing `facing`, `depth` m thick: a clock face, a rose window. It
    /// takes a side for every 0.5 m or so of its edge.
    pub fn disc(&mut self, at: [f64; 3], facing: f64, radius: f64, depth: f64, finish: Finish) {
        let sides = ((TAU * radius / 0.5).ceil() as usize).clamp(8, 32);
        self.upright(
            &circle([0.0, 0.0], radius, sides),
            at,
            facing,
            depth,
            finish,
        );
    }

    /// A flat convex shape lying on a wall: `outline` of `[u, v]` about
    /// `at` [x, y, z] as [`Shapes::upright`] takes it, seen from `facing`
    /// only, a triangle per corner past two: glass and frames set flat on
    /// a wall. Its uv is the wall's, so glass shows its rooms floor by floor.
    pub fn pane(&mut self, outline: &[[f64; 2]], at: [f64; 3], facing: f64, finish: Finish) {
        let (right, base) = (dir(facing - 90.0), self.world(at));
        let mut points: Vec<DVec3> = outline
            .iter()
            .map(|&[u, v]| base + DVec3::new(right.x * u, v, right.y * u))
            .collect();
        if normal(&points).xz().dot(dir(facing)) < 0.0 {
            points.reverse();
        }
        let top = at[1] + outline.iter().map(|p| p[1]).fold(f64::MIN, f64::max);
        self.face(&points, finish.tag(top));
    }

    /// A pair of glass doors `size` = [width, height] m standing on `at`
    /// [x, y, z], the middle of their sill, in a wall facing `facing`: a
    /// frame round them and down their middle in `frame`, leaves of
    /// `glass` (the room behind, such as a lobby, shows through them) and a
    /// push bar across each.
    pub fn doors(
        &mut self,
        at: [f64; 3],
        facing: f64,
        [width, height]: [f64; 2],
        [frame, glass]: [Finish; 2],
    ) {
        self.doors.push((at, facing, width, Door::Entrance));
        let [x, y, z] = at;
        let (half, f) = (width / 2.0, 0.1);
        // Thicker than the 5 cm cleaning merges, inside the frame's 12.
        self.extrude(
            &rect([x, z], [0.07, width], facing),
            y,
            y + height,
            glass,
            glass,
        );
        let jambs = [
            [-half - f, 0.0],
            [-half, 0.0],
            [-half, height],
            [half, height],
            [half, 0.0],
            [half + f, 0.0],
            [half + f, height + f],
            [-half - f, height + f],
        ];
        self.upright(&jambs, at, facing, 0.12, frame);
        self.extrude(
            &rect([x, z], [0.12, 0.08], facing),
            y,
            y + height,
            frame,
            frame,
        );
        let (across, out) = (dir(facing + 90.0), dir(facing) * 0.06);
        for side in [-1.0, 1.0] {
            let end = |u: f64| {
                let p = DVec2::new(x, z) + across * u * side + out;
                [p.x, y + 1.0, p.y]
            };
            self.bar(end(0.12), end(half - 0.12), 0.04, frame);
        }
    }

    /// Records the foot of steps up to a door, drawing nothing: the middle
    /// of the bottom step's front edge `at` [x, z] on the ground, the
    /// bearing one walks off the steps toward and their width, among the
    /// doors, so the ground before the steps is laid as before a door.
    pub fn steps_foot(&mut self, [x, z]: [f64; 2], facing: f64, width: f64) {
        self.doors
            .push(([x, 0.0, z], facing, width, Door::Entrance));
    }

    /// `count` steps `width` m wide from the ground up to `top` m, down
    /// from the edge whose middle is `at` [x, z] toward `facing`, `tread` m
    /// each; every step reaches the ground and half a meter in behind the
    /// edge. Their foot is recorded as [`Shapes::steps_foot`] records it.
    pub fn flight(
        &mut self,
        at: [f64; 2],
        facing: f64,
        width: f64,
        [top, tread]: [f64; 2],
        count: usize,
        finish: Finish,
    ) {
        const BEHIND: f64 = 0.5;
        let edge = DVec2::from(at);
        for k in 0..count {
            let reach = tread * (count - k) as f64;
            let middle = edge + dir(facing) * (reach - BEHIND) / 2.0;
            let step = rect(middle.to_array(), [reach + BEHIND, width], facing);
            let rise = top * (k + 1) as f64 / count as f64;
            self.extrude(&step, 0.0, rise, finish, finish);
        }
        let foot = edge + dir(facing) * tread * count as f64;
        self.steps_foot(foot.to_array(), facing, width);
    }

    /// Records a door drawn by hand rather than by [`Shapes::doors`],
    /// drawing nothing: the middle of its sill `at` [x, y, z], the bearing
    /// it faces out toward and its width, among the doors, so the ground
    /// before it is laid as before theirs.
    pub fn door_drawn(&mut self, at: [f64; 3], facing: f64, width: f64) {
        self.doors.push((at, facing, width, Door::Entrance));
    }

    /// Records a service door drawn by hand (loading, roll-up, plant room,
    /// equipment bay) as [`Shapes::door_drawn`] records an entrance,
    /// drawing nothing, so the ground before it is laid for service.
    pub fn service_door(&mut self, at: [f64; 3], facing: f64, width: f64) {
        self.doors.push((at, facing, width, Door::Service));
    }

    /// A pair of steel doors drawn as [`Shapes::doors`] draws a pair,
    /// recorded as a service door: a plant room's, a shed's, a yard's gate.
    pub fn service_doors(
        &mut self,
        at: [f64; 3],
        facing: f64,
        size: [f64; 2],
        finishes: [Finish; 2],
    ) {
        self.doors(at, facing, size, finishes);
        self.doors.pop();
        self.service_door(at, facing, size[0]);
    }

    /// A panel `size` = [width, height, depth] m standing on its bottom
    /// middle `at` = [x, y, z], its face toward `facing`, with `text` in
    /// capitals `letter` m tall across its middle.
    pub fn sign(
        &mut self,
        at: [f64; 3],
        facing: f64,
        [width, height, depth]: [f64; 3],
        text: &str,
        letter: f64,
        [panel, ink]: [Finish; 2],
    ) {
        let [x, y, z] = at;
        let outline = rect([x, z], [width, depth], facing + 90.0);
        self.extrude(&outline, y, y + height, panel, panel);
        let out = dir(facing) * (depth / 2.0 + 0.01);
        let foot = [x + out.x, y + (height - letter) / 2.0, z + out.y];
        self.letters(foot, facing, text, letter, ink);
    }

    /// Letters alone: `text` in capitals `height` m tall, standing on `at`
    /// [x, y, z], the middle of their foot, facing `facing`. From behind they
    /// read backwards; [`Shapes::letters_both`] reads from both sides.
    pub fn letters(&mut self, at: [f64; 3], facing: f64, text: &str, height: f64, ink: Finish) {
        self.weighted_letters(at, facing, text, height, STROKE, ink);
    }

    /// Letters as [`Shapes::letters`] with strokes `weight` of their height
    /// wide: about a seventh for a building's name, as heavy as sign
    /// lettering, so that in ink it still reads where finer strokes have
    /// faded. The kit's own letters are a little finer.
    pub fn weighted_letters(
        &mut self,
        at: [f64; 3],
        facing: f64,
        text: &str,
        height: f64,
        weight: f64,
        ink: Finish,
    ) {
        let right = dir(facing - 90.0);
        let out = dir(facing);
        let normal = Vec3::new(out.x as f32, 0.0, out.y as f32);
        let foot = self.world(at);
        let place = |u: f64, v: f64| foot + DVec3::new(right.x * u, v, right.y * u);
        let total: f64 = text.chars().map(|c| glyph(c).0).sum::<f64>() * height;
        let mut u = -total / 2.0;
        let color = ink.tag(0.0);
        let half = weight * height / 2.0;
        for c in text.chars() {
            let (advance, width, lines) = glyph(c);
            let left = u + (advance - width) / 2.0 * height;
            for line in &lines {
                let points: Vec<DVec2> = line
                    .iter()
                    .map(|&[x, y]| {
                        let v = weight / 2.0 + y * (1.0 - weight);
                        DVec2::new(left + x * height, v * height)
                    })
                    .collect();
                for w in points.windows(2) {
                    let d = (w[1] - w[0]).normalize_or(DVec2::X) * half;
                    let n = d.perp();
                    let corners = [w[0] - d - n, w[1] + d - n, w[1] + d + n, w[0] - d + n];
                    // v runs across the stroke, for ink to fade by.
                    let quad = [0, 1, 2, 3].map(|k| {
                        let q = corners[k];
                        let across = Vec2::new(0.0, if k < 2 { -1.0 } else { 1.0 });
                        self.geometry.vertex(place(q.x, q.y), normal, across, color)
                    });
                    self.geometry.quad(quad);
                }
            }
            u += advance * height;
        }
    }

    /// Letters as [`Shapes::letters`], back to back with a set that reads
    /// from behind: a sign seen from both ways along a street.
    pub fn letters_both(
        &mut self,
        at: [f64; 3],
        facing: f64,
        text: &str,
        height: f64,
        ink: Finish,
    ) {
        let out = dir(facing) * 0.01;
        let [x, y, z] = at;
        self.letters([x + out.x, y, z + out.y], facing, text, height, ink);
        self.letters([x - out.x, y, z - out.y], facing + 180.0, text, height, ink);
    }

    /// Flat strokes `width` m wide in the plane through `at` [x, y, z]
    /// facing `facing`, each from one `[u, v]` to another, u to the right
    /// and v up from `at` as seen from in front: the muntins of a sash, the
    /// joints between panels, a groove. Two triangles each, seen from in
    /// front only, as letters are; set them a little out from the face
    /// they lie on. In [`Finish::Ink`] they fade rather than break up
    /// where they are too thin on screen.
    pub fn strokes(
        &mut self,
        at: [f64; 3],
        facing: f64,
        lines: &[[[f64; 2]; 2]],
        width: f64,
        ink: Finish,
    ) {
        let right = dir(facing - 90.0);
        let out = dir(facing);
        let normal = Vec3::new(out.x as f32, 0.0, out.y as f32);
        let foot = self.world(at);
        let color = ink.tag(0.0);
        let half = width / 2.0;
        for &[a, b] in lines {
            let (a, b) = (DVec2::from(a), DVec2::from(b));
            let d = (b - a).normalize_or(DVec2::X) * half;
            let n = d.perp();
            let corners = [a - d - n, b + d - n, b + d + n, a - d + n];
            // v runs across the stroke, for ink to fade by.
            let quad = [0, 1, 2, 3].map(|k| {
                let q = corners[k];
                let p = foot + DVec3::new(right.x * q.x, q.y, right.y * q.x);
                let across = Vec2::new(0.0, if k < 2 { -1.0 } else { 1.0 });
                self.geometry.vertex(p, normal, across, color)
            });
            self.geometry.quad(quad);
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
        let normal = normal(points);
        let first = self.geometry.vertex_count();
        for &p in points {
            self.vertex(p, normal.as_vec3(), color);
        }
        for k in 1..points.len() as u32 - 1 {
            self.geometry.triangle(first, first + k, first + k + 1);
        }
    }

    /// A roof's face, whose first two corners are on the eave: uv runs in
    /// meters along the eave and up the slope, as roof tiles want.
    fn slope_face(&mut self, points: &[DVec3], color: Color) {
        let normal = normal(points);
        let a = points[0].xz();
        let along = (points[1].xz() - a).normalize_or_zero();
        let first = self.geometry.vertex_count();
        for &p in points {
            let d = p.xz() - a;
            let up = along.perp_dot(d).abs() / normal.y.abs().max(0.1);
            let uv = Vec2::new(along.dot(d) as f32, up as f32);
            self.geometry.vertex(p, normal.as_vec3(), uv, color);
        }
        for k in 1..points.len() as u32 - 1 {
            self.geometry.triangle(first, first + k, first + k + 1);
        }
    }

    /// A face over a counter-clockwise outline at the world heights
    /// `height` gives, facing up or down; its uv is in meters east and
    /// south, as flat roofs want.
    fn cap(&mut self, outline: &[DVec2], height: impl Fn(DVec2) -> f64, color: Color, up: bool) {
        let at = |p: DVec2| DVec3::new(p.x, height(p), p.y);
        let triangles = triangulate(outline);
        let Some(&[a, b, c]) = triangles.first() else {
            return;
        };
        let mut normal = normal(&[at(outline[a]), at(outline[b]), at(outline[c])]);
        if !up {
            normal = -normal;
        }
        let first = self.geometry.vertex_count();
        for &p in outline {
            let uv = (p - self.origin.xz()).as_vec2();
            self.geometry.vertex(at(p), normal.as_vec3(), uv, color);
        }
        for [a, b, c] in triangles {
            let [a, b, c] = [a, b, c].map(|k| first + k as u32);
            if up {
                self.geometry.triangle(a, b, c);
            } else {
                self.geometry.triangle(a, c, b);
            }
        }
    }

    /// The flat foot of a dome or cone of `n` sides, facing down.
    fn disk(&mut self, center: [f64; 2], radius: f64, base: f64, n: usize, color: Color) {
        let o = self.origin;
        let m = self.vertex(
            o + DVec3::new(center[0], base, center[1]),
            Vec3::NEG_Y,
            color,
        );
        let rim: Vec<u32> = circle(center, radius, n)
            .into_iter()
            .map(|[x, z]| self.vertex(o + DVec3::new(x, base, z), Vec3::NEG_Y, color))
            .collect();
        for j in 0..n {
            self.geometry.triangle(m, rim[j], rim[(j + 1) % n]);
        }
    }

    /// A closed tube through cross sections of four corners each, all
    /// running the same way round, shaded flat.
    fn loft(&mut self, sections: &[[DVec3; 4]], color: Color) {
        let mut faces: Vec<Vec<DVec3>> = Vec::new();
        for w in sections.windows(2) {
            for k in 0..4 {
                let j = (k + 1) % 4;
                faces.push(vec![w[0][k], w[0][j], w[1][j], w[1][k]]);
            }
        }
        let (first, last) = (sections[0], sections[sections.len() - 1]);
        faces.push(first.iter().rev().copied().collect());
        faces.push(last.to_vec());
        // Whichever way the sections run, turn the faces to look out; the
        // volume is taken about the first corner so it stays exact.
        let o = first[0];
        let volume: f64 = faces
            .iter()
            .flat_map(|f| {
                (1..f.len() - 1).map(move |k| (f[0] - o).dot((f[k] - o).cross(f[k + 1] - o)))
            })
            .sum();
        for mut f in faces {
            if volume < 0.0 {
                f.reverse();
            }
            self.face(&f, color);
        }
    }
}

/// The unit normal of a flat polygon wound counter-clockwise seen from the
/// front.
fn normal(points: &[DVec3]) -> DVec3 {
    (1..points.len() - 1)
        .map(|k| (points[k] - points[0]).cross(points[k + 1] - points[0]))
        .sum::<DVec3>()
        .normalize_or_zero()
}

/// The world height over a plane rising along `bearing` across `outline`,
/// from `low` at its back to `high` at its front.
fn slope(outline: &[DVec2], low: f64, high: f64, bearing: f64) -> impl Fn(DVec2) -> f64 {
    let d = dir(bearing);
    let (lo, hi) = outline
        .iter()
        .map(|p| p.dot(d))
        .fold((f64::MAX, f64::MIN), |(lo, hi), s| (lo.min(s), hi.max(s)));
    let span = (hi - lo).max(1e-9);
    move |p: DVec2| low + (high - low) * (p.dot(d) - lo) / span
}

/// An outline without corners that lie on the line between their
/// neighbours, which make faces of no width.
fn straight(mut outline: Vec<DVec2>) -> Vec<DVec2> {
    let mut k = 0;
    while outline.len() > 3 && k < outline.len() {
        let n = outline.len();
        let (a, p, b) = (outline[(k + n - 1) % n], outline[k], outline[(k + 1) % n]);
        let (u, v) = (p - a, b - p);
        if u.perp_dot(v).abs() <= 1e-9 * u.length() * v.length() {
            outline.remove(k);
            k = k.saturating_sub(1);
        } else {
            k += 1;
        }
    }
    outline
}

/// A letter's advance and ink width in letter heights, and its strokes in
/// letter heights from the left of its ink and up from its foot: the street
/// signs' letters, and a comma, which they do not need.
fn glyph(c: char) -> (f64, f64, Vec<Vec<[f64; 2]>>) {
    // Half an advance of no ink: the space each side of a letter.
    let bearing = f64::from(signs::advance('I')) / 2.0;
    if c == ',' {
        return (
            0.1 + 2.0 * bearing,
            0.1,
            vec![vec![[0.08, 0.08], [0.0, -0.16]]],
        );
    }
    let (width, lines) = signs::strokes(c.to_ascii_uppercase());
    let lines = lines
        .iter()
        .map(|l| l.iter().map(|p| [f64::from(p.x), f64::from(p.y)]).collect())
        .collect();
    (f64::from(signs::advance(c)), f64::from(width), lines)
}

/// A dome: part of a sphere standing on a circle of `radius` m at `base` m
/// up, rising `rise` m above it. Rising more than its radius, it bulges
/// past the circle.
#[derive(Clone, Copy, Debug)]
pub struct Dome {
    pub center: [f64; 2],
    pub radius: f64,
    pub base: f64,
    pub rise: f64,
}

/// A dome's sphere in world meters: its middle, its radius and the angle
/// from straight up to the dome's foot.
struct Sphere {
    center: DVec3,
    radius: f64,
    lowest: f64,
}

impl Sphere {
    fn new(origin: DVec3, dome: &Dome) -> Self {
        let Dome {
            center,
            radius,
            base,
            rise,
        } = *dome;
        let big = (radius * radius + rise * rise) / (2.0 * rise);
        Self {
            center: origin + DVec3::new(center[0], base + rise - big, center[1]),
            radius: big,
            lowest: ((big - rise) / big).clamp(-1.0, 1.0).acos(),
        }
    }

    /// The point `polar` radians from the top at a bearing in radians.
    fn at(&self, polar: f64, bearing: f64) -> DVec3 {
        let flat = DVec2::new(bearing.sin(), -bearing.cos()) * self.radius * polar.sin();
        self.center + DVec3::new(flat.x, self.radius * polar.cos(), flat.y)
    }
}

/// The horizontal unit vector toward a compass bearing in degrees.
pub fn dir(bearing: f64) -> DVec2 {
    let b = bearing.to_radians();
    DVec2::new(b.sin(), -b.cos())
}

/// The compass bearing in degrees from `a` toward `b`.
pub fn bearing(a: [f64; 2], b: [f64; 2]) -> f64 {
    (b[0] - a[0]).atan2(-(b[1] - a[1])).to_degrees()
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

/// Points on the circular arc from `a` to `b` whose middle stands
/// `sagitta` m to the right of the straight way from `a` to `b` (to the
/// left when negative), `steps` pieces: a bowed facade, a drum's segment.
pub fn bow(a: [f64; 2], b: [f64; 2], sagitta: f64, steps: usize) -> Vec<[f64; 2]> {
    let (a, b) = (DVec2::from(a), DVec2::from(b));
    let half = a.distance(b) / 2.0;
    if sagitta.abs() < 1e-9 || half < 1e-9 {
        return (0..=steps)
            .map(|k| a.lerp(b, k as f64 / steps as f64).to_array())
            .collect();
    }
    let right = (b - a).normalize().perp();
    let radius = (half * half + sagitta * sagitta) / (2.0 * sagitta.abs());
    let peak = (a + b) / 2.0 + right * sagitta;
    let center = peak - right * sagitta.signum() * radius;
    let (from, to) = ((a - center).to_angle(), (b - center).to_angle());
    let mut sweep = to - from;
    // Round the side the peak is on.
    let through = (peak - center).to_angle() - from;
    let wrap = |x: f64| (x + PI).rem_euclid(TAU) - PI;
    if wrap(through).signum() != wrap(sweep).signum() || sweep.abs() < 1e-12 {
        sweep = wrap(sweep) - wrap(sweep).signum() * TAU;
    } else {
        sweep = wrap(sweep);
    }
    (0..=steps)
        .map(|k| {
            (center + DVec2::from_angle(from + sweep * k as f64 / steps as f64) * radius).to_array()
        })
        .collect()
}

/// The outline moved `by` m in from every side, or out for a negative
/// `by`, whichever way it winds; corners are mitred, to no more than
/// twice `by` from where they were.
pub fn inset(outline: &[[f64; 2]], by: f64) -> Vec<[f64; 2]> {
    let p: Vec<DVec2> = outline.iter().map(|&q| DVec2::from(q)).collect();
    let n = p.len();
    let area: f64 = (0..n).map(|k| p[k].perp_dot(p[(k + 1) % n])).sum();
    let inward = |k: usize| (p[(k + 1) % n] - p[k]).normalize_or_zero().perp() * area.signum();
    (0..n)
        .map(|k| {
            let (a, b) = (inward((k + n - 1) % n), inward(k));
            (p[k] + (a + b) / (1.0 + a.dot(b)).max(0.5) * by).to_array()
        })
        .collect()
}

/// The curve of an arch `width` m across whose sides spring at `spring`
/// m and whose crown is `rise` m above them, in `[u, v]` from the left
/// springing to the right: half the width for a round arch, less for a
/// segmental one.
pub fn arch_curve(width: f64, [spring, rise]: [f64; 2], steps: usize) -> Vec<[f64; 2]> {
    let half = width / 2.0;
    let rise = rise.clamp(1e-3, half);
    let radius = (half * half + rise * rise) / (2.0 * rise);
    let center = spring + rise - radius;
    // A round arch rounds to just over one here.
    let open = (half / radius).min(1.0).asin();
    (0..=steps)
        .map(|k| {
            let a = -open + 2.0 * open * k as f64 / steps as f64;
            [radius * a.sin(), center + radius * a.cos()]
        })
        .collect()
}

/// The outline of an arched opening or panel, in `[u, v]` about its foot's
/// middle: `width` m across, upright sides from `sill` to `spring` m, and
/// an arch rising `rise` m above them, half the width for a round head.
/// The arch takes a piece for every 0.35 m or so of its curve.
pub fn arch(width: f64, [sill, spring]: [f64; 2], rise: f64) -> Vec<[f64; 2]> {
    let half = width / 2.0;
    let rise = rise.clamp(1e-3, half);
    let radius = (half * half + rise * rise) / (2.0 * rise);
    let length = 2.0 * radius * (half / radius).min(1.0).asin();
    let steps = ((length / 0.35).ceil() as usize).clamp(4, 12);
    let mut outline = vec![[half, sill]];
    outline.extend(arch_curve(width, [spring, rise], steps).into_iter().rev());
    outline.push([-half, sill]);
    outline
}

/// A pointed opening or panel, as [`arch`] draws a round one: its arch
/// rises `rise` m to a point, at least half the width, by three pieces a
/// side.
pub fn lancet(width: f64, [sill, spring]: [f64; 2], rise: f64) -> Vec<[f64; 2]> {
    const STEPS: usize = 3;
    let half = width / 2.0;
    let rise = rise.max(half);
    // Each side is struck from a point on the springing across the middle.
    let radius = (half * half + rise * rise) / width;
    let open = (rise / radius).min(1.0).asin();
    let right: Vec<[f64; 2]> = (0..STEPS)
        .map(|k| {
            let a = open * k as f64 / STEPS as f64;
            [half + radius * (a.cos() - 1.0), spring + radius * a.sin()]
        })
        .collect();
    let mut outline = vec![[half, sill]];
    outline.extend(&right);
    outline.push([0.0, spring + rise]);
    outline.extend(right.iter().rev().map(|&[u, v]| [-u, v]));
    outline.push([-half, sill]);
    outline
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
    const ORIGIN: DVec3 = DVec3::new(300.0, 25.0, -200.0);
    const CORNER: DVec3 = DVec3::new(256.0, 0.0, -256.0);

    fn shapes() -> Shapes {
        // Off the origin and above the ground, as in a tile.
        Kit::new(ORIGIN, CORNER, None).body
    }

    /// The corners of a shape, in meters from the landmark's point.
    fn local(s: &Shapes) -> Vec<DVec3> {
        let g = &s.geometry;
        g.positions
            .iter()
            .map(|p| Vec3::from(*p).as_dvec3() + CORNER - ORIGIN)
            .collect()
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
    fn doors_drawn_are_recorded_where_they_stand() {
        let mut s = shapes();
        assert!(s.doors.is_empty());
        s.doors([3.0, 0.0, -2.0], 120.0, [1.8, 2.4], [PAINT, PAINT]);
        s.doors([0.0, 4.2, 5.0], 300.0, [2.4, 2.7], [PAINT, PAINT]);
        assert_eq!(
            s.doors,
            [
                ([3.0, 0.0, -2.0], 120.0, 1.8, Door::Entrance),
                ([0.0, 4.2, 5.0], 300.0, 2.4, Door::Entrance)
            ]
        );
        s.service_door([1.0, 0.0, 6.0], 30.0, 3.6);
        assert_eq!(s.doors[2], ([1.0, 0.0, 6.0], 30.0, 3.6, Door::Service));
        s.service_doors([0.0, 0.0, 1.0], 90.0, [1.0, 2.2], [PAINT, PAINT]);
        assert_eq!(s.doors[3..], [([0.0, 0.0, 1.0], 90.0, 1.0, Door::Service)]);
    }

    #[test]
    fn the_foot_of_steps_is_recorded_on_the_ground_and_draws_nothing() {
        let mut s = shapes();
        s.steps_foot([1.0, -4.0], 210.0, 2.2);
        assert_eq!(s.doors, [([1.0, 0.0, -4.0], 210.0, 2.2, Door::Entrance)]);
        assert!(s.geometry.indices.is_empty());
    }

    #[test]
    fn a_door_drawn_by_hand_is_recorded_where_it_stands_and_draws_nothing() {
        let mut s = shapes();
        s.door_drawn([2.0, 0.6, -1.0], 30.0, 1.7);
        assert_eq!(s.doors, [([2.0, 0.6, -1.0], 30.0, 1.7, Door::Entrance)]);
        assert!(s.geometry.indices.is_empty());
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
        // Corners exactly on the lines between their neighbours.
        let straight = [
            [0.0, 0.0],
            [10.0, 0.0],
            [20.0, 0.0],
            [20.0, 10.0],
            [10.0, 10.0],
            [0.0, 10.0],
            [0.0, 5.0],
        ];
        let arch_path = arc([0.0, 0.0], 30.0, [200.0, 340.0], 7);
        let (o, roof) = ([0.0, 0.0], Finish::Roof(0));
        let shallow = Dome {
            center: o,
            radius: 15.0,
            base: 10.0,
            rise: 5.0,
        };
        let bulging = Dome {
            rise: 16.0,
            ..shallow
        };
        let globe = Dome {
            radius: 0.12,
            rise: 0.7,
            ..shallow
        };
        let tiers = [[30.0, 20.0, 40.0], [20.0, 14.0, 60.0], [8.0, 8.0, 70.0]];
        let ring_arch = band(&arch_curve(4.0, [3.0, 2.0], 12), 0.5);
        let check = |name: &str, build: &dyn Fn(&mut Shapes)| {
            let mut s = shapes();
            build(&mut s);
            closed_and_outward(name, &s);
        };
        check("extrude", &|s| s.extrude(&l, 0.0, 30.0, WINDOWS, PAINT));
        check("reversed", &|s| {
            s.extrude(&reversed, 4.0, 9.0, PAINT, PAINT)
        });
        check("straight corners", &|s| {
            s.extrude(&straight, 0.0, 6.0, PAINT, PAINT)
        });
        check("cylinder", &|s| {
            s.cylinder(o, 15.0, 0.0, 12.0, WINDOWS, PAINT)
        });
        check("ring", &|s| s.ring(o, [16.0, 17.5], 10.0, 12.0, PAINT));
        check("shallow dome", &|s| s.dome(&shallow, PAINT));
        check("bulging dome", &|s| s.dome(&bulging, PAINT));
        check("globe", &|s| s.dome(&globe, PAINT));
        check("ribs", &|s| s.ribs(&bulging, 12, [0.4, 0.3], PAINT));
        check("spire", &|s| s.cone(o, 3.0, 40.0, 20.0, 4, PAINT));
        check("cone", &|s| s.cone(o, 8.0, 10.0, 6.0, 24, PAINT));
        check("frustum", &|s| {
            s.frustum(o, [8.0, 3.0], [0.0, 6.0], 24, [PAINT, PAINT])
        });
        check("flared frustum", &|s| {
            s.frustum(o, [2.0, 5.0], [10.0, 12.0], 6, [PAINT, PAINT])
        });
        check("spire on a tower", &|s| {
            s.turned(o, &[[2.0, 18.0], [0.0, 27.0]], 8, 30.0, PAINT)
        });
        check("bell dome", &|s| {
            let bell = [[2.4, 0.0], [2.4, 6.0], [2.7, 6.0], [2.2, 7.6], [0.0, 9.3]];
            s.turned(o, &bell, 16, 0.0, PAINT)
        });
        check("top", &|s| {
            s.turned(o, &[[0.0, 3.0], [1.0, 4.0], [0.5, 5.0]], 6, 75.0, PAINT)
        });
        check("barge boards", &|s| {
            s.barge([2.0, 5.0, 1.0], 30.0, [4.0, 6.0], 0.3, PAINT)
        });
        check("flight", &|s| {
            s.flight([3.0, 1.0], 120.0, 4.0, [1.2, 0.35], 6, PAINT)
        });
        check("lancet window", &|s| {
            s.upright(
                &lancet(1.2, [1.0, 3.0], 1.3),
                [0.0, 0.0, 0.0],
                30.0,
                0.2,
                PAINT,
            )
        });
        check("gabled", &|s| {
            s.gabled([5.0, 5.0], [12.0, 8.0], 30.0, [6.0, 9.0], WINDOWS, roof)
        });
        check("gabled across", &|s| {
            s.gabled(o, [6.0, 14.0], 0.0, [5.0, 8.0], PAINT, roof)
        });
        check("hipped", &|s| {
            s.hipped(o, [20.0, 10.0], 75.0, [8.0, 11.0], PAINT, roof)
        });
        check("pyramid", &|s| {
            s.hipped(o, [10.0, 10.0], 0.0, [8.0, 11.0], PAINT, roof)
        });
        check("gable roof", &|s| {
            s.roof(o, [12.0, 8.0], 30.0, [6.0, 9.0], false, [roof, PAINT])
        });
        check("hip roof", &|s| {
            s.roof(
                o,
                [12.0, 8.0],
                30.0,
                [6.0, 9.0],
                true,
                [Finish::Tile(0xA8604E), PAINT],
            )
        });
        check("setback", &|s| s.setback(o, 20.0, &tiers, WINDOWS, PAINT));
        check("colonnade", &|s| {
            s.colonnade(&arch_path, 4.0, 0.6, [8.0, 1.0], PAINT)
        });
        check("fin", &|s| {
            s.extrude(&band(&arch_path, 0.3), 20.0, 20.25, PAINT, PAINT)
        });
        check("sloped", &|s| {
            s.sloped(&l, 0.0, [8.0, 12.0], 45.0, WINDOWS, PAINT)
        });
        check("slab", &|s| s.slab(&l, [8.0, 12.0], 200.0, 0.3, PAINT));
        check("bar", &|s| {
            s.bar([0.0, 0.0, 0.0], [3.0, 4.0, -2.0], 0.2, PAINT)
        });
        check("upright bar", &|s| {
            s.bar([1.0, 0.0, 1.0], [1.0, 5.0, 1.0], 0.3, PAINT)
        });
        check("arched window", &|s| {
            s.upright(
                &arch(2.0, [1.0, 3.0], 1.0),
                [0.0, 0.0, 0.0],
                30.0,
                0.2,
                PAINT,
            )
        });
        check("segmental arch", &|s| {
            s.upright(&ring_arch, [5.0, 2.0, 1.0], 120.0, 0.4, PAINT)
        });
        check("clock", &|s| {
            s.disc([0.0, 12.0, 4.0], 270.0, 1.2, 0.1, PAINT)
        });
        check("stucco", &|s| {
            s.extrude(&l, 0.0, 5.0, Finish::Stucco(0xC9A09A), PAINT)
        });
        let glass = Finish::Glass {
            room: Room::Lobby,
            tint: 0x5D7F99,
            floor: 4.0,
            ground: 5.0,
        };
        check("doors", &|s| {
            s.doors([2.0, 0.5, 3.0], 30.0, [2.4, 2.6], [PAINT, glass])
        });
    }

    #[test]
    fn a_turned_shape_turns_one_side_to_its_bearing() {
        let mut s = shapes();
        // Straight walls: every upright face's normal is level.
        s.turned([1.0, 2.0], &[[3.0, 0.0], [3.0, 5.0]], 8, 59.3, PAINT);
        let toward = dir(59.3);
        assert!(s
            .geometry
            .normals
            .iter()
            .any(|n| { DVec2::new(f64::from(n[0]), f64::from(n[2])).distance(toward) < 1e-4 }));
        // Its top is where the profile ends, over the center.
        let mut s = shapes();
        s.turned([1.0, 2.0], &[[3.0, 4.0], [0.0, 9.0]], 8, 59.3, PAINT);
        let p = local(&s);
        assert!(p
            .iter()
            .any(|q| q.distance(DVec3::new(1.0, 9.0, 2.0)) < 1e-3));
        assert!(p.iter().all(|q| q.y > 4.0 - 1e-3 && q.y < 9.0 + 1e-3));
    }

    #[test]
    fn a_lancet_comes_to_a_point_over_upright_sides() {
        let p = lancet(1.2, [1.0, 3.0], 1.3);
        let near = |a: [f64; 2], b: [f64; 2]| DVec2::from(a).distance(DVec2::from(b)) < 1e-9;
        let n = p.len();
        assert!(near(p[0], [0.6, 1.0]) && near(p[1], [0.6, 3.0]));
        assert!(near(p[n - 1], [-0.6, 1.0]) && near(p[n / 2], [0.0, 4.3]));
        // It narrows all the way up, and is convex, as a pane has to be.
        assert!(p[1..=n / 2]
            .windows(2)
            .all(|w| w[1][0] < w[0][0] && w[1][1] > w[0][1]));
        for k in 0..n {
            let [a, b, c] = [k, k + 1, k + 2].map(|k| DVec2::from(p[k % n]));
            assert!((b - a).perp_dot(c - b) > -1e-9, "{k}");
        }
        // A rise under half the width is a round arch's: no less.
        assert!(near(lancet(2.0, [0.0, 1.0], 0.2)[4], [0.0, 2.0]));
    }

    #[test]
    fn a_flight_climbs_from_its_foot_to_the_edge() {
        let mut s = shapes();
        s.flight([4.0, 0.0], 90.0, 6.0, [1.2, 0.3], 4, PAINT);
        let [(foot, facing, width, Door::Entrance)] = s.doors[..] else {
            panic!("{:?}", s.doors);
        };
        assert!(DVec3::from(foot).distance(DVec3::new(5.2, 0.0, 0.0)) < 1e-9);
        assert_eq!([facing, width], [90.0, 6.0]);
        // The highest anything stands `x` m along the way down.
        let p = local(&s);
        let top = |x: f64| {
            p.iter()
                .filter(|q| q.x > x)
                .map(|q| q.y)
                .fold(f64::MIN, f64::max)
        };
        for (x, y) in [(4.2, 1.2), (4.5, 0.9), (4.8, 0.6), (5.1, 0.3)] {
            assert!((top(x) - y).abs() < 1e-3, "{x}: {}", top(x));
        }
    }

    #[test]
    fn barge_boards_meet_at_the_ridge() {
        let mut s = shapes();
        s.barge([0.0, 5.0, 0.0], 180.0, [4.0, 6.0], 0.2, PAINT);
        let (lo, hi) = local(&s)
            .into_iter()
            .fold((DVec3::MAX, DVec3::MIN), |(lo, hi), p| {
                (lo.min(p), hi.max(p))
            });
        assert!(lo.distance(DVec3::new(-4.0, 5.0, 0.0)) < 0.25, "{lo}");
        assert!(hi.distance(DVec3::new(4.0, 11.0, 0.0)) < 0.25, "{hi}");
    }

    /// Glass is [`Finish::Glass`], with a room behind it: an upright face
    /// at least half a meter each way in dark, smooth, metallic paint is
    /// glass painted over, as every landmark's was.
    #[test]
    fn no_landmark_paints_its_glass() {
        for landmark in super::super::LANDMARKS {
            let mut kit = Kit::new(DVec3::ZERO, DVec3::ZERO, None);
            (landmark.build)(&mut kit);
            for g in [&kit.body, &kit.fine, &kit.signature].map(|s| &s.geometry) {
                for t in g.indices.chunks(3) {
                    let p = t.iter().map(|&k| Vec3::from(g.positions[k as usize]));
                    let [r, pattern, rough, metal] = g.colors[t[0] as usize];
                    let n = Vec3::from(g.normals[t[0] as usize]);
                    if pattern != -(Pattern::Flat as i32 as f32) || n.y.abs() > 0.3 {
                        continue;
                    }
                    let six = r.round() as u32;
                    let dark = [six >> 12, six >> 6 & 63, six & 63].iter().all(|&c| c < 40);
                    let (lo, hi) =
                        p.fold((Vec3::MAX, Vec3::MIN), |(lo, hi), q| (lo.min(q), hi.max(q)));
                    let size = hi - lo;
                    let wide = size.x.hypot(size.z) >= 0.5 && size.y >= 0.5;
                    assert!(
                        !(dark && rough <= 0.3 && metal >= 0.4 && wide),
                        "{}: glass painted {:06X} at {lo}; give it Finish::Glass",
                        landmark.name,
                        (six >> 12) << 18 | (six >> 6 & 63) << 10 | (six & 63) << 2,
                    );
                }
            }
        }
    }

    #[test]
    fn flat_roofs_face_up_over_straight_corners() {
        let mut s = shapes();
        let straight = [
            [0.0, 0.0],
            [10.0, 0.0],
            [20.0, 0.0],
            [20.0, 10.0],
            [0.0, 10.0],
        ];
        s.extrude(&straight, 0.0, 6.0, PAINT, PAINT);
        let g = &s.geometry;
        let mut roof = 0;
        for t in g.indices.chunks(3) {
            let [a, b, c] = [0, 1, 2].map(|k| Vec3::from(g.positions[t[k] as usize]));
            if [a, b, c].iter().all(|p| p.y > 30.9) {
                assert!((b - a).cross(c - a).y > 0.0, "inside out at {a} {b} {c}");
                roof += 1;
            }
        }
        assert!(roof > 0);
    }

    #[test]
    fn solids_reach_the_lowest_ground_under_them() {
        // Ground falling 8 m across a tile from west to east, below the
        // point's 25 m at its east end.
        let grid = HeightGrid {
            n: 2,
            cell: 512.0,
            heights: vec![24.0, 16.0, 24.0, 16.0],
        };
        let ground = Ground {
            grid,
            corner: CORNER,
        };
        let mut s = Kit::new(ORIGIN, CORNER, Some(ground)).body;
        s.extrude(
            &rect([0.0, 0.0], [100.0, 10.0], 90.0),
            0.0,
            10.0,
            PAINT,
            PAINT,
        );
        let low = local(&s).iter().map(|p| p.y).fold(f64::MAX, f64::min);
        let east = 24.0 - 8.0 * (350.0 - 256.0) / 512.0;
        assert!((low - (east - 25.0 - SINK)).abs() < 1e-3, "{low}");
    }

    #[test]
    fn letters_lie_on_the_face_of_the_sign() {
        let mut s = shapes();
        s.sign(
            [0.0, 0.0, 0.0],
            90.0,
            [6.0, 1.0, 0.8],
            "CITY HALL",
            0.4,
            [PAINT, PAINT],
        );
        let g = &s.geometry;
        // The panel's four walls and two caps take 24 corners; the rest is
        // lettering.
        let panel = 24;
        let letters = &local(&s)[panel..];
        assert!(letters.len() > 4 * 20, "{}", letters.len());
        for (p, n) in letters.iter().zip(&g.normals[panel..]) {
            // Facing east, just proud of the panel's east face, within it.
            assert!(Vec3::from(*n).distance(Vec3::X) < 1e-6, "{n:?}");
            assert!((p.x - 0.41).abs() < 1e-3, "{p}");
            assert!(p.z.abs() < 3.0 && p.y > 0.2 && p.y < 0.8, "{p}");
        }
    }

    #[test]
    fn letters_both_ways_read_from_either_side() {
        let mut s = shapes();
        s.letters_both([0.0, 10.0, 0.0], 0.0, "AB, C", 1.0, PAINT);
        let (g, p) = (&s.geometry, local(&s));
        let half = p.len() / 2;
        assert_eq!(p.len(), 2 * half);
        // Facing north then south; each set's first letter is on its
        // reader's left, east for one facing north, so they run opposite
        // ways along the street.
        assert!(Vec3::from(g.normals[0]).distance(Vec3::NEG_Z) < 1e-6);
        assert!(Vec3::from(g.normals[half]).distance(Vec3::Z) < 1e-6);
        assert!(p[0].x > 0.0 && p[half].x < 0.0, "{} {}", p[0], p[half]);
        // The comma has ink, below the foot of the letters.
        assert!(p.iter().any(|q| q.y < 10.0 - 0.05));
    }

    #[test]
    fn parts_too_thin_to_draw_are_noted() {
        let mut s = shapes();
        s.extrude(&rect([1.0, 2.0], [2.0, 0.04], 30.0), 0.0, 2.0, PAINT, PAINT);
        s.extrude(&rect([1.0, 2.0], [2.0, 0.1], 30.0), 0.0, 2.0, PAINT, PAINT);
        assert_eq!(s.dropped.len(), 1, "{:?}", s.dropped);
        let note = "extrude 2.00 m long, 0.040 m thin, at [1.0, 2.0]";
        assert_eq!(s.dropped[0], note);
        // A pair of doors keeps its glass.
        let mut s = shapes();
        s.doors([0.0, 0.0, 0.0], 30.0, [2.4, 2.6], [PAINT, PAINT]);
        assert!(s.dropped.is_empty(), "{:?}", s.dropped);
    }

    #[test]
    fn strokes_lie_in_their_plane_and_face_out() {
        let mut s = shapes();
        let cross = [[[-0.5, 1.0], [0.5, 1.0]], [[0.0, 0.5], [0.0, 1.5]]];
        s.strokes([2.0, 0.0, 3.0], 90.0, &cross, 0.04, PAINT);
        let (g, p) = (&s.geometry, local(&s));
        assert_eq!(g.indices.len(), 2 * 6);
        for t in g.indices.chunks(3) {
            let [a, b, c] = [0, 1, 2].map(|k| p[t[k] as usize]);
            // Wound counter-clockwise seen from the east, which they face.
            assert!((b - a).cross(c - a).x > 0.0);
        }
        for (q, n) in p.iter().zip(&g.normals) {
            assert!(Vec3::from(*n).distance(Vec3::X) < 1e-6, "{n:?}");
            assert!((q.x - 2.0).abs() < 1e-4 && (q.z - 3.0).abs() < 0.521, "{q}");
            assert!(q.y > 0.47 && q.y < 1.53, "{q}");
        }
        // v runs from -1 to 1 across each, for ink to fade by.
        let across: Vec<f32> = g.uvs.iter().map(|uv| uv[1]).collect();
        assert_eq!(across, [-1.0, -1.0, 1.0, 1.0, -1.0, -1.0, 1.0, 1.0]);
    }

    #[test]
    fn ink_keeps_both_its_colors() {
        let ink = Finish::Ink {
            rgb: 0xF2F2EE,
            under: 0x3E3A36,
            rough: 0.35,
            metal: 0.6,
        };
        let c = ink.tag(0.0).to_linear();
        assert_eq!(c.green, -(Pattern::Ink as i32 as f32));
        let paint = |rgb| Finish::Paint(rgb, 0.5, 0.0).tag(0.0).to_linear().red;
        assert_eq!((c.red, c.blue), (paint(0xF2F2EE), paint(0x3E3A36)));
        assert_eq!(c.alpha, 35.0 + 1024.0 * 60.0);
        // Letters in ink fade the same way.
        let mut s = shapes();
        s.letters([0.0, 0.0, 0.0], 0.0, "I", 1.0, ink);
        assert!(s.geometry.uvs.iter().all(|uv| uv[1].abs() == 1.0));
    }

    #[test]
    fn brick_on_a_kit_wall_runs_in_meters() {
        // The shader lays a brick 0.205 m long in u, so u must count meters
        // along the wall, not 3 m bays. A run counts whole ones, so its u
        // is its length rounded.
        let mut s = shapes();
        let outline = rect([0.0, 0.0], [12.4, 7.6], 30.0);
        s.extrude(&outline, 0.0, 1.0, Finish::Brick(0x8A4A36), PAINT);
        let (g, p) = (&s.geometry, local(&s));
        let mut runs = 0;
        for t in g.indices.chunks(3) {
            for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                let (a, b) = (a as usize, b as usize);
                let level = (p[a].y - p[b].y).abs() < 1e-6;
                if g.normals[a][1].abs() > 0.5 || !level {
                    continue;
                }
                let run = (p[a] - p[b]).length();
                let du = f64::from((g.uvs[a][0] - g.uvs[b][0]).abs());
                assert!((du - run).abs() <= 0.5 + 1e-3, "u {du} over {run} m");
                runs += 1;
            }
        }
        assert!(runs >= 4, "{runs}");
    }

    #[test]
    fn weighted_letters_are_as_heavy_as_asked() {
        // An I facing south is one upright stroke: its width across x is
        // its weight, its foot and top stay where the kit's I's are.
        let span = |weight: Option<f64>| {
            let mut s = shapes();
            match weight {
                Some(w) => s.weighted_letters([0.0, 0.0, 0.0], 180.0, "I", 2.0, w, PAINT),
                None => s.letters([0.0, 0.0, 0.0], 180.0, "I", 2.0, PAINT),
            }
            let p = local(&s);
            let x = p.iter().map(|q| q.x).fold(f64::MIN, f64::max)
                - p.iter().map(|q| q.x).fold(f64::MAX, f64::min);
            let y = p.iter().map(|q| q.y).fold(f64::MIN, f64::max)
                - p.iter().map(|q| q.y).fold(f64::MAX, f64::min);
            (x, y)
        };
        let (fine, tall) = span(None);
        assert!((fine - 2.0 * STROKE).abs() < 1e-3, "{fine}");
        let (heavy, tall_heavy) = span(Some(1.0 / 7.0));
        assert!((heavy - 2.0 / 7.0).abs() < 1e-3, "{heavy}");
        assert!((tall - 2.0).abs() < 1e-3 && (tall_heavy - 2.0).abs() < 1e-3);
    }

    #[test]
    fn fitness_rooms_have_their_own_number() {
        let room = |room| {
            let glass = Finish::Glass {
                room,
                tint: 0x5D7F99,
                floor: 4.0,
                ground: 5.0,
            };
            glass.tag(10.0).to_linear().red
        };
        assert_eq!(room(Room::Fitness), (15 * 256 + 12) as f32);
        assert_ne!(room(Room::Fitness), room(Room::Gym));
    }

    #[test]
    fn panels_keep_their_sizes_and_joints() {
        let panels = Finish::Panels {
            rgb: 0xC8C4BA,
            size: [1.5, 0.75],
            joint: 0.02,
            tone: 0.3,
        };
        let c = panels.tag(10.0).to_linear();
        assert_eq!(c.green, -(Pattern::Panels as i32 as f32));
        let ten = |x: f32| {
            let n = x.round() as u32;
            (n % 1024, n / 1024)
        };
        // Twentieths of a meter, then millimeters and hundredths.
        assert_eq!(ten(c.blue), (30, 15));
        assert_eq!(ten(c.alpha), (20, 30));
        // Walls of panels have no windows to stop at a floor.
        assert_eq!(panels.plain(), panels.tag(0.0));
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

    #[test]
    fn insets_stay_inside_whichever_way_round() {
        let square = [[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]];
        for outline in [square.to_vec(), square.iter().rev().copied().collect()] {
            let inner = inset(&outline, 1.0);
            assert!(inner.iter().all(|p| p
                .iter()
                .all(|&c| (c - 1.0).abs() < 1e-9 || (c - 9.0).abs() < 1e-9)));
            let outer = inset(&outline, -1.0);
            assert!(outer.iter().all(|p| p
                .iter()
                .all(|&c| (c + 1.0).abs() < 1e-9 || (c - 11.0).abs() < 1e-9)));
        }
    }

    #[test]
    fn bows_and_arches_meet_their_ends() {
        let (a, b) = ([0.0, 0.0], [10.0, 0.0]);
        for sagitta in [2.0, -2.0, 7.0] {
            let curve = bow(a, b, sagitta, 8);
            assert!(DVec2::from(curve[0]).distance(DVec2::from(a)) < 1e-9);
            assert!(DVec2::from(curve[8]).distance(DVec2::from(b)) < 1e-9);
            // Heading east, the right is south: the middle stands that far south.
            assert!(
                (curve[4][1] - sagitta).abs() < 1e-9,
                "{sagitta}: {:?}",
                curve[4]
            );
        }
        assert!((bearing([0.0, 0.0], [1.0, 0.0]) - 90.0).abs() < 1e-9);
        assert!((bearing([0.0, 0.0], [0.0, 1.0]).abs() - 180.0).abs() < 1e-9);
        let head = arch_curve(2.0, [3.0, 1.0], 12);
        assert!((head[6][1] - 4.0).abs() < 1e-9 && (head[0][0] + 1.0).abs() < 1e-9);
        let low = arch_curve(4.0, [3.0, 0.5], 12);
        assert!((low[6][1] - 3.5).abs() < 1e-9 && (low[12][1] - 3.0).abs() < 1e-9);
        // Round heads whose ratio rounds past one still draw.
        for width in [0.84, 2.5, 2.72, 3.3, 3.52] {
            let head = arch(width, [0.0, 2.0], width / 2.0);
            assert!(head.iter().flatten().all(|c| c.is_finite()), "{width}");
        }
    }
}
