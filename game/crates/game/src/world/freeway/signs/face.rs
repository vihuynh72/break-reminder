//! Drawing on the face of a sign.

use crate::world::Geometry;
use bevy::{math::DVec3, prelude::*};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};

/// Meters each layer of a sign stands off the one under it.
const LAYER: f64 = 0.006;
const BACK: Color = Color::srgb(0.5, 0.51, 0.52);
const GREEN: Color = Color::srgb(0.0, 0.34, 0.2);
const WHITE: Color = Color::srgb(0.95, 0.95, 0.93);

/// A sign that faces drivers whose right is `right`. Points on it are from
/// `foot`, the middle of its lower edge, in units of `scale` meters.
pub struct Face<'a> {
    pub geometry: &'a mut Geometry,
    pub foot: DVec3,
    pub right: DVec3,
    pub scale: f32,
}

impl Face<'_> {
    fn vertex(&mut self, p: Vec2, layer: i32, color: Color) -> u32 {
        let out = self.right.cross(DVec3::Y);
        let p = (p * self.scale).as_dvec2();
        let at = self.foot + self.right * p.x + DVec3::Y * p.y + out * (f64::from(layer) * LAYER);
        self.geometry.vertex(at, out.as_vec3(), Vec2::ZERO, color)
    }

    /// A filled shape whose whole outline, counter-clockwise, is in sight of
    /// its middle.
    pub fn shape(&mut self, middle: Vec2, outline: &[Vec2], layer: i32, color: Color) {
        let hub = self.vertex(middle, layer, color);
        let rim = outline.iter().map(|&p| self.vertex(p, layer, color));
        let rim: Vec<u32> = rim.collect();
        for (k, &from) in rim.iter().enumerate() {
            self.geometry.triangle(hub, from, rim[(k + 1) % rim.len()]);
        }
    }

    /// A green board with round corners, a white line round it and a bare
    /// back.
    pub fn board(&mut self, middle: Vec2, size: Vec2) {
        const BORDER: f32 = 0.09;
        const CORNER: f32 = 0.45;
        let rim = |inset: f32| -> Vec<Vec2> {
            let (half, round) = (size / 2.0 - inset, CORNER - inset);
            let corner = |k: u8| {
                let turn = Vec2::from_angle(FRAC_PI_2 * f32::from(k));
                let center = middle + turn.rotate(Vec2::ONE) * (half - round);
                (0..=4u8).map(move |j| {
                    let a = Vec2::from_angle(FRAC_PI_2 * f32::from(j) / 4.0);
                    center + turn.rotate(a) * round
                })
            };
            (0..4).flat_map(corner).collect()
        };
        self.shape(middle, &rim(0.0), 0, WHITE);
        self.shape(middle, &rim(BORDER), 1, GREEN);
        let (right, foot) = (self.right, self.foot);
        self.foot += right * f64::from(2.0 * middle.x * self.scale);
        self.right = -right;
        self.shape(middle, &rim(0.0), 0, BACK);
        (self.right, self.foot) = (right, foot);
    }

    /// An arrow up and to the side, `long` from end to end: right for a
    /// `side` of 1, left for -1.
    pub fn arrow(&mut self, middle: Vec2, long: f32, side: f32) {
        let turn = Vec2::from_angle(side * -FRAC_PI_4);
        for points in [
            [(-0.09, -0.5), (0.09, -0.5), (0.09, 0.2), (-0.09, 0.2)],
            [(-0.32, 0.02), (0.0, 0.14), (0.32, 0.02), (0.0, 0.5)],
        ] {
            let points = points.map(|p| middle + turn.rotate(Vec2::from(p) * long));
            let hub = points.iter().sum::<Vec2>() / 4.0;
            self.shape(hub, &points, 2, WHITE);
        }
    }
}
