//! What stands in the roadway, street trees and light poles left there by
//! survey points the lanes could not fit around, moves to just behind the
//! nearest curb.

use std::collections::HashMap;

use glam::{DVec2, DVec3};
use pitstop_map::graph::{LaneKind, RoadGraph};
use pitstop_map::tile::inside;

use super::geom;

/// How far behind the curb a moved tree or pole stands.
const BEHIND: f64 = 0.8;
/// A moved tree or pole keeps at least this far from every other one.
const SPACING: f64 = 1.5;
/// How many spacings a moved one may slide along the curb to find room.
const SLIDE: i32 = 8;
const CELL: f64 = 20.0;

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
