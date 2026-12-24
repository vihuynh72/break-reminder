//! What stands in the roadway, street trees and light poles left there by
//! survey points the lanes could not fit around, moves to just behind the
//! nearest curb; buildings are cut back to the walk.

use std::collections::HashMap;

use glam::{DVec2, DVec3};
use pitstop_map::graph::{Lane, LaneKind, RoadGraph};
use pitstop_map::tile::inside;

use super::geom;

/// How far behind the curb a moved tree or pole stands.
const BEHIND: f64 = 0.8;
/// A moved tree or pole keeps at least this far from every other one.
const SPACING: f64 = 1.5;
/// How many spacings a moved one may slide along the curb to find room.
const SLIDE: i32 = 8;
const CELL: f64 = 20.0;
/// Half the width of a car, and the walk kept between a road and a building.
const CAR: f64 = 1.0;
const WALK: f64 = 1.6;
/// Half the width of a turn's lane.
const TURN: f64 = 1.65;
/// How far below its lowest ground a building stops a car, and how high above
/// the road a car reaches.
const FOUNDATION: f64 = 3.0;
const CAR_TOP: f64 = 1.5;
/// A building that keeps less than this share of its ground is left out.
const KEPT: f64 = 0.5;
/// What is left of a building is at least this wide, m, and each part of it at
/// least this share of the largest.
const THIN: f64 = 2.0;
const PART: f64 = 0.25;

fn flat(p: DVec3) -> DVec2 {
    DVec2::new(p.x, p.z)
}

fn cell(p: DVec2, size: f64) -> (i32, i32) {
    ((p.x / size).floor() as i32, (p.y / size).floor() as i32)
}

/// One segment's surface: its centerline and half its width, and on a
/// two-way road the strip between its directions, meters right of the
/// centerline, where a median may stand.
struct Piece {
    line: Vec<DVec2>,
    len: f64,
    half: f64,
    middle: Option<(f64, f64)>,
}

/// The drive and parking lanes and the intersections of a road graph.
pub struct Roadway {
    pieces: Vec<Piece>,
    outlines: Vec<Vec<DVec2>>,
    /// Pieces and outlines by grid cell.
    cells: HashMap<(i32, i32), (Vec<usize>, Vec<usize>)>,
}

impl Roadway {
    pub fn new(g: &RoadGraph) -> Roadway {
        let mut cells: HashMap<(i32, i32), (Vec<usize>, Vec<usize>)> = HashMap::new();
        let mut pieces = Vec::new();
        for s in g.segments.iter().filter(|s| s.centerline.len() >= 2) {
            let line: Vec<DVec2> = s.centerline.iter().map(|&p| flat(p)).collect();
            // Right of the centerline, where each drive lane's edges lie.
            let edges = |ids: &[u32]| {
                ids.iter()
                    .map(|&l| &g.lanes[l as usize])
                    .filter(|l| l.kind == LaneKind::Drive)
                    .map(|l| {
                        let mid = flat(l.path[l.path.len() / 2]);
                        let (along, _) = geom::project(&line, mid);
                        let (q, d) = geom::at(&line, along);
                        let off = (mid - q).dot(geom::right(d));
                        (
                            off - f64::from(l.width) / 2.0,
                            off + f64::from(l.width) / 2.0,
                        )
                    })
                    .collect::<Vec<_>>()
            };
            let (fwd, back) = (edges(&s.lanes_fwd), edges(&s.lanes_back));
            let middle = (!s.oneway && !fwd.is_empty() && !back.is_empty()).then(|| {
                let lo = back.iter().map(|e| e.1).fold(f64::NEG_INFINITY, f64::max);
                let hi = fwd.iter().map(|e| e.0).fold(f64::INFINITY, f64::min);
                (lo, hi)
            });
            let i = pieces.len();
            for p in geom::resample(&line, CELL / 4.0) {
                let list = &mut cells.entry(cell(p, CELL)).or_default().0;
                if list.last() != Some(&i) {
                    list.push(i);
                }
            }
            pieces.push(Piece {
                len: geom::length(&line),
                line,
                half: f64::from(s.width) / 2.0,
                middle: middle.filter(|(lo, hi)| hi - lo > 0.2),
            });
        }
        let outlines: Vec<Vec<DVec2>> = g
            .nodes
            .iter()
            .map(|n| n.outline.clone())
            .filter(|o| o.len() >= 3)
            .collect();
        for (i, o) in outlines.iter().enumerate() {
            let lo = o.iter().fold(DVec2::INFINITY, |a, p| a.min(*p));
            let hi = o.iter().fold(DVec2::NEG_INFINITY, |a, p| a.max(*p));
            let ((x0, y0), (x1, y1)) = (cell(lo, CELL), cell(hi, CELL));
            for x in x0..=x1 {
                for y in y0..=y1 {
                    cells.entry((x, y)).or_default().1.push(i);
                }
            }
        }
        Roadway {
            pieces,
            outlines,
            cells,
        }
    }

    /// The pieces and outlines that may reach `p`.
    fn near(&self, p: DVec2) -> (Vec<usize>, Vec<usize>) {
        let (cx, cy) = cell(p, CELL);
        let (mut pieces, mut outlines) = (Vec::new(), Vec::new());
        for dx in -1..=1 {
            for dy in -1..=1 {
                if let Some((ps, os)) = self.cells.get(&(cx + dx, cy + dy)) {
                    pieces.extend(ps);
                    outlines.extend(os);
                }
            }
        }
        pieces.sort_unstable();
        pieces.dedup();
        outlines.sort_unstable();
        outlines.dedup();
        (pieces, outlines)
    }

    /// Whether `p` stands in a lane or an intersection; a two-way road's
    /// middle strip does not count.
    pub fn contains(&self, p: DVec2) -> bool {
        let (pieces, outlines) = self.near(p);
        let in_outline = |&o: &usize| inside(std::slice::from_ref(&self.outlines[o]), p);
        outlines.iter().any(in_outline)
            || pieces.iter().any(|&i| {
                let s = &self.pieces[i];
                let (along, dist) = geom::project(&s.line, p);
                if dist >= s.half || along <= 0.0 || along >= s.len {
                    return false;
                }
                let (q, d) = geom::at(&s.line, along);
                let off = (p - q).dot(geom::right(d));
                !s.middle.is_some_and(|(lo, hi)| off > lo && off < hi)
            })
    }

    /// Spots just behind the curbs around `p`, nearest first, each with the
    /// direction along its curb.
    fn curbs(&self, p: DVec2) -> Vec<(DVec2, DVec2)> {
        let (pieces, outlines) = self.near(p);
        let mut out = Vec::new();
        for &i in &pieces {
            let s = &self.pieces[i];
            let (along, dist) = geom::project(&s.line, p);
            if dist > s.half + CELL / 2.0 {
                continue;
            }
            let (q, d) = geom::at(&s.line, along);
            for side in [-1.0, 1.0] {
                out.push((q + geom::right(d) * side * (s.half + BEHIND), d));
            }
        }
        for &o in &outlines {
            let ring = &self.outlines[o];
            for (k, &a) in ring.iter().enumerate() {
                let b = ring[(k + 1) % ring.len()];
                let Some(d) = (b - a).try_normalize() else {
                    continue;
                };
                let c = a + d * (p - a).dot(d).clamp(0.0, a.distance(b));
                let n = geom::right(d);
                let out_n = if inside(std::slice::from_ref(ring), c + n * 0.05) {
                    -n
                } else {
                    n
                };
                out.push((c + out_n * BEHIND, d));
            }
        }
        out.sort_by(|a, b| a.0.distance(p).total_cmp(&b.0.distance(p)));
        out
    }

    /// Each of `points` that stands in the roadway moved to just behind the
    /// nearest curb, at least `SPACING` from every other point where the curb
    /// has room; and how many moved. None is dropped.
    pub fn move_off(&self, points: &[DVec2]) -> (Vec<DVec2>, usize) {
        let mut out = points.to_vec();
        let stuck: Vec<usize> = (0..points.len())
            .filter(|&i| self.contains(points[i]))
            .collect();
        let mut taken: HashMap<(i32, i32), Vec<DVec2>> = HashMap::new();
        let take = |taken: &mut HashMap<(i32, i32), Vec<DVec2>>, p: DVec2| {
            taken.entry(cell(p, SPACING)).or_default().push(p);
        };
        for i in (0..points.len()).filter(|i| stuck.binary_search(i).is_err()) {
            take(&mut taken, points[i]);
        }
        let spaced = |taken: &HashMap<(i32, i32), Vec<DVec2>>, p: DVec2| {
            let (cx, cy) = cell(p, SPACING);
            (-1..=1).all(|dx| {
                (-1..=1).all(|dy| {
                    taken
                        .get(&(cx + dx, cy + dy))
                        .is_none_or(|v| v.iter().all(|q| q.distance(p) >= SPACING))
                })
            })
        };
        for &i in &stuck {
            let curbs = self.curbs(points[i]);
            let spots = |spacing: bool, taken: &HashMap<(i32, i32), Vec<DVec2>>| {
                curbs.iter().find_map(|&(c, d)| {
                    (0..=2 * SLIDE)
                        .map(|k| {
                            c + d
                                * f64::from((k + 1) / 2 * if k % 2 == 0 { 1 } else { -1 })
                                * SPACING
                        })
                        .find(|&q| !self.contains(q) && (!spacing || spaced(taken, q)))
                })
            };
            // Off the road first; spacing where the curb has room for it.
            if let Some(q) = spots(true, &taken).or_else(|| spots(false, &taken)) {
                out[i] = q;
                take(&mut taken, q);
            }
        }
        let moved = stuck.iter().filter(|&&i| out[i] != points[i]).count();
        (out, moved)
    }
}

/// A stretch of a lane or a turn, or of a whole road, and how far to each side
/// of it its walks begin or a car reaches.
struct Stretch {
    a: DVec3,
    b: DVec3,
    half: f64,
    /// The road whose lane it is, or the turn past them all.
    of: usize,
}

/// Where cars drive, which no building may stand in.
pub struct Driven {
    /// The paths cars follow, then what is kept clear beside them.
    paths: Vec<Stretch>,
    clear: HashMap<usize, Vec<Stretch>>,
    cells: HashMap<(i32, i32), Vec<usize>>,
}

impl Driven {
    pub fn new(g: &RoadGraph) -> Driven {
        let mut paths = Vec::new();
        let mut clear: HashMap<usize, Vec<Stretch>> = HashMap::new();
        let stretches = |line: &[DVec3], half: f64, of: usize| -> Vec<Stretch> {
            let pairs = line.windows(2).filter(|w| w[0] != w[1]);
            pairs
                .map(|w| Stretch {
                    a: w[0],
                    b: w[1],
                    half,
                    of,
                })
                .collect()
        };
        let drive = |l: &Lane| l.kind == LaneKind::Drive;
        for lane in g.lanes.iter().filter(|l| drive(l)) {
            paths.extend(stretches(&lane.path, CAR, lane.segment as usize));
        }
        for (s, segment) in g.segments.iter().enumerate() {
            let half = f64::from(segment.width) / 2.0 + WALK;
            clear.insert(s, stretches(&straight(&segment.centerline), half, s));
        }
        for (c, turn) in g.connections.iter().enumerate() {
            if drive(&g.lanes[turn.from as usize]) {
                let of = g.segments.len() + c;
                paths.extend(stretches(&turn.path, CAR, of));
                clear.insert(of, stretches(&straight(&turn.path), TURN + WALK, of));
            }
        }
        let mut cells: HashMap<(i32, i32), Vec<usize>> = HashMap::new();
        for (i, s) in paths.iter().enumerate() {
            let n = (s.a.distance(s.b) / (CELL / 2.0)).ceil().max(1.0) as usize;
            for k in 0..=n {
                let list = cells
                    .entry(cell(flat(s.a.lerp(s.b, k as f64 / n as f64)), CELL))
                    .or_default();
                if list.last() != Some(&i) {
                    list.push(i);
                }
            }
        }
        Driven {
            paths,
            clear,
            cells,
        }
    }

    /// What is left of the building `ring`, whose ground is at `low` at the
    /// least and whose roof is at `top`, once cut back from the roads it stands
    /// in: all of it where it stands in none, and nothing where too little is.
    pub fn cut(&self, ring: Vec<DVec2>, low: f64, top: f64) -> Vec<Vec<DVec2>> {
        let lo = ring.iter().fold(DVec2::INFINITY, |a, p| a.min(*p));
        let hi = ring.iter().fold(DVec2::NEG_INFINITY, |a, p| a.max(*p));
        let level =
            |s: &Stretch| s.a.y.min(s.b.y) < top && s.a.y.max(s.b.y) + CAR_TOP > low - FOUNDATION;
        let ((x0, y0), (x1, y1)) = (cell(lo - CAR, CELL), cell(hi + CAR, CELL));
        let near = (x0 - 1..=x1 + 1).flat_map(|x| (y0 - 1..=y1 + 1).map(move |y| (x, y)));
        let mut roads: Vec<usize> = near
            .filter_map(|c| self.cells.get(&c))
            .flatten()
            .map(|&i| &self.paths[i])
            .filter(|s| {
                let (a, b) = (flat(s.a), flat(s.b));
                let beside = a.max(b).cmplt(lo - CAR).any() || a.min(b).cmpgt(hi + CAR).any();
                !beside && level(s) && without(&ring, &band(s)).1 > 0.0
            })
            .map(|s| s.of)
            .collect();
        roads.sort_unstable();
        roads.dedup();
        if roads.is_empty() {
            return vec![ring];
        }
        let whole = area(&ring);
        let mut parts = vec![ring];
        for s in roads
            .iter()
            .flat_map(|r| &self.clear[r])
            .filter(|s| level(s))
        {
            parts = parts.iter().flat_map(|p| without(p, &band(s)).0).collect();
        }
        let around = |p: &[DVec2]| -> f64 {
            (0..p.len())
                .map(|i| p[i].distance(p[(i + 1) % p.len()]))
                .sum()
        };
        parts.retain(|p| 2.0 * area(p) > THIN * around(p));
        parts.sort_by(|a, b| area(b).total_cmp(&area(a)));
        let least = parts.first().map_or(0.0, |p| area(p) * PART);
        parts.retain(|p| area(p) >= least);
        if parts.iter().map(|p| area(p)).sum::<f64>() < KEPT * whole {
            return Vec::new();
        }
        parts
    }
}

/// `line` without the points it would run within a hand of anyway.
fn straight(line: &[DVec3]) -> Vec<DVec3> {
    let mut out: Vec<DVec3> = line.first().copied().into_iter().collect();
    let mut from = 0;
    for i in 1..line.len() {
        let (a, b) = (flat(line[from]), flat(line[(i + 1).min(line.len() - 1)]));
        let off = |p: &DVec3| geom::project(&[a, b], flat(*p)).1;
        if i == line.len() - 1 || line[from + 1..=i].iter().any(|p| off(p) > 0.1) {
            out.push(line[i]);
            from = i;
        }
    }
    out
}

/// The ground a stretch takes.
fn band(s: &Stretch) -> [DVec2; 4] {
    let (a, b) = (flat(s.a), flat(s.b));
    let d = (b - a).normalize_or_zero();
    // Past its ends too, so a bend leaves no wedge between two of them.
    let (on, side) = (d * 2.0, geom::right(d) * s.half);
    [a - on + side, b + on + side, b + on - side, a - on - side]
}

fn area(ring: &[DVec2]) -> f64 {
    let o = ring.first().copied().unwrap_or_default();
    let twice: f64 = (0..ring.len())
        .map(|i| (ring[i] - o).perp_dot(ring[(i + 1) % ring.len()] - o))
        .sum();
    twice.abs() / 2.0
}

/// The parts of `ring` outside the convex `band`, and how much lies in it.
fn without(ring: &[DVec2], band: &[DVec2; 4]) -> (Vec<Vec<DVec2>>, f64) {
    let total = |parts: &[Vec<DVec2>]| parts.iter().map(|p| area(p)).sum::<f64>();
    let mut edges = [0, 1, 2, 3].map(|i| {
        let out = geom::right(band[(i + 1) % 4] - band[i]);
        (total(&over(ring, band[i], out)), band[i], out)
    });
    // The side that keeps the most of it goes first, so that stays one part.
    edges.sort_by(|a, b| b.0.total_cmp(&a.0));
    let (mut parts, mut rest) = (Vec::new(), vec![ring.to_vec()]);
    for (_, at, out) in edges {
        parts.extend(rest.iter().flat_map(|p| over(p, at, out)));
        rest = rest.iter().flat_map(|p| over(p, at, -out)).collect();
    }
    match total(&rest) {
        within if within > 1e-3 => (parts, within),
        _ => (vec![ring.to_vec()], 0.0),
    }
}

/// The parts of `ring` on the side of the line through `at` that `out` points to.
fn over(ring: &[DVec2], at: DVec2, out: DVec2) -> Vec<Vec<DVec2>> {
    let off = |p: DVec2| (p - at).dot(out);
    let n = ring.len();
    let Some(start) = (0..n).find(|&i| off(ring[i]) < 0.0) else {
        return vec![ring.to_vec()];
    };
    // The runs of corners there, each from where the outline comes over the
    // line to where it goes back.
    let mut runs: Vec<Vec<DVec2>> = Vec::new();
    for k in 0..n {
        let (p, q) = (ring[(start + k) % n], ring[(start + k + 1) % n]);
        let (x, y) = (off(p), off(q));
        if x < 0.0 && y >= 0.0 {
            runs.push(Vec::new());
        }
        let Some(run) = runs.last_mut() else { continue };
        if (x < 0.0) != (y < 0.0) {
            run.push(p.lerp(q, x / (x - y)));
        }
        if y > 0.0 {
            run.push(q);
        }
    }
    // Along the line, the outline is inside between every other crossing.
    let along = geom::right(out);
    let mut ends: Vec<(f64, usize)> = Vec::new();
    for (i, run) in runs.iter().enumerate() {
        ends.push((run[0].dot(along), 2 * i));
        ends.push((run[run.len() - 1].dot(along), 2 * i + 1));
    }
    ends.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut next = vec![0; 2 * runs.len()];
    for pair in ends.chunks(2) {
        next[pair[0].1] = pair[1].1;
        next[pair[1].1] = pair[0].1;
    }
    let mut parts = Vec::new();
    let mut taken = vec![false; runs.len()];
    for first in 0..runs.len() {
        let (mut i, mut part) = (first, Vec::new());
        while !taken[i] {
            taken[i] = true;
            part.append(&mut runs[i]);
            i = next[2 * i + 1] / 2;
        }
        part.dedup_by(|a, b| a.distance(*b) < 0.01);
        if part.len() > 2 {
            parts.push(part);
        }
    }
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(points: &[(f64, f64)]) -> Vec<DVec2> {
        points.iter().map(|&(x, z)| DVec2::new(x, z)).collect()
    }

    #[test]
    fn a_road_across_the_wings_of_a_building_leaves_each_its_own_end() {
        // Two wings 10 m wide run south from a bar; the road crosses both.
        let u = at(&[
            (0.0, 0.0),
            (40.0, 0.0),
            (40.0, 50.0),
            (30.0, 50.0),
            (30.0, 10.0),
            (10.0, 10.0),
            (10.0, 50.0),
            (0.0, 50.0),
        ]);
        let road = Stretch {
            a: DVec3::new(-20.0, 0.0, 30.0),
            b: DVec3::new(60.0, 0.0, 30.0),
            half: 5.0,
            of: 0,
        };
        for ring in [u.clone(), u.iter().rev().copied().collect()] {
            let (mut parts, gone) = without(&ring, &band(&road));
            parts.sort_by(|a, b| area(b).total_cmp(&area(a)));
            let areas: Vec<f64> = parts.iter().map(|p| area(p).round()).collect();
            assert_eq!((areas, gone.round()), (vec![700.0, 150.0, 150.0], 200.0));
        }
    }
}
