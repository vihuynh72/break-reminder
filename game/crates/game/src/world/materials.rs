//! Photographed texture sets from `assets/textures` (CC0, credited in
//! `assets/CREDITS.md`), loaded with a full chain of mipmaps, repeating, and
//! filtered for the grazing angles a driver sees the ground at.
//!
//! A file's name says what it holds: `<name>.color.jpg` is albedo in sRGB;
//! `<name>.normal.jpg` (an OpenGL normal map), `<name>.arm.jpg` (ambient
//! occlusion, roughness and metalness in red, green and blue, as glTF
//! orders them) and `<name>.surface.jpg` (the ground's own packing, see
//! `ground.rs`) are linear data. An image a whole number of times taller
//! than wide is a stack of square layers and loads as an array texture.
//!
//! To dress a mesh in a set, give its vertices uv in meters divided by the
//! set's size on the ground, then:
//!
//! ```ignore
//! let brick = TextureSet::load(&assets, "textures/brick");
//! let material = materials.add(brick.standard());
//! ```
//!
//! or bind `color`, `normal` and `arm` in a material of your own.

use bevy::{
    asset::{io::Reader, AssetLoader, LoadContext, RenderAssetUsages},
    image::{
        CompressedImageFormats, ImageAddressMode, ImageSampler, ImageSamplerDescriptor, ImageType,
    },
    prelude::*,
};

pub struct MaterialsPlugin;

impl Plugin for MaterialsPlugin {
    fn build(&self, app: &mut App) {
        app.register_asset_loader(TextureLoader);
    }
}

/// One surface's maps.
#[allow(dead_code)] // For the buildings' and street furniture's materials.
pub struct TextureSet {
    pub color: Handle<Image>,
    pub normal: Handle<Image>,
    pub arm: Handle<Image>,
}

#[allow(dead_code)]
impl TextureSet {
    /// `<name>.color.jpg`, `<name>.normal.jpg` and `<name>.arm.jpg`, from
    /// the assets folder.
    pub fn load(assets: &AssetServer, name: &str) -> Self {
        Self {
            color: assets.load(format!("{name}.color.jpg")),
            normal: assets.load(format!("{name}.normal.jpg")),
            arm: assets.load(format!("{name}.arm.jpg")),
        }
    }

    /// A material wearing the set, lit by its normal map and shaded by its
    /// occlusion and roughness. Meshes it goes on need tangents
    /// (`Mesh::generate_tangents`) for the normal map.
    pub fn standard(&self) -> StandardMaterial {
        StandardMaterial {
            base_color_texture: Some(self.color.clone()),
            normal_map_texture: Some(self.normal.clone()),
            metallic_roughness_texture: Some(self.arm.clone()),
            occlusion_texture: Some(self.arm.clone()),
            perceptual_roughness: 1.0,
            metallic: 1.0,
            ..default()
        }
    }
}

/// Loads the JPEGs above, adding their mipmaps, which the engine's own
/// loader leaves out: without them a textured road shimmers into noise a
/// few car lengths ahead.
#[derive(TypePath)]
struct TextureLoader;

impl AssetLoader for TextureLoader {
    type Asset = Image;
    type Settings = ();
    type Error = BevyError;

    async fn load(
        &self,
        reader: &mut dyn Reader,
        _: &(),
        context: &mut LoadContext<'_>,
    ) -> Result<Image, BevyError> {
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes).await?;
        let srgb = context.path().get_full_extension() == Some("color.jpg");
        let mut image = Image::from_buffer(
            &bytes,
            ImageType::Extension("jpg"),
            CompressedImageFormats::NONE,
            srgb,
            ImageSampler::Descriptor(ImageSamplerDescriptor {
                address_mode_u: ImageAddressMode::Repeat,
                address_mode_v: ImageAddressMode::Repeat,
                // The road ahead is seen nearly edge on.
                anisotropy_clamp: 8,
                ..ImageSamplerDescriptor::linear()
            }),
            RenderAssetUsages::RENDER_WORLD,
        )?;
        let (w, h) = (image.width(), image.height());
        if h > w && h % w == 0 {
            image.reinterpret_stacked_2d_as_array(h / w)?;
        }
        add_mips(&mut image);
        Ok(image)
    }

    fn extensions(&self) -> &[&str] {
        &["color.jpg", "normal.jpg", "arm.jpg", "surface.jpg"]
    }
}

/// Appends every smaller level to each layer of an RGBA8 image, each pixel
/// the mean of four below it, averaged in linear light where the image is
/// sRGB.
pub(super) fn add_mips(image: &mut Image) {
    let (w, h) = (image.width() as usize, image.height() as usize);
    let srgb = image.texture_descriptor.format.is_srgb();
    let Some(data) = image.data.take() else {
        return;
    };
    let decode: Vec<f32> = (0..=255u8)
        .map(|v| {
            let c = f32::from(v) / 255.0;
            if !srgb {
                c
            } else if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        })
        .collect();
    let encode = |c: f32| -> u8 {
        let c = c.clamp(0.0, 1.0);
        let c = if !srgb {
            c
        } else if c <= 0.003_130_8 {
            c * 12.92
        } else {
            1.055 * c.powf(1.0 / 2.4) - 0.055
        };
        (c * 255.0 + 0.5) as u8
    };
    let mut out = Vec::with_capacity(data.len() * 4 / 3 + 64);
    let mut levels = 1;
    for layer in data.chunks_exact(w * h * 4) {
        out.extend_from_slice(layer);
        let mut level: Vec<f32> = layer.iter().map(|&v| decode[usize::from(v)]).collect();
        let (mut lw, mut lh) = (w, h);
        levels = 1;
        while lw > 1 || lh > 1 {
            let (nw, nh) = ((lw / 2).max(1), (lh / 2).max(1));
            let mut next = vec![0.0; nw * nh * 4];
            for y in 0..nh {
                for x in 0..nw {
                    for c in 0..4 {
                        let at = |x: usize, y: usize| {
                            level[(y.min(lh - 1) * lw + x.min(lw - 1)) * 4 + c]
                        };
                        next[(y * nw + x) * 4 + c] = (at(2 * x, 2 * y)
                            + at(2 * x + 1, 2 * y)
                            + at(2 * x, 2 * y + 1)
                            + at(2 * x + 1, 2 * y + 1))
                            / 4.0;
                    }
                }
            }
            out.extend(next.iter().map(|&c| encode(c)));
            (level, lw, lh) = (next, nw, nh);
            levels += 1;
        }
    }
    image.data = Some(out);
    image.texture_descriptor.mip_level_count = levels;
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

    #[test]
    fn each_layer_gets_its_mips_in_turn() {
        // Two 4 by 4 layers: black and white checks, then all grey.
        let mut data: Vec<u8> = (0..16)
            .flat_map(|k| [if (k + k / 4) % 2 == 0 { 0 } else { 255 }; 4])
            .collect();
        data.extend([100u8; 64]);
        let mut image = Image::new(
            Extent3d {
                width: 4,
                height: 4,
                depth_or_array_layers: 2,
            },
            TextureDimension::D2,
            data,
            TextureFormat::Rgba8Unorm,
            RenderAssetUsages::RENDER_WORLD,
        );
        add_mips(&mut image);
        assert_eq!(image.texture_descriptor.mip_level_count, 3);
        let data = image.data.unwrap();
        // 4x4, 2x2 and 1x1 pixels a layer.
        assert_eq!(data.len(), 2 * (16 + 4 + 1) * 4);
        let first = &data[..84];
        assert!(first[64..].iter().all(|&v| v == 128), "{:?}", &first[64..]);
        assert!(data[84..].iter().all(|&v| v == 100));
    }
}
