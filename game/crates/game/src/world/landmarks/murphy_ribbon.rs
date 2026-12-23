//! The maroon ribbon with the street's name arched over the north end of
//! the old block of South Murphy Avenue in Sunnyvale.
//!
//! Sources: by eye from a photograph on Wikimedia Commons ("Historic Murphy
//! Avenue, Sunnyvale (May 2025)"), for shape and color only, set out on the
//! avenue's own axes.

use super::kit::{Finish, Kit};
use super::murphy_avenue::{on, AVENUE, WEST_SIDE};
use super::office_walls::paint;
use super::san_pedro_parts::{lettering, Letter};
use super::Landmark;
use crate::street_names::signs;

pub const RIBBON: Landmark = Landmark {
    name: "Historic Murphy Avenue, ribbon",
    // It hangs over the open street.
    replaces: &[],
    bounds: [[10.0, -4.0, -92.0], [36.0, 8.0, -79.0]],
    build: ribbon,
    ..WEST_SIDE
};

/// Where the ribbon hangs, the radius its three pieces curve by and the
/// height of the middle one's foot.
const ARCH: f64 = -88.5;
const RADIUS: f64 = 26.0;
const ARCH_FOOT: f64 = 5.2;

/// The street's name on a maroon ribbon in three pieces, the middle one
/// higher and in front, on two arched steel tubes between posts at the
/// curbs. It reads from both ends of the avenue.
fn ribbon(kit: &mut Kit) {
    const MAROON: Finish = Finish::Paint(0x7C1F2C, 0.6, 0.0);
    const GOLD: Finish = Finish::Paint(0xD9A83F, 0.5, 0.2);
    const LETTERS: Finish = Finish::Paint(0xF3F0E8, 0.6, 0.0);
    const STEEL: Finish = paint(0x2F3B39);
    // The foot of the ribbon `t` m along its curve, raised by `up`.
    let curve = |t: f64, up: f64| {
        let a = t / RADIUS;
        [
            (RADIUS + up) * a.sin(),
            ARCH_FOOT - RADIUS + (RADIUS + up) * a.cos(),
        ]
    };
    let at = |out: f64| on(1.0, ARCH + out, 0.0, 0.0);
    let north = AVENUE.bearing + 180.0;
    let s = &mut kit.signature;
    for up in [-0.1, 0.35] {
        let tube: Vec<[f64; 2]> = (-6..=6).map(|k| curve(1.5 * f64::from(k), up)).collect();
        for w in tube.windows(2) {
            let [a, c] = [w[0], w[1]].map(|p| on(1.0, ARCH, p[1], p[0]));
            s.bar(a, c, 0.14, STEEL);
        }
    }
    let piece = |[from, to]: [f64; 2], [low, high]: [f64; 2], tail: f64| {
        let step = |k: u32| from + (to - from) * f64::from(k) / 5.0;
        let mut edge: Vec<[f64; 2]> = (0..=5).map(|k| curve(step(k), low)).collect();
        if tail > 0.0 {
            edge.push(curve(to - 0.4, (low + high) / 2.0));
        }
        edge.extend((0..=5).rev().map(|k| curve(step(k), high)));
        if tail < 0.0 {
            edge.push(curve(from + 0.4, (low + high) / 2.0));
        }
        edge
    };
    s.upright(
        &piece([-6.4, -2.4], [-0.35, 0.75], -1.0),
        at(0.0),
        north,
        0.3,
        MAROON,
    );
    s.upright(
        &piece([2.4, 6.4], [-0.35, 0.75], 1.0),
        at(0.0),
        north,
        0.3,
        MAROON,
    );
    s.upright(
        &piece([-2.8, 2.8], [0.1, 1.35], 0.0),
        at(0.0),
        north,
        0.62,
        MAROON,
    );
    for (way, out) in [(north, -1.0), (AVENUE.bearing, 1.0)] {
        for (text, middle, foot, height, depth) in [
            ("Historic", -4.55, -0.05, 0.42, 0.17),
            ("Murphy", 0.0, 0.42, 0.62, 0.33),
            ("Avenue", 4.55, -0.05, 0.42, 0.17),
        ] {
            let word = along(text, middle, height, |t| curve(t, foot));
            lettering(s, at(out * depth), way, &word, 0.2 * height, LETTERS);
            let half = if middle == 0.0 { 2.75 } else { 1.9 };
            for edge in [foot - 0.2, foot + height + 0.2] {
                let points: Vec<[f64; 2]> = (0..=5)
                    .map(|k| curve(middle - half + 2.0 * half * f64::from(k) / 5.0, edge))
                    .collect();
                let line: Vec<_> = points.windows(2).map(|w| [w[0], w[1]]).collect();
                kit.fine.strokes(at(out * depth), way, &line, 0.05, GOLD);
            }
        }
    }
    for side in [-1.0, 1.0] {
        let [x, y] = curve(9.0, 0.1);
        let foot = on(side, ARCH, -2.0, x);
        kit.body.bar(foot, on(side, ARCH, y + 0.3, x), 0.3, STEEL);
        kit.posts(&[[foot[0], foot[2]]], 0.25);
    }
}

/// `text` in capitals `height` m tall about `middle` m along a curve, each
/// letter upright on it.
fn along(text: &str, middle: f64, height: f64, curve: impl Fn(f64) -> [f64; 2]) -> Vec<Letter> {
    const STRETCH: f64 = 1.1;
    let wide = |c: char| f64::from(signs::advance(c)) * height * STRETCH;
    let mut t = middle - text.chars().map(wide).sum::<f64>() / 2.0;
    let mut letters = Vec::new();
    for c in text.chars() {
        let step = wide(c);
        letters.push(Letter {
            c,
            foot: curve(t + step / 2.0),
            lean: ((t + step / 2.0) / RADIUS).to_degrees(),
            height,
            stretch: STRETCH,
        });
        t += step;
    }
    letters
}
