//! The self-driving car sent over real routes on the map at `PITSTOP_PACK`, in
//! traffic: between places of the map's list, some of them over a freeway. It
//! has to get there, on its side of the road, without standing about, and to
//! stop by the place, clear of every crossing. And left to drive about with
//! nowhere to go, from anywhere on the map: there it must not come to stand.
//!
//! `PITSTOP_TRIP=<n>` drives trip `n` only, and `PITSTOP_SEED=<n>` draws
//! other trips.

use super::*;
use crate::gps::{
    self,
    places::{Kind, Place, Places},
    Follow, Trip,
};
use crate::ground::{TileGround, WorldGround};
use crate::input::Switches;
use crate::route::Ways;
use crate::traffic_view::contact;
use crate::world::{posts, source, TileIndex, WorldSource};
use bevy::math::DVec2;
use pitstop_map::{
    graph::{Control, LaneKind, Light, RoadClass},
    ground::TilePlanner,
    tile::tile_of,
};
use pitstop_traffic::{TrafficConfig, TrafficSim};
use std::collections::BTreeMap;
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Arc, Mutex,
};

/// How many trips, how many of them over at least `ON_FREEWAY` m of freeway,
/// and how long they are, m.
const TRIPS: usize = 46;
const FREEWAYS: usize = 20;
const ON_FREEWAY: f64 = 500.0;
const LONG: (f64, f64) = (1_000.0, 8_000.0);
/// The share that has to arrive.
const ARRIVING: f64 = 0.9;
/// Stopped no further than this from the route's end, m, it has.
const BY_IT: f64 = 60.0;
/// Driven against the traffic for this long, s, is a fault, as is standing for
/// `STILL` at no light and in no queue, or for `JAMMED` whatever for.
const AGAINST: f64 = 1.5;
const STILL: f64 = 60.0;
const JAMMED: f64 = 240.0;
/// Drives with nowhere to go, and how long each is, s.
const ABOUT: usize = 200;
const ABOUT_FOR: f64 = 300.0;
/// The share of them that has to be under way still at the end. A road may run
/// off the map, where the car is handed over.
const DRIVING_ON: f64 = 0.97;
/// The hour, and the traffic's seconds before the car sets off.
const HOUR: f32 = 14.0;
const WARM_UP: f64 = 15.0;
/// Each trip has its own simulation of the whole map's traffic: more at once
/// would fill the memory.
const THREADS: usize = 3;

struct Map {
    source: Arc<dyn WorldSource>,
    graph: Arc<RoadGraph>,
    ways: Ways,
    lanes: LaneIndex,
    index: TileIndex,
    planner: TilePlanner,
    places: Places,
}

struct Job {
    from: String,
    to: String,
    at: DVec3,
    yaw: f64,
    /// Where it goes, if anywhere.
    target: Option<gps::places::Target>,
    /// Meters, and seconds the route says it takes.
    length: f64,
    time: f64,
    freeway: f64,
    /// How often it turns round where a road ends.
    back: usize,
}

/// How a trip went: what went wrong, if anything, where and when, and the
/// routes planned after the first, the knocks taken and the time it took.
struct Outcome {
    fault: Option<(&'static str, DVec3)>,
    /// What the car minded at the end.
    minds: &'static str,
    /// The cars about it then.
    about: String,
    again: Vec<DVec3>,
    knocks: usize,
    seconds: f64,
    /// Whether it came to the place, and how far from it it stopped, m, and
    /// whether in the lane beside the curb.
    there: bool,
    stops: Option<(f64, bool)>,
}

impl Map {
    fn load() -> Self {
        let pack = std::env::var("PITSTOP_PACK").unwrap();
        let source = source(Some(pack.as_ref())).unwrap();
        // Filed, as the game has it.
        let graph = Arc::new((*source.graph()).clone().file());
        Map {
            ways: Ways::new(&graph),
            lanes: LaneIndex::new(&graph),
            index: TileIndex::new(&graph),
            planner: TilePlanner::new(graph.clone()),
            places: gps::load(&*source),
            source,
            graph,
        }
    }

    /// The street nearest `place`: a point in its lane and the way it runs.
    fn street(&self, place: &Place) -> Option<(DVec3, f64)> {
        let at = place.points[0];
        let near = self.graph.lanes_near(at - 250.0, at + 250.0).into_iter();
        let street = |&l: &LaneId| {
            let lane = &self.graph.lanes[l as usize];
            let class = self.graph.segments[lane.segment as usize].class;
            lane.kind == LaneKind::Drive && !matches!(class, RoadClass::Motorway | RoadClass::Ramp)
        };
        let spots = near.filter(street).flat_map(|l| {
            let lane = &self.graph.lanes[l as usize];
            let n = (lane.length / 10.0) as usize;
            (1..n.max(2)).map(|k| route::at(&lane.path, k as f64 * 10.0))
        });
        let away = |p: DVec3| DVec2::new(p.x, p.z).distance(at);
        let (p, dir) = spots.min_by(|a, b| away(a.0).total_cmp(&away(b.0)))?;
        Some((p, route::yaw_of(dir)))
    }

    fn trip(&self, name: &str, target: &gps::places::Target, at: DVec3, yaw: f64) -> Trip {
        let mut trip = Trip::new(&self.graph, &self.ways, name, target, 0.0);
        trip.onward = true;
        trip.replan(&self.graph, &self.ways, &self.lanes, (at, yaw), 0.0);
        trip
    }

    /// The same trips every time: between two places drawn from those the map
    /// lists, as many over a freeway as asked for.
    fn jobs(&self) -> Vec<Job> {
        let kinds = [Kind::Landmark, Kind::Park, Kind::Plaza, Kind::Town];
        let listed = |p: &&Place| {
            kinds.contains(&p.kind) && p.appeal() >= 0.0 && (p.fame >= 0.6 || p.kind == Kind::Town)
        };
        let places: Vec<&Place> = self.places.list.iter().filter(listed).collect();
        let seed = std::env::var("PITSTOP_SEED");
        let mut seed: u64 = seed.map_or(7, |n| n.parse().unwrap());
        let mut draw = || {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            places[(seed >> 33) as usize % places.len()]
        };
        let (mut jobs, mut left) = (Vec::new(), [TRIPS - FREEWAYS, FREEWAYS]);
        for _ in 0..200_000 {
            let (from, to) = (draw(), draw());
            let apart = to.nearest(from.points[0]).1;
            if left == [0, 0] {
                break;
            }
            if !(LONG.0 / 2.0..LONG.1).contains(&apart) {
                continue;
            }
            let Some((at, yaw)) = self.street(from) else {
                continue;
            };
            let Some(plan) = self.trip(&to.name, &to.target, at, yaw).plan else {
                continue;
            };
            let on = plan.route.legs.iter().zip(&plan.line.legs);
            let freeway = on.filter(|(l, _)| {
                let segment = self.ways.list[l.way as usize].segment;
                self.graph.segments[segment as usize].class == RoadClass::Motorway
            });
            let freeway: f64 = freeway.map(|(_, l)| l.1 - l.0).sum();
            let back = |l: &&route::Leg| {
                let turn = |c: ConnId| self.graph.connections[c as usize].turn;
                l.via.is_some_and(|c| turn(c) == Turn::UTurn)
            };
            let length = plan.line.length();
            let left = &mut left[usize::from(freeway >= ON_FREEWAY)];
            if *left > 0 && (LONG.0..LONG.1).contains(&length) {
                *left -= 1;
                jobs.push(Job {
                    from: from.name.clone(),
                    to: to.name.clone(),
                    at,
                    yaw,
                    target: Some(to.target.clone()),
                    length,
                    time: plan.route.time,
                    freeway,
                    back: plan.route.legs.iter().filter(back).count(),
                });
            }
        }
        jobs
    }

    /// The same drives about every time: from as many places on the streets,
    /// the longer the likelier.
    fn starts(&self) -> Vec<Job> {
        let streets = self.graph.lanes.iter().filter(|l| {
            let class = self.graph.segments[l.segment as usize].class;
            l.kind == LaneKind::Drive && !matches!(class, RoadClass::Motorway | RoadClass::Ramp)
        });
        let streets: Vec<_> = streets.collect();
        let all: f64 = streets.iter().map(|l| f64::from(l.length)).sum();
        let start = |k: usize| {
            let mut left = all * (k as f64 * 0.618_033_988_75).fract();
            let lane = streets.iter().find(|l| {
                left -= f64::from(l.length);
                left < 0.0
            });
            let lane = lane.unwrap_or(&streets[0]);
            let (at, dir) = route::at(&lane.path, left + f64::from(lane.length));
            Job {
                from: self.graph.segments[lane.segment as usize].name.clone(),
                to: "nowhere".into(),
                at,
                yaw: route::yaw_of(dir),
                target: None,
                length: 0.0,
                time: ABOUT_FOR,
                freeway: 0.0,
                back: 0,
            }
        };
        (1..=ABOUT).map(start).collect()
    }

    /// Keeps the tiles round `at` in `world`.
    fn follow(&self, world: &mut WorldGround, tiles: &mut Vec<(i32, i32)>, at: DVec3) {
        let (x, z) = tile_of(at.x, at.z);
        tiles.retain(|&id| {
            let keep = (id.0 - x).abs() <= 2 && (id.1 - z).abs() <= 2;
            if !keep {
                world.remove(id);
            }
            keep
        });
        for id in (x - 1..=x + 1).flat_map(|x| (z - 1..=z + 1).map(move |z| (x, z))) {
            if tiles.contains(&id) {
                continue;
            }
            if let Some(mut tile) = self.source.tile(id.0, id.1) {
                let beside = self.index.roadside(&self.graph, &mut tile).solids();
                let posts = posts(&tile, &self.graph, &self.index);
                let part = self.planner.part(&tile);
                let ground = TileGround::build(part, &self.graph, &tile, posts, beside);
                world.file(ground);
            }
            tiles.push(id);
        }
    }

    /// Whether the car goes down a lane against the way it runs, and is in none
    /// that runs its way. Crossing one in a turn is not that.
    fn against(&self, player: &Player) -> bool {
        let yaw = player.yaw();
        let fwd = player.now.rot * DVec3::NEG_Z;
        let near = |yaw: f64| {
            let (lane, along) = self.lanes.nearest(player.now.pos, yaw)?;
            let path = &self.graph.lanes[lane as usize].path;
            let (p, dir) = route::at(path, f64::from(along));
            Some((p.distance(player.now.pos), dir.dot(fwd)))
        };
        let own = near(yaw).map_or(f64::INFINITY, |n| n.0);
        let other = near(yaw + std::f64::consts::PI).filter(|n| n.1 < -0.7);
        player.now.speed > 1.0 && other.is_some_and(|(away, _)| away < 1.5 && own > away + 1.0)
    }

    /// Whether the car stands on a crossing, a junction or before a driveway, and
    /// whether in the lane beside the curb.
    fn stands(&self, player: &Player) -> (bool, bool) {
        let Some((lane, along)) = self.lanes.nearest(player.now.pos, player.yaw()) else {
            return (true, false);
        };
        let way = self.ways.of_lane[lane as usize];
        let last = way.and_then(|w| self.ways.list[w as usize].lanes.last());
        let lane_of = &self.graph.lanes[lane as usize];
        let blocks = crate::world::parked::kept_clear(&self.graph, lane_of, along.into());
        (blocks, last == Some(&lane))
    }

    /// Whether a red light or a car stands right before the player's.
    fn waits(&self, graph: &RoadGraph, player: &Player, cars: &[Vehicle], t: f64) -> bool {
        let (fwd, at) = (player.now.rot * DVec3::NEG_Z, player.now.pos);
        let queue = cars.iter().any(|v| {
            let to = v.pos - at;
            let ahead = to.dot(fwd);
            let near = 2.0 + f64::from(v.length) / 2.0 + 10.0;
            (0.0..near).contains(&ahead) && (to - fwd * ahead).length() < 2.5
        });
        let red = self.lanes.nearest(at, player.yaw()).is_some_and(|(l, s)| {
            let lane = &self.graph.lanes[l as usize];
            let mut ways = lane.outgoing.iter();
            f64::from(lane.length - s) < 20.0
                && ways.any(|&c| {
                    let node = self.graph.connections[c as usize].node;
                    matches!(self.graph.nodes[node as usize].control, Control::Signal(s)
                        if graph.signals[s as usize].light(c, t) != Light::Green)
                })
        });
        queue || red
    }

    fn name(&self, at: DVec3) -> String {
        let near = [0.0, std::f64::consts::PI].map(|yaw| self.lanes.nearest(at, yaw));
        let (lane, _) = near[0].or(near[1]).unwrap();
        let segment = &self.graph.segments[self.graph.lanes[lane as usize].segment as usize];
        format!(
            "{:?} {:?} at {:.0},{:.0},{:.0}",
            segment.class, segment.name, at.x, at.y, at.z
        )
    }

    fn drive(
        &self,
        job: &Job,
        (world, tiles): (&mut WorldGround, &mut Vec<(i32, i32)>),
    ) -> Outcome {
        // The lights of a graph belong to one simulation.
        let graph = Arc::new((*self.graph).clone().file());
        let mut sim = TrafficSim::new(
            graph.clone(),
            TrafficConfig {
                radius_m: 400.0,
                max_vehicles: 250,
                ..TrafficConfig::default()
            },
        );
        self.follow(world, tiles, job.at);
        let mut player = Player::new(job.at, job.yaw);
        player.assists.auto_shift = true;
        player.step(DT, Controls::default(), world, &self.lanes, &self.graph);
        let mut switches = Switches::default();
        for k in 0..(WARM_UP / DT) as u32 {
            sim.step(DT, f64::from(k) * DT, HOUR, &player.observe(&switches));
        }
        let car = (player.now.pos, player.yaw());
        let trip = job.target.as_ref();
        let mut trip = trip.map(|target| self.trip(&job.to, target, car.0, car.1));
        let mut auto = Autodrive::for_map(true, &self.graph);
        let (mut t, mut on) = (WARM_UP, tile_of(job.at.x, job.at.z));
        let mut out = Outcome {
            fault: None,
            minds: "",
            about: String::new(),
            again: Vec::new(),
            knocks: 0,
            seconds: 0.0,
            there: false,
            stops: None,
        };
        let mut most = ABOUT_FOR;
        if let Some(trip) = &trip {
            let Some(plan) = &trip.plan else {
                out.fault = Some(("no route from the curb", player.now.pos));
                return out;
            };
            most = 4.0 * plan.route.time + 180.0;
            auto.follow(trip.lanes(&self.ways), Some(plan.route.to));
        }
        let (mut against, mut still, mut stood) = (0.0, 0.0, 0.0);
        while out.fault.is_none() {
            let at = player.now.pos;
            if tile_of(at.x, at.z) != on {
                on = tile_of(at.x, at.z);
                self.follow(world, tiles, at);
            }
            let mut controls = auto.drive(&player, &self.graph, &self.lanes);
            (controls.shift_up, controls.shift_down) = (false, false);
            player.step(DT, controls, world, &self.lanes, &self.graph);
            for (id, touch) in contact(&mut player, sim.vehicles()) {
                sim.bump_at(id, -touch.impulse, touch.middle());
                out.knocks += usize::from(touch.impulse.length() > 1_000.0);
            }
            sim.step(DT, t, HOUR, &player.observe(&switches));
            auto.see(&player, sim.vehicles(), world, &graph, t);
            auto.signal(&mut switches);
            t += DT;
            out.seconds += DT;

            let (at, yaw) = (player.now.pos, player.yaw());
            if let Some(trip) = trip.as_mut().filter(|_| !out.there) {
                let way = trip.way(&self.graph, &self.ways, &self.lanes, (at, yaw));
                match trip.follow(at, player.now.vel, way, t) {
                    Follow::On => {}
                    Follow::Lost => {
                        // As the game does it.
                        if let Some(start) = auto.place() {
                            out.again.push(at);
                            trip.plan_from(&self.graph, &self.ways, Some(start), t);
                            let goal = trip.plan.as_ref().map(|p| p.route.to);
                            auto.follow(trip.lanes(&self.ways), goal);
                        }
                    }
                    // It still has to stop.
                    Follow::Arrived => out.there = true,
                }
            }
            let far = trip
                .as_ref()
                .map(|trip| (trip.point - at).with_y(0.0).length());
            if !auto.on {
                let (blocks, beside) = self.stands(&player);
                out.stops = far.map(|far| (far, beside));
                out.fault = match far {
                    None => Some(("hands over where a road ends", at)),
                    Some(far) if far > BY_IT => Some(("stops far from it", at)),
                    _ => blocks.then_some(("stops on a crossing", at)),
                };
                break;
            }
            let stands = player.now.speed < 0.3;
            let count = |held: &mut f64, now: bool| *held = if now { *held + DT } else { 0.0 };
            count(&mut against, self.against(&player));
            count(&mut stood, stands);
            count(
                &mut still,
                stands && !self.waits(&graph, &player, sim.vehicles(), t),
            );
            let fault = if out.there && far.is_some_and(|far| far > 2.0 * BY_IT) {
                "drives past it"
            } else if player.stray || (player.now.rot * DVec3::Y).y < 0.7 {
                "thrown off the road"
            } else if against > AGAINST {
                "against the traffic"
            } else if still > STILL {
                "stands still"
            } else if stood > JAMMED {
                "jammed"
            } else if out.seconds > most {
                if trip.is_none() {
                    break;
                }
                "takes too long"
            } else if out.again.len() > 8 {
                "lost again and again"
            } else {
                continue;
            };
            (out.fault, out.minds) = (Some((fault, at)), auto.minds);
            let queue = self.head(&graph, &player, sim.vehicles(), t);
            out.about = format!("{} | {queue}", about(&player, sim.vehicles()));
        }
        out
    }
}

/// The cars near the player's: how far to the right and ahead of it, how far
/// they are turned to the left of it, and how fast they go.
fn about(player: &Player, cars: &[Vehicle]) -> String {
    let near = cars.iter().filter_map(|v| {
        let to = player.now.rot.inverse() * (v.pos - player.now.pos);
        let turned = (v.yaw - player.yaw()).to_degrees().rem_euclid(360.0);
        (to.length() < 16.0).then(|| {
            let long = v.length;
            format!(
                "{:.1},{:.1} {turned:.0}° {:.1} m/s {long:.0} m",
                to.x, -to.z, v.speed
            )
        })
    });
    near.collect::<Vec<_>>().join("; ")
}

impl Map {
    /// The first car of the queue the player's stands in, how many cars there
    /// are, and the ways on from its lane with their lights.
    fn head(&self, graph: &RoadGraph, player: &Player, cars: &[Vehicle], t: f64) -> String {
        let (mut at, mut yaw, mut n) = (player.now.pos, player.yaw(), 0);
        let mut speed = player.now.speed;
        while let Some(v) = cars.iter().find(|v| {
            let fwd = DVec3::new(-yaw.sin(), 0.0, -yaw.cos());
            let to = v.pos - at;
            let ahead = to.dot(fwd);
            (2.0..15.0).contains(&ahead) && (to - fwd * ahead).length() < 1.8
        }) {
            (at, yaw, speed, n) = (v.pos, v.yaw, v.speed, n + 1);
            if n > 40 {
                break;
            }
        }
        let Some((lane, along)) = self.lanes.nearest(at, yaw) else {
            return String::new();
        };
        let l = &self.graph.lanes[lane as usize];
        let ways = l.outgoing.iter().map(|&c| {
            let conn = &self.graph.connections[c as usize];
            let light = match self.graph.nodes[conn.node as usize].control {
                Control::Signal(s) => {
                    format!("{:?}", graph.signals[s as usize].light(c, t))
                }
                other => format!("{other:?}"),
            };
            format!("{:?} {light}", conn.turn)
        });
        format!(
            "{n} cars on, {speed:.1} m/s in lane {lane}, {along:.0} m of {:.0}: {}; {}",
            l.length,
            ways.collect::<Vec<_>>().join(", "),
            self.name(at)
        )
    }
}

impl Map {
    /// Drives `jobs`, or the one `PITSTOP_TRIP` names, and tells how each went:
    /// what went wrong, if anything, and how many knocks they took in all.
    fn run(&self, jobs: &[Job]) -> (BTreeMap<&'static str, usize>, usize) {
        let only = std::env::var("PITSTOP_TRIP").ok();
        let only: Option<usize> = only.map(|n| n.parse().unwrap());
        let (next, done) = (AtomicUsize::new(0), Mutex::new(BTreeMap::new()));
        std::thread::scope(|scope| {
            for _ in 0..THREADS {
                scope.spawn(|| {
                    let (mut world, mut tiles) = (WorldGround::new(self.graph.clone()), Vec::new());
                    loop {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        let Some(job) = jobs.get(i) else {
                            break;
                        };
                        if only.is_none_or(|n| n == i) {
                            let out = self.drive(job, (&mut world, &mut tiles));
                            done.lock().unwrap().insert(i, out);
                        }
                    }
                });
            }
        });
        let (mut went, mut knocks, mut there) = (BTreeMap::new(), 0, 0);
        for (&i, out) in &done.into_inner().unwrap() {
            let job = &jobs[i];
            // By the first route or one more.
            let fault = out.fault.map(|(f, at)| (f, vec![at]));
            let lost = (out.again.len() > 1).then(|| ("off the route", out.again.clone()));
            let fault = fault.or(lost);
            let well = if job.target.is_some() {
                "arrives"
            } else {
                "drives on"
            };
            let said = fault.as_ref().map_or(well, |f| f.0);
            *went.entry(said).or_default() += 1;
            knocks += out.knocks;
            there += usize::from(out.there);
            println!(
                "TRIP {i:>2} {said:<20} {:.1} km, {:.1} of freeway, {} turns back, {:.0} s of {:.0}, {} new routes, {} knocks, minds {:?}: {} to {}",
                job.length / 1_000.0,
                job.freeway.max(0.0) / 1_000.0,
                job.back,
                out.seconds,
                job.time,
                out.again.len(),
                out.knocks,
                out.minds,
                job.from,
                job.to,
            );
            if let Some((far, beside)) = out.stops {
                let lane = if beside { "" } else { ", not" };
                println!("TRIP      stops {far:.0} m from it{lane} in the lane beside the curb");
            }
            if !out.about.is_empty() {
                println!("TRIP      about: {}", out.about);
            }
            let places = fault.map(|f| f.1).unwrap_or(out.again.clone());
            for at in places {
                println!("TRIP      {}", self.name(at));
            }
        }
        println!("TRIPS {went:?}, {there} came to the place, {knocks} knocks");
        (went, knocks)
    }
}

/// Whether all jobs were driven, not one alone.
fn all() -> bool {
    std::env::var("PITSTOP_TRIP").is_err()
}

#[test]
#[ignore = "needs a map pack at PITSTOP_PACK"]
fn trips_over_the_map_arrive() {
    let map = Map::load();
    let jobs = map.jobs();
    assert!(jobs.len() >= 40);
    let (went, _) = map.run(&jobs);
    let count = |what: &str| went.get(what).copied().unwrap_or(0);
    if all() {
        let arrive = count("arrives");
        assert!(arrive as f64 >= ARRIVING * jobs.len() as f64, "{arrive}");
        assert_eq!(count("against the traffic") + count("stands still"), 0);
    }
}

#[test]
#[ignore = "needs a map pack at PITSTOP_PACK"]
fn driving_about_it_never_comes_to_stand() {
    let map = Map::load();
    let (went, _) = map.run(&map.starts());
    let on = went.get("drives on").copied().unwrap_or(0);
    if all() {
        assert!(on as f64 >= DRIVING_ON * ABOUT as f64, "{on}");
    }
}
