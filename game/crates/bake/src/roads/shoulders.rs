//! The paved shoulders of freeways and ramps: as wide as California builds
//! them where there is room, and no wider than what stands beside the road.

use std::collections::HashMap;

use glam::DVec2;
use pitstop_map::graph::RoadClass;

use super::geom::{self, right};
use super::lanes::{Layout, Slot, RAIL_CLEAR};
use super::topology::Edge;
use super::ways::Way;

/// Meters between the points roads are compared at.
const STEP: f64 = 5.0;
const CELL: f64 = 20.0;
/// What a barrier between two carriageways takes, and what a shoulder keeps
/// from a curb or a wall.
const BARRIER: f64 = 0.6;
const MARGIN: f64 = 1.0;
/// Lanes that overlap by more than this lie at different heights.
const STACKED: f64 = -1.0;
/// The least room between the lanes of two halves of a freeway: a barrier, and
/// a meter of shoulder each. OpenStreetMap draws some closer, even so that
/// their lanes overlap by up to `PINCHED` meters, and those move apart.
const MEDIAN: f64 = BARRIER + 2.0;
const PINCHED: f64 = 4.0;
/// The same between a freeway and a ramp.
const BUFFER: f64 = 1.0;
/// Roads joined within this many meters run together before they part.
const JOINED: f64 = 200.0;

pub fn freeway(class: RoadClass) -> bool {
    matches!(class, RoadClass::Motorway | RoadClass::Ramp)
}

/// The room left between the lanes of a ramp and of a freeway beside it, where
/// the map draws them only `gap` meters apart: it is shoulder all across.
pub fn squeezed(a: &Way, b: &Way, gap: f64) -> Option<f64> {
    let one = |c: RoadClass| a.class == c || b.class == c;
    let pair = one(RoadClass::Motorway) && one(RoadClass::Ramp) && a.level == b.level;
    (pair && gap > -PINCHED && gap < BUFFER).then_some(BUFFER)
}

/// The left and right shoulder a road should have, looking along `nodes`:
/// its tags', else by its class.
fn wanted(way: &Way) -> [f64; 2] {
    let by_class = match (way.class, way.oneway) {
        (RoadClass::Motorway, _) => [3.0, 3.0],
        (RoadClass::Ramp, true) => [1.2, 2.4],
        (RoadClass::Ramp, false) => [2.4, 2.4],
        _ => return [0.0; 2],
    };
    let width = way
        .tag("shoulder:width")
        .and_then(|v| v.trim().parse::<f64>().ok());
    let mut has = match way.tag("shoulder") {
        Some("no") => [false, false],
        Some("left") => [true, false],
        Some("right") => [false, true],
        _ => [true, true],
    };
    if way.reversed {
        has.reverse();
    }
    [0, 1].map(|i| {
        if has[i] {
            width.unwrap_or(by_class[i])
        } else {
            0.0
        }
    })
}

/// A point of something a shoulder must not run into.
struct Mark {
    at: DVec2,
    /// Which way it runs, if it is a road or a track.
    dir: Option<DVec2>,
    /// Half the width of its lanes.
    half: f64,
    /// The edge it is on, or a number past every edge.
    owner: usize,
}

fn cell(p: DVec2) -> (i32, i32) {
    ((p.x / CELL).floor() as i32, (p.y / CELL).floor() as i32)
}

/// Adds shoulders to the `layouts` of the freeways and ramps among `edges`,
/// each side as wide as wanted or as its tightest spot leaves: clear of the
/// roads and `rails` beside it and the walls of `buildings`, half the room
/// between two carriageways each. Gives how far each edge has to move to the
/// right of its line to leave the other half of its freeway room.
pub fn add(
    layouts: &mut [Layout],
    edges: &[Edge],
    ways: &[Way],
    rails: &[Vec<DVec2>],
    buildings: &[&[DVec2]],
) -> Vec<f64> {
    let mut marks: HashMap<(i32, i32), Vec<Mark>> = HashMap::new();
    let mut mark = |line: &[DVec2], half: f64, runs: bool, owner: usize| {
        for w in line.windows(2) {
            let dir = runs.then(|| (w[1] - w[0]).normalize_or_zero());
            for at in geom::resample(w, STEP) {
                marks.entry(cell(at)).or_default().push(Mark {
                    at,
                    dir,
                    half,
                    owner,
                });
            }
        }
    };
    for (e, edge) in edges.iter().enumerate() {
        mark(&edge.points, f64::from(layouts[e].width()) / 2.0, true, e);
    }
    for (i, rail) in rails.iter().enumerate() {
        mark(rail, RAIL_CLEAR, true, edges.len() + i);
    }
    for (i, outline) in buildings.iter().enumerate() {
        let walls: Vec<DVec2> = outline.iter().chain(outline.first()).copied().collect();
        mark(&walls, 0.0, false, edges.len() + rails.len() + i);
    }

    let mut at: HashMap<i64, Vec<usize>> = HashMap::new();
    for (e, edge) in edges.iter().enumerate() {
        at.entry(edge.from()).or_default().push(e);
        at.entry(edge.to()).or_default().push(e);
    }
    let mut moved = vec![0.0f64; edges.len()];
    let widths: Vec<Option<[f64; 2]>> = (0..edges.len())
        .map(|e| {
            let way = &ways[edges[e].way];
            if !freeway(way.class) {
                return None;
            }
            let want = wanted(way);
            let joined = joined(e, edges, ways, &at);
            let mine = f64::from(layouts[e].width()) / 2.0;
            // The least room beside each neighbour, by side.
            let mut room: HashMap<usize, [f64; 2]> = HashMap::new();
            // The least gap to the lanes of the other half of the freeway.
            let mut halves: HashMap<usize, f64> = HashMap::new();
            for w in geom::resample(&edges[e].points, STEP).windows(2) {
                let (p, d) = ((w[0] + w[1]) / 2.0, (w[1] - w[0]).normalize_or_zero());
                let (cx, cy) = cell(p);
                for m in (-2..=2)
                    .flat_map(|x| (-2..=2).map(move |y| (cx + x, cy + y)))
                    .filter_map(|c| marks.get(&c))
                    .flatten()
                {
                    let along = m.dir.map(|k| k.dot(d));
                    if m.owner == e
                        || (m.at - p).dot(d).abs() > STEP
                        || along.is_some_and(|a| a.abs() < 0.9)
                    {
                        continue;
                    }
                    let side = (m.at - p).dot(right(d));
                    let mut gap = side.abs() - mine - m.half;
                    if let Some(other) = edges.get(m.owner) {
                        let shares = [other.from(), other.to()]
                            .iter()
                            .any(|n| [edges[e].from(), edges[e].to()].contains(n));
                        if shares || along > Some(0.0) && joined.contains(&m.owner) {
                            continue;
                        }
                        let halved = [way, &ways[other.way]]
                            .iter()
                            .all(|w| w.class == RoadClass::Motorway && w.oneway);
                        if halved && along < Some(0.0) && side < 0.0 {
                            let least = halves.entry(m.owner).or_insert(f64::INFINITY);
                            *least = least.min(gap);
                            continue;
                        }
                        let near = squeezed(way, &ways[other.way], gap);
                        let near = near.filter(|_| along > Some(0.0));
                        gap = near.unwrap_or(gap);
                        // Two carriageways share the room by what each wants.
                        let theirs = wanted(&ways[other.way]);
                        let i = usize::from(side > 0.0);
                        let facing = theirs[if along > Some(0.0) { 1 - i } else { i }];
                        gap = if facing > 0.0 && gap > 0.0 {
                            let barrier = near.map_or(BARRIER, |_| 0.0);
                            (gap - barrier) * want[i] / (want[i] + facing)
                        } else {
                            gap - MARGIN * f64::from(gap > 0.0)
                        };
                    } else if gap > 0.0 {
                        gap -= MARGIN * f64::from(m.dir.is_none());
                    }
                    let least = room.entry(m.owner).or_insert([f64::INFINITY; 2]);
                    let i = usize::from(side > 0.0);
                    least[i] = least[i].min(gap);
                }
            }
            let mut widths = want;
            for gap in halves.into_values().filter(|&gap| gap > -PINCHED) {
                moved[e] = moved[e].max((MEDIAN - gap) / 2.0);
                widths[0] = widths[0].min((gap.max(MEDIAN) - BARRIER) / 2.0);
            }
            for r in room.values().filter(|r| r[0].min(r[1]) > STACKED) {
                widths[0] = widths[0].min(r[0]).max(0.0);
                widths[1] = widths[1].min(r[1] - moved[e]).max(0.0);
            }
            Some(widths)
        })
        .collect();
    for (layout, widths) in layouts.iter_mut().zip(widths) {
        let Some([left, right]) = widths.map(|w| w.map(|w| w as f32)) else {
            continue;
        };
        let slot = |width, forward| Slot {
            kind: None,
            width,
            forward,
        };
        // The left one runs backward, so it is never taken for the strip
        // between two directions.
        layout.0.insert(0, slot(left, false));
        layout.0.push(slot(right, true));
    }
    moved
}

/// The freeways and ramps reached from edge `e` over freeways and ramps
/// within `JOINED` meters of its ends.
fn joined(e: usize, edges: &[Edge], ways: &[Way], at: &HashMap<i64, Vec<usize>>) -> Vec<usize> {
    let mut found = vec![e];
    let mut nodes = vec![(edges[e].from(), 0.0), (edges[e].to(), 0.0)];
    while let Some((n, far)) = nodes.pop() {
        for &f in &at[&n] {
            if found.contains(&f) || !freeway(ways[edges[f].way].class) {
                continue;
            }
            found.push(f);
            let far = far + geom::length(&edges[f].points);
            if far < JOINED {
                nodes.extend([(edges[f].from(), far), (edges[f].to(), far)]);
            }
        }
    }
    found
}
