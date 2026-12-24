//! Street furniture a driver notices. On busy streets: a parking meter at
//! every bay, hydrants where the curb is kept clear for them, bus shelters
//! at the stops, bins, benches, bike racks and news racks along the walks,
//! and a signal cabinet near a corner of each signalized junction. Where
//! people live: wooden utility poles strung with wires along one side of
//! the street, but not between shops nor in a median, and hedges and picket
//! fences at the back of the walk.
//! Everything is placed by a hash of where it stands, so it stays put, and
//! the sturdy pieces are solid to the car.

use super::decks::Decks;
use super::parked::{self, bays, Bay};
use super::props::{Band, Part};
use super::roads::{freeway, hash};
use super::signals;
use super::thin::{self, Thins};
use super::trees::paint_mesh;
use bevy::math::{DVec2, DVec3};
use bevy::prelude::*;
use pitstop_map::graph::{Control, Driveway, LaneKind, NodeId, RoadClass, RoadGraph, SegId};
use pitstop_map::street::{self, WALK};
use pitstop_map::tile::{inside, tile_of, Area, AreaKind, Building, BuildingKind, Tile};

/// Nothing stands within this of a segment's ends, where walks turn the
/// corner and crosswalks meet them.
const ENDS: f64 = 9.0;
/// Utility poles stand this far apart.
const SPAN: f64 = 38.0;

/// The kinds of furniture, each one shared mesh.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Item {
    Meter,
    Hydrant,
    Shelter,
    Bin,
    Bench,
    BikeRack,
    NewsRacks,
    Cabinet,
    UtilityPole,
    /// The wires from one pole to the next, a meter long, stretched.
    Wires,
    /// A meter of hedge, stretched.
    Hedge,
    /// A section of picket fence.
    Fence,
}

const ITEMS: [Item; 12] = [
    Item::Meter,
    Item::Hydrant,
    Item::Shelter,
    Item::Bin,
    Item::Bench,
    Item::BikeRack,
    Item::NewsRacks,
    Item::Cabinet,
    Item::UtilityPole,
    Item::Wires,
    Item::Hedge,
    Item::Fence,
];

/// Length of a fence section, m.
const FENCE: f64 = 2.4;
/// The least ground between a walk and the next road's edge that a home fits
/// on: less is a freeway's side, a median or a traffic island.
const LOT: f64 = 15.0;
/// Shops stand up to a walk within this of its back, and anything but a house
/// has them below its other floors from this height on, m.
const UP_TO: f64 = 6.0;
const FLOORS: f64 = 9.0;
/// A home stands no further behind its hedge or fence than this, m.
const YARD: f64 = 30.0;

impl Item {
    /// Posts the car hits, as (across, along, radius) in the item's frame,
    /// x along the curb and z toward the road.
    fn posts(self) -> &'static [(f64, f64, f32)] {
        match self {
            Item::Meter => &[(0.0, 0.0, 0.07)],
            Item::Hydrant => &[(0.0, 0.0, 0.18)],
            Item::Shelter => &[
                (-1.95, -0.4, 0.3),
                (-1.95, 0.4, 0.3),
                (1.95, -0.4, 0.3),
                (1.95, 0.4, 0.3),
                (-1.2, 0.75, 0.3),
                (0.0, 0.75, 0.3),
                (1.2, 0.75, 0.3),
                (2.5, -0.75, 0.05),
            ],
            Item::Bin => &[(0.0, 0.0, 0.3)],
            Item::Bench => &[(-0.6, 0.0, 0.25), (0.6, 0.0, 0.25)],
            Item::NewsRacks => &[(-0.55, 0.0, 0.3), (0.0, 0.0, 0.3), (0.55, 0.0, 0.3)],
            Item::Cabinet => &[(-0.12, 0.0, 0.38), (0.12, 0.0, 0.38)],
            Item::UtilityPole => &[(0.0, 0.0, 0.15)],
            _ => &[],
        }
    }

    /// How tall it stands, or wires hang, m, for the car to hit it on its own
    /// level only.
    pub fn height(self) -> f64 {
        match self {
            Item::UtilityPole | Item::Wires => 10.6,
            _ => 2.5,
        }
    }

    fn band(self) -> Band {
        match self {
            Item::Shelter | Item::UtilityPole | Item::Wires | Item::Hedge | Item::Fence => {
                Band::Large
            }
            _ => Band::Small,
        }
    }
}

/// One piece of furniture: where its foot is, which way its front faces
/// (yaw, 0 facing −Z) and how long it is stretched along its x.
#[derive(Clone, Copy, Debug)]
pub struct Placed {
    pub item: Item,
    pub at: DVec3,
    pub yaw: f64,
    pub length: f64,
}

impl Placed {
    /// Where it stands: its foot, and for wires the ground along them, every
    /// few meters.
    pub fn feet(&self) -> impl Iterator<Item = DVec3> {
        let long = if self.item == Item::Wires {
            self.length
        } else {
            0.0
        };
        let (at, along) = (self.at, DVec3::new(self.yaw.cos(), 0.0, -self.yaw.sin()));
        let steps = (long / 3.0).ceil();
        (0..=steps as u32).map(move |k| at + along * (long * f64::from(k) / steps.max(1.0)))
    }
}

/// A number in `[0, 1)` fixed by a place on the ground and `salt`.
fn roll(p: DVec3, salt: u64) -> f64 {
    let key = (p.x * 4.0) as i64 as u64 ^ ((p.z * 4.0) as i64 as u64).rotate_left(31);
    hash(key ^ salt.wrapping_mul(0x2545_f491_4f6c_dd1d))
}

/// The yaw that turns an item's −Z to face `dir` on the ground.
fn facing(dir: DVec3) -> f64 {
    (-dir.x).atan2(-dir.z)
}

/// The furniture along `segments` and at the corners of `nodes`, clear of
/// the tile's trees, poles and buildings.
pub fn place(tile: &Tile, graph: &RoadGraph, segments: &[SegId], nodes: &[NodeId]) -> Vec<Placed> {
    let mut out = Vec::new();
    curbs(graph, segments, &mut out);
    walks(tile, graph, segments, &mut out);
    let stems: Vec<DVec2> = tile
        .trees
        .iter()
        .map(|t| flat(t.pos))
        .chain(tile.lights.iter().map(|l| flat(l.pos)))
        .collect();
    let built = |at: DVec2| {
        tile.buildings.iter().any(|b| {
            b.footprint.first().is_some_and(|q| q.distance(at) < 200.0)
                && inside(std::slice::from_ref(&b.footprint), at)
        })
    };
    // Ground a map area says is open, or the university's grounds, which
    // the campus plan lays. A building belongs to the tile its middle is
    // in, so this tile may not hold one that stands here, but its areas
    // are cut to it whole.
    let open = |at: DVec2| {
        let area =
            |a: &Area| a.kind != AreaKind::Water && inside(std::slice::from_ref(&a.outline), at);
        tile.areas.iter().any(area) || super::campus::on_grounds(at)
    };
    // A front yard is a home's that stands behind it: not a shop's, a church's
    // or a named building's, nor open land. Near the tile's edge, past which
    // its buildings are not known, the nearest one tells.
    let yard = |at: DVec2, away: DVec2| {
        let far = |b: &Building| {
            let corners = b.footprint.iter().map(|q| q.distance(at));
            corners.fold(f64::MAX, f64::min)
        };
        let nearest = |is: &dyn Fn(&Building) -> bool| {
            let all = tile.buildings.iter().filter(|b| is(b));
            all.min_by(|a, b| far(a).total_cmp(&far(b)))
        };
        let home = |b: &Building| {
            use BuildingKind::{Apartments, House, Other, Unknown};
            b.name.is_none() && matches!(b.kind, House | Apartments | Other | Unknown)
        };
        let behind = |b: &Building| b.footprint.iter().any(|&q| (q - at).dot(away) > 0.0);
        let back = at + away * YARD;
        let known = tile_of(back.x, back.y) == (tile.tx, tile.tz);
        match nearest(&|b| behind(b) && far(b) < YARD) {
            Some(b) => home(b),
            None => !known && nearest(&|_| true).is_none_or(home),
        }
    };
    cabinets(graph, nodes, &stems, &built, &open, &mut out);
    out.retain(|p| {
        let at = flat(p.at);
        let reach = if matches!(p.item, Item::Hedge | Item::Fence | Item::Wires) {
            0.0
        } else {
            1.0
        };
        stems.iter().all(|s| s.distance(at) > reach)
            && !built(at)
            && (!matches!(p.item, Item::Hedge | Item::Fence)
                || yard(at, DVec2::new(p.yaw.sin(), p.yaw.cos())))
    });
    out
}

fn flat(p: DVec3) -> DVec2 {
    DVec2::new(p.x, p.z)
}

/// Meters at the bays of downtown parking lanes, hydrants and bus stops at
/// theirs, all on the walk just behind the curb.
fn curbs(graph: &RoadGraph, segments: &[SegId], out: &mut Vec<Placed>) {
    let rule = graph.walks();
    for &id in segments {
        let segment = &graph.segments[id as usize];
        let Some((strip, _)) = rule.of(segment) else {
            continue;
        };
        // Busy streets paved to the curb; side streets downtown are paved
        // too, but nobody meters them.
        let downtown = strip == 0.0 && segment.class != RoadClass::Residential;
        for &l in segment.lanes_fwd.iter().chain(&segment.lanes_back) {
            let lane = &graph.lanes[l as usize];
            if lane.kind != LaneKind::Parking {
                continue;
            }
            for (s, bay) in bays(lane, graph) {
                let (p, dir) = crate::route::at(&lane.path, s);
                let right = DVec3::new(-dir.z, 0.0, dir.x);
                // The curb is on the side of the lane away from the middle of
                // the road there.
                let near = |a: &&DVec3, b: &&DVec3| {
                    a.distance_squared(p).total_cmp(&b.distance_squared(p))
                };
                let middle = *segment.centerline.iter().min_by(near).expect("a line");
                let toward = if (p - middle).dot(right) > 0.0 {
                    right
                } else {
                    -right
                };
                let curb = p + toward * f64::from(lane.width / 2.0) + DVec3::Y * WALK;
                let back = facing(-toward);
                let mut put = |item, along: f64, behind: f64| {
                    out.push(Placed {
                        item,
                        at: curb + dir * along + toward * behind,
                        yaw: back,
                        length: 1.0,
                    })
                };
                match bay {
                    Bay::Car | Bay::Empty if downtown => put(Item::Meter, -3.1, 0.5),
                    Bay::Hydrant => put(Item::Hydrant, 0.0, 0.55),
                    Bay::Bus => put(Item::Shelter, 2.0, 1.6 + strip),
                    _ => {}
                }
            }
        }
    }
}

/// Along each walk: downtown, bins near the corners and benches, bike racks
/// and news racks between; where people live, utility poles and wires on
/// one side, and hedges and fences at the back of the walk.
fn walks(tile: &Tile, graph: &RoadGraph, segments: &[SegId], out: &mut Vec<Placed>) {
    let rule = graph.walks();
    let walked: Vec<SegId> = segments
        .iter()
        .copied()
        .filter(|&s| {
            let segment = &graph.segments[s as usize];
            rule.of(segment).is_some() && street::stations(&segment.centerline).is_some()
        })
        .collect();
    let roads: Vec<Vec<Piece>> = walked.iter().map(|&s| roads_near(graph, s)).collect();
    // Two walks per segment, left side first.
    let walks = street::walks(graph, &walked, &[]);
    let shops: Vec<&Building> = tile.buildings.iter().filter(|b| shops(b)).collect();
    // Whether shops stand up to the walks of the street with walk `k`, on
    // both its sides where it has them and the tile knows.
    let between_shops = |k: usize, back: f64| {
        let side = |walk: &street::Walk| {
            let spots = spots(walk, 10.0).into_iter();
            let built = spots.filter_map(|(curb, _, away)| {
                let at = curb + away * back;
                let wall = flat(at + away * UP_TO);
                let known = tile_of(wall.x, wall.y) == (tile.tx, tile.tz);
                let outline = |b: &&Building| inside(std::slice::from_ref(&b.footprint), wall);
                (known && !behind(&roads[k / 2], at, away, false))
                    .then(|| shops.iter().any(outline))
            });
            let built: Vec<bool> = built.collect();
            let some = built.iter().filter(|&&b| b).count();
            (!built.is_empty()).then_some(2 * some > built.len())
        };
        let sides = [side(&walks[k & !1]), side(&walks[k | 1])];
        sides.contains(&Some(true)) && !sides.contains(&Some(false))
    };
    let up = DVec3::Y * WALK;
    for (k, walk) in walks.iter().enumerate() {
        let segment = &graph.segments[walked[k / 2] as usize];
        let Some((strip, paved)) = rule.of(segment) else {
            continue;
        };
        let mut put = |item, at: DVec3, yaw: f64, length: f64| {
            out.push(Placed {
                item,
                at: at + up,
                yaw,
                length,
            })
        };
        // Walks paved to the curb are downtown's, on its side streets too.
        if strip == 0.0 {
            let spots = spots(walk, 11.0);
            let last = spots.len().saturating_sub(1);
            for (n, &(curb, _, away)) in spots.iter().enumerate() {
                let r = roll(curb, 3);
                let (item, behind) = match r {
                    _ if (n == 0 || n == last) && r < 0.6 => (Item::Bin, 0.7),
                    r if r < 0.12 => (Item::Bench, 1.5),
                    r if r < 0.2 => (Item::BikeRack, 0.9),
                    r if r < 0.27 && paved >= 3.0 => (Item::NewsRacks, 0.8),
                    r if r < 0.32 => (Item::Bin, 0.7),
                    _ => continue,
                };
                put(item, curb + away * behind, facing(-away), 1.0);
            }
            continue;
        }
        // Utility poles down one side of a residential street.
        let poles_here = (hash(segment.way_id as u64 ^ 0xb01e) < 0.5) == (walk.side > 0.0);
        if poles_here && segment.class == RoadClass::Residential && !between_shops(k, strip + paved)
        {
            let feet = spots(walk, SPAN).into_iter().map(|(curb, _, away)| {
                let foot = curb + away * (strip / 2.0).max(0.45);
                // Not in a median or on a traffic island.
                (!behind(&roads[k / 2], foot, away, false)).then_some(foot)
            });
            let feet: Vec<Option<DVec3>> = feet.collect();
            let at = |n: usize| feet.get(n).copied().flatten();
            for n in 0..feet.len() {
                let Some(foot) = at(n) else { continue };
                let next = at(n + 1).or(n.checked_sub(1).and_then(at));
                let ahead = next.map_or(DVec3::X, |q| (q - foot).with_y(0.0).normalize());
                // Crossarms square to the wires.
                put(Item::UtilityPole, foot, facing(ahead), 1.0);
                if let Some(q) = at(n + 1) {
                    let d = q - foot;
                    put(Item::Wires, foot, (-d.z).atan2(d.x), d.with_y(0.0).length());
                }
            }
        }
        // Hedges and fences in runs at the back of the walk, each run
        // ending in a gap for a driveway or a path.
        let back = strip + paved + 0.45;
        for (n, &(curb, _, away)) in spots(walk, FENCE).iter().enumerate() {
            let run = (k * 1000 + n / 6) as u64 ^ segment.way_id as u64;
            let item = match hash(run.wrapping_mul(131)) {
                r if r < 0.4 => Item::Hedge,
                r if r < 0.6 => Item::Fence,
                _ => continue,
            };
            let at = curb + away * back;
            if n % 6 != 5 && !behind(&roads[k / 2], at, away, true) {
                put(item, at, facing(-away), FENCE);
            }
        }
    }
}

/// Whether `b` has shops at the street.
fn shops(b: &Building) -> bool {
    use BuildingKind::{House, Retail};
    b.kind == Retail || (b.kind != House && f64::from(b.height) > FLOORS)
}

/// A straight piece of a road: its two ends, half its width, and whether it is
/// a freeway's or a ramp's.
type Piece = (DVec2, DVec2, f64, bool);

/// Whether one of `roads` runs closer behind `at`, `away` from the street
/// there, than a home needs: any, or with `freeways` false only a street.
fn behind(roads: &[Piece], at: DVec3, away: DVec3, freeways: bool) -> bool {
    let at = flat(at);
    roads.iter().any(|&(a, b, half, fast)| {
        let along = b - a;
        let t = (at - a).dot(along) / along.length_squared().max(1e-9);
        let to = a + along * t.clamp(0.0, 1.0) - at;
        // A street that meets this one lies to the side.
        let straight = if fast { 0.0 } else { 0.8 * to.length() };
        (freeways || !fast) && to.dot(flat(away)) > straight && to.length() < half + LOT
    })
}

/// The pieces of the freeways and streets round segment `id`, but not its own.
fn roads_near(graph: &RoadGraph, id: SegId) -> Vec<Piece> {
    let line = &graph.segments[id as usize].centerline;
    let points = || line.iter().map(|&p| flat(p));
    let reach = DVec2::splat(60.0);
    let min = points().fold(DVec2::MAX, DVec2::min) - reach;
    let max = points().fold(DVec2::MIN, DVec2::max) + reach;
    let mut near = Vec::new();
    let around = graph.segments_near(min, max).into_iter();
    let around = around.filter(|&s| s != id);
    let around = around.map(|s| &graph.segments[s as usize]);
    for segment in around.filter(|s| s.class != RoadClass::Service) {
        let half = f64::from(segment.width) / 2.0;
        for w in segment.centerline.windows(2) {
            let (a, b) = (flat(w[0]), flat(w[1]));
            if a.min(b).cmple(max).all() && a.max(b).cmpge(min).all() {
                near.push((a, b, half, freeway(segment.class)));
            }
        }
    }
    near
}

/// Points every `step` meters along a walk where it is kept, from `ENDS` in
/// from either end: the curb there, the way along and the way out from
/// the road.
fn spots(walk: &street::Walk, step: f64) -> Vec<(DVec3, DVec3, DVec3)> {
    let lengths: Vec<f64> = walk
        .stations
        .windows(2)
        .map(|w| (w[1].0 - w[0].0).with_y(0.0).length())
        .collect();
    let total: f64 = lengths.iter().sum();
    let mut spots = Vec::new();
    let (mut gone, mut next) = (0.0, ENDS);
    for (j, &len) in lengths.iter().enumerate() {
        while next <= gone + len && next <= total - ENDS {
            let t = (next - gone) / len.max(1e-9);
            next += step;
            if !walk.kept(j) {
                continue;
            }
            let ((a, ra), (b, rb)) = (walk.stations[j], walk.stations[j + 1]);
            let right = ra.lerp(rb, t) * walk.side;
            let across = walk.across[j][0] + (walk.across[j + 1][0] - walk.across[j][0]) * t;
            let curb = a.lerp(b, t) + right * across;
            spots.push((curb, (b - a).with_y(0.0).normalize(), right.normalize()));
        }
        gone += len;
    }
    spots
}

/// A signal cabinet's half length along the walk and half depth across it:
/// 30 by 24 in, its doors on the narrow ends.
const CABINET: [f64; 2] = [0.38, 0.305];
/// How far a cabinet's middle stands from the end of a street at its
/// junction: past the crosswalk over the street's last meters, and the
/// landing and curb ramp beside it.
const PAST_CROSSWALK: f64 = street::CROSSWALK + 1.6 + CABINET[0];
/// A cabinet keeps this far clear either side of a driveway or mall,
/// which takes in a campus gate's towers and side arches.
const MOUTH_CLEAR: f64 = 9.0;
/// And this far from a bus shelter, out of the way of the stop.
const STOP_CLEAR: f64 = 10.0;

/// A signal cabinet near one corner of each signalized junction: just
/// past the crosswalk's landing on one of the streets meeting there, at
/// the back of its walk where nothing is built in the few meters behind it
/// and some of them are `open` (a lawn, park, plaza or car park), else in
/// the curb's furniture zone, so it never stands before a door. Never in a
/// driveway's, mall's or gate's way, at a bus stop, or against a tree,
/// pole, signal or other furniture; a junction with no such spot has none.
fn cabinets(
    graph: &RoadGraph,
    nodes: &[NodeId],
    stems: &[DVec2],
    built: &dyn Fn(DVec2) -> bool,
    open: &dyn Fn(DVec2) -> bool,
    out: &mut Vec<Placed>,
) {
    let decks = Decks::around(graph, nodes);
    for &id in nodes {
        let node = &graph.nodes[id as usize];
        if !matches!(node.control, Control::Signal(_)) {
            continue;
        }
        let masts: Vec<DVec2> = node
            .segments
            .iter()
            .filter_map(|&s| signals::mast(graph, id, s, &decks))
            .map(|m| flat(m.pole))
            .collect();
        let others: Vec<(DVec2, Item)> = out.iter().map(|p| (flat(p.at), p.item)).collect();
        let clear = |p: DVec2| {
            stems.iter().all(|s| s.distance(p) > 1.2)
                && masts.iter().all(|m| m.distance(p) > 1.5)
                && others.iter().all(|&(q, item)| match item {
                    Item::Shelter => q.distance(p) > STOP_CLEAR,
                    Item::Hedge | Item::Fence | Item::Wires => true,
                    _ => q.distance(p) > 1.5,
                })
                && !graph.driveways.iter().any(|d| in_mouth(d, p))
                && !on_landing(graph, id, p)
                && !built(p)
                // Nor a wall within its corners' reach round it.
                && (0..8).all(|k| {
                    let round = DVec2::from_angle(f64::from(k) * std::f64::consts::FRAC_PI_4);
                    !built(p + round * (CABINET[0] + 0.1))
                })
        };
        // Each walk leaving the junction, from a turn fixed by where it is.
        let mut spots = Vec::new();
        for &s in &node.segments {
            let segment = &graph.segments[s as usize];
            let from_end = segment.to == id;
            for walk in street::walks(graph, &[s], &[]) {
                spots.extend(along(&walk, PAST_CROSSWALK, from_end));
            }
        }
        let n = spots.len();
        let first = (hash(u64::from(id) ^ 0xcab) * n as f64) as usize;
        let turn = (0..n).map(|k| spots[(first + k) % n]);
        let back = turn.clone().filter_map(|(p, right, [curb, back])| {
            let at = p + right * (back - CABINET[1] - 0.25);
            let behind: Vec<DVec2> = [0.4, 1.4, 2.4, 3.4, 4.4]
                .iter()
                .flat_map(|&d| {
                    let q = flat(p + right * (back + d));
                    [-1.0, 1.0].map(|w| q + flat(right.cross(DVec3::Y)) * w)
                })
                .collect();
            let open_behind = !behind.iter().any(|&q| built(q)) && behind.iter().any(|&q| open(q));
            (back - curb > 2.0 * CABINET[1] + 1.8 && open_behind).then_some((at, right))
        });
        let curb = turn.filter_map(|(p, right, [curb, back])| {
            let at = p + right * (curb + CABINET[1] + 0.45);
            (back - curb > 2.0 * CABINET[1] + 0.9).then_some((at, right))
        });
        if let Some((at, right)) = back.chain(curb).find(|&(at, _)| clear(flat(at))) {
            out.push(Placed {
                item: Item::Cabinet,
                at: at + DVec3::Y * WALK,
                yaw: facing(-right),
                length: 1.0,
            });
        }
    }
}

/// Whether a cabinet at `p` would stand on a crosswalk's landing at
/// junction `id`: beside one of the streets meeting there, from round the
/// corner to `PAST_CROSSWALK` along it.
fn on_landing(graph: &RoadGraph, id: NodeId, p: DVec2) -> bool {
    graph.nodes[id as usize].segments.iter().any(|&s| {
        let segment = &graph.segments[s as usize];
        let line = &segment.centerline;
        let (end, next) = if segment.to == id {
            (line[line.len() - 1], line[line.len() - 2])
        } else {
            (line[0], line[1])
        };
        let out = (flat(next) - flat(end)).normalize_or_zero();
        let (t, side) = ((p - flat(end)).dot(out), (p - flat(end)).perp_dot(out));
        side.abs() < f64::from(segment.width) / 2.0 + 4.0
            && (-10.0..PAST_CROSSWALK - 0.01).contains(&t)
    })
}

/// Whether `p` stands in a driveway's way or within `MOUTH_CLEAR` of its
/// sides, from the road to its end.
fn in_mouth(d: &Driveway, p: DVec2) -> bool {
    parked::in_mouth(d, p, 1.0, MOUTH_CLEAR)
}

/// The point `s` m along `walk` from its start, or from its end if
/// `from_end`, where the walk is kept: there on its line, the unit vector
/// out from the road, and how far out along it the curb and the walk's
/// back are.
fn along(walk: &street::Walk, s: f64, from_end: bool) -> Option<(DVec3, DVec3, [f64; 2])> {
    let lengths: Vec<f64> = walk
        .stations
        .windows(2)
        .map(|w| (w[1].0 - w[0].0).with_y(0.0).length())
        .collect();
    let total: f64 = lengths.iter().sum();
    let s = if from_end { total - s } else { s };
    if !(0.0..=total).contains(&s) {
        return None;
    }
    let mut gone = 0.0;
    for (j, &len) in lengths.iter().enumerate() {
        if s <= gone + len {
            if !walk.kept(j) {
                return None;
            }
            let t = (s - gone) / len.max(1e-9);
            let ((a, ra), (b, rb)) = (walk.stations[j], walk.stations[j + 1]);
            let right = ra.lerp(rb, t) * walk.side;
            let scale = right.length();
            let across = |k: usize| {
                (walk.across[j][k] + (walk.across[j + 1][k] - walk.across[j][k]) * t) * scale
            };
            return Some((a.lerp(b, t), right / scale, [across(0), across(2)]));
        }
        gone += len;
    }
    None
}

/// Where the sturdy pieces stand, as posts for the player's car.
pub fn posts(placed: &[Placed]) -> Vec<(DVec2, f32)> {
    placed
        .iter()
        .flat_map(|p| {
            let turn = bevy::math::DQuat::from_rotation_y(p.yaw);
            p.item.posts().iter().map(move |&(x, z, r)| {
                let q = p.at + turn * DVec3::new(x, 0.0, z);
                (DVec2::new(q.x, q.z), r)
            })
        })
        .collect()
}

/// One mesh per item, colored by vertex, sharing one material.
#[derive(Resource, Clone)]
pub struct FurnitureKit {
    meshes: Vec<Handle<Mesh>>,
    painted: Handle<StandardMaterial>,
}

impl FurnitureKit {
    pub fn get(world: &mut World) -> FurnitureKit {
        if let Some(kit) = world.get_resource::<FurnitureKit>() {
            return kit.clone();
        }
        let mut meshes = world.resource_mut::<Assets<Mesh>>();
        let meshes = ITEMS.iter().map(|&item| meshes.add(model(item))).collect();
        let painted = world
            .resource_mut::<Assets<StandardMaterial>>()
            .add(StandardMaterial {
                base_color: Color::WHITE,
                perceptual_roughness: 0.65,
                reflectance: 0.35,
                ..default()
            });
        let mut thins = world.get_resource_or_init::<Thins>();
        thins.add([&painted], thin::POST);
        let kit = FurnitureKit { meshes, painted };
        world.insert_resource(kit.clone());
        kit
    }

    /// The piece, its position relative to `corner`.
    pub fn part(&self, p: &Placed, corner: DVec3) -> Part {
        let stretch = if matches!(p.item, Item::Hedge | Item::Wires) {
            p.length as f32
        } else {
            1.0
        };
        let index = ITEMS
            .iter()
            .position(|&i| i == p.item)
            .expect("every item has a model");
        (
            Mesh3d(self.meshes[index].clone()),
            MeshMaterial3d(self.painted.clone()),
            Transform::from_translation((p.at - corner).as_vec3())
                .with_rotation(Quat::from_rotation_y(p.yaw as f32))
                .with_scale(Vec3::new(stretch, 1.0, 1.0)),
            p.item.band(),
        )
    }
}

type Rgb = [f32; 3];
const DARK: Rgb = [0.13, 0.13, 0.14];
const STEEL: Rgb = [0.42, 0.44, 0.47];
const WOOD: Rgb = [0.34, 0.27, 0.2];
const YELLOW: Rgb = [0.86, 0.64, 0.08];
const GLASS: Rgb = [0.15, 0.19, 0.21];
/// A shelter's panes, pale with the sky they reflect.
const PANE: Rgb = [0.42, 0.5, 0.54];

/// A box of `size` centered on `at`.
pub(super) fn block(size: Vec3, at: Vec3, rgb: Rgb) -> Mesh {
    let mesh = Cuboid::from_size(size).mesh().build().translated_by(at);
    paint_mesh(mesh, |_| Color::srgb(rgb[0], rgb[1], rgb[2]))
}

/// An upright round post of radius `r` and height `h` standing on `at`.
fn post(r: f32, h: f32, at: Vec3, rgb: Rgb) -> Mesh {
    let mesh = Cylinder::new(r, h)
        .mesh()
        .resolution(8)
        .build()
        .translated_by(at + Vec3::Y * h / 2.0);
    paint_mesh(mesh, |_| Color::srgb(rgb[0], rgb[1], rgb[2]))
}

pub(super) fn join(parts: Vec<Mesh>) -> Mesh {
    let mut parts = parts.into_iter();
    let mut mesh = parts.next().expect("a model has parts");
    for part in parts {
        mesh.merge(&part).expect("parts share attributes");
    }
    mesh
}

/// An item's model, its foot at the origin, its front toward −Z and its
/// length along x.
fn model(item: Item) -> Mesh {
    let v = Vec3::new;
    match item {
        Item::Meter => join(vec![
            post(0.035, 1.05, Vec3::ZERO, DARK),
            block(v(0.2, 0.3, 0.16), v(0.0, 1.2, 0.0), [0.4, 0.43, 0.48]),
            block(
                v(0.13, 0.08, 0.01),
                v(0.0, 1.27, -0.085),
                [0.05, 0.08, 0.07],
            ),
            block(v(0.22, 0.05, 0.18), v(0.0, 1.37, 0.0), [0.28, 0.3, 0.34]),
        ]),
        Item::Hydrant => join(vec![
            post(0.17, 0.06, Vec3::ZERO, DARK),
            post(0.12, 0.62, v(0.0, 0.06, 0.0), YELLOW),
            post(0.135, 0.08, v(0.0, 0.62, 0.0), YELLOW),
            post(0.08, 0.1, v(0.0, 0.7, 0.0), YELLOW),
            post(0.035, 0.06, v(0.0, 0.8, 0.0), YELLOW),
            block(v(0.42, 0.09, 0.09), v(0.0, 0.45, 0.0), YELLOW),
            block(v(0.13, 0.13, 0.22), v(0.0, 0.42, -0.13), YELLOW),
        ]),
        Item::Shelter => {
            let mut parts = vec![
                block(v(4.3, 0.12, 1.9), v(0.0, 2.52, 0.0), [0.55, 0.57, 0.6]),
                block(v(4.0, 1.9, 0.03), v(0.0, 1.35, 0.85), PANE),
                block(v(1.3, 1.9, 0.18), v(1.4, 1.38, 0.76), [0.88, 0.87, 0.82]),
                block(v(2.0, 0.06, 0.42), v(-0.6, 0.46, 0.55), [0.35, 0.36, 0.38]),
                post(0.04, 2.9, v(2.5, 0.0, -0.75), DARK),
                block(v(0.03, 0.5, 0.42), v(2.5, 2.6, -0.75), [0.1, 0.28, 0.6]),
                block(v(0.035, 0.1, 0.43), v(2.5, 2.42, -0.75), [0.92, 0.92, 0.9]),
            ];
            for x in [-2.05f32, 2.05] {
                parts.push(block(v(0.03, 1.9, 1.4), v(x, 1.35, 0.15), PANE));
                for z in [-0.85f32, 0.85] {
                    parts.push(post(0.045, 2.46, v(x, 0.0, z), DARK));
                }
            }
            join(parts)
        }
        Item::Bin => join(vec![
            post(0.28, 0.9, Vec3::ZERO, [0.12, 0.15, 0.13]),
            post(0.29, 0.05, v(0.0, 0.62, 0.0), [0.25, 0.28, 0.26]),
            post(0.3, 0.08, v(0.0, 0.9, 0.0), [0.18, 0.21, 0.19]),
            post(0.17, 0.1, v(0.0, 0.98, 0.0), DARK),
        ]),
        Item::Bench => {
            let wood = [0.42, 0.29, 0.17];
            let mut parts = vec![
                block(v(1.8, 0.06, 0.45), v(0.0, 0.45, 0.0), wood),
                block(v(1.8, 0.38, 0.05), v(0.0, 0.76, 0.24), wood),
            ];
            for x in [-0.8f32, 0.8] {
                parts.push(block(v(0.06, 0.45, 0.42), v(x, 0.225, 0.0), DARK));
                parts.push(block(v(0.06, 0.06, 0.45), v(x, 0.66, 0.0), DARK));
                parts.push(block(v(0.05, 0.5, 0.05), v(x, 0.7, 0.25), DARK));
            }
            join(parts)
        }
        Item::BikeRack => {
            let mut parts = Vec::new();
            for x in [-0.4f32, 0.4] {
                for z in [-0.33f32, 0.33] {
                    parts.push(post(0.03, 0.85, v(x, 0.0, z), STEEL));
                }
                parts.push(block(v(0.06, 0.06, 0.72), v(x, 0.85, 0.0), STEEL));
            }
            join(parts)
        }
        Item::NewsRacks => {
            let colors = [[0.15, 0.3, 0.6], [0.72, 0.12, 0.1], [0.88, 0.74, 0.16]];
            let mut parts = Vec::new();
            for (k, rgb) in colors.into_iter().enumerate() {
                let x = (k as f32 - 1.0) * 0.55;
                parts.push(block(v(0.38, 0.18, 0.34), v(x, 0.09, 0.0), DARK));
                parts.push(block(v(0.5, 0.9, 0.44), v(x, 0.63, 0.0), rgb));
                parts.push(block(v(0.36, 0.3, 0.01), v(x, 0.85, -0.225), GLASS));
            }
            join(parts)
        }
        Item::Cabinet => {
            // Bare aluminum on a concrete pad, a door at each end with a
            // louvered vent low down, a handle, and the small door police
            // open to run the signals by hand.
            let (half, deep) = (CABINET[0] as f32, 2.0 * CABINET[1] as f32);
            let mut parts = vec![
                block(v(1.0, 0.12, 0.8), v(0.0, 0.06, 0.0), [0.6, 0.6, 0.58]),
                block(
                    v(2.0 * half, 1.46, deep),
                    v(0.0, 0.85, 0.0),
                    [0.64, 0.66, 0.65],
                ),
                block(
                    v(2.0 * half + 0.06, 0.06, deep + 0.06),
                    v(0.0, 1.61, 0.0),
                    [0.56, 0.58, 0.57],
                ),
            ];
            for end in [-1.0f32, 1.0] {
                let x = end * (half + 0.006);
                parts.extend([
                    block(
                        v(0.012, 1.3, deep - 0.1),
                        v(x, 0.87, 0.0),
                        [0.6, 0.62, 0.61],
                    ),
                    block(
                        v(0.02, 0.24, deep - 0.22),
                        v(x, 0.4, 0.0),
                        [0.22, 0.23, 0.23],
                    ),
                    block(v(0.03, 0.15, 0.035), v(x, 0.98, 0.2), DARK),
                    block(v(0.02, 0.2, 0.16), v(x, 1.3, -0.1), [0.52, 0.54, 0.53]),
                ]);
            }
            join(parts)
        }
        Item::UtilityPole => {
            let mut parts = vec![
                post(0.14, 10.6, Vec3::ZERO, WOOD),
                block(v(2.4, 0.1, 0.1), v(0.0, 9.7, 0.0), [0.4, 0.33, 0.25]),
                block(v(1.6, 0.09, 0.09), v(0.0, 8.6, 0.0), [0.4, 0.33, 0.25]),
            ];
            for x in [-1.05f32, 0.0, 1.05] {
                parts.push(post(0.04, 0.16, v(x, 9.75, 0.0), [0.75, 0.75, 0.72]));
            }
            join(parts)
        }
        Item::Wires => wires(),
        Item::Hedge => join(vec![
            block(v(1.02, 1.0, 0.75), v(0.0, 0.5, 0.0), [0.15, 0.25, 0.11]),
            block(v(0.98, 0.14, 0.62), v(0.0, 1.06, 0.0), [0.18, 0.3, 0.12]),
        ]),
        Item::Fence => {
            let white = [0.88, 0.87, 0.84];
            let half = FENCE as f32 / 2.0;
            let mut parts = vec![
                block(v(FENCE as f32, 0.07, 0.03), v(0.0, 0.3, 0.02), white),
                block(v(FENCE as f32, 0.07, 0.03), v(0.0, 0.75, 0.02), white),
            ];
            for x in [-half, half] {
                parts.push(block(v(0.09, 1.1, 0.09), v(x, 0.55, 0.0), white));
            }
            // Pickets as their front and back only: their edges are too thin
            // to see, and a box's six faces would triple the fence's cost.
            let pickets = (FENCE / 0.15) as usize;
            let quads: Vec<([Vec3; 4], Vec3)> = (0..pickets)
                .flat_map(|k| {
                    let x = -half + 0.075 + k as f32 * 0.15;
                    let (l, r) = (x - 0.04, x + 0.04);
                    [(-0.02, -Vec3::Z), (0.0, Vec3::Z)].map(|(z, out)| {
                        let at = |x: f32, y: f32| v(x, y, z);
                        let corners = if out.z < 0.0 {
                            [at(r, 0.0), at(l, 0.0), at(l, 0.95), at(r, 0.95)]
                        } else {
                            [at(l, 0.0), at(r, 0.0), at(r, 0.95), at(l, 0.95)]
                        };
                        (corners, out)
                    })
                })
                .collect();
            parts.push(faces(&quads, white));
            join(parts)
        }
    }
}

/// Flat quads, each from its corners counter-clockwise as seen from the
/// side its normal faces, colored `rgb`.
fn faces(quads: &[([Vec3; 4], Vec3)], rgb: Rgb) -> Mesh {
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut indices = Vec::new();
    for (corners, out) in quads {
        let k = positions.len() as u32;
        positions.extend(corners.map(|c| c.to_array()));
        normals.extend([out.to_array(); 4]);
        indices.extend([k, k + 1, k + 2, k, k + 2, k + 3]);
    }
    flat_colored(positions, normals, indices, rgb)
}

/// The attributes every furniture model carries, from positions, normals
/// and triangles, colored `rgb`.
fn flat_colored(
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    indices: Vec<u32>,
    rgb: Rgb,
) -> Mesh {
    let n = positions.len();
    let color = Color::srgb(rgb[0], rgb[1], rgb[2])
        .to_linear()
        .to_f32_array();
    Mesh::new(
        bevy::mesh::PrimitiveTopology::TriangleList,
        bevy::asset::RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0f32; 2]; n])
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vec![color; n])
    .with_inserted_indices(bevy::mesh::Indices::U32(indices))
}

/// Wires a meter long along x, sagging between the insulators of two
/// poles: stretched to the span, they sag the same for every span. Each is
/// a thin three-sided tube, its rings shared between its pieces.
fn wires() -> Mesh {
    const PIECES: u32 = 8;
    const SAG: f32 = 0.55;
    const R: f32 = 0.014;
    let (mut positions, mut normals, mut indices) = (Vec::new(), Vec::new(), Vec::new());
    for (y, z) in [
        (9.85, -1.05f32),
        (9.85, 0.0),
        (9.85, 1.05),
        (8.68, -0.7),
        (8.68, 0.7),
    ] {
        let first = positions.len() as u32;
        for k in 0..=PIECES {
            let t = k as f32 / PIECES as f32;
            let at = Vec3::new(t, y - SAG * 4.0 * t * (1.0 - t), z);
            for j in 0..3 {
                let a = j as f32 * std::f32::consts::TAU / 3.0;
                let out = Vec3::new(0.0, a.cos(), a.sin());
                positions.push((at + out * R).to_array());
                normals.push(out.to_array());
            }
        }
        for k in 0..PIECES {
            for j in 0..3 {
                let (a, b) = (first + 3 * k + j, first + 3 * k + (j + 1) % 3);
                indices.extend([a, b, b + 3, a, b + 3, a + 3]);
            }
        }
    }
    flat_colored(positions, normals, indices, [0.06, 0.06, 0.06])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn models_stand_on_the_ground_facing_the_road() {
        for item in ITEMS {
            let mesh = model(item);
            let Some(bevy::mesh::VertexAttributeValues::Float32x3(p)) =
                mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            else {
                panic!("{item:?} has positions");
            };
            let low = p.iter().map(|q| q[1]).fold(f32::INFINITY, f32::min);
            let high = p.iter().map(|q| q[1]).fold(f32::NEG_INFINITY, f32::max);
            assert!(
                low.abs() < 0.01 || item == Item::Wires,
                "{item:?} starts at {low}"
            );
            assert!(high < 11.0 && high > 0.3, "{item:?} reaches {high}");
        }
    }

    fn flat_tile() -> Tile {
        Tile {
            tx: 0,
            tz: 0,
            terrain: pitstop_map::tile::HeightGrid {
                n: 2,
                cell: 512.0,
                heights: vec![0.0; 4],
            },
            buildings: Vec::new(),
            trees: Vec::new(),
            lights: Vec::new(),
            areas: Vec::new(),
            rails: Vec::new(),
        }
    }

    #[test]
    fn meters_keep_to_the_curb_round_a_bend() {
        let arc = |r: f64| -> Vec<DVec3> {
            let turn = (0..=20).map(|k| f64::from(k) * std::f64::consts::FRAC_PI_2 / 20.0);
            turn.map(|a| DVec3::new(r * a.cos(), 0.0, r * a.sin()))
                .collect()
        };
        let mut graph = pitstop_map::fixtures::grid_city(1);
        let mut parking = |r: f64| {
            let path = arc(r);
            let length = path.windows(2).map(|w| w[0].distance(w[1])).sum::<f64>() as f32;
            graph.lanes.push(pitstop_map::graph::Lane {
                kind: LaneKind::Parking,
                path,
                length,
                ..graph.lanes[0].clone()
            });
            graph.lanes.len() as u32 - 1
        };
        let lanes = vec![parking(55.0), parking(65.0)];
        let half = 5.0 + f64::from(graph.lanes[0].width) / 2.0;
        let street = &mut graph.segments[0];
        street.class = RoadClass::Arterial;
        street.centerline = arc(60.0);
        street.width = half as f32 * 2.0;
        street.lanes_fwd = lanes;
        street.lanes_back.clear();
        let mut out = Vec::new();
        curbs(&graph, &[0], &mut out);
        assert!(out.len() > 10, "{out:?}");
        for p in out {
            let off = (p.at.x.hypot(p.at.z) - 60.0).abs();
            assert!(off > half, "{p:?} stands {off} m from the middle");
        }
    }

    #[test]
    fn side_streets_downtown_have_no_front_yards() {
        let placed = |graph: &RoadGraph| {
            let ids: Vec<SegId> = (0..graph.segments.len() as SegId).collect();
            let mut out = Vec::new();
            walks(&flat_tile(), graph, &ids, &mut out);
            let homes =
                |p: &&Placed| matches!(p.item, Item::Hedge | Item::Fence | Item::UtilityPole);
            (out.len(), out.iter().filter(homes).count())
        };
        let mut graph = pitstop_map::fixtures::grid_city(6);
        for segment in &mut graph.segments {
            segment.class = RoadClass::Residential;
        }
        for node in &mut graph.nodes {
            node.control = Control::None;
        }
        assert!(placed(&graph).1 > 0);
        for node in &mut graph.nodes {
            node.control = Control::Signal(0);
        }
        let (all, homes) = placed(&graph);
        assert!(all > 0 && homes == 0, "{homes} of {all}");
    }

    #[test]
    fn no_pole_stands_in_a_median_or_between_shops() {
        // A street of homes along z = 0, and beside it one more, `gap` from
        // curb to curb, that makes a median of the land between them.
        let mut graph = pitstop_map::fixtures::grid_city(1);
        let line = |z: f64| vec![DVec3::new(40.0, 0.0, z), DVec3::new(240.0, 0.0, z)];
        let mut street = graph.segments[0].clone();
        street.class = RoadClass::Residential;
        street.width = 6.0;
        let mut placed = |gap: Option<f64>, buildings: Vec<Building>| {
            graph.segments.clear();
            // Both ways round, as a hash of the way picks the side.
            for way_id in 0..8 {
                let z = 60.0 + way_id as f64 * 50.0;
                let mut own = street.clone();
                (own.way_id, own.centerline) = (way_id, line(z));
                let mut other = own.clone();
                other.centerline = line(z + gap.unwrap_or(0.0) + 6.0);
                graph.segments.push(own);
                graph.segments.extend(gap.map(|_| other));
            }
            let mut tile = flat_tile();
            tile.buildings = buildings;
            let ids: Vec<SegId> = (0..graph.segments.len() as SegId).collect();
            let mut out = Vec::new();
            walks(&tile, &graph, &ids, &mut out);
            out
        };
        let poles = |out: &[Placed]| {
            let pole = |p: &&Placed| p.item == Item::UtilityPole;
            out.iter().filter(pole).count()
        };
        assert!(poles(&placed(None, Vec::new())) >= 8 * 4);
        let divided = placed(Some(8.0), Vec::new());
        assert!(poles(&divided) > 0);
        for p in &divided {
            // How far past the middle of the first of its two streets.
            let z = (p.at.z - 60.0).rem_euclid(50.0);
            assert!(!(3.0..11.0).contains(&z), "{:?} in a median", p.item);
        }
        // Rows of buildings right behind the walks, on one side or both.
        let row = |height, both: bool| {
            let row = |z: f64| Building {
                footprint: [(30.0, z), (250.0, z), (250.0, z + 12.0), (30.0, z + 12.0)]
                    .map(DVec2::from)
                    .to_vec(),
                base_y: 0.0,
                height,
                kind: BuildingKind::Apartments,
                name: None,
            };
            let streets = (0..8).map(|k| 60.0 + f64::from(k) * 50.0);
            let rows = streets.flat_map(|z| [Some(z + 8.0), both.then_some(z - 20.0)]);
            rows.flatten().map(row).collect::<Vec<Building>>()
        };
        assert_eq!(poles(&placed(None, row(20.0, true))), 0);
        assert!(poles(&placed(None, row(20.0, false))) > 0);
        assert!(poles(&placed(None, row(6.0, true))) > 0);
    }

    #[test]
    fn only_homes_have_hedges_and_fences() {
        let mut graph = pitstop_map::fixtures::grid_city(1);
        for segment in &mut graph.segments {
            segment.class = RoadClass::Residential;
        }
        let ids: Vec<SegId> = (0..graph.segments.len() as SegId).collect();
        let mut tile = flat_tile();
        let mut yards = |kind, name: Option<&str>| {
            tile.buildings = vec![Building {
                footprint: [(20.0, 0.0), (29.0, 0.0), (29.0, 9.0), (20.0, 9.0)]
                    .map(DVec2::from)
                    .to_vec(),
                base_y: 0.0,
                height: 6.0,
                kind,
                name: name.map(String::from),
            }];
            let placed = place(&tile, &graph, &ids, &[]);
            let yard = |p: &&Placed| matches!(p.item, Item::Hedge | Item::Fence);
            // The home is behind it, not across the street, where it is known.
            for p in placed.iter().filter(yard) {
                let away = DVec2::new(p.yaw.sin(), p.yaw.cos());
                let (at, home) = (flat(p.at), DVec2::new(24.5, 4.5) - flat(p.at));
                let back = at + away * YARD;
                let known = tile_of(back.x, back.y) == (0, 0);
                assert!(!known || home.dot(away) > -9.0, "none behind {at}");
            }
            placed.iter().filter(yard).count()
        };
        assert!(yards(BuildingKind::House, None) > 0);
        assert_eq!(yards(BuildingKind::Civic, None), 0);
        assert_eq!(yards(BuildingKind::Unknown, Some("A museum")), 0);
    }

    #[test]
    fn no_front_yard_backs_onto_a_freeway() {
        let mut graph = pitstop_map::fixtures::grid_city(1);
        for segment in &mut graph.segments {
            segment.class = RoadClass::Residential;
        }
        let ids: Vec<SegId> = (0..graph.segments.len() as SegId).collect();
        let yards = |graph: &RoadGraph| {
            let mut out = Vec::new();
            walks(&flat_tile(), graph, &ids, &mut out);
            out.retain(|p| matches!(p.item, Item::Hedge | Item::Fence));
            out
        };
        let before = yards(&graph);
        // A freeway beyond each side of the block, 25 m out from its streets.
        let edge = graph.nodes.iter().map(|n| n.pos.x).fold(0.0, f64::max);
        let out = edge + 25.0;
        let mut freeway = graph.segments[0].clone();
        freeway.class = RoadClass::Motorway;
        freeway.width = 16.0;
        for (a, b) in [
            ((-out, -out), (out, -out)),
            ((out, -out), (out, out)),
            ((out, out), (-out, out)),
            ((-out, out), (-out, -out)),
        ] {
            let mut side = freeway.clone();
            side.centerline = vec![DVec3::new(a.0, 0.0, a.1), DVec3::new(b.0, 0.0, b.1)];
            graph.segments.push(side);
        }
        let after = yards(&graph);
        let outside = |p: &&Placed| p.at.x.abs().max(p.at.z.abs()) > edge;
        assert!(before.iter().any(|p| outside(&p)));
        assert_eq!(after.iter().filter(outside).count(), 0);
        let inside = before.iter().filter(|p| !outside(p)).count();
        assert!(inside > 0);
        assert_eq!(after.len(), inside);
    }

    /// Where a junction's cabinet stands is clear of the landings at each
    /// street's crosswalk; a drive or mall laid over it sends it to another
    /// corner, clear of the drive and its sides, until none is left.
    #[test]
    fn a_cabinet_stands_past_the_crosswalks_and_out_of_every_mouth() {
        let mut graph = pitstop_map::fixtures::shaped_city(2);
        let id = graph
            .nodes
            .iter()
            .position(|n| matches!(n.control, Control::Signal(_)))
            .unwrap() as NodeId;
        let cabinet = |graph: &RoadGraph| {
            let placed = place(&flat_tile(), graph, &[], &[id]);
            placed.into_iter().find(|p| p.item == Item::Cabinet)
        };
        let mut spots = Vec::new();
        while let Some(c) = cabinet(&graph) {
            let p = flat(c.at);
            assert!(!on_landing(&graph, id, p), "{p} on a landing");
            assert!(graph.driveways.iter().all(|d| !in_mouth(d, p)), "{p}");
            assert!(spots.iter().all(|q: &DVec2| q.distance(p) > 3.0), "{p}");
            spots.push(p);
            // A mall's mouth over it, from the road's middle inward.
            let right = DVec3::new(c.yaw.sin(), 0.0, c.yaw.cos());
            let at = DVec3::new(p.x, 0.0, p.y);
            graph.driveways.push(Driveway {
                from: at - right * 8.0,
                to: at + right * 4.0,
                width: 4.0,
            });
        }
        assert!(spots.len() >= 2, "{spots:?}");
    }

    /// Lawns behind every walk round the junction take the cabinet to the
    /// back of its walk; buildings on them, or no lawn, to the curb.
    #[test]
    fn a_cabinet_backs_onto_open_ground_else_keeps_to_the_curb() {
        let graph = pitstop_map::fixtures::shaped_city(2);
        let id = graph
            .nodes
            .iter()
            .position(|n| matches!(n.control, Control::Signal(_)))
            .unwrap() as NodeId;
        let mut tile = flat_tile();
        let cabinet = |tile: &Tile| {
            let placed = place(tile, &graph, &[], &[id]);
            placed
                .into_iter()
                .find(|p| p.item == Item::Cabinet)
                .unwrap()
        };
        let node = graph.nodes[id as usize].pos;
        let block = |sx: f64, sz: f64| {
            let at = |x: f64, z: f64| DVec2::new(node.x + sx * x, node.z + sz * z);
            vec![at(6.1, 6.1), at(60.0, 6.1), at(60.0, 60.0), at(6.1, 60.0)]
        };
        let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
        let bare = cabinet(&tile);
        for (sx, sz) in corners {
            tile.areas.push(Area {
                kind: AreaKind::Grass,
                outline: block(sx, sz),
                name: None,
            });
        }
        let open = cabinet(&tile);
        for (sx, sz) in corners {
            tile.buildings.push(pitstop_map::tile::Building {
                footprint: block(sx, sz),
                base_y: 0.0,
                height: 10.0,
                kind: Default::default(),
                name: None,
            });
        }
        let walled = cabinet(&tile);
        // Its middle from the curb: the road is 6.6 m wide, its walk 2.7.
        let from_curb = |c: &Placed| {
            let p = flat(c.at) - DVec2::new(node.x, node.z);
            p.x.abs().min(p.y.abs()) - 3.3
        };
        assert!(from_curb(&open) > 1.9, "{}", from_curb(&open));
        assert!(from_curb(&walled) < 0.9, "{}", from_curb(&walled));
        assert!(from_curb(&bare) < 0.9, "{}", from_curb(&bare));
    }

    /// On the map pack at `PITSTOP_PACK`, with the campus's driveways, no
    /// signal cabinet stands on a crosswalk's landing, in a mouth or by a
    /// stop. Run with `PITSTOP_PACK=<pack> cargo test -p pitstop-game
    /// cabinets_on_the_map -- --ignored --nocapture`.
    #[test]
    #[ignore = "needs the downtown pack"]
    fn cabinets_on_the_map_stand_clear() {
        use crate::world::WorldSource;
        let pack = pitstop_map::pack::Pack::open(std::env::var("PITSTOP_PACK").unwrap()).unwrap();
        let grounds = crate::world::campus::Grounds::new(pack);
        let graph = grounds.graph();
        let mut tiles = std::collections::HashMap::new();
        let mut footprints = std::collections::HashMap::new();
        let (mut signals, mut placed, mut next_door) = (0, 0, 0);
        for (id, node) in graph.nodes.iter().enumerate() {
            if !matches!(node.control, Control::Signal(_)) {
                continue;
            }
            signals += 1;
            let key = pitstop_map::tile::tile_of(node.pos.x, node.pos.z);
            let tile = tiles
                .entry(key)
                .or_insert_with(|| grounds.tile(key.0, key.1).unwrap_or_else(flat_tile));
            let all = place(tile, &graph, &node.segments, &[id as NodeId]);
            let Some(c) = all.iter().find(|p| p.item == Item::Cabinet) else {
                continue;
            };
            placed += 1;

            let p = flat(c.at);
            assert!(!on_landing(&graph, id as NodeId, p), "{p} on a landing");
            assert!(graph.driveways.iter().all(|d| !in_mouth(d, p)), "{p}");
            // Out of the walls of its tile's buildings; those of the tiles
            // round it, which its own does not hold, are only counted.
            for x in key.0 - 1..=key.0 + 1 {
                for z in key.1 - 1..=key.1 + 1 {
                    let near = footprints.entry((x, z)).or_insert_with(|| {
                        grounds.tile(x, z).map(|t| t.buildings).unwrap_or_default()
                    });
                    for b in near.iter() {
                        let f = &b.footprint;
                        let edge = (0..f.len()).map(|k| {
                            let (a, b) = (f[k], f[(k + 1) % f.len()]);
                            let t = ((p - a).dot(b - a) / (b - a).length_squared()).clamp(0.0, 1.0);
                            p.distance(a + (b - a) * t)
                        });
                        let gap = edge.fold(f64::INFINITY, f64::min);
                        let into = inside(std::slice::from_ref(f), p) || gap < CABINET[1];
                        assert!(!into || (x, z) != key, "{p} in a wall");
                        if into {
                            println!("{p} in a wall of a building of tile {x},{z}");
                            next_door += 1;
                        }
                    }
                }
            }
            for q in all.iter().filter(|q| q.item == Item::Shelter) {
                assert!(flat(q.at).distance(p) > STOP_CLEAR, "{p} at a stop");
            }
        }
        println!(
            "{placed} of {signals} signalized junctions have a cabinet; {next_door} stand in the \
             walls of a building the next tile holds"
        );
        assert!(placed * 10 > signals * 8);
    }

    #[test]
    fn posts_turn_with_the_piece() {
        let shelter = Placed {
            item: Item::Shelter,
            at: DVec3::new(10.0, 0.0, 20.0),
            yaw: std::f64::consts::FRAC_PI_2,
            length: 1.0,
        };
        // Turned a quarter left, its length runs north and south.
        let posts = posts(&[shelter]);
        assert!(posts.iter().all(|(p, _)| (p.x - 10.0).abs() < 1.0));
        let reach = posts.iter().map(|(p, _)| (p.y - 20.0).abs());
        assert!(reach.fold(0.0, f64::max) > 2.0);
    }
}
