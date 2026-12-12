//! Generic car bodies built in code, one set of meshes per body style. A
//! body is lofted: sections across it at stations along it are joined into
//! a skin, shaded smooth within a panel and sharp at its creases. The lower
//! body runs from the sill up the door to a character line and over the
//! shoulder to the hood, the trunk or the bed. The wheel arches are cut,
//! lined and lipped, and the wheels stand in them on rounded tires. The
//! cabin holds the glass on the deck; lamps and plates, which are blank,
//! mark the ends, and there are no badges. Wheels are drawn on their own so
//! they can turn. Meshes are in the car's frame: x right, y up from the
//! ground, z back, with the middle of the box at z = 0.

use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use pitstop_traffic::Kind;
use std::collections::HashMap;
use std::f32::consts::{PI, TAU};

/// The parts of a body that take different materials: glass and bright trim
/// (`Gloss`) and black trim, plates and wheels (`Matte`) are colored by
/// vertex, and the lamps are lit apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Part {
    Paint,
    Gloss,
    Matte,
    Head,
    Tail,
    Left,
    Right,
}

pub const PARTS: [Part; 7] = [
    Part::Paint,
    Part::Gloss,
    Part::Matte,
    Part::Head,
    Part::Tail,
    Part::Left,
    Part::Right,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    Sedan,
    Hatchback,
    Suv,
    Pickup,
    Van,
}

pub const STYLES: [Style; 5] = [
    Style::Sedan,
    Style::Hatchback,
    Style::Suv,
    Style::Pickup,
    Style::Van,
];

impl Style {
    pub fn of(kind: Kind) -> Self {
        match kind {
            Kind::Sedan => Style::Sedan,
            Kind::Hatchback => Style::Hatchback,
            Kind::Suv => Style::Suv,
            Kind::Pickup => Style::Pickup,
            Kind::Van => Style::Van,
        }
    }

    /// Where the cabin starts and ends, back from the front of the box, and
    /// the top of its roof above the ground, m.
    pub fn cabin(self) -> [f32; 3] {
        let roof = self.shape().roof;
        let top = roof
            .iter()
            .skip(1)
            .step_by(2)
            .fold(0.0, |t: f32, &h| t.max(h));
        [roof[0], roof[roof.len() - 2], top]
    }

    fn shape(self) -> &'static Shape {
        match self {
            Style::Sedan => &SEDAN,
            Style::Hatchback => &HATCHBACK,
            Style::Suv => &SUV,
            Style::Pickup => &PICKUP,
            Style::Van => &VAN,
        }
    }
}

/// Scrambles an id, for choices that should look random but stay put.
pub fn mix(id: u32) -> u32 {
    let x = id.wrapping_mul(0x9E37_79B1);
    x ^ (x >> 15)
}

/// Paints by how many in a hundred cars on a street wear each, sRGB: white,
/// black, the greys and silver are most of them, then blues and reds, a few
/// browns and greens, and a rare bright one.
pub const PAINTS: [(u32, [f32; 3]); 16] = [
    (17, [0.86, 0.86, 0.85]),
    (6, [0.76, 0.75, 0.71]),
    (19, [0.022, 0.022, 0.026]),
    (10, [0.15, 0.16, 0.17]),
    (8, [0.33, 0.34, 0.36]),
    (10, [0.58, 0.59, 0.61]),
    (6, [0.035, 0.06, 0.16]),
    (3, [0.11, 0.24, 0.47]),
    (2, [0.27, 0.47, 0.57]),
    (7, [0.5, 0.035, 0.04]),
    (3, [0.24, 0.025, 0.04]),
    (3, [0.55, 0.49, 0.39]),
    (2, [0.23, 0.15, 0.09]),
    (2, [0.06, 0.15, 0.1]),
    (1, [0.86, 0.64, 0.06]),
    (1, [0.78, 0.28, 0.05]),
];

/// The paint for a roll below 100, by how common each is; most vans are
/// white, the first paint, and the rest wear what cars do.
pub fn paint(style: Style, roll: u32) -> usize {
    let mut pick = match style {
        Style::Van if roll < 60 => return 0,
        Style::Van => (roll - 60) * 100 / 40,
        _ => roll,
    };
    for (k, p) in PAINTS.iter().enumerate() {
        if pick < p.0 {
            return k;
        }
        pick -= p.0;
    }
    0
}

/// Paint `k` under the finish every car's paint takes: a low base coat and
/// a thin clear one that catches the sky.
pub fn paint_material(k: usize) -> StandardMaterial {
    let [r, g, b] = PAINTS[k].1;
    let mut paint = StandardMaterial {
        base_color: Color::srgb(r, g, b),
        ..default()
    };
    crate::car::paint::finish(&mut paint);
    paint
}

/// The glass, mirrors and bright trim of every body, colored by vertex. The
/// sky is all the renderer gives it to reflect, so a lower reflectance and a
/// little roughness keep tinted glass dark with a sheen of sky rather than
/// pale all over.
pub fn gloss_material() -> StandardMaterial {
    StandardMaterial {
        perceptual_roughness: 0.15,
        reflectance: 0.3,
        ..default()
    }
}

/// Black trim, liners, plates and wheels, colored by vertex.
pub fn matte_material() -> StandardMaterial {
    StandardMaterial {
        perceptual_roughness: 0.6,
        reflectance: 0.3,
        ..default()
    }
}

/// How a body is trimmed.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Trim {
    /// Painted all over.
    Car,
    /// Black cladding on the sills and round the arches.
    Suv,
    /// Black round the arches.
    Truck,
    Van,
}

/// A body's outline. Distances run back from the front of the box, in meters.
struct Shape {
    kind: Kind,
    wheel: f32,
    axles: [f32; 2],
    /// Height of the sills.
    clearance: f32,
    /// The radius the corners are rounded to in plan.
    corner: f32,
    /// The top of the lower body, hood to trunk or bed, as pairs of distance
    /// and height.
    deck: &'static [f32],
    /// The top of the cabin, the same way; a height of 0 sits on the deck.
    roof: &'static [f32],
    /// The roof's half-width as a share of the body's.
    roof_width: f32,
    /// The middle of each black pillar between side windows.
    pillars: &'static [f32],
    /// Where the side glass starts and ends.
    glass: [f32; 2],
    /// How far above the deck the rear window stops.
    backlight: f32,
    /// The open bed of a pickup.
    bed: Option<(f32, f32)>,
    /// Tail lamp: inset from the side, middle height, width and height.
    tail: [f32; 4],
    trim: Trim,
}

const SEDAN: Shape = Shape {
    kind: Kind::Sedan,
    wheel: 0.32,
    axles: [0.95, 3.75],
    clearance: 0.2,
    corner: 0.38,
    deck: &[
        0.0, 0.66, 0.15, 0.76, 0.7, 0.84, 1.6, 0.92, 3.9, 0.97, 4.5, 0.99, 4.64, 0.95, 4.7, 0.86,
    ],
    roof: &[
        1.6, 0.0, 2.3, 1.38, 2.5, 1.43, 3.1, 1.43, 3.3, 1.39, 4.0, 0.0,
    ],
    roof_width: 0.74,
    pillars: &[2.8],
    glass: [1.72, 3.42],
    backlight: 0.0,
    bed: None,
    tail: [0.05, 0.77, 0.36, 0.14],
    trim: Trim::Car,
};

const HATCHBACK: Shape = Shape {
    kind: Kind::Hatchback,
    wheel: 0.31,
    axles: [0.82, 3.42],
    clearance: 0.19,
    corner: 0.36,
    deck: &[
        0.0, 0.64, 0.14, 0.74, 0.64, 0.83, 1.33, 0.91, 4.07, 0.98, 4.23, 0.96, 4.3, 0.9,
    ],
    roof: &[
        1.33, 0.0, 2.01, 1.42, 2.2, 1.47, 3.52, 1.46, 3.7, 1.4, 4.2, 0.0,
    ],
    roof_width: 0.75,
    pillars: &[2.7],
    glass: [1.45, 3.62],
    backlight: 0.12,
    bed: None,
    tail: [0.04, 0.8, 0.28, 0.14],
    trim: Trim::Car,
};

const SUV: Shape = Shape {
    kind: Kind::Suv,
    wheel: 0.37,
    axles: [1.0, 3.85],
    clearance: 0.3,
    corner: 0.32,
    deck: &[
        0.0, 0.82, 0.15, 0.94, 0.7, 1.02, 1.5, 1.08, 4.7, 1.12, 4.84, 1.08, 4.9, 1.02,
    ],
    roof: &[
        1.5, 0.0, 2.15, 1.66, 2.35, 1.71, 4.4, 1.71, 4.6, 1.66, 4.82, 0.0,
    ],
    roof_width: 0.8,
    pillars: &[2.95, 3.85],
    glass: [1.62, 4.45],
    backlight: 0.14,
    bed: None,
    tail: [0.05, 0.88, 0.2, 0.24],
    trim: Trim::Suv,
};

const PICKUP: Shape = Shape {
    kind: Kind::Pickup,
    wheel: 0.39,
    axles: [1.0, 4.45],
    clearance: 0.33,
    corner: 0.25,
    deck: &[
        0.0, 0.92, 0.15, 1.04, 0.7, 1.12, 1.55, 1.16, 5.5, 1.16, 5.6, 1.1,
    ],
    roof: &[
        1.55, 0.0, 2.2, 1.84, 2.38, 1.88, 3.3, 1.88, 3.42, 1.83, 3.46, 0.0,
    ],
    roof_width: 0.78,
    pillars: &[2.82],
    glass: [1.68, 3.32],
    backlight: 0.3,
    bed: Some((3.5, 5.52)),
    tail: [0.04, 0.9, 0.14, 0.34],
    trim: Trim::Truck,
};

const VAN: Shape = Shape {
    kind: Kind::Van,
    wheel: 0.35,
    axles: [1.0, 4.35],
    clearance: 0.3,
    corner: 0.25,
    deck: &[
        0.0, 0.86, 0.15, 0.98, 0.5, 1.08, 0.9, 1.13, 5.12, 1.15, 5.2, 1.12,
    ],
    roof: &[
        0.9, 0.0, 1.5, 1.85, 1.7, 1.98, 5.0, 1.98, 5.12, 1.94, 5.16, 0.0,
    ],
    roof_width: 0.86,
    pillars: &[],
    glass: [0.98, 2.3],
    backlight: 0.38,
    bed: None,
    tail: [0.04, 0.8, 0.14, 0.4],
    trim: Trim::Van,
};

/// Height along a profile, straight between its points.
fn along(profile: &[(f32, f32)], s: f32) -> f32 {
    let k = profile.partition_point(|p| p.0 <= s);
    match (k.checked_sub(1).map(|i| profile[i]), profile.get(k)) {
        (Some(a), Some(b)) => a.1 + (b.1 - a.1) * (s - a.0) / (b.0 - a.0),
        (Some(a), None) => a.1,
        (None, Some(b)) => b.1,
        (None, None) => 0.0,
    }
}

/// Stations sorted, within `from..=to`, and none closer than 4 mm.
fn tidy(mut stations: Vec<f32>, from: f32, to: f32) -> Vec<f32> {
    stations.retain(|s| (from..=to).contains(s));
    stations.sort_by(f32::total_cmp);
    stations.dedup_by(|a, b| (*a - *b).abs() < 0.004);
    stations
}

/// What a face is drawn in: its part, and its color, sRGB, which multiplies
/// the part's material.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Skin(Part, [f32; 3]);

const BODY: Skin = Skin(Part::Paint, [1.0, 1.0, 1.0]);
const GLASS: Skin = Skin(Part::Gloss, [0.03, 0.035, 0.04]);
const BLACK: Skin = Skin(Part::Matte, [0.035, 0.035, 0.035]);
/// Liners, wells and the gaps between spokes.
const DARK: Skin = Skin(Part::Matte, [0.01, 0.01, 0.01]);
const PLATE: Skin = Skin(Part::Matte, [0.8, 0.8, 0.76]);
const TIRE: Skin = Skin(Part::Matte, [0.045, 0.045, 0.045]);
const SIDEWALL: Skin = Skin(Part::Matte, [0.07, 0.07, 0.07]);
const RIM: Skin = Skin(Part::Matte, [0.6, 0.61, 0.62]);
const HUB: Skin = Skin(Part::Matte, [0.28, 0.28, 0.29]);
const HEAD: Skin = Skin(Part::Head, [0.72, 0.72, 0.7]);
const TAIL: Skin = Skin(Part::Tail, [0.3, 0.02, 0.02]);
const LEFT: Skin = Skin(Part::Left, [0.48, 0.2, 0.02]);
const RIGHT: Skin = Skin(Part::Right, [0.48, 0.2, 0.02]);

/// sRGB to the linear values vertex colors are given in.
fn linear(rgb: [f32; 3]) -> [f32; 4] {
    Color::srgb(rgb[0], rgb[1], rgb[2])
        .to_linear()
        .to_f32_array()
}

/// Triangles for one part, each corner with its normal and color.
#[derive(Clone, Default)]
struct Builder {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
    indices: Vec<u32>,
}

impl Builder {
    fn corner(&mut self, p: Vec3, n: Vec3, color: [f32; 4]) {
        self.positions.push(p.to_array());
        self.normals.push(n.to_array());
        self.colors.push(color);
    }

    fn into_mesh(self) -> Option<Mesh> {
        (!self.indices.is_empty()).then(|| {
            Mesh::new(
                PrimitiveTopology::TriangleList,
                RenderAssetUsages::default(),
            )
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
            .with_inserted_indices(Indices::U32(self.indices))
        })
    }
}

/// A body's triangles, by part.
#[derive(Default)]
struct Body([Builder; 7]);

impl Body {
    /// A quad, its corners counterclockwise seen from outside, each with
    /// its normal.
    fn quad(&mut self, skin: Skin, pts: [Vec3; 4], normals: [Vec3; 4]) {
        let b = &mut self.0[skin.0 as usize];
        let base = b.positions.len() as u32;
        for (p, n) in pts.into_iter().zip(normals) {
            b.corner(p, n, linear(skin.1));
        }
        b.indices
            .extend([base, base + 1, base + 2, base, base + 2, base + 3]);
    }

    /// A flat convex polygon, its corners in order, turned to face `out`.
    fn face(&mut self, skin: Skin, pts: &[Vec3], out: Vec3) {
        let n: Vec3 = (0..pts.len())
            .map(|i| pts[i].cross(pts[(i + 1) % pts.len()]))
            .sum();
        if n.length_squared() < 1e-10 {
            return;
        }
        let flip = n.dot(out) < 0.0;
        let normal = if flip { -n } else { n }.normalize();
        let b = &mut self.0[skin.0 as usize];
        let base = b.positions.len() as u32;
        for &p in pts {
            b.corner(p, normal, linear(skin.1));
        }
        for k in 1..pts.len() as u32 - 1 {
            let (b1, c) = if flip { (k + 1, k) } else { (k, k + 1) };
            b.indices.extend([base, base + b1, base + c]);
        }
    }

    /// A surface through rows of points, each row's in the same order, that
    /// faces away from `inside`. Each quad takes the skin `skin(row,
    /// segment)` gives, and is shaded smooth into its neighbours of the same
    /// skin but across the points `creases` names; `closed` joins the last
    /// row, which repeats the first, to the first.
    fn surface(
        &mut self,
        rows: &[Vec<Vec3>],
        creases: &[usize],
        closed: bool,
        inside: Vec3,
        skin: impl Fn(usize, usize) -> Skin,
    ) {
        let last = rows.len() - 1;
        let group = |k: usize| creases.iter().filter(|&&c| c <= k).count();
        let key = |j: usize, p: usize, k: usize, s: Skin| {
            let j = if closed && j == last { 0 } else { j };
            (j, p, group(k), s.0, s.1.map(f32::to_bits))
        };
        let mut quads = Vec::new();
        let mut facing = 0.0;
        for i in 0..last {
            for k in 0..rows[i].len() - 1 {
                let (a0, a1) = (rows[i][k], rows[i][k + 1]);
                let (c0, c1) = (rows[i + 1][k], rows[i + 1][k + 1]);
                let normal = (c1 - a0).cross(a1 - c0);
                if normal.length_squared() < 1e-12 {
                    continue;
                }
                facing += normal.dot((a0 + a1 + c0 + c1) / 4.0 - inside);
                quads.push((i, k, skin(i, k), normal));
            }
        }
        let mut sums: HashMap<_, Vec3> = HashMap::new();
        for &(i, k, s, normal) in &quads {
            for (j, p) in [(i, k), (i + 1, k), (i + 1, k + 1), (i, k + 1)] {
                *sums.entry(key(j, p, k, s)).or_default() += normal;
            }
        }
        // The rows may run either way round; the surface faces out.
        let sign = if facing < 0.0 { -1.0 } else { 1.0 };
        for (i, k, s, _) in quads {
            let mut corners = [(i, k), (i + 1, k), (i + 1, k + 1), (i, k + 1)];
            if sign < 0.0 {
                corners.reverse();
            }
            let pts = corners.map(|(j, p)| rows[j][p]);
            let normals = corners.map(|(j, p)| sign * sums[&key(j, p, k, s)].normalize_or_zero());
            self.quad(s, pts, normals);
        }
    }
}

/// Builds a body's skin, arches, cabin, lamps and trim.
fn build(style: Style) -> Body {
    let shape = style.shape();
    let (length, width) = shape.kind.size();
    let mut body = Body::default();
    let side_x = width / 2.0;
    // The ends are drawn back toward the middle at their sides, 10 cm at
    // most, so the nose and tail bow out in plan.
    let at = |x: f32, y: f32, s: f32| {
        let e = s.min(length - s).max(0.0);
        let back = 0.1 * (x / side_x).powi(2) * (1.0 - e / 0.6).max(0.0).powi(2);
        let z = s - length / 2.0;
        Vec3::new(x, y, if s < length / 2.0 { z + back } else { z - back })
    };
    // The corners are rounded in plan, a quarter circle each.
    let half = |s: f32| {
        let (round, e) = (shape.corner, s.min(length - s).clamp(0.0, shape.corner));
        side_x - round + (round * round - (round - e) * (round - e)).sqrt()
    };
    let (r, arch) = (shape.wheel, shape.wheel + 0.07);
    let bottom = |s: f32| {
        let over = shape.axles.iter().map(|&a| {
            let d = (s - a).abs();
            if d < arch {
                r + (arch * arch - d * d).sqrt()
            } else {
                0.0
            }
        });
        over.fold(shape.clearance, f32::max)
    };
    let pairs = |p: &[f32]| p.chunks(2).map(|c| (c[0], c[1])).collect::<Vec<_>>();
    let deck = pairs(shape.deck);
    let roof: Vec<(f32, f32)> = pairs(shape.roof)
        .into_iter()
        .map(|(s, h)| (s, if h > 0.0 { h } else { along(&deck, s) }))
        .collect();
    let (cabin_from, cabin_to) = (roof[0].0, roof[roof.len() - 1].0);
    let rugged = matches!(shape.trim, Trim::Suv | Trim::Truck);
    let in_bed = |s: f32| shape.bed.is_some_and(|(a, b)| a <= s && s <= b);

    // The lower body's left side, (x, y) from the sill's foot tucked under
    // it, out up the door to the shoulder line, where it is widest, and in
    // over the shoulder to the deck's edge.
    let side = |s: f32| {
        let (w, top, low) = (half(s), along(&deck, s), bottom(s));
        let up = |f: f32| (shape.clearance + f * (top - shape.clearance)).max(low);
        vec![
            (0.9 * w, low),
            (0.945 * w, (shape.clearance + 0.07).max(low)),
            (0.975 * w, up(0.35)),
            (w, up(0.72)),
            (0.975 * w, (top - 0.04).max(low)),
            (0.91 * w, top),
        ]
    };
    // How far out the skin is at height `y`, `s` along.
    let skin_x = |s: f32, y: f32| {
        let pts = side(s);
        let k = pts.partition_point(|p| p.1 < y).clamp(1, pts.len() - 1);
        let (a, b) = (pts[k - 1], pts[k]);
        if b.1 - a.1 < 1e-4 {
            b.0
        } else {
            a.0 + (b.0 - a.0) * ((y - a.1) / (b.1 - a.1)).clamp(0.0, 1.0)
        }
    };
    // Between the deck's edges: a crowned hood and trunk, or a pickup's bed.
    let between = |s: f32| {
        let (w, top) = (half(s), along(&deck, s));
        match shape.bed {
            Some(_) if in_bed(s) => vec![
                (0.91 * w - 0.05, top),
                (0.84 * w, top - 0.45),
                (0.0, top - 0.45),
            ],
            Some(_) => vec![
                (0.91 * w - 0.05, top + 0.004),
                (0.84 * w, top + 0.008),
                (0.0, top + 0.02),
            ],
            None => vec![(0.0, top + 0.025)],
        }
    };
    // A section from its left half, foot to middle, mirrored.
    let ring = |s: f32, left: Vec<(f32, f32)>| {
        let n = left.len();
        left.iter()
            .map(|&(x, y)| at(-x, y, s))
            .chain(left[..n - 1].iter().rev().map(|&(x, y)| at(x, y, s)))
            .collect::<Vec<_>>()
    };

    // Stations only where the body changes: round the ends, at the deck's
    // points and round the arches. Shaded smooth, a panel needs no more.
    let mut stations = vec![0.0, length];
    let ends = [0.06, 0.2, 0.45, 1.0].map(|f| f * shape.corner);
    stations.extend(ends.iter().flat_map(|&e| [e, length - e]));
    stations.extend(deck.iter().map(|p| p.0));
    for &a in &shape.axles {
        stations.extend((1..8).map(|k| a - arch * (PI * k as f32 / 8.0).cos()));
        // Upright below the axle's height at either end.
        for d in [-1.0, 1.0] {
            stations.extend([a + d * (arch - 0.002), a + d * (arch + 0.002)]);
        }
    }
    if let Some((a, b)) = shape.bed {
        stations.extend([a - 0.005, a + 0.005, b - 0.005, b + 0.005]);
    }
    let stations = tidy(stations, 0.0, length);
    let rows: Vec<Vec<Vec3>> = stations
        .iter()
        .map(|&s| ring(s, [side(s), between(s)].concat()))
        .collect();
    let (n, sides) = (rows[0].len(), side(0.0).len());
    // Creases at the sill, the character line and the deck's edge, and at
    // the foot of a bed's walls.
    let mut creases = vec![1, 3, 5];
    if shape.bed.is_some() {
        creases.push(sides + 1);
    }
    let mirrored: Vec<usize> = creases.iter().map(|&c| n - 1 - c).collect();
    creases.extend(mirrored);
    let middle = at(0.0, shape.clearance + 0.3, length / 2.0);
    body.surface(&rows, &creases, false, middle, |i, k| {
        let s = (stations[i] + stations[i + 1]) / 2.0;
        match k.min(n - 2 - k) {
            0 if rugged => BLACK,
            k if k >= sides && in_bed(s) => BLACK,
            _ => BODY,
        }
    });
    // The front and back.
    for (ring, out) in [(&rows[0], -Vec3::Z), (&rows[rows.len() - 1], Vec3::Z)] {
        let centre = ring.iter().sum::<Vec3>() / ring.len() as f32;
        for k in 0..ring.len() {
            body.face(BODY, &[centre, ring[k], ring[(k + 1) % ring.len()]], out);
        }
    }

    // The cabin, leaning in from the belt line to the roof: a black belt
    // molding, the side glass set in behind it between pillars, a rail over
    // the glass that runs down as the windshield's pillars, and a crowned
    // roof. Where the roof falls steeply it is the windshield, or the rear
    // window down to `backlight` above the deck.
    let peak = roof.iter().fold(0.0f32, |t, p| t.max(p.1));
    let cabin = |s: f32| {
        let (w, belt, top) = (half(s), along(&deck, s), along(&roof, s));
        let up = |y: f32| ((y - belt) / (peak - belt)).clamp(0.0, 1.0);
        let lean = |y: f32| w * (0.885 + (shape.roof_width - 0.885) * up(y));
        let molding = (belt + 0.035).min(top);
        let rail = (top - 0.07).max(molding);
        let edge = (top - 0.015).max(rail);
        let crown = if shape.bed.is_some() { 0.02 } else { 0.025 } + 0.02 * up(top);
        // The glass sits 12 mm in from the molding and the rail.
        let (foot, head) = ((molding + 0.004).min(rail), (rail - 0.004).max(molding));
        let left = [
            (lean(belt), belt),
            (lean(molding), molding),
            (lean(foot) - 0.012, foot),
            (lean(head) - 0.012, head),
            (lean(rail), rail),
            (lean(edge), edge),
            (0.0, top + crown),
        ];
        ring(s, left.to_vec())
    };
    let mut cs: Vec<f32> = roof.iter().map(|p| p.0).collect();
    cs.extend(shape.pillars.iter().flat_map(|&p| [p - 0.045, p + 0.045]));
    cs.extend(shape.glass);
    let sill = (0..1000)
        .map(|k| cabin_to - k as f32 * 0.002)
        .find(|&s| along(&roof, s) - along(&deck, s) >= shape.backlight)
        .unwrap_or(cabin_to);
    cs.push(sill);
    let cs = tidy(cs, cabin_from, cabin_to);
    let crows: Vec<Vec<Vec3>> = cs.iter().map(|&s| cabin(s)).collect();
    let cn = crows[0].len();
    let creases: Vec<usize> = (1..=5).flat_map(|c| [c, cn - 1 - c]).collect();
    let middle = at(0.0, peak - 0.4, (cabin_from + cabin_to) / 2.0);
    body.surface(&crows, &creases, false, middle, |i, k| {
        let (s0, s1) = (cs[i], cs[i + 1]);
        let s = (s0 + s1) / 2.0;
        let steep = (along(&roof, s1) - along(&roof, s0)).abs() > 0.5 * (s1 - s0);
        let pillar = shape.pillars.iter().any(|&p| (s - p).abs() < 0.045);
        let [from, to] = shape.glass;
        match k.min(cn - 2 - k) {
            // The molding and the reveals round the glass.
            0 | 1 | 3 => BLACK,
            2 if s < from => BLACK,
            2 if s <= to && !pillar => GLASS,
            2 | 4 => BODY,
            _ if steep && s < sill => GLASS,
            _ => BODY,
        }
    });

    // The arches: a dark well behind each wheel, lined from the sill's foot
    // to it, and a lip round the opening, black where the body is clad.
    let inner = track(width) - TREAD / 2.0 - 0.04;
    for &a in &shape.axles {
        let arc = |k: usize, rad: f32| {
            let t = PI * k as f32 / 8.0;
            (a - rad * t.cos(), r + rad * t.sin())
        };
        for sx in [-1.0, 1.0] {
            let x = sx * inner;
            let foot = shape.clearance - 0.03;
            body.face(
                DARK,
                &[
                    at(x, foot, a - arch),
                    at(x, foot, a + arch),
                    at(x, r + arch, a + arch),
                    at(x, r + arch, a - arch),
                ],
                Vec3::X * sx,
            );
            for k in 0..8 {
                let ((s0, y0), (s1, y1)) = (arc(k, arch), arc(k + 1, arch));
                let quad = [
                    at(sx * 0.9 * half(s0), y0, s0),
                    at(sx * 0.9 * half(s1), y1, s1),
                    at(x, y1, s1),
                    at(x, y0, s0),
                ];
                let toward = Vec3::new(0.0, r - (y0 + y1) / 2.0, a - (s0 + s1) / 2.0);
                body.face(DARK, &quad, toward);
            }
            let (lip, flare) = if rugged {
                (BLACK, 0.075)
            } else {
                (BODY, 0.045)
            };
            let rows: Vec<Vec<Vec3>> = (0..=8)
                .map(|k| {
                    let (s0, y0) = arc(k, arch);
                    let (s1, y1) = arc(k, arch + flare * 0.5);
                    let (s2, y2) = arc(k, arch + flare);
                    vec![
                        at(sx * skin_x(s0, y0 + 0.01), y0, s0),
                        at(sx * (skin_x(s1, y1) + 0.014), y1, s1),
                        at(sx * (skin_x(s2, y2) + 0.001), y2, s2),
                    ]
                })
                .collect();
            body.surface(&rows, &[], false, at(0.0, r, a), |_, _| lip);
        }
    }

    let mut b = |skin: Skin, lo: Vec3, hi: Vec3| cuboid(&mut body, skin, lo, hi);
    let (front, back) = (-length / 2.0, length / 2.0);
    let nose = along(&deck, 0.0);
    let (we, wt) = (half(0.0), half(length));
    let low = shape.clearance;
    // Head lamps, grille, front signals, plate and bumper.
    for side in [-1.0, 1.0] {
        let x = |a: f32, b: f32| (side * a).min(side * b)..=(side * a).max(side * b);
        let (lx, rx) = (x(we - 0.48, we - 0.08), x(we - 0.3, we - 0.08));
        b(
            HEAD,
            Vec3::new(*lx.start(), nose - 0.16, front - 0.015),
            Vec3::new(*lx.end(), nose + 0.02, front + 0.12),
        );
        let signal = if side < 0.0 { LEFT } else { RIGHT };
        b(
            signal,
            Vec3::new(*rx.start(), nose - 0.25, front - 0.015),
            Vec3::new(*rx.end(), nose - 0.18, front + 0.05),
        );
        let [inset, mid, w, h] = shape.tail;
        let tx = x(wt - inset - w, wt - inset);
        b(
            TAIL,
            Vec3::new(*tx.start(), mid - h / 2.0, back - 0.05),
            Vec3::new(*tx.end(), mid + h / 2.0, back + 0.02),
        );
        b(
            signal,
            Vec3::new(*tx.start(), mid - h / 2.0 - 0.09, back - 0.05),
            Vec3::new(*tx.end(), mid - h / 2.0 - 0.01, back + 0.02),
        );
        // Mirrors by the windshield's foot.
        let foot = cabin_from + 0.2;
        let wb = 0.88 * half(foot);
        let mx = x(wb, wb + 0.2);
        let belt = along(&deck, foot);
        b(
            BODY,
            Vec3::new(*mx.start(), belt + 0.06, foot - length / 2.0),
            Vec3::new(*mx.end(), belt + 0.2, foot + 0.1 - length / 2.0),
        );
    }
    let grille = (we - 0.5).max(0.2);
    b(
        BLACK,
        Vec3::new(-grille, nose - 0.22, front - 0.01),
        Vec3::new(grille, nose - 0.05, front + 0.05),
    );
    for (z, w, plate_y) in [(front, we, low + 0.2), (back, wt, low + 0.3)] {
        b(
            BLACK,
            Vec3::new(-0.96 * w, low, z - 0.02),
            Vec3::new(0.96 * w, low + 0.08, z + 0.02),
        );
        b(
            PLATE,
            Vec3::new(-0.155, plate_y - 0.075, z - 0.025),
            Vec3::new(0.155, plate_y + 0.075, z + 0.025),
        );
    }
    body
}

/// A box from `lo` to `hi`.
fn cuboid(body: &mut Body, skin: Skin, lo: Vec3, hi: Vec3) {
    let c = |x: bool, y: bool, z: bool| {
        Vec3::new(
            if x { hi.x } else { lo.x },
            if y { hi.y } else { lo.y },
            if z { hi.z } else { lo.z },
        )
    };
    for axis in 0..3 {
        for side in [false, true] {
            let corner = |u: bool, v: bool| match axis {
                0 => c(side, u, v),
                1 => c(u, side, v),
                _ => c(u, v, side),
            };
            let mut out = Vec3::ZERO;
            out[axis] = if side { 1.0 } else { -1.0 };
            let quad = [
                corner(false, false),
                corner(true, false),
                corner(true, true),
                corner(false, true),
            ];
            body.face(skin, &quad, out);
        }
    }
}

/// The meshes of one body style, by part: all but the paint colored by
/// vertex.
pub fn meshes(style: Style) -> Vec<(Part, Mesh)> {
    PARTS
        .iter()
        .zip(build(style).0)
        .filter_map(|(&part, builder)| {
            let mut mesh = builder.into_mesh()?;
            if part == Part::Paint {
                mesh.remove_attribute(Mesh::ATTRIBUTE_COLOR);
            }
            Some((part, mesh))
        })
        .collect()
}

/// Where a wheel sits on its body, in the car's frame.
#[derive(Clone, Copy, Debug)]
pub struct Wheel {
    pub at: Vec3,
    pub radius: f32,
    /// -1 on the left, 1 on the right.
    pub side: f32,
}

/// Tire width, m.
const TREAD: f32 = 0.23;

/// How far a body `width` wide sets the middle of its wheels out from its
/// middle line: the tires' faces 2.5 cm inside the arches' lips.
fn track(width: f32) -> f32 {
    0.97 * width / 2.0 - 0.025 - TREAD / 2.0
}

/// The four wheels of a body style, front left, front right, rear left and
/// rear right, and the distance between its axles.
pub fn wheels(style: Style) -> ([Wheel; 4], f32) {
    let shape = style.shape();
    let (length, width) = shape.kind.size();
    let r = shape.wheel;
    let wheel = |k: usize, side: f32| Wheel {
        at: Vec3::new(side * track(width), r, shape.axles[k] - length / 2.0),
        radius: r,
        side,
    };
    let base = shape.axles[1] - shape.axles[0];
    (
        [wheel(0, -1.0), wheel(0, 1.0), wheel(1, -1.0), wheel(1, 1.0)],
        base,
    )
}

/// A wheel centred on its hub with its axle along x, colored by vertex for
/// one shared material: a tire with a flat tread, rounded shoulders and a
/// sidewall that falls in to the rim, and a dished rim whose six spokes
/// stand between dark gaps, so the turning shows. `side` is -1 on the left
/// and 1 on the right.
pub fn wheel_mesh(r: f32, side: f32) -> Mesh {
    let mut body = Body::default();
    wheel(&mut body, r, side, 12, Vec3::ZERO);
    let [_, _, matte, ..] = body.0;
    matte.into_mesh().expect("a wheel has faces")
}

/// A wheel of `n` sides at `at`; fewer than nine draws only the tire's
/// tread and face and a plain rim.
fn wheel(body: &mut Body, r: f32, side: f32, n: usize, at: Vec3) {
    // `d` in from the tire's outer face.
    let x = |d: f32| side * (TREAD / 2.0 - d);
    let (rim, hub) = (0.63 * r, 0.2 * r);
    let fine = n > 8;
    let profile = if fine {
        vec![
            (x(TREAD - 0.03), r),
            (x(0.035), r),
            (x(0.004), r - 0.04),
            (x(0.01), rim + 0.012),
            (x(0.018), rim - 0.02),
            (x(0.05), hub),
        ]
    } else {
        vec![(x(TREAD), r), (x(0.0), r), (x(0.01), rim)]
    };
    let rows: Vec<Vec<Vec3>> = (0..=n)
        .map(|j| {
            let a = j as f32 * TAU / n as f32;
            profile
                .iter()
                .map(|&(px, rad)| at + Vec3::new(px, rad * a.cos(), rad * a.sin()))
                .collect()
        })
        .collect();
    body.surface(&rows, &[], true, at, |j, k| match k {
        0 | 1 => TIRE,
        2 if fine => SIDEWALL,
        4 if j % 2 == 0 => DARK,
        _ => RIM,
    });
    let last = profile.len() - 1;
    let cap = at + Vec3::X * x(if fine { 0.035 } else { 0.012 });
    for j in 0..n {
        body.face(
            if fine { HUB } else { RIM },
            &[cap, rows[j][last], rows[j + 1][last]],
            Vec3::X * side,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::mesh::VertexAttributeValues;

    fn positions(mesh: &Mesh) -> &[[f32; 3]] {
        let Some(VertexAttributeValues::Float32x3(ps)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("a mesh has positions");
        };
        ps
    }

    fn triangles(mesh: &Mesh) -> usize {
        mesh.indices().map_or(0, |i| i.len() / 3)
    }

    #[test]
    fn bodies_fill_their_boxes() {
        for style in STYLES {
            let shape = style.shape();
            let (length, width) = shape.kind.size();
            let meshes = meshes(style);
            for part in PARTS {
                assert!(
                    meshes.iter().any(|(p, _)| *p == part),
                    "{style:?} has no {part:?}"
                );
            }
            let (mut lo, mut hi) = (Vec3::INFINITY, Vec3::NEG_INFINITY);
            for (_, mesh) in &meshes {
                for p in positions(mesh) {
                    (lo, hi) = (lo.min(Vec3::from(*p)), hi.max(Vec3::from(*p)));
                }
            }
            // Mirrors stand out a little past the box, as on a real car.
            assert!(hi.x - lo.x < width + 0.45 && hi.x - lo.x > width - 0.1);
            assert!((hi.z - lo.z - length).abs() < 0.1, "{style:?} {lo} {hi}");
            assert!(
                lo.y >= 0.0 && hi.y > 1.3 && hi.y < 2.1,
                "{style:?} {lo} {hi}"
            );
        }
    }

    /// The body's sides face out, as do the wheels' treads and faces.
    #[test]
    fn skins_face_out() {
        for style in STYLES {
            let meshes = meshes(style);
            let (_, paint) = meshes.iter().find(|(p, _)| *p == Part::Paint).unwrap();
            let ps = positions(paint);
            let Some(Indices::U32(ix)) = paint.indices() else {
                panic!("indexed");
            };
            let (mut out, mut sides) = (0, 0);
            let edge = 0.93 * style.shape().kind.size().1 / 2.0;
            for t in ix.chunks(3) {
                let [a, b, c] = [0, 1, 2].map(|k| Vec3::from(ps[t[k] as usize]));
                let n = (b - a).cross(c - a).normalize_or_zero();
                // The doors and sills, not the mirrors' inner ends.
                if n.x.abs() > 0.9 && (a + b + c).x.abs() / 3.0 > edge {
                    sides += 1;
                    out += usize::from(n.x * (a + b + c).x > 0.0);
                }
            }
            assert!(sides > 50 && out == sides, "{style:?}: {out} of {sides}");
        }
        for side in [-1.0, 1.0] {
            let mesh = wheel_mesh(0.3, side);
            let ps = positions(&mesh);
            let Some(Indices::U32(ix)) = mesh.indices() else {
                panic!("indexed");
            };
            for t in ix.chunks(3) {
                let [a, b, c] = [0, 1, 2].map(|k| Vec3::from(ps[t[k] as usize]));
                let n = (b - a).cross(c - a);
                let middle = (a + b + c) / 3.0;
                // Out from the axle on the tread, out from the car on the face.
                let radial = middle.with_x(0.0).normalize_or_zero();
                assert!(
                    n.dot(Vec3::X * side + radial * 0.3) > -1e-9,
                    "{side} {middle}"
                );
            }
        }
    }

    #[test]
    fn bodies_keep_to_their_budget() {
        for style in STYLES {
            let body: usize = meshes(style).iter().map(|(_, m)| triangles(m)).sum();
            let (wheels, _) = wheels(style);
            let wheel = triangles(&wheel_mesh(wheels[0].radius, 1.0));
            assert!(
                body + 4 * wheel <= 2_500,
                "{style:?}: {body} and 4 × {wheel}"
            );
        }
    }

    #[test]
    fn paints_spread_as_on_a_street() {
        assert_eq!(PAINTS.iter().map(|p| p.0).sum::<u32>(), 100);
        // White, black, the greys and silver are most cars.
        let plain: u32 = PAINTS
            .iter()
            .filter(|p| {
                let [r, g, b] = p.1;
                r.max(g).max(b) - r.min(g).min(b) < 0.06
            })
            .map(|p| p.0)
            .sum();
        assert!((65..=80).contains(&plain), "{plain}");
        // Every paint is worn, and most vans are white.
        let worn: std::collections::HashSet<usize> =
            (0..100).map(|r| paint(Style::Sedan, r)).collect();
        assert_eq!(worn.len(), PAINTS.len());
        let white = (0..100).filter(|&r| paint(Style::Van, r) == 0).count();
        assert!(white > 60, "{white}");
    }

    #[test]
    fn wheels_sit_in_their_arches() {
        for style in STYLES {
            let (length, width) = style.shape().kind.size();
            let (wheels, base) = wheels(style);
            assert!(
                base > 0.5 * length && base < 0.7 * length,
                "{style:?} {base}"
            );
            for w in wheels {
                assert!((w.at.y - w.radius).abs() < 1e-6);
                assert!(w.at.x.abs() + TREAD / 2.0 < width / 2.0, "{style:?} {w:?}");
                assert!(w.at.z.abs() + w.radius < length / 2.0, "{style:?} {w:?}");
            }
            // The steering pair comes first.
            let z = wheels.map(|w| w.at.z);
            assert!(
                z[0] < 0.0 && z[1] < 0.0 && z[2] > 0.0 && z[3] > 0.0,
                "{style:?}"
            );
        }
        // The tire's shoulder is the wheel's outermost point on each side.
        for side in [-1.0, 1.0] {
            let outermost = positions(&wheel_mesh(0.3, side))
                .iter()
                .map(|p| p[0] * side)
                .fold(f32::MIN, f32::max);
            assert!(outermost <= TREAD / 2.0 && outermost > TREAD / 2.0 - 0.01);
        }
    }
}
