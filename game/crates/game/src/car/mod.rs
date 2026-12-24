//! The player's car, chosen from the catalogue: stepped at 60 Hz on the
//! loaded ground, pushed out of building walls and off trees and poles, and
//! put back on a lane when it leaves the map. Its model follows the
//! simulation, with a working cockpit, lamps and mirrors.

mod cockpit;
mod dents;
mod glass;
mod headlights;
pub mod lights;
pub mod mirrors;
mod model;
mod others;
pub(crate) mod paint;
mod real;
mod touch;
mod view;

use crate::autodrive::{self, Autodrive};
use crate::firsts::{nothing_to_hide, AddSample, Sample};
use crate::ground::WorldGround;
use crate::input::{self, Switches};
use crate::ipc::{self, READY};
use crate::race::{on_the_grid, Racing};
use crate::rescue::{
    spot::{self, Place, Want, AHEAD, FAR},
    Rescue,
};
use crate::session::{curbside, Spot};
use crate::step::Step;
use crate::world::Roads;
use crate::Args;
use crate::{route, save};
use bevy::{
    math::{DQuat, DVec3},
    prelude::*,
};
use pitstop_core::ground::Ground;
use pitstop_core::ipc::{GameSettings, Gearbox};
use pitstop_core::save::{Learned, SaveFile};
use pitstop_map::{
    graph::{RoadClass, RoadGraph},
    index::LaneIndex,
};
use pitstop_race::CarId;
use pitstop_traffic::PlayerObs;
use pitstop_vehicle::cars::{self, Entry};
use pitstop_vehicle::{collide, Assists, Car, CarSpec, Controls, Level, Telemetry, Tune};
use std::sync::atomic::Ordering::Relaxed;

/// Seconds with no wheel on the ground before the car is set back on its
/// wheels: off the map, under the ground or not upright, and upright over
/// ground, as when thrown by a curb.
const LOST: f64 = 0.5;
const AIRBORNE: f64 = 3.0;
/// With its center this far under the ground, m, it is put back on the road
/// at once, as when the ground there loads over it.
const DEEP: f64 = 1.0;
/// Walls and posts this close to the car's middle are checked each step, m.
const REACH: f64 = 6.0;
/// Half the height of the car's box, m.
const HALF_HEIGHT: f64 = 0.65;
/// A car left further than this from a drive lane, or with a wall this close
/// to its middle, starts by the nearest street instead, m.
pub const ROADSIDE: f64 = 6.0;
const CLEARANCE: f64 = 2.5;
/// Places looked at for a free curb to start at, and how much further along
/// the street the car was left on one may be than a free stretch of lane, m.
const CURBS: usize = 60;
const TO_CURB: f64 = 40.0;

/// Add after the world plugin, which brings the road graph.
pub struct CarPlugin;

impl Plugin for CarPlugin {
    fn build(&self, app: &mut App) {
        let graph = app.world().resource::<Roads>().0.clone();
        let lanes = LaneIndex::new(&graph);
        let args = app.world().resource::<Args>();
        let saved = save::load();
        let (pos, yaw) = saved.as_ref().map_or_else(
            || start(&graph, &lanes),
            |s| (DVec3::from_array(s.pos), s.yaw),
        );
        let mut player = Player::to_drive(pos, yaw);
        if let Some(id) = player.start_in(args.car.as_deref(), saved.as_ref()) {
            error!("there is no car {id} to drive in the catalogue");
        }
        if let Some(saved) = saved {
            player.learned = saved.learned();
            (player.odometer, player.app_car) = (saved.odometer_m, saved.app_car);
            player.cockpit = saved.cockpit;
            player.driven_at = saved.driven_at;
        }
        let auto = args.autodrive;
        app.insert_resource(player)
            .insert_resource(Autodrive::for_map(auto, &graph))
            .insert_resource(Lanes(lanes))
            .init_resource::<Switches>()
            .init_resource::<PlayerState>()
            .init_resource::<mirrors::MirrorQuality>()
            .add_plugins((others::plugin, touch::plugin, view::plugin, dents::plugin))
            .add_sample(Sample {
                show: glass::sample,
                hide: nothing_to_hide,
            })
            .add_systems(FixedUpdate, drive.in_set(Step::Player))
            .add_systems(
                Update,
                (
                    switches,
                    autodrive::toggle,
                    model::build,
                    model::place.after(model::build),
                    cockpit::animate,
                    lights::glow,
                    lights::raise,
                    headlights::mount,
                    (headlights::dusk, headlights::shine).chain(),
                ),
            )
            .add_systems(Last, save::on_exit.before(ipc::exit_on_request));
    }
}

/// The drive lanes, for finding the one under a point.
#[derive(Resource)]
pub struct Lanes(pub LaneIndex);

/// What traffic sees of the player, updated every step.
#[derive(Resource, Default)]
pub struct PlayerState(pub PlayerObs);

#[derive(Resource)]
pub struct Player {
    /// The car's place in the catalogue, the paint chosen from it, the parts on
    /// it, none on a car as it was built, and its spec with them.
    pub entry: &'static Entry,
    pub paint: usize,
    pub tune: Option<Tune>,
    pub spec: CarSpec,
    /// Where the driver sits, once the model has said.
    cabin: model::Cabin,
    pub car: Car,
    /// Telemetry before and after the last step, to draw between steps.
    pub before: Telemetry,
    pub now: Telemetry,
    /// The controls of the last step.
    pub controls: Controls,
    /// How much the car helps, and the helpers that makes with the gearbox
    /// and the switches the player set.
    pub level: Level,
    pub assists: Assists,
    /// Meters driven.
    pub odometer: f64,
    /// The car the app last asked for and got (see the save).
    pub app_car: Option<String>,
    /// Whether the player last chose the driver's seat over the chase view.
    pub cockpit: bool,
    /// What the player has learned, and when they last drove (see the save).
    pub learned: Learned,
    pub driven_at: u64,
    /// Seconds since a wheel last touched the ground.
    lost: f64,
    /// Whether the car has been set on the loaded ground.
    pub(crate) arrived: bool,
    /// Off the map or thrown where it cannot be set on its wheels, until it
    /// is put back on the road (`rescue`).
    pub(crate) stray: bool,
}

impl Player {
    /// As [`Player::new`], for the player to drive: an automatic on street
    /// parts at the first level of help.
    pub fn to_drive(pos: DVec3, yaw: f64) -> Self {
        let mut player = Self::new(pos, yaw);
        player.assists.auto_shift = true;
        player.set_level(Level::default());
        player.set_tune(Tune::STREET);
        player
    }

    /// Puts other parts on the car, on the move too.
    pub fn set_tune(&mut self, tune: Tune) {
        self.tune = Some(tune);
        self.spec = self.entry.spec().fitted(tune);
        self.car.fit(self.spec.clone());
    }

    /// Changes how much the car helps, on the move too. The gearbox and the
    /// clutch stay as they are.
    pub fn set_level(&mut self, level: Level) {
        self.level = level;
        self.assists = Assists {
            auto_clutch: self.assists.auto_clutch,
            auto_shift: self.assists.auto_shift,
            ..Assists::at(level)
        };
    }

    /// The catalogue's first car at rest in neutral at `pos`, with the calm
    /// helpers of [`Assists::default`].
    pub fn new(pos: DVec3, yaw: f64) -> Self {
        let entry = cars::first();
        let spec = entry.spec();
        let car = Car::new(spec.clone(), pos, yaw);
        let now = car.telemetry();
        Self {
            entry,
            paint: 0,
            tune: None,
            spec,
            cabin: model::Cabin::default(),
            car,
            before: now,
            now,
            controls: Controls::default(),
            level: Level::default(),
            assists: Assists::default(),
            odometer: 0.0,
            app_car: None,
            cockpit: false,
            learned: Learned::default(),
            driven_at: 0,
            lost: 0.0,
            arrived: false,
            stray: false,
        }
    }

    /// Swaps to the catalogue's car `id` in its `paint` (the first if there
    /// is no such paint), where the car stands, if it is at rest; it comes on
    /// street parts if this one has any. A test car is never swapped to, only
    /// repainted. Returns whether it did; the model follows and the choice is
    /// saved. This and [`cars::catalogue`] are what a menu needs.
    pub fn choose(&mut self, id: &str, paint: usize) -> bool {
        let here = self.entry.id == id;
        cars::entry(id)
            .filter(|e| !e.fixture || here)
            .is_some_and(|e| self.take(e, paint))
    }

    /// Starts in the car `--car` asks for, which may be a test car, else in
    /// the saved one, which may not, in the saved paint. Returns an id it
    /// found no such car for.
    fn start_in<'a>(
        &mut self,
        asked: Option<&'a str>,
        saved: Option<&'a SaveFile>,
    ) -> Option<&'a str> {
        let paint = saved.map_or(0, |s| s.paint);
        let (id, chosen) = match (asked, saved) {
            (Some(id), _) => (id, cars::entry(id).is_some_and(|e| self.take(e, paint))),
            (None, Some(s)) => (s.car.as_str(), self.choose(&s.car, paint)),
            (None, None) => return None,
        };
        (!chosen).then_some(id)
    }

    /// Swaps to `entry`, a test car or not, as [`Player::choose`] does.
    fn take(&mut self, entry: &'static Entry, paint: usize) -> bool {
        if !self.at_rest() {
            return false;
        }
        self.paint = if paint < entry.paints.len() { paint } else { 0 };
        if entry.id != self.entry.id {
            (self.entry, self.spec) = (entry, entry.spec());
            if self.tune.is_some() {
                self.set_tune(Tune::STREET);
            }
            self.place(self.now.pos, self.yaw());
        }
        true
    }

    /// Stopped, or as good as.
    pub fn at_rest(&self) -> bool {
        self.now.speed < 0.1
    }

    /// Puts the car at rest in neutral with its ground point at `pos`.
    pub fn place(&mut self, pos: DVec3, yaw: f64) {
        self.put(Car::new(self.spec.clone(), pos, yaw));
    }

    /// Goes on in `car`, a car like this one standing somewhere.
    pub fn put(&mut self, car: Car) {
        self.car = car;
        self.now = self.car.telemetry();
        self.before = self.now;
        (self.lost, self.stray) = (0.0, false);
    }

    /// Keeps the car at rest at `spot`, no control pressed, wherever it was
    /// left before.
    pub fn hold(&mut self, spot: Spot) {
        self.arrived = true;
        self.controls = Controls::default();
        self.place(spot.pos, spot.yaw);
    }

    /// The driver's eye in the car's frame: x right, y up, z back.
    pub fn eye(&self) -> DVec3 {
        model::origin(&self.spec) + self.cabin.eye.as_dvec3()
    }

    /// The box the eye can move in, corners in the car's frame, at least 5 cm
    /// clear of the cabin: a view with its near plane at 5 cm or less never
    /// cuts into the trim.
    pub fn head_room(&self) -> [DVec3; 2] {
        self.cabin
            .head_room
            .map(|c| model::origin(&self.spec) + c.as_dvec3())
    }

    pub fn yaw(&self) -> f64 {
        route::yaw_of(self.now.rot * DVec3::NEG_Z)
    }

    /// At rest with the handbrake on.
    pub fn parked(&self) -> bool {
        self.controls.handbrake && self.now.speed < 0.1
    }

    /// The ground point and rotation a share `a` of the way through the last step.
    pub fn pose(&self, a: f64) -> (DVec3, DQuat) {
        (
            self.before.pos.lerp(self.now.pos, a),
            self.before.rot.slerp(self.now.rot, a),
        )
    }

    /// Sets the car on the ground where it was left, or at the curb beside
    /// it when that is in the road; else at the nearest place that suits on
    /// the same street, facing the same way; and by the nearest street that
    /// suits when there is none, or it was left off the road, on a freeway
    /// or a ramp, or over no ground, as a save from another map can be. A
    /// place it was not left at has a clear road straight ahead, as a
    /// driver's first press is the throttle: in the lane if no curb near it
    /// has.
    pub(crate) fn arrive(&mut self, world: &WorldGround, lanes: &LaneIndex, graph: &RoadGraph) {
        self.arrived = true;
        let half_width = self.spec.half_extents.x;
        let curb = |pos: DVec3, yaw: f64| {
            let spot = curbside(world, lanes, graph, pos, yaw, half_width);
            let pos = world.settle(spot.pos);
            Spot { pos, ..spot }
        };
        let (p, yaw) = (self.now.pos, self.yaw());
        // How far off the nearest lane is, if a street's: in a junction, more
        // than `ROADSIDE`.
        let street = lanes.nearest(p, yaw).and_then(|(lane, along)| {
            let lane = &graph.lanes[lane as usize];
            let (q, _) = route::at(&lane.path, f64::from(along));
            let class = graph.segments[lane.segment as usize].class;
            (!matches!(class, RoadClass::Motorway | RoadClass::Ramp))
                .then(|| spot::flat(q).distance(spot::flat(p)))
        });
        let here = curb(p, yaw);
        let left_there = spot::flat(here.pos).distance(spot::flat(p)) < 0.01;
        let clear = street.is_some_and(|away| away < ROADSIDE)
            && world.ground.contact(p.x, p.z, p.y).is_some()
            && !walled_in(world, p)
            && spot::fits(world, &self.spec, here, false)
            && spot::way_out(world, lanes, graph, &self.spec, here)
            && (left_there || spot::straight_ahead(world, &self.spec, here, AHEAD));
        let stands = || spot::stand(world, &self.spec, here, false);
        if let Some(car) = clear.then(stands).flatten() {
            return self.put(car);
        }
        let want = Want {
            at: spot::flat(p),
            from: street.map(|_| (p.y, yaw)),
            ..default()
        };
        let places = spot::places(graph, &pitstop_traffic::dead_ends(graph), &want);
        let at_curb = |place: &Place| {
            let spot = curb(place.spot.pos, place.spot.yaw);
            let fits = spot::fits(world, &self.spec, spot, true)
                && spot::way_out(world, lanes, graph, &self.spec, spot)
                && spot::straight_ahead(world, &self.spec, spot, AHEAD);
            fits.then(|| spot::stand(world, &self.spec, spot, true))?
        };
        let in_lane =
            |places: &[Place], ahead| spot::pick(world, graph, &self.spec, &[], places, ahead);
        let (mut own, others): (Vec<Place>, Vec<Place>) = places.into_iter().partition(|p| p.own);
        let away = |place: &Place| spot::flat(place.spot.pos).distance(want.at);
        own.sort_by(|a, b| away(a).total_cmp(&away(b)));
        let by_curb = own.iter().find_map(|p| Some((away(p), at_curb(p)?)));
        let nearer = by_curb.as_ref().map_or(f64::INFINITY, |(d, _)| d - TO_CURB);
        let nearer = own.partition_point(|p| away(p) < nearer);
        let car = in_lane(&own[..nearer], AHEAD)
            .or(by_curb.map(|(_, car)| car))
            .or_else(|| others.iter().take(CURBS).find_map(at_curb))
            .or_else(|| in_lane(&others, FAR))
            .or_else(|| in_lane(&others, AHEAD));
        match car {
            Some(car) => self.put(car),
            None => self.stray = true,
        }
    }

    /// One fixed step: drives, pushes the car out of walls and posts, and sets
    /// it back on its wheels once none that drives it has carried it for `LOST`
    /// seconds, or `AIRBORNE` seconds upright over ground: where it is in the
    /// open, else it is `stray`, as it is once `DEEP` under the ground or hung
    /// up on an edge.
    /// The first step sets the car on the ground first.
    pub fn step(
        &mut self,
        dt: f64,
        controls: Controls,
        world: &WorldGround,
        lanes: &LaneIndex,
        graph: &RoadGraph,
    ) {
        if !self.arrived {
            self.arrive(world, lanes, graph);
        }
        self.controls = controls;
        self.before = self.now;
        self.car.step(dt, &controls, &self.assists, &world.ground);
        let p = self.car.telemetry().pos;
        collide::resolve_static(&mut self.car, &world.walls_near(p.x, p.z, REACH));
        collide::resolve_posts(&mut self.car, &world.posts_near(p.x, p.z, REACH));
        self.now = self.car.telemetry();
        self.odometer += self.now.speed * dt;
        let drive = self.spec.drive.split();
        let mut wheels = self.now.wheels.iter().zip([0, 0, 1, 1]);
        let grounded = wheels.any(|(w, axle)| w.load > 0.0 && drive[axle] > 0.0);
        self.lost = if grounded { 0.0 } else { self.lost + dt };
        let p = self.now.pos;
        let upright = (self.now.rot * DVec3::Y).y > 0.5;
        let over = world.ground.contact(p.x, p.z, p.y);
        let landing = upright && over.is_some_and(|c| c.height < p.y + 0.5);
        let cg = p + self.now.rot * DVec3::Y * self.spec.cg_height;
        let on_top = world.settle(cg.with_y(p.y));
        if over.is_some_and(|c| cg.y < c.height - DEEP) {
            // Up on the ground meanwhile, not falling on through it.
            self.place(on_top, self.yaw());
            self.stray = true;
        } else if self.lost >= if landing { AIRBORNE } else { LOST } {
            // On its side, its roof or sunk into the ground in the open it
            // is set back on its wheels where it lies, under its center of
            // mass; off the map, against a wall or with only wheels that do
            // not drive it on the ground, back on the road.
            let hung = self.now.wheels.iter().any(|w| w.contact);
            if over.is_some() && !hung && !walled_in(world, p) {
                self.place(on_top, self.yaw());
            } else {
                self.stray = true;
            }
        }
    }

    /// What traffic sees of the car.
    pub fn observe(&self, s: &Switches) -> PlayerObs {
        let fwd = self.now.rot * DVec3::NEG_Z;
        let half = self.spec.half_extents;
        PlayerObs {
            pos: self.now.pos - fwd * self.spec.box_offset,
            vel: self.now.vel,
            yaw: self.yaw(),
            half_extents: DVec3::new(half.x, HALF_HEIGHT, half.y),
            signal_left: s.signal_left || s.hazards,
            signal_right: s.signal_right || s.hazards,
            horn: s.horn,
        }
    }
}

/// Whether a wall on the level of `p` is within `CLEARANCE` of it.
fn walled_in(world: &WorldGround, p: DVec3) -> bool {
    let near = world.walls_near(p.x, p.z, CLEARANCE);
    near.iter().any(|w| w.meets(p.y))
}

/// The gear as the gauges show it: D or M for the automatic or the manual
/// gearbox, and the gear; R and N with either.
pub fn gear_label(player: &Player) -> String {
    match player.now.gear {
        -1 => "R".into(),
        0 => "N".into(),
        g if player.assists.auto_shift => format!("D{g}"),
        g => format!("M{g}"),
    }
}

/// Takes the app's settings: the helpers it switches off from those of the
/// player's level, the gearbox, and the car it asks for unless the player
/// already got that one from it.
pub fn apply(player: &mut Player, s: &GameSettings) {
    let automatic = s.gearbox == Gearbox::Automatic;
    let level = Assists::at(player.level);
    player.assists = Assists {
        abs: s.abs,
        traction_control: s.traction_control && level.traction_control,
        // The automatic works its own clutch.
        auto_clutch: s.auto_clutch || automatic,
        auto_shift: automatic,
        steering: s.steer_assist,
        ..level
    };
    let Some(car) = s
        .car
        .as_ref()
        .filter(|&c| player.app_car.as_ref() != Some(c))
    else {
        return;
    };
    let paint = if player.entry.id == *car {
        player.paint
    } else {
        0
    };
    if player.choose(car, paint) {
        player.app_car = Some(car.clone());
    }
}

/// Where a car without a save starts, and its yaw: on East Santa Clara Street
/// among the shops, facing downtown's towers.
pub const START: (DVec3, f64) = (DVec3::new(170.3, 25.2, -270.8), 2.093);

/// The place in a lane nearest `START`.
fn start(graph: &RoadGraph, lanes: &LaneIndex) -> (DVec3, f64) {
    let (at, yaw) = START;
    lanes.nearest(at, yaw).map_or(START, |(lane, along)| {
        let path = &graph.lanes[lane as usize].path;
        let (p, dir) = route::at(path, f64::from(along));
        (p, route::yaw_of(dir))
    })
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn drive(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut player: ResMut<Player>,
    mut auto: ResMut<Autodrive>,
    world: Res<WorldGround>,
    lanes: Res<Lanes>,
    roads: Res<Roads>,
    mut switches: ResMut<Switches>,
    mut state: ResMut<PlayerState>,
    (rescue, racing): (Res<Rescue>, Res<Racing>),
    mut braking: Local<Option<f64>>,
) {
    // Nothing moves until the ground around the car has loaded, nor while
    // the car is being put down somewhere else.
    if !READY.load(Relaxed) || rescue.away() {
        return;
    }
    let dt = time.delta_secs_f64();
    let automatic = player.assists.auto_shift;
    auto.signal(&mut switches);
    let mut controls = if auto.on {
        auto.drive(&player, &roads.0, &lanes.0)
    } else {
        let mut keys = input::controls(&keys);
        if automatic {
            let ahead = player.now.vel.dot(player.now.rot * DVec3::NEG_Z);
            keys = input::automatic(keys, &mut braking, player.now.gear, ahead, dt);
        }
        input::hold(keys, player.now.speed, !player.assists.auto_clutch)
    };
    if automatic {
        // The autopilot's shifts too are the gearbox's to make.
        (controls.shift_up, controls.shift_down) = (false, false);
    }
    let held = racing.held(CarId(0));
    if held {
        controls = on_the_grid(controls);
    }
    let was_parked = player.parked();
    let own = player.assists;
    if auto.on {
        // It is written for the calm helpers.
        player.assists = own.calm();
    }
    player.step(dt, controls, &world, &lanes.0, &roads.0);
    player.assists = own;
    if player.parked() && !was_parked && !held {
        save::store(&player);
    }
    state.0 = player.observe(&switches);
}

fn switches(
    keys: Res<ButtonInput<KeyCode>>,
    mut switches: ResMut<Switches>,
    mut player: ResMut<Player>,
) {
    input::flip(&keys, &mut switches);
    if keys.just_pressed(input::GEARBOX) {
        let assists = &mut player.assists;
        assists.auto_shift = !assists.auto_shift;
        // The automatic works its own clutch.
        assists.auto_clutch |= assists.auto_shift;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::math::DVec2;
    use pitstop_map::{
        fixtures::shaped_city,
        graph::Turn,
        street::{LIFT, WALK},
        tile::{tile_of, Building, HeightGrid, Tile, Tree, TreeKind},
    };
    use std::f64::consts::{FRAC_PI_2, PI};
    use std::sync::Arc;

    const MPH: f64 = 0.44704;
    const DT: f64 = 1.0 / 60.0;

    /// A small city of arterial streets on flat ground at height 0, nothing
    /// beyond, with `buildings` in the tile north-west of the origin and
    /// trees 9 m tall at `trees`.
    fn city(buildings: Vec<Building>, trees: &[DVec3]) -> (Arc<RoadGraph>, LaneIndex, WorldGround) {
        let mut graph = shaped_city(3);
        for segment in &mut graph.segments {
            segment.class = RoadClass::Arterial;
        }
        let graph = Arc::new(graph);
        let lanes = LaneIndex::new(&graph);
        let mut world = WorldGround::new(graph.clone());
        for (tx, tz) in [(-1, -1), (-1, 0), (0, -1), (0, 0)] {
            world.add(&Tile {
                tx,
                tz,
                terrain: HeightGrid {
                    n: 2,
                    cell: 512.0,
                    heights: vec![0.0; 4],
                },
                buildings: if (tx, tz) == (-1, -1) {
                    buildings.clone()
                } else {
                    Vec::new()
                },
                trees: trees
                    .iter()
                    .filter(|p| tile_of(p.x, p.z) == (tx, tz))
                    .map(|&pos| Tree {
                        pos,
                        height: 9.0,
                        crown: 6.0,
                        kind: TreeKind::Broadleaf,
                    })
                    .collect(),
                lights: Vec::new(),
                areas: Vec::new(),
                rails: Vec::new(),
            });
        }
        (graph, lanes, world)
    }

    /// One step of a logged run: seconds, speed (m/s), height of the center
    /// of mass (m), pitch nose up and roll right side up (degrees), the
    /// change of velocity over the step (m/s²) and the wheels on the ground.
    #[derive(Debug, Clone, Copy)]
    struct Sample {
        t: f64,
        speed: f64,
        height: f64,
        pitch: f64,
        roll: f64,
        jolt: f64,
        grounded: usize,
        pos: DVec3,
        yaw: f64,
    }

    /// Sets the car rolling at `speed` from `from` toward `dir`, in `gear`,
    /// then drives on for `seconds`, holding that line and speed until
    /// `brake_after` meters along it, then braking. Returns every step.
    #[allow(clippy::too_many_arguments)]
    fn drive_line(
        (graph, lanes, world): &(Arc<RoadGraph>, LaneIndex, WorldGround),
        from: DVec3,
        dir: DVec3,
        speed: f64,
        gear: i8,
        seconds: f64,
        brake_after: f64,
    ) -> Vec<Sample> {
        let mut player = Player::new(world.settle(from), route::yaw_of(dir));
        // From `from` as given, even off a lane.
        player.arrived = true;
        player.assists.auto_shift = true;
        player.step(DT, Controls::default(), world, lanes, graph);
        let cg = player.now.pos + player.now.rot * DVec3::Y * player.spec.cg_height;
        let mass = player.spec.mass;
        player.car.apply_impulse(dir * speed * mass, cg);
        let right = DVec3::new(-dir.z, 0.0, dir.x);
        let mut run = Vec::new();
        for i in 0..(seconds / DT) as usize {
            let t = player.now;
            let off = (t.pos - from).dot(right);
            let turned = route::yaw_of(t.rot * DVec3::NEG_Z) - route::yaw_of(dir);
            let turned = (turned + PI).rem_euclid(2.0 * PI) - PI;
            let braking = (t.pos - from).dot(dir) > brake_after;
            let controls = Controls {
                throttle: if braking {
                    0.0
                } else {
                    (0.3 + 0.5 * (speed - t.speed)).clamp(0.0, 1.0)
                },
                brake: if braking { 1.0 } else { 0.0 },
                steer: (0.3 * off - 1.5 * turned).clamp(-1.0, 1.0),
                gear: Some(gear),
                ..Default::default()
            };
            player.step(DT, controls, world, lanes, graph);
            let now = player.now;
            let fwd = now.rot * DVec3::NEG_Z;
            let side = now.rot * DVec3::X;
            run.push(Sample {
                t: i as f64 * DT,
                speed: now.speed,
                height: (now.pos + now.rot * DVec3::Y * player.spec.cg_height).y,
                pitch: fwd.y.asin().to_degrees(),
                roll: -side.y.asin().to_degrees(),
                jolt: (now.vel - t.vel).length() / DT,
                grounded: now.wheels.iter().filter(|w| w.contact).count(),
                pos: now.pos,
                yaw: player.yaw(),
            });
        }
        run
    }

    /// Writes a run to `<PITSTOP_RUNS>/<name>.csv` when that is set.
    fn log(name: &str, run: &[Sample]) {
        let Some(dir) = std::env::var_os("PITSTOP_RUNS") else {
            return;
        };
        let mut csv =
            String::from("t,speed_mph,cg_height,pitch_deg,roll_deg,jolt,wheels_down,x,z\n");
        for s in run {
            csv += &format!(
                "{:.3},{:.2},{:.3},{:.2},{:.2},{:.1},{},{:.2},{:.2}\n",
                s.t,
                s.speed / MPH,
                s.height,
                s.pitch,
                s.roll,
                s.jolt,
                s.grounded,
                s.pos.x,
                s.pos.z
            );
        }
        std::fs::write(std::path::Path::new(&dir).join(format!("{name}.csv")), csv).unwrap();
    }

    #[test]
    fn climbs_a_curb_with_a_thump_and_is_thrown_by_it_fast() {
        // West along z = -61.65 into the T where the street from the east
        // ends at x = -180; the walk round its far side starts at x = -188.
        let city = city(Vec::new(), &[]);
        let dir = DVec3::NEG_X;
        let cg = pitstop_vehicle::coupe90().cg_height;
        for (mph, gear) in [(5.0, 1), (20.0, 2), (50.0, 3)] {
            // From the end of the lane, 18 m short of the curb, until the
            // front wheels are 3 m onto the walk, then braking.
            let speed = mph * MPH;
            let from = DVec3::new(-170.0, 0.0, -61.65);
            let seconds = 18.0 / speed + 3.0;
            let run = drive_line(&city, from, dir, speed, gear, seconds, 18.0 + 1.8);
            log(&format!("fixture_curb_{mph}mph"), &run);
            let top = run.iter().map(|s| s.height).fold(0.0, f64::max);
            let jolt = run[60..].iter().map(|s| s.jolt).fold(0.0, f64::max);
            let tilt = run
                .iter()
                .map(|s| s.pitch.abs().max(s.roll.abs()))
                .fold(0.0, f64::max);
            assert!(top > WALK + cg - 0.05, "{mph} mph: never got up, {top}");
            assert!(tilt < 25.0, "{mph} mph: tipped {tilt} degrees");
            if mph < 10.0 {
                // A thump, too soft to sound as a hit, and no hop; stopped on the walk.
                let end = run.last().unwrap().height;
                assert!((end - WALK - cg).abs() < 0.03, "{mph} mph: ends at {end}");
                assert!(jolt < 30.0, "{mph} mph: jolt {jolt}");
                assert!(
                    run.iter().all(|s| s.grounded >= 3),
                    "{mph} mph: a wheel left the ground"
                );
                assert!(top < WALK + cg + 0.1, "{mph} mph: rose to {top}");
            } else {
                // Thrown: every wheel off the ground for a moment.
                assert!(
                    run.iter().any(|s| s.grounded == 0),
                    "{mph} mph: never left the ground"
                );
            }
        }
    }

    #[test]
    fn rides_steadily_with_two_wheels_on_the_walk() {
        // East along the street at z = -180, its south curb at z = -176.7:
        // the right wheels on the walk, the left ones in the gutter.
        let city = city(Vec::new(), &[]);
        let from = DVec3::new(-160.0, 0.0, -176.7 + 0.05);
        let run = drive_line(&city, from, DVec3::X, 10.0, 2, 8.0, 85.0);
        log("fixture_two_wheels_up", &run);
        let steady = &run[120..420];
        let (lo, hi) = steady.iter().fold((f64::MAX, f64::MIN), |(lo, hi), s| {
            (lo.min(s.roll), hi.max(s.roll))
        });
        // Leaning left by the curb's height over the track, and holding it.
        let lean = (WALK - LIFT).atan2(1.52).to_degrees();
        assert!(
            (lo + lean).abs() < 1.5 && hi - lo < 1.0,
            "roll from {lo} to {hi}"
        );
        assert!(steady.iter().all(|s| s.grounded == 4));
        assert!(steady.iter().all(|s| (s.speed - 10.0).abs() < 1.0));
    }

    #[test]
    fn trees_stop_the_car_or_turn_it_aside() {
        // A tree in the eastbound lane of the street at z = -180.
        let tree = DVec3::new(-100.0, 0.0, -178.35);
        let city = city(Vec::new(), &[tree]);
        for mph in [20.0, 60.0] {
            for (offset, held) in [(0.0, true), (0.5, true), (1.05, false)] {
                // A second to settle at speed before the hit.
                let from = tree + DVec3::new(-5.0 - mph * MPH, 0.0, offset);
                let run = drive_line(&city, from, DVec3::X, mph * MPH, 3, 3.0, 1e9);
                log(&format!("fixture_tree_{mph}mph_{offset}m"), &run);
                // Hits as a jolt the sound hears, without tipping over.
                let jolt = run.iter().map(|s| s.jolt).fold(0.0, f64::max);
                assert!(jolt > 100.0, "{mph} mph, {offset} m: jolt {jolt}");
                assert!(run
                    .iter()
                    .all(|s| s.pitch.abs() < 20.0 && s.roll.abs() < 20.0));
                let slowest = run.iter().map(|s| s.speed).fold(f64::MAX, f64::min);
                if held {
                    assert!(
                        slowest < 3.0,
                        "{mph} mph, {offset} m: slowed only to {slowest}"
                    );
                } else {
                    assert!(slowest > 0.3 * mph * MPH, "{mph} mph, {offset} m: stopped");
                }
            }
        }
    }

    #[test]
    fn every_car_names_an_engine_voice() {
        use crate::sound::engine::VOICES;
        for car in cars::catalogue() {
            let found = VOICES.iter().any(|v| v.name == car.voice);
            assert!(found, "{}: no engine voice {}", car.id, car.voice);
        }
    }

    #[test]
    fn the_apps_car_wins_once_and_a_choice_in_the_game_stands() {
        let mut player = Player::new(DVec3::ZERO, 0.0);
        let mut s = GameSettings {
            car: Some("roadster90".into()),
            auto_clutch: false,
            ..Default::default()
        };
        apply(&mut player, &s);
        let id = |p: &Player| p.entry.id.clone();
        assert_eq!(
            (id(&player), player.app_car.clone()),
            ("roadster90".into(), s.car.clone())
        );
        assert_eq!(player.spec.id, "roadster90");
        assert!(player.assists.auto_shift && player.assists.auto_clutch);
        // Chosen in the game, then the same settings again.
        assert!(player.choose("coupe90", 3));
        apply(&mut player, &s);
        assert_eq!((id(&player), player.paint), ("coupe90".into(), 3));
        // A car the catalogue does not have, and the manual gearbox.
        s.car = Some("nonesuch".into());
        s.gearbox = Gearbox::Manual;
        apply(&mut player, &s);
        assert_eq!(id(&player), "coupe90");
        assert!(!player.assists.auto_shift && !player.assists.auto_clutch);
        // Nothing changes on the move.
        player.now.speed = 5.0;
        assert!(!player.choose("roadster90", 0));
        assert_eq!(id(&player), "coupe90");
    }

    #[test]
    fn a_drive_starts_with_the_automatic_at_the_first_level_and_keeps_its_level() {
        let mut player = Player::to_drive(DVec3::ZERO, 0.0);
        assert_eq!(player.level, Level::Street);
        assert_eq!(player.assists, Assists::at(Level::Street));
        assert!(player.assists.auto_shift && player.assists.auto_clutch);
        // Settings that change nothing leave the helpers, and others what
        // they do not name.
        apply(&mut player, &GameSettings::default());
        assert_eq!(player.assists, Assists::at(Level::Street));
        player.set_level(Level::Simulation);
        let manual = GameSettings {
            gearbox: Gearbox::Manual,
            abs: false,
            ..default()
        };
        apply(&mut player, &manual);
        let expected = Assists {
            auto_shift: false,
            abs: false,
            ..Assists::at(Level::Simulation)
        };
        assert_eq!(player.assists, expected);
        // Another level leaves the gearbox the player's.
        player.set_level(Level::Sport);
        assert!(!player.assists.auto_shift && player.assists.abs);
        // Its parts stay on it on the move, and another car comes on street
        // parts.
        let built = player.entry.spec();
        let grip = |p: &Player| p.spec.rear.tire.mu_y;
        assert_eq!(player.tune, Some(Tune::STREET));
        assert!(grip(&player) > built.rear.tire.mu_y);
        let street = grip(&player);
        player.now.speed = 30.0;
        player.set_tune(Tune::RACE);
        assert!(grip(&player) > street);
        player.now.speed = 0.0;
        assert!(player.choose("wedge91", 0));
        assert_eq!((player.tune, grip(&player)), (Some(Tune::STREET), street));
        // The self-driving car takes only the switches.
        let calm = Assists {
            auto_shift: false,
            ..Assists::default()
        };
        assert_eq!(player.assists.calm(), calm);
    }

    #[test]
    fn a_test_car_is_driven_only_when_asked_for() {
        let save = |car: &str| SaveFile {
            version: 1,
            car: car.into(),
            paint: 1,
            ..default()
        };
        let car = |p: &Player| (p.entry.id.clone(), p.paint);
        // A save naming the test car starts in the first car, in its first paint.
        let mut player = Player::new(DVec3::ZERO, 0.0);
        let fixture = save("fixture");
        assert_eq!(player.start_in(None, Some(&fixture)), Some("fixture"));
        assert_eq!(car(&player), (cars::first().id.clone(), 0));
        // Nor do the menu or the app swap to it.
        assert!(!player.choose("fixture", 0));
        // A saved car the player can drive, in its saved paint.
        let gt99 = save("gt99");
        assert_eq!(player.start_in(None, Some(&gt99)), None);
        assert_eq!(car(&player), ("gt99".into(), 1));
        // `--car` may name it over the save, and it can be repainted.
        let mut player = Player::new(DVec3::ZERO, 0.0);
        assert_eq!(player.start_in(Some("fixture"), Some(&gt99)), None);
        assert_eq!(car(&player), ("fixture".into(), 1));
        assert!(player.choose("fixture", 0));
        assert_eq!(car(&player), ("fixture".into(), 0));
        assert_eq!(player.start_in(Some("nonesuch"), None), Some("nonesuch"));
    }

    #[test]
    fn a_long_jump_over_ground_lands_where_it_falls() {
        // East at 10 m/s, 2.5 m over the street at z = -180 and a meter off
        // its lane: 0.7 s in the air, then driving on from where it lands.
        let (graph, lanes, world) = city(Vec::new(), &[]);
        let from = DVec3::new(-150.0, 2.5, -179.0);
        let mut player = Player::new(from, route::yaw_of(DVec3::X));
        player.arrived = true;
        let cg = from + DVec3::Y * player.spec.cg_height;
        let mass = player.spec.mass;
        player.car.apply_impulse(DVec3::X * 10.0 * mass, cg);
        let mut air = 0.0;
        for _ in 0..90 {
            player.step(DT, Controls::default(), &world, &lanes, &graph);
            if player.now.wheels.iter().all(|w| !w.contact) {
                air += DT;
            }
        }
        let end = player.now;
        assert!(air > 0.6, "in the air {air} s");
        assert!(end.speed > 8.0, "{} m/s", end.speed);
        assert!((end.pos.z - from.z).abs() < 0.3, "at {}", end.pos);
    }

    #[test]
    fn a_car_falling_too_hard_for_its_springs_does_not_sink_into_the_ground() {
        // Off a deck 9 m up, leaning more and more.
        let (graph, lanes, world) = city(Vec::new(), &[]);
        for lean in [0.0, 0.2, 0.4, 0.6, 0.8, 1.0] {
            let mut player = Player::new(DVec3::new(-150.0, 9.0, -179.0), 0.0);
            player.arrived = true;
            player.car.set_rotation(DQuat::from_rotation_z(lean));
            let mut lowest = f64::INFINITY;
            for _ in 0..180 {
                player.step(DT, Controls::default(), &world, &lanes, &graph);
                let up = player.now.rot * DVec3::Y * player.spec.cg_height;
                lowest = lowest.min(player.now.pos.y + up.y);
            }
            println!(
                "leaning {lean}: down to {lowest:.2} m, stray {}",
                player.stray
            );
            assert!(lowest > -DEEP - 0.3, "leaning {lean}: {lowest:.1} m");
            assert!(player.now.pos.y > -0.1, "leaning {lean}: left there");
        }
    }

    #[test]
    fn a_car_on_its_side_is_set_back_on_its_wheels_where_it_lies() {
        // Lying on its right side across the street at z = -180, a meter
        // off its lane, as after a roll.
        let (graph, lanes, world) = city(Vec::new(), &[]);
        let at = DVec3::new(-150.0, 0.95, -179.0);
        let yaw = route::yaw_of(DVec3::X);
        let mut player = Player::new(at, yaw);
        player.arrived = true;
        let side = DQuat::from_rotation_y(yaw) * DQuat::from_rotation_z(-FRAC_PI_2);
        player.car.set_rotation(side);
        let mut set = None;
        for i in 0..180 {
            player.step(DT, Controls::default(), &world, &lanes, &graph);
            let up = (player.now.rot * DVec3::Y).y;
            if up > 0.99 && set.is_none() {
                set = Some(i);
            }
        }
        let t = player.now;
        // Within two seconds, and for good.
        assert!(set.is_some_and(|i| i < 120), "upright after {set:?} steps");
        assert!((t.rot * DVec3::Y).y > 0.99);
        assert!(t.speed < 0.1, "{} m/s", t.speed);
        // No further off than rolling over its lower edge takes it.
        assert!(
            t.pos.with_y(0.0).distance(at.with_y(0.0)) < 1.1,
            "at {}",
            t.pos
        );
    }

    #[test]
    fn stray_save_starts_on_a_lane() {
        // A building filling most of the north-west block, its east face
        // 4.3 m from the middle of the southbound lane along x = -60.
        let footprint = [
            (-160.0, -160.0),
            (-66.0, -160.0),
            (-66.0, -80.0),
            (-160.0, -80.0),
        ];
        let (graph, lanes, world) = city(
            vec![Building {
                footprint: footprint.map(|(x, z)| DVec2::new(x, z)).to_vec(),
                base_y: 0.0,
                height: 20.0,
                kind: Default::default(),
                name: None,
            }],
            &[],
        );
        let from_lane = |pos: DVec3, yaw: f64| {
            // As the game loads a save: the car there, then the save's.
            let mut player = Player::new(pos, yaw);
            player.choose("wedge91", 0);
            for _ in 0..60 {
                player.step(1.0 / 60.0, Controls::default(), &world, &lanes, &graph);
            }
            assert!(player.now.speed < 0.05, "{}", player.now.vel);
            let (lane, along) = lanes.nearest(player.now.pos, player.yaw()).unwrap();
            let half_width = player.spec.half_extents.x;
            let (curb, _) = route::curb_spot(&graph, lane, f64::from(along), 0.0, half_width);
            (
                player.now.pos,
                player.now.pos.distance(curb + DVec3::Y * LIFT),
            )
        };
        // Inside the building and a meter under the ground: at the curb of
        // the nearest lane.
        assert!(from_lane(DVec3::new(-120.0, -1.0, -120.0), 0.3).1 < 0.05);
        // Near the road but against the building's face: the same.
        assert!(from_lane(DVec3::new(-64.5, 0.5, -120.0), PI).1 < 0.05);
        // At the curb, half a meter up: where it was left, on the ground.
        let lane = &graph.lanes[graph.segments[0].lanes_fwd[0] as usize];
        let curb = lane.path[0] + DVec3::new(40.0, 0.5, 0.45);
        let (pos, _) = from_lane(curb, -FRAC_PI_2);
        assert!(pos.distance(curb.with_y(LIFT)) < 0.05, "{pos}");
    }

    #[test]
    fn a_start_the_game_picks_has_a_clear_road_ahead() {
        // Something standing at every curb, 30 m apart, as parked cars do.
        let bare = city(Vec::new(), &[]);
        let trees: Vec<DVec3> = bare
            .0
            .lanes
            .iter()
            .enumerate()
            .flat_map(|(id, lane)| {
                (1..(lane.length / 30.0) as usize).map(move |k| (id as u32, k as f64 * 30.0))
            })
            .map(|(id, s)| route::curb_spot(&bare.0, id, s, 0.0, 0.9).0)
            .collect();
        let (graph, lanes, world) = city(Vec::new(), &trees);
        // With no save, and with one from off the road.
        let (first, yaw) = start(&graph, &lanes);
        for (pos, yaw) in [(first, yaw), (DVec3::new(-120.0, 0.0, -120.0), 0.3)] {
            let mut player = Player::new(pos, yaw);
            player.assists.auto_shift = true;
            player.step(DT, Controls::default(), &world, &lanes, &graph);
            let from = player.now.pos;
            // The first thing a driver does: the throttle down, no steering.
            for _ in 0..240 {
                let go = Controls {
                    throttle: 1.0,
                    ..default()
                };
                player.step(DT, go, &world, &lanes, &graph);
            }
            let gone = from.distance(player.now.pos);
            assert!(gone > 30.0, "{gone:.1} m on from {from:.1}");
        }
        // Left in the middle of a lane, either way along the street, which
        // the last of the trees blocks 60 m along, or of a junction: further
        // on, on the same side of the same street.
        let street = &graph.segments[0];
        let in_lane = [street.lanes_fwd[0], street.lanes_back[0]]
            .into_iter()
            .flat_map(|lane| [15.0, 27.0, 38.0, 51.0, 64.0].map(|along| (lane, along)))
            .map(|(lane, along)| route::at(&graph.lanes[lane as usize].path, along));
        let straight = graph
            .connections
            .iter()
            .filter(|c| c.turn == Turn::Straight);
        let crossing = straight.map(|c| route::at(&c.path, f64::from(c.length) / 2.0));
        for (left, dir) in in_lane.chain(crossing) {
            let mut player = Player::new(left, route::yaw_of(dir));
            player.step(DT, Controls::default(), &world, &lanes, &graph);
            let to = player.now.pos - left;
            let ahead = to.dot(dir);
            assert!(ahead.abs() < 60.0, "{ahead:.1} m on from {left:.1}");
            let aside = (to - dir * ahead).with_y(0.0).length();
            assert!(aside < 2.0, "{to:.1} from {left:.1}");
            assert!((player.now.rot * DVec3::NEG_Z).dot(dir) > 0.99);
        }
    }

    /// On the map pack at `PITSTOP_PACK`, logs to `PITSTOP_RUNS` climbing a
    /// curb at 5, 20 and 50 mph straight across a T junction, and hitting a
    /// street tree at 20 and 60 mph square on and off its middle, and a
    /// signal pole; and leaves a save of where each run ended, for pictures.
    #[test]
    #[ignore]
    fn downtown_runs() {
        use pitstop_core::save::{self, SaveFile};
        use pitstop_map::{graph::NodeId, pack::Pack, street::Walks};
        let pack = Pack::open(std::env::var("PITSTOP_PACK").unwrap()).unwrap();
        let graph = pack.graph();
        let out = std::path::PathBuf::from(std::env::var("PITSTOP_RUNS").unwrap());
        let setup = |at: DVec3| {
            let mut world = WorldGround::new(graph.clone());
            let (cx, cz) = tile_of(at.x, at.z);
            for tile in (cx - 1..=cx + 1)
                .flat_map(|tx| (cz - 1..=cz + 1).map(move |tz| (tx, tz)))
                .filter_map(|(tx, tz)| pack.tile(tx, tz))
            {
                let start = std::time::Instant::now();
                world.add(&tile);
                eprintln!(
                    "tile ({}, {}) added in {:?}",
                    tile.tx,
                    tile.tz,
                    start.elapsed()
                );
            }
            (graph.clone(), LaneIndex::new(&graph), world)
        };
        let keep = |name: &str, run: &[Sample]| {
            log(name, run);
            let end = run.last().unwrap();
            let file = SaveFile {
                version: 1,
                car: "coupe90".into(),
                pos: end.pos.to_array(),
                yaw: end.yaw,
                ..default()
            };
            save::store(&out.join(format!("{name}.json")), &file).unwrap();
            let rise = run.iter().map(|s| s.height).fold(0.0, f64::max) - run[0].height;
            let jolt = run.iter().skip(60).map(|s| s.jolt).fold(0.0, f64::max);
            let tilt = run.iter().map(|s| s.pitch.abs().max(s.roll.abs()));
            let air = run.iter().filter(|s| s.grounded == 0).count() as f64 * DT;
            eprintln!(
                "{name}: from {:.1} mph, body up {rise:.2} m, {air:.2} s in the air, \
                 tilt {:.1} degrees, jolt {jolt:.0} m/s2, ends at {:.1} mph",
                run[59.min(run.len() - 1)].speed / MPH,
                tilt.fold(0.0, f64::max),
                end.speed / MPH
            );
        };
        // Leaving node `id` along segment `s`, its direction.
        let leaving = |id: NodeId, s: u32| {
            let segment = &graph.segments[s as usize];
            let line = &segment.centerline;
            let (a, b) = if segment.from == id {
                (line[0], line[1])
            } else {
                (line[line.len() - 1], line[line.len() - 2])
            };
            (b - a).with_y(0.0).normalize()
        };
        let rule = Walks::new(&graph);
        // A T junction of two-way streets with walks, the stem straight for 40 m.
        let (node, stem) = (0..graph.nodes.len() as NodeId)
            .filter(|&id| graph.nodes[id as usize].segments.len() == 3)
            .find_map(|id| {
                let arms = &graph.nodes[id as usize].segments;
                let d: Vec<DVec3> = arms.iter().map(|&s| leaving(id, s)).collect();
                let walks = arms
                    .iter()
                    .all(|&s| rule.of(&graph.segments[s as usize]).is_some());
                (0..3).find_map(|k| {
                    let (i, j) = ((k + 1) % 3, (k + 2) % 3);
                    let stem = &graph.segments[arms[k] as usize];
                    let line = &stem.centerline;
                    let e = if stem.from == id {
                        line[0]
                    } else {
                        line[line.len() - 1]
                    };
                    let far = line.iter().any(|p| p.distance(e) > 45.0);
                    let straight = far
                        && line
                            .iter()
                            .filter(|p| p.distance(e) < 45.0)
                            .all(|&p| (p - e).with_y(0.0).cross(d[k]).length() < 0.5);
                    let t = d[i].dot(d[j]) < -0.95 && d[k].dot(d[i]).abs() < 0.2;
                    (walks && straight && t && !stem.oneway).then_some((id, arms[k]))
                })
            })
            .expect("a T junction");
        let at = graph.nodes[node as usize].pos;
        let dir = -leaving(node, stem);
        let segment = &graph.segments[stem as usize];
        let lane = if segment.to == node {
            segment.lanes_fwd[0]
        } else {
            segment.lanes_back[0]
        };
        let path = &graph.lanes[lane as usize].path;
        let end = path[path.len() - 1];
        eprintln!("T junction at {at}, arriving along {dir}");
        let city = setup(at);
        for (mph, gear) in [(5.0, 1), (20.0, 2), (50.0, 3)] {
            let speed: f64 = mph * MPH;
            let from = end - dir * (8.0 + speed);
            let seconds = (40.0 / speed).min(8.0) + 2.0;
            // Braking once 25 m past the end of the lane.
            let run = drive_line(&city, from, dir, speed, gear, seconds, 33.0 + speed);
            keep(&format!("downtown_curb_{mph}mph"), &run);
        }

        // Along the stem toward the junction with the right wheels on the
        // walk at 10 mph, and parked beside its curb.
        let right = DVec3::new(-dir.z, 0.0, dir.x);
        let line = &segment.centerline;
        let middle = if segment.to == node {
            line[line.len() - 1]
        } else {
            line[0]
        };
        let curb = middle - dir * 45.0 + right * f64::from(segment.width) / 2.0;
        let start = std::time::Instant::now();
        let run = drive_line(&city, curb + right * 0.05, dir, 10.0 * MPH, 2, 4.0, 1e9);
        eprintln!(
            "a step with two wheels on the walk takes {:?}",
            start.elapsed() / run.len() as u32
        );
        keep("downtown_two_wheels_up", &run);
        let run = drive_line(&city, curb - right * 1.05, dir, 0.0, 1, 1.0, 0.0);
        keep("downtown_parked_at_curb", &run);

        // A street tree, and a signal pole, with nothing else within 1.5 m
        // of a line 35 m long up to it along the street, and no wall near.
        let (cx, cz) = tile_of(at.x, at.z);
        let trees: Vec<DVec3> = (cx - 1..=cx + 1)
            .flat_map(|tx| (cz - 1..=cz + 1).map(move |tz| (tx, tz)))
            .filter_map(|(tx, tz)| pack.tile(tx, tz))
            .flat_map(|t| t.trees.into_iter().map(|t| t.pos))
            .collect();
        let nodes: Vec<NodeId> = (0..graph.nodes.len() as NodeId).collect();
        let poles: Vec<DVec3> = crate::world::signals::heads(&graph, &nodes, DVec3::ZERO)
            .into_iter()
            .map(|h| h.base.as_dvec3())
            .collect();
        let world = &city.2;
        let clear = |from: DVec3, to: DVec3| {
            (0..=35).all(|k| {
                let p = from.lerp(to, f64::from(k) / 35.0);
                let own = usize::from(p.distance(to) < 3.0);
                world.walls_near(p.x, p.z, 2.6).is_empty()
                    && world.posts_near(p.x, p.z, 1.5).len() <= own
            })
        };
        for (kind, list, hits) in [
            (
                "tree",
                &trees,
                &[(20.0, 0.0), (20.0, 0.7), (60.0, 0.0), (60.0, 0.7)][..],
            ),
            ("signal_pole", &poles, &[(20.0, 0.0)][..]),
        ] {
            let found = list.iter().find_map(|&p| {
                let (lane, along) = city.1.nearest(p, 0.0)?;
                let (q, d) = route::at(&graph.lanes[lane as usize].path, f64::from(along));
                let d = d.with_y(0.0).normalize();
                let near = q.with_y(0.0).distance(p.with_y(0.0)) < 4.5;
                (near && tile_of(p.x, p.z) == (cx, cz) && clear(p - d * 35.0, p)).then_some((p, d))
            });
            let Some((p, d)) = found else {
                eprintln!("no {kind} with a clear run up");
                continue;
            };
            eprintln!("{kind} at {p}, driven at along {d}");
            for &(mph, offset) in hits {
                let speed: f64 = mph * MPH;
                let target = p + DVec3::new(-d.z, 0.0, d.x) * offset;
                let run = drive_line(&city, target - d * (6.0 + speed), d, speed, 3, 3.0, 1e9);
                keep(&format!("downtown_{kind}_{mph}mph_{offset}m"), &run);
            }
        }
    }

    /// On the map pack at `PITSTOP_PACK`, drives at 15 mph from a street
    /// square at each landmark's front, and over ground a landmark's map
    /// outline used to cover, and checks that each run stops at the first
    /// wall or post on its line, or drives on where there is none; logs the
    /// runs to `PITSTOP_RUNS` when that is set.
    #[test]
    #[ignore]
    fn landmark_fronts() {
        use crate::world::landmarks;
        use pitstop_map::pack::Pack;
        let pack = Pack::open(std::env::var("PITSTOP_PACK").unwrap()).unwrap();
        let graph = pack.graph();
        // Name, start [x, z] and bearing.
        let drives = [
            ("city_hall_tower_north", [391.0, -401.0], 182.3_f64),
            ("cathedral_steps", [-84.8, 128.4], 58.9),
            ("museum_of_art", [-57.4, 171.3], 59.4),
            ("bank_of_italy", [-28.8, -82.6], 59.3),
            ("tower_hall_porch", [558.8, -4.2], 58.6),
            ("arena_hall", [-911.1, 323.3], 311.7),
            ("hotel_de_anza", [-440.1, 102.4], 329.0),
            // Under the marquee, where the map's outline stopped the car.
            ("hotel_de_anza_marquee", [-430.6, 96.7], 329.0),
            ("park_avenue_towers", [-284.7, 494.5], 330.3),
            ("park_avenue_north", [-463.8, 394.1], 329.2),
            // Into the podium, which the map's outline left open.
            ("park_avenue_north_podium", [-438.0, 378.7], 329.2),
            ("diridon_station", [-1067.5, 555.4], 266.4),
            ("king_library_lobby", [387.8, -112.2], 149.5),
            ("tech_museum", [24.5, 363.7], 239.2),
            // Across the open lot next door, once fenced off.
            ("tech_museum_lot", [-86.5, 367.5], 150.0),
            ("market_street_hotel", [32.9, 250.6], 59.0),
            ("performing_arts", [-166.7, 560.0], 244.0),
        ];
        let mut stopped = true;
        for (name, [x, z], bearing) in drives {
            let mut world = WorldGround::new(graph.clone());
            let (mut outlines, mut posts) = (Vec::new(), Vec::new());
            let (cx, cz) = tile_of(x, z);
            for tx in cx - 1..=cx + 1 {
                for tile in (cz - 1..=cz + 1).filter_map(|tz| pack.tile(tx, tz)) {
                    world.add(&tile);
                    let (o, p) = landmarks::solids(&tile);
                    outlines.extend(o);
                    posts.extend(p);
                }
            }
            let start = DVec2::new(x, z);
            let b = bearing.to_radians();
            let ahead = DVec2::new(b.sin(), -b.cos());
            // How far along the line the first wall or post stands.
            let edges = outlines
                .iter()
                .flat_map(|f| (0..f.len()).map(|i| (f[i], f[(i + 1) % f.len()])));
            let walls = edges.filter_map(|(a, c)| {
                let d = c - a;
                let den = ahead.perp_dot(d);
                let t = (a - start).perp_dot(d) / den;
                let u = (a - start).perp_dot(ahead) / den;
                (den.abs() > 1e-9 && t > 0.0 && (0.0..=1.0).contains(&u)).then_some(t)
            });
            let columns = posts.iter().filter_map(|&(at, r): &(DVec2, f64)| {
                let along = (at - start).dot(ahead);
                let off = (at - start).perp_dot(ahead).abs();
                (along > 0.0 && off < r + 0.9).then_some(along - r)
            });
            let wall = walls.chain(columns).fold(f64::INFINITY, f64::min);
            // The first thing of any kind, a tree or a pole too, within the
            // car's half width of its line.
            let any = (1..400)
                .map(|k| f64::from(k) * 0.25)
                .find(|&t| {
                    let p = start + ahead * t;
                    !world.walls_near(p.x, p.y, 0.9).is_empty()
                        || !world.posts_near(p.x, p.y, 0.9).is_empty()
                })
                .unwrap_or(f64::INFINITY);
            let from = world.settle(DVec3::new(x, 40.0, z));
            let city = (graph.clone(), LaneIndex::new(&graph), world);
            let dir = DVec3::new(ahead.x, 0.0, ahead.y);
            let run = drive_line(&city, from, dir, 15.0 * MPH, 2, 10.0, 1e9);
            log(&format!("landmark_{name}"), &run);
            let end = run.last().unwrap();
            let went = (end.pos - from).dot(dir);
            // Its middle stops some 2 m short of what its nose hits, the
            // landmark's own wall; anything else within the car's half width
            // of the line is logged for a look.
            let ok = if wall < went + 6.0 {
                (wall - went - 2.2).abs() < 1.5
            } else {
                went > 40.0
            };
            stopped &= ok;
            eprintln!(
                "{name}: went {went:.1} m, {:.1} mph at the end; the landmark's first wall \
                 at {wall:.1} m, anything at {:.1} m: {}",
                end.speed / MPH,
                any + 0.9,
                if ok { "as expected" } else { "WRONG" }
            );
        }
        assert!(stopped);
    }
}
