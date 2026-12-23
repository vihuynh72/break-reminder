//! How a map pack writes its many numbers: in whole steps of `STEP` from
//! what the numbers before let one expect, most of which fit one byte.

use serde::de::{SeqAccess, Visitor};
use serde::{Deserializer, Serializer};
use std::fmt;
use std::marker::PhantomData;

/// Steps to a meter: a place is kept to 2 mm, land to 4 mm.
const STEPS: f64 = 256.0;
/// Room is made at once for this many at most, whatever a damaged file says.
const ROOM: usize = 1 << 16;

/// A place on the ground plane or in space.
pub trait Point: Copy + Default + PartialEq + std::ops::IndexMut<usize, Output = f64> {
    const AXES: usize;
}

impl Point for glam::DVec2 {
    const AXES: usize = 2;
}

impl Point for glam::DVec3 {
    const AXES: usize = 3;
}

/// Points along a line, each expected as far on as the one before it.
pub mod line {
    use super::*;

    /// Where the line is, along each axis, and the step that led there.
    #[derive(Default)]
    struct Ahead {
        at: [i64; 3],
        step: [i64; 3],
    }

    impl Ahead {
        /// Goes on to `v` along `axis`; the `first` point led nowhere yet.
        fn go(&mut self, axis: usize, v: i64, first: bool) {
            self.step[axis] = if first { 0 } else { v - self.at[axis] };
            self.at[axis] = v;
        }

        fn next(&self, axis: usize) -> i64 {
            self.at[axis] + self.step[axis]
        }
    }

    pub fn serialize<P: Point, S: Serializer>(line: &[P], to: S) -> Result<S::Ok, S::Error> {
        let mut ahead = Ahead::default();
        let off = |k: usize| {
            let v = (line[k / P::AXES][k % P::AXES] * STEPS).round() as i64;
            let off = v - ahead.next(k % P::AXES);
            ahead.go(k % P::AXES, v, k < P::AXES);
            off as i32
        };
        to.collect_seq((0..line.len() * P::AXES).map(off))
    }

    struct Line<P>(PhantomData<P>);

    impl<'a, P: Point> Visitor<'a> for Line<P> {
        type Value = Vec<P>;

        fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
            f.write_str("the points of a line")
        }

        fn visit_seq<A: SeqAccess<'a>>(self, mut from: A) -> Result<Vec<P>, A::Error> {
            let count = from.size_hint().unwrap_or(0) / P::AXES;
            let mut line = Vec::with_capacity(count.min(ROOM));
            let mut ahead = Ahead::default();
            loop {
                let mut p = P::default();
                for axis in 0..P::AXES {
                    let Some(off) = from.next_element::<i32>()? else {
                        return Ok(apart(line));
                    };
                    let v = ahead.next(axis) + i64::from(off);
                    ahead.go(axis, v, line.is_empty());
                    p[axis] = v as f64 / STEPS;
                }
                line.push(p);
            }
        }
    }

    /// Without points that rounding laid on the one before them, as from one
    /// to the next there would be no way ahead. A line keeps two points.
    fn apart<P: Point>(mut line: Vec<P>) -> Vec<P> {
        let two = line.len() > 1;
        line.dedup();
        if two && line.len() == 1 {
            line.push(line[0]);
        }
        line
    }

    pub fn deserialize<'a, P: Point, D: Deserializer<'a>>(from: D) -> Result<Vec<P>, D::Error> {
        from.deserialize_seq(Line(PhantomData))
    }
}

/// The heights of a square grid, row by row, each expected in one plane with
/// those north, west and north-west of it. They are rounded down, so no land
/// comes up over a road for it.
pub mod land {
    use super::*;

    /// What the height after those `before` it is expected to be, in a grid
    /// `side` wide.
    fn plane(before: &[i64], side: usize) -> i64 {
        let k = before.len();
        match (k % side, k / side) {
            (0, 0) => 0,
            (0, _) => before[k - side],
            (_, 0) => before[k - 1],
            _ => before[k - 1] + before[k - side] - before[k - side - 1],
        }
    }

    pub fn serialize<S: Serializer>(heights: &[f32], to: S) -> Result<S::Ok, S::Error> {
        let side = heights.len().isqrt().max(1);
        let all: Vec<i64> = (heights.iter())
            .map(|&h| (f64::from(h) * STEPS).floor() as i64)
            .collect();
        to.collect_seq((0..all.len()).map(|k| (all[k] - plane(&all[..k], side)) as i32))
    }

    struct Land;

    impl<'a> Visitor<'a> for Land {
        type Value = Vec<f32>;

        fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
            f.write_str("the heights of a grid")
        }

        fn visit_seq<A: SeqAccess<'a>>(self, mut from: A) -> Result<Vec<f32>, A::Error> {
            let count = from.size_hint().unwrap_or(0);
            let side = count.isqrt().max(1);
            let mut all: Vec<i64> = Vec::with_capacity(count.min(ROOM));
            while let Some(off) = from.next_element::<i32>()? {
                all.push(plane(&all, side) + i64::from(off));
            }
            Ok(all.iter().map(|&h| (h as f64 / STEPS) as f32).collect())
        }
    }

    pub fn deserialize<'a, D: Deserializer<'a>>(from: D) -> Result<Vec<f32>, D::Error> {
        from.deserialize_seq(Land)
    }
}

/// One place by itself.
pub mod point {
    use super::*;

    pub fn serialize<P: Point, S: Serializer>(p: &P, to: S) -> Result<S::Ok, S::Error> {
        line::serialize(std::slice::from_ref(p), to)
    }

    pub fn deserialize<'a, P: Point, D: Deserializer<'a>>(from: D) -> Result<P, D::Error> {
        let one = line::deserialize(from)?.pop();
        one.ok_or_else(|| serde::de::Error::custom("a place without numbers"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pack::tests::again;
    use crate::tile::{HeightGrid, Rail, RailKind};
    use glam::DVec2;

    #[test]
    fn places_come_back_to_2_mm_and_take_a_few_bytes() {
        // A bend of 200 m radius, a point every 10 m, 20 km from the origin.
        let at = |k: usize| DVec2::from_angle(k as f64 * 0.05) * 200.0 - 20_000.0;
        let path: Vec<DVec2> = (0..60).map(at).collect();
        let kind = RailKind::Railway;
        let (rail, bytes) = again(&Rail {
            kind,
            path: path.clone(),
        });
        let off = path
            .iter()
            .zip(&rail.path)
            .map(|(a, b)| (*a - *b).abs().max_element());
        assert!(off.fold(0.0, f64::max) <= 0.5 / STEPS);
        assert!(bytes < 60 * 5, "{bytes} bytes");
        assert_eq!(again(&rail).0, rail);
    }

    #[test]
    fn no_point_of_a_line_lies_on_the_one_before_it() {
        let kind = RailKind::Railway;
        let back = |xs: &[f64]| {
            let path = xs.iter().map(|&x| DVec2::new(x, 7.0)).collect();
            let (rail, _) = again(&Rail { kind, path });
            rail.path.iter().map(|p| p.x).collect::<Vec<_>>()
        };
        // The last two are 1 mm apart, less than a step.
        assert_eq!(back(&[0.0, 10.0, 20.0, 20.001]), [0.0, 10.0, 20.0]);
        assert_eq!(back(&[5.0, 5.001]), [5.0, 5.0], "still a line");
    }

    #[test]
    fn land_comes_back_no_higher_and_at_most_4_mm_lower() {
        let slope = |k: usize| (k % 129) as f32 * 0.37 - (k / 129) as f32 * 1.13;
        let heights: Vec<f32> = (0..129 * 129).map(slope).collect();
        let (n, cell) = (129, 4.0);
        let (grid, bytes) = again(&HeightGrid { n, cell, heights });
        for (k, &h) in grid.heights.iter().enumerate() {
            let low = f64::from(slope(k)) - f64::from(h);
            assert!((0.0..1.0 / STEPS).contains(&low), "{low} m lower");
        }
        assert!(bytes < 129 * 129 * 11 / 10, "{bytes} bytes");
    }
}
