//! Walls the office towers share: floors of punched windows set back in a
//! grid of bands and piers, and flat panes and lines, on a plan drawn along
//! the building's own axes.

use super::kit::{bearing, dir, inset, Finish, Room, Shapes};
use bevy::math::DVec2;

pub(super) const fn paint(rgb: u32) -> Finish {
    Finish::Paint(rgb, 0.75, 0.0)
}

pub(super) const fn glass(room: Room, tint: u32, floor: f32, ground: f32) -> Finish {
    Finish::Glass {
        room,
        tint,
        floor,
        ground,
    }
}

/// A flat roof.
pub(super) const ROOF: Finish = Finish::Deck(1);
/// The shade inside open garage decks and loggias.
pub(super) const SHADE: Finish = Finish::Paint(0x2A2A2B, 0.9, 0.0);

/// A building's own axes: `u` m along `bearing` from `origin`, and `v` m
/// across it to the right.
pub(super) struct Frame {
    pub(super) origin: [f64; 2],
    pub(super) bearing: f64,
}

impl Frame {
    pub(super) fn at(&self, u: f64, v: f64) -> [f64; 2] {
        let p = DVec2::from(self.origin) + dir(self.bearing) * u + dir(self.bearing + 90.0) * v;
        p.to_array()
    }

    pub(super) fn plan(&self, points: &[[f64; 2]]) -> Vec<[f64; 2]> {
        points.iter().map(|&[u, v]| self.at(u, v)).collect()
    }

    /// The rectangle over `u` and `v`, each [from, to].
    pub(super) fn block(&self, [u0, u1]: [f64; 2], [v0, v1]: [f64; 2]) -> Vec<[f64; 2]> {
        self.plan(&[[u0, v0], [u1, v0], [u1, v1], [u0, v1]])
    }

    /// The wall from `a` to `b`, clockwise round the building seen from
    /// above: its outside is on the left.
    pub(super) fn wall(&self, a: [f64; 2], b: [f64; 2]) -> Wall {
        Wall::between(self.at(a[0], a[1]), self.at(b[0], b[1]))
    }

    /// Every wall of a plan whose corners go clockwise.
    pub(super) fn walls(&self, plan: &[[f64; 2]]) -> Vec<Wall> {
        let next = plan.iter().cycle().skip(1);
        plan.iter()
            .zip(next)
            .map(|(&a, &b)| self.wall(a, b))
            .collect()
    }
}

/// Walls of punched windows: `floors` rows of them `floor` m apart from
/// `from` m up, with `band` m of wall under each and `cap` m over the last,
/// between piers `pier` m wide about `bay` m apart, `recess` m deep.
#[derive(Clone, Copy)]
pub(super) struct Walls {
    pub(super) from: f64,
    pub(super) floors: u32,
    pub(super) floor: f64,
    pub(super) band: f64,
    pub(super) cap: f64,
    pub(super) bay: f64,
    pub(super) pier: f64,
    pub(super) recess: f64,
}

impl Walls {
    /// The last windows' heads.
    pub(super) fn head(&self) -> f64 {
        self.from + f64::from(self.floors) * self.floor
    }

    /// The walls round a closed `plan`, and the `glass` behind them.
    pub(super) fn build(&self, b: &mut Shapes, plan: &[[f64; 2]], [wall, glass]: [Finish; 2]) {
        let core = inset(plan, self.recess);
        // From inside the first band, not level with its underside.
        b.extrude(&core, self.from + 0.1, self.head() + 0.1, glass, ROOF);
        self.lattice(b, plan, wall);
    }

    /// The bands and piers alone.
    pub(super) fn lattice(&self, b: &mut Shapes, plan: &[[f64; 2]], wall: Finish) {
        for k in 0..=self.floors {
            let y = self.from + f64::from(k) * self.floor;
            let deep = if k < self.floors { self.band } else { self.cap };
            b.extrude(plan, y, y + deep, wall, ROOF);
        }
        for pier in self.piers(plan) {
            b.extrude(&pier, self.from, self.head(), wall, wall);
        }
    }

    /// The piers along every side of `plan`, both its corners among them.
    pub(super) fn piers(&self, plan: &[[f64; 2]]) -> Vec<Vec<[f64; 2]>> {
        let p: Vec<DVec2> = plan.iter().map(|&q| DVec2::from(q)).collect();
        let n = p.len();
        let area: f64 = (0..n).map(|k| p[k].perp_dot(p[(k + 1) % n])).sum();
        let mut piers = Vec::new();
        for k in 0..n {
            let (a, b) = (p[k], p[(k + 1) % n]);
            let (length, along) = (a.distance(b), (b - a).normalize_or_zero());
            let inward = along.perp() * area.signum();
            let half = self.pier.min(length) / 2.0;
            let bays = (length / self.bay).round().max(1.0) as usize;
            for j in 0..=bays {
                // The end piers stand inside the corners, so all windows are alike.
                let s = half + (length - 2.0 * half) * j as f64 / bays as f64;
                // A little behind the bands, which cross them.
                let [front, back] = [0.03, self.recess + 0.05].map(|d| a + along * s + inward * d);
                let w = along * half;
                let pier = [front - w, front + w, back + w, back - w];
                piers.push(pier.map(|q| q.to_array()).to_vec());
            }
        }
        piers
    }
}

/// One flat wall of a tower drawn face by face: panes and lines laid on it,
/// two triangles each, so that hundreds of windows keep to the budget and
/// still show from a freeway.
#[derive(Clone, Copy)]
pub(super) struct Wall {
    a: DVec2,
    b: DVec2,
}

impl Wall {
    /// The wall between two points, its outside on the left.
    pub(super) fn between(a: [f64; 2], b: [f64; 2]) -> Self {
        Self {
            a: a.into(),
            b: b.into(),
        }
    }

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
        let axes = Frame {
            origin: [0.0, 0.0],
            bearing: 90.0,
        };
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
