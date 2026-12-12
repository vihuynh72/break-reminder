//! Trim the campus buildings share: bands round their walls (window bands,
//! base courses, copings, louvres, joints) and lettering of the weight of
//! their signs. Each band straddles the wall, so half of it stands out
//! whichever way the outline winds.

use super::kit::{bearing, dir, rect, Finish, Shapes};
use bevy::math::DVec2;

/// A band `depth` m thick from `from` to `to` m up along every side of
/// `outline` longer than twice `short` and 2 m more, stopping `short` m
/// short of the side's ends: negative to run past them and close the
/// corners.
pub(super) fn bands(
    s: &mut Shapes,
    outline: &[[f64; 2]],
    [from, to]: [f64; 2],
    depth: f64,
    short: f64,
    finish: Finish,
) {
    let n = outline.len();
    for k in 0..n {
        let (a, b) = (DVec2::from(outline[k]), DVec2::from(outline[(k + 1) % n]));
        let length = a.distance(b) - 2.0 * short;
        if length < 2.0 {
            continue;
        }
        let along = bearing(a.to_array(), b.to_array());
        let band = rect(((a + b) / 2.0).to_array(), [length, depth], along);
        s.extrude(&band, from, to, finish, finish);
    }
}

/// Upright bars `spacing` m apart along the wall from `a` to `b`, from
/// `from` to `to` m up, standing out of a window band: mullions.
pub(super) fn mullions(
    s: &mut Shapes,
    [a, b]: [[f64; 2]; 2],
    [from, to]: [f64; 2],
    spacing: f64,
    finish: Finish,
) {
    let (a, b) = (DVec2::from(a), DVec2::from(b));
    let along = bearing(a.to_array(), b.to_array());
    let count = (a.distance(b) / spacing).floor() as usize;
    for k in 1..count {
        let p = a.lerp(b, k as f64 / count as f64);
        s.extrude(
            &rect(p.to_array(), [0.1, 0.26], along),
            from,
            to,
            finish,
            finish,
        );
    }
}

/// The frame of a curtain wall over the face from `a` to `b` that looks
/// `facing`, drawn flat 2 cm proud of it from `from` m up to its top,
/// `top_a` m up at `a` and `top_b` at `b`, straight or sloping between:
/// mullions about `across` m apart and transoms `up` m apart, its edges
/// included, `width` m wide: a little wider than real ones high up, where
/// thinner would break into dashes. Each is two triangles: the frame of a
/// whole glass wall for the price of a few solid bars.
pub(super) fn curtain(
    s: &mut Shapes,
    [a, b]: [[f64; 2]; 2],
    facing: f64,
    [from, top_a, top_b]: [f64; 3],
    [across, up, width]: [f64; 3],
    finish: Finish,
) {
    let (a, b) = (DVec2::from(a), DVec2::from(b));
    let p = a + dir(facing) * 0.02;
    // How far b lies to the right of a, seen from in front.
    let length = (b - a).dot(dir(facing - 90.0));
    let columns = (length.abs() / across).round().max(1.0);
    let mut lines = vec![[[0.0, top_a], [length, top_b]]];
    for k in 0..=columns as usize {
        let t = k as f64 / columns;
        lines.push([
            [length * t, from],
            [length * t, top_a + (top_b - top_a) * t],
        ]);
    }
    // Each transom runs where the top is over it.
    let mut y = from;
    while y < top_a.max(top_b) - 0.1 {
        let cut = if (top_b - top_a).abs() < 1e-9 {
            0.0
        } else {
            ((y - top_a) / (top_b - top_a)).clamp(0.0, 1.0)
        };
        let [t0, t1] = if top_b >= top_a {
            [cut, 1.0]
        } else {
            [0.0, cut]
        };
        lines.push([[length * t0, y], [length * t1, y]]);
        y += up;
    }
    s.strokes([p.x, 0.0, p.y], facing, &lines, width, finish);
}

/// Letters drawn twice, the second a twentieth of their height across and
/// up from the first, for the weight of the real signs: the kit's strokes
/// are finer.
pub(super) fn bold(
    s: &mut Shapes,
    [x, y, z]: [f64; 3],
    facing: f64,
    text: &str,
    height: f64,
    ink: Finish,
) {
    let right = dir(facing - 90.0) * 0.05 * height;
    for (dx, dy) in [(0.0, 0.0), (1.0, 1.0)] {
        let at = [x + right.x * dx, y + 0.05 * height * dy, z + right.y * dx];
        s.letters(at, facing, text, height, ink);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::landmarks::kit::Kit;
    use bevy::math::DVec3;

    #[test]
    fn a_curtain_stays_under_its_sloping_top() {
        let mut kit = Kit::new(DVec3::ZERO, DVec3::ZERO, None);
        let paint = Finish::Paint(0xFFFFFF, 0.5, 0.0);
        // A face along the x axis looking south, its top rising east.
        curtain(
            &mut kit.fine,
            [[0.0, 0.0], [10.0, 0.0]],
            180.0,
            [0.0, 5.0, 10.0],
            [2.0, 1.0, 0.1],
            paint,
        );
        let g = &kit.fine.geometry;
        // The top, six mullions and a transom every meter under the top's
        // highest point: ten.
        assert_eq!(g.indices.len() / 6, 1 + 6 + 10);
        for p in &g.positions {
            let top = 5.0 + 0.5 * p[0];
            // No further over it than a stroke's width.
            assert!(p[1] <= top + 0.1, "{p:?} is over the top");
            assert!((p[2] - 0.02).abs() < 1e-4 && p[1] > -0.06, "{p:?}");
        }
    }
}
