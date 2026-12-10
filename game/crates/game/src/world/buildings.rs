//! Buildings: footprints extruded to their height, with a grid of windows on
//! the walls.

use super::shape::polygon;
use super::Geometry;
use bevy::{
    asset::RenderAssetUsages,
    image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    math::{DVec2, DVec3},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use pitstop_map::tile::Building;

/// One window of the texture covers a bay this wide and a floor this tall.
const BAY: f64 = 3.0;
const FLOOR: f64 = 3.5;
/// Walls start below the ground so slopes leave no gap.
const SINK: f64 = 0.5;

const WALLS: [(f32, f32, f32); 6] = [
    (0.78, 0.76, 0.72),
    (0.82, 0.72, 0.56),
    (0.62, 0.36, 0.28),
    (0.55, 0.62, 0.7),
    (0.9, 0.9, 0.88),
    (0.6, 0.6, 0.62),
];

pub fn build(geometry: &mut Geometry, buildings: &[Building]) {
    for building in buildings {
        let mut outline = building.footprint.clone();
        // Counter-clockwise seen from above, so the walls face out.
        if signed_area(&outline) > 0.0 {
            outline.reverse();
        }
        let (bottom, top) = (
            f64::from(building.base_y) - SINK,
            f64::from(building.base_y + building.height),
        );
        let seed = (outline[0].x * 7.0 + outline[0].y * 13.0).abs() as usize;
        let (r, g, b) = WALLS[seed % WALLS.len()];
        let wall = Color::srgb(r, g, b);

        let mut around = 0.0;
        for (k, &p0) in outline.iter().enumerate() {
            let p1 = outline[(k + 1) % outline.len()];
            let along = p1.distance(p0);
            if along < 1e-6 {
                continue;
            }
            let d = (p1 - p0) / along;
            let normal = Vec3::new(-d.y as f32, 0.0, d.x as f32);
            let (u0, u1) = ((around / BAY) as f32, ((around + along) / BAY) as f32);
            let v = ((top - bottom) / FLOOR) as f32;
            let at = |p: DVec2, y: f64| DVec3::new(p.x, y, p.y);
            let corners = [
                geometry.vertex(at(p0, bottom), normal, Vec2::new(u0, v), wall),
                geometry.vertex(at(p1, bottom), normal, Vec2::new(u1, v), wall),
                geometry.vertex(at(p1, top), normal, Vec2::new(u1, 0.0), wall),
                geometry.vertex(at(p0, top), normal, Vec2::new(u0, 0.0), wall),
            ];
            geometry.quad(corners);
            around += along;
        }
        // The roof samples the wall between windows.
        let roof = Color::srgb(r * 0.6, g * 0.6, b * 0.6);
        polygon(geometry, &outline, top, Vec2::splat(0.02), roof);
    }
}

/// Twice the signed area of an (x, z) outline; negative when it runs
/// counter-clockwise seen from above.
fn signed_area(outline: &[DVec2]) -> f64 {
    (0..outline.len())
        .map(|i| outline[i].perp_dot(outline[(i + 1) % outline.len()]))
        .sum()
}

/// One bay of wall with one window, white so each building tints it, with
/// mipmaps so distant facades do not shimmer.
pub fn window_texture() -> Image {
    const N: usize = 128;
    let (wall, glass) = ([235u8, 235, 235, 255], [64u8, 78, 92, 255]);
    let mut level: Vec<[u8; 4]> = (0..N * N)
        .map(|k| {
            let (x, y) = (k % N, k / N);
            if (N * 7 / 32..N * 25 / 32).contains(&x) && (N / 4..N * 13 / 16).contains(&y) {
                glass
            } else {
                wall
            }
        })
        .collect();
    let mut data: Vec<u8> = level.iter().flatten().copied().collect();
    let (mut size, mut levels) = (N, 1);
    while size > 1 {
        let half = size / 2;
        level = (0..half * half)
            .map(|k| {
                let (x, y) = (k % half * 2, k / half * 2);
                let texels = [(x, y), (x + 1, y), (x, y + 1), (x + 1, y + 1)];
                std::array::from_fn(|c| {
                    (texels
                        .iter()
                        .map(|&(x, y)| u32::from(level[y * size + x][c]))
                        .sum::<u32>()
                        / 4) as u8
                })
            })
            .collect();
        data.extend(level.iter().flatten());
        (size, levels) = (half, levels + 1);
    }

    let mut image = Image::new_fill(
        Extent3d {
            width: N as u32,
            height: N as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        &wall,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.data = Some(data);
    image.texture_descriptor.mip_level_count = levels;
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        anisotropy_clamp: 16,
        ..default()
    });
    image
}
