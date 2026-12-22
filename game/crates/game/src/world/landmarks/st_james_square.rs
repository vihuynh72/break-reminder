//! What the buildings round St. James Park share: the street grid they
//! stand square to, and openings laid on their walls.

use super::kit::{dir, rect, Finish, Shapes};

/// The street grid's bearings: across the numbered streets and up them.
pub(super) const EAST: f64 = 59.3;
pub(super) const SOUTH: f64 = 149.3;
pub(super) const WEST: f64 = 239.3;
pub(super) const NORTH: f64 = 329.3;

/// The point `u` m east and `v` m north along the street grid.
pub(super) fn at(u: f64, v: f64) -> [f64; 2] {
    let p = dir(EAST) * u + dir(NORTH) * v;
    [p.x, p.y]
}

/// The rectangle between two `u` and two `v`.
pub(super) fn block([u0, u1]: [f64; 2], [v0, v1]: [f64; 2]) -> Vec<[f64; 2]> {
    let middle = at((u0 + u1) / 2.0, (v0 + v1) / 2.0);
    rect(middle, [u1 - u0, v1 - v0], EAST)
}

/// An outline in `[u, v]` of the street grid, on the ground.
pub(super) fn plan(outline: &[[f64; 2]]) -> Vec<[f64; 2]> {
    outline.iter().map(|&[u, v]| at(u, v)).collect()
}

/// The point `along` m to the right of `c`, seen from in front of a wall
/// facing `facing`.
pub(super) fn across(c: [f64; 2], facing: f64, along: f64) -> [f64; 2] {
    let p = dir(facing - 90.0) * along;
    [c[0] + p.x, c[1] + p.y]
}

/// A flat shape standing `proud` m out of a wall facing `facing` at `c`.
pub(super) fn relief(
    s: &mut Shapes,
    outline: &[[f64; 2]],
    c: [f64; 2],
    facing: f64,
    proud: f64,
    finish: Finish,
) {
    s.upright(outline, [c[0], 0.0, c[1]], facing, 2.0 * proud, finish);
}

/// A flat shape lying `out` m in front of a wall facing `facing` at `c`.
pub(super) fn lay(
    s: &mut Shapes,
    outline: &[[f64; 2]],
    c: [f64; 2],
    facing: f64,
    out: f64,
    finish: Finish,
) {
    let p = dir(facing) * out;
    s.pane(outline, [c[0] + p.x, 0.0, c[1] + p.y], facing, finish);
}

/// An upright rectangle `width` m across from `sill` to `head` m up.
pub(super) fn oblong(width: f64, [sill, head]: [f64; 2]) -> Vec<[f64; 2]> {
    rect([0.0, (sill + head) / 2.0], [width, head - sill], 90.0)
}

/// The point `c` of the plan `y` m up.
pub(super) fn up(c: [f64; 2], y: f64) -> [f64; 3] {
    [c[0], y, c[1]]
}
