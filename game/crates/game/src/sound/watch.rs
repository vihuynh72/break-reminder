//! What the synthesizer hears of the car: its state after each step, and
//! one-off cues for gear changes, curb strikes and hits.

use super::dsp::smoothstep;
use super::knock::Struck;
use super::rolling::Road;
use super::rubber::Axle;
use super::synth::{Car, Cue};
use bevy::math::{DVec2, DVec3};
use pitstop_vehicle::{collide::Wall, CarSpec, Telemetry};

/// A step that changes the car's velocity by more than the first is a hit, and
/// one by the second, m/s, sounds as hard as any: 80 mph gone at once.
const HIT: [f64; 2] = [0.5, 36.0];
/// Its side this near a wall, m, is on it.
const ON: f64 = 0.03;
/// A wheel's load rising this much in one step, as a share of the tire's
/// nominal load, is a strike on a curb, or the ground after a drop; a rise of
/// `CURB_FULL` sounds as hard as a strike can.
const CURB: f64 = 1.0;
const CURB_FULL: f64 = 8.0;

/// An upshift with the foot down is over once the engine is given this share
/// of the throttle it had, or after this long whatever it is given, s.
const DRIVES: f64 = 0.5;
const LONGEST: f64 = 0.5;

/// How hard a hit that changes the car's velocity by `change` m/s sounds, 0 to
/// 1: ten times the change is as many steps up anywhere on the way.
pub fn force(change: f64) -> f32 {
    ((change / HIT[0]).ln() / (HIT[1] / HIT[0]).ln()).clamp(0.0, 1.0) as f32
}

/// How fast the left and the right side of the car drag along one of `walls`,
/// m/s.
pub fn drags(spec: &CarSpec, now: &Telemetry, walls: &[Wall]) -> [f32; 2] {
    let flat = |v: DVec3| DVec2::new(v.x, v.z);
    let [right, ahead] = [DVec3::X, DVec3::NEG_Z].map(|a| flat(now.rot * a).normalize_or_zero());
    let (half, middle) = (spec.half_extents, flat(now.pos) - ahead * spec.box_offset);
    [-1.0, 1.0].map(|side| {
        let corners = [-1.0, 1.0].map(|end| middle + right * side * half.x + ahead * end * half.y);
        let met = walls.iter().filter(|w| w.meets(now.pos.y));
        let on = met.filter(|w| corners.iter().any(|c| w.nearest(*c).distance(*c) < ON));
        on.map(|w| flat(now.vel).dot((w.b - w.a).normalize_or_zero()).abs())
            .fold(0.0, f64::max) as f32
    })
}

/// How hard the axle whose left wheel is `left` works, a share `grass` of it
/// on grass: each of its wheels counts by the weight on it.
fn axle(spec: &CarSpec, now: &Telemetry, left: usize, grass: f32) -> Axle {
    let tire = if left == 0 {
        &spec.front.tire
    } else {
        &spec.rear.tire
    };
    let (mut slip, mut slide, mut turns, mut side, mut all) = (0.0, 0.0, 0.0, 0.0, 0.0);
    for (w, to) in now.wheels[left..].iter().zip([-1.0, 1.0]) {
        if !w.contact {
            continue;
        }
        let along = now.speed * w.slip_angle.cos();
        let tread = w.omega * tire.radius;
        slip += w.load * w.slip;
        slide += w.load * (tread - along).hypot(now.speed * w.slip_angle.sin());
        turns += w.load * (tread / along.max(1.0)).clamp(0.0, 1.0);
        side += w.load * to;
        all += w.load;
    }
    if all <= 0.0 {
        return Axle::default();
    }
    let load = (all / (2.0 * tire.nominal_load)) as f32;
    let rolls = (turns / all) as f32;
    Axle {
        slip: (slip / all) as f32,
        slide: (slide / all) as f32,
        load: load * (1.0 - grass),
        grass: load * grass,
        side: (side / all) as f32,
        locked: 1.0 - smoothstep(0.1, 0.5, rolls),
    }
}

/// Finds gear changes, curb strikes and hits in the car's steps.
#[derive(Default)]
pub struct Watch {
    last: Option<Telemetry>,
    /// The throttle an upshift with the foot down began with, and how long
    /// ago, s.
    flat: Option<(f64, f64)>,
    shifting: bool,
    /// Seconds before another hit, or another strike by each wheel, can sound.
    quiet: f64,
    wheels: [f64; 4],
}

impl Watch {
    /// What the synthesizer needs from the car after a step of `dt` with the
    /// throttle key at `pedal`, on `road`. Call before [`see`](Self::see).
    pub fn car(&mut self, spec: &CarSpec, now: &Telemetry, pedal: f64, road: Road, dt: f64) -> Car {
        // With the foot down an upshift cuts the spark, not the air: the
        // throttle stays as it was until the engine pulls again.
        let up = now.gear > now.shift_from && now.shift_from > 0;
        let was = self.last.map_or(0.0, |l| l.throttle);
        if up && self.flat.is_none() && pedal > 0.5 && was > 0.5 {
            self.flat = Some((was, 0.0));
        }
        if let Some((held, since)) = &mut self.flat {
            *since += dt;
            let pulls = !up && now.throttle > DRIVES * *held;
            if pulls || pedal < 0.5 || *since > LONGEST {
                self.flat = None;
            }
        }
        let grounded = now.wheels.iter().filter(|w| w.contact).count() as f32 / 4.0;
        let full = spec.turbo.max_boost_bar;
        let throttle = self.flat.map_or(now.throttle, |(held, _)| held);
        Car {
            rpm: now.rpm as f32,
            throttle: if now.stalled { 0.0 } else { throttle } as f32,
            boost: if full > 0.0 { now.boost / full } else { 0.0 } as f32,
            speed: now.speed as f32,
            cut: f32::from(u8::from(self.flat.is_some())),
            axles: [
                axle(spec, now, 0, road.grass[0]),
                axle(spec, now, 2, road.grass[1]),
            ],
            grounded,
            road,
        }
    }

    pub fn see(
        &mut self,
        spec: &CarSpec,
        before: &Telemetry,
        now: &Telemetry,
        throttle: f64,
        dt: f64,
        mut send: impl FnMut(Cue),
    ) {
        // Frames can come faster than steps; each step is seen once.
        let Some(last) = self.last.replace(*now) else {
            return;
        };
        if last == *now {
            return;
        }
        self.quiet -= dt;
        if now.gear != last.gear {
            send(Cue::Shift(1.0));
        }
        let shifting = now.shift_progress > 0.0 || now.gear != now.shift_from;
        if self.shifting && !shifting && now.gear != 0 {
            send(Cue::Gate);
            // With nothing pulling, as when slowing to a stop, or the clutch
            // slipping to pull away, the slack is taken up all but silently.
            let pull = if last.shift_from == 0 { 0.0 } else { throttle };
            send(Cue::Clunk((0.08 + 0.92 * pull) as f32));
        }
        self.shifting = shifting;
        let wheels = before.wheels.iter().zip(&now.wheels);
        for (i, (was, is)) in wheels.enumerate() {
            self.wheels[i] -= dt;
            let tire = if i < 2 {
                &spec.front.tire
            } else {
                &spec.rear.tire
            };
            let was = if was.contact { was.load } else { 0.0 };
            let rise = (is.load - was) / tire.nominal_load;
            if is.contact && rise > CURB && self.wheels[i] <= 0.0 {
                self.wheels[i] = 0.12;
                send(Cue::Curb {
                    strength: ((rise - CURB) / (CURB_FULL - CURB)).min(1.0) as f32,
                    // Left wheels to the left.
                    pan: if i % 2 == 0 { -0.6 } else { 0.6 },
                });
            }
        }
        let change = now.vel - before.vel;
        if change.length() > HIT[0] && self.quiet <= 0.0 {
            self.quiet = 0.25;
            // What was hit pushed the car away from it.
            let side = -change.normalize().dot(now.rot * DVec3::X);
            send(Cue::Hit {
                what: Struck::Unknown,
                strength: force(change.length()),
                pan: side as f32,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pitstop_vehicle::{coupe90, Car};

    #[test]
    fn curbs_thump_by_how_hard() {
        let spec = coupe90();
        let mut level = Car::new(spec.clone(), DVec3::ZERO, 0.0).telemetry();
        for wheel in &mut level.wheels {
            (wheel.contact, wheel.load) = (true, 4000.0);
        }
        // The front left wheel's load rising by `rise` nominal loads in a step.
        let strike = |rise: f64| {
            let mut now = level;
            now.pos.x += 0.1;
            now.wheels[0].load += rise * spec.front.tire.nominal_load;
            let (mut watch, mut cues) = (Watch::default(), Vec::new());
            watch.see(&spec, &level, &level, 0.0, 1.0 / 60.0, |c| cues.push(c));
            watch.see(&spec, &level, &now, 0.0, 1.0 / 60.0, |c| cues.push(c));
            match cues[..] {
                [] => 0.0,
                [Cue::Curb { strength, pan }] => {
                    assert!(pan < 0.0);
                    strength
                }
                _ => panic!("{cues:?}"),
            }
        };
        // Weight shifting and small bumps are quiet; a curb at walking pace
        // thumps softly and one at 50 mph as hard as can be.
        assert_eq!(strike(0.8), 0.0);
        assert!((0.1..0.3).contains(&strike(2.3)));
        assert!(strike(7.8) > 0.9);
    }
}
