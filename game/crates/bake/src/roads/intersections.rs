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

/// Where the curbs of two arms next to each other by angle cross: the point,
/// and how far along each arm it lies.
type Corner = Option<(DVec2, f64, f64)>;

/// How far each arm must be cut back to clear the curbs beside it, however
/// long the arm is.
pub fn reach(arms: &[Arm]) -> Vec<f64> {
    corners(arms).0
}

/// For each arm, how far to cut it back, at least its `least` meters where
/// the arm is long enough (none when empty), and the outline of the node: the
/// cut ends of the roads joined through the curb corners between them.
pub fn shape(arms: &[Arm], least: &[f64]) -> (Vec<f64>, Vec<DVec2>) {
    let n = arms.len();
    let lens: Vec<f64> = arms.iter().map(|a| geom::length(a.line)).collect();
    let (reach, order, corners) = corners(arms);
    let trim: Vec<f64> = (0..n)
        .map(|i| {
            reach[i]
                .max(least.get(i).copied().unwrap_or(0.0))
                .min(lens[i] * MAX_SHARE)
        })
        .collect();
    if n == 1 {
        return (trim.clone(), end_outline(&arms[0], trim[0]));
    }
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

/// The uncapped cuts, the arms in order of angle, and the curb corner
/// between each arm and the next.
fn corners(arms: &[Arm]) -> (Vec<f64>, Vec<usize>, Vec<Corner>) {
    let n = arms.len();
    let lens: Vec<f64> = arms.iter().map(|a| geom::length(a.line)).collect();
    if n == 1 {
        // A dead end or the edge of the map: leave room for turning around.
        return (vec![arms[0].half_width + 2.0], vec![0], vec![None]);
    }
    let near: Vec<Vec<DVec2>> = arms
        .iter()
        .map(|a| geom::cut(a.line, 0.0, REACH.min(geom::length(a.line))))
        .collect();
    // Arms of a merged node start at its members, apart from each other.
    let centre = arms.iter().map(|a| a.line[0]).sum::<DVec2>() / n as f64;
    let spread = arms
        .iter()
        .map(|a| a.line[0].distance(centre))
        .fold(0.0, f64::max);
    // Two pieces of one road may start apart where it was moved to line up
    // its lanes, or where a short piece went; their curbs need no more.
    let merged = spread > 0.5 && n > 2;
    let angle = |i: usize| {
        let (_, d) = geom::at(&near[i], 5.0f64.min(lens[i] / 2.0));
        // Around a merged node, arms go by where they leave a circle around it.
        let d = if merged {
            let line = geom::resample(&near[i], 1.0);
            let out = line.iter().find(|p| p.distance(centre) > spread + 5.0);
            *out.unwrap_or(&line[line.len() - 1]) - centre
        } else {
            d
        };
        d.y.atan2(d.x)
    };
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|&a, &b| angle(a).total_cmp(&angle(b)));
    // There curbs may meet behind where an arm starts, so they run on back.
    let widest_all = arms.iter().map(|a| a.half_width).fold(0.0, f64::max);
    let curb = |i: usize, side: f64| {
        let mut edge = geom::offset(&near[i], side);
        if merged {
            let d = (edge[1] - edge[0]).normalize_or_zero();
            edge.insert(0, edge[0] - d * (1.5 * spread + widest_all));
        }
        edge
    };

    let mut trim = vec![if n == 2 { 0.5 } else { MARGIN }; n];
    if n == 2 {
        // Where a road bends, its lanes on the inside need room to turn.
        let dir = |i: usize| geom::at(&near[i], 5.0f64.min(lens[i] / 2.0)).1;
        let bend = std::f64::consts::PI - dir(0).angle_to(dir(1)).abs();
        let t = widest_all * (bend / 2.0).tan() + 0.5;
        trim = vec![t.min(2.0 * widest_all + MARGIN); 2];
    }
    let mut corners = vec![None; n];
    for k in 0..n {
        // The next arm by angle lies to this arm's right.
        let (a, b) = (order[k], order[(k + 1) % n]);
        let edge_a = curb(a, arms[a].half_width);
        let edge_b = curb(b, -arms[b].half_width);
        if let Some((hit, _, _)) = geom::first_crossing(&edge_a, &edge_b) {
            let (sa, sb) = (
                geom::project(&near[a], hit).0,
                geom::project(&near[b], hit).0,
            );
            // Curbs side by side, like the halves of a divided road, may
            // meet behind both starts, in the middle of the node.
            if merged && sa.max(sb) < 0.5 {
                continue;
            }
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
    let trim = (0..n)
        .map(|i| trim[i].min(2.0 * widest(i) + MARGIN))
        .collect();
    (trim, order, corners)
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
        let (trim, outline) = shape(&arms, &[]);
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
        let (trim, _) = shape(&arms, &[]);
        assert!((trim[0] - 13.5).abs() < 1e-9);
    }
}
