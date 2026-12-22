//! Polyline helpers on the ground plane, `x` east and `y` south.

use glam::{DVec2, DVec3};

use crate::sources::Dem;
pub use crate::terrain::height;

pub fn length(p: &[DVec2]) -> f64 {
    p.windows(2).map(|w| w[0].distance(w[1])).sum()
}

/// To the right of travel along `dir`.
pub fn right(dir: DVec2) -> DVec2 {
    DVec2::new(-dir.y, dir.x)
}

/// Adds points so no two neighbours are more than `step` apart.
pub fn resample(p: &[DVec2], step: f64) -> Vec<DVec2> {
    let mut out = vec![p[0]];
    for w in p.windows(2) {
        let n = (w[0].distance(w[1]) / step).ceil().max(1.0) as usize;
        out.extend((1..=n).map(|i| w[0].lerp(w[1], i as f64 / n as f64)));
    }
    out
}

/// The line `d` meters to the right of `p` (left when negative).
pub fn offset(p: &[DVec2], d: f64) -> Vec<DVec2> {
    let dirs: Vec<DVec2> = p
        .windows(2)
        .map(|w| (w[1] - w[0]).normalize_or_zero())
        .collect();
    (0..p.len())
        .map(|i| {
            let a = dirs[i.saturating_sub(1).min(dirs.len() - 1)];
            let b = dirs[i.min(dirs.len() - 1)];
            let n = right((a + b).normalize_or(b));
            // Miter, limited so a sharp bend does not shoot far out.
            let scale = 1.0 / n.dot(right(b)).max(0.5);
            p[i] + n * d * scale
        })
        .collect()
}

/// The point `s` meters along `p`, and the direction there.
pub fn at(p: &[DVec2], s: f64) -> (DVec2, DVec2) {
    let mut left = s.max(0.0);
    for w in p.windows(2) {
        let l = w[0].distance(w[1]);
        if left <= l && l > 0.0 {
            return (w[0].lerp(w[1], left / l), (w[1] - w[0]) / l);
        }
        left -= l;
    }
    let n = p.len();
    (p[n - 1], (p[n - 1] - p[n - 2]).normalize_or_zero())
}

/// The piece of `p` from `a` to `b` meters along it.
pub fn cut(p: &[DVec2], a: f64, b: f64) -> Vec<DVec2> {
    let mut out = vec![at(p, a).0];
    let mut s = 0.0;
    for w in p.windows(2) {
        s += w[0].distance(w[1]);
        // A point right at either end would leave a piece too short to have
        // a direction.
        if s > a + 0.1 && s < b - 0.1 {
            out.push(w[1]);
        }
    }
    out.push(at(p, b).0);
    out
}

/// `p` without its last `back` meters.
pub fn shorten(p: &[DVec3], back: f64) -> Vec<DVec3> {
    let mut keep = p.windows(2).map(|w| w[0].distance(w[1])).sum::<f64>() - back;
    let mut out = vec![p[0]];
    for w in p.windows(2) {
        let len = w[0].distance(w[1]);
        if keep <= len {
            out.push(w[0].lerp(w[1], (keep / len.max(1e-9)).max(0.0)));
            break;
        }
        out.push(w[1]);
        keep -= len;
    }
    out
}

/// Distance along `p` of the point nearest `q`, and how far `q` is from it.
pub fn project(p: &[DVec2], q: DVec2) -> (f64, f64) {
    let (mut best, mut along, mut s) = (f64::INFINITY, 0.0, 0.0);
    for w in p.windows(2) {
        let d = w[1] - w[0];
        let l2 = d.length_squared();
        let t = if l2 > 0.0 {
            ((q - w[0]).dot(d) / l2).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let dist = q.distance(w[0] + d * t);
        if dist < best {
            (best, along) = (dist, s + t * l2.sqrt());
        }
        s += l2.sqrt();
    }
    (along, best)
}

/// Where two segments cross, as fractions along each.
fn cross(a0: DVec2, a1: DVec2, b0: DVec2, b1: DVec2) -> Option<(f64, f64)> {
    let (r, s) = (a1 - a0, b1 - b0);
    let den = r.perp_dot(s);
    if den.abs() < 1e-12 {
        return None;
    }
    let t = (b0 - a0).perp_dot(s) / den;
    let u = (b0 - a0).perp_dot(r) / den;
    ((0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u)).then_some((t, u))
}

/// The first point where `a` crosses `b`, and how far along each it is.
pub fn first_crossing(a: &[DVec2], b: &[DVec2]) -> Option<(DVec2, f64, f64)> {
    let mut sa = 0.0;
    for wa in a.windows(2) {
        let mut sb = 0.0;
        let mut best: Option<(DVec2, f64, f64)> = None;
        for wb in b.windows(2) {
            if let Some((t, u)) = cross(wa[0], wa[1], wb[0], wb[1]) {
                let hit = (
                    wa[0].lerp(wa[1], t),
                    sa + t * wa[0].distance(wa[1]),
                    sb + u * wb[0].distance(wb[1]),
                );
                if best.is_none_or(|b| hit.1 < b.1) {
                    best = Some(hit);
                }
            }
            sb += wb[0].distance(wb[1]);
        }
        if best.is_some() {
            return best;
        }
        sa += wa[0].distance(wa[1]);
    }
    None
}

/// Terrain heights along `p`, averaged over `radius` meters each way so the
/// road does not follow every bump in the elevation data.
pub fn smooth_heights(dem: &Dem, p: &[DVec2], radius: f64) -> Vec<f64> {
    let raw: Vec<f64> = p.iter().map(|&q| height(dem, q)).collect();
    let mut s = vec![0.0];
    for w in p.windows(2) {
        s.push(s.last().unwrap() + w[0].distance(w[1]));
    }
    (0..p.len())
        .map(|i| {
            let (mut sum, mut weight) = (0.0, 0.0);
            for j in 0..p.len() {
                let d = (s[j] - s[i]).abs();
                if d < radius {
                    let w = 1.0 - d / radius;
                    sum += raw[j] * w;
                    weight += w;
                }
            }
            sum / weight
        })
        .collect()
}

/// Bends the heights `h` at points `p` as little as it can so the grade
/// changes by at most `max` per meter of road, keeping both ends.
pub fn limit_grade_change(p: &[DVec2], h: &mut [f64], max: f64) {
    let len: Vec<f64> = p
        .windows(2)
        .map(|w| w[0].distance(w[1]).max(1e-6))
        .collect();
    for _ in 0..500 {
        let mut worst = 0.0f64;
        for i in 1..h.len().saturating_sub(1) {
            let (l0, l1) = (len[i - 1], len[i]);
            let change = (h[i + 1] - h[i]) / l1 - (h[i] - h[i - 1]) / l0;
            let excess = change.abs() - max * (l0 + l1) / 2.0;
            if excess > 0.0 {
                // Raising point `i` by `d` lowers the change by `d / l0 + d / l1`.
                h[i] += excess.copysign(change) / (1.0 / l0 + 1.0 / l1);
                worst = worst.max(excess);
            }
        }
        if worst < 1e-4 {
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grade_changes_stay_within_the_limit() {
        // A 2 m step halfway along 200 m of road, sampled every 10 m.
        let p: Vec<DVec2> = (0..=20)
            .map(|i| DVec2::new(10.0 * f64::from(i), 0.0))
            .collect();
        let mut h: Vec<f64> = (0..=20).map(|i| if i < 10 { 0.0 } else { 2.0 }).collect();
        limit_grade_change(&p, &mut h, 0.002);
        assert_eq!((h[0], h[20]), (0.0, 2.0));
        for i in 1..20 {
            let change = (h[i + 1] - h[i]) / 10.0 - (h[i] - h[i - 1]) / 10.0;
            assert!(change.abs() <= 0.002 * 10.0 + 1e-3, "{change} at {i}");
        }
    }

    #[test]
    fn offsets_keep_their_distance_around_a_corner() {
        let p = [DVec2::ZERO, DVec2::new(10.0, 0.0), DVec2::new(10.0, 10.0)];
        let o = offset(&p, 2.0);
        // Heading east, right is south (+y); then heading south, right is west.
        assert!(o[0].abs_diff_eq(DVec2::new(0.0, 2.0), 1e-9));
        assert!(o[1].abs_diff_eq(DVec2::new(8.0, 2.0), 1e-9));
        assert!(o[2].abs_diff_eq(DVec2::new(8.0, 10.0), 1e-9));
    }

    #[test]
    fn cuts_and_finds_crossings() {
        let p = [DVec2::ZERO, DVec2::new(10.0, 0.0), DVec2::new(20.0, 0.0)];
        assert!((length(&cut(&p, 3.0, 15.0)) - 12.0).abs() < 1e-9);
        let q = [DVec2::new(12.0, -5.0), DVec2::new(12.0, 5.0)];
        let (hit, sa, sb) = first_crossing(&p, &q).unwrap();
        assert!(
            hit.abs_diff_eq(DVec2::new(12.0, 0.0), 1e-9)
                && (sa - 12.0).abs() < 1e-9
                && (sb - 5.0).abs() < 1e-9
        );
        assert_eq!(project(&p, DVec2::new(7.0, 3.0)), (7.0, 3.0));
    }
}
