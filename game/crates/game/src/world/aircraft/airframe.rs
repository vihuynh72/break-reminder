//! The shapes of the planes: three sizes of jet, wheels and flaps down,
//! white with a colored fin. Invented, after no maker's.

use super::super::Geometry;
use bevy::{math::DVec3, prelude::*};
use std::f32::consts::TAU;

/// What a lamp is there for.
#[derive(Clone, Copy)]
pub enum Glow {
    Landing,
    Strobe,
    Beacon,
    Port,
    Starboard,
    Tail,
}

pub struct Lamp {
    pub at: Vec3,
    pub kind: Glow,
}

/// An airframe's measures, m: back from the nose, up from the ground its
/// wheels stand on.
pub struct Airframe {
    length: f32,
    /// The body's radius and its middle's height.
    radius: f32,
    height: f32,
    span: f32,
    /// The wing's root: how far behind the nose, and its chord.
    root: [f32; 2],
    tip_chord: f32,
    /// How far back the wing's tip lies from its root.
    sweep: f32,
    /// The engines' radius, length, how far out, how far behind the nose
    /// and how high.
    engine: [f32; 5],
    /// The fin's height over the body, and whether the tailplane sits on it.
    fin: f32,
    high_tail: bool,
    /// The fin's and the engines' color.
    accent: u32,
}

pub const AIRFRAMES: [Airframe; 3] = [
    // A single-aisle jet.
    Airframe {
        length: 38.5,
        radius: 1.95,
        height: 3.4,
        span: 35.0,
        root: [12.6, 7.6],
        tip_chord: 1.7,
        sweep: 8.2,
        engine: [1.05, 4.3, 4.9, 12.0, 1.75],
        fin: 7.0,
        high_tail: false,
        accent: 0x0F6E78,
    },
    // A regional jet.
    Airframe {
        length: 31.7,
        radius: 1.55,
        height: 3.0,
        span: 27.4,
        root: [10.6, 5.6],
        tip_chord: 1.5,
        sweep: 5.8,
        engine: [0.82, 3.6, 4.0, 9.8, 1.6],
        fin: 6.0,
        high_tail: false,
        accent: 0xC98A1E,
    },
    // A business jet.
    Airframe {
        length: 21.2,
        radius: 1.1,
        height: 2.1,
        span: 19.6,
        root: [8.0, 4.4],
        tip_chord: 1.2,
        sweep: 5.0,
        engine: [0.62, 3.4, 1.95, 13.6, 2.5],
        fin: 3.9,
        high_tail: true,
        accent: 0x35424F,
    },
];

const WHITE: u32 = 0xEDEFF0;
const BELLY: u32 = 0xA9AFB4;
const METAL: u32 = 0x9BA1A6;
const BLACK: u32 = 0x1B1E22;

fn color(rgb: u32) -> Color {
    let [_, r, g, b] = rgb.to_be_bytes();
    Color::srgb_u8(r, g, b)
}

/// Where the wing is `out` of the way to its tip on one side: the front
/// edge and the chord there.
fn wing(frame: &Airframe, side: f32, out: f32) -> (Vec3, f32) {
    let half = frame.span / 2.0;
    let low = frame.height - 0.62 * frame.radius;
    let at = Vec3::new(
        side * half * out,
        low + half * out * 0.1,
        frame.root[0] + frame.sweep * out,
    );
    (at, frame.root[1] + (frame.tip_chord - frame.root[1]) * out)
}

/// Where the main wheels' axles are, back from the nose.
fn axle(frame: &Airframe) -> f32 {
    let (edge, chord) = wing(frame, 1.0, 0.16);
    edge.z + 0.72 * chord
}

/// The plane's shape about the point of the ground between its main wheels,
/// where it pivots, its nose along -z.
pub fn airframe(frame: &Airframe) -> Geometry {
    let mut g = Geometry::new(DVec3::Z * f64::from(axle(frame)));
    let &Airframe {
        length,
        radius,
        height,
        ..
    } = frame;
    body(&mut g, frame);
    for side in [-1.0, 1.0] {
        // A wing in two pieces, the flap hanging behind the inner one.
        let section = |out: f32| {
            let (edge, chord) = wing(frame, side, out);
            let thick = 0.12 * chord;
            [
                edge,
                edge + Vec3::new(0.0, 0.6 * thick, 0.35 * chord),
                edge + Vec3::new(0.0, 0.1 * thick, chord),
                edge + Vec3::new(0.0, -0.4 * thick, 0.35 * chord),
            ]
        };
        loft(&mut g, &section(0.0), &section(1.0), BELLY);
        let flap = |out: f32| {
            let (edge, chord) = wing(frame, side, out);
            let hinge = edge + Vec3::new(0.0, -0.02 * chord, 0.9 * chord);
            let (deep, drop) = (0.3 * chord, 0.17 * chord);
            [
                hinge,
                hinge + Vec3::new(0.0, 0.12 - drop, deep),
                hinge + Vec3::new(0.0, -0.05 - drop, deep),
                hinge - Vec3::Y * 0.15,
            ]
        };
        loft(&mut g, &flap(0.12), &flap(0.62), METAL);
        // The wing's tip turned up.
        let (edge, chord) = wing(frame, side, 0.99);
        let tip = |up: f32, back: f32, chord: f32| {
            let foot = edge + Vec3::new(side * up * 0.25, up, back);
            fin_section(foot, chord, 0.08)
        };
        let up = 0.065 * frame.span;
        let ends = [tip(0.0, 0.0, chord), tip(up, 0.8 * up, 0.45 * chord)];
        loft(&mut g, &ends[0], &ends[1], frame.accent);
        engine(&mut g, frame, side);
        // The main wheels, two a side, on one leg.
        let (edge, _) = wing(frame, side, 0.16);
        let main = Vec3::new(edge.x, 0.55, axle(frame));
        wheels(&mut g, main, 0.55, edge.y);
    }
    let front = Vec3::new(0.0, 0.4, 0.11 * length);
    wheels(&mut g, front, 0.4, height - 0.8 * radius);

    // The fin, and the tailplane on it or on the body.
    let foot = Vec3::new(0.0, height + 0.75 * radius, 0.80 * length);
    let chord = 0.155 * length;
    let top = foot + Vec3::new(0.0, frame.fin, 0.135 * length);
    let fin = [
        fin_section(foot, chord, 0.32),
        fin_section(top, 0.42 * chord, 0.14),
    ];
    loft(&mut g, &fin[0], &fin[1], frame.accent);
    let (middle, half) = if frame.high_tail {
        (top - Vec3::Y * 0.1, 0.18 * frame.span)
    } else {
        let low = Vec3::new(0.0, height + 0.45 * radius, 0.875 * length);
        (low, 0.19 * frame.span)
    };
    for side in [-1.0, 1.0] {
        let section = |out: f32, chord: f32| {
            let edge = middle + Vec3::new(side * half * out, 0.1 * half * out, 0.6 * half * out);
            [
                edge,
                edge + Vec3::new(0.0, 0.06 * chord, 0.4 * chord),
                edge + Vec3::new(0.0, 0.0, chord),
                edge + Vec3::new(0.0, -0.06 * chord, 0.4 * chord),
            ]
        };
        let chord = 0.09 * length;
        loft(
            &mut g,
            &section(0.0, chord),
            &section(1.0, 0.4 * chord),
            BELLY,
        );
    }
    g
}

/// The body: a round tube, white over a grey belly, with its windows.
fn body(g: &mut Geometry, frame: &Airframe) {
    const SIDES: usize = 16;
    let (l, r) = (frame.length, frame.radius);
    // How far back, how wide and how much higher, in radii but for the
    // tail's places, which are shares of the length.
    let rings = [
        [0.0, 0.03, -0.25],
        [0.18 * r, 0.27, -0.23],
        [0.6 * r, 0.52, -0.17],
        [1.35 * r, 0.77, -0.08],
        [2.3 * r, 0.94, -0.02],
        [3.4 * r, 1.0, 0.0],
        [0.66 * l, 1.0, 0.0],
        [0.77 * l, 0.86, 0.13],
        [0.88 * l, 0.55, 0.38],
        [0.97 * l, 0.2, 0.62],
        [l, 0.07, 0.7],
    ];
    let point = |k: usize, j: usize| {
        let [z, wide, up] = rings[k];
        let (sin, cos) = (TAU * j as f32 / SIDES as f32).sin_cos();
        let out = Vec3::new(sin, cos, 0.0);
        let middle = Vec3::new(0.0, frame.height + up * r, z);
        (middle + out * wide * r, out)
    };
    for k in 0..rings.len() - 1 {
        // How much the skin faces ahead or behind.
        let lean = (rings[k][1] - rings[k + 1][1]) * r / (rings[k + 1][0] - rings[k][0]);
        for j in 0..SIDES {
            let corners = [(k, j), (k + 1, j), (k + 1, j + 1), (k, j + 1)];
            // The pilots' windows, over the nose; the belly, low.
            let paint = match j {
                0..=2 | 13..=15 if k == 3 => BLACK,
                5..=10 => BELLY,
                _ => WHITE,
            };
            let ids = corners.map(|(k, j)| {
                let (p, out) = point(k, j);
                let normal = (out + Vec3::Z * lean).normalize();
                g.vertex(p.as_dvec3(), normal, Vec2::ZERO, color(paint))
            });
            g.quad(ids);
        }
    }
    // The row of windows, one dark line from the street.
    for side in [-1.0, 1.0] {
        let x = side * (r * r * (1.0 - 0.3 * 0.3)).sqrt() * 1.012;
        let [low, high] = [0.17, 0.36].map(|up| frame.height + up * r);
        let row = |z: f32| [Vec3::new(x, low, z), Vec3::new(x * 0.98, high, z)];
        let ([a, b], [d, c]) = (row(0.15 * l), row(0.74 * l));
        let corners = if side > 0.0 {
            [a, b, c, d]
        } else {
            [a, d, c, b]
        };
        let ids = corners.map(|p| g.vertex(p.as_dvec3(), Vec3::X * side, Vec2::ZERO, color(BLACK)));
        g.quad(ids);
    }
}

fn engine(g: &mut Geometry, frame: &Airframe, side: f32) {
    let [r, long, out, back, up] = frame.engine;
    let ring = |z: f32, r: f32| -> [Vec3; 10] {
        std::array::from_fn(|k| {
            let (sin, cos) = (TAU * k as f32 / 10.0).sin_cos();
            Vec3::new(side * out + sin * r, up + cos * r, back + z)
        })
    };
    loft(g, &ring(0.0, 0.92 * r), &ring(0.3 * long, r), WHITE);
    loft(
        g,
        &ring(0.3 * long, r),
        &ring(0.75 * long, 0.86 * r),
        frame.accent,
    );
    loft(
        g,
        &ring(0.75 * long, 0.55 * r),
        &ring(long, 0.36 * r),
        METAL,
    );
    // The dark of the fan.
    loft(g, &ring(-0.02, 0.8 * r), &ring(0.1, 0.8 * r), BLACK);
    // What holds it: up to the wing, or in to the body.
    let hold = |p: Vec3| fin_section(p, 0.6 * long, 0.3);
    let from = Vec3::new(side * out, up + 0.8 * r, back + 0.25 * long);
    let to = if frame.high_tail {
        Vec3::new(side * 0.5 * frame.radius, up, back + 0.25 * long)
    } else {
        let (edge, chord) = wing(frame, side, 2.0 * out / frame.span);
        Vec3::new(edge.x, edge.y, edge.z + 0.1 * chord)
    };
    loft(g, &hold(from), &hold(to), BELLY);
}

/// Two wheels side by side about an axle's middle, and the leg up from it.
fn wheels(g: &mut Geometry, axle: Vec3, r: f32, top: f32) {
    let ring = |x: f32| -> [Vec3; 8] {
        std::array::from_fn(|k| {
            let (sin, cos) = (TAU * k as f32 / 8.0).sin_cos();
            axle + Vec3::new(x, r * cos, r * sin)
        })
    };
    for x in [-0.8 * r, 0.8 * r] {
        loft(g, &ring(x - 0.3 * r), &ring(x + 0.3 * r), BLACK);
    }
    let leg = |y: f32| fin_section(Vec3::new(axle.x, y, axle.z - 0.12), 0.24, 0.2);
    loft(g, &leg(axle.y), &leg(top), METAL);
}

/// A level slice through a fin: its front edge, how long it is and how
/// thick.
fn fin_section(edge: Vec3, chord: f32, thick: f32) -> [Vec3; 4] {
    let side = Vec3::new(thick / 2.0, 0.0, 0.35 * chord);
    [
        edge,
        edge + side,
        edge + Vec3::Z * chord,
        edge + side * Vec3::new(-1.0, 1.0, 1.0),
    ]
}

/// A solid between two outlines of as many corners, flat-sided and closed at
/// both ends.
fn loft(g: &mut Geometry, from: &[Vec3], to: &[Vec3], rgb: u32) {
    let n = from.len();
    let middle = from.iter().chain(to).sum::<Vec3>() / (2 * n) as f32;
    let mut face = |corners: &[Vec3]| {
        let [a, b, c] = [corners[0], corners[1], corners[corners.len() - 1]];
        let normal = (b - a).cross(c - a).normalize_or_zero();
        let center = corners.iter().sum::<Vec3>() / corners.len() as f32;
        // Whichever way the outlines run, a face looks away from the middle.
        let out = normal.dot(center - middle) >= 0.0;
        let normal = if out { normal } else { -normal };
        let first = g.vertex_count();
        for p in corners {
            g.vertex(p.as_dvec3(), normal, Vec2::ZERO, color(rgb));
        }
        for k in 1..corners.len() as u32 - 1 {
            let [b, c] = if out { [k, k + 1] } else { [k + 1, k] };
            g.triangle(first, first + b, first + c);
        }
    };
    for k in 0..n {
        let next = (k + 1) % n;
        face(&[from[k], from[next], to[next], to[k]]);
    }
    face(from);
    face(to);
}

/// Its lamps, about the same point.
pub fn lamps(frame: &Airframe) -> Vec<Lamp> {
    let (l, r, h) = (frame.length, frame.radius, frame.height);
    let lamp = |kind, at| Lamp {
        at: at - Vec3::Z * axle(frame),
        kind,
    };
    let mut lamps = vec![
        lamp(Glow::Landing, Vec3::new(0.0, 0.45 * h, 0.105 * l)),
        lamp(Glow::Beacon, Vec3::new(0.0, h - 1.02 * r, 0.42 * l)),
        lamp(Glow::Beacon, Vec3::new(0.0, h + 1.02 * r, 0.42 * l)),
        lamp(Glow::Tail, Vec3::new(0.0, h + 0.7 * r, l + 0.05)),
    ];
    for (side, wingtip) in [(-1.0, Glow::Port), (1.0, Glow::Starboard)] {
        let (edge, _) = wing(frame, side, 0.13);
        lamps.push(lamp(Glow::Landing, edge - Vec3::Z * 0.1));
        let (edge, chord) = wing(frame, side, 1.0);
        lamps.push(lamp(wingtip, edge + Vec3::new(side * 0.1, 0.0, 0.1)));
        let strobe = edge + Vec3::new(side * 0.1, 0.0, 0.8 * chord);
        lamps.push(lamp(Glow::Strobe, strobe));
    }
    lamps
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn planes_stand_on_their_wheels_and_look_outward() {
        for frame in &AIRFRAMES {
            let g = airframe(frame);
            let low = g.positions.iter().map(|p| p[1]).fold(f32::MAX, f32::min);
            assert!(low.abs() < 0.05, "{low}");
            let mut volume = 0.0;
            for t in g.indices.chunks_exact(3) {
                let [a, b, c] = [t[0], t[1], t[2]].map(|k| Vec3::from(g.positions[k as usize]));
                let face = (b - a).cross(c - a);
                volume += a.dot(face) / 6.0;
                let normal = Vec3::from(g.normals[t[0] as usize]);
                assert!(face.length() < 1e-6 || face.dot(normal) > 0.0);
            }
            assert!(volume > 0.0);
        }
    }
}
