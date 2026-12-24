//! A car with real physics, whoever drives it: stepped at 60 Hz on the
//! loaded ground, pushed out of building walls and off trees and poles, and
//! set back on its wheels when it lies on its side. The player's own is one
//! (see `Player`), and each one beside it is an entity.

use super::walled_in;
use crate::ground::WorldGround;
use crate::origin::WorldPos;
use crate::route;
use crate::step::{Against, Seen, Who};
use bevy::{
    math::{DQuat, DVec3},
    prelude::*,
};
use pitstop_core::ground::Ground;
use pitstop_race::{CarId, Pose};
use pitstop_traffic::PlayerObs;
use pitstop_vehicle::cars::Entry;
use pitstop_vehicle::collide::{self, Touch};
use pitstop_vehicle::engine::RPM;
use pitstop_vehicle::gearbox::Gearbox;
use pitstop_vehicle::{Assists, Car, CarSpec, Controls, Telemetry};

/// Seconds with no wheel on the ground before the car is set back on its
/// wheels: off the map, under the ground or not upright, and upright over
/// ground, as when thrown by a curb.
const LOST: f64 = 0.5;
const AIRBORNE: f64 = 3.0;
/// With its center this far under the ground, m, it is put back on the road
/// at once, as when the ground there loads over it.
pub(super) const DEEP: f64 = 1.0;
/// Walls and posts this close to the car's middle are checked each step, m.
const REACH: f64 = 6.0;
/// Half the height of the car's box, m.
const HALF_HEIGHT: f64 = 0.65;
/// A car set down somewhere meets no other real car for this long, s.
const FRESH: f64 = 2.0;
/// Set down rolling, it is in the lowest gear that turns the engine at no
/// more than this share of its redline.
const CALM: f64 = 0.6;

/// Beside the player's, an entity is one car in one paint for as long as it
/// lives: another car is another entity.
#[derive(Component)]
#[require(WorldPos, Transform, Visibility)]
pub struct RealCar {
    /// 0 is the player's.
    pub id: CarId,
    /// The car's place in the catalogue, the paint chosen from it, and its
    /// spec with the parts it has.
    pub entry: &'static Entry,
    pub paint: usize,
    pub spec: CarSpec,
    pub car: Car,
    /// Telemetry before and after the last step, to draw between steps.
    pub before: Telemetry,
    pub now: Telemetry,
    /// What its driver wants, and the controls of the last step.
    pub wants: Controls,
    pub controls: Controls,
    pub assists: Assists,
    /// Meters driven.
    pub odometer: f64,
    /// What it touched in this step.
    pub touched: Vec<(Against, Touch)>,
    /// How many times it was set down elsewhere.
    pub puts: u32,
    /// Off the map or thrown where it cannot be set on its wheels, until its
    /// owner puts it back: the player's is put on the road (`rescue`).
    pub(crate) stray: bool,
    /// Seconds until it meets other real cars.
    pub(super) fresh: f64,
    /// Seconds since a wheel last touched the ground.
    lost: f64,
}

impl RealCar {
    /// `entry`'s car as `spec` has it, `at` a place, with the calm helpers of
    /// [`Assists::default`]: at rest in neutral, or rolling.
    pub fn new(id: CarId, entry: &'static Entry, spec: CarSpec, at: Pose) -> Self {
        let car = car_at(&spec, at);
        let now = car.telemetry();
        Self {
            id,
            entry,
            paint: 0,
            spec,
            car,
            before: now,
            now,
            wants: Controls::default(),
            controls: Controls::default(),
            assists: Assists::default(),
            odometer: 0.0,
            touched: Vec::new(),
            puts: 0,
            stray: false,
            fresh: 0.0,
            lost: 0.0,
        }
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

    /// As [`RealCar::put`], somewhere else on the map, where another car may
    /// stand: for a while they do not meet.
    pub fn set_down(&mut self, car: Car) {
        self.put(car);
        self.puts += 1;
        self.fresh = FRESH;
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

    /// One fixed step: drives, pushes the car out of walls and posts, and sets
    /// it back on its wheels once none that drives it has carried it for `LOST`
    /// seconds, or `AIRBORNE` seconds upright over ground: where it is in the
    /// open, else it is `stray`, as it is once `DEEP` under the ground or hung
    /// up on an edge.
    pub fn step(&mut self, dt: f64, controls: Controls, world: &WorldGround) {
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

    /// What traffic sees of the car: no signals and no horn.
    pub fn observe(&self) -> PlayerObs {
        let fwd = self.now.rot * DVec3::NEG_Z;
        let half = self.spec.half_extents;
        PlayerObs {
            pos: self.now.pos - fwd * self.spec.box_offset,
            vel: self.now.vel,
            yaw: self.yaw(),
            half_extents: DVec3::new(half.x, HALF_HEIGHT, half.y),
            ..default()
        }
    }

    /// What other drivers see of it.
    pub fn seen(&self) -> Seen {
        let PlayerObs { pos, vel, yaw, .. } = self.observe();
        Seen {
            who: Who::Car(self.id),
            pos,
            vel,
            yaw,
            half: self.spec.half_extents,
            puts: self.puts,
        }
    }
}

/// The car of `spec` with its ground point `at` a place: at rest in neutral,
/// or rolling along its nose in a gear for its speed.
pub fn car_at(spec: &CarSpec, at: Pose) -> Car {
    let mut car = Car::new(spec.clone(), at.pos, at.yaw);
    if at.speed > 0.0 {
        let (top, wheel) = (
            spec.gearbox.ratios.len() as i8,
            at.speed / spec.rear.tire.radius / RPM,
        );
        let calm = |&gear: &i8| {
            wheel * Gearbox::ratio_of(&spec.gearbox, gear) < CALM * spec.engine.redline_rpm
        };
        car.roll(at.speed, (1..top).find(calm).unwrap_or(top));
    }
    car
}

#[cfg(test)]
mod tests {
    use super::*;
    use pitstop_vehicle::cars;

    #[test]
    fn a_car_set_down_rolling_is_in_gear_and_goes_on_at_its_speed() {
        for entry in cars::catalogue() {
            for speed in [0.0, 8.0, 30.0, 50.0] {
                let pos = DVec3::new(3.0, 0.0, -4.0);
                let at = Pose {
                    pos,
                    yaw: 0.7,
                    speed,
                };
                let mut car = RealCar::new(CarId(2), entry, entry.spec(), at);
                assert_eq!(car.now.gear == 0, speed == 0.0, "{} {speed}", entry.id);
                assert!(car.now.rpm <= CALM * car.spec.engine.redline_rpm || car.now.gear > 3);
                assert!((car.now.speed - speed).abs() < 1e-9);
                assert!((car.yaw() - 0.7).abs() < 1e-9 && car.puts == 0);
                // Others see the middle of its box, not its ground point.
                let seen = car.seen();
                let off = seen.pos.distance(pos);
                assert!((off - car.spec.box_offset.abs()).abs() < 1e-9);
                assert_eq!((seen.who, seen.puts), (Who::Car(CarId(2)), 0));
                // Set down again it is another place to all, and meets none.
                car.set_down(car_at(&entry.spec(), at));
                assert_eq!((car.seen().puts, car.fresh), (1, FRESH));
            }
        }
    }
}
