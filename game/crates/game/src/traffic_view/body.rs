//! Generic car bodies built in code, one set of meshes per body style: a
//! lofted lower body and cabin, lamps and plates, and no badges, plus wheels
//! drawn on their own so they can turn. Body meshes are in the car's frame:
//! x right, y up from the ground, z back, with the middle of the box at z = 0.

use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use pitstop_traffic::Kind;
use std::f32::consts::TAU;

/// The parts of a body that take different materials.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Paint,
    Glass,
    Trim,
    Plate,
    Head,
    Tail,
    Left,
    Right,
}

pub const PARTS: [Part; 8] = [
    Part::Paint,
    Part::Glass,
    Part::Trim,
    Part::Plate,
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

/// A body's outline. Distances run back from the front of the box, in meters.
struct Shape {
    kind: Kind,
    wheel: f32,
    axles: [f32; 2],
    /// Height of the sills and bumpers' lower edge.
    clearance: f32,
    /// The top of the lower body, hood to trunk or bed, as pairs of distance
    /// and height.
    deck: &'static [f32],
    /// The top of the cabin, the same way; a height of 0 sits on the deck.
    roof: &'static [f32],
    /// The roof's half-width as a share of the body's.
    roof_width: f32,
    /// The middle of each pillar between side windows.
    pillars: &'static [f32],
    /// Side windows stop here, as on a panel van.
    glass_end: f32,
    /// The open bed of a pickup.
    bed: Option<(f32, f32)>,
    /// Tail lamp: inset from the side, middle height, width and height.
    tail: [f32; 4],
}

const SEDAN: Shape = Shape {
    kind: Kind::Sedan,
    wheel: 0.32,
    axles: [0.95, 3.75],
    clearance: 0.2,
    deck: &[
        0.0, 0.66, 0.15, 0.76, 0.7, 0.84, 1.6, 0.92, 3.9, 0.97, 4.5, 0.99, 4.64, 0.95, 4.7, 0.86,
    ],
    roof: &[
        1.6, 0.0, 2.3, 1.38, 2.5, 1.43, 3.1, 1.43, 3.3, 1.39, 4.0, 0.0,
    ],
    roof_width: 0.74,
    pillars: &[2.8],
    glass_end: 9.0,
    bed: None,
    tail: [0.05, 0.77, 0.36, 0.14],
};

const HATCHBACK: Shape = Shape {
    kind: Kind::Hatchback,
    wheel: 0.31,
    axles: [0.82, 3.42],
    clearance: 0.19,
    deck: &[
        0.0, 0.64, 0.14, 0.74, 0.64, 0.83, 1.33, 0.91, 4.07, 0.98, 4.23, 0.96, 4.3, 0.9,
    ],
    roof: &[
        1.33, 0.0, 2.01, 1.42, 2.2, 1.47, 3.52, 1.46, 3.7, 1.4, 4.2, 0.0,
    ],
    roof_width: 0.75,
    pillars: &[2.7],
    glass_end: 9.0,
    bed: None,
    tail: [0.04, 0.8, 0.28, 0.14],
};

const SUV: Shape = Shape {
    kind: Kind::Suv,
    wheel: 0.37,
    axles: [1.0, 3.85],
    clearance: 0.3,
    deck: &[
        0.0, 0.82, 0.15, 0.94, 0.7, 1.02, 1.5, 1.08, 4.7, 1.12, 4.84, 1.08, 4.9, 1.02,
    ],
    roof: &[
        1.5, 0.0, 2.15, 1.66, 2.35, 1.71, 4.4, 1.71, 4.6, 1.66, 4.82, 0.0,
    ],
    roof_width: 0.8,
    pillars: &[2.95, 3.85],
    glass_end: 9.0,
    bed: None,
    tail: [0.05, 0.88, 0.2, 0.24],
};

const PICKUP: Shape = Shape {
    kind: Kind::Pickup,
    wheel: 0.39,
    axles: [1.0, 4.45],
    clearance: 0.33,
    deck: &[
        0.0, 0.92, 0.15, 1.04, 0.7, 1.12, 1.55, 1.16, 5.5, 1.16, 5.6, 1.1,
    ],
    roof: &[
        1.55, 0.0, 2.2, 1.84, 2.38, 1.88, 3.3, 1.88, 3.42, 1.83, 3.46, 0.0,
    ],
    roof_width: 0.78,
    pillars: &[2.82],
    glass_end: 9.0,
    bed: Some((3.5, 5.52)),
    tail: [0.04, 0.9, 0.14, 0.34],
};

const VAN: Shape = Shape {
    kind: Kind::Van,
    wheel: 0.35,
    axles: [1.0, 4.35],
    clearance: 0.3,
    deck: &[
        0.0, 0.86, 0.15, 0.98, 0.5, 1.08, 0.9, 1.13, 5.12, 1.15, 5.2, 1.12,
    ],
    roof: &[
        0.9, 0.0, 1.5, 1.85, 1.7, 1.98, 5.0, 1.98, 5.12, 1.94, 5.16, 0.0,
    ],
    roof_width: 0.86,
    pillars: &[],
    glass_end: 2.3,
    bed: None,
    tail: [0.04, 0.8, 0.14, 0.4],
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

/// Triangles for one material, with a normal per face.
#[derive(Default)]
struct Builder {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    indices: Vec<u32>,
    /// Per-vertex colors, set from `tint`, for meshes drawn in one material.
    colors: Option<Vec<[f32; 4]>>,
    tint: [f32; 4],
}

impl Builder {
    /// A flat convex polygon, its corners in order, turned to face `out`.
    fn face(&mut self, pts: &[Vec3], out: Vec3) {
        let n: Vec3 = (0..pts.len())
            .map(|i| pts[i].cross(pts[(i + 1) % pts.len()]))
            .sum();
        if n.length_squared() < 1e-10 {
            return;
        }
        let flip = n.dot(out) < 0.0;
        let normal = if flip { -n } else { n }.normalize();
        let base = self.positions.len() as u32;
        for p in pts {
            self.positions.push(p.to_array());
            self.normals.push(normal.to_array());
            if let Some(colors) = &mut self.colors {
                colors.push(self.tint);
            }
        }
        for k in 1..pts.len() as u32 - 1 {
            let (b, c) = if flip { (k + 1, k) } else { (k, k + 1) };
            self.indices.extend([base, base + b, base + c]);
        }
    }

    fn cuboid(&mut self, lo: Vec3, hi: Vec3) {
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
                self.face(&quad, out);
            }
        }
    }

    fn into_mesh(self) -> Option<Mesh> {
        (!self.indices.is_empty()).then(|| {
            let mesh = Mesh::new(
                PrimitiveTopology::TriangleList,
                RenderAssetUsages::default(),
            )
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
            .with_inserted_indices(Indices::U32(self.indices));
            match self.colors {
                Some(colors) => mesh.with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors),
                None => mesh,
            }
        })
    }
}

/// The meshes of one body style, by part.
pub fn meshes(style: Style) -> Vec<(Part, Mesh)> {
    let shape = style.shape();
    let (length, width) = shape.kind.size();
    let mut parts: Vec<Builder> = PARTS.iter().map(|_| Builder::default()).collect();
    let at = |x: f32, y: f32, s: f32| Vec3::new(x, y, s - length / 2.0);
    // Corners rounded in plan over the last 0.35 m at each end.
    let half = |s: f32| {
        let d = (s.min(length - s) / 0.35).min(1.0);
        width / 2.0 * (1.0 - 0.14 * (1.0 - d) * (1.0 - d))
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

    // Where the body changes, plus a station every 10 cm.
    let mut stations: Vec<f32> = (0..=(length * 10.0) as u32)
        .map(|k| k as f32 / 10.0)
        .collect();
    stations.extend(deck.iter().chain(&roof).map(|p| p.0));
    stations.extend(shape.pillars.iter().flat_map(|&p| [p - 0.05, p + 0.05]));
    let arches = |a: f32| [a - arch, a - arch + 0.01, a + arch - 0.01, a + arch];
    stations.extend(shape.axles.iter().flat_map(|&a| arches(a)));
    stations.extend(shape.bed.iter().flat_map(|&(a, b)| [a, b]));
    stations.extend([shape.glass_end, length]);
    stations.retain(|s| (0.0..=length).contains(s));
    stations.sort_by(f32::total_cmp);
    stations.dedup_by(|a, b| (*a - *b).abs() < 0.005);

    // The lower body: sill, widest line, shoulder and deck edge on each side.
    let lower = |s: f32| {
        let (w, top, low) = (half(s), along(&deck, s), bottom(s));
        let mid = (shape.clearance + 0.45 * (top - shape.clearance)).max(low);
        let shoulder = (top - 0.07).max(mid);
        let side = [
            (0.96 * w, low),
            (w, mid),
            (0.985 * w, shoulder),
            (0.9 * w, top),
        ];
        let left = side.iter().map(|&(x, y)| at(-x, y, s));
        let right = side.iter().rev().map(|&(x, y)| at(x, y, s));
        left.chain(right).collect::<Vec<_>>()
    };
    // The cabin: belt line, roof edge and the strips that frame the glass.
    let cabin = |s: f32| {
        let (w, belt, top) = (half(s), along(&deck, s), along(&roof, s));
        let (wb, wr) = (0.88 * w, shape.roof_width * w);
        [
            at(-wb, belt, s),
            at(-wr, top, s),
            at(-wr + 0.07, top, s),
            at(wr - 0.07, top, s),
            at(wr, top, s),
            at(wb, belt, s),
        ]
    };
    for pair in stations.windows(2) {
        let (s0, s1) = (pair[0], pair[1]);
        let mid_s = (s0 + s1) / 2.0;
        let (a, c) = (lower(s0), lower(s1));
        let axis = at(0.0, (shape.clearance + along(&deck, mid_s)) / 2.0, mid_s);
        let in_bed = shape.bed.is_some_and(|(x, y)| x <= s0 && s1 <= y);
        for k in 0..a.len() - 1 {
            let quad = [a[k], c[k], c[k + 1], a[k + 1]];
            let part = if k == 3 && in_bed {
                Part::Trim
            } else {
                Part::Paint
            };
            let middle = quad.iter().sum::<Vec3>() / 4.0;
            parts[part as usize].face(&quad, middle - axis);
        }
        if s0 < cabin_from || s1 > cabin_to {
            continue;
        }
        let (a, c) = (cabin(s0), cabin(s1));
        let rise = (along(&roof, s1) - along(&roof, s0)).abs() / (s1 - s0);
        let pillar = shape.pillars.iter().any(|&p| (mid_s - p).abs() < 0.05);
        let axis = at(0.0, (a[0].y + a[1].y) / 2.0, mid_s);
        for k in 0..a.len() - 1 {
            let part = match k {
                0 | 4 if pillar => Part::Trim,
                0 | 4 if mid_s > shape.glass_end => Part::Paint,
                0 | 4 => Part::Glass,
                2 if rise > 0.3 => Part::Glass,
                _ => Part::Paint,
            };
            let quad = [a[k], c[k], c[k + 1], a[k + 1]];
            let middle = quad.iter().sum::<Vec3>() / 4.0;
            parts[part as usize].face(&quad, middle - axis);
        }
    }
    // Front and back.
    for (s, out) in [(0.0, -Vec3::Z), (length, Vec3::Z)] {
        let ring = lower(s);
        let middle = ring.iter().sum::<Vec3>() / ring.len() as f32;
        for k in 0..ring.len() {
            parts[Part::Paint as usize].face(&[middle, ring[k], ring[(k + 1) % ring.len()]], out);
        }
    }

    for &a in &shape.axles {
        for side in [-1.0, 1.0] {
            // A dark well behind the wheel, so the arch never shows daylight.
            let x = side * (half(a) - 0.32);
            let well = [
                at(x, 0.05, a - arch),
                at(x, 0.05, a + arch),
                at(x, r + arch, a + arch),
                at(x, r + arch, a - arch),
            ];
            parts[Part::Trim as usize].face(&well, Vec3::X * side);
        }
    }

    let mut b = |part: Part, lo: Vec3, hi: Vec3| parts[part as usize].cuboid(lo, hi);
    let (front, back) = (-length / 2.0, length / 2.0);
    let nose = along(&deck, 0.0);
    let (we, wt) = (half(0.0), half(length));
    let low = shape.clearance;
    // Head lamps, grille, front signals, plate and bumper.
    for side in [-1.0, 1.0] {
        let x = |a: f32, b: f32| (side * a).min(side * b)..=(side * a).max(side * b);
        let (lx, rx) = (x(we - 0.48, we - 0.08), x(we - 0.3, we - 0.08));
        b(
            Part::Head,
            Vec3::new(*lx.start(), nose - 0.16, front - 0.015),
            Vec3::new(*lx.end(), nose + 0.02, front + 0.12),
        );
        let signal = if side < 0.0 { Part::Left } else { Part::Right };
        b(
            signal,
            Vec3::new(*rx.start(), nose - 0.25, front - 0.015),
            Vec3::new(*rx.end(), nose - 0.18, front + 0.05),
        );
        let [inset, mid, w, h] = shape.tail;
        let tx = x(wt - inset - w, wt - inset);
        b(
            Part::Tail,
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
            Part::Paint,
            Vec3::new(*mx.start(), belt + 0.06, foot - length / 2.0),
            Vec3::new(*mx.end(), belt + 0.2, foot + 0.1 - length / 2.0),
        );
    }
    let grille = (we - 0.5).max(0.2);
    b(
        Part::Trim,
        Vec3::new(-grille, nose - 0.22, front - 0.01),
        Vec3::new(grille, nose - 0.05, front + 0.05),
    );
    for (z, w, plate_y) in [(front, we, low + 0.2), (back, wt, low + 0.3)] {
        b(
            Part::Trim,
            Vec3::new(-0.96 * w, low, z - 0.02),
            Vec3::new(0.96 * w, low + 0.08, z + 0.02),
        );
        b(
            Part::Plate,
            Vec3::new(-0.155, plate_y - 0.075, z - 0.025),
            Vec3::new(0.155, plate_y + 0.075, z + 0.025),
        );
    }

    PARTS
        .iter()
        .zip(parts)
        .filter_map(|(&part, builder)| builder.into_mesh().map(|mesh| (part, mesh)))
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

/// The four wheels of a body style, front left, front right, rear left and
/// rear right, and the distance between its axles.
pub fn wheels(style: Style) -> ([Wheel; 4], f32) {
    let shape = style.shape();
    let (length, width) = shape.kind.size();
    let r = shape.wheel;
    let wheel = |k: usize, side: f32| Wheel {
        // Tucked just inside the body's side.
        at: Vec3::new(
            side * (0.96 * width / 2.0 - 0.03 - TREAD / 2.0),
            r,
            shape.axles[k] - length / 2.0,
        ),
        radius: r,
        side,
    };
    let base = shape.axles[1] - shape.axles[0];
    (
        [wheel(0, -1.0), wheel(0, 1.0), wheel(1, -1.0), wheel(1, 1.0)],
        base,
    )
}

/// A wheel centred on its hub with its axle along x: tread and outer
/// sidewall in rubber, a dished disc with darker spokes and hub, colored by
/// vertex for one shared material. `side` is -1 on the left and 1 on the right.
pub fn wheel_mesh(r: f32, side: f32) -> Mesh {
    const N: u32 = 15;
    let (outer, inner) = (side * TREAD / 2.0, -side * TREAD / 2.0);
    let ring = |x: f32, rad: f32, j: u32| {
        let a = j as f32 * TAU / N as f32;
        Vec3::new(x, rad * a.cos(), rad * a.sin())
    };
    let (rim, hub) = (0.64 * r, 0.22 * r);
    let face = outer - side * 0.015;
    let dish = Vec3::new(outer - side * 0.05, 0.0, 0.0);
    let mut b = Builder {
        colors: Some(Vec::new()),
        ..default()
    };
    let rubber = [0.02, 0.02, 0.02, 1.0];
    let silver = [0.55, 0.56, 0.58, 1.0];
    let dark = [0.1, 0.1, 0.11, 1.0];
    for j in 0..N {
        let mid = (j as f32 + 0.5) * TAU / N as f32;
        let radial = Vec3::new(0.0, mid.cos(), mid.sin());
        b.tint = rubber;
        b.face(
            &[
                ring(outer, r, j),
                ring(outer, r, j + 1),
                ring(inner, r, j + 1),
                ring(inner, r, j),
            ],
            radial,
        );
        b.face(
            &[
                ring(outer, r, j),
                ring(outer, rim, j),
                ring(outer, rim, j + 1),
                ring(outer, r, j + 1),
            ],
            Vec3::X * side,
        );
        // Dark gaps between five spokes, so the turning shows.
        b.tint = if j % 3 == 0 { dark } else { silver };
        b.face(
            &[
                ring(face, rim, j),
                ring(face, hub, j),
                ring(face, hub, j + 1),
                ring(face, rim, j + 1),
            ],
            Vec3::X * side + radial * 0.3,
        );
        b.tint = dark;
        b.face(
            &[dish, ring(face, hub, j), ring(face, hub, j + 1)],
            Vec3::X * side,
        );
    }
    b.into_mesh().expect("a wheel has faces")
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::mesh::VertexAttributeValues;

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
            for (part, mesh) in &meshes {
                let Some(VertexAttributeValues::Float32x3(ps)) =
                    mesh.attribute(Mesh::ATTRIBUTE_POSITION)
                else {
                    panic!("{style:?} {part:?} has no positions");
                };
                for p in ps {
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
        // The rim faces out on each side's wheel.
        for side in [-1.0, 1.0] {
            let mesh = wheel_mesh(0.3, side);
            let Some(VertexAttributeValues::Float32x3(ps)) =
                mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            else {
                panic!("no positions");
            };
            let outermost = ps.iter().map(|p| p[0] * side).fold(f32::MIN, f32::max);
            assert!((outermost - TREAD / 2.0).abs() < 1e-5);
        }
    }
}
