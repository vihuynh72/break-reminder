//! The land of a pack wider than one box: what lies near the freeways and what
//! they ring, and the towns there. The boxes kept in full keep every road and
//! all that stands there. Elsewhere the bigger roads run everywhere, small streets only near
//! the freeways and in the middle of a town, and only what stands beside a road
//! or is high or big is kept.

use std::collections::{BTreeSet, HashMap, HashSet};

use glam::DVec2;
use pitstop_core::geo::{to_latlon, to_local};
use pitstop_map::pack::SKYLINE;
use pitstop_map::tile::{tile_of, TILE_SIZE};

use crate::sources::{Building, Osm, OsmNode, OsmShape, OsmWay, Tags, DEM_SPACING};
use crate::tiles::outline;
use crate::{Bbox, Raw};

/// Tiles as `(tz, tx)`, so they come row by row from the north-west.
pub type TileSet = BTreeSet<(i32, i32)>;

/// Land this near a freeway is in the area, m.
const LAND: f64 = 1000.0;
/// Where the main streets of the towns outside the full box meet, latitude and
/// longitude, and how near that everything is in the area, m.
const TOWNS: [(f64, f64); 8] = [
    (37.3493, -121.9429), // Santa Clara
    (37.3760, -122.0304), // Sunnyvale
    (37.3883, -122.0823), // Mountain View
    (37.3229, -122.0323), // Cupertino
    (37.2871, -121.9436), // Campbell
    (37.2638, -122.0230), // Saratoga
    (37.2225, -121.9839), // Los Gatos
    (37.4283, -121.9065), // Milpitas
];
const TOWN: f64 = 700.0;
/// Small streets this near a freeway are in it, with every street they reach
/// without crossing a bigger road, so none ends in the middle of the map, m.
const STREETS: f64 = 400.0;
/// What stands this near a road is in it, m.
const BESIDE: f64 = 100.0;
/// A building this big is in it wherever it stands, m2.
const BIG: f64 = 1500.0;
/// Ground cover this wide each way is in it wherever it lies, m.
const WIDE: f64 = 100.0;
/// Roads are closed this far inside the last tiles, so there is land past the
/// closure, m.
const EDGE: f64 = 40.0;
/// Ids for the points where roads are closed, below any the road graph makes
/// for its own.
const CLOSED: i64 = -(1 << 40);

/// A box in local meters: its north-west and south-east corners.
fn corners(b: &Bbox) -> [DVec2; 2] {
    [to_local(b.n, b.w), to_local(b.s, b.e)]
}

pub fn contains(b: &Bbox, p: DVec2) -> bool {
    let [lo, hi] = corners(b);
    (p.cmpge(lo) & p.cmple(hi)).all()
}

fn tiles_from(lo: DVec2, hi: DVec2) -> impl Iterator<Item = (i32, i32)> {
    let ((x0, z0), (x1, z1)) = (tile_of(lo.x, lo.y), tile_of(hi.x, hi.y));
    (z0..=z1).flat_map(move |tz| (x0..=x1).map(move |tx| (tz, tx)))
}

/// Every tile the box touches.
pub fn whole(b: &Bbox) -> TileSet {
    let [lo, hi] = corners(b);
    tiles_from(lo, hi).collect()
}

/// Whether a box touches any of `tiles` or their edge.
pub fn touches(tiles: &TileSet, b: &Bbox) -> bool {
    let [lo, hi] = corners(b);
    tiles_from(lo - EDGE, hi + EDGE).any(|t| tiles.contains(&t))
}

/// `b` with its north-west corner moved by less than a sample, so that its
/// elevation samples lie in the grid of those of `to`.
pub fn aligned(b: &Bbox, to: &Bbox) -> Bbox {
    let [from, _] = corners(to);
    let samples = ((corners(b)[0] - from) / DEM_SPACING).round();
    let (n, w) = to_latlon(from + samples * DEM_SPACING);
    Bbox { n, w, ..*b }
}

/// The tiles wholly inside `b` that lie near a freeway, and those they ring.
pub fn ring(freeways: &[Vec<DVec2>], b: &Bbox) -> TileSet {
    let [lo, hi] = corners(b);
    let inner = |v: DVec2| (v / TILE_SIZE).ceil() * TILE_SIZE;
    // One tile more each way, for the outside to go round.
    let (first, last) = (inner(lo) - TILE_SIZE, -inner(-hi));
    let mut near = TileSet::new();
    for p in freeways.iter().flat_map(|line| along(line, LAND / 10.0)) {
        for (tz, tx) in tiles_from(p - LAND, p + LAND) {
            let corner = DVec2::new(f64::from(tx), f64::from(tz)) * TILE_SIZE;
            let inside = corner.cmpge(first + TILE_SIZE).all() && corner.cmplt(last).all();
            if inside && p.clamp(corner, corner + TILE_SIZE).distance(p) <= LAND {
                near.insert((tz, tx));
            }
        }
    }
    let all: TileSet = tiles_from(first, last).collect();
    let mut open: Vec<(i32, i32)> = all.first().copied().into_iter().collect();
    let mut outside = TileSet::new();
    while let Some((tz, tx)) = open.pop() {
        let t = (tz, tx);
        if all.contains(&t) && !near.contains(&t) && outside.insert(t) {
            open.extend([(tz - 1, tx), (tz + 1, tx), (tz, tx - 1), (tz, tx + 1)]);
        }
    }
    &all - &outside
}

fn towns() -> impl Iterator<Item = DVec2> {
    TOWNS.iter().map(|&(lat, lon)| to_local(lat, lon))
}

fn big(b: &Building) -> bool {
    (b.rings.first().and_then(|r| outline(r))).is_some_and(|(_, _, area)| area > BIG)
}

/// `tiles`, those in the middle of a town and those the big `buildings` in them
/// reach into, with no hole and no notch or gap one tile wide left in them.
pub fn filled(mut tiles: TileSet, buildings: &[Building]) -> TileSet {
    for p in towns() {
        let around = tiles_from(p - TOWN, p + TOWN).filter(|&(tz, tx)| {
            let corner = DVec2::new(f64::from(tx), f64::from(tz)) * TILE_SIZE;
            p.clamp(corner, corner + TILE_SIZE).distance(p) <= TOWN
        });
        tiles.extend(around);
    }
    for b in buildings.iter().filter(|b| big(b)) {
        let under = b.rings[0].iter().map(|p| tile_of(p.x, p.y));
        let under: Vec<(i32, i32)> = under.map(|(tx, tz)| (tz, tx)).collect();
        // Not one that only reaches in from outside.
        let inside = under.iter().filter(|t| tiles.contains(t)).count();
        if 2 * inside >= under.len() {
            tiles.extend(under);
        }
    }
    loop {
        let beside = |t: &(i32, i32)| {
            let (tz, tx) = *t;
            [(tz, tx - 1), (tz, tx + 1), (tz - 1, tx), (tz + 1, tx)]
        };
        let gaps: Vec<(i32, i32)> = (tiles.iter().flat_map(beside))
            .filter(|t| !tiles.contains(t))
            .filter(|t| {
                let [w, e, n, s] = beside(t).map(|t| tiles.contains(&t));
                w && e || n && s
            })
            .collect();
        if gaps.is_empty() {
            return tiles;
        }
        tiles.extend(gaps);
    }
}

/// Points at most `step` apart along a line.
fn along(line: &[DVec2], step: f64) -> impl Iterator<Item = DVec2> + '_ {
    let between = move |w: &[DVec2]| {
        let (a, b) = (w[0], w[1]);
        let n = (a.distance(b) / step).ceil().max(1.0) as usize;
        (0..n).map(move |k| a.lerp(b, k as f64 / n as f64))
    };
    line.windows(2)
        .flat_map(between)
        .chain(line.last().copied())
}

/// Answers whether any of the lines added lies within `reach` of a place.
struct Near {
    reach: f64,
    cells: HashMap<(i32, i32), Vec<DVec2>>,
}

impl Near {
    fn new(reach: f64) -> Near {
        let cells = HashMap::new();
        Near { reach, cells }
    }

    fn cell(&self, p: DVec2) -> (i32, i32) {
        let c = (p / self.reach).floor();
        (c.x as i32, c.y as i32)
    }

    fn add(&mut self, line: &[DVec2]) {
        for p in along(line, self.reach / 4.0) {
            let cell = self.cell(p);
            self.cells.entry(cell).or_default().push(p);
        }
    }

    fn has(&self, p: DVec2) -> bool {
        let (cx, cy) = self.cell(p);
        (cx - 1..=cx + 1)
            .flat_map(|x| (cy - 1..=cy + 1).map(move |y| (x, y)))
            .filter_map(|c| self.cells.get(&c))
            .flatten()
            .any(|q| q.distance(p) <= self.reach)
    }
}

/// Joins what `full` holds, all of one box, and `rest`, all around it: where
/// both have something, that of `full` stays.
pub fn join(full: Raw, mut rest: Raw, b: &Bbox) -> Raw {
    let out = |lines: &[Vec<DVec2>]| !lines.iter().flatten().any(|&p| contains(b, p));
    rest.streets.retain(|s| out(&s.paths));
    rest.signals.retain(|s| !contains(b, s.pos));
    rest.lights.retain(|p| !contains(b, p.pos));
    rest.trees.retain(|t| !contains(b, t.pos));
    rest.buildings.retain(|s| out(&s.rings));
    rest.land_use.retain(|s| out(&s.rings));
    rest.neighborhoods.retain(|s| out(&s.rings));

    let mut osm = full.osm;
    // Not the roads changed since `full` was read, which would lie over its own.
    let pieces = |w: &OsmWay| -> Vec<[i64; 2]> {
        let ends = |p: &[i64]| [p[0].min(p[1]), p[0].max(p[1])];
        w.nodes.windows(2).map(ends).collect()
    };
    let there: HashSet<[i64; 2]> = osm.ways.iter().flat_map(pieces).collect();
    rest.osm.ways.retain(|w| {
        !pieces(w).iter().any(|p| there.contains(p))
            && !w.nodes.iter().any(|n| contains(b, rest.osm.nodes[n].pos))
    });
    osm.ways.extend(rest.osm.ways);
    osm.ways.sort_by_key(|w| w.id);
    osm.restrictions.extend(rest.osm.restrictions);
    osm.restrictions.sort_by_key(|r| r.id);
    osm.restrictions.dedup_by_key(|r| r.id);
    rest.osm.nodes.extend(osm.nodes);
    osm.nodes = rest.osm.nodes;
    let mut cover = full.cover;
    cover.extend(rest.cover);
    cover.sort_by_key(|s| s.id);
    cover.dedup_by_key(|s| s.id);
    fn both<T>(mut a: Vec<T>, b: Vec<T>) -> Vec<T> {
        a.extend(b);
        a
    }
    Raw {
        osm,
        streets: both(full.streets, rest.streets),
        signals: both(full.signals, rest.signals),
        lights: both(full.lights, rest.lights),
        trees: both(full.trees, rest.trees),
        buildings: both(full.buildings, rest.buildings),
        dem: rest.dem,
        cover,
        land_use: both(full.land_use, rest.land_use),
        neighborhoods: both(full.neighborhoods, rest.neighborhoods),
    }
}

/// Leaves in `raw` what the area of `tiles` shows, and all there is in `full`.
pub fn thin(raw: &mut Raw, tiles: &TileSet, freeways: &[Vec<DVec2>], full: &Bbox) {
    let mut near = Near::new(STREETS);
    freeways.iter().for_each(|line| near.add(line));
    raw.osm.ways.retain(|w| w.tags["highway"] != "service");
    let town = |p: DVec2| towns().any(|t| t.distance(p) <= TOWN);
    let gone = streets(&mut raw.osm, |p| {
        contains(full, p) || near.has(p) || town(p)
    });
    close(&mut raw.osm, tiles);
    stubs(&mut raw.osm, &gone, full);
    connected(&mut raw.osm, full);

    let mut beside = Near::new(BESIDE);
    for way in &raw.osm.ways {
        let line: Vec<DVec2> = way.nodes.iter().map(|n| raw.osm.nodes[n].pos).collect();
        beside.add(&line);
    }
    let kept = |p: DVec2| contains(full, p) || beside.has(p);
    raw.buildings.retain(|b| shown(b, kept));
    raw.trees.retain(|t| kept(t.pos));
    raw.lights.retain(|p| kept(p.pos));
    // Outlines of buildings all stay: they only tell what the buildings are.
    let lines = ["railway", "waterway", "building"];
    raw.cover.retain(|s| {
        lines.iter().any(|&key| s.tags.contains_key(key))
            || wide(s)
            || s.parts.iter().flatten().any(|&p| kept(p))
    });
}

/// Whether a building has a corner where things are `kept`, or is seen from
/// afar, or is as big as a mall behind its car park.
fn shown(b: &Building, kept: impl Fn(DVec2) -> bool) -> bool {
    b.height.is_some_and(|h| h >= f64::from(SKYLINE))
        || b.rings.iter().flatten().any(|&p| kept(p))
        || big(b)
}

fn wide(s: &OsmShape) -> bool {
    let points = || s.parts.iter().flatten();
    let lo = points().fold(DVec2::INFINITY, |a, p| a.min(*p));
    let hi = points().fold(DVec2::NEG_INFINITY, |a, p| a.max(*p));
    (hi - lo).min_element() >= WIDE
}

fn small(tags: &Tags) -> bool {
    let small = ["unclassified", "residential", "living_street"];
    tags.get("highway")
        .is_some_and(|h| small.contains(&h.as_str()))
}

/// Sets of ids that grow together.
#[derive(Default)]
struct Groups(HashMap<i64, i64>);

impl Groups {
    fn of(&mut self, mut id: i64) -> i64 {
        while let Some(&up) = self.0.get(&id).filter(|&&up| up != id) {
            let next = self.0.get(&up).copied().unwrap_or(up);
            self.0.insert(id, next);
            id = up;
        }
        id
    }

    fn join(&mut self, a: i64, b: i64) {
        let (a, b) = (self.of(a), self.of(b));
        self.0.insert(a, b);
    }
}

/// Drops the small streets that no freeway or full box is `near`, nor any
/// street they reach without crossing a bigger road; gives the points they had.
fn streets(osm: &mut Osm, near: impl Fn(DVec2) -> bool) -> HashSet<i64> {
    let big: HashSet<i64> = (osm.ways.iter())
        .filter(|w| !small(&w.tags))
        .flat_map(|w| w.nodes.iter().copied())
        .collect();
    let mut groups = Groups::default();
    for way in osm.ways.iter().filter(|w| small(&w.tags)) {
        for w in way
            .nodes
            .windows(2)
            .filter(|w| w.iter().all(|n| !big.contains(n)))
        {
            groups.join(w[0], w[1]);
        }
    }
    let nodes = &osm.nodes;
    let mut stay = HashSet::new();
    for n in (osm.ways.iter().filter(|w| small(&w.tags))).flat_map(|w| &w.nodes) {
        if !big.contains(n) && near(nodes[n].pos) {
            stay.insert(groups.of(*n));
        }
    }
    let mut gone = HashSet::new();
    osm.ways.retain_mut(|way| {
        if !small(&way.tags) {
            return true;
        }
        let stays = |w: &[i64]| match w.iter().find(|n| !big.contains(*n)) {
            Some(&n) => stay.contains(&groups.of(n)),
            None => w.iter().any(|n| near(nodes[n].pos)),
        };
        let kept: Vec<bool> = way.nodes.windows(2).map(stays).collect();
        let first = kept.iter().position(|&k| k);
        let last = kept.iter().rposition(|&k| k);
        let dropped = way.nodes.windows(2).zip(&kept).filter(|(_, &k)| !k);
        gone.extend(dropped.flat_map(|(w, _)| w));
        if let (Some(first), Some(last)) = (first, last) {
            way.nodes = way.nodes[first..=last + 1].to_vec();
        }
        first.is_some()
    });
    gone
}

/// Ends every road where it leaves `tiles`, at a point whose id closes it.
fn close(osm: &mut Osm, tiles: &TileSet) {
    let on = |p: DVec2| tiles_from(p - EDGE, p + EDGE).all(|t| tiles.contains(&t));
    let mut id = CLOSED;
    let mut ways = Vec::new();
    for way in std::mem::take(&mut osm.ways) {
        let at = |n: &i64| osm.nodes[n].pos;
        let mut run: Vec<i64> = way.nodes.first().copied().into_iter().collect();
        let mut was = run.first().is_some_and(|n| on(at(n)));
        if !was {
            run.clear();
        }
        let (mut runs, mut ends) = (Vec::new(), Vec::new());
        for w in way.nodes.windows(2) {
            let (a, b) = (at(&w[0]), at(&w[1]));
            let steps = (a.distance(b) / 5.0).ceil().max(1.0);
            for k in 1..=steps as usize {
                let t = k as f64 / steps;
                let is = on(a.lerp(b, t));
                if is != was {
                    let (mut from, mut to) = (t - 1.0 / steps, t);
                    for _ in 0..20 {
                        let mid = (from + to) / 2.0;
                        if on(a.lerp(b, mid)) == was {
                            from = mid;
                        } else {
                            to = mid;
                        }
                    }
                    id -= 1;
                    ends.push((id, a.lerp(b, from)));
                    run.push(id);
                    if was {
                        runs.push(std::mem::take(&mut run));
                    }
                }
                was = is;
            }
            if was {
                run.push(w[1]);
            }
        }
        runs.push(run);
        for (id, pos) in ends {
            let tags = Tags::new();
            osm.nodes.insert(id, OsmNode { pos, tags });
        }
        for nodes in runs.into_iter().filter(|r| r.len() > 1) {
            let (id, tags) = (way.id, way.tags.clone());
            ways.push(OsmWay { id, nodes, tags });
        }
    }
    osm.ways = ways;
}

/// Drops the slip roads outside `full` that led to or came from nothing but a
/// street that is `gone`, or a driveway, which no map has: there they end, or
/// one turns back into the next.
fn stubs(osm: &mut Osm, gone: &HashSet<i64>, full: &Bbox) {
    let slip = |w: &OsmWay| w.tags["highway"].ends_with("_link");
    loop {
        let nodes = &osm.nodes;
        let on_road: HashSet<i64> = (osm.ways.iter().filter(|w| !slip(w)))
            .flat_map(|w| w.nodes.iter().copied())
            .collect();
        // The ways slip roads leave each of their points, and come to it.
        let mut at: HashMap<i64, [Vec<DVec2>; 2]> = HashMap::new();
        let slips = osm.ways.iter().filter(|w| slip(w));
        for w in slips.flat_map(|w| w.nodes.windows(2)) {
            let way = nodes[&w[1]].pos - nodes[&w[0]].pos;
            at.entry(w[0]).or_default()[0].push(way);
            at.entry(w[1]).or_default()[1].push(way);
        }
        let leads = |n: i64| {
            let [out, into] = &at[&n];
            let on = |a: &DVec2| out.iter().any(|b| a.dot(*b) > 0.0);
            n <= CLOSED
                || contains(full, nodes[&n].pos)
                || on_road.contains(&n)
                || !gone.contains(&n) && into.iter().any(on)
        };
        let count = osm.ways.len();
        let kept = |w: &OsmWay| !slip(w) || leads(w.nodes[0]) && leads(w.nodes[w.nodes.len() - 1]);
        let ways = std::mem::take(&mut osm.ways);
        osm.ways = ways.into_iter().filter(kept).collect();
        if osm.ways.len() == count {
            break;
        }
    }
}

/// Drops the roads no car gets to: all but the largest network and what is in
/// `full`, and the points no road is left at.
fn connected(osm: &mut Osm, full: &Bbox) {
    let mut groups = Groups::default();
    for w in osm.ways.iter().flat_map(|w| w.nodes.windows(2)) {
        groups.join(w[0], w[1]);
    }
    let mut size: HashMap<i64, usize> = HashMap::new();
    for way in &osm.ways {
        *size.entry(groups.of(way.nodes[0])).or_default() += way.nodes.len();
    }
    let largest = size.iter().max_by_key(|&(id, n)| (n, id)).map(|g| *g.0);
    let nodes = &osm.nodes;
    osm.ways.retain(|w| {
        Some(groups.of(w.nodes[0])) == largest
            || w.nodes.iter().any(|n| contains(full, nodes[n].pos))
    });
    let used: HashSet<i64> = osm.ways.iter().flat_map(|w| w.nodes.clone()).collect();
    osm.nodes.retain(|n, _| used.contains(n));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sources::{dem_grid, Dem};
    use pitstop_map::graph::{path_length, RoadClass, SegId};
    use pitstop_map::pack::Pack;

    /// A box from `lo` to `hi` in local meters.
    fn bbox(lo: DVec2, hi: DVec2) -> Bbox {
        let ((n, w), (s, e)) = (to_latlon(lo), to_latlon(hi));
        Bbox { s, w, n, e }
    }

    #[test]
    fn the_area_is_the_land_along_the_freeways_and_inside_them() {
        let half = 6000.0;
        let corner = |x: f64, z: f64| DVec2::new(x, z) * half;
        let square = [
            (-1.0, -1.0),
            (1.0, -1.0),
            (1.0, 1.0),
            (-1.0, 1.0),
            (-1.0, -1.0),
        ];
        let freeway: Vec<DVec2> = square.map(|(x, z)| corner(x, z)).to_vec();
        let b = bbox(DVec2::splat(-10_000.0), DVec2::splat(6500.0));
        let tiles = ring(&[freeway], &b);
        let has = |x: f64, z: f64| {
            let (tx, tz) = tile_of(x, z);
            tiles.contains(&(tz, tx))
        };
        // Beside it, inside it, too far out, and past the edge of the box.
        assert!(has(-6900.0, 0.0) && has(0.0, 0.0));
        assert!(!has(-7700.0, 0.0) && !has(6900.0, 0.0));
        assert!(touches(&tiles, &bbox(DVec2::ZERO, DVec2::splat(10.0))));
        assert!(!touches(
            &tiles,
            &bbox(DVec2::splat(-9000.0), DVec2::splat(-8000.0))
        ));
    }

    #[test]
    fn towns_are_whole_and_no_gap_one_tile_wide_is_left() {
        // Two blocks of land beside a town, a tile apart, one with a hole and
        // a notch three tiles deep in it.
        let p = to_local(TOWNS[2].0, TOWNS[2].1);
        let (tx, tz) = tile_of(p.x, p.y);
        let mut land: TileSet = (0..20)
            .flat_map(|z| (0..9).map(move |x| (tz + z, tx + x)))
            .collect();
        let missing = [(15, 3), (0, 5), (1, 5), (2, 5), (9, 4)];
        let missing = missing.map(|(z, x)| (tz + z, tx + x));
        land.retain(|t| !missing.contains(t) && t.0 != tz + 12);
        // And a big building half out of the second block's west side.
        let corner = DVec2::new(f64::from(tx), f64::from(tz + 16)) * TILE_SIZE + 100.0;
        let hall = [(-150.0, 0.0), (50.0, 0.0), (50.0, 60.0), (-150.0, 60.0)];
        let hall = Building {
            id: 1,
            rings: vec![hall.map(|(x, z)| corner + DVec2::new(x, z)).to_vec()],
            base: None,
            roof: None,
            height: None,
        };
        let all = filled(land.clone(), &[hall]);
        assert!(all.contains(&(tz + 16, tx - 1)) && !all.contains(&(tz + 18, tx - 1)));
        assert!(missing.iter().all(|t| all.contains(t)));
        assert!((0..9).all(|x| all.contains(&(tz + 12, tx + x))));
        let town = tiles_from(p - 490.0, p + 490.0).all(|t| all.contains(&t));
        assert!(town && !all.contains(&(tz + 5, tx + 9)));
    }

    #[test]
    fn elevation_of_a_box_inside_another_stands_where_it_was() {
        let inner = bbox(DVec2::new(31.3, -8.9), DVec2::new(61.3, 11.1));
        let outer = aligned(&bbox(DVec2::splat(-50.0), DVec2::splat(99.0)), &inner);
        let dem = |b: &Bbox, height: f32| {
            let (nw, cols, rows) = dem_grid(b);
            Dem {
                origin: nw + DVec2::splat(DEM_SPACING / 2.0),
                spacing: DEM_SPACING,
                cols,
                rows,
                heights: vec![height; cols * rows],
            }
        };
        let (mut all, part) = (dem(&outer, 0.0), dem(&inner, 7.0));
        all.lay(&part);
        let laid: Vec<usize> = (0..all.heights.len())
            .filter(|&i| all.heights[i] == 7.0)
            .collect();
        assert_eq!(laid.len(), part.heights.len());
        let first = DVec2::new((laid[0] % all.cols) as f64, (laid[0] / all.cols) as f64);
        let at = all.origin + first * DEM_SPACING;
        assert!(at.distance(part.origin) < 1e-6, "{at}");
    }

    /// Ways of the given class through nodes at the given places.
    fn osm(ways: &[(i64, &str, &[i64])], nodes: &[(i64, f64, f64)]) -> Osm {
        let node = |&(id, x, z): &(i64, f64, f64)| {
            let (pos, tags) = (DVec2::new(x, z), Tags::new());
            (id, OsmNode { pos, tags })
        };
        let way = |&(id, class, nodes): &(i64, &str, &[i64])| OsmWay {
            id,
            nodes: nodes.to_vec(),
            tags: [("highway".to_string(), class.to_string())].into(),
        };
        Osm {
            nodes: nodes.iter().map(node).collect(),
            ways: ways.iter().map(way).collect(),
            restrictions: Vec::new(),
        }
    }

    fn kept(osm: &Osm) -> Vec<(i64, Vec<i64>)> {
        osm.ways.iter().map(|w| (w.id, w.nodes.clone())).collect()
    }

    #[test]
    fn small_streets_stay_in_whole_blocks() {
        // Way 1 is a bigger road down the middle. Way 2 crosses it, and way 3
        // leaves way 2 on the near side, way 4 on the far side.
        let mut osm = osm(
            &[
                (1, "tertiary", &[10, 11, 12]),
                (2, "residential", &[20, 21, 11, 22, 23]),
                (3, "residential", &[21, 31]),
                (4, "residential", &[22, 41]),
            ],
            &[
                (10, 0.0, -500.0),
                (11, 0.0, 0.0),
                (12, 0.0, 500.0),
                (20, -200.0, 0.0),
                (21, -100.0, 0.0),
                (22, 100.0, 0.0),
                (23, 200.0, 0.0),
                (31, -100.0, 300.0),
                (41, 100.0, 300.0),
            ],
        );
        // Only the west end of way 2 is near.
        let gone = streets(&mut osm, |p| p.x < -150.0);
        assert_eq!(gone, HashSet::from([11, 22, 23, 41]));
        let whole = [
            (1, vec![10, 11, 12]),
            (2, vec![20, 21, 11]),
            (3, vec![21, 31]),
        ];
        assert_eq!(kept(&osm), whole);
    }

    #[test]
    fn a_building_shows_by_any_corner_its_height_and_its_size() {
        let building = |height, deep| Building {
            id: 1,
            rings: vec![vec![DVec2::ZERO, DVec2::X * 200.0, DVec2::Y * deep]],
            base: None,
            roof: None,
            height,
        };
        let beside = |x: f64| move |p: DVec2| p.x > x;
        assert!(shown(&building(None, 10.0), beside(150.0)));
        assert!(!shown(&building(Some(17.0), 10.0), beside(250.0)));
        assert!(shown(&building(Some(18.0), 10.0), beside(250.0)));
        assert!(shown(&building(Some(9.0), 20.0), beside(250.0)));
    }

    #[test]
    fn roads_are_closed_inside_the_last_tiles_and_stray_ones_go() {
        // Way 1 runs out of the tile and back in; way 2 meets nothing.
        let mut osm = osm(
            &[(1, "primary", &[1, 2, 3, 4]), (2, "primary", &[5, 6])],
            &[
                (1, 100.0, 100.0),
                (2, 700.0, 100.0),
                (3, 700.0, 300.0),
                (4, 100.0, 300.0),
                (5, 200.0, 400.0),
                (6, 210.0, 400.0),
            ],
        );
        osm.ways[0].nodes.push(1);
        close(&mut osm, &TileSet::from([(0, 0)]));
        let ways = kept(&osm);
        assert_eq!(ways.len(), 3);
        for (id, x, z) in [(ways[0].1[1], 472.0, 100.0), (ways[1].1[0], 472.0, 300.0)] {
            assert!(id < CLOSED);
            assert!(osm.nodes[&id].pos.distance(DVec2::new(x, z)) < 0.01);
        }
        connected(&mut osm, &bbox(DVec2::splat(-20.0), DVec2::splat(-10.0)));
        assert!(kept(&osm).iter().all(|w| w.0 == 1));
        assert!(!osm.nodes.contains_key(&2) && !osm.nodes.contains_key(&5));
    }

    #[test]
    fn slip_roads_to_nowhere_go() {
        // Way 2 leaves way 1 and way 3 joins it again, as does way 10 from the
        // middle of way 2. Way 4 led to a street
        // that is gone, and way 5 came from there; way 6 led to way 5. Way 7
        // turns back into way 8 at a driveway.
        let mut osm = osm(
            &[
                (1, "primary", &[1, 2, 3]),
                (2, "primary_link", &[2, 8, 4]),
                (3, "primary_link", &[4, 3]),
                (4, "primary_link", &[2, 5]),
                (5, "primary_link", &[5, 3]),
                (6, "primary_link", &[2, 6, 5]),
                (7, "primary_link", &[2, 7]),
                (8, "primary_link", &[7, 1]),
                (9, "motorway_link", &[3, CLOSED - 1]),
                (10, "primary_link", &[8, 3]),
            ],
            &[
                (1, 0.0, 0.0),
                (2, 100.0, 0.0),
                (3, 200.0, 0.0),
                (4, 150.0, 20.0),
                (5, 150.0, -20.0),
                (6, 120.0, -20.0),
                (7, 110.0, 50.0),
                (8, 120.0, 15.0),
                (CLOSED - 1, 300.0, 50.0),
            ],
        );
        let full = bbox(DVec2::splat(-20.0), DVec2::splat(-10.0));
        stubs(&mut osm, &HashSet::from([5]), &full);
        let ways: Vec<i64> = osm.ways.iter().map(|w| w.id).collect();
        assert_eq!(ways, [1, 2, 3, 9, 10]);
    }

    /// Every freeway of the pack in `PITSTOP_PACK` is one road each way that
    /// a car can follow from end to end.
    #[test]
    #[ignore]
    fn freeways_run_end_to_end() {
        let g = Pack::open(std::env::var("PITSTOP_PACK").unwrap())
            .unwrap()
            .graph();
        for route in [
            "US 101", "I 280", "I 680", "I 880", "CA 17", "CA 85", "CA 87", "CA 237",
        ] {
            let on = |s: SegId| {
                let s = &g.segments[s as usize];
                s.class == RoadClass::Motorway && s.route == route
            };
            let mut runs = Groups::default();
            for c in &g.connections {
                let [a, b] = [c.from, c.to].map(|l| g.lanes[l as usize].segment);
                if on(a) && on(b) {
                    runs.join(a.into(), b.into());
                }
            }
            let mut km: HashMap<i64, f64> = HashMap::new();
            for s in (0..g.segments.len() as SegId).filter(|&s| on(s)) {
                let length = path_length(&g.segments[s as usize].centerline) / 1000.0;
                *km.entry(runs.of(s.into())).or_default() += f64::from(length);
            }
            let mut km: Vec<f64> = km.into_values().collect();
            km.sort_by(|a, b| b.total_cmp(a));
            println!("{route}: {km:.1?} km");
            let all: f64 = km.iter().sum();
            assert!(km.len() > 1 && km[1] > 0.4 * all, "{route} is in pieces");
        }
    }
}
