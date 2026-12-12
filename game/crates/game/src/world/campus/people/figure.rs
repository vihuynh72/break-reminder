//! The figures people are drawn as: bodies made of rings, skinned to the
//! bones of `gait`, each in its own outfit, with a coarser one for a
//! distance. Every figure is `TALL` and is scaled to the person.

use super::gait::*;
use bevy::{
    asset::RenderAssetUsages,
    math::{Vec2, Vec3},
    mesh::{Indices, PrimitiveTopology, VertexAttributeValues},
    prelude::*,
};
use std::f32::consts::TAU;

/// How many outfits there are.
pub const OUTFITS: usize = 64;

/// A body's vertices, each following up to two bones.
#[derive(Default)]
pub(super) struct Skin {
    positions: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
    joints: Vec<[u16; 4]>,
    weights: Vec<[f32; 4]>,
    indices: Vec<u32>,
}

/// A ring of a tube: its middle, its half sizes across, its color, and
/// the bones it follows with the first one's share.
#[derive(Clone, Copy)]
pub(super) struct Ring {
    at: Vec3,
    size: Vec2,
    color: [f32; 4],
    bones: (usize, usize, f32),
}

pub(super) fn ring(at: Vec3, size: Vec2, color: [f32; 4], bone: usize) -> Ring {
    Ring {
        at,
        size,
        color,
        bones: (bone, bone, 1.0),
    }
}

impl Skin {
    /// A tube through `rings`, each of `sides` points: rings lying level
    /// (`upright`) or standing across z.
    pub(super) fn tube(&mut self, rings: &[Ring], sides: usize, upright: bool) {
        let first = self.positions.len() as u32;
        for r in rings {
            for s in 0..sides {
                let (sin, cos) = (TAU * s as f32 / sides as f32).sin_cos();
                let (a, b) = (cos * r.size.x, sin * r.size.y);
                let p = r.at
                    + if upright {
                        Vec3::new(a, 0.0, b)
                    } else {
                        Vec3::new(a, b, 0.0)
                    };
                self.positions.push(p.into());
                self.colors.push(r.color);
                let (j, k, w) = r.bones;
                self.joints.push([j as u16, k as u16, 0, 0]);
                self.weights.push([w, 1.0 - w, 0.0, 0.0]);
            }
        }
        let (start, end) = (rings[0].at, rings[rings.len() - 1].at);
        // Faces turn outward for tubes going up, or toward -z.
        let flip = if upright {
            end.y < start.y
        } else {
            end.z > start.z
        };
        let n = sides as u32;
        for k in 0..rings.len() as u32 - 1 {
            for s in 0..n {
                let a = first + k * n + s;
                let b = first + k * n + (s + 1) % n;
                let (c, d) = (b + n, a + n);
                if flip {
                    self.indices.extend([a, c, d, a, b, c]);
                } else {
                    self.indices.extend([a, d, c, a, c, b]);
                }
            }
        }
    }

    /// An ellipsoid round `at`, its rings from `from` to `to` degrees of
    /// latitude, each point lifted to no lower than `floor` of its z.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn ball(
        &mut self,
        at: Vec3,
        size: Vec3,
        (from, to): (f32, f32),
        rings: usize,
        sides: usize,
        color: [f32; 4],
        bone: usize,
        floor: impl Fn(f32) -> f32,
    ) {
        let first = self.positions.len();
        let rings: Vec<Ring> = (0..rings)
            .map(|k| {
                let lat = (from + (to - from) * k as f32 / (rings - 1) as f32).to_radians();
                let middle = at + Vec3::Y * size.y * lat.sin();
                ring(
                    middle,
                    Vec2::new(size.x, size.z) * lat.cos().max(0.02),
                    color,
                    bone,
                )
            })
            .collect();
        self.tube(&rings, sides, true);
        for p in &mut self.positions[first..] {
            p[1] = p[1].max(floor(p[2]));
        }
    }

    /// A wheel's tire: a ring of `radius` about an axle along x through
    /// `at`, `tire` thick, in `around` pieces of `sides` points.
    pub(super) fn wheel(
        &mut self,
        at: Vec3,
        radius: f32,
        tire: f32,
        color: [f32; 4],
        around: usize,
        sides: usize,
    ) {
        let first = self.positions.len() as u32;
        for k in 0..around {
            let (sa, ca) = (TAU * k as f32 / around as f32).sin_cos();
            let out = Vec3::new(0.0, sa, ca);
            for s in 0..sides {
                let (ss, cs) = (TAU * s as f32 / sides as f32).sin_cos();
                let p = at + out * (radius + tire * cs) + Vec3::X * tire * ss;
                self.positions.push(p.into());
                self.colors.push(color);
                self.joints.push([0; 4]);
                self.weights.push([1.0, 0.0, 0.0, 0.0]);
            }
        }
        let (n, m) = (around as u32, sides as u32);
        for k in 0..n {
            for s in 0..m {
                let a = first + k * m + s;
                let b = first + k * m + (s + 1) % m;
                let c = first + (k + 1) % n * m + (s + 1) % m;
                let d = first + (k + 1) % n * m + s;
                self.indices.extend([a, b, c, a, c, d]);
            }
        }
    }

    pub(super) fn into_mesh(self) -> Mesh {
        let mut normals = vec![Vec3::ZERO; self.positions.len()];
        for t in self.indices.chunks(3) {
            let [a, b, c] = [0, 1, 2].map(|k| Vec3::from(self.positions[t[k] as usize]));
            let n = (b - a).cross(c - a);
            for &i in t {
                normals[i as usize] += n;
            }
        }
        let normals: Vec<[f32; 3]> = normals
            .into_iter()
            .map(|n| n.normalize_or(Vec3::Y).into())
            .collect();
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
        .with_inserted_attribute(
            Mesh::ATTRIBUTE_JOINT_INDEX,
            VertexAttributeValues::Uint16x4(self.joints),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT, self.weights)
        .with_inserted_indices(Indices::U32(self.indices))
    }
}

/// A steady stream of rolls from one seed.
pub(super) struct Dice(pub(super) u64);

impl Dice {
    pub(super) fn roll(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) >> 40) as f32 / (1u64 << 24) as f32
    }

    /// One of `items`, by how often each is seen.
    pub(super) fn pick<T: Copy>(&mut self, items: &[(u32, T)]) -> T {
        let total: u32 = items.iter().map(|i| i.0).sum();
        let mut roll = (self.roll() * total as f32) as u32;
        for &(n, item) in items {
            if roll < n {
                return item;
            }
            roll -= n;
        }
        items[items.len() - 1].1
    }
}

pub(super) fn rgb(r: f32, g: f32, b: f32) -> [f32; 4] {
    Color::srgb(r, g, b).to_linear().to_f32_array()
}

const SKIN: &[(u32, [f32; 3])] = &[
    (2, [0.94, 0.78, 0.66]),
    (3, [0.88, 0.70, 0.56]),
    (3, [0.80, 0.61, 0.46]),
    (3, [0.70, 0.51, 0.36]),
    (2, [0.58, 0.40, 0.28]),
    (2, [0.45, 0.30, 0.20]),
    (1, [0.33, 0.22, 0.15]),
];
const HAIR: &[(u32, [f32; 3])] = &[
    (9, [0.04, 0.035, 0.03]),
    (5, [0.11, 0.07, 0.045]),
    (3, [0.24, 0.15, 0.08]),
    (1, [0.55, 0.43, 0.26]),
    (1, [0.30, 0.12, 0.07]),
];
/// Shirts, hoodies and jackets; the university's blue and gold among them.
const TOPS: &[(u32, [f32; 3])] = &[
    (6, [0.05, 0.05, 0.055]),
    (5, [0.84, 0.84, 0.82]),
    (4, [0.42, 0.42, 0.44]),
    (3, [0.18, 0.18, 0.2]),
    (3, [0.07, 0.09, 0.2]),
    (2, [0.0, 0.33, 0.63]),
    (1, [0.9, 0.65, 0.13]),
    (2, [0.34, 0.07, 0.1]),
    (1, [0.1, 0.24, 0.15]),
    (2, [0.68, 0.6, 0.48]),
    (1, [0.55, 0.68, 0.82]),
    (1, [0.85, 0.6, 0.65]),
    (1, [0.34, 0.34, 0.2]),
    (1, [0.58, 0.1, 0.1]),
];
const BOTTOMS: &[(u32, [f32; 3])] = &[
    (5, [0.24, 0.31, 0.47]),
    (4, [0.11, 0.14, 0.23]),
    (5, [0.05, 0.05, 0.06]),
    (2, [0.58, 0.51, 0.39]),
    (2, [0.38, 0.38, 0.4]),
    (1, [0.45, 0.54, 0.66]),
];
const SHOES: &[(u32, [f32; 3])] = &[
    (6, [0.86, 0.86, 0.84]),
    (4, [0.06, 0.06, 0.06]),
    (2, [0.42, 0.42, 0.42]),
    (1, [0.62, 0.52, 0.4]),
];
const BAGS: &[(u32, [f32; 3])] = &[
    (6, [0.05, 0.05, 0.05]),
    (2, [0.08, 0.1, 0.2]),
    (2, [0.25, 0.25, 0.27]),
    (1, [0.12, 0.22, 0.14]),
    (1, [0.32, 0.08, 0.1]),
    (1, [0.85, 0.62, 0.15]),
    (1, [0.55, 0.45, 0.32]),
];

#[derive(Clone, Copy, PartialEq)]
enum Hair {
    Short,
    Buzz,
    Long,
    Tail,
    Bun,
    Cap,
}

/// Outfit `n`'s frame, and its figure near (`fine`) or at a distance.
pub fn figure(n: usize, fine: bool) -> (Frame, Mesh) {
    let mut dice = Dice(n as u64 * 7919 + 17);
    let d = &mut dice;
    let woman = d.roll() < 0.5;
    let build = [0.92, 1.0, 1.0, 1.1][(d.roll() * 4.0) as usize % 4];
    let frame = Frame {
        hips: if woman { 0.088 } else { 0.085 },
        shoulders: if woman { 0.172 } else { 0.195 } * (0.5 + 0.5 * build),
    };
    let skin = d.pick(SKIN);
    let skin = rgb(skin[0], skin[1], skin[2]);
    let pick = |d: &mut Dice, from: &[(u32, [f32; 3])]| {
        let c = d.pick(from);
        rgb(c[0], c[1], c[2])
    };
    let (hair, top, bottom, shoe, bag) = (
        pick(d, HAIR),
        pick(d, TOPS),
        pick(d, BOTTOMS),
        pick(d, SHOES),
        pick(d, BAGS),
    );
    let style = if woman {
        d.pick(&[
            (9, Hair::Long),
            (5, Hair::Tail),
            (3, Hair::Bun),
            (3, Hair::Short),
        ])
    } else {
        d.pick(&[
            (13, Hair::Short),
            (3, Hair::Buzz),
            (2, Hair::Cap),
            (1, Hair::Long),
        ])
    };
    let sleeves = d.roll() < 0.5;
    let hoodie = sleeves && d.roll() < 0.5;
    let shorts = d.roll() < if woman { 0.15 } else { 0.22 };
    let carry = d.roll();
    let sides = |n: usize| if fine { n } else { (n * 3 / 5).max(4) };
    let mut s = Skin::default();
    let g = build;

    // The trunk, from the seat to the neck.
    let (hip, waist, chest) = if woman {
        (0.165, 0.125, 0.152)
    } else {
        (0.15, 0.14, 0.168)
    };
    let t = |y: f32, w: f32, depth: f32, z: f32, color, bones| Ring {
        at: Vec3::new(0.0, y, z),
        size: Vec2::new(w * g, depth * g),
        color,
        bones,
    };
    let (p, c) = (PELVIS, CHEST);
    s.tube(
        &[
            t(0.83, 0.06, 0.05, 0.01, bottom, (p, p, 1.0)),
            t(0.86, 0.11, 0.085, 0.012, bottom, (p, p, 1.0)),
            t(0.92, hip, 0.105, 0.015, bottom, (p, p, 1.0)),
            t(0.99, hip * 0.96, 0.1, 0.01, bottom, (p, p, 1.0)),
            t(1.03, waist, 0.095, 0.0, bottom, (p, c, 0.7)),
            t(1.03, waist + 0.004, 0.097, 0.0, top, (p, c, 0.7)),
            t(1.1, waist + 0.004, 0.097, 0.0, top, (p, c, 0.4)),
            t(1.22, chest * 0.96, 0.105, -0.01, top, (c, c, 1.0)),
            t(1.32, chest, 0.11, -0.012, top, (c, c, 1.0)),
            t(
                1.4,
                frame.shoulders / g + 0.015,
                0.094,
                0.0,
                top,
                (c, c, 1.0),
            ),
            t(
                1.45,
                frame.shoulders / g * 0.6,
                0.075,
                0.01,
                top,
                (c, c, 1.0),
            ),
            t(1.475, 0.055, 0.05, 0.01, top, (c, c, 1.0)),
        ],
        sides(10),
        true,
    );
    if hoodie {
        // The hood bunched behind the neck.
        let at = |y, w, z| ring(Vec3::new(0.0, y, z), Vec2::new(w, 0.04), top, CHEST);
        s.tube(
            &[
                at(1.38, 0.05, 0.08),
                at(1.43, 0.1, 0.075),
                at(1.5, 0.07, 0.06),
            ],
            sides(8),
            true,
        );
    }
    // Neck and head.
    let neck = |y, r, bones| Ring {
        at: Vec3::new(0.0, y, 0.01),
        size: Vec2::splat(r),
        color: skin,
        bones,
    };
    s.tube(
        &[
            neck(1.44, 0.05, (CHEST, HEAD, 0.5)),
            neck(1.5, 0.046, (HEAD, HEAD, 1.0)),
            neck(1.53, 0.045, (HEAD, HEAD, 1.0)),
        ],
        sides(8),
        true,
    );
    let head = Vec3::new(0.0, 1.595, 0.0);
    s.ball(
        head,
        Vec3::new(0.075, 0.105, 0.092),
        (-85.0, 88.0),
        7,
        sides(10),
        skin,
        HEAD,
        |_| 0.0,
    );
    if fine {
        face(&mut s, skin, hair);
    }
    hairdo(&mut s, style, hair, bag, sides(10));

    // Arms, hanging: sleeves short or long, hands open at the sides.
    for (k, side) in [-1.0f32, 1.0].into_iter().enumerate() {
        let (u, f) = (UPPER_ARM[k], FOREARM[k]);
        let x = side * frame.shoulders;
        let cuff = if sleeves { 0.9 } else { 1.27 };
        let wear = |y: f32| if y > cuff { top } else { skin };
        let sleeve = |y: f32| if y > cuff { 0.006 } else { 0.0 };
        let a = |y: f32, r: f32, color, bones| Ring {
            at: Vec3::new(x, y, 0.0),
            size: Vec2::splat(r * g),
            color,
            bones,
        };
        let mut rings = vec![
            a(1.47, 0.045, top, (u, u, 1.0)),
            a(1.4, 0.048 + sleeve(1.4), wear(1.4), (u, u, 1.0)),
            a(1.27, 0.043 + 0.006, top, (u, u, 1.0)),
        ];
        if !sleeves {
            rings.push(a(1.27, 0.042, skin, (u, u, 1.0)));
        }
        rings.extend([
            a(1.15, 0.038 + sleeve(1.15), wear(1.15), (u, f, 0.5)),
            a(1.02, 0.035 + sleeve(1.02), wear(1.02), (f, f, 1.0)),
            a(0.9, 0.029 + sleeve(0.95), wear(0.95), (f, f, 1.0)),
            a(0.9, 0.027, skin, (f, f, 1.0)),
        ]);
        s.tube(&rings, sides(8), true);
        let hand = |y: f32, w: f32, d: f32| ring(Vec3::new(x, y, 0.0), Vec2::new(w, d), skin, f);
        s.tube(
            &[
                hand(0.895, 0.02, 0.027),
                hand(0.86, 0.016, 0.037),
                hand(0.79, 0.014, 0.035),
                hand(0.745, 0.01, 0.024),
                hand(0.735, 0.003, 0.008),
            ],
            sides(6),
            true,
        );
    }

    // Legs, in trousers or shorts, and shoes.
    for (k, side) in [-1.0f32, 1.0].into_iter().enumerate() {
        let (th, sh, ft) = (THIGH[k], SHIN[k], FOOT[k]);
        let x = side * frame.hips;
        let hem = if shorts { 0.6 } else { 0.1 };
        let wear = |y: f32| if y > hem { bottom } else { skin };
        let l = |y: f32, r: f32, bones| Ring {
            at: Vec3::new(x, y, 0.0),
            size: Vec2::new(r * g, r * g * 1.04),
            color: wear(y),
            bones,
        };
        let mut rings = vec![
            l(0.96, 0.088, (th, th, 1.0)),
            l(0.84, 0.08, (th, th, 1.0)),
            l(0.7, 0.066, (th, th, 1.0)),
        ];
        if shorts {
            rings.push(l(0.61, 0.063, (th, th, 1.0)));
            rings.push(Ring {
                color: skin,
                ..l(0.6, 0.058, (th, th, 1.0))
            });
        }
        rings.extend([
            l(0.52, 0.052, (th, sh, 0.5)),
            l(0.4, 0.055, (sh, sh, 1.0)),
            l(0.25, 0.042, (sh, sh, 1.0)),
            l(0.12, 0.037, (sh, sh, 1.0)),
            l(0.08, 0.032, (sh, sh, 1.0)),
        ]);
        s.tube(&rings, sides(8), true);
        let o =
            |z: f32, w: f32, h: f32, y: f32| ring(Vec3::new(x, y, z), Vec2::new(w, h), shoe, ft);
        s.tube(
            &[
                o(0.072, 0.015, 0.015, 0.04),
                o(0.06, 0.038, 0.042, 0.045),
                o(0.0, 0.046, 0.055, 0.055),
                o(-0.07, 0.05, 0.04, 0.04),
                o(-0.14, 0.044, 0.028, 0.028),
                o(-0.172, 0.022, 0.014, 0.016),
                o(-0.18, 0.004, 0.004, 0.016),
            ],
            sides(8),
            false,
        );
    }

    // What they carry.
    if carry < 0.55 {
        let b = |z: f32, w: f32, h: f32| ring(Vec3::new(0.0, 1.21, z), Vec2::new(w, h), bag, CHEST);
        s.tube(
            &[
                b(0.27, 0.06, 0.09),
                b(0.255, 0.115, 0.17),
                b(0.2, 0.14, 0.2),
                b(0.12, 0.135, 0.19),
                b(0.095, 0.11, 0.16),
            ],
            sides(8),
            false,
        );
        // The straps over the front of the shoulders.
        for side in [-1.0f32, 1.0] {
            let strap = |y: f32, z: f32| {
                ring(
                    Vec3::new(side * 0.085, y, z),
                    Vec2::new(0.022, 0.008),
                    bag,
                    CHEST,
                )
            };
            s.tube(
                &[
                    strap(1.17, -0.1),
                    strap(1.3, -0.118),
                    strap(1.42, -0.09),
                    strap(1.47, 0.0),
                ],
                sides(4),
                true,
            );
        }
    } else if carry < 0.72 {
        // A bag on one hip, its strap across the chest.
        let side = if d.roll() < 0.5 { -1.0 } else { 1.0 };
        let b = |y: f32, w: f32| {
            ring(
                Vec3::new(side * 0.2 * g, y, 0.02),
                Vec2::new(0.035, w),
                bag,
                PELVIS,
            )
        };
        s.tube(
            &[b(0.84, 0.08), b(0.86, 0.12), b(1.04, 0.12), b(1.06, 0.08)],
            sides(6),
            true,
        );
        let strap = |y: f32, x: f32, z: f32, bone| Ring {
            at: Vec3::new(side * x, y, z),
            size: Vec2::new(0.025, 0.007),
            color: bag,
            bones: bone,
        };
        s.tube(
            &[
                strap(1.05, 0.15 * g, -0.08, (PELVIS, CHEST, 0.6)),
                strap(1.25, 0.0, -0.118 * g, (CHEST, CHEST, 1.0)),
                strap(1.44, -0.11, -0.05, (CHEST, CHEST, 1.0)),
            ],
            sides(4),
            true,
        );
    }
    (frame, s.into_mesh())
}

/// Brows, eyes, a nose and ears, enough to make a face of the head from a
/// few meters.
fn face(s: &mut Skin, skin: [f32; 4], hair: [f32; 4]) {
    let dark = rgb(0.05, 0.04, 0.04);
    for side in [-1.0f32, 1.0] {
        let brow = Vec3::new(side * 0.028, 1.627, -0.081);
        s.ball(
            brow,
            Vec3::new(0.017, 0.0045, 0.006),
            (-80.0, 80.0),
            4,
            6,
            hair,
            HEAD,
            |_| 0.0,
        );
        let eye = Vec3::new(side * 0.027, 1.608, -0.08);
        s.ball(
            eye,
            Vec3::new(0.009, 0.006, 0.006),
            (-80.0, 80.0),
            4,
            6,
            dark,
            HEAD,
            |_| 0.0,
        );
        let ear = Vec3::new(side * 0.074, 1.59, 0.004);
        s.ball(
            ear,
            Vec3::new(0.012, 0.024, 0.017),
            (-80.0, 80.0),
            4,
            6,
            skin,
            HEAD,
            |_| 0.0,
        );
    }
    let nose = Vec3::new(0.0, 1.59, -0.088);
    s.ball(
        nose,
        Vec3::new(0.01, 0.019, 0.013),
        (-80.0, 80.0),
        4,
        6,
        skin,
        HEAD,
        |_| 0.0,
    );
}

/// The hair on the head, or a cap.
fn hairdo(s: &mut Skin, style: Hair, hair: [f32; 4], cap: [f32; 4], sides: usize) {
    let at = Vec3::new(0.0, 1.603, 0.006);
    let thick = if style == Hair::Buzz { 0.004 } else { 0.012 };
    let size = Vec3::new(0.075 + thick, 0.105 + thick * 0.8, 0.092 + thick);
    // The hairline: high over the brow, at the tops of the ears, and low
    // at the nape.
    let line = |low: f32| {
        move |z: f32| {
            if z < 0.0 {
                (1.575 - 0.78 * z).min(1.655)
            } else {
                1.575 - (1.575 - low) * z / 0.1
            }
        }
    };
    let low = match style {
        Hair::Short | Hair::Buzz => 1.56,
        Hair::Cap => 1.6,
        _ => 1.54,
    };
    let color = if style == Hair::Cap { cap } else { hair };
    s.ball(at, size, (-35.0, 88.0), 6, sides, color, HEAD, line(low));
    let piece = |s: &mut Skin, rings: &[(f32, f32, f32, f32)], color, bones: (usize, usize)| {
        let n = rings.len() as f32 - 1.0;
        let rings: Vec<Ring> = rings
            .iter()
            .enumerate()
            .map(|(k, &(y, z, w, d))| Ring {
                at: Vec3::new(0.0, y, z),
                size: Vec2::new(w, d),
                color,
                // Long hair hangs from the head onto the back.
                bones: (bones.0, bones.1, 0.4 + 0.6 * k as f32 / n),
            })
            .collect();
        s.tube(&rings, (sides * 4 / 5).max(4), true);
    };
    match style {
        Hair::Long => piece(
            s,
            &[
                (1.36, 0.06, 0.07, 0.025),
                (1.42, 0.07, 0.085, 0.035),
                (1.52, 0.075, 0.088, 0.045),
                (1.6, 0.06, 0.085, 0.05),
            ],
            hair,
            (HEAD, CHEST),
        ),
        Hair::Tail => piece(
            s,
            &[
                (1.45, 0.125, 0.012, 0.012),
                (1.5, 0.12, 0.022, 0.022),
                (1.58, 0.11, 0.028, 0.028),
                (1.63, 0.095, 0.02, 0.02),
            ],
            hair,
            (HEAD, HEAD),
        ),
        Hair::Bun => s.ball(
            Vec3::new(0.0, 1.675, 0.07),
            Vec3::splat(0.038),
            (-80.0, 85.0),
            5,
            sides * 4 / 5,
            hair,
            HEAD,
            |_| 0.0,
        ),
        Hair::Cap => {
            let brim = |z: f32, w: f32| {
                ring(
                    Vec3::new(0.0, 1.648 + 0.08 * z, z),
                    Vec2::new(w, 0.006),
                    cap,
                    HEAD,
                )
            };
            s.tube(
                &[
                    brim(-0.04, 0.07),
                    brim(-0.1, 0.075),
                    brim(-0.165, 0.065),
                    brim(-0.17, 0.02),
                ],
                (sides * 4 / 5).max(4),
                false,
            );
        }
        _ => {}
    }
}

/// The skin's inverse bind poses for a frame: each joint back to the origin.
pub fn binds(frame: &Frame) -> Vec<Mat4> {
    frame
        .rest()
        .iter()
        .map(|&j| Mat4::from_translation(-j))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn figures_stand_on_the_ground_as_tall_as_they_are_built() {
        let mut heights = Vec::new();
        for n in 0..OUTFITS {
            for fine in [true, false] {
                let (_, mesh) = figure(n, fine);
                let Some(VertexAttributeValues::Float32x3(p)) =
                    mesh.attribute(Mesh::ATTRIBUTE_POSITION)
                else {
                    panic!("no positions");
                };
                let low = p.iter().map(|p| p[1]).fold(f32::MAX, f32::min);
                let high = p.iter().map(|p| p[1]).fold(f32::MIN, f32::max);
                assert!(low.abs() < 0.005, "{n} stands at {low}");
                assert!((high - TALL).abs() < 0.03, "{n} is {high} tall");
                let width = p.iter().map(|p| p[0].abs()).fold(0.0, f32::max);
                assert!(width < 0.3, "{n} is {width} wide");
                let tris = mesh.indices().unwrap().len() / 3;
                assert!(
                    if fine { tris < 2200 } else { tris < 1300 },
                    "{n} has {tris}"
                );
                heights.push(high);
            }
        }
    }

    #[test]
    fn every_vertex_follows_bones_that_add_up() {
        let (_, mesh) = figure(3, true);
        let Some(VertexAttributeValues::Float32x4(w)) =
            mesh.attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT)
        else {
            panic!("no weights");
        };
        assert!(w.iter().all(|w| (w.iter().sum::<f32>() - 1.0).abs() < 1e-5));
        let Some(VertexAttributeValues::Uint16x4(j)) = mesh.attribute(Mesh::ATTRIBUTE_JOINT_INDEX)
        else {
            panic!("no joints");
        };
        assert!(j.iter().all(|j| j.iter().all(|&j| (j as usize) < JOINTS)));
    }

    #[test]
    fn outfits_differ() {
        // Each outfit's colors, in order down its vertices.
        let colors = |n| {
            let (_, mesh) = figure(n, true);
            let Some(VertexAttributeValues::Float32x4(c)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR)
            else {
                panic!("no colors");
            };
            let mut seen: Vec<[u32; 4]> = Vec::new();
            for c in c.iter().map(|c| c.map(f32::to_bits)) {
                if seen.last() != Some(&c) {
                    seen.push(c);
                }
            }
            seen
        };
        let distinct: std::collections::HashSet<_> = (0..OUTFITS).map(colors).collect();
        assert_eq!(distinct.len(), OUTFITS);
    }
}
