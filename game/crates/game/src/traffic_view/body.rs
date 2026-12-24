//! Generic car bodies built in code, one set of meshes per body style. A
//! body is lofted: sections across it at stations along it are joined into
//! a skin, shaded smooth within a panel and sharp at its creases. The lower
//! body runs from the sill up the door to a character line and over the
//! shoulder to the hood, the trunk or the bed, and its ends have outlines of
//! their own, from the valance over the bumper to the deck. The wheel arches
//! are cut, lined and lipped, and the wheels stand in them. The cabin's
//! glass is set in between its pillars. Lamps and grilles are laid on the
//! ends and wrap round the corners, the shader draws the gaps of the doors
//! and the trunk, the plates are made up and there are no badges. Wheels are
//! drawn on their own so they can turn. Every surface says what it is to the one shader that
//! draws them all (see `finish`). Meshes are in the car's frame: x right, y
//! up from the ground, z back, with the middle of the box at z = 0.

mod shapes;
mod truck;

use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use pitstop_traffic::Kind;
use shapes::{Shape, Top};
use std::collections::HashMap;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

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
    /// The small sedan.
    Compact,
    Sedan,
    Hatchback,
    Crossover,
    /// The large one, on a truck's frame.
    Suv,
    Pickup,
    Minivan,
    /// The delivery van.
    Van,
    BoxTruck,
    Semi,
}

/// The cars and vans; the two trucks come after them.
pub const STYLES: [Style; 8] = [
    Style::Compact,
    Style::Sedan,
    Style::Hatchback,
    Style::Crossover,
    Style::Suv,
    Style::Pickup,
    Style::Minivan,
    Style::Van,
];

impl Style {
    pub const ALL: [Style; 10] = [
        Style::Compact,
        Style::Sedan,
        Style::Hatchback,
        Style::Crossover,
        Style::Suv,
        Style::Pickup,
        Style::Minivan,
        Style::Van,
        Style::BoxTruck,
        Style::Semi,
    ];

    /// The body of a vehicle of `kind`, for a roll below 100, by how common
    /// each is.
    pub fn of(kind: Kind, roll: u32) -> Self {
        match kind {
            Kind::Sedan if roll < 45 => Style::Compact,
            Kind::Sedan => Style::Sedan,
            Kind::Hatchback => Style::Hatchback,
            Kind::Suv if roll < 70 => Style::Crossover,
            Kind::Suv => Style::Suv,
            Kind::Pickup => Style::Pickup,
            Kind::Van if roll < 60 => Style::Minivan,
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
        let tops = roof.iter().skip(1).step_by(2);
        let top = tops.fold(0.0, |t: f32, &h| t.max(h));
        let fit = shape.fit().z;
        [roof[0] * fit, roof[roof.len() - 2] * fit, top]
    }

    /// What a car's body is lofted from; trucks are built their own way.
    fn shape(self) -> Option<&'static Shape> {
        match self {
            Style::Compact => Some(&shapes::COMPACT),
            Style::Sedan => Some(&shapes::SEDAN),
            Style::Hatchback => Some(&shapes::HATCHBACK),
            Style::Crossover => Some(&shapes::CROSSOVER),
            Style::Suv => Some(&shapes::SUV),
            Style::Pickup => Some(&shapes::PICKUP),
            Style::Minivan => Some(&shapes::MINIVAN),
            Style::Van => Some(&shapes::VAN),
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
    (22, [0.86, 0.86, 0.85], 0.0),
    (5, [0.76, 0.75, 0.71], 0.3),
    (21, [0.022, 0.022, 0.026], 0.1),
    (11, [0.15, 0.16, 0.17], 0.8),
    (9, [0.33, 0.34, 0.36], 0.9),
    (10, [0.58, 0.59, 0.61], 1.0),
    (5, [0.035, 0.06, 0.16], 0.6),
    (3, [0.11, 0.24, 0.47], 0.7),
    (1, [0.27, 0.47, 0.57], 0.8),
    (5, [0.5, 0.035, 0.04], 0.2),
    (2, [0.24, 0.025, 0.04], 0.6),
    (2, [0.55, 0.49, 0.39], 0.8),
    (1, [0.23, 0.15, 0.09], 0.7),
    (1, [0.06, 0.15, 0.1], 0.6),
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
/// A pocket in the paint: a shade of its own color.
const POCKET: Skin = Skin(Surface::Paint, [0.5, 0.5, 0.5]);
const PLATE: Skin = Skin(Surface::Plate, [0.72, 0.73, 0.74]);
const GRILLE: Skin = Skin(Surface::Grille, [0.16, 0.16, 0.16]);
const WHEEL: Skin = Skin(Surface::Wheel, [1.0, 1.0, 1.0]);
const HEAD: Skin = Skin(Surface::Head, [1.0, 1.0, 1.0]);
const TAIL: Skin = Skin(Surface::Tail, [0.55, 0.02, 0.02]);
/// A reversing lamp's clear lens, and a reflector.
const CLEAR: Skin = Skin(Surface::Trim, [0.62, 0.63, 0.65]);
const RED: Skin = Skin(Surface::Trim, [0.45, 0.02, 0.02]);
/// A turn signal; on the right side its place is taken by `RIGHT`.
const SIGNAL: Skin = Skin(Surface::Left, [0.55, 0.2, 0.02]);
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

/// Builds a body's skin, cabin, arches, lamps and trim; or, not `near`, the
/// same outline in fewer pieces, for further than the details tell: a
/// plainer section, fewer stations, glass without its frame, and no lips,
/// liners, handles or rails.
fn build(style: Style, near: bool) -> Body {
    let Some(shape) = style.shape() else {
        return truck::build(style, near);
    };
    let ([length, width], fit) = (shape.size, shape.fit());
    let mut body = Body::new(style);
    let side_x = width / 2.0;
    let pairs = |p: &[f32]| p.chunks(2).map(|c| (c[0], c[1])).collect::<Vec<_>>();
    let ends = [pairs(&shape.nose), pairs(&shape.tail)];
    // The points of a side and of an end that further out are left.
    const FEW: [usize; 4] = [0, 1, 3, 5];
    let outlines = if near {
        ends.clone()
    } else {
        ends.clone().map(|end| FEW.map(|k| end[k]).into())
    };
    let mut deck = pairs(shape.deck);
    deck.insert(0, (0.0, ends[0][5].0));
    deck.push((length, ends[1][5].0));
    // The end nearest `s`, how far off it is, and how much of its shape
    // reaches there.
    let toward = |s: f32| {
        let back = s > length / 2.0;
        let e = if back { length - s } else { s }.max(0.0);
        (usize::from(back), e, (1.0 - e / 0.6).max(0.0).powi(2))
    };
    // The ends are drawn in as their outlines say, and bow out in plan.
    let at = |x: f32, y: f32, s: f32| {
        let (end, _, share) = toward(s);
        let set = share * (along(&outlines[end], y) + shape.bow[end] * (x / side_x).powi(2));
        let z = s - length / 2.0;
        Vec3::new(x, y, if end == 0 { z + set } else { z - set }) * fit
    };
    // The sides belly out a little, and the corners are rounded in plan, a
    // quarter circle each, or cut straight further out.
    let half = |s: f32| {
        let (end, e, _) = toward(s);
        let (round, e) = (shape.corner[end], e.min(shape.corner[end]));
        let belly = 0.025 * side_x * (2.0 * s / length - 1.0).powi(2);
        let out = if near {
            (round * round - (round - e) * (round - e)).sqrt()
        } else {
            e
        };
        side_x - belly - round + out
    };
    let (r, arch) = (shape.wheel, shape.wheel + 0.07);
    let over = |s: f32| {
        let tops = shape.axles.iter().map(|&a| {
            let d = (s - a).abs();
            if d < arch {
                r + (arch * arch - d * d).sqrt()
            } else {
                0.0
            }
        });
        tops.fold(0.0, f32::max)
    };
    let ahead_or_behind = |s: f32| s < shape.axles[0] || s > shape.axles[1];
    let roof: Vec<(f32, f32)> = pairs(shape.roof)
        .into_iter()
        .map(|(s, h)| (s, if h > 0.0 { h } else { along(&deck, s) }))
        .collect();
    let (cabin_from, cabin_to) = (roof[0].0, roof[roof.len() - 1].0);
    let in_bed = |s: f32| shape.bed.is_some_and(|(a, b)| a <= s && s <= b);

    // The lower body's left side, (x, y) from the sill's foot tucked under
    // it, out up the door to the shoulder line, where it is widest, and in
    // over the shoulder to the deck's edge. Toward an end its lines run
    // into those of the bumper and the lamps.
    let side = |s: f32| {
        let (w, top, low) = (half(s), along(&deck, s), over(s));
        let (end, _, share) = toward(s);
        let up = |f: f32| shape.clearance + f * (top - shape.clearance);
        let lines = [
            (0.9, shape.clearance),
            (0.945, shape.clearance + 0.07),
            (0.975, up(0.35)),
            (1.0, up(0.72)),
            (0.975, top - 0.04),
        ];
        let lines = lines.iter().zip(&ends[end]);
        let mut pts: Vec<(f32, f32)> = lines
            .map(|(&(x, y), &(to, _))| (x * w, (y + share * (to - y)).max(low)))
            .collect();
        pts.push((0.91 * w, top));
        if !near {
            // The foot, the valance's top, the shoulder and the deck's edge.
            pts = FEW.map(|k| pts[k]).into();
        }
        pts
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
            Some(_) if in_bed(s) && !near => vec![(0.0, top - 0.5)],
            Some(_) if in_bed(s) => vec![(0.86 * w, top), (0.85 * w, top - 0.5), (0.0, top - 0.5)],
            Some(_) if near => vec![
                (0.41 * w, top + 0.015),
                (0.2 * w, top + 0.022),
                (0.0, top + CROWN),
            ],
            _ if near => vec![(0.41 * w, top + 0.015), (0.0, top + CROWN)],
            _ => vec![(0.0, top + CROWN)],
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
    let (corners, steps): (&[f32], usize) = if near {
        (&[0.06, 0.2, 0.45, 1.0], 12)
    } else {
        (&[1.0], 2)
    };
    for f in corners {
        stations.extend([f * shape.corner[0], length - f * shape.corner[1]]);
    }
    // Further out the corners' own stations do for the deck's near them.
    let clear = if near { [0.0; 2] } else { shape.corner };
    let deck_from_to = clear[0]..=length - clear[1] - 0.05;
    let points = deck.iter().map(|p| p.0);
    stations.extend(points.filter(|s| near || deck_from_to.contains(s)));
    for &a in &shape.axles {
        let arc = |k: usize| a - arch * (PI * k as f32 / steps as f32).cos();
        stations.extend((1..steps).map(arc));
        // Upright below the axle's height at either end.
        for d in [-1.0, 1.0] {
            stations.extend([a + d * (arch - 0.002), a + d * (arch + 0.002)]);
        }
    }
    if let Some((a, b)) = shape.bed {
        if near {
            stations.extend([a - 0.005, a + 0.005, b - 0.005, b + 0.005]);
        } else {
            stations.extend([a, b]);
        }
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
    let mut creases = if near { vec![1, 3, 5] } else { vec![1, 3] };
    if shape.bed.is_some() {
        creases.extend([sides, sides + 1]);
    }
    let across: Vec<usize> = creases.iter().map(|&c| n - 1 - c).collect();
    creases.extend(across);
    let middle = at(0.0, shape.clearance + 0.3, length / 2.0);
    body.surface(&rows, &creases, false, middle, |i, k| {
        let s = (stations[i] + stations[i + 1]) / 2.0;
        let k = k.min(n - 2 - k);
        Some(match k {
            0 if shape.clad || ahead_or_behind(s) => BLACK,
            1 if near && ahead_or_behind(s) => shape.bumper,
            k if k + 1 >= sides => match k + 1 - sides {
                _ if (cabin_from..cabin_to).contains(&s) => return None,
                1 if near && in_bed(s) => POCKET,
                _ if in_bed(s) => BLACK,
                _ => BODY,
            },
            _ => BODY,
        })
    });
    // The front and back.
    let across: &[f32] = if near {
        &[-1.0, -0.78, -0.45, 0.0, 0.45, 0.78, 1.0]
    } else {
        &[-1.0, 0.0, 1.0]
    };
    for s in [0.0, length] {
        let pts = side(s);
        let column = |&f: &f32| {
            let crown = |k: usize| {
                if k + 1 == sides {
                    CROWN * (1.0 - f.abs())
                } else {
                    0.0
                }
            };
            let up = pts.iter().enumerate();
            up.map(|(k, &(x, y))| at(f * x, y + crown(k), s)).collect()
        };
        let rows: Vec<Vec<Vec3>> = across.iter().map(column).collect();
        body.surface(&rows, &[1, 2, 3], false, middle, |_, k| {
            Some(match k {
                0 => BLACK,
                1 => shape.bumper,
                _ => BODY,
            })
        });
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
            let t = PI * k as f32 / 12.0;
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
            for k in 0..12 {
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
            let (lip, flare) = if shape.clad {
                (BLACK, 0.075)
            } else {
                (BODY, 0.035)
            };
            let rows: Vec<Vec<Vec3>> = (0..=12)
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

    // The ends' lamps and trim, laid on the skin and round its corners: each
    // column is bent wherever the skin under it is.
    for (end, patches) in [shape.front, shape.back].into_iter().enumerate() {
        let (edge, into) = if end == 0 { (0.0, 1.0) } else { (length, -1.0) };
        let (flat, round) = (half(edge), shape.corner[end]);
        let mut bends: Vec<f32> = across.iter().map(|f| f * flat).collect();
        for s in &stations {
            let e = (s - edge).abs();
            bends.push(if e < round {
                flat + round * (1.0 - e / round).acos()
            } else {
                flat + round * FRAC_PI_2 + e - round
            });
        }
        for (layer, &(skin, columns)) in patches.iter().enumerate() {
            if !near && matches!(skin, POCKET | RED | DARK | CLEAR | CHROME) {
                continue;
            }
            // Further out it clears corners cut straight under it.
            let lift = if near { 0.006 } else { 0.03 } + 0.0008 * layer as f32;
            let columns: Vec<[f32; 3]> = columns.chunks(3).map(|c| [c[0], c[1], c[2]]).collect();
            let (from, to) = (columns[0][0], columns[columns.len() - 1][0]);
            let line = |k: usize| columns.iter().map(|c| (c[0], c[k])).collect::<Vec<_>>();
            let (feet, heads) = (line(1), line(2));
            let mut us: Vec<f32> = columns.iter().map(|c| c[0]).collect();
            us.extend(bends.iter().filter(|&&u| from < u && u < to));
            for sx in [-1.0, 1.0] {
                let skin = if sx > 0.0 && skin == SIGNAL {
                    RIGHT
                } else {
                    skin
                };
                let column = |u: f32| {
                    let turn = ((u - flat) / round).clamp(0.0, FRAC_PI_2);
                    let past = (u - flat - round * FRAC_PI_2).max(0.0);
                    let s = edge + into * (round * (1.0 - turn.cos()) + past);
                    let on = |y: f32| at(sx * skin_x(s, y) * (u / flat).min(1.0), y, s);
                    let (y0, y1) = (along(&feet, u), along(&heads, u));
                    let (foot, head) = (on(y0), on(y1));
                    // Level across the skin, square to the lens.
                    let out = Vec3::new(sx * turn.sin(), 0.0, -into * turn.cos());
                    let up = (head - foot).normalize_or_zero();
                    let normal = (out - up * out.dot(up)).normalize();
                    let uv = |y: f32, v: f32| match skin {
                        GRILLE => Vec2::new(u, y),
                        _ => Vec2::new((u - from) / (to - from), v),
                    };
                    let lifted = [foot, head].map(|p| p + normal * lift);
                    (lifted, normal, [uv(y0, 0.0), uv(y1, 1.0)])
                };
                let columns: Vec<_> = tidy(us.clone(), from, to).into_iter().map(column).collect();
                for pair in columns.windows(2) {
                    let ([a0, a1], an, [au, av]) = pair[0];
                    let ([b0, b1], bn, [bu, bv]) = pair[1];
                    let mut corners = [(a0, an, au), (b0, bn, bu), (b1, bn, bv), (a1, an, av)];
                    if (b0 - a0).cross(a1 - a0).dot(an) < 0.0 {
                        corners.reverse();
                    }
                    let [pts, normals] = [corners.map(|c| c.0), corners.map(|c| c.1)];
                    body.quad(skin, pts, normals, corners.map(|c| c.2));
                }
            }
        }
        // The plate, in a black frame.
        let y = shape.plates[end];
        let flat = |x: f32, h: f32, lift: f32| {
            let corners = [(-x, -h), (x, -h), (x, h), (-x, h)];
            corners.map(|(x, h)| at(x, y + h, edge) - Vec3::Z * into * lift)
        };
        if near {
            body.face(BLACK, &flat(0.167, 0.089, 0.018), -Vec3::Z * into);
        }
        let plate = flat(0.155, 0.077, if near { 0.021 } else { 0.045 });
        body.mapped(PLATE, &plate, |c| UNIT[c], -Vec3::Z * into);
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

    // A handle near the back of each door: a body-colored grip over a dark
    // pocket.
    for sx in [-1.0, 1.0] {
        for (_, to) in shape.doors {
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
    on_wheels(style, true, NEAR_SIDES)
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
/// gaps: where its doors part, and the gate's, as `Shape` has it, and 1 if
/// the gate parts in the middle.
pub fn plan(style: Style) -> [Vec4; 4] {
    let Some(shape) = style.shape() else {
        return truck::plan(style);
    };
    let [length, width] = shape.size;
    let [from, to, top] = style.cabin();
    let pairs: Vec<(f32, f32)> = shape.deck.chunks(2).map(|c| (c[0], c[1])).collect();
    let belt = along(&pairs, shape.glass[0]);
    let fit = shape.fit();
    let half = 0.25 * width * (0.885 + shape.roof_width) * fit.x;
    let [front, rear] = [shape.doors[0], shape.doors[1]];
    let along_car = |s: [f32; 4]| (Vec4::from(s) - length / 2.0) * fit.z;
    let seats = along_car([front.1 - 0.15, rear.1 - 0.15, 0.0, 0.0]);
    let middle = style.kind().size().0 / 2.0;
    let walled = style == Style::Van;
    let second = if walled { NO_ROW } else { seats.y };
    let [x, y0, y1] = shape.gate;
    [
        Vec4::new(from - middle, to - middle, belt + 0.035, top - 0.07),
        Vec4::new(half, seats.x, second, f32::from(walled)),
        along_car([front.0, front.1, rear.0, rear.1]),
        Vec4::new(x * fit.x, y0, y1, f32::from(walled)),
    ]
}

/// Where the shader is told a row of seats stands that is not there.
const NO_ROW: f32 = 99.0;

/// Where a wheel sits on its body, in the car's frame.
#[derive(Clone, Copy, Debug)]
pub struct Wheel {
    pub at: Vec3,
    pub radius: f32,
    /// -1 on the left, 1 on the right.
    pub side: f32,
}

/// Tire width, m, and how many sides a wheel near by has.
const TREAD: f32 = 0.23;
const NEAR_SIDES: usize = 24;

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
    let [length, width] = shape.size;
    let r = shape.wheel;
    let wheel = |k: usize, side: f32| Wheel {
        at: Vec3::new(side * track(width), r, shape.axles[k] - length / 2.0) * shape.fit(),
        radius: r,
        side,
    };
    let base = (shape.axles[1] - shape.axles[0]) * shape.fit().z;
    (
        vec![wheel(0, -1.0), wheel(0, 1.0), wheel(1, -1.0), wheel(1, 1.0)],
        base,
    )
}

/// A wheel centred on its hub with its axle along x. `side` is -1 on the
/// left and 1 on the right.
pub fn wheel_mesh(r: f32, side: f32) -> Mesh {
    let mut body = Body::default();
    wheel(&mut body, r, side, NEAR_SIDES, Vec3::ZERO);
    body.into_mesh()
}

/// A wheel of `n` sides at `at`: a tire with a flat tread and rounded
/// shoulders, and a rim dished in behind a lip, whose spokes the shader
/// draws; fewer than nine sides are only a flat face and the tread below the
/// hub, as the rest is up in the arch.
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
    // A truck's tires are deeper: it stands on small rims.
    let rim = if r > 0.425 { 1.2 } else { 1.0 };
    let first = body.positions.len();
    let shown = |j: usize| fine || (2 * j + 1).abs_diff(n) < n / 2;
    body.surface(&rows, &[3], true, at, |j, _| shown(j).then_some(WHEEL));
    let last = profile.len() - 1;
    let hub = at + Vec3::X * x(if fine { 0.022 } else { 0.003 });
    for j in 0..n {
        let spoke = [hub, rows[j][last], rows[j + 1][last]];
        body.face(WHEEL, &spoke, Vec3::X * side);
    }
    for k in first..body.positions.len() {
        let p = Vec3::from(body.positions[k]) - at;
        body.uvs[k] = [p.z / r * rim, p.y / r * rim];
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
                lo.y >= 0.0 && hi.y > 1.4 && hi.y < 2.5,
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
            assert!(n <= 3_600 && f <= 590, "{style:?}: {n} near, {f} far");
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
