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
