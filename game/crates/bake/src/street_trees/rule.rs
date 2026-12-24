//! Trees planted by rule, on ground nothing tells the trees of.

use std::f64::consts::TAU;

use glam::DVec2;
use pitstop_map::graph::{RoadClass, RoadGraph, SegId, Segment};
use pitstop_map::street::Walk;
use pitstop_map::tile::{inside, AreaKind, BuildingKind, Tile};

use super::cover::leafy;
use super::site::{cell, every, flat, stretch, Site, BEHIND, STRIP};
use super::sorts::{any, dice, key, roll, REDWOOD};
use super::CORNER;

/// How San José plants the sides of its blocks, by class of street: the share
/// that has trees, how far apart, m, they stand where none is missing, and the
/// share of those places that has one. On a planted side that comes to 5.2 to
/// 5.5 trees in 100 m, half of them within 9 to 11 m of the next.
fn habit(class: RoadClass) -> (f64, f64, f64) {
    match class {
        RoadClass::Arterial => (0.6, 8.5, 0.65),
        RoadClass::Collector => (0.7, 9.5, 0.65),
        _ => (0.8, 10.5, 0.7),
    }
}

/// The game stands utility poles in the strip every `SPAN` m from `POLE` m
/// on, and leaves out one with a tree at its foot, m.
const POLE: f64 = 9.0;
const SPAN: f64 = 38.0;

/// The point `s` m along a walk's line, the way out from its road, and how far
/// that way its curb, planting strip and paving end; `None` where it is cut.
fn along(walk: &Walk, mut s: f64) -> Option<(DVec2, DVec2, [f64; 3])> {
    for (k, w) in walk.stations.windows(2).enumerate() {
        let ((a, ra), (b, rb)) = (w[0], w[1]);
        let long = flat(b - a).length();
        if s <= long && long > 0.0 {
            let t = s / long;
            let [from, to] = [walk.across[k], walk.across[k + 1]];
            let across = std::array::from_fn(|i| from[i] + (to[i] - from[i]) * t);
            let place = (flat(a.lerp(b, t)), flat(ra.lerp(rb, t)) * walk.side);
            return walk.kept(k).then_some((place.0, place.1, across));
        }
        s -= long;
    }
    None
}

/// Names a street, whose blocks are all planted alike.
fn name(s: &Segment) -> u64 {
    let start = if s.name.is_empty() {
        s.way_id as u64
    } else {
        0
    };
    let add = |h: u64, b: u8| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
    s.name.bytes().fold(start ^ 0xcbf2_9ce4_8422_2325, add)
}

/// Rows in the planting strips, or behind the walks where they are paved to
/// the curb or the street keeps its trees there. Half of a street's trees are
/// of its first sort and a quarter of its second.
pub(super) fn streets(site: &mut Site, graph: &RoadGraph, walks: &[(SegId, Walk)]) {
    for (id, walk) in walks.iter().filter(|w| w.0 != CORNER) {
        let segment = &graph.segments[*id as usize];
        let (share, step, taken) = habit(segment.class);
        let street = name(segment);
        let sorts = [any(street ^ 1), any(street ^ 2)];
        // Three in ten of San José's street trees stand behind the walk.
        let behind = dice(street ^ 3) < 0.3;
        let (from, to) = stretch(graph, segment, walk);
        let middle = walk.stations[walk.stations.len() / 2];
        if roll(flat(middle.0 + middle.1 * walk.side), 1) >= share {
            continue;
        }
        let mut next = from;
        while next < to {
            let mut s = next;
            next += step;
            let from_pole = (s - POLE + SPAN / 2.0).rem_euclid(SPAN) - SPAN / 2.0;
            if from_pole.abs() < 2.0 {
                s += 2.0 - from_pole;
            }
            let Some((on, out, [curb, strip, back])) = along(walk, s) else {
                continue;
            };
            let p = if behind || strip - curb < STRIP {
                on + out * (back + BEHIND)
            } else {
                on + out * (curb + strip) / 2.0
            };
            let bare = matches!(
                site.ground(p),
                Some(AreaKind::Pitch | AreaKind::Water | AreaKind::Plaza)
            );
            if roll(p, 2) < taken && !bare && site.free(p, 1.5) {
                let sort = match roll(p, 3) {
                    r if r < 0.5 => sorts[0],
                    r if r < 0.75 => sorts[1],
                    _ => any(key(p, 4)),
                };
                // Those of a street were planted together.
                site.put(p, sort, (dice(street ^ 5) + roll(p, 6)) / 2.0);
            }
        }
    }
}

/// A car park's stalls as the game lines them, m: how wide one is, and from
/// the car park's longest side the first line between cars nose to nose and
/// how far apart those lines are.
const STALL: f64 = 2.75;
pub(super) const NOSES: f64 = 5.5;
pub(super) const ROWS: f64 = 18.3;
/// Every so many stalls a tree stands between the noses.
const STALLS: f64 = 6.0;

pub(super) fn car_parks(site: &mut Site, tile: &Tile) {
    for area in tile.areas.iter().filter(|a| a.kind == AreaKind::Parking) {
        let n = area.outline.len();
        let side = |k: usize| (area.outline[k], area.outline[(k + 1) % n]);
        let long = |k: &usize| side(*k).0.distance(side(*k).1);
        let longest = (0..n).max_by(|a, b| long(a).total_cmp(&long(b)));
        let Some((start, end)) = longest.map(side) else {
            continue;
        };
        let u = (end - start).normalize_or_zero();
        let v = u.perp();
        let reach = |d: DVec2| {
            let at = area.outline.iter().map(|&p| (p - start).dot(d));
            at.fold((0.0, 0.0), |(lo, hi): (f64, f64), x| (lo.min(x), hi.max(x)))
        };
        let ((left, right), (near, far)) = (reach(u), reach(v));
        let sort = any(key(start, 7));
        for row in (near / ROWS).floor() as i32..(far / ROWS).ceil() as i32 {
            let row = f64::from(row) * ROWS + if row < 0 { ROWS - NOSES } else { NOSES };
            let first = (left / STALL / STALLS).floor() as i32;
            for k in first..(right / STALL / STALLS).ceil() as i32 {
                let p = start + u * (f64::from(k) + 0.5) * STALLS * STALL + v * row;
                let own = inside(std::slice::from_ref(&area.outline), p);
                if own && roll(p, 2) < 0.8 && site.free(p, 2.5) {
                    // Hot ground keeps them small.
                    site.put(p, sort, 0.7 * roll(p, 6));
                }
            }
        }
    }
}

/// Clumps in parks and here and there on other lawns, and rows round playing
/// fields.
pub(super) fn parks(site: &mut Site, tile: &Tile) {
    const GRID: f64 = 9.0;
    const CLUMP: f64 = 40.0;
    let lawn = |a: Option<AreaKind>| matches!(a, Some(AreaKind::Park | AreaKind::Grass));
    for area in &tile.areas {
        let ring = &area.outline;
        let thick = match area.kind {
            AreaKind::Park => 0.35,
            AreaKind::Grass => 0.15,
            AreaKind::Pitch => {
                let round: Vec<DVec2> = ring.iter().chain(ring.first()).copied().collect();
                for w in round.windows(2) {
                    let out = (w[1] - w[0]).normalize_or_zero().perp() * 5.0;
                    for p in every(w, GRID).into_iter().flat_map(|p| [p + out, p - out]) {
                        let open = site.ground(p).is_none_or(|a| lawn(Some(a)));
                        if open && roll(p, 2) < 0.5 && site.free(p, 3.0) {
                            site.put(p, any(key(ring[0], 7)), roll(p, 6));
                        }
                    }
                }
                continue;
            }
            _ => continue,
        };
        let lo = ring.iter().fold(DVec2::INFINITY, |a, &p| a.min(p));
        let hi = ring.iter().fold(DVec2::NEG_INFINITY, |a, &p| a.max(p));
        let ((x0, y0), (x1, y1)) = (cell(lo, GRID), cell(hi, GRID));
        for (x, y) in (x0..=x1).flat_map(|x| (y0..=y1).map(move |y| (x, y))) {
            let at = DVec2::new(f64::from(x), f64::from(y)) * GRID;
            let p = at + DVec2::new(roll(at, 8), roll(at, 9)) * GRID;
            let clump = roll((p / CLUMP).floor() * CLUMP, 10);
            let share = thick * leafy(site.cover.at(p)) * if clump < 0.4 { 2.0 } else { 0.4 };
            let own = roll(p, 2) < share && inside(std::slice::from_ref(ring), p);
            if own && lawn(site.ground(p)) && site.free(p, 3.0) {
                site.put(p, any(key(p, 4)), roll(p, 6));
            }
        }
    }
}

/// Front and back yards: a tree or so by each building people have a garden
/// round, by how leafy its land is.
pub(super) fn gardens(site: &mut Site, tile: &Tile) {
    use BuildingKind::{Apartments, Civic, House, Other, Unknown};
    let garden = [Apartments, Civic, House, Other, Unknown];
    for b in tile.buildings.iter().filter(|b| garden.contains(&b.kind)) {
        let ring = &b.footprint;
        let middle = ring.iter().sum::<DVec2>() / ring.len() as f64;
        let wide = ring.iter().map(|p| p.distance(middle)).fold(0.0, f64::max);
        let count = 1.2 * leafy(site.cover.at(middle)) + roll(middle, 11);
        for n in 0..count as u64 {
            // Where it lands on a neighbour or a walk, another place is tried.
            let mut tries = (0..6).map(|t| {
                let k = key(middle, 20 + 10 * n + t);
                let far = 0.7 * wide + 2.5 + 8.0 * dice(k ^ 1);
                middle + DVec2::from_angle(TAU * dice(k)) * far
            });
            let open = |p: &DVec2| {
                site.ground(*p).is_none_or(|a| a == AreaKind::Grass) && site.free(*p, 2.5)
            };
            if let Some(p) = tries.find(open) {
                let tall = roll(p, 3) < 0.1;
                site.put(p, if tall { &REDWOOD } else { any(key(p, 4)) }, roll(p, 6));
            }
        }
    }
}
