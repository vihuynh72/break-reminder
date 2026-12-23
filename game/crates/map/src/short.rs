//! How a map pack writes its many numbers: in whole steps of `STEP` from
//! what the numbers before let one expect, most of which fit one byte.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Steps to a meter: a place is kept to 2 mm, land to 4 mm.
const STEPS: f64 = 256.0;

fn whole(v: f64) -> i64 {
    (v * STEPS).round() as i64
}

/// A place on the ground plane or in space.
pub trait Point: Copy + Default + std::ops::IndexMut<usize, Output = f64> {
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

    /// What number `k` is expected to be, after those `before` it.
    fn ahead(before: &[i64], axes: usize) -> i64 {
        let k = before.len();
        match k / axes {
            0 => 0,
            1 => before[k - axes],
            _ => 2 * before[k - axes] - before[k - 2 * axes],
        }
    }

    pub fn serialize<P: Point, S: Serializer>(line: &[P], to: S) -> Result<S::Ok, S::Error> {
        let all: Vec<i64> = (line.iter())
            .flat_map(|p| (0..P::AXES).map(|i| whole(p[i])))
            .collect();
        let steps = (0..all.len()).map(|k| (all[k] - ahead(&all[..k], P::AXES)) as i32);
        steps.collect::<Vec<_>>().serialize(to)
    }

    pub fn deserialize<'a, P: Point, D: Deserializer<'a>>(from: D) -> Result<Vec<P>, D::Error> {
        let mut all: Vec<i64> = Vec::new();
        for step in Vec::<i32>::deserialize(from)? {
            all.push(ahead(&all, P::AXES) + i64::from(step));
        }
        let point = |place: &[i64]| {
            let mut p = P::default();
            for (i, &v) in place.iter().enumerate() {
                p[i] = v as f64 / STEPS;
            }
            p
        };
        Ok(all.chunks(P::AXES).map(point).collect())
    }
}

/// The heights of a square grid, row by row, each expected in one plane with
/// those north, west and north-west of it. They are rounded down, so no land
/// comes up over a road for it.
pub mod land {
    use super::*;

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
        let steps = (0..all.len()).map(|k| (all[k] - plane(&all[..k], side)) as i32);
        steps.collect::<Vec<_>>().serialize(to)
    }

    pub fn deserialize<'a, D: Deserializer<'a>>(from: D) -> Result<Vec<f32>, D::Error> {
        let steps = Vec::<i32>::deserialize(from)?;
        let side = steps.len().isqrt().max(1);
        let mut all: Vec<i64> = Vec::new();
        for step in steps {
            all.push(plane(&all, side) + i64::from(step));
        }
        Ok(all.iter().map(|&h| (h as f64 / STEPS) as f32).collect())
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
