//! The picture behind it all, drawn in code: billows, as smoke has them, with
//! how they slope, and grit. It repeats without a seam, so each puff and each
//! mark takes a piece of its own from it.

use super::Dice;
use bevy::{
    asset::RenderAssetUsages,
    image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

/// Pixels a side.
const SIDE: usize = 256;
/// The steepest slope it holds, in heights a side.
const STEEP: f32 = 16.0;

/// Red and green: how the billows slope to the right and down; blue: the
/// billows; alpha: grit.
pub fn image() -> Image {
    let mut dice = Dice::default();
    let mut layer = |parts: &[(usize, f32)]| {
        let mut sum = vec![0.0; SIDE * SIDE];
        for &(cells, share) in parts {
            let points: Vec<Vec2> = (0..cells * cells)
                .map(|_| Vec2::new(dice.roll(), dice.roll()))
                .collect();
            for (sum, v) in sum.iter_mut().zip(billows(cells, &points)) {
                *sum += share * v;
            }
        }
        let (low, high) = sum
            .iter()
            .fold((f32::MAX, f32::MIN), |(l, h), v| (l.min(*v), h.max(*v)));
        sum.iter_mut().for_each(|v| *v = (*v - low) / (high - low));
        sum
    };
    let smoke = layer(&[(5, 0.55), (11, 0.28), (23, 0.17)]);
    let grit = layer(&[(41, 1.0)]);
    let slope = |a: usize, b: usize| {
        let rise = (smoke[b] - smoke[a]) * SIDE as f32 / 2.0;
        (rise / STEEP).clamp(-1.0, 1.0) * 0.5 + 0.5
    };
    let mut level: Vec<Vec4> = (0..SIDE * SIDE)
        .map(|k| {
            let (x, y) = (k % SIDE, k / SIDE);
            let at = |x: usize, y: usize| y % SIDE * SIDE + x % SIDE;
            let right = slope(at(x + SIDE - 1, y), at(x + 1, y));
            let down = slope(at(x, y + SIDE - 1), at(x, y + 1));
            Vec4::new(right, down, smoke[k], grit[k])
        })
        .collect();

    let (mut data, mut side, mut levels) = (Vec::new(), SIDE, 1);
    loop {
        let bytes = level.iter().flat_map(|v| v.to_array());
        data.extend(bytes.map(|v| (v * 255.0).round() as u8));
        if side == 1 {
            break;
        }
        // Each pixel of the next level is the mean of four.
        let four = |k: usize| {
            let k = k / (side / 2) * side * 2 + k % (side / 2) * 2;
            (level[k] + level[k + 1] + level[k + side] + level[k + side + 1]) / 4.0
        };
        level = (0..side * side / 4).map(four).collect();
        (side, levels) = (side / 2, levels + 1);
    }
    let mut image = Image::new_uninit(
        Extent3d {
            width: SIDE as u32,
            height: SIDE as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.texture_descriptor.mip_level_count = levels;
    image.data = Some(data);
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        anisotropy_clamp: 4,
        ..ImageSamplerDescriptor::linear()
    });
    image
}

/// 1 at each of the `points`, one in each of `cells` by `cells`, and less with
/// the distance from the nearest, down to 0 a cell away.
fn billows(cells: usize, points: &[Vec2]) -> impl Iterator<Item = f32> + '_ {
    let wrap = move |c: i32| c.rem_euclid(cells as i32) as usize;
    (0..SIDE * SIDE).map(move |k| {
        let at = Vec2::new((k % SIDE) as f32, (k / SIDE) as f32) + 0.5;
        let at = at * cells as f32 / SIDE as f32;
        let own = at.as_ivec2();
        let mut near = 1.0f32;
        for (dx, dy) in (-1..=1).flat_map(|y| (-1..=1).map(move |x| (x, y))) {
            let cell = own + IVec2::new(dx, dy);
            let point = points[wrap(cell.y) * cells + wrap(cell.x)];
            near = near.min((cell.as_vec2() + point).distance_squared(at));
        }
        1.0 - near.sqrt()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_has_every_level_and_no_seam() {
        let image = image();
        let data = image.data.unwrap();
        assert_eq!(image.texture_descriptor.mip_level_count, 9);
        let all: usize = (0..9).map(|k| (SIDE >> k) * (SIDE >> k) * 4).sum();
        assert_eq!(data.len(), all);
        // Across the edge the billows change no more than elsewhere.
        let step = |a: usize, b: usize| f32::from(data[4 * a + 2].abs_diff(data[4 * b + 2]));
        let mean = |from: usize, to: usize| {
            let rows = (0..SIDE).map(|y| step(y * SIDE + from, y * SIDE + to));
            rows.sum::<f32>() / SIDE as f32
        };
        let edge = mean(SIDE - 1, 0);
        assert!(edge < 2.0 * mean(100, 101) + 1.0, "{edge}");
    }
}
