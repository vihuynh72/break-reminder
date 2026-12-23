//! Ways cut at the edge of the map and split where they meet into edges
//! between nodes.

use std::collections::HashMap;

use glam::DVec2;

use super::geom;
use super::shoulders::freeway;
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

/// A piece of a freeway shorter than this goes to the one it runs on into: with
/// each piece laid in line by itself, one this short comes to lie across it, m.
const SLIVER: f64 = 5.0;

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

/// Joins edges at nodes where exactly two edges of matching ways meet head to
/// tail, or one is a sliver of a freeway.
fn join(edges: Vec<Edge>, ways: &[Way]) -> Vec<Edge> {
    let mut edges: Vec<Option<Edge>> = edges.into_iter().map(Some).collect();
    let mut at: HashMap<i64, Vec<usize>> = HashMap::new();
    for (i, e) in edges.iter().enumerate() {
        let e = e.as_ref().unwrap();
        at.entry(e.from()).or_default().push(i);
        at.entry(e.to()).or_default().push(i);
    }
    let mut nodes: Vec<i64> = at.keys().copied().filter(|&n| !is_clip(n)).collect();
    nodes.sort_unstable();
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
        let [ea, eb] = [a, b].map(|e| edges[e].as_ref().unwrap());
        let (wa, wb) = (&ways[ea.way], &ways[eb.way]);
        let short =
            |e: &Edge| geom::length(&e.points) < SLIVER && !is_clip(e.from()) && !is_clip(e.to());
        let sliver = freeway(wa.class) && freeway(wb.class) && (short(ea) || short(eb));
        let same = wa.level == wb.level && same_road(wa.tags(), wb.tags());
        if wa.oneway != wb.oneway || !same && !sliver {
            continue;
        }
        let gone = !same && short(ea);
        let tail = edges[b].take().unwrap();
        let head = edges[a].as_mut().unwrap();
        if gone {
            head.way = tail.way;
        }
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
    use crate::sources::{OsmNode, OsmWay, Tags};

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

    #[test]
    fn a_sliver_of_a_freeway_goes_to_the_piece_after_it() {
        // Three lanes and a ramp meet 2 m before a bridge with four.
        let node = |x: f64, z: f64| OsmNode {
            pos: DVec2::new(x, z),
            tags: Tags::new(),
        };
        let way = |id, nodes: &[i64], tags: &[(&str, &str)]| OsmWay {
            id,
            nodes: nodes.to_vec(),
            tags: (tags.iter())
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
        };
        let osm = Osm {
            nodes: [
                (1, node(0.0, 0.0)),
                (2, node(100.0, 0.0)),
                (3, node(102.0, 0.0)),
                (4, node(200.0, 0.0)),
                (5, node(0.0, 30.0)),
            ]
            .into(),
            ways: vec![
                way(1, &[1, 2], &[("highway", "motorway"), ("lanes", "3")]),
                way(2, &[2, 3], &[("highway", "motorway"), ("lanes", "4")]),
                way(
                    3,
                    &[3, 4],
                    &[("highway", "motorway"), ("lanes", "4"), ("bridge", "yes")],
                ),
                way(4, &[5, 2], &[("highway", "motorway_link")]),
            ],
            restrictions: Vec::new(),
        };
        let ways = crate::roads::ways::select(&osm);
        let all = edges(&osm, &ways, DVec2::splat(-500.0), DVec2::splat(500.0));
        let found: Vec<_> = (all.iter())
            .map(|e| (ways[e.way].osm.id, e.osm.clone()))
            .collect();
        assert_eq!(
            found,
            [(1, vec![1, 2]), (3, vec![2, 3, 4]), (4, vec![5, 2])]
        );
    }
}
