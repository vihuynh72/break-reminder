//! One junction mapped as several nodes, like a road crossing both halves of
//! a divided road or side streets meeting a road a few meters apart, made
//! into one node: the short pieces of road between them go.

use std::collections::HashMap;

use glam::DVec2;

use super::geom;
use super::intersections::{reach, Arm};
use super::topology::{is_clip, Edge};

/// Nodes merge when less than this is left of the road between them once
/// both ends are cut back for the junctions: too little to wait on.
const MIN_GAP: f64 = 10.0;
/// Roads off the map shorter than this past their junction go.
const STUB: f64 = 5.0;
/// No merged node spans more than this.
const MAX_SPAN: f64 = 70.0;

/// What merging decided.
pub struct Merged {
    /// The edges that stay, by index.
    pub keep: Vec<usize>,
    /// For each OpenStreetMap node in a merged node, also those on the
    /// pieces of road dropped inside it, the member that names the node.
    pub alias: HashMap<i64, i64>,
    /// Where each merged node lies: the middle of its members.
    pub pos: HashMap<i64, DVec2>,
}

fn find(parent: &mut HashMap<i64, i64>, k: i64) -> i64 {
    let p = *parent.get(&k).unwrap_or(&k);
    if p == k {
        return k;
    }
    let r = find(parent, p);
    parent.insert(k, r);
    r
}

/// Merges the nodes of `edges` that are one junction. `half` is each
/// edge's half width; nodes where only `freeway` edges meet are left apart,
/// as ramps there leave and join one after another.
pub fn merge(edges: &[Edge], half: &[f64], freeway: &[bool]) -> Merged {
    let mut point: HashMap<i64, DVec2> = HashMap::new();
    for e in edges {
        point.insert(e.from(), e.points[0]);
        point.insert(e.to(), e.points[e.points.len() - 1]);
    }
    let lens: Vec<f64> = edges.iter().map(|e| geom::length(&e.points)).collect();
    let mut parent: HashMap<i64, i64> = HashMap::new();
    let mut members: HashMap<i64, Vec<i64>> = HashMap::new();
    let (mut cut, mut arms_at) = (HashMap::new(), HashMap::new());
    for _ in 0..4 {
        let mut ends: HashMap<i64, Vec<(usize, bool)>> = HashMap::new();
        for (i, e) in edges.iter().enumerate() {
            let (a, b) = (find(&mut parent, e.from()), find(&mut parent, e.to()));
            if a != b || e.from() == e.to() {
                ends.entry(a).or_default().push((i, false));
                ends.entry(b).or_default().push((i, true));
            }
        }
        cut.clear();
        let mut road = HashMap::new();
        for (&k, list) in &ends {
            let lines: Vec<Vec<DVec2>> = list
                .iter()
                .map(|&(i, at_to)| {
                    let p = &edges[i].points;
                    if at_to {
                        p.iter().rev().copied().collect()
                    } else {
                        p.clone()
                    }
                })
                .collect();
            let arms: Vec<Arm> = list
                .iter()
                .zip(&lines)
                .map(|(&(i, _), line)| Arm {
                    line,
                    half_width: half[i],
                })
                .collect();
            for (&end, t) in list.iter().zip(reach(&arms)) {
                cut.insert(end, t);
            }
            road.insert(k, list.iter().any(|&(i, _)| !freeway[i]));
            arms_at.insert(k, list.len());
        }
        let mut close: Vec<(f64, usize)> = Vec::new();
        for (i, e) in edges.iter().enumerate() {
            let (a, b) = (find(&mut parent, e.from()), find(&mut parent, e.to()));
            if a == b || is_clip(a) || is_clip(b) || !road[&a] || !road[&b] {
                continue;
            }
            let gap = lens[i] - cut[&(i, false)] - cut[&(i, true)];
            if gap < MIN_GAP {
                close.push((gap, i));
            }
        }
        close.sort_by(|x, y| x.0.total_cmp(&y.0));
        let mut merged = false;
        for (_, i) in close {
            let (a, b) = (
                find(&mut parent, edges[i].from()),
                find(&mut parent, edges[i].to()),
            );
            let of = |k: i64| members.get(&k).cloned().unwrap_or(vec![k]);
            let (ma, mb) = (of(a), of(b));
            let point = &point;
            let span = ma
                .iter()
                .flat_map(|x| mb.iter().map(move |y| point[x].distance(point[y])))
                .fold(0.0, f64::max);
            if a == b || span > MAX_SPAN {
                continue;
            }
            parent.insert(b, a);
            members.remove(&b);
            members.insert(a, [ma, mb].concat());
            merged = true;
        }
        if !merged {
            break;
        }
    }

    let mut alias = HashMap::new();
    let mut pos = HashMap::new();
    for (&root, list) in &members {
        pos.insert(
            root,
            list.iter().map(|k| point[k]).sum::<DVec2>() / list.len() as f64,
        );
        for &k in list {
            alias.insert(k, root);
        }
    }
    let mut keep = Vec::new();
    for (i, e) in edges.iter().enumerate() {
        let (a, b) = (find(&mut parent, e.from()), find(&mut parent, e.to()));
        // A long road that leaves and comes back to one merged node stays.
        if a == b && e.from() != e.to() && lens[i] <= MAX_SPAN {
            for &k in &e.osm {
                alias.insert(k, a);
            }
            continue;
        }
        // So does a road off the map, unless too little of it is left to
        // stop on past a junction it leaves.
        let (k, at_to) = if is_clip(a) { (b, true) } else { (a, false) };
        let stub = is_clip(a) != is_clip(b)
            && arms_at.get(&k).is_some_and(|&n| n > 2)
            && cut.get(&(i, at_to)).is_some_and(|&t| lens[i] - t < STUB);
        if !stub {
            keep.push(i);
        }
    }
    Merged { keep, alias, pos }
}
