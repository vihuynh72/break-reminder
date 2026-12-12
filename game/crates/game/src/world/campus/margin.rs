//! A planting bed's margin of bare mulch inside its edge, and a lawn's mow
//! curb, which the ground shader draws: each triangle of a bed or lawn
//! carries, at its corners, their distances to its edges nearest it, in
//! place of the slabs' frame and size a paved surface's corners carry.
//! Only the edges given are read: a lawn's curb runs where it meets
//! paving, not other planting, and stops square at a corner.
//!
//! A distance to an edge's line is linear, so read between the corners it
//! is exact anywhere in the triangle; a distance to the outline is not, and
//! a sliver of bed between two edges, its corners all on the outline, would
//! read as mulch throughout. Past a corner where the outline turns into
//! the bed, an edge's line runs on into it; there the distance is taken to
//! the corner, from how far past it a point lies.

use bevy::math::DVec2;

/// A bed's margin's width, m, wider than a lawn's curb and the soil inside
/// it. The shader roughens its inner edge by about half as much again, so
/// edges a little farther are read too.
pub const MARGIN: f64 = 0.3;
const REACH: f64 = MARGIN * 1.6;
/// What a corner carries for no edge, or for an edge's end not rounded.
const FAR: f64 = 1e3;
/// How much faster the distance past an end the margin stops at grows.
const SQUARE: f64 = 1e2;

/// A bed's or lawn's outline, which of its corners turn into it, and which
/// of its edges are read.
pub struct Edges<'a> {
    outline: &'a [DVec2],
    reflex: Vec<bool>,
    kept: Vec<bool>,
}

/// An edge read at a triangle: its index, and the end its distance is
/// taken round, if any: 1 its start, 2 its end; or, plus 2, the end it
/// stops square at, where the edge beyond is not read.
type Read = (u32, u8);

/// The edges read at a triangle: two whose distance may be taken round an
/// end, and a third whose need not.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Near([Option<Read>; 3]);

impl<'a> Edges<'a> {
    /// The outline's edges, of which those `kept` are read: the `k`th from
    /// its `k`th corner to the next.
    pub fn new(outline: &'a [DVec2], kept: Vec<bool>) -> Self {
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
        Self {
            outline,
            reflex,
            kept,
        }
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
                self.kept[k] && !(a.max(b).cmplt(lo).any() || a.min(b).cmpgt(hi).any())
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
    /// the outline turns into the bed and `t` reaches past; plus 2 if the
    /// edge beyond that end is not read, so the margin stops there.
    fn round(&self, k: usize, t: [DVec2; 3]) -> u8 {
        let n = self.outline.len();
        let (a, b) = self.ends(k);
        let (u, length) = ((b - a).normalize_or_zero(), a.distance(b));
        let along = t.map(|p| (p - a).dot(u));
        let start = self.reflex[k] && along.iter().any(|&s| s < -1e-6);
        let end = self.reflex[(k + 1) % n] && along.iter().any(|&s| s > length + 1e-6);
        let middle = (t[0] + t[1] + t[2]) / 3.0;
        let at = match (start, end) {
            (true, true) if middle.distance(a) > middle.distance(b) => 2,
            (true, _) => 1,
            (false, true) => 2,
            (false, false) => return 0,
        };
        let beyond = if at == 1 {
            (k + n - 1) % n
        } else {
            (k + 1) % n
        };
        if self.kept[beyond] {
            at
        } else {
            at + 2
        }
    }

    /// What the corner `p` carries for `near`: the first two edges' distance
    /// from their lines and past the end each is rounded at (many times as
    /// far past one it stops square at, linear but as good as a step), and
    /// the third's from its line. The shader takes the least of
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
                3 => -along * SQUARE,
                4 => (along - length) * SQUARE,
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_margin_runs_only_along_the_edges_read_and_stops_square() {
        // An L 2 m wide, its inside corner at 12,12; the leg's inner side,
        // from there to 12,26, is not read.
        let outline = [(10, 10), (30, 10), (30, 12), (12, 12), (12, 26), (10, 26)]
            .map(|(x, z)| DVec2::new(f64::from(x), f64::from(z)));
        let edges = Edges::new(&outline, vec![true, true, true, false, true, true]);
        // As the shader reads it, in a small triangle round `p`.
        let read = |p: DVec2| {
            let t = [p, p + DVec2::new(0.02, 0.0), p + DVec2::new(0.0, 0.02)];
            let [l1, s1, l2, s2, l3] = edges.at(p, edges.near(t));
            l1.hypot(s1.max(0.0))
                .min(l2.hypot(s2.max(0.0)))
                .min(l3.abs())
        };
        // Along an edge read.
        assert!((read(DVec2::new(20.0, 11.9)) - 0.1).abs() < 1e-6);
        // Along the one not read, none: the far side is 1.9 m off.
        assert!(read(DVec2::new(11.9, 20.0)) > MARGIN);
        // Just past the end of the arm's inner side at the corner: none,
        // where a bed's margin would round the corner.
        assert!(read(DVec2::new(11.95, 12.1)) > MARGIN);
        assert!((read(DVec2::new(12.05, 11.9)) - 0.1).abs() < 1e-6);
    }
}
