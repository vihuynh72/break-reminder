//! How many lanes a road has and how wide they are: from the tags, else from
//! the city's curb-to-curb width, else from the road class.

use std::collections::HashMap;

use glam::DVec2;
use pitstop_map::graph::{LaneKind, RoadClass};

use super::geom;
use super::ways::Way;
use crate::sources::Street;

pub const LANE: f32 = 3.3;
pub const MOTORWAY_LANE: f32 = 3.6;
pub const PARKING: f32 = 2.4;

/// One strip across the road.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Slot {
    /// `None` for space no lane uses, such as a shared turn lane.
    pub kind: Option<LaneKind>,
    pub width: f32,
    pub forward: bool,
}

/// The road across, from the left curb to the right curb looking forward.
#[derive(Debug, Clone, PartialEq)]
pub struct Layout(pub Vec<Slot>);

impl Layout {
    pub fn width(&self) -> f32 {
        self.0.iter().map(|s| s.width).sum()
    }

    /// Where lanes line up when their count changes along a road, in meters
    /// right of its middle: the line between the two directions, or on a
    /// one-way road the left edge of its drive lanes.
    pub fn anchor(&self, oneway: bool) -> f64 {
        let mut x = -f64::from(self.width()) / 2.0;
        for s in &self.0 {
            let drive = s.kind == Some(LaneKind::Drive);
            if !oneway && s.kind.is_none() {
                return x + f64::from(s.width) / 2.0;
            }
            if drive && (oneway || s.forward) {
                return x;
            }
            x += f64::from(s.width);
        }
        0.0
    }

    /// The middle of each drive lane, meters right of the anchor, and
    /// whether it runs forward.
    pub fn drive(&self, oneway: bool) -> Vec<(f64, bool)> {
        let mut x = -f64::from(self.width()) / 2.0 - self.anchor(oneway);
        let mut out = Vec::new();
        for s in &self.0 {
            if s.kind == Some(LaneKind::Drive) {
                out.push((x + f64::from(s.width) / 2.0, s.forward));
            }
            x += f64::from(s.width);
        }
        out
    }
}

/// How much further to move each segment sideways, past the `moved` meters
/// it already was to fit between street trees (`None` where none told), so
/// its lanes line up with the next piece of the same road. `next` lists,
/// for each segment, the pieces it runs on into and whether they run the
/// same way. Each run of pieces lines up on the anchor most of its length
/// already has, counting only pieces the trees placed if there are any,
/// which stay where they are.
pub fn shifts(
    layouts: &[Layout],
    moved: &[Option<f64>],
    oneway: &[bool],
    lens: &[f64],
    next: &[Vec<(usize, bool)>],
) -> Vec<f64> {
    let mut shift = vec![0.0; layouts.len()];
    let mut seen = vec![false; layouts.len()];
    for start in 0..layouts.len() {
        if seen[start] || next[start].is_empty() {
            continue;
        }
        seen[start] = true;
        // Each piece and +1 or -1 as it runs with or against the first.
        let mut run = vec![(start, 1.0)];
        let mut i = 0;
        while i < run.len() {
            let (s, sign) = run[i];
            for &(t, same) in &next[s] {
                if !seen[t] {
                    seen[t] = true;
                    run.push((t, if same { sign } else { -sign }));
                }
            }
            i += 1;
        }
        let anchor = |s: usize| layouts[s].anchor(oneway[s]) + moved[s].unwrap_or(0.0);
        let mut by: Vec<(f64, f64)> = run
            .iter()
            .map(|&(s, sign)| {
                let trust = if moved[s].is_some() { 1e3 } else { 1.0 };
                (sign * anchor(s), lens[s] * trust)
            })
            .collect();
        by.sort_by(|a, b| a.0.total_cmp(&b.0));
        let half = by.iter().map(|b| b.1).sum::<f64>() / 2.0;
        let mut sum = 0.0;
        let median = by
            .iter()
            .find(|b| {
                sum += b.1;
                sum >= half
            })
            .map_or(0.0, |b| b.0);
        // Pieces the trees placed stay put.
        for &(s, sign) in run.iter().filter(|r| moved[r.0].is_none()) {
            shift[s] = sign * median - anchor(s);
        }
    }
    shift
}

fn lane_width(class: RoadClass) -> f32 {
    if class == RoadClass::Motorway {
        MOTORWAY_LANE
    } else {
        LANE
    }
}

/// Drive lanes forward and back from the tags, if they say.
pub fn tagged(way: &Way) -> Option<(usize, usize, usize)> {
    let num = |k: &str| way.tag(k).and_then(|v| v.trim().parse::<usize>().ok());
    let both = num("lanes:both_ways").unwrap_or(0);
    let (f, b) = (num("lanes:forward"), num("lanes:backward"));
    let (f, b) = if way.reversed { (b, f) } else { (f, b) };
    if way.oneway {
        return num("lanes").or(f).map(|n| (n.max(1), 0, 0));
    }
    match (f, b, num("lanes")) {
        (Some(f), Some(b), _) => Some((f.max(1), b.max(1), both)),
        (Some(f), None, Some(n)) if n > f + both => Some((f, n - f - both, both)),
        (None, Some(b), Some(n)) if n > b + both => Some((n - b - both, b, both)),
        (_, _, Some(n)) => {
            let n = n.saturating_sub(both).max(2);
            Some((n - n / 2, n / 2, both))
        }
        _ => None,
    }
}

/// Meters of curb-to-curb width per lane and meters not used by lanes, by
/// class and one-way, fitted to the tagged roads downtown. The widths
/// overlap a lot between lane counts, so this matches the tags on only
/// about half of them; tags win wherever they exist.
fn fit(class: RoadClass, oneway: bool) -> (f32, f32) {
    match (class, oneway) {
        (RoadClass::Motorway, _) => (3.6, 6.0),
        (RoadClass::Arterial, true) => (5.0, 1.0),
        (RoadClass::Arterial, false) => (3.3, 8.5),
        (RoadClass::Collector, true) => (6.5, 0.5),
        (RoadClass::Collector, false) => (3.5, 10.0),
        (RoadClass::Ramp, _) => (6.0, 10.0),
        (RoadClass::Residential | RoadClass::Service, true) => (5.2, 8.5),
        (RoadClass::Residential | RoadClass::Service, false) => (6.0, 3.0),
    }
}

/// Drive lanes forward and back for a curb-to-curb `width`, parking lanes
/// (per side on two-way roads), and whether a shared turn lane runs down the
/// middle, which an odd count on a two-way road means.
pub fn from_width(width: f32, class: RoadClass, oneway: bool) -> (usize, usize, usize, bool) {
    let (step, unused) = fit(class, oneway);
    let min = if oneway { 1 } else { 2 };
    let max = if oneway {
        max_per_dir(class)
    } else {
        2 * max_per_dir(class) + 1
    };
    let n = (((width - unused) / step).round().max(0.0) as usize).clamp(min, max);
    let lane = lane_width(class);
    let parks = !matches!(class, RoadClass::Motorway | RoadClass::Ramp);
    let room = width - n as f32 * lane;
    if oneway {
        let parking = if parks {
            ((room / PARKING) as usize).min(2)
        } else {
            0
        };
        (n, 0, parking, false)
    } else {
        let parking = usize::from(parks && room >= 2.0 * PARKING);
        (n / 2, n / 2, parking, n % 2 == 1)
    }
}

fn max_per_dir(class: RoadClass) -> usize {
    match class {
        RoadClass::Motorway => 6,
        RoadClass::Arterial => 4,
        RoadClass::Collector | RoadClass::Ramp => 2,
        RoadClass::Residential | RoadClass::Service => 1,
    }
}

/// Drive lanes forward and back when nothing else says.
pub fn defaults(class: RoadClass, oneway: bool) -> (usize, usize) {
    let n = match class {
        RoadClass::Motorway => 3,
        RoadClass::Arterial => 2,
        _ => 1,
    };
    if oneway {
        (n, 0)
    } else {
        (n, n)
    }
}

/// The lanes of an edge of `way`, given the curb-to-curb width the city
/// gives for it, if any.
pub fn layout(way: &Way, city_width: Option<f32>) -> Layout {
    let w = lane_width(way.class);
    let parks = !matches!(way.class, RoadClass::Motorway | RoadClass::Ramp);
    let (f, b, middle, parking) = match (tagged(way), city_width) {
        (Some((f, b, both)), cw) => {
            let left = cw.unwrap_or(0.0) - (f + b + both) as f32 * w;
            let parking = if parks {
                ((left / PARKING) as usize).min(2)
            } else {
                0
            };
            (f, b, both, parking)
        }
        (None, Some(cw)) => {
            let (f, b, p, middle) = from_width(cw, way.class, way.oneway);
            (
                f,
                b,
                usize::from(middle),
                if way.oneway { p } else { p * 2 },
            )
        }
        (None, None) => {
            let (f, b) = defaults(way.class, way.oneway);
            (f, b, 0, 0)
        }
    };
    let slot = |kind, width, forward| Slot {
        kind,
        width,
        forward,
    };
    let (drive, park) = (Some(LaneKind::Drive), Some(LaneKind::Parking));
    // Parking takes the right-hand curb first, then the left one.
    let mut slots = Vec::new();
    if parking == 2 {
        slots.push(slot(park, PARKING, way.oneway));
    }
    slots.extend((0..b).map(|_| slot(drive, w, false)));
    if middle > 0 {
        slots.push(slot(None, middle as f32 * w, true));
    }
    slots.extend((0..f).map(|_| slot(drive, w, true)));
    if parking >= 1 {
        slots.push(slot(park, PARKING, true));
    }
    Layout(slots)
}

/// Street trees stand behind the curb, at least this far.
const CLEAR: f64 = 0.5;
/// Trees closer than this to a road's middle stand on an island in it.
const ISLAND: f64 = 1.5;
/// A road with trees on one side only moves at most this far from them.
const MOVE: f64 = 3.0;
/// Lanes squeezed between tree rows get no narrower than this.
const NARROWEST: f32 = 2.9;

/// City street trees by grid cell.
pub struct Trees(HashMap<(i32, i32), Vec<DVec2>>);

impl Trees {
    pub fn new(trees: &[DVec2]) -> Self {
        let mut cells: HashMap<(i32, i32), Vec<DVec2>> = HashMap::new();
        for &t in trees {
            cells.entry(cell(t)).or_default().push(t);
        }
        Trees(cells)
    }

    /// How far the curbs can lie left and right of a road along `points`
    /// that is `half` wide each way: where a row of trees stands in or just
    /// beside it, before the row. Trees near the ends belong to the cross
    /// streets, and a row near the middle stands on an island the lanes go
    /// around, so neither counts.
    pub fn room(&self, points: &[DVec2], half: f64) -> [Option<f64>; 2] {
        let len = geom::length(points);
        let mut sides: [Vec<f64>; 2] = [Vec::new(), Vec::new()];
        let mut seen = std::collections::HashSet::new();
        for p in geom::resample(points, CELL / 2.0) {
            let (cx, cy) = cell(p);
            for dx in -1..=1 {
                for dy in -1..=1 {
                    if !seen.insert((cx + dx, cy + dy)) {
                        continue;
                    }
                    for &t in self.0.get(&(cx + dx, cy + dy)).into_iter().flatten() {
                        let (along, dist) = geom::project(points, t);
                        if dist > half + 2.0 || along < 8.0 || along > len - 8.0 {
                            continue;
                        }
                        let (q, d) = geom::at(points, along);
                        let right = (t - q).dot(geom::right(d)) > 0.0;
                        sides[usize::from(right)].push(dist);
                    }
                }
            }
        }
        sides.map(|mut v| {
            v.sort_by(f64::total_cmp);
            // The nearer of two rows on a side, but not one odd tree.
            let near = *v.get(v.len() / 4)?;
            (v.len() >= 2 && near > ISLAND).then_some(near - CLEAR)
        })
    }
}

impl Layout {
    /// The layout narrowed to fit between curbs `left` and `right` meters
    /// from the middle, where known: it moves away from a curb on one side
    /// only, up to `MOVE`, then parking on a squeezed side goes, then lanes
    /// narrow; and how far right to move the road to sit between them.
    pub fn fit(&self, left: Option<f64>, right: Option<f64>) -> (Layout, f64) {
        let half = f64::from(self.width()) / 2.0;
        let away = |near: f64| (2.0 * half - near).min(half + MOVE);
        let (l, r) = match (left, right) {
            (Some(l), Some(r)) => (l, r),
            (Some(l), None) => (l, away(l)),
            (None, Some(r)) => (away(r), r),
            (None, None) => return (self.clone(), 0.0),
        };
        let mut slots = self.0.clone();
        let parked = |s: &Slot| s.kind == Some(LaneKind::Parking);
        let width = |s: &[Slot]| f64::from(s.iter().map(|s| s.width).sum::<f32>());
        while width(&slots) > l + r {
            // The left curb is the tighter one when it has less room.
            let tight_left = left.is_some() && (right.is_none() || l <= r);
            let at = if tight_left { 0 } else { slots.len() - 1 };
            let other = slots.len() - 1 - at;
            if parked(&slots[at]) {
                slots.remove(at);
            } else if parked(&slots[other]) {
                slots.remove(other);
            } else {
                break;
            }
        }
        let over = width(&slots) - (l + r);
        let drive: Vec<usize> = (0..slots.len())
            .filter(|&i| slots[i].kind == Some(LaneKind::Drive))
            .collect();
        if over > 0.0 && !drive.is_empty() {
            for &i in &drive {
                let w = &mut slots[i].width;
                *w = (*w - over as f32 / drive.len() as f32).max(NARROWEST.min(*w));
            }
        }
        let w = width(&slots);
        let shift = if w > l + r - 1e-6 {
            (r - l) / 2.0
        } else {
            0.0f64.clamp(w / 2.0 - l, r - w / 2.0)
        };
        (Layout(slots), shift)
    }
}

/// City street segments by grid cell, for matching them to edges.
pub struct CityIndex<'a> {
    streets: &'a [Street],
    cells: HashMap<(i32, i32), Vec<usize>>,
}

const CELL: f64 = 50.0;

fn cell(p: DVec2) -> (i32, i32) {
    ((p.x / CELL).floor() as i32, (p.y / CELL).floor() as i32)
}

impl<'a> CityIndex<'a> {
    pub fn new(streets: &'a [Street]) -> Self {
        let mut cells: HashMap<(i32, i32), Vec<usize>> = HashMap::new();
        for (i, s) in streets.iter().enumerate() {
            for path in &s.paths {
                for p in geom::resample(path, CELL / 2.0) {
                    let list = cells.entry(cell(p)).or_default();
                    if list.last() != Some(&i) {
                        list.push(i);
                    }
                }
            }
        }
        CityIndex { streets, cells }
    }

    /// The curb-to-curb width the city gives for a road along `points`.
    pub fn width(&self, points: &[DVec2], name: &str, oneway: bool) -> Option<f32> {
        let (street, dist) = self.find(points, name)?;
        // A one-way road well off the city's centerline is one half of a
        // divided road, and the city's width covers both halves.
        let w = street.width? as f32;
        Some(if oneway && dist > 4.0 { w / 2.0 } else { w })
    }

    /// The city segment that runs along `points` near their middle: parallel,
    /// within 15 m, and named alike when both have a name; and how far off it is.
    pub fn find(&self, points: &[DVec2], name: &str) -> Option<(&'a Street, f64)> {
        let (mid, dir) = geom::at(points, geom::length(points) / 2.0);
        let (cx, cy) = cell(mid);
        let name = normalize(name);
        let mut best: Option<(f64, &Street)> = None;
        for dx in -1..=1 {
            for dy in -1..=1 {
                for &i in self.cells.get(&(cx + dx, cy + dy)).into_iter().flatten() {
                    let s = &self.streets[i];
                    for path in &s.paths {
                        let (along, dist) = geom::project(path, mid);
                        let (_, d) = geom::at(path, along);
                        if dist > 15.0 || d.dot(dir).abs() < 0.9 {
                            continue;
                        }
                        let named = !name.is_empty() && !s.name.is_empty();
                        if named && normalize(&s.name) != name {
                            continue;
                        }
                        if best.is_none_or(|b| dist < b.0) {
                            best = Some((dist, s));
                        }
                    }
                }
            }
        }
        best.map(|b| (b.1, b.0))
    }
}

/// Street names in one spelling: "South 1st Street" and "S 1st St" agree.
pub fn normalize(name: &str) -> String {
    name.to_lowercase()
        .split_whitespace()
        .map(|w| match w.trim_matches('.') {
            "north" => "n",
            "south" => "s",
            "east" => "e",
            "west" => "w",
            "street" => "st",
            "avenue" => "ave",
            "boulevard" => "blvd",
            "road" => "rd",
            "drive" => "dr",
            "lane" => "ln",
            "court" => "ct",
            "place" => "pl",
            "parkway" => "pkwy",
            "expressway" => "expy",
            "highway" => "hwy",
            "circle" => "cir",
            "terrace" => "ter",
            "square" => "sq",
            other => other,
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_compare_across_spellings() {
        assert_eq!(normalize("South 1st Street"), normalize("S 1st St"));
        assert_ne!(normalize("North 1st Street"), normalize("S 1st St"));
    }

    #[test]
    fn width_gives_lanes_and_parking() {
        // A 40 ft residential street: one lane each way and parking both sides.
        assert_eq!(
            from_width(12.2, RoadClass::Residential, false),
            (1, 1, 1, false)
        );
        // A 68 ft arterial: two lanes each way and parking both sides.
        assert_eq!(
            from_width(20.7, RoadClass::Arterial, false),
            (2, 2, 1, false)
        );
        // A 60 ft arterial: one lane each way and a shared turn lane.
        assert_eq!(
            from_width(18.3, RoadClass::Arterial, false),
            (1, 1, 1, true)
        );
    }
}
