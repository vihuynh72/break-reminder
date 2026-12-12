//! What the figures people are drawn as are made of: tubes of rings and
//! balls, skinned to the bones of `gait`, in the colors people wear.

use super::gait::*;
use bevy::{
    asset::RenderAssetUsages,
    math::{Vec2, Vec3},
    mesh::{Indices, PrimitiveTopology, VertexAttributeValues},
    prelude::*,
};
use std::f32::consts::TAU;

/// A body's vertices, each following up to two bones.
#[derive(Default)]
struct Skin {
    positions: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
    joints: Vec<[u16; 4]>,
    weights: Vec<[f32; 4]>,
    indices: Vec<u32>,
}

/// A ring of a tube: its middle, its half sizes across, its color, and
/// the bones it follows with the first one's share.
#[derive(Clone, Copy)]
struct Ring {
    at: Vec3,
    size: Vec2,
    color: [f32; 4],
    bones: (usize, usize, f32),
}

fn ring(at: Vec3, size: Vec2, color: [f32; 4], bone: usize) -> Ring {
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
    fn tube(&mut self, rings: &[Ring], sides: usize, upright: bool) {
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
    fn ball(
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

    fn into_mesh(self) -> Mesh {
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
struct Dice(u64);

impl Dice {
    fn roll(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) >> 40) as f32 / (1u64 << 24) as f32
    }

    /// One of `items`, by how often each is seen.
    fn pick<T: Copy>(&mut self, items: &[(u32, T)]) -> T {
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

fn rgb(r: f32, g: f32, b: f32) -> [f32; 4] {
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
    (2, [0.9, 0.65, 0.13]),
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
    fn tubes_face_outward_and_follow_their_bones() {
        let mut s = Skin::default();
        let white = rgb(1.0, 1.0, 1.0);
        // Built downward, as a leg is, and across z, as a shoe is.
        let leg = |y: f32| Ring {
            at: Vec3::new(0.0, y, 0.0),
            size: Vec2::new(0.1, 0.08),
            color: white,
            bones: (THIGH[0], SHIN[0], 0.3),
        };
        s.tube(&[leg(1.0), leg(0.7), leg(0.4)], 8, true);
        let shoe = |z: f32| ring(Vec3::new(0.0, 0.0, z), Vec2::splat(0.05), white, FOOT[0]);
        s.tube(&[shoe(0.1), shoe(-0.1)], 8, false);
        let first_shoe = 24;
        let mesh = s.into_mesh();
        let Some(VertexAttributeValues::Float32x3(p)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("no positions");
        };
        let Some(VertexAttributeValues::Float32x3(n)) = mesh.attribute(Mesh::ATTRIBUTE_NORMAL)
        else {
            panic!("no normals");
        };
        for (k, (p, n)) in p.iter().zip(n).enumerate() {
            let p = Vec3::from(*p);
            let out = if k < first_shoe {
                p.with_y(0.0)
            } else {
                p.with_z(0.0)
            };
            assert!(Vec3::from(*n).dot(out) > 0.0, "{k}: {p} {n:?}");
        }
        let Some(VertexAttributeValues::Float32x4(w)) =
            mesh.attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT)
        else {
            panic!("no weights");
        };
        assert!(w.iter().all(|w| (w.iter().sum::<f32>() - 1.0).abs() < 1e-6));
    }

    #[test]
    fn a_ball_is_lifted_to_its_floor() {
        let mut s = Skin::default();
        let floor = |z: f32| if z < 0.0 { 0.5 } else { -1.0 };
        s.ball(
            Vec3::ZERO,
            Vec3::ONE,
            (-80.0, 80.0),
            6,
            8,
            [1.0; 4],
            HEAD,
            floor,
        );
        assert!(s.positions.iter().all(|p| p[2] >= 0.0 || p[1] >= 0.5));
        assert!(s.positions.iter().any(|p| p[2] > 0.0 && p[1] < -0.5));
    }
}
