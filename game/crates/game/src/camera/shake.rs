//! What the view feels of the drive, small and quick: the engine's full pull
//! widens it for a moment, a shift of gears dips it, a hit jolts it by its
//! force, and from about 80 mph the road shakes it finely. The shake is the
//! wheels' own motion against the body, so smooth ground gives none and a
//! curb more than asphalt. It is worked out once a step, or a frame rate
//! would double some hits and miss others.

use super::{smooth, Spring};
use crate::car::Player;
use bevy::{math::DVec3, prelude::*};
use pitstop_vehicle::Telemetry;
use std::f64::consts::{PI, TAU};

/// The share by which full throttle widens the view, about 4 degrees at its
/// most. The pedal counts from half way down, the view answers it at `PULL`
/// rad/s, and is used to it at these rates while it is held and after, 1/s.
const KICK: f64 = 0.085;
const PULL: f64 = 20.0;
const USED: (f64, f64) = (2.0, 0.7);
/// At this speed, m/s, a town's, where a key is tapped to hold it, there is no
/// kick: all of it is there from rest and from twice that speed.
const TOWN: f64 = 11.0;
/// How far a shift under full power nods the view down, rad.
const DIP: f64 = 0.007;
/// The view hangs on the car as if by a mount that rings this fast, rad/s,
/// and dies away at this share of critical damping.
const RING: f64 = 11.0 * TAU;
const DAMP: f64 = 0.18;
/// A change of speed beyond this, m/s², is a hit: tires and springs give less.
/// It throws the camera on by this share of the speed lost and nods or rolls
/// it this much, rad/s for each m/s, up to a hit of `WORST` m/s.
const HARD: f64 = 25.0;
const THROW: f64 = 0.6;
const NOD: f64 = 0.3;
const WORST: f64 = 12.0;
/// Between these speeds, m/s, the road's shake comes in. A wheel moving
/// against the body faster than `ROUGH` m/s shakes it hardly more than one
/// that fast, which moves the view by about this far, m, and turns it, rad.
const SHAKES: (f64, f64) = (33.0, 50.0);
const ROUGH: f64 = 0.03;
const RISE: f64 = 0.008;
const TILT: f64 = 0.0044;

/// What is added to a view.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Stir {
    /// The share it is wider.
    pub wide: f64,
    /// How far the camera is off its place, m, and turned, rad, about the
    /// car's own axes: x right, y up, z back.
    pub off: DVec3,
    pub turn: DVec3,
}

impl Stir {
    fn lerp(self, to: Stir, a: f64) -> Stir {
        Stir {
            wide: self.wide + (to.wide - self.wide) * a,
            off: self.off.lerp(to.off, a),
            turn: self.turn.lerp(to.turn, a),
        }
    }

    fn scaled(self, by: f64) -> Stir {
        Stir::default().lerp(self, by)
    }
}

/// A weight on a spring that rings.
#[derive(Clone, Copy, Debug, Default)]
struct Mount {
    x: DVec3,
    v: DVec3,
}

impl Mount {
    /// Knocks it by `kick`, per s, and moves it on `dt` s, solved exactly.
    fn step(&mut self, kick: DVec3, dt: f64) -> DVec3 {
        let (a, b) = (DAMP * RING, RING * (1.0 - DAMP * DAMP).sqrt());
        let (sin, cos) = (b * dt).sin_cos();
        let (x, v) = (self.x, self.v + kick);
        let e = (-a * dt).exp();
        self.x = (x * cos + (v + x * a) / b * sin) * e;
        self.v = (v * cos - (v * a + x * RING * RING) / b * sin) * e;
        self.x
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Shake {
    /// The car's velocity when last looked at, and how fast its wheels moved
    /// against the body, as shares of `ROUGH`.
    vel: DVec3,
    wheels: [f64; 4],
    /// The pull of the engine at full throttle, and what the view is used to.
    pull: Spring,
    used: f64,
    off: Mount,
    turn: Mount,
    /// What it gives after the last step and the one before.
    before: Stir,
    now: Stir,
}

impl Shake {
    /// What to add to the view a share `a` of the way through the last step.
    pub fn at(&self, a: f64, strength: f64) -> Stir {
        self.before.lerp(self.now, a).scaled(strength)
    }

    /// Takes in the step the car made from `was` to `now`.
    fn step(&mut self, was: &Telemetry, now: &Telemetry, dt: f64) {
        if was == now {
            // Not driven, or just put down here: whatever went before is over.
            *self = Self {
                vel: now.vel,
                ..default()
            };
            return;
        }
        let throttle = smooth(2.0 * now.throttle - 1.0);
        let pull = self.pull.step(throttle, PULL, dt);
        let rate = if pull > self.used { USED.0 } else { USED.1 };
        self.used += (pull - self.used) * (1.0 - (-rate * dt).exp());
        let town = smooth((now.speed - TOWN).abs() / TOWN);
        let dip = DIP * self.used * (PI * now.shift_progress).sin();

        // The camera goes on where the car is stopped short.
        let lost = now.rot.inverse() * (std::mem::replace(&mut self.vel, now.vel) - now.vel);
        let hit = lost * (1.0 - HARD * dt / lost.length().max(1e-9)).max(0.0);
        let hit = hit.clamp_length_max(WORST);

        let height = |t: &Telemetry, i: usize| (t.rot.inverse() * (t.wheels[i].center - t.pos)).y;
        let wheels =
            std::array::from_fn(|i| ((height(now, i) - height(was, i)) / dt / ROUGH).tanh());
        let last = std::mem::replace(&mut self.wheels, wheels);
        let [fl, fr, rl, rr] = std::array::from_fn(|i| wheels[i] - last[i]);
        let fast = RING * smooth((now.speed - SHAKES.0) / (SHAKES.1 - SHAKES.0));
        let up = fast * RISE * (fl + fr + rl + rr) / 4.0;
        let nod = fast * TILT * (fl + fr - rl - rr) / 2.0;
        let roll = fast * TILT * (fl + rl - fr - rr) / 2.0;

        let off = self.off.step(hit * THROW + DVec3::Y * up, dt);
        let turn = DVec3::new(hit.z * NOD + nod, 0.0, roll - hit.x * NOD);
        let turn = self.turn.step(turn, dt);
        self.before = self.now;
        self.now = Stir {
            wide: KICK * town * (pull - self.used).max(0.0),
            off,
            turn: turn - DVec3::X * dip,
        };
    }
}

/// Once a step, after the car has moved and has been pushed.
pub fn feel(player: Res<Player>, time: Res<Time>, mut view: ResMut<super::View>) {
    let dt = time.delta_secs_f64();
    view.rig.shake.step(&player.before, &player.now, dt);
}

#[cfg(test)]
mod tests {
    use super::*;
    use pitstop_core::ground::{Contact, FlatGround, Ground, Surface};
    use pitstop_vehicle::{coupe90, Assists, Car, Controls};

    const DT: f64 = 1.0 / 60.0;
    const MPH: f64 = 0.44704;

    /// Asphalt in plates 9 m long that tip a little to and fro, as roads are
    /// laid here: a joint every 9 m.
    struct Plates;

    impl Ground for Plates {
        fn contact(&self, _: f64, z: f64, _: f64) -> Option<Contact> {
            let along = (z / 9.0).rem_euclid(2.0);
            Some(Contact {
                height: 0.0025 * (1.0 - (along - 1.0).abs()),
                normal: DVec3::Y,
                surface: Surface::Asphalt,
            })
        }
    }

    /// A car and what its drive has stirred so far.
    struct Drive {
        car: Car,
        now: Telemetry,
        shake: Shake,
    }

    impl Drive {
        /// Up to `mph` in gear, pushed along to be there soon.
        fn at(mph: f64) -> Self {
            let car = Car::new(coupe90(), DVec3::ZERO, 0.0);
            let mut drive = Self {
                now: car.telemetry(),
                car,
                shake: Shake::default(),
            };
            while drive.now.speed < mph * MPH {
                let at = drive.now.pos + DVec3::Y * coupe90().cg_height;
                let push = DVec3::NEG_Z * coupe90().mass * 0.1;
                drive.car.apply_impulse(push, at);
                drive.step(throttle(1.0), &FlatGround(0.0));
            }
            drive
        }

        fn step(&mut self, controls: Controls, ground: &dyn Ground) -> Stir {
            let was = self.now;
            let assists = Assists {
                auto_shift: true,
                ..default()
            };
            self.car.step(DT, &controls, &assists, ground);
            self.now = self.car.telemetry();
            self.shake.step(&was, &self.now, DT);
            self.shake.at(1.0, 1.0)
        }

        /// The most of each it adds to the view over `seconds` on `ground`.
        fn most(&mut self, seconds: f64, controls: Controls, ground: &dyn Ground) -> Stir {
            let steps = 0..(seconds / DT) as usize;
            steps.fold(Stir::default(), |most, _| {
                let stir = self.step(controls, ground);
                Stir {
                    wide: most.wide.max(stir.wide),
                    off: most.off.max(stir.off.abs()),
                    turn: most.turn.max(stir.turn.abs()),
                }
            })
        }
    }

    fn throttle(throttle: f64) -> Controls {
        Controls {
            throttle,
            ..default()
        }
    }

    #[test]
    fn the_road_shakes_the_view_from_80_mph_and_flat_ground_never_does() {
        let shake = |mph: f64, ground: &dyn Ground| {
            let mut drive = Drive::at(mph);
            drive.most(1.0, throttle(0.0), ground);
            let most = drive.most(1.5, throttle(0.0), ground);
            (1000.0 * most.off.y, most.turn.x.to_degrees())
        };
        // In mm and degrees.
        assert_eq!(shake(65.0, &Plates).0, 0.0);
        let [soon, fast] = [95.0, 150.0].map(|mph| shake(mph, &Plates));
        assert!(soon.0 > 0.5 && soon.1 > 0.02, "{soon:?}");
        assert!(
            (2.0..8.0).contains(&fast.0) && (0.1..0.5).contains(&fast.1),
            "{fast:?}"
        );
        let flat = shake(150.0, &FlatGround(0.0));
        assert!(flat.0 < 0.05 * fast.0 && flat.1 < 0.05 * fast.1, "{flat:?}");
    }

    #[test]
    fn a_hit_jolts_by_its_force_and_is_over_at_once() {
        let flat = FlatGround(0.0);
        // Stopped short by so many m/s, as by a wall ahead.
        let hit = |lost: f64| {
            let mut drive = Drive::at(60.0);
            let at = drive.now.pos + DVec3::Y * coupe90().cg_height;
            drive
                .car
                .apply_impulse(DVec3::Z * coupe90().mass * lost, at);
            let first = drive.step(throttle(0.0), &flat);
            assert!(first.off.z < 0.0 && first.turn.x < 0.0, "{first:?}");
            let most = drive.most(0.2, throttle(0.0), &flat);
            drive.most(0.2, throttle(0.0), &flat);
            let after = drive.most(0.5, throttle(0.0), &flat);
            assert!(after.off.z < 0.05 * most.off.z, "{after:?} of {most:?}");
            most.turn.x.to_degrees()
        };
        let [light, hard, worst] = [2.0, 8.0, 25.0].map(hit);
        assert!(light > 0.1 && hard > 3.0 * light, "{light} {hard}");
        assert!(worst < 2.5, "{worst}");
        // Braking as hard as it can is no hit.
        let brake = Controls {
            brake: 1.0,
            ..default()
        };
        assert!(Drive::at(60.0).most(1.0, brake, &flat).off.length() < 1e-4);
    }

    #[test]
    fn full_throttle_kicks_once_and_tapping_along_does_not() {
        let flat = FlatGround(0.0);
        // Off the pedal for 3 s from 80 mph, then all the way down: 3 to 5
        // degrees of the view there at once, and gone while the foot stays,
        // but for a trace as the pull comes back after each shift.
        let mut drive = Drive::at(80.0);
        drive.most(3.0, throttle(0.0), &flat);
        let degrees = |most: Stir| most.wide * crate::camera::chase_fov(31.0);
        // It changes down first.
        let kick = degrees(drive.most(0.6, throttle(1.0), &flat));
        assert!((3.0..5.0).contains(&kick), "{kick}");
        drive.most(2.0, throttle(1.0), &flat);
        let later = degrees(drive.most(0.2, throttle(1.0), &flat));
        assert!(later < 0.8, "{later}");
        // As much from rest, once first is in.
        let launch = degrees(Drive::at(0.0).most(0.6, throttle(1.0), &flat));
        assert!((3.0..5.0).contains(&launch), "{launch}");
        // A gentle foot, as the autopilot's, gives none, and one tapping
        // along at 25 mph next to none.
        let mut town = Drive::at(0.0);
        assert_eq!(town.most(4.0, throttle(0.4), &flat).wide, 0.0);
        let mut town = Drive::at(25.0);
        for _ in 0..10 {
            town.most(1.2, throttle(0.0), &flat);
            let tap = degrees(town.most(0.2, throttle(1.0), &flat));
            assert!(tap < 0.2, "{tap}");
        }
    }

    #[test]
    fn a_shift_under_power_dips_the_view_and_a_gentle_one_hardly() {
        // The deepest nod while the lever moves, on ground that shakes nothing.
        let dip = |pedal: f64| {
            let (mut drive, mut dip) = (Drive::at(0.0), 0.0_f64);
            for _ in 0..(8.0 / DT) as usize {
                let nod = drive.step(throttle(pedal), &FlatGround(0.0)).turn.x;
                if drive.now.shift_progress > 0.0 {
                    dip = dip.min(nod);
                }
            }
            -dip.to_degrees()
        };
        let [hard, soft] = [1.0, 0.45].map(dip);
        assert!((0.2..0.5).contains(&hard), "{hard}");
        assert!(soft < 0.05, "{soft}");
    }

    #[test]
    fn turned_down_to_nothing_it_adds_nothing_and_a_new_place_starts_calm() {
        let mut drive = Drive::at(60.0);
        let at = drive.now.pos + DVec3::Y * 0.5;
        drive.car.apply_impulse(DVec3::X * 9000.0, at);
        drive.step(throttle(1.0), &Plates);
        assert_ne!(drive.shake.at(1.0, 1.0), Stir::default());
        assert_eq!(drive.shake.at(1.0, 0.0), Stir::default());
        // Put down at rest somewhere else: no hit, though its speed is gone.
        let put = Car::new(coupe90(), DVec3::X * 100.0, 1.0).telemetry();
        drive.shake.step(&put, &put, DT);
        assert_eq!(drive.shake.at(1.0, 1.0), Stir::default());
        (drive.car, drive.now) = (Car::new(coupe90(), DVec3::X * 100.0, 1.0), put);
        let first = drive.step(throttle(0.0), &FlatGround(0.0));
        assert!(first.turn.length() < 1e-4, "{first:?}");
    }
}
