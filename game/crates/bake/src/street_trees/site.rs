//! The ground trees are planted on: what stands there and what may not have a
//! tree in it.

use std::collections::{HashMap, HashSet};

use glam::{DVec2, DVec3};
use pitstop_map::tile::{Tile, Tree, TreeKind};

use super::sorts::Sort;
use crate::roads::Roadway;

pub(super) fn flat(p: DVec3) -> DVec2 {
    DVec2::new(p.x, p.z)
}

/// Points `step` m apart along a line.
pub(super) fn every(line: &[DVec2], step: f64) -> Vec<DVec2> {
    let (mut points, mut next) = (Vec::new(), 0.0);
    for w in line.windows(2) {
        let long = w[0].distance(w[1]);
        while next <= long && long > 0.0 {
            points.push(w[0].lerp(w[1], next / long));
            next += step;
        }
        next -= long;
    }
    points
}

/// Things by the squares of `CELL` m that they or their surroundings touch.
pub(super) struct Filed<T>(pub(super) HashMap<(i32, i32), Vec<T>>);

const CELL: f64 = 16.0;

pub(super) fn cell(p: DVec2, size: f64) -> (i32, i32) {
    ((p.x / size).floor() as i32, (p.y / size).floor() as i32)
}

impl<T: Copy> Filed<T> {
    /// Files `what`, whose corners are `points`, to be found from up to
    /// `room` m away.
    pub(super) fn add(&mut self, points: &[DVec2], room: f64, what: T) {
        let lo = points.iter().fold(DVec2::INFINITY, |a, &p| a.min(p));
        let hi = points.iter().fold(DVec2::NEG_INFINITY, |a, &p| a.max(p));
        let ((x0, y0), (x1, y1)) = (cell(lo - room, CELL), cell(hi + room, CELL));
        for at in (x0..=x1).flat_map(|x| (y0..=y1).map(move |y| (x, y))) {
            self.0.entry(at).or_default().push(what);
        }
    }

    pub(super) fn near(&self, p: DVec2) -> impl Iterator<Item = T> + '_ {
        self.0.get(&cell(p, CELL)).into_iter().flatten().copied()
    }
}

/// The city's list reaches the squares this wide round each of its trees, m.
/// Of the wide map's street sides 49% have one within 40 m and 56% within
/// 120 m; for all but 2% of the rest it is hundreds of meters off.
pub(super) const REACH: f64 = 40.0;
/// Trunks are looked for from this far off, m.
const NEAR: f64 = 2.0;

/// The square of `REACH` m that `p` is in and those up to `n` squares off.
fn round(p: DVec2, n: i32) -> impl Iterator<Item = (i32, i32)> {
    let (x, y) = cell(p, REACH);
    (x - n..=x + n).flat_map(move |x| (y - n..=y + n).map(move |y| (x, y)))
}

/// The ground as it is, and what has been planted.
pub(super) struct Site<'a> {
    pub(super) roads: &'a Roadway,
    /// Squares of `REACH` m the city's list reaches.
    pub(super) listed: HashSet<(i32, i32)>,
    pub(super) stems: Filed<DVec2>,
    pub(super) out: Vec<Tree>,
}

impl<'a> Site<'a> {
    pub(super) fn new(tiles: &'a [Tile], roads: &'a Roadway) -> Self {
        let mut site = Site {
            roads,
            listed: HashSet::new(),
            stems: Filed(HashMap::new()),
            out: Vec::new(),
        };
        for tile in tiles {
            for t in &tile.trees {
                site.listed.extend(round(flat(t.pos), 1));
            }
            let trees = tile.trees.iter().map(|t| t.pos);
            for p in trees.chain(tile.lights.iter().map(|l| l.pos)) {
                site.stems.add(&[flat(p)], NEAR, flat(p));
            }
        }
        site
    }

    /// Puts one there. `age`, 0 to 1, is how grown it is among its sort.
    pub(super) fn put(&mut self, p: DVec2, sort: &Sort, age: f64) {
        let at = |q: &[f64; 3]| {
            let (a, b, t) = match age * 2.0 {
                t if t < 1.0 => (q[0], q[1], t),
                t => (q[1], q[2], t - 1.0),
            };
            a + (b - a) * t
        };
        self.stand(p, at(&sort.height), at(&sort.crown), sort.kind);
    }

    pub(super) fn stand(&mut self, p: DVec2, height: f64, crown: f64, kind: TreeKind) {
        // To the half meter: the game varies each by a tenth anyway.
        let half = |v: f64| ((v * 2.0).round() / 2.0) as f32;
        self.stems.add(&[p], NEAR, p);
        self.out.push(Tree {
            pos: DVec3::new(p.x, 0.0, p.y),
            height: half(height),
            crown: half(crown),
            kind,
        });
    }
}
