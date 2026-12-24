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
/// A road tagged with more lanes than this has a slip of the key.
const MOST: usize = 12;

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

    /// The width of the drive lanes alone.
    pub fn drive_width(&self) -> f64 {
        let drive = self.0.iter().filter(|s| s.kind == Some(LaneKind::Drive));
        drive.map(|s| f64::from(s.width)).sum()
    }

    /// Where lanes line up when their count changes along a road, in meters
    /// right of its middle: the line between the two directions, or on a
    /// one-way road the left edge of its drive lanes.
    pub fn anchor(&self, oneway: bool) -> f64 {
        let mut x = -f64::from(self.width()) / 2.0;
        for s in &self.0 {
            let drive = s.kind == Some(LaneKind::Drive);
            // The middle strip runs forward; a bus lane on the far side does not.
            if !oneway && s.kind.is_none() && s.forward {
                return x + f64::from(s.width) / 2.0;
            }
            if drive && (oneway || s.forward) {
                return x;
            }
            x += f64::from(s.width);
        }
        0.0
    }

    /// The middle of all the drive lanes, meters right of the road's.
    pub fn middle(&self, oneway: bool) -> f64 {
        let lanes = self.drive(oneway);
        let ends = [lanes.first(), lanes.last()].map(|l| l.map_or(0.0, |l| l.0));
        self.anchor(oneway) + (ends[0] + ends[1]) / 2.0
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

fn count(way: &Way, key: &str) -> Option<usize> {
    way.tag(key)?.trim().parse().ok()
}

/// The lanes a road is tagged with where no road has so many.
pub fn refused(way: &Way) -> Option<usize> {
    count(way, "lanes").filter(|&n| n > MOST)
}

/// Drive lanes forward and back from the tags, if they say.
pub fn tagged(way: &Way) -> Option<(usize, usize, usize)> {
    let num = |k: &str| count(way, k).filter(|&n| n <= MOST);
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
    // A side's parking tags win; untagged sides take what the width leaves,
    // the right-hand curb first.
    let tagged = [parking_tag(way, true), parking_tag(way, false)];
    let mut spare = parking.saturating_sub(tagged.iter().filter(|t| **t == Some(true)).count());
    let [park_right, park_left] = tagged.map(|t| {
        parks
            && t.unwrap_or_else(|| {
                let take = spare > 0;
                spare = spare.saturating_sub(1);
                take
            })
    });
    let mut slots = Vec::new();
    if park_left {
        slots.push(slot(park, PARKING, way.oneway));
    }
    slots.extend((0..b).map(|_| slot(drive, w, false)));
    if middle > 0 {
        slots.push(slot(None, middle as f32 * w, true));
    }
    slots.extend((0..f).map(|_| slot(drive, w, true)));
    if park_right {
        slots.push(slot(park, PARKING, true));
    }
    // Bus lanes count among the tagged lanes but carry no cars.
    let drives: Vec<usize> = (0..slots.len())
        .filter(|&i| slots[i].kind == drive)
        .collect();
    for i in bus_lanes(way, b, f) {
        slots[drives[i]].kind = None;
    }
    Layout(slots)
}

/// What a side's parking tags say: `Some(true)` for a parking lane in the
/// roadway, `Some(false)` for none, `None` when untagged. `right` looks along
/// the direction of travel, the way's points.
fn parking_tag(way: &Way, right: bool) -> Option<bool> {
    // Tags look along the way as drawn, which a reversed one-way runs against.
    let side = if right != way.reversed {
        "right"
    } else {
        "left"
    };
    let keys = [
        format!("parking:{side}"),
        "parking:both".into(),
        format!("parking:lane:{side}"),
        "parking:lane:both".into(),
    ];
    match keys.iter().find_map(|k| way.tag(k))? {
        "lane" | "parallel" | "diagonal" | "perpendicular" | "half_on_kerb" | "on_kerb"
        | "marked" | "yes" => Some(true),
        "no" | "separate" | "street_side" | "no_parking" | "no_stopping" | "no_standing"
        | "fire_lane" => Some(false),
        _ => None,
    }
}

/// Which of a road's drive lanes, counted from the left curb, are for buses:
/// on a one-way road from a per-lane list, else a count or a bus lane tag
/// taking the right curb; on a two-way road the outer lane of a side with a
/// bus lane. Every direction keeps one lane for cars. `back` and `fwd` are
/// the drive lanes each way.
fn bus_lanes(way: &Way, back: usize, fwd: usize) -> Vec<usize> {
    let lane = |k: &str| way.tag(k) == Some("lane");
    if way.oneway {
        let n = back + fwd;
        let listed = ["bus:lanes", "psv:lanes"].iter().find_map(|k| {
            let v: Vec<&str> = way.tag(k)?.split('|').collect();
            (v.len() == n).then(|| (0..n).filter(|&i| v[i] == "designated").collect())
        });
        let count = ["lanes:bus", "lanes:psv"]
            .iter()
            .find_map(|k| way.tag(k)?.trim().parse::<usize>().ok())
            .or_else(|| {
                ["busway", "busway:right", "busway:both"]
                    .iter()
                    .any(|k| lane(k))
                    .then_some(1)
            });
        let mut bus: Vec<usize> =
            listed.unwrap_or_else(|| (n - count.unwrap_or(0).min(n)..n).collect());
        // The lane nearest the left curb stays for cars.
        if !bus.is_empty() && bus.len() >= n {
            bus.remove(0);
        }
        bus
    } else {
        let both = lane("busway") || lane("busway:both");
        let mut bus = Vec::new();
        // Looking along the way: its left side runs backward, its right forward.
        if (both
            || lane(if way.reversed {
                "busway:right"
            } else {
                "busway:left"
            }))
            && back > 1
        {
            bus.push(0);
        }
        if (both
            || lane(if way.reversed {
                "busway:left"
            } else {
                "busway:right"
            }))
            && fwd > 1
        {
            bus.push(back + fwd - 1);
        }
        bus
    }
}

/// Street trees stand behind the curb, at least this far.
const CLEAR: f64 = 0.5;
/// A track's middle stands this far from the nearest lane: half a
/// light-rail car and a margin.
pub const RAIL_CLEAR: f64 = 1.7;
/// Trees closer than this to a road's middle stand on an island or median in it.
pub const ISLAND: f64 = 1.5;
/// A road with trees on one side only moves at most this far from them.
const MOVE: f64 = 3.0;
/// Lanes squeezed between tree rows get no narrower than this.
const NARROWEST: f32 = 2.9;

/// City street trees and rail tracks by grid cell: what curbs stand back
/// from. A track point carries the track's direction.
pub struct Trees(HashMap<(i32, i32), Vec<(DVec2, Option<DVec2>)>>);

impl Trees {
    pub fn new(trees: &[DVec2], rails: &[Vec<DVec2>]) -> Self {
        let mut cells: HashMap<(i32, i32), Vec<(DVec2, Option<DVec2>)>> = HashMap::new();
        let tracks = rails.iter().flat_map(|r| r.windows(2)).flat_map(|w| {
            let d = (w[1] - w[0]).normalize_or_zero();
            geom::resample(w, 2.0)
                .into_iter()
                .map(move |p| (p, Some(d)))
        });
        for (p, d) in trees.iter().map(|&t| (t, None)).chain(tracks) {
            cells.entry(cell(p)).or_default().push((p, d));
        }
        Trees(cells)
    }

    /// The trees, and the tracks running alongside, within `reach` of a road
    /// along `points` and away from its ends, where they belong to the cross
    /// streets: how far from the road's middle, whether on its right, and
    /// whether a track.
    fn near(&self, points: &[DVec2], reach: f64) -> Vec<(f64, bool, bool)> {
        let len = geom::length(points);
        let mut out = Vec::new();
        let mut seen = std::collections::HashSet::new();
        for p in geom::resample(points, CELL / 2.0) {
            let (cx, cy) = cell(p);
            for dx in -1..=1 {
                for dy in -1..=1 {
                    if !seen.insert((cx + dx, cy + dy)) {
                        continue;
                    }
                    for &(t, track) in self.0.get(&(cx + dx, cy + dy)).into_iter().flatten() {
                        let (along, dist) = geom::project(points, t);
                        if dist > reach || along < 8.0 || along > len - 8.0 {
                            continue;
                        }
                        let (q, d) = geom::at(points, along);
                        if track.is_some_and(|k| k.dot(d).abs() < 0.9) {
                            continue;
                        }
                        let right = (t - q).dot(geom::right(d)) > 0.0;
                        out.push((dist, right, track.is_some()));
                    }
                }
            }
        }
        out
    }

    /// How far the curbs can lie left and right of a road along `points`
    /// that is `half` wide each way: where a row of trees or a track stands
    /// in or just beside it, before the row, and whether a track set it.
    /// What stands within `middle` of the middle is on an island or median
    /// the lanes go around, so it does not count.
    pub fn room(&self, points: &[DVec2], half: f64, middle: f64) -> [Option<(f64, bool)>; 2] {
        let mut sides: [Vec<(f64, bool)>; 2] = [Vec::new(), Vec::new()];
        for (dist, right, track) in self.near(points, half + 2.0) {
            if dist >= middle {
                let clear = if track { RAIL_CLEAR } else { CLEAR };
                sides[usize::from(right)].push((dist - clear, track));
            }
        }
        sides.map(|mut v| {
            v.sort_by(|a, b| a.0.total_cmp(&b.0));
            // The nearer of two rows on a side, but not one odd tree.
            let near = *v.get(v.len() / 4)?;
            (v.len() >= 2).then_some(near)
        })
    }

    /// How wide a median a row of trees down the middle of a two-way road
    /// along `points` needs, if one stands there: about one tree every 30 m.
    pub fn median(&self, points: &[DVec2]) -> Option<f64> {
        let mut d: Vec<f64> = self
            .near(points, ISLAND)
            .into_iter()
            .filter(|m| !m.2)
            .map(|m| m.0)
            .collect();
        if d.len() < 3 || (d.len() as f64) < geom::length(points) / 30.0 {
            return None;
        }
        d.sort_by(f64::total_cmp);
        Some((2.0 * (d[d.len() * 3 / 4] + CLEAR + 0.25)).clamp(1.5, 5.0))
    }
}

impl Layout {
    /// The layout with a median at least `width` wide between its two
    /// directions; one-way roads have none.
    pub fn with_median(&self, width: f64, oneway: bool) -> Layout {
        let mut slots = self.0.clone();
        let at = slots.iter().position(|s| s.forward);
        let (false, Some(at)) = (oneway, at) else {
            return self.clone();
        };
        let width = width as f32;
        match slots[at].kind {
            None => slots[at].width = slots[at].width.max(width),
            Some(_) => slots.insert(
                at,
                Slot {
                    kind: None,
                    width,
                    forward: true,
                },
            ),
        }
        Layout(slots)
    }

    /// The layout narrowed to fit between curbs `left` and `right` meters
    /// from the middle, where known: it moves away from a curb on one side
    /// only, up to `MOVE`, then parking on a squeezed side goes, then lanes
    /// narrow; and how far right to move the road to sit between them. A
    /// curb a track sets holds, and a road too wide for both curbs spills
    /// over the other one, since trees can move and tracks cannot.
    pub fn fit(&self, left: Option<(f64, bool)>, right: Option<(f64, bool)>) -> (Layout, f64) {
        let hard = [left, right].map(|s| s.is_some_and(|s| s.1));
        let (left, right) = (left.map(|s| s.0), right.map(|s| s.0));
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
            match hard {
                [true, false] => w / 2.0 - l,
                [false, true] => r - w / 2.0,
                _ => (r - l) / 2.0,
            }
        } else {
            0.0f64.clamp(w / 2.0 - l, r - w / 2.0)
        };
        (Layout(slots), shift)
    }
}

/// Takes away the parking that lies on another road's pavement, as between
/// the halves of a divided street or beside a ramp that has just left. `lines`
/// run down the middle of the pavement, so each moves over by half of what goes
/// and the lanes left stay where they are. `trims` is what intersections take
/// off the ends, and `levels` tells roads apart that pass over one another.
pub fn clear_parking(
    layouts: &mut [Layout],
    lines: &mut [Vec<DVec2>],
    trims: &[[f64; 2]],
    levels: &[i32],
) {
    /// Meters between the places looked at.
    const EVERY: f64 = 3.0;
    /// What stands at the curb takes this much more, m.
    const CURB: f64 = 0.6;
    let half = |l: &Layout| f64::from(l.width()) / 2.0;
    let inside = |s: usize, u: f64, len: f64| u > trims[s][0] && u < len - trims[s][1];
    // The middle of each road's pavement.
    let mut paved: HashMap<(i32, i32), Vec<(usize, DVec2)>> = HashMap::new();
    let lens: Vec<f64> = lines.iter().map(|l| geom::length(l)).collect();
    for (s, line) in lines.iter().enumerate() {
        for k in 0..=(lens[s] / EVERY) as usize {
            let u = k as f64 * EVERY;
            if inside(s, u, lens[s]) {
                let p = geom::at(line, u).0;
                paved.entry(cell(p)).or_default().push((s, p));
            }
        }
    }
    let taken = |s: usize, p: DVec2| {
        let (cx, cy) = cell(p);
        let near = (-1..=1).flat_map(|x| (-1..=1).map(move |y| (cx + x, cy + y)));
        near.filter_map(|c| paved.get(&c)).flatten().any(|&(o, q)| {
            // Between two of the places looked at the middle is a little nearer.
            o != s && levels[o] == levels[s] && q.distance(p) < half(&layouts[o]).hypot(EVERY / 2.0)
        })
    };
    let mut gone = Vec::new();
    for (s, line) in lines.iter().enumerate() {
        let slots = &layouts[s].0;
        for (at, side) in [(0, -1.0), (slots.len().saturating_sub(1), 1.0)] {
            if slots
                .get(at)
                .is_none_or(|l| l.kind != Some(LaneKind::Parking))
            {
                continue;
            }
            let curb = side * (half(&layouts[s]) + CURB);
            let on_it = (0..=(lens[s] / EVERY) as usize).filter(|&k| {
                let u = k as f64 * EVERY;
                let (p, d) = geom::at(line, u);
                inside(s, u, lens[s]) && taken(s, p + geom::right(d) * curb)
            });
            // Once may be the corner of an intersection.
            if on_it.count() > 1 {
                gone.push((s, at, side));
            }
        }
    }
    // The right one first, so the left one keeps its place.
    for &(s, at, side) in gone.iter().rev() {
        let slot = layouts[s].0.remove(at);
        lines[s] = geom::offset(&lines[s], -side * f64::from(slot.width) / 2.0);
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

    fn osm(pairs: &[(&str, &str)]) -> crate::sources::OsmWay {
        crate::sources::OsmWay {
            id: 1,
            nodes: vec![1, 2],
            tags: pairs
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
        }
    }

    fn way(osm: &crate::sources::OsmWay) -> Way<'_> {
        Way {
            osm,
            class: RoadClass::Collector,
            oneway: osm.tags.get("oneway").is_some_and(|v| v == "yes"),
            reversed: false,
            nodes: osm.nodes.clone(),
            level: 0,
        }
    }

    #[test]
    fn a_lane_count_no_road_has_is_not_taken() {
        let counts = ["3", "30"].map(|n| tagged(&way(&osm(&[("oneway", "yes"), ("lanes", n)]))));
        assert_eq!(counts, [Some((3, 0, 0)), None]);
        assert_eq!(refused(&way(&osm(&[("lanes", "30")]))), Some(30));
    }

    /// Each slot left to right: D drive, P parking, _ unused.
    fn slots(l: &Layout) -> String {
        l.0.iter()
            .map(|s| match s.kind {
                Some(LaneKind::Drive) => 'D',
                Some(LaneKind::Parking) => 'P',
                Some(LaneKind::Bike) => 'B',
                None => '_',
            })
            .collect()
    }

    #[test]
    fn bus_lanes_carry_no_cars() {
        let mall = [
            ("highway", "residential"),
            ("oneway", "yes"),
            ("lanes", "2"),
        ];
        let tagged = |extra: (&str, &str)| {
            let mut t = mall.to_vec();
            t.push(extra);
            slots(&layout(&way(&osm(&t)), None))
        };
        assert_eq!(tagged(("busway", "lane")), "D_");
        assert_eq!(tagged(("lanes:bus", "1")), "D_");
        assert_eq!(tagged(("bus:lanes", "designated|")), "_D");
        // A road is never all bus lanes.
        assert_eq!(tagged(("lanes:bus", "2")), "D_");
        let two_way = osm(&[
            ("highway", "tertiary"),
            ("lanes", "4"),
            ("busway:right", "lane"),
        ]);
        assert_eq!(slots(&layout(&way(&two_way), None)), "DDD_");
    }

    #[test]
    fn parking_tags_win_over_the_width() {
        let base = [("highway", "tertiary"), ("oneway", "yes"), ("lanes", "2")];
        let with = |extra: &[(&str, &str)], width| {
            let mut t = base.to_vec();
            t.extend_from_slice(extra);
            slots(&layout(&way(&osm(&t)), width))
        };
        // Room for parking both sides, which the width alone fills.
        assert_eq!(with(&[], Some(12.0)), "PDDP");
        assert_eq!(with(&[("parking:both", "no")], Some(12.0)), "DD");
        assert_eq!(with(&[("parking:right", "no")], Some(12.0)), "PDD");
        // A tagged lane even where the width leaves no room.
        assert_eq!(with(&[("parking:left", "lane")], Some(6.6)), "PDD");
        assert_eq!(with(&[("parking:lane:both", "parallel")], None), "PDDP");
    }

    fn row(z: f64, step: f64) -> Vec<DVec2> {
        (0..30)
            .map(|i| DVec2::new(-150.0 + f64::from(i) * step, z))
            .collect()
    }

    #[test]
    fn a_row_down_the_middle_is_a_median() {
        let line = [DVec2::new(-150.0, 0.0), DVec2::new(150.0, 0.0)];
        let mut middle = row(0.4, 10.0);
        middle.extend(row(-0.3, 10.0));
        assert!(Trees::new(&middle, &[])
            .median(&line)
            .is_some_and(|w| (1.5..=5.0).contains(&w)));
        // Rows at both curbs of a narrow street are not a median.
        let mut curbs = row(2.2, 10.0);
        curbs.extend(row(-2.2, 10.0));
        assert_eq!(Trees::new(&curbs, &[]).median(&line), None);
        // A few stray trees are not a row.
        assert_eq!(Trees::new(&row(0.2, 100.0)[..3], &[]).median(&line), None);

        let two_way = osm(&[("highway", "tertiary"), ("lanes", "2")]);
        let with = layout(&way(&two_way), None).with_median(3.0, false);
        assert_eq!(slots(&with), "D_D");
        assert!(with.anchor(false).abs() < 1e-6);
    }

    #[test]
    fn a_track_holds_its_curb() {
        // A one-way road whose OpenStreetMap line runs 3 m from a light-rail
        // track on its left, with trees 3.5 m to its right: too narrow for
        // two lanes, so the road keeps clear of the track.
        let line = [DVec2::new(-150.0, 0.0), DVec2::new(150.0, 0.0)];
        let track = vec![DVec2::new(-200.0, -3.0), DVec2::new(200.0, -3.0)];
        let trees = Trees::new(&row(3.5, 10.0), &[track]);
        let road = osm(&[("highway", "tertiary"), ("oneway", "yes"), ("lanes", "2")]);
        let layout = layout(&way(&road), None);
        let [left, right] = trees.room(&line, f64::from(layout.width()) / 2.0, ISLAND);
        assert_eq!(left.map(|l| l.1), Some(true));
        assert_eq!(right.map(|r| r.1), Some(false));
        let (fitted, shift) = layout.fit(left, right);
        let left_edge = shift - f64::from(fitted.width()) / 2.0;
        assert!((left_edge + (3.0 - RAIL_CLEAR)).abs() < 1e-9, "{left_edge}");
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
