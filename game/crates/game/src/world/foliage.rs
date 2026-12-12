//! Tree textures drawn in code: an atlas of leaf clusters, palm leaves,
//! dead fronds and limb bark, and tiling bark for trunks and palm trunks.
//! Each carries mipmaps that keep a leaf's coverage as it shrinks, so a
//! crown neither thins out nor sparkles with distance.

use super::roads::hash;
use bevy::{
    asset::RenderAssetUsages,
    image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use std::f32::consts::{PI, TAU};

/// Side of the atlas in pixels.
const ATLAS: usize = 512;

/// A picture in the atlas: its top-left corner and size, in shares of the
/// atlas, so `uv(0, 0)` is its top-left and `uv(1, 1)` its bottom-right.
#[derive(Clone, Copy, Debug)]
pub struct Region {
    at: Vec2,
    size: Vec2,
}

impl Region {
    const fn px(x: usize, y: usize, w: usize, h: usize) -> Self {
        let a = ATLAS as f32;
        Self {
            at: Vec2::new(x as f32 / a, y as f32 / a),
            size: Vec2::new(w as f32 / a, h as f32 / a),
        }
    }

    pub fn uv(&self, u: f32, v: f32) -> [f32; 2] {
        (self.at + self.size * Vec2::new(u, v)).to_array()
    }

    /// The part of the picture from `u0` to `u1` across.
    pub fn sub(self, u0: f32, u1: f32) -> Self {
        Self {
            at: self.at + Vec2::X * self.size.x * u0,
            size: self.size * Vec2::new(u1 - u0, 1.0),
        }
    }

    /// The part of the picture from `v0` to `v1` down.
    pub fn band(self, v0: f32, v1: f32) -> Self {
        Self {
            at: self.at + Vec2::Y * self.size.y * v0,
            size: self.size * Vec2::new(1.0, v1 - v0),
        }
    }
}

/// Two leaf clusters, small-leaved and large-leaved.
pub const CLUSTERS: [Region; 2] = [Region::px(0, 0, 256, 256), Region::px(256, 0, 256, 256)];
/// A fan palm's blade, its stalk at the bottom middle.
pub const FAN: Region = Region::px(0, 256, 256, 256);
/// A feather palm's frond, base at the bottom, tip at the top.
pub const FROND: Region = Region::px(256, 256, 128, 256);
/// Bark without holes, for limbs, stalks and leaf bases.
pub const LIMB: Region = Region::px(384, 256, 128, 128);
/// Dead fronds hanging from the top edge.
pub const DEAD: Region = Region::px(384, 384, 128, 128);

/// The three textures trees use.
pub struct Textures {
    pub atlas: Image,
    pub bark: Image,
    pub palm_bark: Image,
}

pub fn textures() -> Textures {
    Textures {
        atlas: image(atlas(), false),
        bark: image(bark(), true),
        palm_bark: image(palm_bark(), true),
    }
}

/// Pixels as straight sRGB colors and alpha, 0 to 1, row by row from the top.
struct Canvas {
    w: usize,
    h: usize,
    px: Vec<[f32; 4]>,
}

impl Canvas {
    fn new(w: usize, h: usize) -> Self {
        Self {
            w,
            h,
            px: vec![[0.0; 4]; w * h],
        }
    }

    /// Lays `rgb` over pixel `(x, y)` with coverage `a`.
    fn over(&mut self, x: i32, y: i32, rgb: [f32; 3], a: f32) {
        if x < 0 || y < 0 || x >= self.w as i32 || y >= self.h as i32 || a <= 0.0 {
            return;
        }
        let p = &mut self.px[y as usize * self.w + x as usize];
        let out = a + p[3] * (1.0 - a);
        for k in 0..3 {
            p[k] = (rgb[k] * a + p[k] * p[3] * (1.0 - a)) / out.max(1e-6);
        }
        p[3] = out;
    }

    /// A pointed leaf from `base` to `tip`, `width` across at its widest,
    /// lighter along its midrib.
    fn leaf(&mut self, base: Vec2, tip: Vec2, width: f32, rgb: [f32; 3]) {
        let axis = tip - base;
        let len = axis.length().max(1e-3);
        let dir = axis / len;
        let lo = base.min(tip) - Vec2::splat(width);
        let hi = base.max(tip) + Vec2::splat(width);
        for y in lo.y as i32..=hi.y as i32 {
            for x in lo.x as i32..=hi.x as i32 {
                let d = Vec2::new(x as f32 + 0.5, y as f32 + 0.5) - base;
                let t = d.dot(dir) / len;
                if !(0.0..=1.0).contains(&t) {
                    continue;
                }
                let side = d.perp_dot(dir).abs();
                // Widest halfway, pointed at both ends.
                let half = width / 2.0 * (PI * t).sin().powf(0.8);
                let a = (half - side + 0.5).clamp(0.0, 1.0);
                let rib = 1.0 + 0.12 * (1.0 - (side / 1.2).min(1.0));
                let shade = rib * (0.85 + 0.2 * t);
                self.over(x, y, rgb.map(|c| (c * shade).min(1.0)), a);
            }
        }
    }

    /// A line `width` wide from `a` to `b`, narrowing to `taper` of that.
    fn line(&mut self, a: Vec2, b: Vec2, width: f32, taper: f32, rgb: [f32; 3]) {
        let axis = b - a;
        let len = axis.length().max(1e-3);
        let dir = axis / len;
        let pad = Vec2::splat(width);
        let (lo, hi) = (a.min(b) - pad, a.max(b) + pad);
        for y in lo.y as i32..=hi.y as i32 {
            for x in lo.x as i32..=hi.x as i32 {
                let d = Vec2::new(x as f32 + 0.5, y as f32 + 0.5) - a;
                let t = (d.dot(dir) / len).clamp(0.0, 1.0);
                let half = width / 2.0 * (1.0 - (1.0 - taper) * t);
                let off = (d - dir * t * len).length();
                self.over(x, y, rgb, (half - off + 0.5).clamp(0.0, 1.0));
            }
        }
    }

    /// Copies `other` in with its top-left at `(x, y)`.
    fn paste(&mut self, other: &Canvas, x: usize, y: usize) {
        for j in 0..other.h {
            let row = (y + j) * self.w + x;
            self.px[row..row + other.w].copy_from_slice(&other.px[j * other.w..(j + 1) * other.w]);
        }
    }
}

/// A pseudo-random number in `[0, 1)` for draw `k` of picture `seed`.
fn rnd(seed: u64, k: u64) -> f32 {
    hash(seed.wrapping_mul(0x1_0000_01b3) ^ k) as f32
}

fn atlas() -> Canvas {
    let mut atlas = Canvas::new(ATLAS, ATLAS);
    atlas.paste(&cluster(1, 300, (10.0, 14.0), (0.2, 0.3, 0.11)), 0, 0);
    atlas.paste(&cluster(2, 150, (15.0, 21.0), (0.24, 0.32, 0.12)), 256, 0);
    atlas.paste(&fan(), 0, 256);
    atlas.paste(&frond(), 256, 256);
    atlas.paste(&noise_bark(128, 128, 7, [0.36, 0.31, 0.25]), 384, 256);
    atlas.paste(&dead(), 384, 384);
    atlas
}

/// A clump of leaves on twigs, 256 pixels across, its edge ragged.
fn cluster(seed: u64, leaves: u64, length: (f32, f32), green: (f32, f32, f32)) -> Canvas {
    let mut c = Canvas::new(256, 256);
    let middle = Vec2::splat(128.0);
    let phase = rnd(seed, 0) * TAU;
    let reach = |a: f32| 100.0 * (0.82 + 0.1 * (3.0 * a + phase).sin() + 0.08 * (5.0 * a).cos());
    for k in 0..7 {
        let a = rnd(seed, 100 + k) * TAU;
        let end = middle + Vec2::from_angle(a) * reach(a) * 0.8;
        c.line(middle, end, 3.0, 0.4, [0.22, 0.17, 0.12]);
    }
    for k in 0..leaves {
        let a = rnd(seed, 3 * k + 1) * TAU;
        let out = rnd(seed, 3 * k + 2).powf(0.6) * reach(a);
        let base = middle + Vec2::from_angle(a) * out;
        // Leaves point away from the middle, give or take.
        let turn = a + (rnd(seed, 3 * k + 3) - 0.5) * 1.6;
        let len = length.0 + (length.1 - length.0) * rnd(seed, 1000 + k);
        let tip = base + Vec2::from_angle(turn) * len;
        let shade = 0.7 + 0.4 * rnd(seed, 2000 + k);
        let warm = 0.9 + 0.2 * rnd(seed, 3000 + k);
        let rgb = [
            green.0 * shade * warm,
            green.1 * shade,
            green.2 * shade / warm,
        ];
        c.leaf(base, tip, len * 0.55, rgb);
    }
    c
}

/// A fan palm's blade: pleated segments spreading from the stalk at the
/// bottom middle, split toward their tips.
fn fan() -> Canvas {
    let mut c = Canvas::new(256, 256);
    let stalk = Vec2::new(128.0, 246.0);
    const SEGMENTS: f32 = 30.0;
    const SPREAD: f32 = 1.8;
    for y in 0..256 {
        for x in 0..256 {
            let d = Vec2::new(x as f32 + 0.5, y as f32 + 0.5) - stalk;
            let r = d.length();
            let a = d.x.atan2(-d.y);
            if a.abs() > SPREAD || r < 6.0 {
                continue;
            }
            let s = (a + SPREAD) / (2.0 * SPREAD) * SEGMENTS;
            let (k, t) = (s.floor(), s.fract());
            let tip = 118.0 * (0.9 + 0.1 * rnd(5, k as u64)) * (1.0 - 0.08 * (a / SPREAD).powi(2));
            // Splits open from halfway out, wider toward the tip.
            let split = ((r / tip - 0.55) / 0.45).clamp(0.0, 1.0);
            let half = 0.5 - 0.32 * split;
            let edge = ((half - (t - 0.5).abs()) * 8.0).clamp(0.0, 1.0);
            let a = (tip - r + 0.5).clamp(0.0, 1.0) * edge;
            let pleat = 0.78 + 0.32 * (t * PI).sin() * (1.0 - 0.3 * rnd(6, k as u64));
            let rgb = [0.34 * pleat, 0.45 * pleat, 0.21 * pleat];
            c.over(x as i32, y as i32, rgb, a);
        }
    }
    c
}

/// A feather palm's frond: a stalk up the middle with leaflets each side
/// angled toward the tip, longest a third of the way up.
fn frond() -> Canvas {
    let mut c = Canvas::new(128, 256);
    let n = 62;
    for i in 0..n {
        let t = i as f32 / n as f32;
        let y = 250.0 - t * 244.0;
        let len = 58.0 * (PI * (0.08 + 0.92 * t)).sin().powf(0.7);
        for side in [-1.0, 1.0] {
            let k = (2 * i + usize::from(side > 0.0)) as u64;
            let angle = 0.6 + 0.25 * rnd(8, k);
            let base = Vec2::new(64.0, y);
            let tip = base + Vec2::new(side * angle.cos(), -angle.sin()) * len;
            let shade = 0.8 + 0.35 * rnd(9, k);
            c.leaf(base, tip, 5.0, [0.3 * shade, 0.42 * shade, 0.2 * shade]);
        }
    }
    c.line(
        Vec2::new(64.0, 255.0),
        Vec2::new(64.0, 4.0),
        4.0,
        0.3,
        [0.55, 0.5, 0.3],
    );
    c
}

/// Dead fronds hanging down from the top edge, ragged at their ends.
fn dead() -> Canvas {
    let mut c = Canvas::new(128, 128);
    for k in 0..46 {
        let x = 4.0 + 120.0 * rnd(10, k);
        let len = 70.0 + 55.0 * rnd(11, k);
        let sway = (rnd(12, k) - 0.5) * 18.0;
        let shade = 0.65 + 0.45 * rnd(13, k);
        let rgb = [0.46 * shade, 0.36 * shade, 0.23 * shade];
        c.line(Vec2::new(x, 0.0), Vec2::new(x + sway, len), 5.0, 0.35, rgb);
    }
    c
}

/// Value noise that wraps every `period` cells across and down.
fn noise(x: f32, y: f32, period: (i32, i32), seed: u64) -> f32 {
    let (i, j) = (x.floor() as i32, y.floor() as i32);
    let (u, v) = (x - x.floor(), y - y.floor());
    let at = |i: i32, j: i32| {
        let (i, j) = (i.rem_euclid(period.0) as u64, j.rem_euclid(period.1) as u64);
        rnd(seed, i * 7919 + j)
    };
    let s = |t: f32| t * t * (3.0 - 2.0 * t);
    let (u, v) = (s(u), s(v));
    let top = at(i, j) + (at(i + 1, j) - at(i, j)) * u;
    let bottom = at(i, j + 1) + (at(i + 1, j + 1) - at(i, j + 1)) * u;
    top + (bottom - top) * v
}

/// Fissured bark, `w` by `h` pixels, tiling both ways: ridges running up
/// the trunk between dark cracks, mottled.
fn noise_bark(w: usize, h: usize, seed: u64, rgb: [f32; 3]) -> Canvas {
    let mut c = Canvas::new(w, h);
    let cells = |n: usize, size: usize| (n / size) as i32;
    for y in 0..h {
        for x in 0..w {
            let (fx, fy) = (x as f32, y as f32);
            // Eight ridges across, wandering sideways as they climb.
            let wander = noise(fx / 16.0, fy / 32.0, (cells(w, 16), cells(h, 32)), seed) - 0.5;
            let ridge = (PI * (fx / w as f32 * 8.0 + 0.7 * wander)).sin().abs();
            let crack = (ridge * 2.2).min(1.0);
            let fine = noise(fx / 4.0, fy / 8.0, (cells(w, 4), cells(h, 8)), seed + 1);
            let patch = noise(fx / 32.0, fy / 64.0, (cells(w, 32), cells(h, 64)), seed + 2);
            let v = (0.6 + 0.4 * crack) * (0.86 + 0.28 * fine) * (0.88 + 0.24 * patch);
            let p = &mut c.px[y * w + x];
            *p = [rgb[0] * v, rgb[1] * v, rgb[2] * v, 1.0];
        }
    }
    c
}

fn bark() -> Canvas {
    noise_bark(128, 256, 21, [0.42, 0.37, 0.31])
}

/// A trimmed palm trunk: grey-brown with the rings of old leaf bases.
fn palm_bark() -> Canvas {
    let (w, h) = (64, 128);
    let mut c = Canvas::new(w, h);
    for y in 0..h {
        for x in 0..w {
            let (fx, fy) = (x as f32, y as f32);
            let wobble = 1.5 * noise(fx / 16.0, 0.0, (4, 1), 31);
            let ring = ((fy + wobble) / 8.0).fract();
            let groove = 1.0 - 0.35 * (1.0 - (ring * 6.0).min(1.0));
            let fibre = 0.85 + 0.3 * noise(fx / 2.0, fy / 10.0, (32, 13), 32);
            let v = groove * fibre;
            c.px[y * w + x] = [0.5 * v, 0.45 * v, 0.38 * v, 1.0];
        }
    }
    c
}

/// The canvas as an sRGB image with a full set of mipmaps, sampled
/// linearly; `tiles` repeats it, as trunks wrap their bark round.
fn image(mut canvas: Canvas, tiles: bool) -> Image {
    bleed(&mut canvas);
    let (w, h) = (canvas.w, canvas.h);
    let coverage =
        |px: &[[f32; 4]]| px.iter().filter(|p| p[3] >= 0.5).count() as f32 / px.len() as f32;
    let goal = coverage(&canvas.px);
    let mut levels = vec![canvas.px];
    let (mut lw, mut lh) = (w, h);
    while lw > 1 && lh > 1 {
        let prev = &levels[levels.len() - 1];
        let (nw, nh) = (lw / 2, lh / 2);
        let mut next = vec![[0.0f32; 4]; nw * nh];
        for y in 0..nh {
            for x in 0..nw {
                let four = [(0, 0), (1, 0), (0, 1), (1, 1)]
                    .map(|(i, j)| prev[(2 * y + j) * lw + 2 * x + i]);
                let a: f32 = four.iter().map(|p| p[3]).sum();
                let mut out = [0.0, 0.0, 0.0, a / 4.0];
                for k in 0..3 {
                    out[k] = if a > 0.0 {
                        four.iter().map(|p| p[k] * p[3]).sum::<f32>() / a
                    } else {
                        four.iter().map(|p| p[k]).sum::<f32>() / 4.0
                    };
                }
                next[y * nw + x] = out;
            }
        }
        // Scales alpha so as many pixels pass the cutoff as at full size.
        let scaled = |k: f32| {
            next.iter()
                .map(|p| [p[0], p[1], p[2], (p[3] * k).min(1.0)])
                .collect::<Vec<_>>()
        };
        let (mut lo, mut hi) = (0.5f32, 4.0f32);
        for _ in 0..16 {
            let mid = (lo + hi) / 2.0;
            if coverage(&scaled(mid)) < goal {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        levels.push(scaled((lo + hi) / 2.0));
        (lw, lh) = (nw, nh);
    }
    let count = levels.len() as u32;
    let data: Vec<u8> = levels
        .into_iter()
        .flatten()
        .flat_map(|p| p.map(|c| (c.clamp(0.0, 1.0) * 255.0).round() as u8))
        .collect();
    let mut image = Image::new_uninit(
        Extent3d {
            width: w as u32,
            height: h as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.texture_descriptor.mip_level_count = count;
    image.data = Some(data);
    let wrap = if tiles {
        ImageAddressMode::Repeat
    } else {
        ImageAddressMode::ClampToEdge
    };
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: wrap,
        address_mode_v: wrap,
        anisotropy_clamp: 8,
        ..ImageSamplerDescriptor::linear()
    });
    image
}

/// Gives clear pixels the color of the leaves beside them, so filtering at
/// a leaf's edge does not darken it.
fn bleed(c: &mut Canvas) {
    let (w, h) = (c.w as i32, c.h as i32);
    let mut known: Vec<bool> = c.px.iter().map(|p| p[3] > 0.0).collect();
    for _ in 0..8 {
        let mut grown = known.clone();
        for y in 0..h {
            for x in 0..w {
                let i = (y * w + x) as usize;
                if known[i] {
                    continue;
                }
                let (mut sum, mut n) = ([0.0f32; 3], 0.0);
                for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                    let (nx, ny) = (x + dx, y + dy);
                    if nx >= 0 && ny >= 0 && nx < w && ny < h && known[(ny * w + nx) as usize] {
                        let p = c.px[(ny * w + nx) as usize];
                        (0..3).for_each(|k| sum[k] += p[k]);
                        n += 1.0;
                    }
                }
                if n > 0.0 {
                    let p = &mut c.px[i];
                    (0..3).for_each(|k| p[k] = sum[k] / n);
                    grown[i] = true;
                }
            }
        }
        known = grown;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn textures_have_full_mip_chains_and_keep_their_leaves() {
        let t = textures();
        for (image, w, h) in [
            (&t.atlas, 512, 512),
            (&t.bark, 128, 256),
            (&t.palm_bark, 64, 128),
        ] {
            let levels = image.texture_descriptor.mip_level_count;
            assert_eq!(levels, (w.min(h) as f32).log2() as u32 + 1);
            let expected: usize = (0..levels).map(|k| (w >> k) * (h >> k) * 4).sum();
            assert_eq!(image.data.as_ref().unwrap().len(), expected);
        }
        // About as much of the atlas is leaf at 64 pixels as at 512.
        let data = t.atlas.data.as_ref().unwrap();
        let solid = |from: usize, n: usize| {
            data[from..from + n * 4]
                .chunks(4)
                .filter(|p| p[3] >= 128)
                .count() as f32
                / n as f32
        };
        let full = solid(0, 512 * 512);
        let small = solid((512 * 512 + 256 * 256 + 128 * 128) * 4, 64 * 64);
        assert!(full > 0.25 && (small - full).abs() < 0.05, "{full} {small}");
    }
}
