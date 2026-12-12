//! What a building shows the street besides its walls: shop signs and
//! awnings, entrance canopies, porch hoods, cornices, chimneys and solar
//! panels. Lettering, read only up close, goes on `fine`, which shows only
//! near the camera; the rest goes with the walls.
//!
//! What stands out from a wall at the street either stays under a step's
//! height or starts [`HEADROOM`] up, out of reach of the car and the chase
//! camera; porch hoods over house doors, set back behind lawns, are the one
//! exception.

use super::buildings::{Kind, Run, FACADES};
use super::facade::{tag, Pattern, Surface};
use super::roofs::{self, Pitched};
use super::Geometry;
use crate::street_names::signs;
use bevy::{
    math::{DVec2, DVec3},
    prelude::*,
};

/// Nothing standing out from a shop or office front comes lower than this
/// above its ground floor's floor, m.
pub const HEADROOM: f64 = 3.35;
/// Each facade's bays are numbered from a multiple of this, as the walls
/// number them for the shader.
const FACADE: u32 = 100;

/// A building as its front is drawn.
pub(super) struct Front<'a> {
    /// Counter-clockwise seen from above.
    pub outline: &'a [DVec2],
    pub runs: &'a [Run],
    pub kind: Kind,
    pub hash: u32,
    /// Height of the ground floor's floor.
    pub base: f64,
    /// How tall the ground floor and the floors over it are, and the walls
    /// above `base`.
    pub ground: f64,
    pub floor: f64,
    pub top: f64,
}

impl Front<'_> {
    /// The number the facade shader picks this building's looks by.
    fn id(&self) -> u32 {
        self.kind as u32 * 256 + (self.hash & 255)
    }

    fn tag(&self, surface: Surface) -> Color {
        tag(self.kind as u32, self.hash, surface)
    }
}

/// The facade shader's random numbers, so parts line up with the doors it
/// draws.
fn pcg(x: u32) -> u32 {
    let s = x.wrapping_mul(747_796_405).wrapping_add(2_891_336_453);
    let w = ((s >> ((s >> 28) + 4)) ^ s).wrapping_mul(277_803_737);
    (w >> 22) ^ w
}

fn rnd(seed: u32) -> f64 {
    f64::from(pcg(seed) >> 8) / 16_777_216.0
}

fn rnd2(a: u32, b: u32) -> f64 {
    rnd(pcg(a) ^ b.wrapping_mul(2_654_435_761))
}

/// One bay that lies whole on one straight wall.
#[derive(Clone, Copy, Debug)]
struct Bay {
    /// The shader's facade and bay numbers.
    facade: u32,
    index: u32,
    /// Where it starts on the ground, which way the wall runs and how wide
    /// the bay is.
    start: DVec2,
    dir: DVec2,
    width: f64,
}

impl Bay {
    fn out(&self) -> DVec2 {
        DVec2::new(-self.dir.y, self.dir.x)
    }

    fn local(&self) -> u32 {
        self.index % FACADE
    }

    /// Whether `next` carries on along the same wall.
    fn meets(&self, next: &Bay) -> bool {
        next.facade == self.facade
            && next.dir.dot(self.dir) > 0.9999
            && next.start.distance(self.start + self.dir * self.width) < 0.01
    }
}

fn bays(outline: &[DVec2], runs: &[Run]) -> Vec<Bay> {
    let n = outline.len();
    let mut found = Vec::new();
    for (r, run) in runs.iter().enumerate() {
        let facade = (r % FACADES) as u32;
        let width = run.span / run.bays;
        let mut along = 0.0;
        for &k in &run.walls {
            let (p0, p1) = (outline[k], outline[(k + 1) % n]);
            let length = p0.distance(p1);
            let dir = (p1 - p0).normalize_or_zero();
            let (first, last) = (along / width, (along + length) / width);
            let mut b = (first - 1e-6).ceil();
            while b + 1.0 <= last + 1e-6 {
                found.push(Bay {
                    facade,
                    index: facade * FACADE + b as u32,
                    start: p0 + dir * (b * width - along),
                    dir,
                    width,
                });
                b += 1.0;
            }
            along += length;
        }
    }
    found
}

/// Adds what the building shows the street.
pub(super) fn build(body: &mut Geometry, fine: &mut Geometry, f: &Front, roof: Option<&Pitched>) {
    let bays = bays(f.outline, f.runs);
    match f.kind {
        Kind::Shop | Kind::Mixed => {
            shopfronts(body, fine, f, &bays);
            if f.kind == Kind::Mixed && rnd2(f.id(), 811) < 0.35 {
                balconies(body, f, &bays);
            }
        }
        Kind::Office | Kind::Tower => canopies(body, fine, f, &bays, 0.3, 2.2),
        Kind::Apartment => {
            canopies(body, fine, f, &bays, 0.15, 1.2);
            if rnd2(f.id(), 811) < 0.55 {
                balconies(body, f, &bays);
            }
        }
        Kind::Garage => parking_sign(body, fine, f, &bays),
        Kind::House => porches(body, f, &bays),
        _ => {}
    }
    match roof {
        Some(roof) if matches!(f.kind, Kind::House | Kind::Apartment) => {
            chimney(body, f, roof);
            solar(body, f, roof);
        }
        None if matches!(
            f.kind,
            Kind::Apartment | Kind::Mixed | Kind::Shop | Kind::Office
        ) =>
        {
            if rnd2(f.id(), 801) < 0.6 {
                ledge(body, f, f.top - 0.4, f.top, 0.35);
            }
            if matches!(f.kind, Kind::Mixed | Kind::Shop) && f.top > f.ground + 1.0 {
                ledge(body, f, f.ground - 0.12, f.ground + 0.08, 0.12);
            }
        }
        _ => {}
    }
}

/// Shopfronts: each shop, one or two bays wide, under an awning with its
/// name on it, a sign on the fascia, or nothing.
fn shopfronts(body: &mut Geometry, fine: &mut Geometry, f: &Front, bays: &[Bay]) {
    let id = f.id();
    // The top of the display glass, as the shader draws it.
    let head = f.ground - 1.25;
    let mut k = 0;
    while k < bays.len() {
        let b = bays[k];
        let two = k + 1 < bays.len() && b.meets(&bays[k + 1]) && rnd2(id, b.index * 7 + 5) < 0.5;
        let n = if two { 2.0 } else { 1.0 };
        k += n as usize;
        if head < 2.4 {
            continue;
        }
        let pier = 0.05 * b.width;
        let (a0, a1) = (
            b.start + b.dir * pier,
            b.start + b.dir * (n * b.width - pier),
        );
        let pick = rnd2(id, b.index * 7 + 6);
        let name = shop_name(id, b.index);
        if pick < 0.4 {
            awning(body, fine, f, (a0, a1), b.out(), head, &name, b.index);
        } else if pick < 0.6 {
            let trade = name.rsplit(' ').next().unwrap_or_default();
            blade(body, fine, f, &b, trade);
        } else if pick < 0.88 {
            let (y0, y1) = (f.base + head + 0.18, f.base + f.ground - 0.42);
            if y1 - y0 > 0.3 {
                sign(
                    body,
                    fine,
                    (a0, a1),
                    b.out(),
                    [y0, y1],
                    &name,
                    pcg(id ^ b.index),
                );
            }
        }
    }
}

/// Awning colors, as they look.
const CANVAS: [u32; 10] = [
    0x8E2A23, 0x2F5A3A, 0x22385E, 0x1E1E1E, 0x6A2333, 0x1F6164, 0xC4622D, 0xB49A6E, 0x2C5C9A,
    0xD8B13A,
];

/// Sign boards and their lettering, as they look.
const BOARDS: [(u32, u32); 8] = [
    (0xF2F0E8, 0x1E1E1E),
    (0x1E1E1E, 0xF2F0E8),
    (0x8E2A23, 0xF2F0E8),
    (0x22385E, 0xF2F0E8),
    (0x2F5A3A, 0xF0E6C8),
    (0xD8B13A, 0x1E1E1E),
    (0x6A2333, 0xF0E6C8),
    (0x3A3F44, 0xE8C45A),
];

fn paint(rgb: u32, rough: f32, metal: f32, pattern: Pattern) -> Color {
    tag(
        0,
        0,
        Surface::Paint {
            rgb,
            rough,
            metal,
            pattern,
        },
    )
}

/// An awning over a shopfront from `a0` to `a1` along its wall, sloping out
/// from above the display glass, with the shop's name across its slope.
#[allow(clippy::too_many_arguments)]
fn awning(
    body: &mut Geometry,
    fine: &mut Geometry,
    f: &Front,
    (a0, a1): (DVec2, DVec2),
    out: DVec2,
    head: f64,
    name: &str,
    seed: u32,
) {
    const DEPTH: f64 = 1.0;
    const DROP: f64 = 0.32;
    const VALANCE: f64 = 0.22;
    let r = pcg(seed ^ f.hash);
    let color = CANVAS[r as usize % CANVAS.len()];
    let pattern = if (r >> 8) % 3 == 0 {
        Pattern::Stripes
    } else {
        Pattern::Canvas
    };
    let canvas = paint(color, 0.95, 0.0, pattern);
    let wall_y = (f.base + head + 0.5).max(f.base + HEADROOM + VALANCE + DROP);
    let edge_y = wall_y - DROP;
    let at = |p: DVec2, y: f64| DVec3::new(p.x, y, p.y);
    let (w0, w1) = (a0 + out * 0.02, a1 + out * 0.02);
    let (e0, e1) = (a0 + out * DEPTH, a1 + out * DEPTH);
    let length = a0.distance(a1) as f32;
    let slope = (DEPTH.hypot(DROP)) as f32;
    let up = DVec3::Y;
    let outward = DVec3::new(out.x, 0.0, out.y);
    // uv: meters along the awning, and down it from the wall.
    let top = [
        (at(w0, wall_y), Vec2::new(0.0, 0.0)),
        (at(w1, wall_y), Vec2::new(length, 0.0)),
        (at(e1, edge_y), Vec2::new(length, slope)),
        (at(e0, edge_y), Vec2::new(0.0, slope)),
    ];
    panel(body, &top, up + outward, canvas);
    panel(body, &top, -up, canvas);
    let valance = [
        (
            at(e0, edge_y - VALANCE),
            Vec2::new(0.0, slope + VALANCE as f32),
        ),
        (
            at(e1, edge_y - VALANCE),
            Vec2::new(length, slope + VALANCE as f32),
        ),
        (at(e1, edge_y), Vec2::new(length, slope)),
        (at(e0, edge_y), Vec2::new(0.0, slope)),
    ];
    panel(body, &valance, outward, canvas);
    panel(body, &valance, -outward, canvas);
    let along = DVec3::new(a1.x - a0.x, 0.0, a1.y - a0.y).normalize_or_zero();
    for (w, e, facing) in [(w0, e0, -along), (w1, e1, along)] {
        let cheek = [
            (at(w, wall_y), Vec2::new(0.0, 0.0)),
            (at(e, edge_y), Vec2::new(DEPTH as f32, 0.0)),
            (
                at(e, edge_y - VALANCE),
                Vec2::new(DEPTH as f32, VALANCE as f32),
            ),
        ];
        panel(body, &cheek, facing, canvas);
        panel(body, &cheek, -facing, canvas);
    }
    // The name across a plain canvas's slope, lighter or darker than it.
    if pattern == Pattern::Stripes {
        return;
    }
    let light = luma(color) < 0.45;
    let ink = paint(
        if light { 0xF2F0E8 } else { 0x1E1E1E },
        0.8,
        0.0,
        Pattern::Flat,
    );
    let rise = (at(w0, wall_y) - at(e0, edge_y)).normalize();
    let normal = along.cross(rise).normalize();
    let mid = (at(e0, edge_y) + at(e1, edge_y)) / 2.0 + rise * 0.22 + normal * 0.01;
    let room = a0.distance(a1) - 0.4;
    letters(fine, mid, along, rise, name, fit(name, 0.3, room), ink);
}

/// How bright an sRGB color looks, 0 to 1.
fn luma(rgb: u32) -> f64 {
    let c = |shift: u32| f64::from(rgb >> shift & 255) / 255.0;
    0.3 * c(16) + 0.59 * c(8) + 0.11 * c(0)
}

/// A board from `a0` to `a1` along a wall between heights `y`, standing a
/// little proud of it, with `name` on it.
fn sign(
    body: &mut Geometry,
    fine: &mut Geometry,
    (a0, a1): (DVec2, DVec2),
    out: DVec2,
    [y0, y1]: [f64; 2],
    name: &str,
    seed: u32,
) {
    let inset = (a1 - a0).normalize_or_zero() * 0.15;
    let (a0, a1) = (a0 + inset, a1 - inset);
    let (board, ink) = BOARDS[seed as usize % BOARDS.len()];
    let corners = [a0, a1, a1 + out * 0.07, a0 + out * 0.07];
    roofs::block(
        body,
        &corners,
        y0,
        y1,
        paint(board, 0.6, 0.0, Pattern::Flat),
    );
    let along = DVec3::new(a1.x - a0.x, 0.0, a1.y - a0.y).normalize_or_zero();
    let height = fit(name, (y1 - y0) * 0.55, a0.distance(a1) - 0.3);
    let mid = (a0 + a1) / 2.0 + out * 0.08;
    let foot = DVec3::new(mid.x, (y0 + y1) / 2.0 - height / 2.0, mid.y);
    letters(
        fine,
        foot,
        along,
        DVec3::Y,
        name,
        height,
        paint(ink, 0.6, 0.0, Pattern::Flat),
    );
}

/// A sign standing out from the wall at the start of a bay, its name
/// running up both faces, read along the street.
fn blade(body: &mut Geometry, fine: &mut Geometry, f: &Front, b: &Bay, name: &str) {
    let (out, along) = (b.out(), b.dir * 0.05);
    let foot = b.start + b.dir * 0.25;
    let y0 = f.base + HEADROOM.max(f.ground - 1.0);
    let y1 = y0 + 1.7;
    if y1 > f.base + f.top - 0.3 {
        return;
    }
    let corners = [
        foot + out * 0.1 - along,
        foot + out * 0.9 - along,
        foot + out * 0.9 + along,
        foot + out * 0.1 + along,
    ];
    let (board, ink) = BOARDS[pcg(f.hash ^ b.index) as usize % BOARDS.len()];
    roofs::block(
        body,
        &corners,
        y0,
        y1,
        paint(board, 0.6, 0.0, Pattern::Flat),
    );
    underside(body, &corners, y0, paint(board, 0.6, 0.0, Pattern::Flat));
    let height = fit(name, 0.38, 1.4);
    let ink = paint(ink, 0.6, 0.0, Pattern::Flat);
    let middle = foot + out * 0.5;
    let out3 = DVec3::new(out.x, 0.0, out.y);
    for side in [-1.0, 1.0] {
        let face = middle + b.dir * 0.051 * side;
        let foot = DVec3::new(face.x, (y0 + y1) / 2.0, face.y) - out3 * side * height / 2.0;
        letters(fine, foot, DVec3::Y, out3 * side, name, height, ink);
    }
}

/// Balconies in front of the same bays on every floor high enough to be
/// out of reach from the street: a slab with a railing, solid or of bars.
fn balconies(body: &mut Geometry, f: &Front, bays: &[Bay]) {
    let id = f.id();
    let rail = if rnd2(id, 812) < 0.5 {
        f.tag(Surface::Trim)
    } else {
        paint(0x2B2D2F, 0.5, 0.6, Pattern::Slats)
    };
    let slab = f.tag(Surface::Trim);
    let at = |p: DVec2, y: f64| DVec3::new(p.x, y, p.y);
    for b in bays.iter().filter(|b| rnd2(id, b.local() * 13 + 7) < 0.4) {
        let out = b.out();
        let (a0, a1) = (
            b.start + b.dir * 0.15 * b.width,
            b.start + b.dir * 0.85 * b.width,
        );
        let (e0, e1) = (a0 + out * 1.2, a1 + out * 1.2);
        let mut y = f.ground;
        while y + 2.2 < f.top {
            if y - 0.2 >= HEADROOM {
                let level = f.base + y;
                let corners = [a0, a1, e1, e0];
                roofs::block(body, &corners, level - 0.2, level, slab);
                underside(body, &corners, level - 0.2, slab);
                let out3 = DVec3::new(out.x, 0.0, out.y);
                let dir3 = DVec3::new(b.dir.x, 0.0, b.dir.y);
                for (p, q, facing) in [(e0, e1, out3), (a0, e0, -dir3), (e1, a1, dir3)] {
                    let length = p.distance(q) as f32;
                    let railing = [
                        (at(p, level), Vec2::new(0.0, 0.0)),
                        (at(q, level), Vec2::new(length, 0.0)),
                        (at(q, level + 1.05), Vec2::new(length, 1.05)),
                        (at(p, level + 1.05), Vec2::new(0.0, 1.05)),
                    ];
                    panel(body, &railing, facing, rail);
                    panel(body, &railing, -facing, rail);
                }
            }
            y += f.floor;
        }
    }
}

/// Canopies over entrances: over the door the shader draws in a bay
/// nearest the middle of each facade, a slab `depth` m deep with the
/// building's number on its edge. `doors` is the share of bays with doors.
fn canopies(
    body: &mut Geometry,
    fine: &mut Geometry,
    f: &Front,
    bays: &[Bay],
    doors: f64,
    depth: f64,
) {
    let id = f.id();
    let low = f.base + HEADROOM.max(f.ground - 1.2).min(f.ground + 0.4);
    let finish = if pcg(id) % 2 == 0 {
        paint(0x2E3134, 0.4, 0.6, Pattern::Flat)
    } else {
        paint(0xDCDAD2, 0.5, 0.1, Pattern::Flat)
    };
    let ink = if pcg(id) % 2 == 0 { 0xE8E6DE } else { 0x26282A };
    let number = format!("{}", 10 + 10 * (pcg(f.hash) % 90));
    // One canopy to a facade of two bays or more, over the door nearest
    // its middle.
    let mut k = 0;
    while k < bays.len() {
        let facade = bays[k].facade;
        let row = bays[k..].iter().take_while(|b| b.facade == facade).count();
        let middle = k as f64 + (row as f64 - 1.0) / 2.0;
        let door = (k..k + row)
            .filter(|&j| rnd2(id, bays[j].index * 3 + 9) < doors)
            .min_by(|&a, &b| {
                (a as f64 - middle)
                    .abs()
                    .total_cmp(&(b as f64 - middle).abs())
            });
        k += row;
        let Some(j) = door.filter(|_| row >= 2) else {
            continue;
        };
        let b = bays[j];
        let out = b.out();
        let (a0, a1) = (
            b.start + b.dir * 0.12 * b.width,
            b.start + b.dir * 0.88 * b.width,
        );
        let corners = [a0, a1, a1 + out * depth, a0 + out * depth];
        roofs::block(body, &corners, low, low + 0.3, finish);
        underside(body, &corners, low, finish);
        let along = DVec3::new(b.dir.x, 0.0, b.dir.y);
        let mid = (a0 + a1) / 2.0 + out * (depth + 0.01);
        let foot = DVec3::new(mid.x, low + 0.05, mid.y);
        letters(
            fine,
            foot,
            along,
            DVec3::Y,
            &number,
            0.2,
            paint(ink, 0.4, 0.5, Pattern::Flat),
        );
    }
}

/// The underside of a box's lid, facing down, so a canopy shows from below.
fn underside(geometry: &mut Geometry, corners: &[DVec2; 4], y: f64, color: Color) {
    let face = corners.map(|p| (DVec3::new(p.x, y, p.y), Vec2::ZERO));
    panel(geometry, &face, DVec3::NEG_Y, color);
}

/// A parking garage's sign on its longest facade, over the first floor.
fn parking_sign(body: &mut Geometry, fine: &mut Geometry, f: &Front, bays: &[Bay]) {
    let Some(longest) =
        (0..bays.len()).max_by_key(|&k| bays.iter().filter(|b| b.facade == bays[k].facade).count())
    else {
        return;
    };
    let facade = bays[longest].facade;
    let row: Vec<&Bay> = bays.iter().filter(|b| b.facade == facade).collect();
    let Some(b) = row.get(row.len() / 2) else {
        return;
    };
    let y0 = f.base + f.ground + 0.12;
    let (a0, a1) = (b.start, b.start + b.dir * b.width.min(7.0));
    sign(body, fine, (a0, a1), b.out(), [y0, y0 + 0.8], "PARKING", 3);
}

/// A hood over each front door the shader draws, and a landing under it.
fn porches(body: &mut Geometry, f: &Front, bays: &[Bay]) {
    let id = f.id();
    let roof = f.tag(Surface::Roof);
    let trim = f.tag(Surface::Trim);
    let concrete = paint(0xB8B5AE, 0.9, 0.0, Pattern::Flat);
    for b in bays {
        let facade = b.facade;
        let door = 1 + pcg(id ^ facade) % 2;
        if b.local() != door || rnd2(id, facade * 5 + 2) >= 0.6 {
            continue;
        }
        let out = b.out();
        let mid = b.start + b.dir * 0.5 * b.width;
        let half = b.dir * 0.8;
        let (w0, w1) = (mid - half + out * 0.02, mid + half + out * 0.02);
        let (e0, e1) = (mid - half + out * 0.9, mid + half + out * 0.9);
        let at = |p: DVec2, y: f64| DVec3::new(p.x, y, p.y);
        // Under the eaves of a low house.
        let high = f.base + 2.45f64.min(f.top - 0.05);
        let low = high - 0.2;
        if high < f.base + 2.25 {
            continue;
        }
        let slope = [
            (at(w0, high), Vec2::new(0.0, 0.9)),
            (at(w1, high), Vec2::new(1.6, 0.9)),
            (at(e1, low), Vec2::new(1.6, 0.0)),
            (at(e0, low), Vec2::new(0.0, 0.0)),
        ];
        panel(body, &slope, DVec3::Y, roof);
        let under = slope.map(|(p, uv)| (p - DVec3::Y * 0.08, uv));
        panel(body, &under, DVec3::NEG_Y, trim);
        let outward = DVec3::new(out.x, 0.0, out.y);
        let along = DVec3::new(b.dir.x, 0.0, b.dir.y);
        let fascia = [
            (at(e0, low - 0.08), Vec2::ZERO),
            (at(e1, low - 0.08), Vec2::ZERO),
            (at(e1, low), Vec2::ZERO),
            (at(e0, low), Vec2::ZERO),
        ];
        panel(body, &fascia, outward, trim);
        for (w, e, facing) in [(w0, e0, -along), (w1, e1, along)] {
            let side = [
                (at(w, high - 0.08), Vec2::ZERO),
                (at(e, low - 0.08), Vec2::ZERO),
                (at(e, low), Vec2::ZERO),
                (at(w, high), Vec2::ZERO),
            ];
            panel(body, &side, facing, trim);
        }
        let step = mid + out * 0.45;
        let corners = [
            step - b.dir * 0.75 - out * 0.45,
            step + b.dir * 0.75 - out * 0.45,
            step + b.dir * 0.75 + out * 0.45,
            step - b.dir * 0.75 + out * 0.45,
        ];
        roofs::block(body, &corners, f.base - 0.4, f.base + 0.15, concrete);
    }
}

/// A band standing `out` m proud of the walls between heights `y0` and
/// `y1` above the floor: a cornice, or a ledge over the shopfronts.
fn ledge(body: &mut Geometry, f: &Front, y0: f64, y1: f64, out: f64) {
    if f.outline.len() > 48 || y0 < HEADROOM {
        return;
    }
    let (y0, y1) = (f.base + y0, f.base + y1);
    let outer = roofs::inset(f.outline, -out);
    let trim = f.tag(Surface::Trim);
    let n = f.outline.len();
    let at = |p: DVec2, y: f64| DVec3::new(p.x, y, p.y);
    for k in 0..n {
        let j = (k + 1) % n;
        let (p0, p1, q0, q1) = (f.outline[k], f.outline[j], outer[k], outer[j]);
        let d = (p1 - p0).normalize_or_zero();
        let outward = DVec3::new(-d.y, 0.0, d.x);
        let length = q0.distance(q1) as f32;
        let front = [
            (at(q0, y0), Vec2::new(0.0, 0.0)),
            (at(q1, y0), Vec2::new(length, 0.0)),
            (at(q1, y1), Vec2::new(length, (y1 - y0) as f32)),
            (at(q0, y1), Vec2::new(0.0, (y1 - y0) as f32)),
        ];
        panel(body, &front, outward, trim);
        let flat = |y: f64| [p0, p1, q1, q0].map(|p| (at(p, y), Vec2::ZERO));
        panel(body, &flat(y0), DVec3::NEG_Y, trim);
        panel(body, &flat(y1), DVec3::Y, trim);
    }
}

/// A chimney near one end of the ridge, on some roofs.
fn chimney(body: &mut Geometry, f: &Front, roof: &Pitched) {
    let r = |bits: u32| f64::from((f.hash.rotate_left(bits) >> 24) & 255) / 255.0;
    let frame = &roof.frame;
    if r(3) > 0.45 || frame.half_length < 2.5 {
        return;
    }
    let end = if r(9) < 0.5 { -1.0 } else { 1.0 };
    let side = if r(14) < 0.5 { -1.0 } else { 1.0 };
    let center = DVec2::new(
        end * (frame.half_length - 1.1),
        side * frame.half_width * 0.3,
    );
    let half = DVec2::new(0.38, 0.28);
    let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(a, b)| {
        let l = center + DVec2::new(a * half.x, b * half.y);
        frame.center + frame.along * l.x + frame.along.perp() * l.y
    });
    let ridge = roof.eave + roof.slope * frame.half_width;
    let low = corners
        .iter()
        .map(|&p| roof.height(p))
        .fold(f64::MAX, f64::min);
    let color = if r(20) < 0.6 {
        paint(0x8A4A36, 0.85, 0.0, Pattern::Brick)
    } else {
        paint(0xB8B2A8, 0.9, 0.0, Pattern::Stucco)
    };
    roofs::block(body, &corners, low - 0.3, ridge + 0.6, color);
}

/// Solar panels on the slope that faces the sun most, on some roofs.
fn solar(body: &mut Geometry, f: &Front, roof: &Pitched) {
    let r = |bits: u32| f64::from((f.hash.rotate_left(bits) >> 24) & 255) / 255.0;
    let frame = &roof.frame;
    if r(26) > 0.18 || frame.half_width < 2.5 {
        return;
    }
    // The slope whose downhill side faces south (+z) more.
    let across = frame.along.perp();
    let side = if across.y > 0.0 { 1.0 } else { -1.0 };
    let reach = if roof.hipped {
        (frame.half_length - frame.half_width * 0.8).min(frame.half_length * 0.6)
    } else {
        frame.half_length * 0.6
    } - 0.3;
    if reach < 1.0 {
        return;
    }
    let (inner, outer) = (frame.half_width * 0.2, frame.half_width * 0.8);
    let rise = (1.0 + roof.slope * roof.slope).sqrt();
    let corners = [
        (-reach, inner),
        (reach, inner),
        (reach, outer),
        (-reach, outer),
    ]
    .map(|(x, y)| {
        let p = frame.center + frame.along * x + across * (side * y);
        let uv = Vec2::new((x + reach) as f32, ((outer - y) * rise) as f32);
        (DVec3::new(p.x, roof.height(p) + 0.12, p.y), uv)
    });
    panel(
        body,
        &corners,
        DVec3::Y,
        paint(0x101828, 0.2, 0.3, Pattern::Solar),
    );
}

/// A flat polygon facing `facing`, its corners with their uv.
fn panel(geometry: &mut Geometry, corners: &[(DVec3, Vec2)], facing: DVec3, color: Color) {
    let mut normal = DVec3::ZERO;
    for (k, &(p, _)) in corners.iter().enumerate() {
        normal += p.cross(corners[(k + 1) % corners.len()].0);
    }
    if normal.length() < 1e-9 {
        return;
    }
    let normal = normal.normalize();
    let flip = normal.dot(facing) < 0.0;
    let shown = if flip { -normal } else { normal };
    let first = geometry.vertex_count();
    for &(p, uv) in corners {
        geometry.vertex(p, shown.as_vec3(), uv, color);
    }
    for k in 1..corners.len() as u32 - 1 {
        if flip {
            geometry.triangle(first, first + k + 1, first + k);
        } else {
            geometry.triangle(first, first + k, first + k + 1);
        }
    }
}

/// The letter height for `text` to fit `room` m, at most `height`.
fn fit(text: &str, height: f64, room: f64) -> f64 {
    let width: f64 = text.chars().map(|c| f64::from(signs::advance(c))).sum();
    height.min(room / width.max(0.1))
}

/// Letters in the street signs' capitals, `height` m tall, standing on
/// `foot`, the middle of their baseline, reading along `right` with `up`
/// their way up. Too small to read, they are left out.
fn letters(
    geometry: &mut Geometry,
    foot: DVec3,
    right: DVec3,
    up: DVec3,
    text: &str,
    height: f64,
    color: Color,
) {
    const STROKE: f64 = 0.14;
    if height < 0.12 {
        return;
    }
    let normal = right.cross(up).normalize().as_vec3();
    let total: f64 = text
        .chars()
        .map(|c| f64::from(signs::advance(c)))
        .sum::<f64>()
        * height;
    let mut u = -total / 2.0;
    let half = STROKE * height / 2.0;
    for c in text.chars() {
        let advance = f64::from(signs::advance(c));
        let (width, lines) = signs::strokes(c);
        let left = u + (advance - f64::from(width)) / 2.0 * height;
        for line in &lines {
            let points: Vec<DVec2> = gentle(line)
                .iter()
                .map(|p| {
                    let v = STROKE / 2.0 + f64::from(p.y) * (1.0 - STROKE);
                    DVec2::new(left + f64::from(p.x) * height, v * height)
                })
                .collect();
            for w in points.windows(2) {
                let d = (w[1] - w[0]).normalize_or(DVec2::X) * half;
                let n = d.perp();
                let corners = [w[0] - d - n, w[1] + d - n, w[1] + d + n, w[0] - d + n];
                let quad = corners.map(|q| {
                    geometry.vertex(foot + right * q.x + up * q.y, normal, Vec2::ZERO, color)
                });
                geometry.quad(quad);
            }
        }
        u += advance * height;
    }
}

/// A stroke with every other point of its curves left out: they come in
/// 15° steps, and at a sign's size 30° reads as well for half the
/// triangles. Corners stay.
fn gentle(line: &[Vec2]) -> Vec<Vec2> {
    let mut kept: Vec<Vec2> = Vec::with_capacity(line.len());
    let mut dropped = true;
    for (k, &p) in line.iter().enumerate() {
        let turn = match (kept.last(), line.get(k + 1)) {
            (Some(&a), Some(&c)) => (p - a).angle_to(c - p).abs(),
            _ => f32::MAX,
        };
        dropped = !dropped && turn < 20f32.to_radians();
        if !dropped {
            kept.push(p);
        }
    }
    kept
}

/// Made-up names for shops: a word and a trade, a family's name and a
/// trade, or a trade alone.
fn shop_name(id: u32, bay: u32) -> String {
    const WORDS: &str = "ALMA,DELMAR,LUNA,ROSA,MARLO,SUNRISE,BLUE OAK,CASA,VIVA,MISSION,CEDAR,\
        LOTUS,MAPLE,PALM,AURORA,COPPER,OLD TOWN,FIRST ST,CORNER,GUADALUPE,SANTA RITA,\
        NORTH STAR,HILLTOP,TWO RIVERS";
    const FAMILIES: &str = "TRAN,GARCIA,PATEL,KIM,LOPEZ,CHEN,SILVA,ROSSI,NGUYEN,REYES,OKAFOR,ADLER";
    const TRADES: &str = "CAFE,BAKERY,TAQUERIA,PHO,NAILS,CLEANERS,BOOKS,MARKET,DELI,PIZZA,SUSHI,\
        RAMEN,TEA HOUSE,FLORIST,TAILOR,BARBER,SALON,DENTAL,OPTICAL,PHARMACY,LIQUORS,HARDWARE,\
        INSURANCE,REALTY,TAX SERVICE,THRIFT,JEWELRY,PRINT SHOP,DONUTS,TACOS,NOODLES,BBQ,\
        WINE BAR,TATTOO,YOGA,CYCLES,LAUNDRY,SHOES,GIFTS,MUSIC";
    let pick = |list: &'static str, r: u32| {
        let n = list.split(',').count();
        list.split(',')
            .nth(r as usize % n)
            .unwrap_or_default()
            .trim()
    };
    let r = pcg(id.wrapping_mul(31) ^ bay.wrapping_mul(977));
    let trade = pick(TRADES, r >> 4);
    match r % 5 {
        0 | 1 => format!("{} {trade}", pick(WORDS, r >> 12)),
        2 => format!("{}'S {trade}", pick(FAMILIES, r >> 12)),
        3 => format!("{} {trade}", pick(FAMILIES, r >> 12)),
        _ => trade.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn random_numbers_match_the_shader() {
        // Worked out by hand from the shader's pcg.
        let s = 1u32.wrapping_mul(747_796_405).wrapping_add(2_891_336_453);
        let w = ((s >> ((s >> 28) + 4)) ^ s).wrapping_mul(277_803_737);
        assert_eq!(pcg(1), (w >> 22) ^ w);
        assert!((0.0..1.0).contains(&rnd2(5, 7)));
    }

    #[test]
    fn bays_lie_on_their_walls() {
        // A 20 by 8 rectangle, counter-clockwise seen from above.
        let outline =
            [(0.0, 0.0), (0.0, 8.0), (20.0, 8.0), (20.0, 0.0)].map(|(x, z)| DVec2::new(x, z));
        let runs: Vec<Run> = (0..4)
            .map(|k| {
                let span = outline[k].distance(outline[(k + 1) % 4]);
                Run {
                    walls: vec![k],
                    span,
                    bays: (span / 4.0).round(),
                }
            })
            .collect();
        let found = bays(&outline, &runs);
        assert_eq!(found.len(), 2 + 5 + 2 + 5);
        for b in &found {
            let end = b.start + b.dir * b.width;
            assert!(roofs::inside(
                &outline,
                (b.start + end) / 2.0 - b.out() * 0.1
            ));
            assert!(!roofs::inside(
                &outline,
                (b.start + end) / 2.0 + b.out() * 0.1
            ));
        }
        assert_eq!(found[3].index, 100 + 1);
    }

    #[test]
    fn names_fit_their_signs() {
        for bay in 0..200 {
            let name = shop_name(7, bay);
            assert!(
                name.chars()
                    .all(|c| "ABCDEFGHIJKLMNOPQRSTUVWXYZ' ".contains(c)),
                "{name}"
            );
            let width: f64 = name.chars().map(|c| f64::from(signs::advance(c))).sum();
            assert!(fit(&name, 0.4, 3.0) * width <= 3.0 + 1e-9, "{name}");
        }
    }

    #[test]
    fn curves_lose_every_other_point_and_corners_none() {
        let arc: Vec<Vec2> = (0..=12)
            .map(|k| Vec2::from_angle((k as f32 * 15.0).to_radians()))
            .collect();
        assert_eq!(gentle(&arc).len(), 7);
        let m = [(0.0, 0.0), (0.0, 1.0), (0.5, 0.4), (1.0, 1.0), (1.0, 0.0)].map(Vec2::from);
        assert_eq!(gentle(&m), m.to_vec());
    }

    #[test]
    fn panels_face_the_way_asked() {
        let mut g = Geometry::new(DVec3::ZERO);
        let square = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]
            .map(|(x, z)| (DVec3::new(x, 2.0, z), Vec2::ZERO));
        panel(&mut g, &square, DVec3::NEG_Y, Color::WHITE);
        let [a, b, c] = [0, 1, 2].map(|k| Vec3::from(g.positions[g.indices[k] as usize]));
        assert!((b - a).cross(c - a).y < 0.0);
        assert!(g.normals.iter().all(|n| n[1] < 0.0));
    }
}
