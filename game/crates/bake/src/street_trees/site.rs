//! The ground trees are planted on: what stands there and what may not have a
//! tree in it.

use std::collections::{HashMap, HashSet};
use std::f64::consts::TAU;

use glam::{DVec2, DVec3};
use pitstop_map::graph::{Control, NodeId, RoadGraph, SegId, Segment};
use pitstop_map::street::{self, Walk};
use pitstop_map::tile::{inside, Area, AreaKind, Building, Tile, Tree, TreeKind};

use super::cover::Cover;
use super::sorts::Sort;
use super::ways::Ways;
use crate::roads::{freeway, Roadway};

pub(super) fn flat(p: DVec3) -> DVec2 {
    DVec2::new(p.x, p.z)
}

fn apart(p: DVec2, a: DVec2, b: DVec2) -> f64 {
    let t = (p - a).dot(b - a) / (b - a).length_squared().max(1e-9);
    p.distance(a + (b - a) * t.clamp(0.0, 1.0))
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
/// Trunks keep at least this far from each other and from light poles, m.
pub(super) const SPACE: f64 = 5.0;
/// And this far off a road's edge, a walk and a freeway's edge.
const OFF: f64 = 0.35;
const OFF_FREEWAY: f64 = 9.0;
/// Half a railway's bed and the room its trains need.
const RAIL: f64 = 4.0;
/// Real trees by a street stand this far apart, the widest for those nearer
/// it, and this far from a wall, and may be moved this far off a road, a walk
/// or a wall of the map, m. The lidar shows some three times as many as the
/// city lists by streets like these.
pub(super) const CLOSE: f64 = 7.0;
const WALL: f64 = 1.0;
pub(super) const ASIDE: f64 = 5.0;
/// Behind those, trees of this height stand this far apart, m.
pub(super) const TALL: f64 = 8.0;
pub(super) const APART: f64 = 14.0;

/// Trees stand in the middle of a planting strip this wide or more, or this
/// far behind the walk, m.
pub(super) const STRIP: f64 = 1.0;
pub(super) const BEHIND: f64 = 0.9;
/// How far in from the curb a tree's well is, as the city's own trees are put
/// where they would stand in the road, m.
pub(super) const WELL: f64 = 0.8;

/// Nothing stands within this of a corner, m; half of San José's sides have
/// their first tree by there. Drivers coming to a stop sign or a signal see it
/// from further.
const CORNER_CLEAR: f64 = 12.0;
const STOP_CLEAR: f64 = 20.0;
pub(super) const SIGNAL_CLEAR: f64 = 30.0;

/// How much of a side is kept clear at its end at `node`, m.
fn kept_clear(graph: &RoadGraph, node: NodeId, arriving: bool) -> f64 {
    let node = &graph.nodes[node as usize];
    match node.control {
        // Where a street only goes on under another name or width.
        _ if node.segments.len() < 3 => 3.0,
        Control::Signal(_) if arriving => SIGNAL_CLEAR,
        Control::Stop | Control::AllWayStop | Control::Yield if arriving => STOP_CLEAR,
        _ => CORNER_CLEAR,
    }
}

/// From where to where along a street's walk trees may hide the road ahead, m.
pub(super) fn stretch(graph: &RoadGraph, segment: &Segment, walk: &Walk) -> (f64, f64) {
    let lines = walk.stations.windows(2);
    let total: f64 = lines.map(|w| flat(w[1].0 - w[0].0).length()).sum();
    let right = walk.side > 0.0;
    let from = kept_clear(graph, segment.from, !right && !segment.oneway);
    let to = kept_clear(graph, segment.to, right || segment.oneway);
    (from, total - to)
}

/// The places in `rows` within `ASIDE` of `p`, the nearest first.
pub(super) fn beside(rows: &Filed<(DVec2, DVec2)>, p: DVec2) -> Vec<DVec2> {
    let on_row = |(a, b): (DVec2, DVec2)| {
        let t = (p - a).dot(b - a) / (b - a).length_squared().max(1e-9);
        a + (b - a) * t.clamp(0.0, 1.0)
    };
    let mut places: Vec<DVec2> = rows.near(p).map(on_row).collect();
    places.retain(|q| q.distance(p) <= ASIDE);
    places.sort_by(|a, b| a.distance(p).total_cmp(&b.distance(p)));
    places
}

/// The square of `REACH` m that `p` is in and those up to `n` squares off.
fn round(p: DVec2, n: i32) -> impl Iterator<Item = (i32, i32)> {
    let (x, y) = cell(p, REACH);
    (x - n..=x + n).flat_map(move |x| (y - n..=y + n).map(move |y| (x, y)))
}

/// The ground as it is before anything is planted by rule, and what has been.
pub(super) struct Site<'a> {
    pub(super) roads: &'a Roadway,
    /// The lanes and turns; a turn may lead outside its junction's outline.
    pub(super) ways: Ways,
    pub(super) cover: &'a Cover,
    /// Roads, walks and rails as lines with half their widths.
    pub(super) strips: Filed<(DVec2, DVec2, f64)>,
    pub(super) buildings: Filed<&'a Building>,
    pub(super) areas: Filed<&'a Area>,
    /// The rows trees belong in along the walks, and where no strip parts a
    /// walk from its road, the row of wells by its curb.
    pub(super) rows: Filed<(DVec2, DVec2)>,
    pub(super) wells: Filed<(DVec2, DVec2)>,
    /// Squares of `REACH` m the city's list reaches, and those in sight of a
    /// road.
    pub(super) listed: HashSet<(i32, i32)>,
    pub(super) seen: HashSet<(i32, i32)>,
    pub(super) stems: Filed<DVec2>,
    pub(super) out: Vec<Tree>,
}

impl<'a> Site<'a> {
    pub(super) fn new(
        tiles: &'a [Tile],
        graph: &RoadGraph,
        walks: &[(SegId, Walk)],
        roads: &'a Roadway,
        cover: &'a Cover,
    ) -> Self {
        let mut site = Site {
            roads,
            ways: Ways::new(graph),
            cover,
            strips: Filed(HashMap::new()),
            buildings: Filed(HashMap::new()),
            areas: Filed(HashMap::new()),
            rows: Filed(HashMap::new()),
            wells: Filed(HashMap::new()),
            listed: HashSet::new(),
            seen: HashSet::new(),
            stems: Filed(HashMap::new()),
            out: Vec::new(),
        };
        for s in &graph.segments {
            let room = if freeway(s.class) { OFF_FREEWAY } else { 0.0 };
            let half = f64::from(s.width) / 2.0 + room;
            for w in street::stations(&s.centerline)
                .iter()
                .flat_map(|s| s.windows(2))
            {
                site.seen.extend(round(flat(w[0].0), 1));
                site.strip(flat(w[0].0), flat(w[1].0), half);
            }
        }
        for (id, walk) in walks {
            let (from, to) = match graph.segments.get(*id as usize) {
                Some(segment) => stretch(graph, segment, walk),
                None => (f64::NEG_INFINITY, f64::INFINITY),
            };
            let mut gone = 0.0;
            for k in 0..walk.stations.len() - 1 {
                // From one cross-section to the next, as far out as `off` says.
                let line = |off: &dyn Fn([f64; 3]) -> f64| {
                    [k, k + 1].map(|j| {
                        let (on, right) = walk.stations[j];
                        flat(on + right * walk.side * off(walk.across[j]))
                    })
                };
                let [a, b] = line(&|_| 0.0);
                let long = a.distance(b);
                gone += long;
                if !walk.kept(k) {
                    continue;
                }
                let ends = [walk.across[k], walk.across[k + 1]];
                let half = |i: usize| ends.map(|e| (e[i + 1] - e[i]) / 2.0);
                let half = |i: usize| f64::max(half(i)[0], half(i)[1]);
                let [a, b] = line(&|e| (e[1] + e[2]) / 2.0);
                site.strip(a, b, half(1));
                let [a, b] = line(&|e| e[2] + BEHIND);
                site.rows.add(&[a, b], ASIDE, (a, b));
                let [a, b] = line(&|e| (e[0] + e[1]) / 2.0);
                if !(from..to).contains(&(gone - long / 2.0)) {
                    // Nothing in the strip hides a corner.
                    site.strip(a, b, half(0));
                } else if ends.iter().all(|e| e[1] - e[0] >= STRIP) {
                    site.rows.add(&[a, b], ASIDE, (a, b));
                } else if ends.iter().all(|e| e[2] - e[0] >= 2.0 * WELL) {
                    let [a, b] = line(&|e| e[0] + WELL);
                    site.wells.add(&[a, b], ASIDE, (a, b));
                }
            }
        }
        for tile in tiles {
            for r in &tile.rails {
                r.path.windows(2).for_each(|w| site.strip(w[0], w[1], RAIL));
            }
            for b in &tile.buildings {
                site.buildings.add(&b.footprint, SPACE, b);
            }
            for a in &tile.areas {
                site.areas.add(&a.outline, 0.0, a);
            }
            for t in &tile.trees {
                site.listed.extend(round(flat(t.pos), 1));
            }
            let trees = tile.trees.iter().map(|t| t.pos);
            for p in trees.chain(tile.lights.iter().map(|l| l.pos)) {
                site.stems.add(&[flat(p)], APART, flat(p));
            }
        }
        site
    }

    fn strip(&mut self, a: DVec2, b: DVec2, half: f64) {
        self.strips.add(&[a, b], half + OFF, (a, b, half));
    }

    /// The ground cover at `p`: the last drawn there.
    pub(super) fn ground(&self, p: DVec2) -> Option<AreaKind> {
        let here = self.areas.near(p);
        let here = here.filter(|a| inside(std::slice::from_ref(&a.outline), p));
        here.map(|a| a.kind).max()
    }

    /// Whether a tree may be put at `p` by rule, `room` m from any wall: in
    /// sight of a road, where neither the city nor the survey tells of any.
    pub(super) fn free(&self, p: DVec2, room: f64) -> bool {
        let at = cell(p, REACH);
        self.seen.contains(&at) && !self.listed.contains(&at) && self.clear(p, room, SPACE)
    }

    /// Whether `p` is clear of roads, walks and rails, `room` m from any wall
    /// and `space` m from any trunk or light pole.
    fn clear(&self, p: DVec2, room: f64, space: f64) -> bool {
        !self
            .strips
            .near(p)
            .any(|(a, b, half)| apart(p, a, b) < half + OFF)
            && self.open(p, room, space)
    }

    /// The same for a place that may be in a walk.
    fn open(&self, p: DVec2, room: f64, space: f64) -> bool {
        let built = |b: &Building| {
            let f = &b.footprint;
            let mut sides = (0..f.len()).map(|k| (f[k], f[(k + 1) % f.len()]));
            sides.any(|(a, b)| apart(p, a, b) < room) || inside(std::slice::from_ref(f), p)
        };
        !self.stems.near(p).any(|q| p.distance(q) < space)
            && !self.buildings.near(p).any(built)
            && !self.roads.contains(p)
            && self.ways.across(p).next().is_none()
    }

    /// Where the real tree at `p` stands, `space` m from any other. The lidar
    /// sees its crown, and the map's roads and walls are not the real ones to
    /// the meter: a trunk that would stand in a road, a walk, a building or
    /// a creek goes to the nearest row along the walks, or else the nearest free
    /// ground, or a well by the curb where shops come up to the walk.
    pub(super) fn settle(&self, p: DVec2, space: f64) -> Option<DVec2> {
        let round = (1..=3).flat_map(|r| (0..8).map(move |k| (f64::from(r), f64::from(k))));
        let round = round.map(|(r, k)| p + DVec2::from_angle(k * TAU / 8.0) * r);
        let wet = |q| matches!(self.ground(q), Some(AreaKind::Water | AreaKind::Pitch));
        let mut spots = [p].into_iter().chain(beside(&self.rows, p)).chain(round);
        let spot = spots.find(|&q| self.clear(q, WALL, space) && !wet(q));
        let mut wells = beside(&self.wells, p).into_iter();
        spot.or_else(|| wells.find(|&q| self.open(q, WALL, space)))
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
        self.stems.add(&[p], APART, p);
        self.out.push(Tree {
            pos: DVec3::new(p.x, 0.0, p.y),
            height: half(height),
            crown: half(crown),
            kind,
        });
    }
}
