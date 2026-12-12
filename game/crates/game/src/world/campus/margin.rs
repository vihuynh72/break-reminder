//! A planting bed's margin of bare mulch inside its edge, which the ground
//! shader draws: each triangle of a bed carries, at its corners, their
//! distances to the bed's edges nearest it, in place of the slabs' frame
//! and size a paved surface's corners carry.
//!
//! A distance to an edge's line is linear, so read between the corners it
//! is exact anywhere in the triangle; a distance to the outline is not, and
//! a sliver of bed between two edges, its corners all on the outline, would
//! read as mulch throughout. Past a corner where the outline turns into
//! the bed, an edge's line runs on into it; there the distance is taken to
//! the corner, from how far past it a point lies.

use bevy::math::DVec2;

/// The margin's width, m. The shader roughens its inner edge by about half
/// as much again, so edges a little farther are read too.
pub const MARGIN: f64 = 0.3;
const REACH: f64 = MARGIN * 1.6;
/// What a corner carries for no edge, or for an edge's end not rounded.
const FAR: f64 = 1e3;

/// A bed's outline and which of its corners turn into it.
pub struct Edges<'a> {
    outline: &'a [DVec2],
    reflex: Vec<bool>,
}

/// An edge read at a triangle: its index, and the end its distance is
/// taken round, if any: 1 its start, 2 its end.
type Read = (u32, u8);

/// The edges read at a triangle: two whose distance may be taken round an
/// end, and a third whose need not.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Near([Option<Read>; 3]);

impl<'a> Edges<'a> {
    pub fn new(outline: &'a [DVec2]) -> Self {
        let n = outline.len();
        let area: f64 = (0..n)
            .map(|k| outline[k].perp_dot(outline[(k + 1) % n]))
            .sum();
        let reflex = (0..n)
            .map(|k| {
                let (a, v, b) = (outline[(k + n - 1) % n], outline[k], outline[(k + 1) % n]);
                (v - a).perp_dot(b - v) * area < 0.0
            })
            .collect();
        Self { outline, reflex }
    }

    fn ends(&self, k: usize) -> (DVec2, DVec2) {
        (self.outline[k], self.outline[(k + 1) % self.outline.len()])
    }

    /// The edges to read at the triangle `t`: of those within reach, the
    /// ones nearest over most of it.
    pub fn near(&self, t: [DVec2; 3]) -> Near {
        let (lo, hi) = (
            t[0].min(t[1]).min(t[2]) - REACH,
            t[0].max(t[1]).max(t[2]) + REACH,
        );
        let close: Vec<usize> = (0..self.outline.len())
            .filter(|&k| {
                let (a, b) = self.ends(k);
                !(a.max(b).cmplt(lo).any() || a.min(b).cmpgt(hi).any())
            })
            .collect();
        // How often each is the nearest, at points spread over the triangle.
        let mut most = vec![0; close.len()];
        for i in 0..=4 {
            for j in 0..=4 - i {
                let p = t[0]
                    + (t[1] - t[0]) * (f64::from(i) / 4.0)
                    + (t[2] - t[0]) * (f64::from(j) / 4.0);
                let nearest = close
                    .iter()
                    .enumerate()
                    .map(|(c, &k)| (c, segment(p, self.ends(k))))
                    .min_by(|x, y| x.1.total_cmp(&y.1));
                if let Some((c, _)) = nearest.filter(|n| n.1 < REACH) {
                    most[c] += 1;
                }
            }
        }
        let mut order: Vec<usize> = (0..close.len()).filter(|&c| most[c] > 0).collect();
        order.sort_by_key(|&c| std::cmp::Reverse(most[c]));
        let mut near = [None; 3];
        let mut rounded = 0;
        for c in order {
            let read = (close[c] as u32, self.round(close[c], t));
            if rounded < 2 {
                near[rounded] = Some(read);
                rounded += 1;
            } else if read.1 == 0 && near[2].is_none() {
                near[2] = Some(read);
            }
        }
        Near(near)
    }

    /// The end of edge `k` its distance is taken round at `t`: one where
    /// the outline turns into the bed and `t` reaches past.
    fn round(&self, k: usize, t: [DVec2; 3]) -> u8 {
        let (a, b) = self.ends(k);
        let (u, length) = ((b - a).normalize_or_zero(), a.distance(b));
        let along = t.map(|p| (p - a).dot(u));
        let start = self.reflex[k] && along.iter().any(|&s| s < -1e-6);
        let end =
            self.reflex[(k + 1) % self.outline.len()] && along.iter().any(|&s| s > length + 1e-6);
        let middle = (t[0] + t[1] + t[2]) / 3.0;
        match (start, end) {
            (true, true) if middle.distance(a) > middle.distance(b) => 2,
            (true, _) => 1,
            (false, true) => 2,
            (false, false) => 0,
        }
    }

    /// What the corner `p` carries for `near`: the first two edges' distance
    /// from their lines and past the end each is rounded at, and the third's
    /// from its line. The shader takes the least of
    /// `length(vec2(line, max(past, 0)))` over the first two and
    /// `abs(line)` of the third.
    pub fn at(&self, p: DVec2, near: Near) -> [f64; 5] {
        let read = |r: Option<Read>| {
            let Some((k, end)) = r else {
                return [FAR, -FAR];
            };
            let (a, b) = self.ends(k as usize);
            let (u, length) = ((b - a).normalize_or_zero(), a.distance(b));
            let along = (p - a).dot(u);
            let past = match end {
                1 => -along,
                2 => along - length,
                _ => -FAR,
            };
            [u.perp_dot(p - a), past]
        };
        let [[l1, s1], [l2, s2], [l3, _]] = near.0.map(read);
        [l1, s1, l2, s2, l3]
    }
}

/// The distance from `p` to the segment from `a` to `b`.
fn segment(p: DVec2, (a, b): (DVec2, DVec2)) -> f64 {
    let d = b - a;
    let t = ((p - a).dot(d) / d.length_squared().max(1e-12)).clamp(0.0, 1.0);
    p.distance(a + d * t)
}
