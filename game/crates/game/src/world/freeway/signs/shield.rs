//! Route shields as plain shapes with the route's number on them.

use super::face::Face;
use super::letters::{On, LETTERS};
use bevy::prelude::*;

/// Height of a shield, in heights of a capital.
pub const SHIELD: f32 = 2.4;
const RED: Color = Color::srgb(0.69, 0.12, 0.18);
/// Outlines of the right half of each shield, from the middle of its foot
/// up to the middle of its top, for one a unit tall.
const INTERSTATE: [(f32, f32); 11] = [
    (0.0, -0.5),
    (0.17, -0.465),
    (0.33, -0.4),
    (0.48, -0.28),
    (0.585, -0.125),
    (0.62, 0.03),
    (0.61, 0.19),
    (0.585, 0.33),
    (0.555, 0.495),
    (0.28, 0.455),
    (0.0, 0.495),
];
const US: [(f32, f32); 18] = [
    (0.0, -0.48),
    (0.09, -0.42),
    (0.19, -0.4),
    (0.39, -0.397),
    (0.515, -0.34),
    (0.587, -0.234),
    (0.61, -0.14),
    (0.594, -0.047),
    (0.563, 0.047),
    (0.556, 0.14),
    (0.578, 0.22),
    (0.61, 0.29),
    (0.416, 0.484),
    (0.312, 0.444),
    (0.2, 0.428),
    (0.094, 0.444),
    (0.03, 0.47),
    (0.0, 0.484),
];
const CALIFORNIA: [(f32, f32); 11] = [
    (0.0, -0.5),
    (0.25, -0.488),
    (0.4, -0.45),
    (0.475, -0.388),
    (0.5, -0.3),
    (0.5, -0.15),
    (0.475, 0.0),
    (0.412, 0.175),
    (0.3, 0.338),
    (0.15, 0.445),
    (0.0, 0.5),
];
/// The red of an interstate's shield starts this far up it.
const BAND: f32 = 0.27;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum System {
    Interstate,
    Us,
    California,
}

/// A numbered route, and the way along it as signs give it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Route {
    system: System,
    pub number: String,
    pub way: String,
}

impl Route {
    /// "I 280 North", "US 101" or "CA 87 South".
    pub fn parse(text: &str) -> Option<Self> {
        let mut words = text.split_whitespace();
        let system = match words.next()? {
            "I" => System::Interstate,
            "US" => System::Us,
            "CA" => System::California,
            _ => return None,
        };
        Some(Self {
            system,
            number: words.next()?.to_string(),
            way: words.next().unwrap_or_default().to_uppercase(),
        })
    }

    /// How much wider its shield is: three digits take a wide one.
    fn stretch(&self) -> f32 {
        if self.number.len() > 2 {
            1.25
        } else {
            1.0
        }
    }

    /// Its shield's outline, counter-clockwise, for one a unit tall.
    fn outline(&self) -> Vec<Vec2> {
        let half: &[(f32, f32)] = match self.system {
            System::Interstate => &INTERSTATE,
            System::Us => &US,
            System::California => &CALIFORNIA,
        };
        let left = half[1..half.len() - 1].iter().rev().map(|&(x, y)| (-x, y));
        let wide = Vec2::new(self.stretch(), 1.0);
        let all = half.iter().copied().chain(left);
        all.map(|p| Vec2::from(p) * wide).collect()
    }

    /// Its shield's width, in heights of a capital.
    pub fn width(&self) -> f32 {
        let half = self.outline().iter().map(|p| p.x).fold(0.0, f32::max);
        2.0 * half * SHIELD
    }

    /// The number on a shield a unit tall: the height of its digits and how
    /// far under the middle they are centered.
    fn digits(&self) -> (On, f32, f32) {
        match self.system {
            System::Interstate => (On::Blue, 0.42, 0.03),
            System::Us => (On::White, 0.5, 0.0),
            System::California => (On::Green, 0.4, 0.12),
        }
    }

    pub fn draw(&self, face: &mut Face, middle: Vec2) {
        let whole = self.outline();
        // A shape on the shield, seen from a point `up` it.
        let mut fill = |points: &[Vec2], share: f32, up: f32, layer: i32, color: Color| {
            let place = |p: Vec2| middle + p * SHIELD * share;
            let points: Vec<Vec2> = points.iter().map(|&p| place(p)).collect();
            face.shape(place(Vec2::Y * up), &points, layer, color);
        };
        let (on, tall, low) = self.digits();
        fill(&whole, 1.0, 0.0, 2, On::White.color());
        match self.system {
            System::Interstate => {
                fill(&whole, 0.93, 0.0, 3, on.color());
                // Cut off level, over a white line.
                let above = |cut: f32| -> Vec<Vec2> {
                    let top = whole.iter().copied().filter(|p| p.y > cut);
                    let ends = [0.597, -0.597].map(|x| Vec2::new(x * self.stretch(), cut));
                    [ends[0]].into_iter().chain(top).chain([ends[1]]).collect()
                };
                fill(&above(BAND - 0.03), 0.93, 0.35, 5, On::White.color());
                fill(&above(BAND), 0.93, 0.35, 6, RED);
            }
            System::California => fill(&whole, 0.84, 0.0, 3, on.color()),
            System::Us => {}
        }
        let tall = tall * SHIELD;
        let wide = LETTERS.width(on, &self.number) * tall;
        let line = [middle.x, middle.y - tall / 2.0 - low * SHIELD];
        face.text(&self.number, line, wide, tall, on);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_stay_inside_their_shields() {
        for text in ["I 880", "US 101", "CA 87", "CA 237"] {
            let route = Route::parse(text).unwrap();
            let (on, tall, low) = route.digits();
            let wide = LETTERS.width(on, &route.number) * tall;
            let rim = route.outline();
            for y in [-low - 0.6 * tall, tall / 2.0 - low] {
                let edges = rim.windows(2).filter(|e| (e[0].y > y) != (e[1].y > y));
                let across = edges.map(|e| e[0].lerp(e[1], (y - e[0].y) / (e[1].y - e[0].y)).x);
                let edge = across.map(f32::abs).fold(f32::MAX, f32::min);
                assert!(wide / 2.0 < edge, "{text} at {y}: {wide} across, {edge}");
            }
        }
    }
}
