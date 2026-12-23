//! What towers drawn face by face share: a plan measured along a
//! building's own axes, and flat panes and lines laid on its walls, two
//! triangles each, so that hundreds of windows keep to the budget and
//! still show from a freeway.

use super::kit::{bearing, dir, Finish, Shapes};
use bevy::math::DVec2;

/// A building's axes from the landmark's point: u along a bearing, v to
/// the right of it.
#[derive(Clone, Copy)]
pub(super) struct Axes(pub f64);

impl Axes {
    pub(super) fn at(self, [u, v]: [f64; 2]) -> [f64; 2] {
        (dir(self.0) * u + dir(self.0 + 90.0) * v).to_array()
    }

    pub(super) fn plan(self, points: &[[f64; 2]]) -> Vec<[f64; 2]> {
        points.iter().map(|&p| self.at(p)).collect()
    }

    /// The rectangle over `u` and `v`, each [from, to].
    pub(super) fn block(self, [u0, u1]: [f64; 2], [v0, v1]: [f64; 2]) -> Vec<[f64; 2]> {
        self.plan(&[[u0, v0], [u1, v0], [u1, v1], [u0, v1]])
    }

    /// The wall from `a` to `b`, clockwise round the building seen from
    /// above: its outside is on the left.
    pub(super) fn wall(self, a: [f64; 2], b: [f64; 2]) -> Wall {
        Wall {
            a: self.at(a).into(),
            b: self.at(b).into(),
        }
    }

    /// Every wall of a plan whose corners go clockwise.
    pub(super) fn walls(self, plan: &[[f64; 2]]) -> Vec<Wall> {
        let next = plan.iter().cycle().skip(1);
        plan.iter()
            .zip(next)
            .map(|(&a, &b)| self.wall(a, b))
            .collect()
    }
}

#[derive(Clone, Copy)]
pub(super) struct Wall {
    a: DVec2,
    b: DVec2,
}

impl Wall {
    pub(super) fn length(self) -> f64 {
        self.a.distance(self.b)
    }

    /// The bearing it faces.
    pub(super) fn facing(self) -> f64 {
        bearing(self.a.to_array(), self.b.to_array()) - 90.0
    }

    /// The point `along` m from its first corner and `out` m proud of it.
    pub(super) fn at(self, along: f64, out: f64) -> [f64; 2] {
        let along = (self.b - self.a).normalize() * along;
        (self.a + along + dir(self.facing()) * out).to_array()
    }

    /// A pane [across, up] m about `along`, its foot `y` m up.
    pub(super) fn pane(self, s: &mut Shapes, along: f64, y: f64, size: [f64; 2], finish: Finish) {
        let [x, z] = self.at(along, 0.05);
        let (w, h) = (size[0] / 2.0, size[1]);
        let outline = [[-w, 0.0], [w, 0.0], [w, h], [-w, h]];
        s.pane(&outline, [x, y, z], self.facing(), finish);
    }

    /// Level lines from end to end, each `width` m deep about its height.
    pub(super) fn lines(self, s: &mut Shapes, ys: &[f64], width: f64, finish: Finish) {
        let half = self.length() / 2.0;
        let [x, z] = self.at(half, 0.06);
        // A stroke runs half its width past its ends.
        let end = half - width / 2.0;
        let strokes: Vec<_> = ys.iter().map(|&y| [[-end, y], [end, y]]).collect();
        s.strokes([x, 0.0, z], self.facing(), &strokes, width, finish);
    }

    /// Upright lines `width` m wide at the edges of `count` equal bays,
    /// from `from` to `to` m up.
    pub(super) fn uprights(
        self,
        s: &mut Shapes,
        count: usize,
        [from, to]: [f64; 2],
        width: f64,
        finish: Finish,
    ) {
        let half = self.length() / 2.0;
        let [x, z] = self.at(half, 0.07);
        let bay = (2.0 * half - width) / count as f64;
        let strokes: Vec<_> = (0..=count)
            .map(|k| bay * (k as f64 - count as f64 / 2.0))
            .map(|u| [[u, from], [u, to]])
            .collect();
        s.strokes([x, 0.0, z], self.facing(), &strokes, width, finish);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn walls_going_clockwise_face_out() {
        // u runs east, so v runs south: north, east, south and west walls.
        let axes = Axes(90.0);
        let walls = axes.walls(&[[0.0, 0.0], [10.0, 0.0], [10.0, 4.0], [0.0, 4.0]]);
        for (wall, out) in walls
            .iter()
            .zip([[0.0, -1.0], [1.0, 0.0], [0.0, 1.0], [-1.0, 0.0]])
        {
            assert!(dir(wall.facing()).distance(out.into()) < 1e-9);
        }
        let p = DVec2::from(walls[1].at(3.0, 0.5));
        assert!(p.distance(DVec2::new(10.5, 3.0)) < 1e-9, "{p}");
    }
}
