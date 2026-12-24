//! Generic car bodies built in code, one set of meshes per body style. A
//! body is lofted: sections across it at stations along it are joined into
//! a skin, shaded smooth within a panel and sharp at its creases. The lower
//! body runs from the sill up the door to a character line and over the
//! shoulder to the hood, the trunk or the bed. The wheel arches are cut,
//! lined and lipped, and the wheels stand in them on rounded tires. The
//! cabin's glass is set in between its pillars. Lamps wrap round the
//! corners, bumpers stand proud of the ends, fine dark lines mark the doors,
//! the plates are made up and there are no badges. Wheels are drawn on their
//! own so they can turn. Every surface says what it is to the one shader
//! that draws them all (see `finish`). Meshes are in the car's frame: x right, y up from
//! the ground, z back, with the middle of the box at z = 0.

mod truck;

use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use pitstop_traffic::Kind;
use std::collections::HashMap;
use std::f32::consts::{PI, TAU};

/// What a surface is, numbered as the shader has them: each corner of a mesh
/// carries its surface's number as its color's alpha.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Surface {
    /// The car's own paint, shaded by the vertex's color.
    Paint,
    /// Black trim, tires' wells and whatever else is plain.
    Trim,
    Metal,
    /// Seen through into the cabin; its uv's x is the body's number.
    Glass,
    /// Lamps, lit by the car's tag; uv runs 0 to 1 across and up the lens.
    Head,
    Tail,
    Left,
    Right,
    /// A tire and its rim; uv is the place on its face, the tread at 1.
    Wheel,
    /// uv runs 0 to 1 across and up it.
    Plate,
    /// Barred across; uv in meters.
    Grille,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    Sedan,
    Hatchback,
    Suv,
    Pickup,
    Van,
    BoxTruck,
    Semi,
}

/// The cars and vans; the two trucks come after them.
pub const STYLES: [Style; 5] = [
    Style::Sedan,
    Style::Hatchback,
    Style::Suv,
    Style::Pickup,
    Style::Van,
];

impl Style {
    pub const ALL: [Style; 7] = [
        Style::Sedan,
        Style::Hatchback,
        Style::Suv,
        Style::Pickup,
        Style::Van,
        Style::BoxTruck,
        Style::Semi,
    ];

    pub fn of(kind: Kind) -> Self {
        match kind {
            Kind::Sedan => Style::Sedan,
            Kind::Hatchback => Style::Hatchback,
            Kind::Suv => Style::Suv,
            Kind::Pickup => Style::Pickup,
            Kind::Van => Style::Van,
            Kind::BoxTruck => Style::BoxTruck,
            Kind::Semi => Style::Semi,
        }
    }

    pub fn kind(self) -> Kind {
        self.shape().map_or_else(|| truck::kind(self), |s| s.kind)
    }

    /// Where the cabin starts and ends, back from the front of the box, and
    /// the top of its roof above the ground, m; a truck's is all of it.
    pub fn cabin(self) -> [f32; 3] {
        let Some(shape) = self.shape() else {
            return [0.0, self.kind().size().0, truck::top(self)];
        };
        let roof = shape.roof;
        let top = roof
            .iter()
            .skip(1)
            .step_by(2)
            .fold(0.0, |t: f32, &h| t.max(h));
        [roof[0], roof[roof.len() - 2], top]
    }

    /// What a car's body is lofted from; trucks are built their own way.
    fn shape(self) -> Option<&'static Shape> {
        match self {
            Style::Sedan => Some(&SEDAN),
            Style::Hatchback => Some(&HATCHBACK),
            Style::Suv => Some(&SUV),
            Style::Pickup => Some(&PICKUP),
            Style::Van => Some(&VAN),
            Style::BoxTruck | Style::Semi => None,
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
/// browns and greens, and a rare bright one. Last, how much metal flake is in
/// each, 0 to 1.
pub const PAINTS: [(u32, [f32; 3], f32); 16] = [
    (17, [0.86, 0.86, 0.85], 0.0),
    (6, [0.76, 0.75, 0.71], 0.3),
    (19, [0.022, 0.022, 0.026], 0.1),
    (10, [0.15, 0.16, 0.17], 0.8),
    (8, [0.33, 0.34, 0.36], 0.9),
    (10, [0.58, 0.59, 0.61], 1.0),
    (6, [0.035, 0.06, 0.16], 0.6),
    (3, [0.11, 0.24, 0.47], 0.7),
    (2, [0.27, 0.47, 0.57], 0.8),
    (7, [0.5, 0.035, 0.04], 0.2),
    (3, [0.24, 0.025, 0.04], 0.6),
    (3, [0.55, 0.49, 0.39], 0.8),
    (2, [0.23, 0.15, 0.09], 0.7),
    (2, [0.06, 0.15, 0.1], 0.6),
    (1, [0.86, 0.64, 0.06], 0.0),
    (1, [0.78, 0.28, 0.05], 0.5),
];

/// The paint for a roll below 100, by how common each is; most vans and
/// trucks are white, the first paint, and the rest wear what cars do.
pub fn paint(style: Style, roll: u32) -> usize {
    let mut pick = match style {
        Style::Van | Style::BoxTruck | Style::Semi if roll < 60 => return 0,
        Style::Van | Style::BoxTruck | Style::Semi => (roll - 60) * 100 / 40,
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

/// What a body's roof carries.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Top {
    Plain,
    /// A short aerial fin.
    Fin,
    /// Rails along both sides.
    Rails,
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
    /// Each door's front and back.
    doors: &'static [(f32, f32)],
    /// How much of its width the cabin loses towards its back, and how far
    /// the middle of the windshield and of the rear window stand out.
    taper: f32,
    wrap: [f32; 2],
    top: Top,
    /// Head lamps' width and height, and tail lamps' middle height, width
    /// and height.
    head: [f32; 2],
    tail: [f32; 3],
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
    doors: &[(1.62, 2.8), (2.8, 3.5)],
    taper: 0.13,
    wrap: [0.14, 0.1],
    top: Top::Fin,
    head: [0.34, 0.13],
    tail: [0.78, 0.3, 0.13],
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
    doors: &[(1.38, 2.7), (2.7, 3.28)],
    taper: 0.07,
    wrap: [0.12, 0.05],
    top: Top::Plain,
    head: [0.32, 0.12],
    tail: [0.8, 0.3, 0.14],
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
    doors: &[(1.6, 2.95), (2.95, 3.9)],
    taper: 0.03,
    wrap: [0.09, 0.03],
    top: Top::Rails,
    head: [0.33, 0.14],
    tail: [0.9, 0.24, 0.2],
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
    doors: &[(1.6, 2.82), (2.82, 3.44)],
    taper: 0.0,
    wrap: [0.09, 0.02],
    top: Top::Plain,
    head: [0.3, 0.2],
    tail: [0.9, 0.16, 0.3],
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
    doors: &[(1.02, 1.95), (2.45, 3.8)],
    taper: 0.0,
    wrap: [0.14, 0.0],
    top: Top::Plain,
    head: [0.3, 0.17],
    tail: [0.82, 0.14, 0.4],
    trim: Trim::Van,
};

/// How far a hood's or a trunk's middle stands over its edges, how deep the
/// black cowl at the windshield's foot is, and the frame over a rear window:
/// along the car, or down it where the window is steeper.
const CROWN: f32 = 0.028;
const COWL: f32 = 0.06;
const FRAME: [f32; 2] = [0.045, 0.07];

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

/// Stations sorted, within `from..=to`, and none closer than 3 mm.
fn tidy(mut stations: Vec<f32>, from: f32, to: f32) -> Vec<f32> {
    stations.retain(|s| (from..=to).contains(s));
    stations.sort_by(f32::total_cmp);
    stations.dedup_by(|a, b| (*a - *b).abs() < 0.003);
    stations
}

/// What a face is drawn in: its surface, and its color, sRGB, which
/// multiplies the paint and tints the glass.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Skin(Surface, [f32; 3]);

const BODY: Skin = Skin(Surface::Paint, [1.0, 1.0, 1.0]);
const GLASS: Skin = Skin(Surface::Glass, [0.86, 0.93, 0.92]);
const TINTED: Skin = Skin(Surface::Glass, [0.5, 0.54, 0.54]);
const MIRROR: Skin = Skin(Surface::Metal, [0.6, 0.62, 0.64]);
const CHROME: Skin = Skin(Surface::Metal, [0.75, 0.76, 0.77]);
const BLACK: Skin = Skin(Surface::Trim, [0.1, 0.1, 0.1]);
/// Liners, wells and the insides of pockets.
const DARK: Skin = Skin(Surface::Trim, [0.03, 0.03, 0.03]);
/// Seams and pockets in the paint: a shade of its own color, so a seam on a
/// white car reads as a fine grey line rather than a black one that breaks
/// up into specks further off.
const SEAM: Skin = Skin(Surface::Paint, [0.55, 0.55, 0.55]);
const POCKET: Skin = Skin(Surface::Paint, [0.42, 0.42, 0.42]);
const PLATE: Skin = Skin(Surface::Plate, [0.72, 0.73, 0.74]);
const GRILLE: Skin = Skin(Surface::Grille, [0.16, 0.16, 0.16]);
const WHEEL: Skin = Skin(Surface::Wheel, [1.0, 1.0, 1.0]);
const HEAD: Skin = Skin(Surface::Head, [1.0, 1.0, 1.0]);
const TAIL: Skin = Skin(Surface::Tail, [0.55, 0.02, 0.02]);
const LEFT: Skin = Skin(Surface::Left, [0.55, 0.2, 0.02]);
const RIGHT: Skin = Skin(Surface::Right, [0.55, 0.2, 0.02]);

/// The corners of a lens, a plate or a side of a box: 0 to 1 across and up.
const UNIT: [Vec2; 4] = [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y];

/// A body's triangles, each corner with its normal, uv and color.
#[derive(Default)]
struct Body {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
    colors: Vec<[f32; 4]>,
    indices: Vec<u32>,
    /// The uv of whatever is not given one: x is the body's number, which
    /// tells the glass whose cabin is behind it.
    uv: Vec2,
}

impl Body {
    fn new(style: Style) -> Self {
        Self {
            uv: Vec2::new(style as u32 as f32, 0.0),
            ..default()
        }
    }

    fn into_mesh(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
        .with_inserted_indices(Indices::U32(self.indices))
    }

    fn corner(&mut self, skin: Skin, p: Vec3, n: Vec3, uv: Vec2) {
        let [r, g, b] = skin.1;
        let color = Color::srgb(r, g, b).to_linear().to_vec3();
        self.positions.push(p.to_array());
        self.normals.push(n.to_array());
        self.uvs.push(uv.to_array());
        self.colors
            .push(color.extend(skin.0 as u32 as f32).to_array());
    }

    /// A quad, its corners counterclockwise seen from outside, each with
    /// its normal and uv.
    fn quad(&mut self, skin: Skin, pts: [Vec3; 4], normals: [Vec3; 4], uvs: [Vec2; 4]) {
        let base = self.positions.len() as u32;
        for k in 0..4 {
            self.corner(skin, pts[k], normals[k], uvs[k]);
        }
        self.indices
            .extend([base, base + 1, base + 2, base, base + 2, base + 3]);
    }

    /// A flat convex polygon, its corners in order, turned to face `out`.
    fn face(&mut self, skin: Skin, pts: &[Vec3], out: Vec3) {
        let uv = self.uv;
        self.mapped(skin, pts, |_| uv, out);
    }

    /// The same, its corners' uvs as `uv` gives them.
    fn mapped(&mut self, skin: Skin, pts: &[Vec3], uv: impl Fn(usize) -> Vec2, out: Vec3) {
        let n: Vec3 = (0..pts.len())
            .map(|i| pts[i].cross(pts[(i + 1) % pts.len()]))
            .sum();
        if n.length_squared() < 1e-10 {
            return;
        }
        let flip = n.dot(out) < 0.0;
        let normal = if flip { -n } else { n }.normalize();
        let base = self.positions.len() as u32;
        for (k, &p) in pts.iter().enumerate() {
            self.corner(skin, p, normal, uv(k));
        }
        for k in 1..pts.len() as u32 - 1 {
            let (b, c) = if flip { (k + 1, k) } else { (k, k + 1) };
            self.indices.extend([base, base + b, base + c]);
        }
    }

    /// A surface through rows of points, each row's in the same order, that
    /// faces away from `inside`. Each quad takes the skin `skin(row,
    /// segment)` gives, if any, and is shaded smooth into its neighbours of the same
    /// skin but across the points `creases` names; `closed` joins the last
    /// row, which repeats the first, to the first.
    fn surface(
        &mut self,
        rows: &[Vec<Vec3>],
        creases: &[usize],
        closed: bool,
        inside: Vec3,
        skin: impl Fn(usize, usize) -> Option<Skin>,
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
                let Some(skin) = skin(i, k).filter(|_| normal.length_squared() > 1e-12) else {
                    continue;
                };
                facing += normal.dot((a0 + a1 + c0 + c1) / 4.0 - inside);
                quads.push((i, k, skin, normal));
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
            self.quad(s, pts, normals, [self.uv; 4]);
        }
    }
}

/// Builds a body's skin, arches, cabin, lamps and trim; or, not `near`, the
/// same outline in fewer pieces, for further than the details tell: a
/// plainer section, fewer stations, glass without its frame, and no lips,
/// liners, bumpers, seams or rails.
fn build(style: Style, near: bool) -> Body {
    let Some(shape) = style.shape() else {
        return truck::build(style, near);
    };
    let (length, width) = shape.kind.size();
    let mut body = Body::new(style);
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
        if near {
            vec![
                (0.9 * w, low),
                (0.945 * w, (shape.clearance + 0.07).max(low)),
                (0.975 * w, up(0.35)),
                (w, up(0.72)),
                (0.975 * w, (top - 0.04).max(low)),
                (0.91 * w, top),
            ]
        } else {
            vec![(0.92 * w, low), (w, up(0.72)), (0.91 * w, top)]
        }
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
            Some(_) if in_bed(s) => vec![(0.84 * w, top - 0.45), (0.0, top - 0.45)],
            Some(_) => vec![(0.84 * w, top + 0.01), (0.0, top + 0.02)],
            None => vec![(0.0, top + CROWN)],
        }
    };
    // A section from its left half, foot to middle, mirrored.
    let mirrored = |left: Vec<(f32, f32)>| {
        let right = left[..left.len() - 1].iter().rev().copied();
        let whole = left.iter().map(|&(x, y)| (-x, y)).chain(right);
        whole.collect::<Vec<_>>()
    };

    // Stations only where the body changes: round the ends, at the deck's
    // points and round the arches. Shaded smooth, a panel needs no more.
    let mut stations = vec![0.0, length];
    let (ends, steps): (&[f32], usize) = if near {
        (&[0.06, 0.2, 0.45, 1.0], 8)
    } else {
        (&[0.3, 1.0], 2)
    };
    let ends = ends.iter().map(|f| f * shape.corner);
    stations.extend(ends.flat_map(|e| [e, length - e]));
    stations.extend(deck.iter().map(|p| p.0));
    for &a in &shape.axles {
        let arc = |k: usize| a - arch * (PI * k as f32 / steps as f32).cos();
        stations.extend((1..steps).map(arc));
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
        .map(|&s| {
            let ring = mirrored([side(s), between(s)].concat());
            ring.iter().map(|&(x, y)| at(x, y, s)).collect()
        })
        .collect();
    let (n, sides) = (rows[0].len(), side(0.0).len());
    // Creases at the sill, the character line and the deck's edge, and at
    // the foot of a bed's walls.
    let mut creases = if near { vec![1, 3, 5] } else { vec![2] };
    if shape.bed.is_some() {
        creases.push(sides);
    }
    let across: Vec<usize> = creases.iter().map(|&c| n - 1 - c).collect();
    creases.extend(across);
    let middle = at(0.0, shape.clearance + 0.3, length / 2.0);
    body.surface(&rows, &creases, false, middle, |i, k| {
        let s = (stations[i] + stations[i + 1]) / 2.0;
        Some(match k.min(n - 2 - k) {
            0 if near && rugged => BLACK,
            k if k + 1 >= sides && in_bed(s) => BLACK,
            _ => BODY,
        })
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
    // roof. The windshield and the rear window bow out in plan.
    let peak = roof.iter().fold(0.0f32, |t, p| t.max(p.1));
    let crest = roof.iter().find(|p| p.1 >= peak).map_or(0.0, |p| p.0);
    let lean_to = |s: f32, y: f32| {
        let (belt, t) = (along(&deck, s), ((s - crest) / (cabin_to - crest)).max(0.0));
        let up = ((y - belt) / (peak - belt)).clamp(0.0, 1.0);
        let taper = 1.0 - shape.taper * t * t;
        half(s) * taper * (0.885 + (shape.roof_width - 0.885) * up)
    };
    let cabin = |s: f32| {
        let (belt, top) = (along(&deck, s), along(&roof, s));
        let molding = (belt + 0.035).min(top);
        let rail = (top - 0.07).max(molding);
        let edge = (top - 0.015).max(rail);
        let crown = 0.02 + 0.025 * ((top - belt) / (peak - belt)).clamp(0.0, 1.0);
        // The glass sits 12 mm in from the molding and the rail.
        let (foot, head) = ((molding + 0.004).min(rail), (rail - 0.004).max(molding));
        let out = |y: f32| (lean_to(s, y), y);
        let set = |y: f32| (lean_to(s, y) - 0.012, y);
        let (x, _) = out(edge);
        let over = [(0.55 * x, top + 0.7 * crown), (0.0, top + crown)];
        let mut left = if near {
            vec![
                out(belt),
                out(molding),
                set(foot),
                set(head),
                out(rail),
                out(edge),
            ]
        } else {
            vec![out(belt), out(edge)]
        };
        left.extend(if near { &over[..] } else { &over[1..] });
        left
    };
    let bowed = |x: f32, y: f32, s: f32| {
        let t = [
            (crest - s) / (crest - cabin_from),
            (s - crest) / (cabin_to - crest),
        ];
        let [front, back] = [0, 1].map(|k| shape.wrap[k] * t[k].clamp(0.0, 1.0));
        let in_plan = 1.0 - (x / (0.885 * half(s))).powi(2).min(1.0);
        at(x, y, s) + Vec3::Z * (back - front) * in_plan
    };
    let (header, (brow, brow_top)) = (roof[1].0, roof[roof.len() - 2]);
    // Where the rear window's slope is `drop` below its top.
    let below = |drop: f32| {
        let (end, foot) = roof[roof.len() - 1];
        brow + (end - brow) * (drop / (brow_top - foot)).min(1.0)
    };
    let frame = (brow + FRAME[0]).min(below(FRAME[1]));
    let mut cs: Vec<f32> = roof.iter().map(|p| p.0).collect();
    if near {
        cs.extend(shape.pillars.iter().flat_map(|&p| [p - 0.045, p + 0.045]));
        cs.extend([cabin_from + COWL, frame]);
    }
    cs.extend(shape.glass);
    let sill = (0..1000)
        .map(|k| cabin_to - k as f32 * 0.002)
        .find(|&s| along(&roof, s) - along(&deck, s) >= shape.backlight)
        .unwrap_or(cabin_to);
    cs.push(sill);
    let cs = tidy(cs, cabin_from, cabin_to);
    let crows: Vec<Vec<Vec3>> = cs
        .iter()
        .map(|&s| {
            mirrored(cabin(s))
                .iter()
                .map(|&(x, y)| bowed(x, y, s))
                .collect()
        })
        .collect();
    let cn = crows[0].len();
    // Creases at every line but the roof's own.
    let lines = if near { 1..6 } else { 1..2 };
    let creases: Vec<usize> = lines.flat_map(|c| [c, cn - 1 - c]).collect();
    let middle = at(0.0, peak - 0.4, (cabin_from + cabin_to) / 2.0);
    let (cowl, frame) = if near { (COWL, frame) } else { (0.0, brow) };
    // Behind the driver a taller car's glass is dark.
    let tinted = !matches!(shape.kind, Kind::Sedan | Kind::Hatchback);
    let glass = |s: f32| {
        if tinted && s > shape.doors[0].1 {
            TINTED
        } else {
            GLASS
        }
    };
    body.surface(&crows, &creases, false, middle, |i, k| {
        let s = (cs[i] + cs[i + 1]) / 2.0;
        let pillar = near && shape.pillars.iter().any(|&p| (s - p).abs() < 0.045);
        let [from, to] = shape.glass;
        let k = k.min(cn - 2 - k);
        // Far, the glass and the roof are the near ring's third and sixth
        // segments.
        Some(match if near { k } else { [2, 5][k] } {
            // The molding and the reveals round the glass.
            0 | 1 | 3 => BLACK,
            2 if s < from => BLACK,
            2 if s <= to && !pillar => glass(s),
            2 | 4 => BODY,
            _ if s < cabin_from + cowl => BLACK,
            _ if s < header || (s > frame && s < sill) => glass(s),
            _ => BODY,
        })
    });
    // The third brake lamp: at the foot of a sedan's rear window, over the
    // others'.
    if near {
        let trunk = shape.bed.is_none() && length - cabin_to > 0.2;
        let (from, to) = if trunk {
            (sill - 0.07, sill - 0.03)
        } else {
            (below(0.015), below(0.05))
        };
        let on = |x: f32, s: f32| {
            let left = cabin(s);
            let [(x1, y1), (_, y0)] = [left[6], left[7]];
            bowed(x, y0 + (y1 - y0) * x.abs() / x1, s) + Vec3::new(0.0, 0.004, 0.004)
        };
        let lens = [on(-0.14, to), on(0.14, to), on(0.14, from), on(-0.14, from)];
        body.mapped(TAIL, &lens, |c| UNIT[c], Vec3::Z);
    }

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
            if !near {
                continue;
            }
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
            body.surface(&rows, &[], false, at(0.0, r, a), |_, _| Some(lip));
        }
    }

    // The ends: lamps on the skin wrapping round the corners, a bumper
    // standing proud of each end, a grille between the head lamps and blank
    // plates.
    let nose = along(&deck, 0.0);
    let [head_w, head_h] = shape.head;
    let [tail_mid, tail_w, tail_h] = shape.tail;
    let (head_lo, head_hi) = (nose - 0.03 - head_h, nose - 0.03);
    let (tail_lo, tail_hi) = (tail_mid - tail_h / 2.0, tail_mid + tail_h / 2.0);
    // The stations within `reach` of an end, furthest first: things laid on
    // the skin round a corner follow it there, as chords across the bend
    // between them would cut inside it.
    let round = |e: f32, reach: f32| {
        let mut near: Vec<f32> = stations
            .iter()
            .copied()
            .filter(|&s| (0.001..=reach + 0.001).contains(&(s - e).abs()))
            .collect();
        near.sort_by(|a, b| (b - e).abs().total_cmp(&(a - e).abs()));
        near
    };
    // A patch lifted off the skin at an end: `wrap` m round the corner onto
    // the side and `inner` m in along the end, between heights `y0` and `y1`.
    let patch = |back: bool, sx: f32, wrap: f32, inner: f32, y0: f32, y1: f32| {
        let e = if back { length } else { 0.0 };
        let into = if back { -1.0 } else { 1.0 };
        let y1 = y1.min(along(&deck, e) - 0.015);
        let lift = 0.005;
        let cols = |y: f32| {
            let mut cols = Vec::new();
            for s in round(e, wrap) {
                cols.push(at(sx * (skin_x(s, y) + lift), y, s));
            }
            let edge = skin_x(e, y);
            cols.push(at(sx * (edge + 0.7 * lift), y, e - into * 0.7 * lift));
            if inner > 0.0 {
                cols.push(at(sx * (edge - inner).max(0.0), y, e - into * lift));
            }
            cols
        };
        let (lo, hi) = (cols(y0), cols(y1));
        let centre = at(0.0, (y0 + y1) / 2.0, e + into * 0.8);
        let n = lo.len() - 1;
        (0..n)
            .map(|k| {
                let quad = [lo[k], lo[k + 1], hi[k + 1], hi[k]];
                let across = Vec2::new(1.0 / n as f32, 1.0);
                let uvs = UNIT.map(|c| (c + Vec2::X * k as f32) * across);
                (quad, uvs, quad.iter().sum::<Vec3>() / 4.0 - centre)
            })
            .collect::<Vec<_>>()
    };
    for sx in [-1.0, 1.0] {
        let signal = if sx < 0.0 { LEFT } else { RIGHT };
        for (skin, quads) in [
            (HEAD, patch(false, sx, 0.0, head_w, head_lo, head_hi)),
            (signal, patch(false, sx, 0.15, 0.0, head_lo, head_hi)),
            (TAIL, patch(true, sx, 0.12, tail_w, tail_lo, tail_hi)),
            (
                signal,
                patch(true, sx, 0.0, tail_w, tail_lo - 0.075, tail_lo - 0.015),
            ),
        ] {
            for (quad, uvs, out) in quads {
                body.mapped(skin, &quad, |c| uvs[c], out);
            }
        }
    }

    // Bumpers: a band round each end and onto the sides as far as the
    // arches, standing 2 to 4 cm proud, its foot a black valance tucked in
    // under it and its top a ledge back to the body.
    let bumper = match shape.trim {
        Trim::Truck => CHROME,
        Trim::Van => BLACK,
        _ => BODY,
    };
    let base = (shape.clearance - 0.06).max(0.12);
    let valance = base + 0.09;
    let front_top = (head_lo - 0.03).min(shape.clearance + 0.32);
    let rear_top = (tail_lo - 0.1).min(shape.clearance + 0.36);
    let bumpers = if near {
        vec![(false, front_top), (true, rear_top)]
    } else {
        Vec::new()
    };
    for (back, top) in bumpers {
        let (e, into) = if back { (length, -1.0) } else { (0.0, 1.0) };
        let room = if back {
            length - shape.axles[1]
        } else {
            shape.axles[0]
        };
        let wrap = (room - arch - 0.03).min(0.55);
        let y = (valance + top) / 2.0;
        let mut left: Vec<(f32, f32)> = round(e, wrap)
            .into_iter()
            .map(|s| (skin_x(s, y) + 0.018, s))
            .collect();
        left.extend([
            (skin_x(e, y) + 0.018, e - into * 0.02),
            (0.6 * skin_x(e, y), e - into * 0.035),
            (0.0, e - into * 0.04),
        ]);
        let path = left.iter().map(|&(x, s)| (-x, s));
        let path = path.chain(left[..left.len() - 1].iter().rev().copied());
        let heart = Vec2::new(0.0, e + into * 0.9);
        let rows: Vec<Vec<Vec3>> = path
            .map(|(x, s)| {
                let tuck = (heart - Vec2::new(x, s)).normalize() * 0.03;
                vec![
                    at(x + tuck.x, base, s + tuck.y),
                    at(x, valance, s),
                    at(x, top, s),
                    at(x + tuck.x, top + 0.004, s + tuck.y),
                ]
            })
            .collect();
        let inside = at(0.0, y, heart.y);
        body.surface(&rows, &[2], false, inside, |_, k| {
            Some(if k == 0 { BLACK } else { bumper })
        });
    }
    // The grille and the plates.
    let gx = (skin_x(0.0, head_hi) - head_w - 0.02).max(0.12);
    let (glo, ghi) = match shape.trim {
        Trim::Car => (head_lo + 0.03, head_hi - 0.02),
        _ => (front_top + 0.015, nose - 0.035),
    };
    let flat = |x: f32, y0: f32, y1: f32, s: f32| {
        [at(-x, y0, s), at(x, y0, s), at(x, y1, s), at(-x, y1, s)]
    };
    let bars = flat(gx, glo, ghi, -0.006);
    body.mapped(GRILLE, &bars, |c| bars[c].xy(), -Vec3::Z);
    for (y, s, out) in [
        ((valance + front_top) / 2.0, -0.045, -Vec3::Z),
        (rear_top + 0.11, length + 0.012, Vec3::Z),
    ] {
        if near {
            body.face(BLACK, &flat(0.167, y - 0.089, y + 0.089, s), out);
        }
        let s = s + out.z * 0.003;
        let plate = flat(0.155, y - 0.077, y + 0.077, s);
        body.mapped(PLATE, &plate, |c| UNIT[c], out);
    }

    // Mirrors on the black sail before the side glass: a tapered housing,
    // the glass at its back.
    let sail = shape.glass[0] - 0.06;
    let belt = along(&deck, sail);
    let root = 0.885 * half(sail);
    for sx in [-1.0, 1.0] {
        let p = |d: f32, y: f32, s: f32| at(sx * (root + d), belt + y, s);
        let inner = [
            p(-0.03, 0.0, sail - 0.06),
            p(-0.03, 0.1, sail - 0.06),
            p(-0.03, 0.1, sail + 0.05),
            p(-0.03, 0.0, sail + 0.05),
        ];
        let outer = [
            p(0.22, 0.05, sail),
            p(0.22, 0.17, sail),
            p(0.22, 0.17, sail + 0.07),
            p(0.22, 0.05, sail + 0.07),
        ];
        let middle = inner.iter().chain(&outer).sum::<Vec3>() / 8.0;
        for (k, skin) in [(0, BODY), (1, BODY), (2, MIRROR), (3, BLACK)] {
            let quad = [inner[k], inner[(k + 1) % 4], outer[(k + 1) % 4], outer[k]];
            body.face(skin, &quad, quad.iter().sum::<Vec3>() / 4.0 - middle);
        }
        body.face(BODY, &outer, Vec3::X * sx);
    }
    if !near {
        return body;
    }

    // Door seams from the sill to the belt line, and a handle near the back
    // of each door: a body-colored grip over a dark pocket.
    let mut seams: Vec<f32> = shape.doors.iter().flat_map(|d| [d.0, d.1]).collect();
    seams.dedup();
    for sx in [-1.0, 1.0] {
        for &s in &seams {
            let pts = side(s);
            for k in 1..pts.len() - 1 {
                let ((x0, y0), (x1, y1)) = (pts[k], pts[k + 1]);
                if y1 - y0 < 0.005 {
                    continue;
                }
                let p = |x: f32, y: f32, ds: f32| at(sx * (x + 0.0025), y, s + ds);
                let quad = [
                    p(x0, y0, -0.004),
                    p(x0, y0, 0.004),
                    p(x1, y1, 0.004),
                    p(x1, y1, -0.004),
                ];
                body.face(SEAM, &quad, Vec3::X * sx);
            }
        }
    }
    for sx in [-1.0, 1.0] {
        for &(_, to) in shape.doors {
            let s = to - 0.24;
            let y = along(&deck, s) - 0.14;
            for (skin, lift, reach, lo, hi) in [
                (POCKET, 0.002, 0.11, y - 0.012, y + 0.037),
                (BODY, 0.007, 0.09, y, y + 0.025),
            ] {
                let p = |ds: f32, y: f32| at(sx * (skin_x(s + ds, y) + lift), y, s + ds);
                let quad = [p(-reach, lo), p(reach, lo), p(reach, hi), p(-reach, hi)];
                body.face(skin, &quad, Vec3::X * sx);
            }
        }
    }

    match shape.top {
        Top::Plain => {}
        Top::Fin => {
            let s = brow - 0.12;
            let y = along(&roof, s) + 0.035;
            let p = |x: f32, up: f32, d: f32| at(x, y + up, s + d);
            let (tip, foot) = (p(0.0, 0.06, 0.02), p(0.0, 0.0, -0.16));
            for sx in [-1.0, 1.0] {
                body.face(BODY, &[foot, tip, p(0.03 * sx, -0.01, 0.03)], Vec3::X * sx);
            }
            body.face(
                BODY,
                &[p(-0.03, -0.01, 0.03), p(0.03, -0.01, 0.03), tip],
                Vec3::Z,
            );
        }
        Top::Rails => {
            let x = 0.8 * shape.roof_width * side_x;
            let (start, end) = (crest - 0.2, brow - 0.15);
            let foot = along(&roof, start).min(along(&roof, end));
            for sx in [-1.0, 1.0] {
                let (a, b) = (sx * x - 0.016, sx * x + 0.016);
                let (from, to) = (at(a, foot - 0.01, start), at(b, peak + 0.04, end));
                cuboid(&mut body, BLACK, from, to);
            }
        }
    }
    if style == Style::Van {
        // A rubbing strip down each side, and the middle of the rear doors'
        // window.
        let (s0, s1) = (shape.axles[0] + arch + 0.05, shape.axles[1] - arch - 0.05);
        let x = skin_x(s0, 0.6);
        for sx in [-1.0, 1.0] {
            let (a, b) = (sx * (x - 0.02), sx * (x + 0.014));
            let (from, to) = (at(a.min(b), 0.56, s0), at(a.max(b), 0.64, s1));
            cuboid(&mut body, BLACK, from, to);
        }
        let post = |x: f32, s: f32| bowed(x, along(&roof, s) + CROWN, s) + Vec3::Z * 0.03;
        let quad = [
            post(-0.06, sill),
            post(0.06, sill),
            post(0.06, brow),
            post(-0.06, brow),
        ];
        body.face(BODY, &quad, Vec3::Z);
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
            body.mapped(skin, &quad, |c| UNIT[c], out);
        }
    }
}

/// A body near by, without its wheels, which turn on their own.
pub fn mesh(style: Style) -> Mesh {
    build(style, true).into_mesh()
}

/// The least mesh laid out as a body's.
pub fn speck() -> Mesh {
    let mut body = Body::default();
    body.face(BODY, &[Vec3::ZERO, Vec3::X, Vec3::Y], Vec3::Z);
    body.into_mesh()
}

/// A whole car or truck that stands still, near by.
pub fn standing_mesh(style: Style) -> Mesh {
    on_wheels(style, true, 16)
}

/// A whole car or truck as drawn further out: its coarse build.
pub fn far_mesh(style: Style) -> Mesh {
    on_wheels(style, false, 8)
}

/// A body with its wheels, each of `n` sides, in one mesh.
fn on_wheels(style: Style, near: bool, n: usize) -> Mesh {
    let mut body = build(style, near);
    for w in wheels(style).0 {
        wheel(&mut body, w.radius, w.side, n, w.at);
    }
    body.into_mesh()
}

/// What the shader draws on a body by its place in the car's frame. Its
/// cabin, seen through the glass: its front and back, the foot and head of
/// its windows; half its width, where its two rows of seats stand (a row
/// past the back is none), and 1 if a wall stands behind the seats. Then its
/// doors' and its gate's gaps, none where the body has seams of its own.
pub fn plan(style: Style) -> [Vec4; 4] {
    let Some(shape) = style.shape() else {
        return truck::plan(style);
    };
    let (length, width) = shape.kind.size();
    let [from, to, top] = style.cabin();
    let pairs: Vec<(f32, f32)> = shape.deck.chunks(2).map(|c| (c[0], c[1])).collect();
    let belt = along(&pairs, shape.glass[0]);
    let half = 0.25 * width * (0.885 + shape.roof_width);
    let middle = length / 2.0;
    let row = |k: usize| shape.doors[k].1 - 0.15 - middle;
    let walled = shape.trim == Trim::Van;
    let second = if walled { NO_ROW } else { row(1) };
    [
        Vec4::new(from - middle, to - middle, belt + 0.035, top - 0.07),
        Vec4::new(half, row(0), second, f32::from(walled)),
        Vec4::splat(NO_ROW),
        Vec4::ZERO,
    ]
}

/// Where the shader is told a row of seats or a gap is that is not there.
const NO_ROW: f32 = 99.0;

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

/// The wheels of a body style, front left, front right, then the rear ones,
/// and the distance between its axles.
pub fn wheels(style: Style) -> (Vec<Wheel>, f32) {
    let Some(shape) = style.shape() else {
        return truck::wheels(style);
    };
    let (length, width) = shape.kind.size();
    let r = shape.wheel;
    let wheel = |k: usize, side: f32| Wheel {
        at: Vec3::new(side * track(width), r, shape.axles[k] - length / 2.0),
        radius: r,
        side,
    };
    let base = shape.axles[1] - shape.axles[0];
    (
        vec![wheel(0, -1.0), wheel(0, 1.0), wheel(1, -1.0), wheel(1, 1.0)],
        base,
    )
}

/// A wheel centred on its hub with its axle along x. `side` is -1 on the
/// left and 1 on the right.
pub fn wheel_mesh(r: f32, side: f32) -> Mesh {
    let mut body = Body::default();
    wheel(&mut body, r, side, 16, Vec3::ZERO);
    body.into_mesh()
}

/// A wheel of `n` sides at `at`: a tire with a flat tread and rounded
/// shoulders, and a rim dished in behind a lip, whose spokes the shader
/// draws; fewer than nine sides are only the tread and a flat face.
fn wheel(body: &mut Body, r: f32, side: f32, n: usize, at: Vec3) {
    // `d` in from the tire's outer face.
    let x = |d: f32| side * (TREAD / 2.0 - d);
    let fine = n > 8;
    let profile = if fine {
        vec![
            (x(TREAD - 0.02), r),
            (x(0.03), r),
            (x(0.003), 0.93 * r),
            (x(0.008), 0.7 * r),
            (x(0.035), 0.64 * r),
        ]
    } else {
        vec![(x(TREAD), r), (x(0.003), r)]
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
    let first = body.positions.len();
    body.surface(&rows, &[3], true, at, |_, _| Some(WHEEL));
    let last = profile.len() - 1;
    let hub = at + Vec3::X * x(if fine { 0.022 } else { 0.003 });
    for j in 0..n {
        let spoke = [hub, rows[j][last], rows[j + 1][last]];
        body.face(WHEEL, &spoke, Vec3::X * side);
    }
    for k in first..body.positions.len() {
        let p = Vec3::from(body.positions[k]) - at;
        body.uvs[k] = [p.z / r, p.y / r];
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

    /// The surfaces a mesh has, each corner's.
    fn surfaces(mesh: &Mesh) -> Vec<u32> {
        let Some(VertexAttributeValues::Float32x4(colors)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR)
        else {
            panic!("a mesh has colors");
        };
        colors.iter().map(|c| c[3] as u32).collect()
    }

    fn bounds(mesh: &Mesh) -> (Vec3, Vec3) {
        let ends = (Vec3::INFINITY, Vec3::NEG_INFINITY);
        positions(mesh).iter().fold(ends, |(lo, hi), p| {
            (lo.min(Vec3::from(*p)), hi.max(Vec3::from(*p)))
        })
    }

    /// Every body wears paint, glass, lamps all round and a plate.
    fn assert_whole(style: Style, mesh: &Mesh) {
        let worn = surfaces(mesh);
        for part in [
            Surface::Paint,
            Surface::Glass,
            Surface::Head,
            Surface::Tail,
            Surface::Left,
            Surface::Right,
            Surface::Plate,
        ] {
            assert!(worn.contains(&(part as u32)), "{style:?} has no {part:?}");
        }
    }

    #[test]
    fn bodies_fill_their_boxes() {
        for style in STYLES {
            let (length, width) = style.kind().size();
            let mesh = mesh(style);
            assert_whole(style, &mesh);
            let (lo, hi) = bounds(&mesh);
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
            let mesh = mesh(style);
            let (ps, worn) = (positions(&mesh), surfaces(&mesh));
            let Some(Indices::U32(ix)) = mesh.indices() else {
                panic!("indexed");
            };
            let (mut out, mut sides) = (0, 0);
            let edge = 0.93 * style.kind().size().1 / 2.0;
            for t in ix.chunks(3) {
                let [a, b, c] = [0, 1, 2].map(|k| Vec3::from(ps[t[k] as usize]));
                let n = (b - a).cross(c - a).normalize_or_zero();
                // The doors and sills, not the mirrors' inner ends.
                let painted = worn[t[0] as usize] == Surface::Paint as u32;
                if painted && n.x.abs() > 0.9 && (a + b + c).x.abs() / 3.0 > edge {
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
        for style in Style::ALL {
            let (near, far) = (standing_mesh(style), far_mesh(style));
            let (n, f) = (triangles(&near), triangles(&far));
            println!("{style:?}: {n} near, {f} far");
            assert!(n <= 3_000 && f <= 650, "{style:?}: {n} near, {f} far");
        }
    }

    #[test]
    fn trucks_fill_their_boxes() {
        for style in [Style::BoxTruck, Style::Semi] {
            let (length, width) = style.kind().size();
            let (wheels, base) = wheels(style);
            assert!(base > 3.0 && wheels[0].at.z < 0.0 && wheels[1].side == 1.0);
            let mesh = mesh(style);
            assert_whole(style, &mesh);
            let (lo, hi) = bounds(&mesh);
            let (wide, long) = (hi.x - lo.x, hi.z - lo.z);
            assert!(
                wide < width + 0.45 && wide > width - 0.1,
                "{style:?} {wide}"
            );
            assert!((long - length).abs() < 0.1, "{style:?} {long}");
            assert!(lo.y > 0.0 && hi.y < 4.2 && hi.y > 3.0, "{style:?} {hi}");
        }
    }

    /// Further out each body keeps its near outline, but for the bumpers
    /// and lips.
    #[test]
    fn far_bodies_keep_the_near_outline() {
        for style in STYLES {
            let (lo, hi) = bounds(&mesh(style));
            let (a, b) = bounds(&far_mesh(style));
            let off = [a.x - lo.x, b.x - hi.x, a.z - lo.z, b.z - hi.z, b.y - hi.y];
            assert!(off.iter().all(|d| d.abs() < 0.06), "{style:?} {off:?}");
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
            let (length, width) = style.kind().size();
            let (wheels, base) = wheels(style);
            assert!(
                base > 0.5 * length && base < 0.7 * length,
                "{style:?} {base}"
            );
            for w in &wheels {
                assert!((w.at.y - w.radius).abs() < 1e-6);
                assert!(w.at.x.abs() + TREAD / 2.0 < width / 2.0, "{style:?} {w:?}");
                assert!(w.at.z.abs() + w.radius < length / 2.0, "{style:?} {w:?}");
            }
            // The steering pair comes first.
            let z: Vec<f32> = wheels.iter().map(|w| w.at.z).collect();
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
