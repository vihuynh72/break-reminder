//! Finds a place on the road for the car: which stretches of lane suit,
//! best first, and whether the car can stand on one and drive on.

use crate::car::ROADSIDE;
use crate::ground::WorldGround;
use crate::route;
use crate::session::Spot;
use bevy::math::{DQuat, DVec2, DVec3};
use pitstop_core::ground::{Ground, Surface};
use pitstop_map::graph::{ConnId, LaneId, LaneKind, RoadClass, RoadGraph, SegId, Turn};
use pitstop_map::index::LaneIndex;
use pitstop_traffic::Vehicle;
use pitstop_vehicle::{collide, Assists, Car, CarSpec, Controls};
use std::collections::HashMap;

/// Places are looked at this far apart along a lane, and this far from its
/// ends, where the junctions are, m.
const EVERY: f64 = 8.0;
const FROM_END: f64 = 12.0;
/// A car put back on the road stays on its own street or carriageway, facing
/// the way it goes, wherever that is clear up to this far ahead or else
/// behind, m.
const KEEP: f64 = 150.0;
/// Otherwise a place is as good as one this much further away when it is,
/// m: a freeway's main lane, or a street where a freeway or a ramp is
/// wanted; a ramp where none is, a lane that leads nowhere else, steeper than
/// `STEEP`, a drive or an alley, on another level than the car, facing back
/// the way it came, not in a street's right-hand lane, or where it was put
/// last and has not left; and for each unit of slope.
const FREEWAY: f64 = 1_000.0;
const OFF_FREEWAY: f64 = 60.0;
const RAMP: f64 = 2_000.0;
const DEAD_END: f64 = 500.0;
const HILL: f64 = 500.0;
const SERVICE: f64 = 40.0;
const OTHER_LEVEL: f64 = 60.0;
const BACK: f64 = 300.0;
const OUTSIDE_RIGHT: f64 = 10.0;
const AGAIN: f64 = 200.0;
const SLOPE: f64 = 1_000.0;
const STEEP: f64 = 0.1;
/// Heights further apart than this are different levels, m.
const LEVEL: f64 = 3.0;
/// A freeway lane this close to a point is what was asked for there, m.
const ON: f64 = 20.0;
/// Around the place last put down at, `AGAIN` holds, m.
const SAME: f64 = 40.0;

/// Room to either side and end of the car, m, and how far down the road it
/// must find the way clear, looked at every `STEP`.
const ROOM: f64 = 0.3;
pub const AHEAD: f64 = 35.0;
const STEP: f64 = 3.0;
/// The same straight ahead on a freeway or a ramp, for a place picked for the
/// player, who may not be ready to steer, m.
pub const FAR: f64 = 70.0;
/// Off a start it looks for a step in the ground too, this high within this
/// far, m: no street is as steep.
const BUMP: f64 = 0.1;
const FINE: f64 = 0.25;
/// The cosine of the sharpest bend to face on that way.
const SHARP: f64 = 0.5;
/// Traffic keeps this far ahead and behind, m, and those behind the way
/// they go in `REACT` s more.
const TRAFFIC: f64 = 12.0;
const REACT: f64 = 1.5;
/// A deck lower than this over the road counts, m.
const OVERHEAD: f64 = 40.0;
/// A car at the curb is back in its lane this much further on, m.
const PULL_OUT: f64 = 12.0;
/// Further above its lane than this it stands on a ledge, and grounds itself
/// driving off, m.
const LEDGE: f64 = 0.3;
/// Places tried on their wheels at once.
const TRIES: usize = 24;

/// What a place is wanted for.
#[derive(Clone, Copy, Debug, Default)]
pub struct Want {
    /// Near this ground point, `(x, z)`.
    pub at: DVec2,
    /// For a car put back on the road: its height and yaw.
    pub from: Option<(f64, f64)>,
    /// On a freeway's main lanes rather than the streets.
    pub freeway: bool,
    /// On a ramp rather than either.
    pub ramp: bool,
    /// Where it was put last, and has not got away from.
    pub avoid: Option<DVec2>,
}

/// A place on a lane, `along` meters from its start.
#[derive(Clone, Copy, Debug)]
pub struct Place {
    pub spot: Spot,
    /// On the street the car is on, facing its way (see `KEEP`).
    pub own: bool,
    lane: LaneId,
    along: f64,
}

impl Place {
    /// The name of its street, empty where it has none.
    pub fn street<'a>(&self, graph: &'a RoadGraph) -> &'a str {
        &graph.segments[graph.lanes[self.lane as usize].segment as usize].name
    }
}

pub fn flat(p: DVec3) -> DVec2 {
    DVec2::new(p.x, p.z)
}

/// The drive lanes within `ON` meters of `at`, on the level of `height` where
/// one is given: how far away each is, and how far along it that is.
fn near(
    graph: &RoadGraph,
    at: DVec2,
    height: Option<f64>,
) -> impl Iterator<Item = (f64, LaneId, f64)> + '_ {
    let lanes = graph.lanes_near(at - ON, at + ON).into_iter();
    let lanes = lanes.map(|id| (id, &graph.lanes[id as usize]));
    let lanes = lanes.filter(|(_, l)| l.kind == LaneKind::Drive);
    lanes.filter_map(move |(id, lane)| {
        let (mut best, mut start) = ((ON, None), 0.0);
        for w in lane.path.windows(2) {
            let (a, b) = (flat(w[0]), flat(w[1]));
            let length = a.distance(b);
            let t = ((at - a).dot(b - a) / (length * length).max(1e-9)).clamp(0.0, 1.0);
            let away = at.distance(a.lerp(b, t));
            if away < best.0 && height.is_none_or(|y| (w[0].y - y).abs() < LEVEL) {
                best = (away, Some(start + t * length));
            }
            start += length;
        }
        best.1.map(|along| (best.0, id, along))
    })
}

/// What the drive lane nearest `at`, within `ON` meters, belongs to: of those
/// on the level of `height` where one is given.
pub fn class_at(graph: &RoadGraph, at: DVec2, height: Option<f64>) -> Option<RoadClass> {
    let nearest = near(graph, at, height).min_by(|a, b| a.0.total_cmp(&b.0));
    nearest.map(|(_, lane, _)| class(graph, lane))
}

fn class(graph: &RoadGraph, lane: LaneId) -> RoadClass {
    graph.segments[graph.lanes[lane as usize].segment as usize].class
}

/// The lanes of a segment that run one way.
type Side = (SegId, bool);

/// The street a car at `at`, at the height and yaw `from`, is on, followed
/// straight on and back the way it came for `KEEP`: where each stretch of it
/// starts, m ahead of the car, and the way it goes at the car. Its side is
/// the one the car faces along, or the only one of a one-way road; where
/// streets cross, the street is the one it faces along.
fn own_street(
    graph: &RoadGraph,
    at: DVec2,
    from: (f64, f64),
) -> Option<(HashMap<Side, f64>, DVec3)> {
    let (height, yaw) = from;
    let facing = DQuat::from_rotation_y(yaw) * DVec3::NEG_Z;
    let dir = |lane: LaneId, along| route::at(&graph.lanes[lane as usize].path, along).1;
    let against = |&(away, lane, along): &(f64, LaneId, f64)| {
        let oneway = graph.segments[graph.lanes[lane as usize].segment as usize].oneway;
        let faced = dir(lane, along).dot(facing);
        // A car the wrong way round on a one-way road is still on it; in a
        // junction, that is the other half of a divided street.
        let on_it = oneway && away < ROADSIDE;
        away + ON * (1.0 - if on_it { faced.abs() } else { faced })
    };
    let (_, lane, along) =
        near(graph, at, Some(height)).min_by(|a, b| against(a).total_cmp(&against(b)))?;
    let side = |lane: LaneId| {
        let l = &graph.lanes[lane as usize];
        (l.segment, l.forward)
    };
    let length = |lane: LaneId| f64::from(graph.lanes[lane as usize].length);
    let mut street = HashMap::from([(side(lane), -along)]);
    // Of the ways straight on, the one that stays the same road.
    let named = |k: LaneId| &graph.segments[graph.lanes[k as usize].segment as usize].name;
    let other = |k: LaneId| {
        (
            class(graph, k) != class(graph, lane),
            named(k) != named(lane),
        )
    };
    let lanes = |lane: LaneId| {
        let l = &graph.lanes[lane as usize];
        let segment = &graph.segments[l.segment as usize];
        if l.forward {
            &segment.lanes_fwd
        } else {
            &segment.lanes_back
        }
    };
    let conn = |c: ConnId| &graph.connections[c as usize];
    let (mut last, mut start) = (lane, -along);
    while start + length(last) < KEEP {
        let on = lanes(last).iter();
        let on = on.flat_map(|&k| graph.lanes[k as usize].outgoing.iter().copied());
        let on = on.filter(|&c| conn(c).turn == Turn::Straight);
        let Some(on) = on.min_by_key(|&c| (other(conn(c).to), c)).map(conn) else {
            break;
        };
        start += length(last) + f64::from(on.length);
        last = on.to;
        if street.contains_key(&side(last)) {
            break;
        }
        street.insert(side(last), start);
    }
    let (mut first, mut start) = (lane, -along);
    while start > -KEEP {
        let into = lanes(first).iter().flat_map(|&k| route::into(graph, k));
        let into = into.filter(|&c| conn(c).turn == Turn::Straight);
        let Some(into) = into.min_by_key(|&c| (other(conn(c).from), c)).map(conn) else {
            break;
        };
        first = into.from;
        start -= length(first) + f64::from(into.length);
        if street.contains_key(&side(first)) {
            break;
        }
        street.insert(side(first), start);
    }
    Some((street, dir(lane, along)))
}

/// The places on drive lanes that suit `want`, best first. `dead_ends` marks
/// the lanes that lead nowhere (`pitstop_traffic::dead_ends`).
pub fn places(graph: &RoadGraph, dead_ends: &[bool], want: &Want) -> Vec<Place> {
    let own = want.from.and_then(|from| own_street(graph, want.at, from));
    // Those on its own street ahead first, then behind, then all others.
    let mut found: Vec<((u8, f64), Place)> = Vec::new();
    // Outward until no place further out could be better.
    for reach in [1_000.0, 4_000.0, f64::INFINITY] {
        found.clear();
        for id in graph.lanes_near(want.at - reach, want.at + reach) {
            let lane = &graph.lanes[id as usize];
            let length = f64::from(lane.length);
            let far = lane.kind != LaneKind::Drive
                || length < 2.0 * FROM_END
                || flat(lane.path[0]).distance(want.at) > reach + length;
            if far {
                continue;
            }
            let segment = &graph.segments[lane.segment as usize];
            let side = if lane.forward {
                &segment.lanes_fwd
            } else {
                &segment.lanes_back
            };
            let drives = |&&k: &&LaneId| graph.lanes[k as usize].kind == LaneKind::Drive;
            let mut cost = match segment.class {
                RoadClass::Ramp if want.ramp => 0.0,
                RoadClass::Ramp => RAMP,
                RoadClass::Motorway if want.freeway => 0.0,
                RoadClass::Motorway => FREEWAY,
                _ if want.freeway || want.ramp => OFF_FREEWAY,
                RoadClass::Service => SERVICE,
                _ => 0.0,
            };
            if dead_ends[id as usize] {
                cost += DEAD_END;
            }
            let freeway = segment.class == RoadClass::Motorway;
            let suits = segment.class != RoadClass::Ramp && freeway == want.freeway;
            let start = own.as_ref().filter(|_| suits);
            let start = start.and_then(|(street, _)| street.get(&(lane.segment, lane.forward)));
            if side.iter().filter(drives).next_back() != Some(&id) {
                // On a freeway the others are no place to stand.
                if freeway {
                    continue;
                }
                cost += OUTSIDE_RIGHT;
            }
            let n = ((length - 2.0 * FROM_END) / EVERY) as usize;
            for along in (0..=n).map(|i| FROM_END + i as f64 * EVERY) {
                let (pos, dir) = route::at(&lane.path, along);
                let distance = flat(pos).distance(want.at);
                if distance > reach {
                    continue;
                }
                let yaw = route::yaw_of(dir);
                let mut cost = cost + distance + SLOPE * dir.y.abs();
                let again = want.avoid.is_some_and(|p| p.distance(flat(pos)) < SAME);
                let steep = dir.y.abs() > STEEP;
                if steep {
                    cost += HILL;
                }
                if let Some((y, was)) = want.from {
                    if (pos.y - y).abs() > LEVEL {
                        cost += OTHER_LEVEL;
                    }
                    let went = own
                        .as_ref()
                        .map_or(DQuat::from_rotation_y(was) * DVec3::NEG_Z, |(_, dir)| *dir);
                    if dir.dot(went) < 0.0 {
                        if want.freeway && freeway {
                            continue;
                        }
                        cost += BACK;
                    }
                }
                if again {
                    cost += AGAIN;
                }
                let ahead = start.map(|s| s + along).filter(|_| !steep && !again);
                let rank = match ahead {
                    Some(m) if (0.0..KEEP).contains(&m) => 0,
                    Some(m) if (-KEEP..0.0).contains(&m) => 1,
                    _ => 2,
                };
                let place = Place {
                    spot: Spot { pos, yaw },
                    own: rank < 2,
                    lane: id,
                    along,
                };
                found.push(((rank, cost), place));
            }
        }
        if found.iter().any(|((_, cost), _)| *cost <= reach) {
            break;
        }
    }
    found.sort_by(|((a, m), _), ((b, n), _)| a.cmp(b).then(m.total_cmp(n)));
    found.into_iter().map(|(_, place)| place).collect()
}

/// The car standing at the best of `places`: on its own street before any
/// other, and there where the road is clear straight ahead before where it
/// bends. For a place `picked` for the player that is `FAR` ahead first.
pub fn best(
    world: &WorldGround,
    graph: &RoadGraph,
    spec: &CarSpec,
    cars: &[Vehicle],
    places: &[Place],
    picked: bool,
) -> Option<Car> {
    let looks = &[FAR, AHEAD, 0.0][usize::from(!picked)..];
    [true, false].into_iter().find_map(|own| {
        looks.iter().find_map(|&ahead| {
            let places = places.iter().filter(|p| p.own == own);
            pick(world, graph, spec, cars, places, ahead)
        })
    })
}

/// The first of `places` where the car can stand and drive on, with the road
/// clear straight ahead too for `ahead` meters, on a street no more than
/// `AHEAD`, and the car standing there on its wheels.
pub fn pick<'a>(
    world: &WorldGround,
    graph: &RoadGraph,
    spec: &CarSpec,
    cars: &[Vehicle],
    places: impl IntoIterator<Item = &'a Place>,
    ahead: f64,
) -> Option<Car> {
    let look = |p: &Place| match class(graph, p.lane) {
        RoadClass::Motorway | RoadClass::Ramp => ahead,
        _ => ahead.min(AHEAD),
    };
    places
        .into_iter()
        .filter_map(|p| Some((look(p), open(world, graph, spec, cars, p)?)))
        .filter(|(ahead, spot)| straight_ahead(world, spec, *spot, *ahead))
        .map(|(_, spot)| spot)
        .take(TRIES)
        .find_map(|spot| stand(world, spec, spot, true))
}

/// `place` on the ground there, if it is paved and level under the car, with
/// no deck over it and nothing in the way of the car or of the road ahead.
fn open(
    world: &WorldGround,
    graph: &RoadGraph,
    spec: &CarSpec,
    cars: &[Vehicle],
    place: &Place,
) -> Option<Spot> {
    let Spot { pos, yaw } = place.spot;
    let ground = world.ground.contact(pos.x, pos.z, pos.y)?;
    let top = world.ground.contact(pos.x, pos.z, pos.y + OVERHEAD)?;
    if (ground.height - pos.y).abs() > 1.0 || top.height > ground.height + 2.0 {
        return None;
    }
    let here = Spot {
        pos: pos.with_y(ground.height),
        yaw,
    };
    let fwd = DVec2::new(-yaw.sin(), -yaw.cos());
    let blocked = cars.iter().any(|v| {
        let to = flat(v.pos) - flat(pos);
        let (ahead, aside) = (to.dot(fwd), to.dot(fwd.perp()).abs());
        let with = (v.yaw - yaw).cos().max(0.0);
        let behind = TRAFFIC + v.speed * with * REACT;
        (v.pos.y - pos.y).abs() < LEVEL
            && aside < 3.0
            && ahead < TRAFFIC + f64::from(v.length) / 2.0
            && ahead > -behind - f64::from(v.length) / 2.0
    });
    if blocked || !fits(world, spec, here, true) {
        return None;
    }
    // Down the lane, and straight on where it ends, but not back round.
    let mut lane = place.lane;
    let mut way = graph.lanes[lane as usize].path.clone();
    let mut length = f64::from(graph.lanes[lane as usize].length);
    let end = place.along + AHEAD;
    while length < end {
        let on = route::next(graph, lane, 0).filter(|c| c.turn != Turn::UTurn)?;
        lane = on.to;
        let next = &graph.lanes[lane as usize];
        way.extend(on.path.iter().chain(&next.path));
        length += f64::from(on.length + next.length);
    }
    let (mut along, mut y) = (place.along + STEP, ground.height);
    while along <= end {
        let (pos, dir) = route::at(&way, along);
        y = world.ground.contact(pos.x, pos.z, y)?.height;
        let there = Spot {
            pos: pos.with_y(y),
            yaw: route::yaw_of(dir),
        };
        let bends = (there.yaw - yaw).cos() < SHARP;
        if bends || !fits(world, spec, there, true) {
            return None;
        }
        along += STEP;
    }
    Some(here)
}

/// Whether the car at `spot` has ground on one level under all of it, `paved`
/// where asked, and `ROOM` to every wall and post.
pub fn fits(world: &WorldGround, spec: &CarSpec, spot: Spot, paved: bool) -> bool {
    let Spot { pos, yaw } = spot;
    let fwd = DVec2::new(-yaw.sin(), -yaw.cos());
    let middle = flat(pos) - fwd * spec.box_offset;
    let local = |p: DVec2| DVec2::new((p - middle).dot(fwd.perp()), (p - middle).dot(fwd));
    let half = spec.half_extents;
    // The wheels stand just inside the corners.
    let corners = [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)]
        .map(|(x, z)| middle + fwd.perp() * x * (half.x - 0.1) + fwd * z * (half.y - 0.6));
    let ground = corners.map(|p| world.ground.contact(p.x, p.y, pos.y));
    let stands = ground.iter().all(|c| {
        c.is_some_and(|c| {
            (c.height - pos.y).abs() < 0.5 && (!paved || c.surface == Surface::Asphalt)
        })
    });
    let reach = half.length() + ROOM;
    let hits = |w: &collide::Wall| {
        w.meets(pos.y) && crosses(local(w.a), local(w.b), half + DVec2::splat(ROOM))
    };
    let touches = |p: &collide::Post| {
        let gap = (local(p.at).abs() - half).max(DVec2::ZERO).length();
        p.meets(pos.y) && gap < p.radius + ROOM
    };
    stands
        && !world.walls_near(middle.x, middle.y, reach).iter().any(hits)
        && !world
            .posts_near(middle.x, middle.y, reach)
            .iter()
            .any(touches)
}

/// Whether nothing stands in the way of a car at the curb at `spot` pulling
/// out into the lane beside it.
pub fn way_out(
    world: &WorldGround,
    lanes: &LaneIndex,
    graph: &RoadGraph,
    spec: &CarSpec,
    spot: Spot,
) -> bool {
    let Some((lane, along)) = lanes.nearest(spot.pos, spot.yaw) else {
        return false;
    };
    let path = &graph.lanes[lane as usize].path;
    let beside = |s: f64| route::at(path, f64::from(along) + s);
    let aside = spot.pos - beside(0.0).0;
    aside.y.abs() < LEDGE
        && (1..=4).all(|k| {
            let part = f64::from(k) / 4.0;
            let (pos, dir) = beside(part * PULL_OUT);
            let there = Spot {
                pos: world.settle(pos + aside * (1.0 - part)),
                yaw: route::yaw_of(dir),
            };
            fits(world, spec, there, false)
        })
}

/// Whether a wall or a post stands in the way of the car at `spot` within
/// `reach` m of its nose, or against it.
pub fn blocked(world: &WorldGround, spec: &CarSpec, spot: Spot, reach: f64) -> bool {
    const AGAINST: f64 = 0.3;
    let Spot { pos, yaw } = spot;
    let fwd = DVec2::new(-yaw.sin(), -yaw.cos());
    let half = DVec2::new(spec.half_extents.x, (reach + AGAINST) / 2.0);
    let nose = spec.half_extents.y - spec.box_offset;
    let middle = flat(pos) + fwd * (nose - AGAINST + half.y);
    let local = |p: DVec2| DVec2::new((p - middle).dot(fwd.perp()), (p - middle).dot(fwd));
    let hits = |w: &collide::Wall| w.meets(pos.y) && crosses(local(w.a), local(w.b), half);
    let touches = |p: &collide::Post| {
        let gap = (local(p.at).abs() - half).max(DVec2::ZERO).length();
        p.meets(pos.y) && gap < p.radius
    };
    let (x, z, near) = (middle.x, middle.y, half.length());
    world.walls_near(x, z, near).iter().any(hits)
        || world.posts_near(x, z, near).iter().any(touches)
}

/// Whether a car at `spot` driven off without steering stays on the road and
/// clear of everything for `ahead` meters, with no step in the ground on the
/// way.
pub fn straight_ahead(world: &WorldGround, spec: &CarSpec, spot: Spot, ahead: f64) -> bool {
    let fwd = DQuat::from_rotation_y(spot.yaw) * DVec3::NEG_Z;
    let mut pos = spot.pos;
    let mut smooth = |k: usize| {
        let last = pos;
        pos = world.settle(spot.pos.with_y(last.y) + fwd * FINE * k as f64);
        (pos.y - last.y).abs() < BUMP && {
            let whole = k % (STEP / FINE) as usize == 0;
            !whole || fits(world, spec, Spot { pos, ..spot }, true)
        }
    };
    (0..=(ahead / FINE) as usize).all(|k| smooth(k))
}

/// Whether the segment from `a` to `b` reaches into the box round the origin
/// with half extents `half`.
fn crosses(a: DVec2, b: DVec2, half: DVec2) -> bool {
    let d = b - a;
    let (mut from, mut to) = (0.0_f64, 1.0_f64);
    for (a, d, half) in [(a.x, d.x, half.x), (a.y, d.y, half.y)] {
        if d.abs() < 1e-12 {
            if a.abs() >= half {
                return false;
            }
            continue;
        }
        let (s, t) = ((-half - a) / d, (half - a) / d);
        (from, to) = (from.max(s.min(t)), to.min(s.max(t)));
    }
    from < to
}

/// The car at rest at `spot`, once it has stood there a second braked: none
/// if it does not stay there, upright on all four wheels, on the road where
/// `paved`.
pub fn stand(world: &WorldGround, spec: &CarSpec, spot: Spot, paved: bool) -> Option<Car> {
    const DT: f64 = 1.0 / 60.0;
    let mut car = Car::new(spec.clone(), spot.pos, spot.yaw);
    let hold = Controls {
        brake: 1.0,
        handbrake: true,
        ..Default::default()
    };
    let reach = spec.half_extents.length() + 1.0;
    let (walls, posts) = (
        world.walls_near(spot.pos.x, spot.pos.z, reach),
        world.posts_near(spot.pos.x, spot.pos.z, reach),
    );
    for _ in 0..60 {
        car.step(DT, &hold, &Assists::default(), &world.ground);
        collide::resolve_static(&mut car, &walls);
        collide::resolve_posts(&mut car, &posts);
    }
    let t = car.telemetry();
    let stays = t.pos.distance(spot.pos) < 0.5 && t.speed < 0.2;
    let upright = (t.rot * DVec3::Y).y > 0.9;
    let wheels = t.wheels.iter().all(|w| {
        let ground = world.ground.contact(w.center.x, w.center.z, w.center.y);
        w.contact && w.load > 0.0 && ground.is_some_and(|c| !paved || c.surface == Surface::Asphalt)
    });
    (stays && upright && wheels).then_some(car)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rescue::tests::{city, ALL};
    use pitstop_map::{fixtures::grid_city, tile::Building};

    #[test]
    fn a_line_crosses_a_box_only_where_it_enters_it() {
        let half = DVec2::new(1.0, 2.0);
        let crosses = |ax, ay, bx, by| super::crosses(DVec2::new(ax, ay), DVec2::new(bx, by), half);
        assert!(crosses(-5.0, 0.0, 5.0, 0.0) && crosses(0.0, 0.0, 0.1, 0.1));
        assert!(!crosses(-5.0, 2.1, 5.0, 2.1) && !crosses(1.1, -9.0, 1.1, 9.0));
        // Past a corner, and short of the box.
        assert!(!crosses(0.5, 3.0, 2.5, 1.0) && !crosses(-5.0, 0.0, -1.1, 0.0));
    }

    #[test]
    fn streets_come_before_freeways_and_ramps_unless_a_freeway_is_asked_for() {
        // The street at z = -180 a ramp, the one at z = -60 a freeway.
        let mut graph = grid_city(3);
        let row = |s: &pitstop_map::graph::Segment, z: f64| {
            s.centerline.iter().all(|p| (p.z - z).abs() < 1.0)
        };
        for s in &mut graph.segments {
            if row(s, -180.0) {
                s.class = RoadClass::Ramp;
            } else if row(s, -60.0) {
                s.class = RoadClass::Motorway;
            }
        }
        let dead_ends = vec![false; graph.lanes.len()];
        let class = |p: &Place| {
            let lane = &graph.lanes[p.lane as usize];
            graph.segments[lane.segment as usize].class
        };
        let first = |at: DVec2, freeway: bool| {
            let want = Want {
                at,
                freeway,
                ..Default::default()
            };
            places(&graph, &dead_ends, &want)[0]
        };
        let (ramp, freeway) = (DVec2::new(-120.0, -180.0), DVec2::new(-120.0, -60.0));
        for at in [ramp, freeway] {
            let place = first(at, false);
            assert!(!matches!(
                class(&place),
                RoadClass::Ramp | RoadClass::Motorway
            ));
            assert!(flat(place.spot.pos).distance(at) < 90.0);
        }
        assert_eq!(class_at(&graph, freeway, None), Some(RoadClass::Motorway));
        assert_eq!(class_at(&graph, ramp, None), Some(RoadClass::Ramp));
        assert_eq!(class_at(&graph, freeway, Some(10.0)), None);
        let want = Want {
            at: ramp,
            ramp: true,
            ..Default::default()
        };
        let place = places(&graph, &dead_ends, &want)[0];
        assert_eq!(class(&place), RoadClass::Ramp);
        assert!(flat(place.spot.pos).distance(ramp) < 10.0);
        let place = first(freeway, true);
        assert_eq!(class(&place), RoadClass::Motorway);
        assert!(flat(place.spot.pos).distance(freeway) < 10.0);
        // Where it was just put and did not get away from: somewhere else.
        let want = Want {
            at: freeway,
            freeway: true,
            avoid: Some(flat(place.spot.pos)),
            ..Default::default()
        };
        let other = places(&graph, &dead_ends, &want)[0];
        assert!(flat(other.spot.pos).distance(flat(place.spot.pos)) >= SAME);
    }

    /// A block across the eastbound lane of the street at z = -180.
    fn block(x: f64) -> Building {
        let (z, d) = (-178.35, 1.5);
        Building {
            footprint: [(x, z - d), (x + 2.0, z - d), (x + 2.0, z + d), (x, z + d)]
                .map(|(x, z)| DVec2::new(x, z))
                .to_vec(),
            base_y: 0.0,
            height: 3.0,
            kind: Default::default(),
            name: None,
        }
    }

    #[test]
    fn on_a_freeway_a_car_is_put_in_the_right_hand_lane_alone() {
        let mut graph = grid_city(3);
        let (mut left, mut at) = (Vec::new(), DVec3::ZERO);
        for s in &mut graph.segments {
            if !s.centerline.iter().all(|p| (p.z + 180.0).abs() < 1.0) {
                continue;
            }
            // A second lane inside the one there is.
            s.class = RoadClass::Motorway;
            let mut lane = graph.lanes[s.lanes_fwd[0] as usize].clone();
            let (_, dir) = route::at(&lane.path, 0.0);
            let aside = DVec3::new(dir.z, 0.0, -dir.x) * f64::from(lane.width);
            lane.path.iter_mut().for_each(|p| *p += aside);
            at = lane.path[0].lerp(lane.path[lane.path.len() - 1], 0.5);
            let id = graph.lanes.len() as LaneId;
            graph.lanes.push(lane);
            s.lanes_fwd.insert(0, id);
            left.push(id);
        }
        let (_, dir) = route::at(&graph.lanes[left[left.len() - 1] as usize].path, 1.0);
        for from in [Some((0.0, route::yaw_of(dir))), None] {
            let want = Want {
                at: flat(at),
                from,
                freeway: true,
                ..Default::default()
            };
            let places = places(&graph, &vec![false; graph.lanes.len()], &want);
            assert!(flat(places[0].spot.pos).distance(want.at) < 10.0);
            assert!(places.iter().all(|p| !left.contains(&p.lane)));
        }
    }

    #[test]
    fn a_car_put_back_keeps_its_street_and_its_way() {
        let east = -std::f64::consts::FRAC_PI_2;
        let put = |blocks: &[f64], yaw: f64, freeway: bool, oneway: bool| {
            let mut city = city(&ALL, blocks.iter().map(|&x| block(x)).collect());
            let graph = std::sync::Arc::make_mut(&mut city.graph);
            for s in &mut graph.segments {
                if s.centerline.iter().all(|p| (p.z + 180.0).abs() < 1.0) {
                    s.oneway = oneway;
                    if freeway {
                        s.class = RoadClass::Motorway;
                    }
                }
            }
            let want = Want {
                at: DVec2::new(-120.0, -178.35),
                from: Some((0.0, yaw)),
                freeway,
                ..Default::default()
            };
            let places = places(&city.graph, &vec![false; city.graph.lanes.len()], &want);
            let spec = pitstop_vehicle::coupe90();
            let car = best(&city.world, &city.graph, &spec, &[], &places, false).unwrap();
            let t = car.telemetry();
            let fwd = t.rot * DVec3::NEG_Z;
            assert!(
                (t.pos.z + 178.35).abs() < 0.5 && fwd.x > 0.99,
                "{:?}",
                t.pos
            );
            t.pos.x
        };
        for freeway in [false, true] {
            // Something close ahead: past it, though the other side is clear.
            assert!(put(&[-108.0], east, freeway, false) > -108.0);
            // The way ahead shut as far as it looks: behind.
            let shut = [-108.0, -85.0, -60.0, -22.0, 12.0, 45.0];
            assert!(put(&shut, east, freeway, false) < -130.0);
            // Aslant, or spun right round on a one-way road: its way.
            assert!(put(&[-108.0], east + 1.4, freeway, false) > -108.0);
            assert!(put(&[-108.0], -east, freeway, true) > -108.0);
        }
    }

    /// The city with the eastbound lane at z = -178.35 swinging round
    /// something in it at x = -100.
    fn swinging() -> crate::rescue::tests::City {
        let mut city = city(&ALL, vec![block(-100.0)]);
        let graph = std::sync::Arc::make_mut(&mut city.graph);
        let lane = graph.lanes.iter_mut().find(|l| {
            let (a, b) = (l.path[0], l.path[l.path.len() - 1]);
            (a.z + 178.35).abs() < 0.1 && a.x < -118.0 && b.x > -80.0
        });
        let lane = lane.unwrap();
        let (a, b) = (lane.path[0], lane.path[lane.path.len() - 1]);
        let round = [(-112.0, 0.0), (-104.0, -3.3), (-92.0, -3.3), (-84.0, 0.0)];
        lane.path = [a]
            .into_iter()
            .chain(round.map(|(x, aside)| DVec3::new(x, a.y, a.z + aside)))
            .chain([b])
            .collect();
        lane.length = lane
            .path
            .windows(2)
            .map(|w| w[0].distance(w[1]))
            .sum::<f64>() as f32;
        city
    }

    /// How the car stands.
    fn standing(car: &Car) -> Spot {
        let t = car.telemetry();
        let yaw = route::yaw_of(t.rot * DVec3::NEG_Z);
        Spot { pos: t.pos, yaw }
    }

    #[test]
    fn a_place_picked_on_a_freeway_is_clear_further_ahead() {
        let spec = pitstop_vehicle::coupe90();
        for freeway in [true, false] {
            let mut city = swinging();
            let graph = std::sync::Arc::make_mut(&mut city.graph);
            for s in &mut graph.segments {
                if freeway && s.centerline.iter().all(|p| (p.z + 180.0).abs() < 1.0) {
                    s.class = RoadClass::Motorway;
                }
            }
            // 50 m short of the thing in the lane.
            let want = Want {
                at: DVec2::new(-150.0, -178.35),
                freeway,
                ..Default::default()
            };
            let places = places(&city.graph, &vec![false; city.graph.lanes.len()], &want);
            let put = |places: &[Place], picked: bool| {
                let car = best(&city.world, &city.graph, &spec, &[], places, picked).unwrap();
                standing(&car)
            };
            let clear = |spot: Spot| straight_ahead(&city.world, &spec, spot, FAR);
            let near = |spot: Spot| flat(spot.pos).distance(want.at) < 10.0;
            let back = put(&places, false);
            assert!(near(back) && !clear(back));
            // On a street no further than for the car put back.
            let picked = put(&places, true);
            assert_eq!((near(picked), clear(picked)), (!freeway, freeway));
            // Where none is clear so far, the one that was.
            let few: Vec<Place> = places.iter().filter(|p| near(p.spot)).copied().collect();
            assert!(near(put(&few, true)));
        }
    }

    #[test]
    fn a_road_clear_straight_ahead_comes_before_one_that_bends() {
        let city = swinging();
        let spec = pitstop_vehicle::coupe90();
        let east = -std::f64::consts::FRAC_PI_2;
        for from in [Some((0.0, east)), None] {
            let want = Want {
                at: DVec2::new(-122.0, -178.35),
                from,
                ..Default::default()
            };
            let places = places(&city.graph, &vec![false; city.graph.lanes.len()], &want);
            let put = |places: &[Place]| {
                let car = best(&city.world, &city.graph, &spec, &[], places, false)?;
                Some(straight_ahead(&city.world, &spec, standing(&car), AHEAD))
            };
            assert_eq!(put(&places), Some(true));
            // With none such, one the road bends away from.
            let bends = |p: &&Place| {
                let (x, z) = (p.spot.pos.x, p.spot.pos.z);
                (z + 178.35).abs() < 0.1 && (-130.0..-114.0).contains(&x)
            };
            let before: Vec<Place> = places.iter().filter(bends).copied().collect();
            assert_eq!(put(&before), Some(false));
        }
    }

    #[test]
    fn a_car_square_across_a_gap_shorter_than_it_does_not_fit() {
        // Two buildings 3.6 m apart, either side of the eastbound lane of
        // the street at z = -180.
        let lane = -178.35;
        let block = |z: f64| Building {
            footprint: [
                (-140.0, z),
                (-100.0, z),
                (-100.0, z + 8.0),
                (-140.0, z + 8.0),
            ]
            .map(|(x, z)| DVec2::new(x, z))
            .to_vec(),
            base_y: 0.0,
            height: 5.0,
            kind: Default::default(),
            name: None,
        };
        let walls = vec![block(lane + 1.8), block(lane - 9.8)];
        let city = city(&[(-1, -1)], walls);
        let spec = pitstop_vehicle::coupe90();
        let fits = |yaw: f64, y: f64| {
            let pos = city.world.settle(DVec3::new(-120.0, y, lane));
            let spot = Spot { pos, yaw };
            super::fits(&city.world, &spec, spot, true)
        };
        // Along the gap it does, and across it with its middle clear of
        // both walls, or aslant, it does not.
        let east = -std::f64::consts::FRAC_PI_2;
        assert!(spec.half_extents.y * 2.0 > 3.6);
        assert!(fits(east, 0.0));
        assert!(!fits(0.0, 0.0) && !fits(std::f64::consts::PI, 0.0));
        assert!(!fits(east + 0.8, 0.0));
    }

    #[test]
    fn there_is_no_way_out_from_up_on_a_ledge() {
        let city = city(&[(-1, -1)], Vec::new());
        let lanes = LaneIndex::new(&city.graph);
        let spec = pitstop_vehicle::coupe90();
        // Beside the eastbound lane of the street at z = -180.
        let out = |up: f64| {
            let pos = city.world.settle(DVec3::new(-130.0, 0.0, -178.0)) + DVec3::Y * up;
            let yaw = -std::f64::consts::FRAC_PI_2;
            super::way_out(&city.world, &lanes, &city.graph, &spec, Spot { pos, yaw })
        };
        assert!(out(0.0) && out(0.15));
        assert!(!out(0.48));
    }
}
