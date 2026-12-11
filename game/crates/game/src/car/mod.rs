//! The player's car: stepped at 60 Hz on the loaded ground, pushed out of
//! building walls, and put back on a lane when it leaves the map.

mod model;

use crate::autodrive::{self, Autodrive};
use crate::ground::WorldGround;
use crate::input::{self, Switches};
use crate::ipc::{self, READY};
use crate::world::Roads;
use crate::Args;
use crate::{route, save};
use bevy::{
    math::{DQuat, DVec3},
    prelude::*,
};
use pitstop_map::{graph::RoadGraph, index::LaneIndex};
use pitstop_traffic::PlayerObs;
use pitstop_vehicle::{collide, coupe90, Assists, Car, CarSpec, Controls, Telemetry};
use std::sync::atomic::Ordering::Relaxed;

/// Seconds with no wheel on the ground before the car goes back on a lane.
const LOST: f64 = 0.5;
/// Walls this close to the car's middle are checked each step, m.
const REACH: f64 = 6.0;
/// Half the height of the car's box, m.
const HALF_HEIGHT: f64 = 0.65;

/// Add after the world plugin, which brings the road graph.
pub struct CarPlugin;

impl Plugin for CarPlugin {
    fn build(&self, app: &mut App) {
        let graph = app.world().resource::<Roads>().0.clone();
        let lanes = LaneIndex::new(&graph);
        let saved = save::load(coupe90().id);
        let (pos, yaw) = saved.as_ref().map_or_else(
            || start(&graph, &lanes),
            |s| (DVec3::from_array(s.pos), s.yaw),
        );
        let mut player = Player::new(pos, yaw);
        player.odometer = saved.map_or(0.0, |s| s.odometer_m);
        let auto = app.world().resource::<Args>().autodrive;
        app.insert_resource(player)
            .insert_resource(Autodrive::new(auto))
            .insert_resource(Lanes(lanes))
            .init_resource::<Switches>()
            .init_resource::<PlayerState>()
            .add_systems(Startup, model::spawn)
            .add_systems(FixedUpdate, drive)
            .add_systems(Update, (switches, autodrive::toggle, model::place))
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
    pub spec: CarSpec,
    pub car: Car,
    /// Telemetry before and after the last step, to draw between steps.
    pub before: Telemetry,
    pub now: Telemetry,
    /// The controls of the last step.
    pub controls: Controls,
    pub assists: Assists,
    /// Meters driven.
    pub odometer: f64,
    /// Seconds since a wheel last touched the ground.
    lost: f64,
}

impl Player {
    pub fn new(pos: DVec3, yaw: f64) -> Self {
        let spec = coupe90();
        let car = Car::new(spec.clone(), pos, yaw);
        let now = car.telemetry();
        Self {
            spec,
            car,
            before: now,
            now,
            controls: Controls::default(),
            assists: Assists::default(),
            odometer: 0.0,
            lost: 0.0,
        }
    }

    /// Puts the car at rest in neutral with its ground point at `pos`.
    pub fn place(&mut self, pos: DVec3, yaw: f64) {
        self.car = Car::new(self.spec.clone(), pos, yaw);
        self.now = self.car.telemetry();
        self.before = self.now;
        self.lost = 0.0;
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

    /// One fixed step: drives, pushes the car out of walls, and puts it back
    /// on the nearest lane once no wheel has touched ground for `LOST` seconds.
    pub fn step(
        &mut self,
        dt: f64,
        controls: Controls,
        world: &WorldGround,
        lanes: &LaneIndex,
        graph: &RoadGraph,
    ) {
        self.controls = controls;
        self.before = self.now;
        self.car.step(dt, &controls, &self.assists, &world.ground);
        let p = self.car.telemetry().pos;
        collide::resolve_static(&mut self.car, &world.walls_near(p.x, p.z, REACH));
        self.now = self.car.telemetry();
        self.odometer += self.now.speed * dt;
        let grounded = self.now.wheels.iter().any(|w| w.contact);
        self.lost = if grounded { 0.0 } else { self.lost + dt };
        if self.lost >= LOST {
            if let Some((lane, along)) = lanes.nearest(self.now.pos, self.yaw()) {
                let (p, dir) = route::at(&graph.lanes[lane as usize].path, f64::from(along));
                self.place(world.settle(p), route::yaw_of(dir));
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

/// Where a car without a save starts: the start of the lane nearest the origin.
fn start(graph: &RoadGraph, lanes: &LaneIndex) -> (DVec3, f64) {
    lanes
        .nearest(DVec3::ZERO, 0.0)
        .map_or((DVec3::ZERO, 0.0), |(lane, _)| {
            let (p, dir) = route::at(&graph.lanes[lane as usize].path, 0.0);
            (p, route::yaw_of(dir))
        })
}

#[allow(clippy::too_many_arguments)]
fn drive(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut player: ResMut<Player>,
    mut auto: ResMut<Autodrive>,
    world: Res<WorldGround>,
    lanes: Res<Lanes>,
    roads: Res<Roads>,
    switches: Res<Switches>,
    mut state: ResMut<PlayerState>,
) {
    // Nothing moves until the ground around the car has loaded.
    if !READY.load(Relaxed) {
        return;
    }
    let controls = if auto.on {
        auto.drive(&player, &roads.0, &lanes.0)
    } else {
        input::controls(&keys)
    };
    let was_parked = player.parked();
    player.step(time.delta_secs_f64(), controls, &world, &lanes.0, &roads.0);
    if player.parked() && !was_parked {
        save::store(&player);
    }
    state.0 = player.observe(&switches);
}

fn switches(keys: Res<ButtonInput<KeyCode>>, mut switches: ResMut<Switches>) {
    input::flip(&keys, &mut switches);
}

#[cfg(test)]
mod tests {
    use super::*;
    use pitstop_map::{
        fixtures::grid_city,
        tile::{HeightGrid, Tile},
    };
    use std::sync::Arc;

    #[test]
    fn off_map_recovers() {
        let graph = Arc::new(grid_city(3));
        let lanes = LaneIndex::new(&graph);
        let mut world = WorldGround::new(graph.clone());
        // Flat ground under the city, nothing beyond.
        for (tx, tz) in [(-1, -1), (-1, 0), (0, -1), (0, 0)] {
            world.add(&Tile {
                tx,
                tz,
                terrain: HeightGrid {
                    n: 2,
                    cell: 512.0,
                    heights: vec![0.0; 4],
                },
                buildings: Vec::new(),
                trees: Vec::new(),
                lights: Vec::new(),
            });
        }
        // Off the east edge of the map: it falls for half a second, then
        // stands at rest on the nearest lane.
        let mut player = Player::new(DVec3::new(600.0, 0.0, 20.0), 0.0);
        let (mut steps, mut lowest) = (0, 0.0_f64);
        while steps == 0 || player.now.speed > 0.0 {
            player.step(1.0 / 60.0, Controls::default(), &world, &lanes, &graph);
            lowest = lowest.min(player.now.pos.y);
            steps += 1;
            assert!(steps <= 31, "still falling");
        }
        assert!(steps >= 30 && lowest < -1.0, "{steps} {lowest}");
        let t = player.now;
        assert_eq!((t.speed, t.gear), (0.0, 0));
        let (lane, along) = lanes.nearest(t.pos, player.yaw()).unwrap();
        let (on_lane, _) = route::at(&graph.lanes[lane as usize].path, f64::from(along));
        assert!(t.pos.distance(on_lane) < 1e-6, "{} {on_lane}", t.pos);

        // And stays there.
        for _ in 0..120 {
            player.step(1.0 / 60.0, Controls::default(), &world, &lanes, &graph);
        }
        assert!(player.now.speed < 0.05 && player.now.pos.distance(on_lane) < 0.05);
        assert!(player.now.wheels.iter().all(|w| w.contact));
    }
}
