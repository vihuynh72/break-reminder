//! Tree textures drawn in code: tiling bark for trunks, with mipmaps.

use super::roads::hash;
use bevy::{
    asset::RenderAssetUsages,
    image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use std::f32::consts::PI;

/// The textures trees use.
pub struct Textures {
    pub bark: Image,
}

pub fn textures() -> Textures {
    Textures {
        bark: image(bark(), true),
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
}

/// A pseudo-random number in `[0, 1)` for draw `k` of picture `seed`.
fn rnd(seed: u64, k: u64) -> f32 {
    hash(seed.wrapping_mul(0x1_0000_01b3) ^ k) as f32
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
            let v = (0.35 + 0.65 * crack) * (0.8 + 0.4 * fine) * (0.85 + 0.3 * patch);
            let p = &mut c.px[y * w + x];
            *p = [rgb[0] * v, rgb[1] * v, rgb[2] * v, 1.0];
        }
    }
    c
}

fn bark() -> Canvas {
    noise_bark(128, 256, 21, [0.42, 0.37, 0.31])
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
    fn bark_has_a_full_mip_chain() {
        let bark = textures().bark;
        let levels = bark.texture_descriptor.mip_level_count;
        assert_eq!(levels, 8);
        let expected: usize = (0..levels).map(|k| (128 >> k) * (256 >> k) * 4).sum();
        assert_eq!(bark.data.as_ref().unwrap().len(), expected);
    }
}
