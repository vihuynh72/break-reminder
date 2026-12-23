//! The lane-level road graph, built from the map sources.
//!
//! Written by hand rather than with `osm2streets`: that crate builds, but
//! only from git, cannot use the city's curb widths, and its intersection
//! shapes overlapped at downtown's complex junctions.

mod apart;
mod bridges;
mod clear;
mod clusters;
mod connections;
mod controls;
mod geom;
mod heights;
mod intersections;
mod joints;
mod lanes;
mod shoulders;
mod timing;
mod topology;
mod ways;

#[cfg(test)]
mod check;
#[cfg(test)]
mod drive;
#[cfg(test)]
mod svg;
#[cfg(test)]
mod tests;

use std::collections::HashMap;

use glam::{DVec2, DVec3};
use pitstop_map::graph::{
    path_length, Control, Lane, LaneKind, Node, RoadClass, RoadGraph, SegId, Segment,
};

use crate::Raw;
pub use bridges::BridgeStats;
pub use clear::{Driven, Roadway};
pub use heights::breaches;
pub use shoulders::freeway;
use ways::Way;

/// Points along roads are at most this far apart, so heights follow the terrain.
const STEP: f64 = 10.0;
/// Lanes added or dropped along a road open or close over this, where the
/// road is long enough.
const TAPER: f64 = 20.0;
/// What a taper leaves of a lane at least, for a car to wait on.
const KEEP: f64 = 6.0;
/// Meters each way road heights are averaged over, so roads follow the ground
/// without its bumps.
const SMOOTHING: f64 = 20.0;
/// The most a street's grade may change per meter, so crests and dips stay
/// gentle at its speed.
const GRADE_CHANGE: f64 = 0.002;

/// What later steps need to know about where the graph came from.
pub(crate) struct Context<'a> {
    pub ways: HashMap<i64, &'a Way<'a>>,
    /// The OpenStreetMap nodes of each graph node, or a clip id at the map
    /// edge: one, or the members of a merged node.
    pub node_keys: Vec<Vec<i64>>,
    pub node_of: HashMap<i64, u32>,
    /// The way at the `from` end and at the `to` end of each segment.
    pub end_ways: Vec<[i64; 2]>,
    /// Where each OpenStreetMap node on a road lies: segment and meters from `from`.
    pub along: HashMap<i64, Vec<(SegId, f64)>>,
    /// Untrimmed segment lengths.
    pub lengths: Vec<f64>,
    /// Which nodes are joints of freeways and ramps, and how they line up.
    pub joints: Vec<Option<joints::Joint>>,
}

/// The road graph alone.
pub fn build_graph(raw: &Raw) -> RoadGraph {
    build(raw).0
}

/// The road graph, and what grading the bridges found.
pub fn build(raw: &Raw) -> (RoadGraph, BridgeStats) {
    let ways = ways::select(&raw.osm);
    for (way, lanes) in ways.iter().filter_map(|w| Some((w, lanes::refused(w)?))) {
        let name = ways::name(way.tags());
        println!(
            "way {} {name}: not {lanes} lanes, as it is tagged",
            way.osm.id
        );
    }
    let dem = &raw.dem;
    let lo = dem.origin - DVec2::splat(dem.spacing / 2.0);
    let hi = lo + DVec2::new(dem.cols as f64, dem.rows as f64) * dem.spacing;
    let mut edges = topology::edges(&raw.osm, &ways, lo, hi);
    let city = lanes::CityIndex::new(&raw.streets);
    // Street trees and rail tracks stand behind the curbs: the road fits
    // between their rows, around a median where trees line its middle.
    let rails: Vec<Vec<DVec2>> = crate::cover::cover(&raw.cover)
        .1
        .into_iter()
        .map(|r| r.path)
        .collect();
    let trees = lanes::Trees::new(&raw.trees.iter().map(|t| t.pos).collect::<Vec<_>>(), &rails);
    let (mut all_layouts, mut sideways): (Vec<lanes::Layout>, Vec<Option<f64>>) = edges
        .iter()
        .map(|e| {
            let way = &ways[e.way];
            let width = city.width(&e.points, &ways::name(way.tags()), way.oneway);
            let mut layout = lanes::layout(way, width);
            let median = trees.median(&e.points).filter(|_| !way.oneway);
            if let Some(w) = median {
                layout = layout.with_median(w, way.oneway);
            }
            let half = f64::from(layout.width()) / 2.0;
            let middle = median.map_or(lanes::ISLAND, |w| w / 2.0);
            let [left, right] = trees.room(&e.points, half, middle);
            let (layout, shift) = layout.fit(left, right);
            (layout, (left.is_some() || right.is_some()).then_some(shift))
        })
        .unzip();
    let buildings: Vec<&[DVec2]> = raw
        .buildings
        .iter()
        .filter_map(|b| b.rings.first().map(|r| &r[..]))
        .collect();
    let apart = shoulders::add(&mut all_layouts, &edges, &ways, &rails, &buildings);
    bridges::lengthen(&mut edges, &ways, &all_layouts);
    let joints = joints::lay(&mut edges, &mut all_layouts, &mut sideways, &apart, &ways);
    let merged = clusters::merge(
        &edges,
        &all_layouts
            .iter()
            .map(|l| f64::from(l.width()) / 2.0)
            .collect::<Vec<_>>(),
        &joints.at,
    );

    let mut graph = RoadGraph::default();
    let mut ctx = Context {
        ways: ways.iter().map(|w| (w.osm.id, w)).collect(),
        node_keys: Vec::new(),
        node_of: HashMap::new(),
        end_ways: Vec::new(),
        along: HashMap::new(),
        lengths: Vec::new(),
        joints: Vec::new(),
    };
    let mut lines = Vec::new();
    let mut layouts = Vec::new();
    let mut moved = Vec::new();
    for &e in &merged.keep {
        let edge = &edges[e];
        let [from, to] = [
            (edge.from(), edge.points[0]),
            (edge.to(), *edge.points.last().unwrap()),
        ]
        .map(|(key, p)| {
            let key = merged.alias.get(&key).copied().unwrap_or(key);
            let p = merged.pos.get(&key).copied().unwrap_or(p);
            *ctx.node_of.entry(key).or_insert_with(|| {
                graph.nodes.push(Node {
                    pos: DVec3::new(p.x, geom::height(dem, p), p.y),
                    control: if topology::is_clip(key) {
                        Control::Closure
                    } else {
                        Control::None
                    },
                    outline: Vec::new(),
                    segments: Vec::new(),
                });
                ctx.node_keys.push(vec![key]);
                ctx.joints.push(joints.at.get(&key).copied());
                (graph.nodes.len() - 1) as u32
            })
        });
        let way = &ways[edge.way];
        let name = ways::name(way.tags());
        let street = city.find(&edge.points, &name).map(|s| s.0);
        let layout = all_layouts[e].clone();
        let speed = ways::maxspeed(way.tags())
            .or(street.and_then(|s| s.speed_limit).map(|v| v as f32))
            .unwrap_or_else(|| ways::default_speed(way.class));
        let id = graph.segments.len() as SegId;
        let mut s = 0.0;
        for (i, &key) in edge.osm.iter().enumerate() {
            if i > 0 {
                s += edge.points[i - 1].distance(edge.points[i]);
            }
            ctx.along.entry(key).or_default().push((id, s));
        }
        graph.nodes[from as usize].segments.push(id);
        graph.nodes[to as usize].segments.push(id);
        graph.segments.push(Segment {
            from,
            to,
            name,
            class: way.class,
            speed_limit: speed,
            oneway: way.oneway,
            centerline: Vec::new(),
            width: layout.width(),
            lanes_fwd: Vec::new(),
            lanes_back: Vec::new(),
            bridge: way.level > 0,
            way_id: way.osm.id,
            route: way.tag("ref").unwrap_or_default().into(),
            exit: way.exit(&raw.osm),
            toward: way.list("destination:ref"),
            places: way.places(),
        });
        ctx.end_ways.push(edge.end_ways);
        ctx.lengths.push(geom::length(&edge.points));
        let line = geom::resample(&edge.points, STEP);
        let shift = sideways[e].unwrap_or(0.0);
        lines.push(match &joints.lines[e] {
            Some(laid) => laid.clone(),
            None if shift.abs() > 1e-3 => geom::offset(&line, shift),
            None => line,
        });
        layouts.push(layout);
        moved.push(sideways[e]);
    }
    // Signs and turn rules on any member of a merged node, or on the road
    // dropped inside it, belong to the merged node.
    for (&key, root) in &merged.alias {
        if let Some(&n) = ctx.node_of.get(root) {
            if ctx.node_of.insert(key, n).is_none() {
                ctx.node_keys[n as usize].push(key);
            }
        }
    }

    // A road's lanes line up along it: where only two pieces meet, and
    // straight on through a junction; where they change between two pieces,
    // the node is long enough to taper over.
    let mut next = vec![Vec::new(); graph.segments.len()];
    let mut taper = vec![0.0; graph.nodes.len()];
    let mut pairs = Vec::new();
    for (n, node) in graph.nodes.iter().enumerate() {
        let ends = ends_at(&graph.segments, n as u32, &node.segments);
        if ctx.joints[n].is_some() {
            // Laid in line already.
            if let [(a, _), (b, _)] = ends[..] {
                let drive = [a, b].map(|s| layouts[s as usize].drive_width());
                let whole = [a, b].map(|s| f64::from(layouts[s as usize].width()));
                taper[n] = joints::taper(graph.segments[a as usize].class, drive, whole);
            }
            continue;
        }
        let leave = |(s, at_to): (u32, bool)| {
            let l = &lines[s as usize];
            let d = if at_to {
                l[l.len() - 2] - l[l.len() - 1]
            } else {
                l[1] - l[0]
            };
            d.normalize_or_zero()
        };
        for (i, &(a, a_to)) in ends.iter().enumerate() {
            for &(b, b_to) in &ends[i + 1..] {
                let (sa, sb) = (&graph.segments[a as usize], &graph.segments[b as usize]);
                // Running the same way when one arrives where the other leaves.
                let same = a_to != b_to;
                let on = ends.len() == 2
                    || !sa.name.is_empty()
                        && sa.name == sb.name
                        && leave((a, a_to)).dot(leave((b, b_to))) < -0.87;
                if a != b
                    && on
                    && node.control != Control::Closure
                    && sa.oneway == sb.oneway
                    && (same || !sa.oneway)
                {
                    next[a as usize].push((b as usize, same));
                    next[b as usize].push((a as usize, same));
                }
            }
        }
        let [(a, a_to), (b, b_to)] = ends[..] else {
            continue;
        };
        let same = a_to != b_to;
        if !next[a as usize].contains(&(b as usize, same)) {
            continue;
        }
        let drive = |s: u32, flip: bool| {
            let mut v: Vec<(i32, bool)> = layouts[s as usize]
                .drive(graph.segments[s as usize].oneway)
                .into_iter()
                .map(|(x, f)| if flip { (-x, !f) } else { (x, f) })
                .map(|(x, f)| ((x * 10.0).round() as i32, f))
                .collect();
            v.sort_unstable();
            v
        };
        if drive(a, false) != drive(b, !same) {
            taper[n] = TAPER;
        }
        pairs.push((n, a as usize, b as usize, same));
    }
    let oneway: Vec<bool> = graph.segments.iter().map(|s| s.oneway).collect();
    let lens: Vec<f64> = lines.iter().map(|l| geom::length(l)).collect();
    let shifts = lanes::shifts(&layouts, &moved, &oneway, &lens, &next);
    for (line, &shift) in lines.iter_mut().zip(&shifts) {
        if shift.abs() > 1e-3 {
            *line = geom::offset(line, shift);
        }
    }
    let levels: Vec<i32> = (graph.segments.iter())
        .map(|s| ctx.ways[&s.way_id].level)
        .collect();
    // The halves of a divided street lie side by side: each gives way by half
    // where the left edges of their lanes would cross.
    let half = |s: usize| oneway[s] && !freeway(graph.segments[s].class);
    let edges: Vec<Vec<DVec2>> = (lines.iter().enumerate())
        .map(|(s, line)| match half(s) {
            true => geom::offset(line, layouts[s].anchor(true)),
            false => Vec::new(),
        })
        .collect();
    let on: Vec<(usize, usize)> = (0..next.len())
        .flat_map(|a| next[a].iter().map(move |&(b, _)| (a, b)))
        .filter(|&(a, b)| half(a) && graph.segments[a].to == graph.segments[b].from)
        .collect();
    let moves = apart::moves(&edges, &on, false, |a, b, along, x| {
        let wide = layouts[a].drive_width() + layouts[b].drive_width();
        let name = &graph.segments[a].name;
        // The two sides of one road may close at an angle and lie wholly across
        // each other; another road that far over lies on the right of this one.
        let one = !name.is_empty() && *name == graph.segments[b].name;
        let (least, most) = if one {
            (0.7, wide + 0.5)
        } else {
            (0.9, wide / 2.0)
        };
        if along < -least && levels[a] == levels[b] && x > 0.0 && x < most {
            x / 2.0
        } else {
            0.0
        }
    });
    for (line, by) in lines.iter_mut().zip(&moves) {
        line.iter_mut().zip(by).for_each(|(p, by)| *p += *by);
    }
    // A smaller road keeps off the lanes of a bigger street it runs along, and
    // a slip road parts from them sooner than the map draws it.
    let rank = |s: usize| match graph.segments[s].class {
        RoadClass::Motorway => None,
        RoadClass::Arterial => Some(3),
        RoadClass::Collector => Some(2),
        RoadClass::Residential | RoadClass::Service => Some(1),
        RoadClass::Ramp => Some(0),
    };
    let middles: Vec<Vec<DVec2>> = (lines.iter().zip(&layouts).zip(&oneway))
        .map(|((line, layout), &oneway)| geom::offset(line, layout.middle(oneway)))
        .collect();
    let moves = apart::moves(&middles, &[], true, |a, b, along, x| {
        let wide = (layouts[a].drive_width() + layouts[b].drive_width()) / 2.0;
        // Left of one side of a divided street lies the other.
        let median = oneway[b] && x * along > 0.0;
        let smaller = rank(a).is_some() && rank(a) < rank(b) && !median;
        // Where it starts on its middle there is no telling yet to which side.
        let beside = x.abs() > 1.5 && x.abs() < wide;
        if smaller && levels[a] == levels[b] && along.abs() > 0.9 && beside {
            (x.abs() - wide) * x.signum()
        } else {
            0.0
        }
    });
    for (line, by) in lines.iter_mut().zip(&moves) {
        line.iter_mut().zip(by).for_each(|(p, by)| *p += *by);
    }
    // Lanes also taper where trees moved one piece of a road from the next.
    let anchor = |s: usize| layouts[s].anchor(oneway[s]) + moved[s].unwrap_or(0.0) + shifts[s];
    for (n, a, b, same) in pairs {
        let b_here = if same { anchor(b) } else { -anchor(b) };
        if (anchor(a) - b_here).abs() > 0.3 {
            taper[n] = TAPER;
        }
    }

    // Cut each road end back to its intersection, and again once the parking
    // that has no room between them is gone.
    let mut trims = vec![[0.0f64; 2]; graph.segments.len()];
    for n in 0..graph.nodes.len() {
        cut(&mut graph, &ctx, &lines, &mut trims, n, &[]);
    }
    lanes::clear_parking(&mut layouts, &mut lines, &trims, &levels);
    for (segment, layout) in graph.segments.iter_mut().zip(&layouts) {
        segment.width = layout.width();
    }
    for n in 0..graph.nodes.len() {
        cut(&mut graph, &ctx, &lines, &mut trims, n, &[]);
    }
    // Where lanes change, both pieces give up to the taper between them,
    // each keeping room for a car beyond what its other end took. A bridge
    // gives only what the road it leads onto has no room for.
    for n in (0..graph.nodes.len()).filter(|&n| taper[n] > 0.0) {
        let ends = ends_at(&graph.segments, n as u32, &graph.nodes[n].segments);
        let room = |(s, at_to): (u32, bool)| {
            let s = s as usize;
            (lens[s] - trims[s][usize::from(!at_to)] - KEEP).max(0.5)
        };
        let (ra, rb) = (room(ends[0]), room(ends[1]));
        let bridge = |(s, _): (u32, bool)| graph.segments[s as usize].bridge;
        let half = match (bridge(ends[0]), bridge(ends[1])) {
            (true, false) => 0.0,
            (false, true) => taper[n],
            _ => taper[n] / 2.0,
        };
        let a = ra.min(half.max(taper[n] - rb));
        let b = rb.min((taper[n] - half).max(taper[n] - a));
        cut(&mut graph, &ctx, &lines, &mut trims, n, &[a, b]);
    }

    // Heights along each trimmed centerline: the smoothed ground, then the
    // grades of bridges, freeways and the roads that lead up to them.
    let (mut centers, mut heights, mut lengths) = (Vec::new(), Vec::new(), Vec::new());
    for (s, line) in lines.iter().enumerate() {
        let len = geom::length(line);
        let center = geom::cut(line, trims[s][0], len - trims[s][1]);
        heights.push(geom::smooth_heights(dem, &center, SMOOTHING));
        centers.push(center);
        lengths.push(len);
    }
    // Roads meeting at a node all end at the mean of their ends, eased in
    // over their last `SMOOTHING` meters, so intersections are not tilted.
    // Bridge ends count only where no other road meets them: their smoothed
    // height is the ground under the deck, and the deck is graded later.
    // Nodes joined by a road shorter than the smoothing are one junction with
    // one height, or that short road would take the whole difference.
    fn root(group: &mut [usize], mut n: usize) -> usize {
        while group[n] != n {
            group[n] = group[group[n]];
            n = group[n];
        }
        n
    }
    let mut group: Vec<usize> = (0..graph.nodes.len()).collect();
    for (s, segment) in graph.segments.iter().enumerate() {
        if !segment.bridge && lengths[s] < SMOOTHING {
            let a = root(&mut group, segment.from as usize);
            let b = root(&mut group, segment.to as usize);
            group[a] = b;
        }
    }
    let group: Vec<usize> = (0..group.len()).map(|n| root(&mut group, n)).collect();
    let mut meet = vec![[(0.0, 0.0); 2]; graph.nodes.len()];
    for (segment, h) in graph.segments.iter().zip(&heights) {
        if let (Some(&a), Some(&b)) = (h.first(), h.last()) {
            for (n, y) in [(segment.from, a), (segment.to, b)] {
                let m = &mut meet[group[n as usize]][usize::from(segment.bridge)];
                *m = (m.0 + y, m.1 + 1.0);
            }
        }
    }
    let target = |n: u32| {
        let [ground, bridge] = meet[group[n as usize]];
        let (sum, count) = if ground.1 > 0.0 { ground } else { bridge };
        sum / count
    };
    for (s, segment) in graph.segments.iter().enumerate() {
        let (h, center) = (&mut heights[s], &centers[s]);
        if h.len() < 2 {
            continue;
        }
        let (start, end) = (
            target(segment.from) - h[0],
            target(segment.to) - h[h.len() - 1],
        );
        let mut u = vec![0.0];
        for w in center.windows(2) {
            u.push(u[u.len() - 1] + w[0].distance(w[1]));
        }
        let length = u[u.len() - 1];
        let ease = SMOOTHING.min(length).max(1e-9);
        for (y, &u) in h.iter_mut().zip(&u) {
            *y += start * (1.0 - u / ease).max(0.0) + end * (1.0 - (length - u) / ease).max(0.0);
        }
        geom::limit_grade_change(center, h, GRADE_CHANGE);
    }
    let laid: HashMap<usize, SegId> = (merged.keep.iter())
        .enumerate()
        .map(|(s, &e)| (e, s as SegId))
        .collect();
    let mut through = vec![None; graph.nodes.len()];
    for (key, main) in &joints.main {
        if let (Some(&n), [Some(&a), Some(&b)]) = (ctx.node_of.get(key), main.map(|e| laid.get(&e)))
        {
            through[n as usize] = Some([a, b]);
        }
    }
    let plan = heights::Plan {
        dem,
        lines: &lines,
        trims: &trims,
        centers: &centers,
        levels: &levels,
        through: &through,
    };
    let stats = heights::grade(&mut graph, &plan, &mut heights);

    for (s, layout) in layouts.iter().enumerate() {
        let (center, heights) = (&centers[s], &heights[s]);
        let lift = |p: &[DVec2]| -> Vec<DVec3> {
            p.iter()
                .zip(heights)
                .map(|(q, &y)| DVec3::new(q.x, y, q.y))
                .collect()
        };
        let mut left = -f64::from(layout.width()) / 2.0;
        let (mut fwd, mut back) = (Vec::new(), Vec::new());
        for slot in &layout.0 {
            let mid = left + f64::from(slot.width) / 2.0;
            left += f64::from(slot.width);
            let Some(kind) = slot.kind else { continue };
            let mut path = lift(&geom::offset(center, mid));
            if !slot.forward {
                path.reverse();
            }
            let lane = Lane {
                segment: s as SegId,
                forward: slot.forward,
                index: 0,
                kind,
                width: slot.width,
                length: path_length(&path),
                path,
                outgoing: Vec::new(),
            };
            if slot.forward {
                fwd.push(lane)
            } else {
                back.insert(0, lane)
            }
        }
        let segment = &mut graph.segments[s];
        segment.centerline = lift(center);
        for (lanes, ids) in [
            (fwd, &mut segment.lanes_fwd),
            (back, &mut segment.lanes_back),
        ] {
            let mut lanes = lanes;
            // Drive lanes first, nearest the middle of the road first.
            lanes.sort_by_key(|l| l.kind != LaneKind::Drive);
            for (i, mut lane) in lanes.into_iter().enumerate() {
                lane.index = i as u8;
                ids.push(graph.lanes.len() as u32);
                graph.lanes.push(lane);
            }
        }
    }

    controls::stop_lines(&mut graph, &ctx, &raw.osm);
    connections::connect(&mut graph, &ctx, &raw.osm);
    controls::assign(&mut graph, &ctx, &raw.osm);
    (graph, stats)
}

/// Cuts the road ends at node `n` back to its outline, each at least
/// `least` meters where it is long enough, and sets the outline.
fn cut(
    graph: &mut RoadGraph,
    ctx: &Context,
    lines: &[Vec<DVec2>],
    trims: &mut [[f64; 2]],
    n: usize,
    least: &[f64],
) {
    let node = &graph.nodes[n];
    let ends = ends_at(&graph.segments, n as u32, &node.segments);
    let reversed: Vec<Vec<DVec2>> = ends
        .iter()
        .map(|&(s, at_to)| {
            if at_to {
                lines[s as usize].iter().rev().copied().collect()
            } else {
                lines[s as usize].clone()
            }
        })
        .collect();
    let half = |s: SegId| f64::from(graph.segments[s as usize].width) / 2.0;
    let (cut, outline) = if ctx.joints[n].is_some() {
        let roads: Vec<joints::End> = ends
            .iter()
            .zip(&reversed)
            .map(|(&(s, at_to), line)| joints::End {
                line,
                half: half(s),
                into: at_to,
            })
            .collect();
        joints::shape(&roads, least)
    } else {
        let arms: Vec<intersections::Arm> = ends
            .iter()
            .zip(&reversed)
            .map(|(&(s, _), line)| intersections::Arm {
                line,
                half_width: half(s),
            })
            .collect();
        let (cut, outline) = intersections::shape(&arms, least);
        // Off a deck's pavement there is no ground for a turn to cut across.
        let deck = ends.len() > 2 && ends.iter().any(|&(s, _)| graph.segments[s as usize].bridge);
        (
            cut,
            if deck {
                pitstop_map::ground::hull(outline)
            } else {
                outline
            },
        )
    };
    for (&(s, at_to), t) in ends.iter().zip(cut) {
        trims[s as usize][usize::from(at_to)] = t;
    }
    if node.control != Control::Closure {
        graph.nodes[n].outline = outline;
    }
}

/// The segment ends at node `n`: each segment, and whether it is its `to` end.
/// A segment that loops back to the same node shows up once per end.
pub(crate) fn ends_at(segments: &[Segment], n: u32, ids: &[SegId]) -> Vec<(SegId, bool)> {
    let mut ends = Vec::new();
    let mut seen = Vec::new();
    for &s in ids {
        if seen.contains(&s) {
            continue;
        }
        seen.push(s);
        let seg = &segments[s as usize];
        if seg.from == n {
            ends.push((s, false));
        }
        if seg.to == n {
            ends.push((s, true));
        }
    }
    ends
}
