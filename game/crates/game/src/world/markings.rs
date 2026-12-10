//! Pavement markings in US practice: yellow between opposing directions,
//! white between lanes going the same way, white stop lines and crosswalks.

use super::shape::{band, length};
use super::{roads, Geometry};
use bevy::prelude::*;
use pitstop_map::graph::{Control, LaneId, LaneKind, RoadGraph, SegId, Segment};

const LIFT: f64 = roads::LIFT + 0.01;
const LINE: f64 = 0.12;
/// Lane lines: 10 ft dashes with 30 ft gaps.
const DASH: f64 = 3.0;
const GAP: f64 = 9.0;
const STOP_LINE: f64 = 0.5;
/// Crosswalk bars run along the road, from 1 m to 4 m past the stop line.
const CROSSWALK: (f64, f64) = (1.0, 4.0);
const BAR: f64 = 0.6;

pub fn build(geometry: &mut Geometry, graph: &RoadGraph, segments: &[SegId]) {
    let white = Color::srgb(0.92, 0.92, 0.9);
    let yellow = Color::srgb(0.95, 0.7, 0.12);
    for &id in segments {
        let segment = &graph.segments[id as usize];
        let line = &segment.centerline;
        let len = length(line);
        let width = |ids: &[LaneId]| {
            ids.iter()
                .map(|&l| f64::from(graph.lanes[l as usize].width))
                .sum::<f64>()
        };
        let two_way = !segment.lanes_fwd.is_empty() && !segment.lanes_back.is_empty();

        if two_way {
            for side in [-1.0, 1.0] {
                band(geometry, line, 0.0, len, side * LINE, LINE, LIFT, yellow);
            }
        }
        for (offset, dashed) in lane_lines(graph, segment, two_way, width(&segment.lanes_fwd)) {
            let (on, period) = if dashed {
                (DASH, DASH + GAP)
            } else {
                (len, len)
            };
            let mut s = 0.0;
            while s < len {
                band(
                    geometry,
                    line,
                    s,
                    (s + on).min(len),
                    offset,
                    LINE,
                    LIFT,
                    white,
                );
                s += period;
            }
        }

        for (node, at_end) in [(segment.to, true), (segment.from, false)] {
            if !matches!(
                graph.nodes[node as usize].control,
                Control::Stop | Control::AllWayStop | Control::Signal(_)
            ) {
                continue;
            }
            // Stop line across the lanes arriving here, at their end.
            let (near, far) = match (two_way, at_end) {
                (true, true) => (LINE * 2.0, width(&segment.lanes_fwd)),
                (true, false) => (-width(&segment.lanes_back), -LINE * 2.0),
                (false, true) => (
                    -f64::from(segment.width) / 2.0,
                    f64::from(segment.width) / 2.0,
                ),
                (false, false) => (0.0, 0.0),
            };
            let (s0, s1) = if at_end {
                (len - STOP_LINE, len)
            } else {
                (0.0, STOP_LINE)
            };
            if far > near {
                band(
                    geometry,
                    line,
                    s0,
                    s1,
                    (near + far) / 2.0,
                    far - near,
                    LIFT,
                    white,
                );
            }

            // A continental crosswalk just past it, curb to curb.
            let (c0, c1) = if at_end {
                (len + CROSSWALK.0, len + CROSSWALK.1)
            } else {
                (-CROSSWALK.1, -CROSSWALK.0)
            };
            let bars = (f64::from(segment.width) / (2.0 * BAR)).floor();
            for k in 0..bars as i32 {
                let offset = (f64::from(k) - (bars - 1.0) / 2.0) * 2.0 * BAR;
                band(geometry, line, c0, c1, offset, BAR, LIFT, white);
            }
        }
    }
}

/// White lines between lanes going the same way, as (offset right of the
/// centerline, dashed). Dashed between two driving lanes, solid otherwise.
fn lane_lines(
    graph: &RoadGraph,
    segment: &Segment,
    two_way: bool,
    fwd_width: f64,
) -> Vec<(f64, bool)> {
    let mut lines = Vec::new();
    for (lanes, side) in [(&segment.lanes_fwd, 1.0), (&segment.lanes_back, -1.0)] {
        // A one-way road's lanes run across it from its left edge.
        let mut offset = if two_way { 0.0 } else { -fwd_width / 2.0 };
        for pair in lanes.windows(2) {
            let (a, b) = (
                &graph.lanes[pair[0] as usize],
                &graph.lanes[pair[1] as usize],
            );
            offset += f64::from(a.width);
            lines.push((
                side * offset,
                a.kind == LaneKind::Drive && b.kind == LaneKind::Drive,
            ));
        }
    }
    lines
}
