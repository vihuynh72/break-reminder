//! Puts the car down safely somewhere else: back on the road where it is,
//! or near any point of the map. The picture fades to black, the car waits
//! at the place found while the ground there loads, is stood on its wheels
//! where nothing is in its way, and the picture comes back. The road is the
//! one it last drove down, and its way the way it went there. When no place
//! will do, it goes back to that very spot.

mod prompt;
#[cfg(test)]
mod proof;
pub mod spot;

use crate::car::{Lanes, Player, PlayerState};
use crate::coach::start::PLACES;
use crate::ground::WorldGround;
use crate::input::Switches;
use crate::ipc::{READY, WORLD_LOADED};
use crate::session::{Phase, Session, Spot};
use crate::traffic_view::Traffic;
use crate::world::{streaming::Streaming, Roads};
use bevy::{
    math::{DVec2, DVec3},
    prelude::*,
};
use pitstop_core::ground::{Ground, Surface};
use pitstop_map::{
    graph::{LaneId, RoadClass, RoadGraph},
    index::LaneIndex,
};
use pitstop_traffic::Vehicle;
use pitstop_vehicle::Car;
use spot::{flat, Place, Want};
use std::collections::HashSet;
use std::sync::atomic::Ordering::Relaxed;

/// The fades out and in, and the black after the car is put down, while the
/// camera and the traffic settle round it, s and frames.
const OUT: f64 = 0.25;
const IN: f64 = 0.35;
const BLACK: (f64, u32) = (0.2, 6);
/// The longest wait for the ground at one place, and the longest search
/// before the car goes back to where it was, s.
const WAIT: f64 = 4.0;
const SEARCH: f64 = 6.0;
/// Frames for the camera to reach a place and ask for its ground.
const ASKED: u32 = 4;
/// Places this close to one that has loaded have loaded too, m.
const AREA: f64 = 400.0;
/// Areas looked over before the car goes back.
const AREAS: usize = 3;
/// A car thrown off the road is not moved again sooner than this, s.
const REST: f64 = 2.0;
/// The place to go back to is noted this often, s, at this speed down the
/// lane, m/s, with the car facing along it: the cosine of the most it may be
/// aslant.
const NOTE: f64 = 0.5;
const DRIVING: f64 = 3.0;
const ALONG: f64 = 0.9;
/// What a car put back on the road is told, this long, s, and how long the
/// driver of one left on a freeway is told at the start that it has moved.
const BACK_ON: &str = "Back on the road";
const TOLD: f64 = 2.5;
const TOLD_FIRST: f64 = 5.0;
/// A point this far from any road the car can go to has none near it, m.
const NEAR: f64 = 250.0;
/// A car this far from where it was put down got away from there, m.
const AWAY: f64 = 20.0;
/// A car that drives itself goes on this much further down its way when
/// something blocks it, m, or further.
const PAST: f64 = 25.0;

/// Where the car is asked to go.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Ask {
    /// The road it last drove down.
    Road,
    /// The road nearest this ground point, `(x, z)`.
    Near(DVec2),
    /// The road from this place on, which is past what blocks it.
    Past(Spot),
}

/// Ask it to move the car; it does so over the next moments, one move at a
/// time.
#[derive(Resource, Default)]
pub struct Rescue {
    ask: Option<Ask>,
    stage: Stage,
    /// How dark the picture is, 0 to 1.
    shade: f64,
    /// Lanes that lead nowhere.
    dead_ends: Vec<bool>,
    /// Counts the times the car was put down.
    moves: u32,
    /// Where it was last put down, until it gets away from there.
    put: Option<DVec2>,
    /// Where it last drove well, or stood when it began or was put down.
    good: Option<Spot>,
    /// What to say of the last move, and for how long once it is over, s.
    title: String,
    told: f64,
    /// Seconds since `good` was noted, and since the last move.
    noted: f64,
    rested: f64,
}

#[derive(Default)]
enum Stage {
    #[default]
    Idle,
    /// Fading to black while the car rolls on.
    Out,
    Search(Search),
    /// Put down, still black, for this long and this many frames.
    Black(f64, u32),
    In,
}

/// A search for a place, the car held at `goal` meanwhile.
struct Search {
    /// Places not yet looked at, best first.
    places: Vec<Place>,
    /// Whether they are near a point picked, not near the car.
    picked: bool,
    areas: usize,
    /// Where to go back to, the last first.
    back: Vec<Spot>,
    goal: Spot,
    /// Whether `goal` is one of `back`.
    returning: bool,
    /// Time and frames at `goal`, and the time in all.
    waited: f64,
    frames: u32,
    total: f64,
}

/// The start offered at the ground point `at`, if one is, by its name.
fn start(at: DVec2) -> Option<&'static str> {
    let start = PLACES.iter().find(|(_, _, start)| *start == at);
    start.map(|(name, ..)| *name)
}

/// What a place picked at the ground point `at` is wanted for: on a ramp only
/// for a start offered there.
pub(crate) fn want(graph: &RoadGraph, at: DVec2) -> Want {
    let class = spot::class_at(graph, at, None);
    Want {
        at,
        freeway: class == Some(RoadClass::Motorway),
        ramp: class == Some(RoadClass::Ramp) && start(at).is_some(),
        ..default()
    }
}

impl Search {
    fn go(&mut self, goal: Spot) {
        (self.goal, self.waited, self.frames) = (goal, 0.0, 0);
    }
}

/// What a move works with.
struct Around<'a> {
    player: &'a mut Player,
    world: &'a WorldGround,
    lanes: &'a LaneIndex,
    graph: &'a RoadGraph,
    cars: &'a [Vehicle],
    /// Whether the ground around a point has loaded.
    loaded: &'a dyn Fn(DVec3) -> bool,
}

impl Rescue {
    pub fn new(graph: &RoadGraph) -> Self {
        Self {
            dead_ends: pitstop_traffic::dead_ends(graph),
            rested: REST,
            ..default()
        }
    }

    /// Puts the car back on the road it last drove down, near there.
    pub fn back_on_road(&mut self) {
        self.ask(Ask::Road);
    }

    /// Puts the car, facing `yaw` at `pos`, on the road past what stands in its
    /// way there: on its `route` where that goes on. Not at the end of a road.
    fn past(&mut self, graph: &RoadGraph, lanes: &LaneIndex, route: &HashSet<LaneId>, at: Spot) {
        let Some((mut lane, along)) = lanes.nearest(at.pos, at.yaw) else {
            return;
        };
        let mut left = f64::from(along) + PAST;
        loop {
            let on = &graph.lanes[lane as usize];
            let length = f64::from(on.length);
            if left <= length {
                let (pos, dir) = crate::route::at(&on.path, left);
                let yaw = crate::route::yaw_of(dir);
                return self.ask(Ask::Past(Spot { pos, yaw }));
            }
            let ways = on.outgoing.iter();
            let mut ways = ways.map(|&c| &graph.connections[c as usize]);
            let routed = ways.find(|c| route.contains(&c.to));
            let Some(way) = routed.or_else(|| crate::route::next(graph, lane, 0)) else {
                return;
            };
            left = (left - length - f64::from(way.length)).max(0.0);
            lane = way.to;
        }
    }

    /// Puts the car on the road nearest the ground point `at`, `(x, z)` in
    /// world meters, anywhere on the map.
    pub fn move_to(&mut self, at: DVec2) {
        self.ask(Ask::Near(at));
    }

    /// The road `move_to` looks on first for the ground point `at`: the name
    /// of its street, empty where it has none, and the point on it nearest.
    /// None where no road is near.
    pub fn road_near(&self, graph: &RoadGraph, at: DVec2) -> Option<(String, DVec2)> {
        if graph.lanes_near(at - NEAR, at + NEAR).is_empty() {
            return None;
        }
        let places = spot::places(graph, &self.dead_ends, &want(graph, at));
        let first = places.first()?;
        let on = flat(first.spot.pos);
        (on.distance(at) < NEAR).then(|| (first.street(graph).to_string(), on))
    }

    fn ask(&mut self, ask: Ask) {
        if !self.busy() {
            self.ask = Some(ask);
        }
    }

    /// Whether a move is under way: the car does not drive, and another
    /// move asked for is not begun.
    pub fn busy(&self) -> bool {
        self.ask.is_some() || !matches!(self.stage, Stage::Idle | Stage::In)
    }

    /// Whether the picture is black and the car on its way: it neither
    /// drives nor touches anything. Until then it rolls on.
    pub fn away(&self) -> bool {
        matches!(self.stage, Stage::Search(_) | Stage::Black(..))
    }

    /// How dark the picture is, 0 to 1.
    pub fn shade(&self) -> f64 {
        self.shade
    }

    /// What to say of the move, if anything, from when the picture is black.
    pub fn says(&self) -> Option<&str> {
        let told = match self.stage {
            Stage::Idle => self.rested < self.told,
            Stage::Out => false,
            _ => true,
        };
        (told && !self.title.is_empty()).then_some(&self.title)
    }

    /// How many times the car was put down, for what follows it.
    pub fn moves(&self) -> u32 {
        self.moves
    }

    /// Sets the car down where the drive begins, and has something to say if
    /// that is on a street and it was left on a freeway or a ramp.
    fn set_out(
        &mut self,
        player: &mut Player,
        world: &WorldGround,
        lanes: &LaneIndex,
        graph: &RoadGraph,
    ) {
        let freeway = |p: DVec3| {
            let class = spot::class_at(graph, flat(p), Some(p.y));
            matches!(class, Some(RoadClass::Motorway | RoadClass::Ramp))
        };
        let left_on = freeway(player.now.pos);
        player.arrive(world, lanes, graph);
        self.moves += 1;
        let at = player.now.pos;
        if left_on && !freeway(at) {
            self.title = "Moved off the freeway".into();
            if let Some((lane, _)) = lanes.nearest(at, player.yaw()) {
                let segment = graph.lanes[lane as usize].segment;
                let street = &graph.segments[segment as usize].name;
                if !street.is_empty() {
                    self.title += &format!(" to {street}");
                }
            }
            (self.told, self.rested) = (TOLD_FIRST, 0.0);
        }
    }

    /// Moves on by `dt` seconds.
    fn tick(&mut self, dt: f64, a: &mut Around) {
        self.rested += dt;
        match &mut self.stage {
            Stage::Idle | Stage::In => {
                if matches!(self.stage, Stage::In) {
                    self.shade = (self.shade - dt / IN).max(0.0);
                    if self.shade == 0.0 {
                        self.stage = Stage::Idle;
                    }
                }
                if a.player.stray && self.rested > REST {
                    self.ask(Ask::Road);
                }
                if self.ask.is_some() {
                    self.stage = Stage::Out;
                } else {
                    self.note(dt, a);
                }
            }
            Stage::Out => {
                self.shade = (self.shade + dt / OUT).min(1.0);
                if self.shade == 1.0 {
                    let ask = self.ask.take().unwrap_or(Ask::Road);
                    self.stage = Stage::Search(self.search(ask, a));
                }
            }
            Stage::Search(search) => {
                if let Some(car) = search.step(dt, a) {
                    a.player.put(car);
                    let (pos, yaw) = (a.player.now.pos, a.player.yaw());
                    (self.put, self.good) = (Some(flat(pos)), Some(Spot { pos, yaw }));
                    self.moves += 1;
                    self.stage = Stage::Black(BLACK.0, BLACK.1);
                }
            }
            Stage::Black(left, frames) => {
                (*left, *frames) = (*left - dt, frames.saturating_sub(1));
                if *left <= 0.0 && *frames == 0 {
                    self.rested = 0.0;
                    self.stage = Stage::In;
                }
            }
        }
    }

    fn search(&mut self, ask: Ask, a: &Around) -> Search {
        let (pos, yaw) = (a.player.now.pos, a.player.yaw());
        let home = Spot { pos, yaw };
        self.title.clear();
        self.told = 0.0;
        let want = match ask {
            Ask::Road => {
                self.title += BACK_ON;
                self.told = TOLD;
                // Not where it is: a car thrown over a median lies beside
                // the road that goes the other way.
                let Spot { pos, yaw } = self.good.unwrap_or(home);
                let class = spot::class_at(a.graph, flat(pos), Some(pos.y));
                Want {
                    at: flat(pos),
                    from: Some((pos.y, yaw)),
                    freeway: class == Some(RoadClass::Motorway),
                    ramp: class == Some(RoadClass::Ramp),
                    avoid: self.put,
                }
            }
            Ask::Past(Spot { pos, yaw }) => {
                self.title += BACK_ON;
                self.told = TOLD;
                let class = spot::class_at(a.graph, flat(pos), Some(pos.y));
                Want {
                    at: flat(pos),
                    from: Some((pos.y, yaw)),
                    freeway: class == Some(RoadClass::Motorway),
                    ramp: class == Some(RoadClass::Ramp),
                    avoid: Some(flat(home.pos)),
                }
            }
            Ask::Near(at) => want(a.graph, at),
        };
        let places = spot::places(a.graph, &self.dead_ends, &want);
        if let Ask::Near(at) = ask {
            // A start by its name, any other place by its street's.
            let street = places.first().map_or("", |p| p.street(a.graph));
            self.title += start(at).unwrap_or(street);
        }
        let mut search = Search {
            places,
            picked: matches!(ask, Ask::Near(_)),
            areas: 0,
            back: [home].into_iter().chain(self.good).collect(),
            goal: home,
            returning: false,
            waited: 0.0,
            frames: 0,
            total: 0.0,
        };
        if let Some(first) = search.places.first() {
            search.goal = first.spot;
        }
        search
    }

    /// Notes where the car drives well, down a lane, or else where it begins,
    /// and whether it has got away from where it was put.
    fn note(&mut self, dt: f64, a: &Around) {
        self.noted += dt;
        if self.noted < NOTE {
            return;
        }
        self.noted = 0.0;
        let (t, yaw) = (&a.player.now, a.player.yaw());
        let at = flat(t.pos);
        self.put = self.put.filter(|p| p.distance(at) < AWAY);
        let contact = a.world.ground.contact(t.pos.x, t.pos.z, t.pos.y);
        let stands = (t.rot * DVec3::Y).y > 0.9
            && t.wheels.iter().all(|w| w.contact)
            && contact.is_some_and(|c| c.surface == Surface::Asphalt);
        let drives = a.lanes.nearest(t.pos, yaw).is_some_and(|(lane, along)| {
            let lane = &a.graph.lanes[lane as usize];
            let (middle, way) = crate::route::at(&lane.path, f64::from(along));
            middle.distance(t.pos) < f64::from(lane.width)
                && t.vel.dot(way) > DRIVING
                && (t.rot * DVec3::NEG_Z).dot(way) > ALONG
        });
        if stands && (drives || self.good.is_none()) {
            self.good = Some(Spot { pos: t.pos, yaw });
        }
    }
}

impl Search {
    /// Holds the car at the goal and looks round there once it has loaded.
    /// Returns the car standing where it is to go on from: at a place that
    /// will do, else where it goes back to.
    fn step(&mut self, dt: f64, a: &mut Around) -> Option<Car> {
        a.player.hold(self.goal);
        self.waited += dt;
        self.total += dt;
        self.frames += 1;
        let loaded = self.frames > ASKED && (a.loaded)(self.goal.pos);
        if !loaded && self.waited < WAIT {
            return None;
        }
        let (world, spec) = (a.world, &a.player.spec);
        if self.returning {
            let pos = world.settle(self.goal.pos);
            let spot = Spot { pos, ..self.goal };
            if spot::fits(world, spec, spot, false) {
                if let Some(car) = spot::stand(world, spec, spot, false) {
                    return Some(car);
                }
            }
        } else {
            let here = flat(self.goal.pos);
            let (near, far) = std::mem::take(&mut self.places)
                .into_iter()
                .partition(|p| flat(p.spot.pos).distance(here) < AREA);
            self.places = far;
            self.areas += 1;
            let near: Vec<Place> = near;
            if let Some(car) = spot::best(world, a.graph, spec, a.cars, &near, self.picked) {
                return Some(car);
            }
            if let Some(next) = self.places.first().map(|p| p.spot) {
                if self.areas < AREAS && self.total < SEARCH {
                    self.go(next);
                    return None;
                }
            }
        }
        self.returning = true;
        match self.back.pop() {
            Some(back) => {
                self.go(back);
                None
            }
            // Nowhere stands, not even where it was: the picture comes back
            // all the same, and the car is not left in the dark.
            None => Some(Car::new(spec.clone(), self.goal.pos, self.goal.yaw)),
        }
    }
}

pub struct RescuePlugin;

impl Plugin for RescuePlugin {
    fn build(&self, app: &mut App) {
        let rescue = Rescue::new(&app.world().resource::<Roads>().0);
        app.insert_resource(rescue)
            .init_resource::<prompt::Hold>()
            .add_systems(Startup, prompt::spawn)
            .add_systems(Update, (prompt::look, prompt::press, carry).chain())
            .add_systems(Update, set_out.run_if(|| WORLD_LOADED.load(Relaxed)));
    }
}

/// Sets the car down where the drive begins as soon as the ground there has
/// loaded: some frames before `ready`, so nobody sees it move.
fn set_out(
    (world, lanes, roads): (Res<WorldGround>, Res<Lanes>, Res<Roads>),
    mut rescue: ResMut<Rescue>,
    mut player: ResMut<Player>,
) {
    if !player.arrived {
        rescue.set_out(&mut player, &world, &lanes.0, &roads.0);
    }
}

/// Runs the move on the real clock, as the break's is, whatever the game's
/// own does.
fn carry(
    time: Res<Time<Real>>,
    (session, switches): (Res<Session>, Res<Switches>),
    (world, lanes, roads): (Res<WorldGround>, Res<Lanes>, Res<Roads>),
    (traffic, streaming): (Res<Traffic>, Res<Streaming>),
    mut rescue: ResMut<Rescue>,
    mut player: ResMut<Player>,
    mut state: ResMut<PlayerState>,
) {
    if !READY.load(Relaxed) {
        return;
    }
    // The drive is ending: the car stays where it is to be left.
    if matches!(session.phase, Phase::Fading { .. } | Phase::Over(_))
        && matches!(rescue.stage, Stage::Idle | Stage::In)
    {
        rescue.ask = None;
        return;
    }
    let mut around = Around {
        player: &mut player,
        world: &world,
        lanes: &lanes.0,
        graph: &roads.0,
        cars: traffic.cars(),
        loaded: &|p| streaming.settled(p.x, p.z),
    };
    rescue.tick(time.delta_secs_f64().min(0.1), &mut around);
    if rescue.busy() {
        state.0 = player.observe(&switches);
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use pitstop_map::{
        fixtures::shaped_city,
        tile::{Building, HeightGrid, Tile},
    };
    use std::sync::Arc;

    const DT: f64 = 1.0 / 60.0;

    pub struct City {
        pub graph: Arc<RoadGraph>,
        lanes: LaneIndex,
        pub world: WorldGround,
    }

    /// Streets 120 m apart from -180 to 60 both ways, on flat ground in the
    /// `tiles` given, with `buildings` in the first of them.
    pub fn city(tiles: &[(i32, i32)], buildings: Vec<Building>) -> City {
        let graph = Arc::new(shaped_city(3));
        let mut world = WorldGround::new(graph.clone());
        let mut buildings = Some(buildings);
        for &(tx, tz) in tiles {
            world.add(&Tile {
                tx,
                tz,
                terrain: HeightGrid {
                    n: 2,
                    cell: 512.0,
                    heights: vec![0.0; 4],
                },
                buildings: buildings.take().unwrap_or_default(),
                trees: Vec::new(),
                lights: Vec::new(),
                areas: Vec::new(),
                rails: Vec::new(),
            });
        }
        let lanes = LaneIndex::new(&graph);
        City {
            graph,
            lanes,
            world,
        }
    }

    impl City {
        /// Moves `player` on by `dt` s with `controls`.
        pub fn step(&self, player: &mut Player, dt: f64, controls: pitstop_vehicle::Controls) {
            player.step(dt, controls, &self.world, &self.lanes, &self.graph);
        }
    }

    pub const ALL: [(i32, i32); 4] = [(-1, -1), (-1, 0), (0, -1), (0, 0)];

    /// Runs the move under way to its end, the ground having `loaded` or
    /// not, and returns how long the picture was not clear, s, and what was
    /// said on the black.
    fn run(
        rescue: &mut Rescue,
        player: &mut Player,
        city: &City,
        loaded: bool,
    ) -> (f64, Option<String>) {
        let mut time = 0.0;
        let mut said = None;
        let mut darkest = 0.0_f64;
        while rescue.busy() || rescue.shade > 0.0 {
            let mut around = Around {
                player,
                world: &city.world,
                lanes: &city.lanes,
                graph: &city.graph,
                cars: &[],
                loaded: &|_| loaded,
            };
            rescue.tick(DT, &mut around);
            darkest = darkest.max(rescue.shade);
            if rescue.shade == 1.0 {
                said = rescue.says().map(String::from);
            }
            time += DT;
            assert!(time < 20.0, "black for ever");
        }
        assert_eq!(darkest, 1.0);
        (time, said)
    }

    /// Standing on a lane, upright, at rest and in neutral.
    fn on_the_road(player: &Player, city: &City) -> bool {
        let t = &player.now;
        let ground = city.world.ground.contact(t.pos.x, t.pos.z, t.pos.y);
        ground.is_some_and(|c| c.surface == Surface::Asphalt && (c.height - t.pos.y).abs() < 0.1)
            && (t.rot * DVec3::Y).y > 0.99
            && t.wheels.iter().all(|w| w.contact)
            && t.speed < 0.1
            && t.gear == 0
            && !player.stray
    }

    #[test]
    fn a_move_puts_the_car_on_the_road_near_the_place_asked_for() {
        let city = city(&ALL, Vec::new());
        let mut player = Player::new(DVec3::new(-150.0, 0.0, -178.0), 0.0);
        let mut rescue = Rescue::new(&city.graph);
        let at = DVec2::new(20.0, 50.0);
        rescue.move_to(at);
        rescue.back_on_road();
        let (street, _) = rescue.road_near(&city.graph, at).unwrap();
        let (time, said) = run(&mut rescue, &mut player, &city, true);
        assert_eq!(said, Some(street), "the black says where it goes");
        let end = flat(player.now.pos);
        assert!(end.distance(at) < 30.0, "at {end}: the first ask holds");
        assert!(on_the_road(&player, &city) && rescue.moves() == 1);
        assert!(time < 1.5, "{time} s");
        // Asked again without driving off: somewhere else.
        rescue.back_on_road();
        run(&mut rescue, &mut player, &city, true);
        assert!(flat(player.now.pos).distance(end) > 30.0);
        assert!(on_the_road(&player, &city) && rescue.moves() == 2);
        let (name, _, at) = PLACES[1];
        rescue.move_to(at);
        let (_, said) = run(&mut rescue, &mut player, &city, true);
        assert_eq!(said.as_deref(), Some(name));
    }

    #[test]
    fn a_car_blocked_on_its_way_goes_on_past_what_blocks_it() {
        // A house across the eastward street, from 3 m before its nose on.
        let house = |x: f64| Building {
            footprint: [(0.0, -9.0), (12.0, -9.0), (12.0, 9.0), (0.0, 9.0)]
                .map(|(a, b)| DVec2::new(x + a, -180.0 + b))
                .to_vec(),
            base_y: 0.0,
            height: 6.0,
            kind: default(),
            name: None,
        };
        let city = city(&ALL, vec![house(-145.0)]);
        let east = -std::f64::consts::FRAC_PI_2;
        let mut player = Player::new(DVec3::new(-150.3, 0.0, -178.35), east);
        let here = Spot {
            pos: player.now.pos,
            yaw: east,
        };
        assert!(spot::blocked(&city.world, &player.spec, here, 4.0));
        let mut rescue = Rescue::new(&city.graph);
        rescue.past(&city.graph, &city.lanes, &default(), here);
        run(&mut rescue, &mut player, &city, true);
        let (at, way) = (player.now.pos, player.now.rot * DVec3::NEG_Z);
        assert!(at.x > -133.0 && (at.z + 178.35).abs() < 3.0, "at {at}");
        assert!(way.x > 0.99 && on_the_road(&player, &city), "{way}");
        let there = Spot { pos: at, yaw: east };
        assert!(!spot::blocked(&city.world, &player.spec, there, 4.0));
    }

    #[test]
    fn a_car_thrown_over_the_road_goes_back_to_the_way_it_drove() {
        let city = city(&ALL, Vec::new());
        // The street at z = -180: eastward south of its middle, back north.
        let east = -std::f64::consts::FRAC_PI_2;
        let (there, over) = (
            DVec3::new(-130.0, 0.0, -178.35),
            DVec3::new(-120.0, 0.0, -181.65),
        );
        let mut player = Player::new(there, east);
        let mut rescue = Rescue::new(&city.graph);
        let mut see = |player: &mut Player, vel: DVec3| {
            let none = pitstop_vehicle::Controls::default();
            player.step(DT, none, &city.world, &city.lanes, &city.graph);
            (player.now.vel, player.now.speed) = (vel, vel.length());
            for _ in 0..40 {
                let mut around = Around {
                    player,
                    world: &city.world,
                    lanes: &city.lanes,
                    graph: &city.graph,
                    cars: &[],
                    loaded: &|_| true,
                };
                rescue.tick(DT, &mut around);
            }
        };
        see(&mut player, DVec3::X * 20.0);
        // Over the middle, turned round, and sliding on the way it went.
        player.place(over, -east);
        see(&mut player, DVec3::X * 8.0);
        player.place(over, -east);
        rescue.back_on_road();
        assert_eq!(rescue.says(), None);
        run(&mut rescue, &mut player, &city, true);
        let (at, way) = (player.now.pos, player.now.rot * DVec3::NEG_Z);
        assert!((at.z + 178.35).abs() < 0.5 && way.x > 0.99, "{at} {way}");
        assert_eq!(rescue.says(), Some(BACK_ON));
        // Put down elsewhere since, that is the road to go back to.
        rescue.move_to(DVec2::new(20.0, 50.0));
        run(&mut rescue, &mut player, &city, true);
        assert_eq!(rescue.says(), None);
        let there = flat(player.now.pos);
        rescue.back_on_road();
        run(&mut rescue, &mut player, &city, true);
        assert!(flat(player.now.pos).distance(there) < 150.0);
    }

    #[test]
    fn over_a_hole_in_the_map_it_goes_back_to_where_it_drove_well() {
        // Ground a kilometer from the streets only, with the car on it.
        let city = city(&[(-3, -3)], Vec::new());
        let home = DVec3::new(-1100.0, 0.0, -1100.0);
        let good = Spot {
            pos: DVec3::new(-1200.0, 0.0, -1200.0),
            yaw: 1.0,
        };
        // Whether or not anything ever says that the ground has loaded.
        for loaded in [true, false] {
            for (noted, back) in [(Some(good), good.pos), (None, home)] {
                let mut player = Player::new(home, 0.0);
                let mut rescue = Rescue::new(&city.graph);
                rescue.good = noted;
                rescue.move_to(DVec2::new(20.0, 50.0));
                let (time, _) = run(&mut rescue, &mut player, &city, loaded);
                let end = player.now.pos;
                assert!(end.distance(back) < 0.5, "ends at {end}");
                assert!(player.now.wheels.iter().all(|w| w.contact));
                assert!(time < 15.0, "{time} s in the dark");
            }
        }
        // With no ground under it anywhere the picture still comes back.
        let mut player = Player::new(DVec3::new(5e3, 0.0, 5e3), 0.0);
        let mut rescue = Rescue::new(&city.graph);
        rescue.back_on_road();
        run(&mut rescue, &mut player, &city, true);
        assert_eq!(rescue.shade(), 0.0);
    }

    #[test]
    fn a_drive_begins_in_place_before_a_step_and_says_if_that_is_off_the_freeway() {
        // Left in the middle of a lane, of a ramp or of a street.
        let east = -std::f64::consts::FRAC_PI_2;
        let left = DVec3::new(-120.0, 0.0, -178.35);
        for ramp in [true, false] {
            let city = city(&ALL, Vec::new());
            let (mut graph, world) = ((*city.graph).clone(), city.world);
            let (lane, _) = city.lanes.nearest(left, east).unwrap();
            let segment = graph.lanes[lane as usize].segment as usize;
            if ramp {
                graph.segments[segment].class = RoadClass::Ramp;
            }
            let mut app = App::new();
            app.insert_resource(Rescue::new(&graph))
                .insert_resource(Player::new(left, east))
                .insert_resource(Lanes(LaneIndex::new(&graph)))
                .insert_resource(world)
                .insert_resource(Roads(Arc::new(graph)))
                .add_systems(Update, set_out);
            app.update();
            let at = app.world().resource::<Player>().now.pos;
            assert!(at.distance(left) > 0.3, "still at {at}");
            app.update();
            let player = app.world().resource::<Player>();
            assert_eq!(player.now.pos, at, "set down once");
            let rescue = app.world().resource::<Rescue>();
            assert_eq!(rescue.moves(), 1, "for the camera");
            let says = rescue.says().map(String::from);
            let moved = says.is_some_and(|s| s.starts_with("Moved off the freeway to Street "));
            assert_eq!(moved, ramp, "{:?}", rescue.says());
        }
    }

    #[test]
    fn a_car_off_the_map_is_put_back_on_the_road() {
        let city = city(&ALL, Vec::new());
        let mut player = Player::new(DVec3::new(600.0, 0.0, 20.0), 0.0);
        player.arrived = true;
        let mut rescue = Rescue::new(&city.graph);
        let mut lowest = 0.0_f64;
        for _ in 0..600 {
            if !rescue.busy() {
                let none = pitstop_vehicle::Controls::default();
                player.step(DT, none, &city.world, &city.lanes, &city.graph);
            }
            lowest = lowest.min(player.now.pos.y);
            let mut around = Around {
                player: &mut player,
                world: &city.world,
                lanes: &city.lanes,
                graph: &city.graph,
                cars: &[],
                loaded: &|_| true,
            };
            rescue.tick(DT, &mut around);
        }
        assert!(lowest < -1.0, "never fell");
        assert_eq!(rescue.moves(), 1);
        assert!(on_the_road(&player, &city), "at {}", player.now.pos);
    }
}
