//! Walls the office towers share: floors of punched windows set back in a
//! grid of bands and piers, on a plan drawn along the building's own axes.

use super::kit::{dir, inset, Finish, Room, Shapes};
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
