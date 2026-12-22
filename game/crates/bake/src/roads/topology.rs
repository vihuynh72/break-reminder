//! Ways cut at the edge of the map and split where they meet into edges
//! between nodes.

use std::collections::HashMap;

use glam::DVec2;

use super::ways::{same_road, Way};
use crate::sources::Osm;

/// A piece of one or more ways between two nodes.
pub struct Edge {
    /// Index into the selected ways of the first way.
    pub way: usize,
    pub points: Vec<DVec2>,
    /// The OpenStreetMap node at each point; points made where the map edge
    /// cuts a way get ids from [`CLIP`] down.
    pub osm: Vec<i64>,
    /// The ways at the start and at the end, which differ once joined.
    pub end_ways: [i64; 2],
}

impl Edge {
    pub fn from(&self) -> i64 {
        self.osm[0]
    }

    pub fn to(&self) -> i64 {
        self.osm[self.osm.len() - 1]
    }
}

/// Ids of points where the map edge cuts a road are at or below this.
pub const CLIP: i64 = -1;

pub fn is_clip(id: i64) -> bool {
    id <= CLIP
}

/// Cuts every way at the rectangle `lo`..`hi`, splits the pieces at nodes
/// three or more ways meet at, and joins pieces of matching ways that meet
/// end to end.
pub fn edges(osm: &Osm, ways: &[Way], lo: DVec2, hi: DVec2) -> Vec<Edge> {
    let inside = |p: DVec2| p.cmpge(lo).all() && p.cmple(hi).all();
    let mut next_clip = CLIP;
    let mut pieces: Vec<(usize, Vec<DVec2>, Vec<i64>)> = Vec::new();
    for (w, way) in ways.iter().enumerate() {
        let mut points = Vec::new();
        let mut ids = Vec::new();
        let mut prev: Option<DVec2> = None;
        for &id in &way.nodes {
            let p = osm.nodes[&id].pos;
            match (prev.map(inside), inside(p)) {
                (Some(true), false) => {
                    points.push(edge_point(prev.unwrap(), p, lo, hi));
                    ids.push(next_clip);
                    next_clip -= 1;
                    pieces.push((w, std::mem::take(&mut points), std::mem::take(&mut ids)));
                }
                (Some(false), true) => {
                    points.push(edge_point(p, prev.unwrap(), lo, hi));
                    ids.push(next_clip);
                    next_clip -= 1;
                }
                _ => {}
            }
            if inside(p) {
                points.push(p);
                ids.push(id);
            }
            prev = Some(p);
        }
        if points.len() >= 2 {
            pieces.push((w, points, ids));
        }
    }

    let mut uses: HashMap<i64, usize> = HashMap::new();
    for (_, _, ids) in &pieces {
        for &id in ids {
            *uses.entry(id).or_default() += 1;
        }
    }
    let mut edges = Vec::new();
    for (w, points, ids) in pieces {
        let mut start = 0;
        for i in 1..ids.len() {
            if i == ids.len() - 1 || uses[&ids[i]] > 1 {
                let id = ways[w].osm.id;
                edges.push(Edge {
                    way: w,
                    points: points[start..=i].to_vec(),
                    osm: ids[start..=i].to_vec(),
                    end_ways: [id, id],
                });
                start = i;
            }
        }
    }
    join(edges, ways)
}

/// Where the line from `a` (inside) to `b` (outside) leaves the rectangle.
fn edge_point(a: DVec2, b: DVec2, lo: DVec2, hi: DVec2) -> DVec2 {
    let d = b - a;
    let mut t: f64 = 1.0;
    for (pa, pd, l, h) in [(a.x, d.x, lo.x, hi.x), (a.y, d.y, lo.y, hi.y)] {
        if pd > 0.0 {
            t = t.min((h - pa) / pd);
        } else if pd < 0.0 {
            t = t.min((l - pa) / pd);
        }
    }
    a + d * t.clamp(0.0, 1.0)
}

/// Joins edges at nodes where exactly two edges of matching ways meet head to tail.
fn join(edges: Vec<Edge>, ways: &[Way]) -> Vec<Edge> {
    let mut edges: Vec<Option<Edge>> = edges.into_iter().map(Some).collect();
    let mut at: HashMap<i64, Vec<usize>> = HashMap::new();
    for (i, e) in edges.iter().enumerate() {
        let e = e.as_ref().unwrap();
        at.entry(e.from()).or_default().push(i);
        at.entry(e.to()).or_default().push(i);
    }
    let nodes: Vec<i64> = at.keys().copied().filter(|&n| !is_clip(n)).collect();
    for node in nodes {
        let ends = &at[&node];
        if ends.len() != 2 || ends[0] == ends[1] {
            continue;
        }
        let (a, b) = (ends[0], ends[1]);
        let (ea, eb) = (edges[a].as_ref().unwrap(), edges[b].as_ref().unwrap());
        let (a, b) = if ea.to() == node && eb.from() == node {
            (a, b)
        } else if eb.to() == node && ea.from() == node {
            (b, a)
        } else {
            continue;
        };
        let (wa, wb) = (
            &ways[edges[a].as_ref().unwrap().way],
            &ways[edges[b].as_ref().unwrap().way],
        );
        if wa.oneway != wb.oneway || wa.level != wb.level || !same_road(wa.tags(), wb.tags()) {
            continue;
        }
        let tail = edges[b].take().unwrap();
        let head = edges[a].as_mut().unwrap();
        head.points.extend_from_slice(&tail.points[1..]);
        head.osm.extend_from_slice(&tail.osm[1..]);
        head.end_ways[1] = tail.end_ways[1];
        let far = at.get_mut(&head.to()).unwrap();
        for e in far.iter_mut().filter(|e| **e == b) {
            *e = a;
        }
        at.remove(&node);
    }
    edges.into_iter().flatten().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edge_point_lands_on_the_border() {
        let p = edge_point(
            DVec2::new(5.0, 5.0),
            DVec2::new(15.0, 10.0),
            DVec2::ZERO,
            DVec2::splat(10.0),
        );
        assert!(p.abs_diff_eq(DVec2::new(10.0, 7.5), 1e-9));
    }
}
