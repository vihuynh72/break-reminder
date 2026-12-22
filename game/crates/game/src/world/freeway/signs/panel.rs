//! One green guide sign over the lanes to an exit: an arrow for each, and the
//! exit's number on a tab on top.

use super::face::Face;
use super::letters::{On, LETTERS, OVER, UNDER};
use super::number;
use crate::world::Geometry;
use bevy::{math::DVec3, prelude::*};
use pitstop_map::graph::Segment;

/// Height of a capital, m: twice the real ones', to read from 200 m on a
/// screen that shows a fraction of what an eye sees.
const CAPITAL: f32 = 0.75;
/// Widths and heights below are in heights of a capital.
const ROW: f32 = OVER + UNDER;
/// The exit's number is this tall.
const SMALL: f32 = 0.8;
const PAD: Vec2 = Vec2::new(0.8, 0.35);
const ARROW: f32 = 2.2;
/// From the middle of one lane to the next, m.
const LANE: f32 = 3.6;

pub struct Panel {
    exit: String,
    /// The way its arrows point, `1` for right and `-1` for left, and how
    /// many there are.
    arrows: (f32, usize),
}

impl Panel {
    /// The sign for the exit onto `ramp`, to the right or left from this many
    /// lanes, if it is known where that leads.
    pub fn new(ramp: &Segment, right: bool, lanes: usize) -> Option<Self> {
        (!ramp.places.is_empty()).then(|| Self {
            exit: number(ramp),
            arrows: (if right { 1.0 } else { -1.0 }, lanes),
        })
    }

    /// Its width and height, without the tab, in heights of a capital.
    fn inner(&self) -> Vec2 {
        let wide = (self.arrows.1 - 1) as f32 * LANE / CAPITAL + ARROW;
        Vec2::new(wide, ARROW) + PAD * 2.0
    }

    /// Its width and height without the tab, m.
    pub fn size(&self) -> Vec2 {
        self.inner() * CAPITAL
    }

    /// Draws it over `foot`, the middle of its lower edge, facing drivers
    /// whose right is `right`.
    pub fn draw(&self, geometry: &mut Geometry, foot: DVec3, right: DVec3) {
        let mut face = Face {
            geometry,
            foot,
            right,
            scale: CAPITAL,
        };
        let size = self.inner();
        face.board(Vec2::new(0.0, size.y / 2.0), size);
        if !self.exit.is_empty() {
            let text = format!("EXIT {}", self.exit);
            let wide = LETTERS.width(On::Green, &text) * SMALL;
            let tab = Vec2::new(wide + PAD.x, ROW * SMALL + 0.3);
            let at = Vec2::new((size.x - tab.x) / 2.0, size.y + tab.y / 2.0);
            face.board(at, tab);
            let line = [at.x, at.y - SMALL / 2.0];
            face.text(&text, line, wide, SMALL, On::Green);
        }
        let (side, lanes) = self.arrows;
        let from = (lanes - 1) as f32 * LANE / CAPITAL / -2.0;
        for k in 0..lanes {
            let at = Vec2::new(from + k as f32 * LANE / CAPITAL, size.y / 2.0);
            face.arrow(at, ARROW, side);
        }
    }
}

#[cfg(test)]
impl Panel {
    /// What it says.
    pub fn words(&self) -> String {
        let (side, lanes) = self.arrows;
        let arrows = if side > 0.0 { "->" } else { "<-" }.repeat(lanes);
        format!("EXIT {} / {arrows}", self.exit)
    }
}
