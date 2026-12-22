//! The lettering of freeway signs: one texture, drawn once at load, with each
//! character in the colors of the signs that use it, and where in it each is.

use crate::world::materials::add_mips;
use bevy::{
    asset::RenderAssetUsages,
    image::{ImageSampler, ImageSamplerDescriptor},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use std::collections::HashMap;
use std::sync::LazyLock;
use swash::{
    scale::{Render, ScaleContext, Source},
    zeno::Format,
    FontRef,
};

const FONT: &[u8] =
    include_bytes!("../../../../../../../assets/fonts/BarlowSemiCondensed-SemiBold.ttf");
/// A capital is this share of the font's size, and this many texels, tall.
const CAPITAL: f32 = 0.7;
const TEXELS: f32 = 48.0;
/// A row of lettering reaches this far over its baseline and below it, in
/// heights of a capital.
pub const OVER: f32 = 1.14;
pub const UNDER: f32 = 0.33;
/// The texture's sides, and the texels between characters.
const SIZE: [usize; 2] = [1024, 512];
const GAP: usize = 8;

/// What lettering is drawn on.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum On {
    Green,
    Blue,
    /// Black letters; the others are white.
    White,
}

impl On {
    pub fn color(self) -> Color {
        match self {
            On::Green => Color::srgb(0.0, 0.34, 0.2),
            On::Blue => Color::srgb(0.0, 0.24, 0.52),
            On::White => Color::srgb(0.95, 0.95, 0.93),
        }
    }

    pub fn ink(self) -> Color {
        match self {
            On::White => Color::srgb(0.05, 0.05, 0.05),
            _ => On::White.color(),
        }
    }
}

pub struct Letters {
    /// Where each character's cell is in the texture, and its width in
    /// heights of a capital.
    cells: HashMap<(On, char), (Rect, f32)>,
    /// A plain white spot, for shapes that bring their own color.
    pub plain: Vec2,
    pub image: Image,
}

pub static LETTERS: LazyLock<Letters> = LazyLock::new(Letters::draw);

impl Letters {
    /// A character that has no cell takes the space's.
    pub fn cell(&self, on: On, c: char) -> (Rect, f32) {
        let cell = self.cells.get(&(on, c));
        let cell = cell.or_else(|| self.cells.get(&(on, ' ')));
        cell.copied().unwrap_or_default()
    }

    /// The width of a line, in heights of a capital.
    pub fn width(&self, on: On, text: &str) -> f32 {
        text.chars().map(|c| self.cell(on, c).1).sum()
    }

    fn draw() -> Self {
        let font = FontRef::from_index(FONT, 0).expect("the font is one");
        let em = TEXELS / CAPITAL;
        let advances = font.glyph_metrics(&[]).scale(em);
        let mut context = ScaleContext::new();
        let mut scaler = context.builder(font).size(em).build();
        let [across, down] = SIZE;
        let mut texels = vec![[255u8; 4]; across * down];
        let mut cells = HashMap::new();
        let height = ((OVER + UNDER) * TEXELS) as usize;
        let (mut x, mut y) = (GAP, GAP);
        let digits = '0'..='9';
        for (on, characters) in [
            (
                On::Green,
                (' '..='z').chain("éñ’½¼¾".chars()).collect::<Vec<_>>(),
            ),
            (On::Blue, digits.clone().collect()),
            (On::White, digits.collect()),
        ] {
            let [ground, ink] = [on.color(), on.ink()].map(|c| c.to_srgba().to_u8_array());
            // A strip of the texture is one color from end to end, so that
            // small copies of it do not mix in another sign's.
            let strip = |texels: &mut [[u8; 4]], y: usize| {
                texels[(y - GAP / 2) * across..(y + height + GAP / 2) * across].fill(ground);
            };
            strip(&mut texels, y);
            for c in characters {
                let glyph = font.charmap().map(c);
                let wide = advances.advance_width(glyph);
                if x + wide.ceil() as usize + GAP > across {
                    (x, y) = (GAP, y + height + GAP);
                    strip(&mut texels, y);
                }
                let share = |x: f32, y: f32| Vec2::new(x / across as f32, y / down as f32);
                let (left, top) = (x as f32, y as f32);
                let cell = Rect::from_corners(
                    share(left, top),
                    share(left + wide, top + (OVER + UNDER) * TEXELS),
                );
                cells.insert((on, c), (cell, wide / TEXELS));
                let drawn = Render::new(&[Source::Outline])
                    .format(Format::Alpha)
                    .render(&mut scaler, glyph);
                if let Some(drawn) = drawn {
                    let left = x as i32 + drawn.placement.left;
                    let top = y as i32 + (OVER * TEXELS) as i32 - drawn.placement.top;
                    let width = drawn.placement.width as usize;
                    for (k, &cover) in drawn.data.iter().enumerate() {
                        let at = (top + (k / width) as i32) as usize * across
                            + (left + (k % width) as i32) as usize;
                        texels[at] = std::array::from_fn(|i| {
                            let (a, b) = (f32::from(ground[i]), f32::from(ink[i]));
                            (a + (b - a) * f32::from(cover) / 255.0) as u8
                        });
                    }
                }
                x += wide.ceil() as usize + GAP;
            }
            (x, y) = (GAP, y + height + GAP);
        }
        // What is left below the last strip is white.
        let plain = Vec2::new(0.5, (y as f32 / down as f32 + 1.0) / 2.0);
        let mut image = Image::new(
            Extent3d {
                width: across as u32,
                height: down as u32,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            texels.into_flattened(),
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::RENDER_WORLD,
        );
        add_mips(&mut image);
        image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
            anisotropy_clamp: 16,
            ..ImageSamplerDescriptor::linear()
        });
        Self {
            cells,
            plain,
            image,
        }
    }
}
