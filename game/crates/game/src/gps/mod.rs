//! Navigation. Each drive starts with a place a few minutes away on offer,
//! M opens a map of the whole area with places to drive to, and `/` opens
//! a search box over the game: type a street, a corner such as "1st and
//! Santa Clara", a building, a park or a neighborhood, or pick a
//! suggestion. The quickest route there shows on the road ahead and on the
//! mini-map, with the next turn over its intersection, across the top as it
//! nears and above the map, and a beam of light over the place. Leaving the
//! route plans a new one; Command-Delete ends it.
//!
//! `--goto <query>` sets out for the best match at the start, and
//! `--search <query>` opens the box with that typed, for picture runs.

mod guide;
mod map;
mod offer;
mod panel;
pub mod places;
mod prompt;
mod road;
mod search;

use crate::autodrive::Autodrive;
use crate::car::{Lanes, Player};
use crate::firsts::{nothing_to_hide, AddSample, Sample};
use crate::minimap::roads::Filed;
use crate::origin::WorldPos;
use crate::race::Racing;
use crate::route::{self, Line, Route, WayId, Ways};
use crate::world::{Roads, WorldSource};
use crate::Args;
use bevy::{
    input::InputSystems,
    light::NotShadowCaster,
    math::{DVec2, DVec3},
    prelude::*,
};
use guide::Maneuver;
use pitstop_map::{
    graph::{ConnId, LaneId, RoadGraph, Turn},
    index::LaneIndex,
    tile::tile_of,
};
use places::{Places, Target};
use std::collections::HashSet;
use std::sync::{mpsc, Arc, Mutex};
use std::thread::JoinHandle;

pub use map::FullMap;
pub use offer::Offer;
pub use search::SearchBox;

/// Off the route this far, m, for this long, s, plans a new one; on a
/// street the route does not take, half as far is off.
const OFF_ROUTE: f64 = 12.0;
/// This near the middle of a lane the car is in it, m.
const IN_LANE: f64 = 2.0;
const OFF_FOR: f64 = 0.4;
/// Without a route, how often to try again, s.
const RETRY: f64 = 2.0;
/// This close to the end of the route counts as there, m.
const ARRIVE: f64 = 20.0;
/// A place is by the streets this much further from it than the nearest, m,
/// and by a freeway only with no street within `BY`.
const BESIDE: f64 = 40.0;
const BY: f64 = 250.0;
/// Destinations remembered for the suggestions.
const RECENT: usize = 3;

/// The route's blue, on the map and the turn panel, and the destination's
/// red, on the map and in the world.
pub const ROUTE: Color = Color::srgb(0.16, 0.5, 1.0);
pub const GOAL: Color = Color::srgb(1.0, 0.32, 0.36);
/// The landmarks' gold, on the maps and in the lists.
pub const LANDMARK: Color = Color::srgb(1.0, 0.78, 0.26);

pub struct GpsPlugin(pub Arc<dyn WorldSource>);

impl Plugin for GpsPlugin {
    fn build(&self, app: &mut App) {
        let source = self.0.clone();
        let (done, loaded) = mpsc::channel();
        std::thread::Builder::new()
            .name("place index".into())
            .spawn(move || {
                let _ = done.send(load(&*source));
            })
            .expect("the place index thread starts");
        let ways = Ways::new(&app.world().resource::<Roads>().0);
        let roads = map::AllRoads::new(app.world().resource::<Filed>().clone());
        app.insert_resource(RoadWays(ways))
            .insert_resource(roads)
            .insert_resource(Loading(Mutex::new(loaded)))
            .init_resource::<Nav>()
            .init_resource::<NextTurn>()
            .init_resource::<SearchBox>()
            .init_resource::<FullMap>()
            .init_resource::<offer::Offer>()
            .add_sample(Sample {
                show: map::sample,
                hide: map::hide_sample,
            })
            .add_sample(Sample {
                show: road::sample,
                hide: nothing_to_hide,
            })
            .add_systems(
                Startup,
                (
                    search::spawn,
                    panel::spawn.after(crate::minimap::spawn),
                    beam_setup,
                    road::spawn,
                    prompt::spawn,
                    map::spawn,
                    offer::spawn,
                ),
            )
            .add_systems(
                PreUpdate,
                (search::keys, map::keys).chain().after(InputSystems),
            )
            .add_systems(
                Update,
                (
                    receive,
                    search::hush,
                    offer::make,
                    offer::take,
                    search::pick,
                    navigate,
                    keep_autodrive,
                    search::refresh,
                    search::show,
                    panel::show,
                    prompt::show,
                    (map::show, map::roads, map::names::show),
                    offer::show,
                    beam,
                    road::band,
                    road::sign,
                )
                    .chain(),
            );
    }
}

/// The ways of the road graph, for routes.
#[derive(Resource)]
pub struct RoadWays(pub Ways);

/// Meters to the middle of the intersection of the turn the panel shows,
/// while it shows one, so the mini-map can leave out the same cross street.
#[derive(Resource, Default, PartialEq)]
pub struct NextTurn(pub Option<f64>);

#[derive(Resource)]
struct Loading(Mutex<mpsc::Receiver<Places>>);

/// The place index of everything a source holds: every tile within the
/// road graph's bounds is read once for its names.
pub fn load(source: &dyn WorldSource) -> Places {
    let graph = source.graph();
    let (mut lo, mut hi) = (DVec2::INFINITY, DVec2::NEG_INFINITY);
    for node in &graph.nodes {
        let p = DVec2::new(node.pos.x, node.pos.z);
        (lo, hi) = (lo.min(p), hi.max(p));
    }
    let (a, b) = (tile_of(lo.x, lo.y), tile_of(hi.x, hi.y));
    let tiles = (a.0..=b.0)
        .flat_map(|tx| (a.1..=b.1).map(move |tz| (tx, tz)))
        .filter_map(|(tx, tz)| source.plain_tile(tx, tz));
    let landmarks: Vec<_> = crate::world::landmarks::sights().collect();
    let mut places = Places::build(&graph, &source.neighborhoods(), tiles, &landmarks);
    // The campus's malls are not roads: routes to places on it end at a
    // mall's mouth.
    for place in &mut places.list {
        if let Target::Point(p) = &mut place.target {
            *p = crate::world::campus::way_in(*p).unwrap_or(*p);
        }
    }
    places.add_towns(&graph);
    places
}

#[derive(Resource, Default)]
pub struct Nav {
    pub places: Option<Arc<Places>>,
    pub trip: Option<Trip>,
    /// Places picked in this run, latest first.
    pub recent: Vec<usize>,
    /// The place arrived at, the side it lies on, and when, for the message.
    pub arrived: Option<(String, &'static str, f64)>,
    /// Counts new routes, for what draws them.
    pub version: u32,
    /// A trip being planned on a thread of its own: a route across the whole
    /// map takes longer than a frame.
    finding: Option<JoinHandle<Trip>>,
    /// The trip put away while nobody drives by it.
    away: Option<Trip>,
}

impl Nav {
    /// Whether there is somewhere to go, or about to be.
    pub fn bound(&self) -> bool {
        self.trip.is_some() || self.finding.is_some()
    }

    /// Forgets where the car was going.
    fn end(&mut self) {
        (self.trip, self.finding) = (None, None);
        self.version += 1;
    }

    /// Puts the trip away, or gives it back.
    fn hush(&mut self, hush: bool) {
        let (from, to) = if hush {
            (&mut self.trip, &mut self.away)
        } else {
            (&mut self.away, &mut self.trip)
        };
        if from.is_some() {
            *to = from.take();
            self.version += 1;
        }
    }
}

pub struct Trip {
    pub name: String,
    goals: Vec<(WayId, f64)>,
    /// Where the beam and the map's pin stand: where the route ends, on
    /// the street, rather than inside a building or the middle of a park.
    pub point: DVec3,
    /// The place itself when it lies off the road, to say which side.
    beside: Option<DVec3>,
    pub plan: Option<Plan>,
    /// Whether to plan it for a car that drives itself, which turns back where
    /// a road ends only when there is no other way.
    pub onward: bool,
    /// When the car left the route, and when the route was last planned.
    off: Option<f64>,
    planned: f64,
}

/// A route, drawn out and told as manoeuvres, and how far along it the car is.
pub struct Plan {
    pub route: Route,
    pub line: Line,
    pub steps: Vec<Maneuver>,
    pub done: f64,
}

impl Plan {
    /// The next manoeuvre not yet passed: at worst, the arrival.
    pub fn next(&self) -> &Maneuver {
        let next = self.steps.iter().find(|m| m.at > self.done - 3.0);
        next.or(self.steps.last())
            .expect("a route ends in an arrival")
    }

    /// Meters along it to where it is drawn on the road: the end, or where it
    /// next turns round, as it comes back over itself from there.
    pub fn drawn_to(&self) -> f64 {
        let next = self.next();
        if next.act == guide::Move::UTurn {
            next.at
        } else {
            self.line.length()
        }
    }

    /// Meters and seconds still to go.
    pub fn left(&self) -> (f64, f64) {
        let meters = (self.line.length() - self.done).max(0.0);
        (
            meters,
            self.route.time * meters / self.line.length().max(1.0),
        )
    }
}

/// Where the car is on its route.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Follow {
    On,
    /// Off the route long enough to plan another.
    Lost,
    Arrived,
}

impl Trip {
    pub fn new(graph: &RoadGraph, ways: &Ways, name: &str, target: &Target, now: f64) -> Self {
        let (goals, point) = goals(graph, ways, target);
        Trip {
            name: name.to_string(),
            goals,
            point,
            beside: matches!(target, Target::Point(_)).then_some(point),
            plan: None,
            onward: false,
            off: None,
            planned: now,
        }
    }

    /// Whether its route turns back where a road ends.
    fn turns_back(&self, graph: &RoadGraph) -> bool {
        let mut legs = self.plan.iter().flat_map(|p| &p.route.legs);
        let turn = |c: ConnId| graph.connections[c as usize].turn;
        legs.any(|l| l.via.is_some_and(|c| turn(c) == Turn::UTurn))
    }

    /// The lanes of each leg of its route, from left to right.
    pub fn lanes(&self, ways: &Ways) -> Vec<Vec<LaneId>> {
        let legs = self.plan.iter().flat_map(|p| &p.route.legs);
        legs.map(|l| ways.list[l.way as usize].lanes.clone())
            .collect()
    }

    /// The same trip with no route yet.
    fn unplanned(&self) -> Self {
        Trip {
            name: self.name.clone(),
            goals: self.goals.clone(),
            plan: None,
            ..*self
        }
    }

    /// The way the car at `pos` is on, facing `yaw`: one of the route's about
    /// there if it is in a lane of it, however near another road's lanes lie,
    /// else that of the nearest lane.
    pub fn way(
        &self,
        graph: &RoadGraph,
        ways: &Ways,
        lanes: &LaneIndex,
        (pos, yaw): (DVec3, f64),
    ) -> Option<WayId> {
        let under = |&lane: &LaneId| {
            let path = &graph.lanes[lane as usize].path;
            path.windows(2).any(|w| {
                let ab = w[1] - w[0];
                let t = (pos - w[0]).dot(ab) / ab.length_squared().max(1e-9);
                pos.distance(w[0] + ab * t.clamp(0.0, 1.0)) < IN_LANE
            })
        };
        let near = self.plan.iter().flat_map(|plan| {
            let leg = plan.line.legs.partition_point(|l| l.1 < plan.done);
            plan.route.legs.iter().skip(leg.saturating_sub(1)).take(4)
        });
        let mut near = near.map(|l| l.way);
        let on = near.find(|&w| ways.list[w as usize].lanes.iter().any(under));
        on.or_else(|| ways.of_lane[lanes.nearest(pos, yaw)?.0 as usize])
    }

    /// Follows the car at `pos` moving at `vel`, on `way` when it is on a
    /// lane: how far along the route it has come, or whether it left it or
    /// arrived. Near the route, or on a road it takes a few lanes over, is
    /// on it, unless heading back down it.
    pub fn follow(&mut self, pos: DVec3, vel: DVec3, way: Option<WayId>, now: f64) -> Follow {
        let Some(plan) = &mut self.plan else {
            return if now - self.planned > RETRY {
                Follow::Lost
            } else {
                Follow::On
            };
        };
        let along = plan.line.locate(pos, plan.done - 30.0, plan.done + 200.0);
        let leg = plan.line.legs.iter().position(|l| l.1 >= plan.done);
        let leg = leg.unwrap_or(plan.line.legs.len() - 1);
        let legs = &plan.route.legs[leg.saturating_sub(1)..(leg + 2).min(plan.route.legs.len())];
        let on = along.filter(|&(s, d)| {
            let dir = plan.line.at(s + 2.0) - plan.line.at(s - 2.0);
            let back = dir.dot(vel) < 0.0 && vel.length() > 2.0;
            let on_way = legs.iter().any(|l| Some(l.way) == way);
            let near = d < if on_way { OFF_ROUTE } else { OFF_ROUTE / 2.0 };
            let beside = d < 2.0 * OFF_ROUTE && on_way;
            (near || beside) && !back
        });
        match on {
            Some((s, _)) => {
                plan.done = s;
                self.off = None;
            }
            None if now - *self.off.get_or_insert(now) > OFF_FOR => return Follow::Lost,
            None => {}
        }
        if plan.line.length() - plan.done < ARRIVE {
            return Follow::Arrived;
        }
        Follow::On
    }

    /// Plans from `pos` facing `yaw`.
    #[cfg(test)]
    pub fn replan(
        &mut self,
        graph: &RoadGraph,
        ways: &Ways,
        lanes: &LaneIndex,
        (pos, yaw): (DVec3, f64),
        now: f64,
    ) {
        self.plan_from(graph, ways, lanes.nearest(pos, yaw), now);
    }

    /// Plans from `start`, a lane and meters along it, if the car is by one.
    pub fn plan_from(
        &mut self,
        graph: &RoadGraph,
        ways: &Ways,
        start: Option<(LaneId, f32)>,
        now: f64,
    ) {
        self.planned = now;
        self.off = None;
        let plan = |ways: &Ways| {
            let (lane, along) = start?;
            route::plan(graph, ways, (lane, f64::from(along)), &self.goals)
        };
        let onward = self.onward.then(|| plan(&ways.onward(graph)));
        let route = onward.flatten().or_else(|| plan(ways));
        self.plan = route.map(|route| {
            let line = Line::new(graph, &route);
            let steps = guide::maneuvers(graph, ways, &route, &line, self.beside);
            self.point = *line.points.last().unwrap();
            Plan {
                route,
                line,
                steps,
                done: 0.0,
            }
        });
    }
}

/// Sets out for a place: plans the route and remembers the place.
pub fn choose(
    nav: &mut Nav,
    k: usize,
    graph: &Arc<RoadGraph>,
    ways: &Ways,
    lanes: &LaneIndex,
    player: &Player,
    now: f64,
) {
    let Some(places) = nav.places.clone() else {
        return;
    };
    let place = &places.list[k];
    let to = (place.name.as_str(), &place.target);
    set_out(nav, to, graph, ways, lanes, player, now);
    nav.recent.retain(|&r| r != k);
    nav.recent.insert(0, k);
    nav.recent.truncate(RECENT);
}

/// Starts planning the way from the car to a target, named; `navigate` sets
/// out once it is found.
fn set_out(
    nav: &mut Nav,
    (name, target): (&str, &Target),
    graph: &Arc<RoadGraph>,
    ways: &Ways,
    lanes: &LaneIndex,
    player: &Player,
    now: f64,
) {
    let (name, target) = (name.to_string(), target.clone());
    let start = lanes.nearest(player.now.pos, player.yaw());
    nav.finding = Some(planning(graph, ways, start, now, move |graph, ways| {
        Trip::new(graph, ways, &name, &target, now)
    }));
    (nav.trip, nav.arrived) = (None, None);
}

/// Plans the way from `start` for what `trip` gives, on a thread of its own.
fn planning(
    graph: &Arc<RoadGraph>,
    ways: &Ways,
    start: Option<(LaneId, f32)>,
    now: f64,
    trip: impl FnOnce(&RoadGraph, &Ways) -> Trip + Send + 'static,
) -> JoinHandle<Trip> {
    let (graph, ways) = (graph.clone(), ways.clone());
    std::thread::spawn(move || {
        let mut trip = trip(&graph, &ways);
        trip.plan_from(&graph, &ways, start, now);
        trip
    })
}

/// Where routes to a target may end, as ways and meters along them, and the
/// ground point the target stands for.
fn goals(graph: &RoadGraph, ways: &Ways, target: &Target) -> (Vec<(WayId, f64)>, DVec3) {
    let all = ways.list.iter().enumerate().map(|(k, w)| (k as WayId, w));
    match target {
        // Onto the street, a little way in.
        Target::Street(segments) => {
            let on: HashSet<_> = segments.iter().collect();
            let goals: Vec<_> = all
                .filter(|(_, w)| on.contains(&w.segment))
                .map(|(k, w)| (k, (w.length / 2.0).min(30.0)))
                .collect();
            let point = goals.first().map_or(DVec3::ZERO, |&(k, a)| {
                route::at(
                    &graph.lanes[ways.list[k as usize].lanes[0] as usize].path,
                    a,
                )
                .0
            });
            (goals, point)
        }
        // Up to the intersection from any side.
        Target::Node(node) => {
            let into = |w: &route::Way| {
                let s = &graph.segments[w.segment as usize];
                (if w.forward { s.to } else { s.from }) == *node
            };
            let goals = all
                .filter(|(_, w)| into(w))
                .map(|(k, w)| (k, w.length))
                .collect();
            (goals, graph.nodes[*node as usize].pos)
        }
        // The nearest stretches of road, any of which will do; a freeway's
        // only where no street is near.
        Target::Point(p) => {
            let near: Vec<(WayId, f64, f64, f64)> = all
                .map(|(k, w)| {
                    let (along, d, y) = closest(&graph.lanes[w.lanes[0] as usize].path, *p);
                    (k, along, d, y)
                })
                .collect();
            let street = |k: WayId| {
                let segment = ways.list[k as usize].segment;
                !places::freeway(graph.segments[segment as usize].class)
            };
            let streets = near.iter().any(|n| n.2 < BY && street(n.0));
            let near = || near.iter().filter(|n| !streets || street(n.0));
            let best = near().map(|n| n.2).fold(f64::INFINITY, f64::min);
            let y = near().find(|n| n.2 == best).map_or(0.0, |n| n.3);
            let goals = near()
                .filter(|n| n.2 < best + BESIDE)
                .map(|n| (n.0, n.1))
                .collect();
            (goals, DVec3::new(p.x, y, p.y))
        }
    }
}

/// The point of `path` nearest `p` on the ground: meters along, meters
/// away, and its height.
fn closest(path: &[DVec3], p: DVec2) -> (f64, f64, f64) {
    let mut best = (0.0, f64::INFINITY, 0.0);
    let mut s = 0.0;
    for w in path.windows(2) {
        let (a, b) = (DVec2::new(w[0].x, w[0].z), DVec2::new(w[1].x, w[1].z));
        let len = a.distance(b);
        let t = ((p - a).dot(b - a) / (len * len).max(1e-9)).clamp(0.0, 1.0);
        let d = p.distance(a.lerp(b, t));
        if d < best.1 {
            best = (s + t * len, d, w[0].y + (w[1].y - w[0].y) * t);
        }
        s += len;
    }
    best
}

/// Takes the place index once it is built, then acts on `--goto` and
/// `--search`.
#[allow(clippy::too_many_arguments)]
fn receive(
    loading: Res<Loading>,
    args: Res<Args>,
    time: Res<Time<Real>>,
    player: Res<Player>,
    (roads, lanes, ways): (Res<Roads>, Res<Lanes>, Res<RoadWays>),
    mut nav: ResMut<Nav>,
    mut search: ResMut<SearchBox>,
) {
    if nav.places.is_some() {
        return;
    }
    let Ok(places) = loading.0.lock().unwrap().try_recv() else {
        return;
    };
    info!("{} places to search", places.list.len());
    nav.places = Some(Arc::new(places));
    let from = DVec2::new(player.now.pos.x, player.now.pos.z);
    if let Some(query) = &args.goto {
        let found = nav.places.as_ref().unwrap().search(query, from, 1);
        match found.first() {
            Some(&k) => choose(
                &mut nav,
                k,
                &roads.0,
                &ways.0,
                &lanes.0,
                &player,
                time.elapsed_secs_f64(),
            ),
            None => warn!("--goto found nothing for {query:?}"),
        }
    }
    if let Some(query) = &args.search {
        search.show(query);
    }
}

/// Follows the car along the route: plans again when it leaves it, and
/// ends the trip on arrival.
fn navigate(
    time: Res<Time<Real>>,
    player: Res<Player>,
    (roads, lanes, ways): (Res<Roads>, Res<Lanes>, Res<RoadWays>),
    (rescue, mut moves): (Res<crate::rescue::Rescue>, Local<u32>),
    (auto, racing): (Res<Autodrive>, Res<Racing>),
    mut nav: ResMut<Nav>,
) {
    let now = time.elapsed_secs_f64();
    let nav = &mut *nav;
    let moved = std::mem::replace(&mut *moves, rescue.moves()) != rescue.moves();
    if let Some(found) = nav.finding.take_if(|f| f.is_finished()) {
        let Ok(trip) = found.join() else {
            // It panicked, as it would again: the drive goes on without.
            return nav.end();
        };
        match &trip.plan {
            Some(plan) => info!(
                "route to {}: {:.0} m, {:.0} s, {} turns",
                trip.name,
                plan.line.length(),
                plan.route.time,
                plan.steps.len() - 1
            ),
            None => warn!("no route to {}", trip.name),
        }
        nav.trip = Some(trip);
        nav.version += 1;
    }
    nav.hush(!racing.rules().roam);
    let Some(trip) = &mut nav.trip else {
        return;
    };
    let car = (player.now.pos, player.yaw());
    let way = trip.way(&roads.0, &ways.0, &lanes.0, car);
    let moved = moved || auto.on && !trip.onward && trip.turns_back(&roads.0);
    match trip.follow(player.now.pos, player.now.vel, way, now) {
        Follow::On if !moved => {}
        Follow::On | Follow::Lost if nav.finding.is_some() => {}
        // Halfway through a junction, the car that drives itself has no lane yet.
        Follow::On | Follow::Lost if auto.on && auto.place().is_none() => {}
        Follow::On | Follow::Lost => {
            let on = auto.place().or_else(|| lanes.0.nearest(car.0, car.1));
            info!("off the route: planning again to {}", trip.name);
            let mut again = trip.unplanned();
            again.onward = auto.on;
            nav.finding = Some(planning(&roads.0, &ways.0, on, now, |_, _| again));
        }
        Follow::Arrived => {
            let side = trip
                .plan
                .as_ref()
                .and_then(|p| p.steps.last())
                .map_or("", |m| m.side);
            nav.arrived = Some((trip.name.clone(), side, now));
            nav.end();
        }
    }
}

/// Keeps the self-driving car to the route.
fn keep_autodrive(
    nav: Res<Nav>,
    ways: Res<RoadWays>,
    mut auto: ResMut<Autodrive>,
    mut seen: Local<u32>,
) {
    // Come to the place, it still has to stop there.
    let stops = auto.on && nav.trip.is_none() && nav.arrived.is_some();
    if nav.version == *seen || stops {
        return;
    }
    *seen = nav.version;
    let trip = nav.trip.as_ref();
    let goal = trip.and_then(|t| Some(t.plan.as_ref()?.route.to));
    auto.follow(trip.map_or_else(Vec::new, |t| t.lanes(&ways.0)), goal);
}

/// The beam of light over the destination.
#[derive(Component)]
struct Beam;

/// Its glow and its core.
#[derive(Component)]
struct Shaft;

/// The beam's height and the radii of its glow and core, m.
const BEAM: (f32, f32, f32) = (320.0, 3.0, 0.9);

fn beam_setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let (height, glow, core) = BEAM;
    // The map pin's red, which neither the sky nor the walls share.
    let mut light = |color: Color| {
        materials.add(StandardMaterial {
            base_color: color,
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            cull_mode: None,
            // Seen from a few blocks off, through the haze.
            fog_enabled: false,
            ..default()
        })
    };
    let (outer, inner) = (
        light(GOAL.with_alpha(0.3)),
        light(Color::srgba(1.0, 0.72, 0.72, 0.85)),
    );
    commands
        .spawn((
            Beam,
            WorldPos::default(),
            Transform::default(),
            Visibility::Hidden,
        ))
        .with_children(|beam| {
            for (radius, material) in [(glow, outer), (core, inner)] {
                beam.spawn((
                    Shaft,
                    Mesh3d(meshes.add(Cylinder::new(radius, height).mesh().resolution(16))),
                    MeshMaterial3d(material),
                    Transform::from_xyz(0.0, height / 2.0, 0.0),
                    NotShadowCaster,
                ));
            }
        });
}

fn beam(nav: Res<Nav>, beam: Single<(&mut WorldPos, &mut Visibility), With<Beam>>) {
    let (mut pos, mut shown) = beam.into_inner();
    match &nav.trip {
        Some(trip) => {
            pos.set_if_neq(WorldPos(trip.point));
            shown.set_if_neq(Visibility::Inherited);
        }
        None => {
            shown.set_if_neq(Visibility::Hidden);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::places::tests::named_city;
    use super::*;
    use pitstop_map::{fixtures::grid_city, graph::RoadClass};
    use std::f64::consts::{FRAC_PI_2, PI};

    /// Walks the car along the route in steps of `step` meters, `dt`
    /// seconds apart, from `from` meters on, until it is no longer on it.
    fn drive(trip: &mut Trip, from: f64, step: f64, t: &mut f64) -> Follow {
        let mut s = from;
        loop {
            let line = &trip.plan.as_ref().unwrap().line;
            let (p, q) = (line.at(s), line.at(s + 1.0));
            *t += 0.5;
            match trip.follow(p, (q - p) * 10.0, None, *t) {
                Follow::On => s += step,
                other => return other,
            }
        }
    }

    #[test]
    fn follows_the_car_plans_again_when_it_leaves_and_arrives() {
        let (graph, _) = named_city();
        let (ways, lanes) = (Ways::new(&graph), LaneIndex::new(&graph));
        // From the top street, heading east, to the far corner, node 15.
        let mut trip = Trip::new(&graph, &ways, "There", &Target::Node(15), 0.0);
        let start = DVec3::new(-150.0, 0.0, -180.0 + 1.65);
        trip.replan(&graph, &ways, &lanes, (start, -FRAC_PI_2), 0.0);
        let mut t = 0.0;
        let plan = trip.plan.as_ref().unwrap();
        assert_eq!(plan.steps.last().unwrap().act, guide::Move::Arrive);

        // Along the line it stays on the route, however long it takes.
        let ahead = plan.line.at(50.0);
        let east = DVec3::X * 10.0;
        assert_eq!(trip.follow(ahead, east, None, 1.0), Follow::On);
        assert_eq!(trip.follow(ahead, east, None, 9.0), Follow::On);
        assert!((trip.plan.as_ref().unwrap().done - 50.0).abs() < 0.5);

        // Turned off down a side street: lost once off it long enough.
        let away = ahead + DVec3::new(0.0, 0.0, 40.0);
        let south = DVec3::Z * 10.0;
        assert_eq!(trip.follow(away, south, None, 10.0), Follow::On);
        assert_eq!(trip.follow(away, south, None, 10.7), Follow::Lost);
        // Planned again from there, heading south: the new route starts on
        // the street the car is on, takes only connections the map has, and
        // still ends at node 15.
        trip.replan(&graph, &ways, &lanes, (away, PI), 10.7);
        let plan = trip.plan.as_ref().unwrap();
        let (lane, _) = lanes.nearest(away, PI).unwrap();
        assert_eq!(plan.route.legs[0].way, ways.of_lane[lane as usize].unwrap());
        for pair in plan.route.legs.windows(2) {
            let c = &graph.connections[pair[1].via.unwrap() as usize];
            assert!(ways.list[pair[0].way as usize].lanes.contains(&c.from));
            assert!(ways.list[pair[1].way as usize].lanes.contains(&c.to));
        }
        let end = *plan.line.points.last().unwrap();
        assert!(
            end.with_y(0.0).distance(graph.nodes[15].pos) < 12.0,
            "{end}"
        );

        // Heading back down the route is leaving it too.
        let (on, behind) = (plan.line.at(30.0), plan.line.at(20.0));
        assert_eq!(trip.follow(on, behind - on, None, 11.0), Follow::On);
        assert_eq!(trip.follow(on, behind - on, None, 11.7), Follow::Lost);

        // Driven to the end, it arrives.
        trip.replan(&graph, &ways, &lanes, (start, -FRAC_PI_2), 12.0);
        assert_eq!(drive(&mut trip, 0.0, 10.0, &mut t), Follow::Arrived);
    }

    #[test]
    fn a_car_that_drives_itself_turns_back_only_where_nothing_else_leads_on() {
        let (mut graph, _) = named_city();
        let lanes = LaneIndex::new(&graph);
        let start = DVec3::new(-150.0, 0.0, -180.0 + 1.65);
        let route = |graph: &RoadGraph, onward: bool| {
            let ways = Ways::new(graph);
            let mut trip = Trip::new(graph, &ways, "There", &Target::Node(15), 0.0);
            trip.onward = onward;
            trip.replan(graph, &ways, &lanes, (start, -FRAC_PI_2), 0.0);
            trip
        };
        let quickest = route(&graph, false).plan.unwrap().route;
        let first = quickest.legs[1].via.unwrap();
        graph.connections[first as usize].turn = Turn::UTurn;
        assert!(!route(&graph, true).turns_back(&graph));
        // Every way on turns back.
        for c in &mut graph.connections {
            c.turn = Turn::UTurn;
        }
        assert!(route(&graph, true).turns_back(&graph));
    }

    #[test]
    fn the_car_that_drives_itself_keeps_its_route_until_it_has_stopped_at_the_end() {
        let (graph, _) = named_city();
        let (ways, lanes) = (Ways::new(&graph), LaneIndex::new(&graph));
        let mut trip = Trip::new(&graph, &ways, "There", &Target::Node(15), 0.0);
        let start = DVec3::new(-150.0, 0.0, -180.0 + 1.65);
        trip.replan(&graph, &ways, &lanes, (start, -FRAC_PI_2), 0.0);
        let mut world = World::new();
        world.insert_resource(RoadWays(ways));
        world.insert_resource(Autodrive::new(true));
        world.insert_resource(Nav {
            trip: Some(trip),
            version: 1,
            ..default()
        });
        // What it follows once the navigation has changed `nav`.
        let keep = world.register_system(keep_autodrive);
        let mut follows = |change: &dyn Fn(&mut Nav, &mut Autodrive)| {
            let mut nav = world.remove_resource::<Nav>().unwrap();
            change(&mut nav, &mut world.resource_mut::<Autodrive>());
            world.insert_resource(nav);
            world.run_system(keep).unwrap();
            !world.resource::<Autodrive>().route().is_empty()
        };
        assert!(follows(&|_, _| {}));
        // Come to the place, it still has to stop there.
        assert!(follows(&|nav, _| {
            nav.arrived = Some(("There".into(), "", 0.0));
            nav.end();
        }));
        assert!(!follows(&|_, auto| auto.on = false));
    }

    #[test]
    fn a_route_that_cannot_be_planned_is_given_up() {
        use bevy::ecs::system::RunSystemOnce;
        let graph = grid_city(2);
        let mut world = World::new();
        world.init_resource::<Time<Real>>();
        world.init_resource::<Autodrive>();
        world.init_resource::<Racing>();
        world.insert_resource(Player::new(DVec3::ZERO, 0.0));
        world.insert_resource(crate::rescue::Rescue::new(&graph));
        world.insert_resource(Lanes(LaneIndex::new(&graph)));
        world.insert_resource(RoadWays(Ways::new(&graph)));
        world.insert_resource(Roads(Arc::new(graph)));
        let finding = std::thread::spawn(|| -> Trip { panic!("no way to plan it") });
        while !finding.is_finished() {
            std::thread::yield_now();
        }
        world.insert_resource(Nav {
            finding: Some(finding),
            ..default()
        });
        world.run_system_once(navigate).unwrap();
        assert!(!world.resource::<Nav>().bound());
    }

    #[test]
    fn a_place_by_a_freeway_is_driven_to_on_a_street() {
        let mut graph = grid_city(2);
        // 15 m from the middle of one street, and further from any other.
        let line = &graph.segments[0].centerline;
        let place = line[0].lerp(line[1], 0.5) + DVec3::Z * 15.0;
        let ends = |graph: &RoadGraph| -> Vec<u32> {
            let ways = Ways::new(graph);
            let target = Target::Point(DVec2::new(place.x, place.z));
            let (goals, _) = goals(graph, &ways, &target);
            let on = |g: &(WayId, f64)| ways.list[g.0 as usize].segment;
            goals.iter().map(on).collect()
        };
        assert!(ends(&graph).contains(&0));
        graph.segments[0].class = RoadClass::Motorway;
        let streets = ends(&graph);
        assert!(!streets.is_empty() && !streets.contains(&0), "{streets:?}");
        // With no street near, the freeway will do.
        for segment in &mut graph.segments {
            segment.class = RoadClass::Motorway;
        }
        assert!(ends(&graph).contains(&0));
    }

    /// Prints routes on the real map from where a new car starts: each
    /// manoeuvre in words, and a place for the car a little before each turn
    /// as `x,y,z,yaw` for picture runs.
    #[test]
    #[ignore = "needs the downtown pack"]
    fn downtown_routes() {
        let dir = std::env::var("PITSTOP_PACK").map_or_else(
            |_| {
                std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("../../../data/packs/downtown")
            },
            std::path::PathBuf::from,
        );
        let pack = pitstop_map::pack::Pack::open(dir).unwrap();
        let graph = pack.graph();
        let places = load(&pack);
        let (ways, lanes) = (Ways::new(&graph), LaneIndex::new(&graph));
        let (lane, _) = lanes.nearest(DVec3::ZERO, 0.0).unwrap();
        let (start, dir) = route::at(&graph.lanes[lane as usize].path, 0.0);
        let from = DVec2::new(start.x, start.z);
        for query in [
            "sap center",
            "city hall",
            "st james park",
            "japantown",
            "1st and julian",
            // Over freeways, on a map that has them.
            "winchester mystery house",
            "santa clara university",
            "mountain view",
            "los gatos",
        ] {
            let Some(&k) = places.search(query, from, 1).first() else {
                continue;
            };
            let place = &places.list[k];
            let mut trip = Trip::new(&graph, &ways, &place.name, &place.target, 0.0);
            trip.replan(&graph, &ways, &lanes, (start, route::yaw_of(dir)), 0.0);
            let plan = trip.plan.as_ref().expect("a route");
            eprintln!(
                "{} ({}): {:.0} m, {}",
                place.name,
                place.kind.label(),
                plan.line.length(),
                guide::minutes(plan.route.time)
            );
            for m in &plan.steps {
                // Before a turn, or as good as there.
                let short = if m.act == guide::Move::Arrive {
                    8.0
                } else {
                    90.0
                };
                let before = (m.at - short).max(0.0);
                let (p, q) = (plan.line.at(before), plan.line.at(before + 2.0));
                eprintln!(
                    "  at {:>5.0} m: {:<45} lanes {:?}  car {:.1},{:.1},{:.1},{:.4}",
                    m.at,
                    guide::instruction(m, &place.name),
                    m.lanes,
                    p.x,
                    p.y + 0.5,
                    p.z,
                    route::yaw_of(q - p)
                );
            }
            // Follow it to the end: it never gets lost on its own line.
            let mut t = 0.0;
            assert_eq!(
                drive(&mut trip, 0.0, 5.0, &mut t),
                Follow::Arrived,
                "{query}"
            );
        }
    }
}
