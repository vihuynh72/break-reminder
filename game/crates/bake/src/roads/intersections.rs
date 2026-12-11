//! Intersection outlines, and how far each road end is cut back to make room.

use glam::DVec2;

use super::geom::{self, right};

/// One road leaving a node, as seen from the node.
pub struct Arm<'a> {
    /// The centerline starting at the node.
    pub line: &'a [DVec2],
    pub half_width: f64,
}

/// Room between the curb corner and where the lanes stop, for the stop line.
const MARGIN: f64 = 1.0;
/// Never cut more than this share of a road from one end.
pub const MAX_SHARE: f64 = 0.45;
/// How much road near the node the corner search looks at.
const REACH: f64 = 80.0;

/// For each arm, how far to cut it back, and the outline of the node: the
/// cut ends of the roads joined through the curb corners between them.
pub fn shape(arms: &[Arm]) -> (Vec<f64>, Vec<DVec2>) {
    let n = arms.len();
    let lens: Vec<f64> = arms.iter().map(|a| geom::length(a.line)).collect();
    let cap = |i: usize, t: f64| t.min(lens[i] * MAX_SHARE);
    if n == 1 {
        // A dead end or the edge of the map: leave room for turning around.
        let t = cap(0, arms[0].half_width + 2.0);
        return (vec![t], end_outline(&arms[0], t));
    }
    let near: Vec<Vec<DVec2>> = arms
        .iter()
        .map(|a| geom::cut(a.line, 0.0, REACH.min(geom::length(a.line))))
        .collect();
    let angle = |i: usize| {
        let (_, d) = geom::at(&near[i], 5.0f64.min(lens[i] / 2.0));
        d.y.atan2(d.x)
    };
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|&a, &b| angle(a).total_cmp(&angle(b)));

    let mut trim = vec![if n == 2 { 0.5 } else { MARGIN }; n];
    let mut corners = vec![None; n];
    for k in 0..n {
        // The next arm by angle lies to this arm's right.
        let (a, b) = (order[k], order[(k + 1) % n]);
        let edge_a = geom::offset(&near[a], arms[a].half_width);
        let edge_b = geom::offset(&near[b], -arms[b].half_width);
        if let Some((hit, _, _)) = geom::first_crossing(&edge_a, &edge_b) {
            let (sa, sb) = (
                geom::project(&near[a], hit).0,
                geom::project(&near[b], hit).0,
            );
            trim[a] = trim[a].max(sa + MARGIN);
            trim[b] = trim[b].max(sb + MARGIN);
            corners[k] = Some((hit, sa, sb));
        }
    }
    // Roads meeting at a slant, like a ramp leaving a freeway, have curbs that
    // cross far out; stop at about twice the width of the widest other road.
    let widest = |i: usize| {
        (0..n)
            .filter(|&j| j != i)
            .map(|j| arms[j].half_width)
            .fold(0.0, f64::max)
    };
    let trim: Vec<f64> = (0..n)
        .map(|i| cap(i, trim[i].min(2.0 * widest(i) + MARGIN)))
        .collect();

    let mut outline = Vec::new();
    for k in 0..n {
        let (i, j) = (order[k], order[(k + 1) % n]);
        let (p, d) = geom::at(arms[i].line, trim[i]);
        let side = right(d) * arms[i].half_width;
        outline.push(p - side);
        outline.push(p + side);
        // A curb corner beyond a capped end would poke out of the outline.
        if let Some((c, sa, sb)) = corners[k] {
            if sa < trim[i] && sb < trim[j] {
                outline.push(c);
            }
        }
    }
    (trim, outline)
}

/// The road's end piece, from the node out to `t` meters.
fn end_outline(arm: &Arm, t: f64) -> Vec<DVec2> {
    let (a, da) = geom::at(arm.line, 0.0);
    let (b, db) = geom::at(arm.line, t);
    let (sa, sb) = (right(da) * arm.half_width, right(db) * arm.half_width);
    vec![a + sa, a - sa, b - sb, b + sb]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(dir: DVec2) -> Vec<DVec2> {
        vec![DVec2::ZERO, dir * 100.0]
    }

    #[test]
    fn crossing_roads_are_cut_back_to_each_others_curbs() {
        let lines = [
            line(DVec2::X),
            line(DVec2::Y),
            line(-DVec2::X),
            line(-DVec2::Y),
        ];
        let half = [6.0, 4.0, 6.0, 4.0];
        let arms: Vec<Arm> = lines
            .iter()
            .zip(half)
            .map(|(l, h)| Arm {
                line: l,
                half_width: h,
            })
            .collect();
        let (trim, outline) = shape(&arms);
        // The east-west road (12 m wide) stops at the north-south road's curb, 4 m out.
        assert!((trim[0] - 5.0).abs() < 1e-9 && (trim[1] - 7.0).abs() < 1e-9);
        assert_eq!(outline.len(), 12);
    }

    #[test]
    fn never_cuts_more_than_the_share() {
        // The wide road's curb is 20 m out, but only 45% of 30 m may go.
        let short = vec![DVec2::ZERO, DVec2::new(30.0, 0.0)];
        let long = line(DVec2::Y);
        let other = line(-DVec2::X);
        let arms = [
            Arm {
                line: &short,
                half_width: 3.0,
            },
            Arm {
                line: &long,
                half_width: 20.0,
            },
            Arm {
                line: &other,
                half_width: 3.0,
            },
        ];
        let (trim, _) = shape(&arms);
        assert!((trim[0] - 13.5).abs() < 1e-9);
    }
}
