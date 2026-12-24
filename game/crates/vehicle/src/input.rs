//! The keyboard driving layer: what makes a simulated car pleasant to drive
//! with keys that are only ever fully on or fully off. Each helper switches
//! off on its own in [`Assists`](crate::Assists).
//!
//! Handling note: what arcade racing games and open-source driving games do
//! with digital keys, and what this layer takes from them.
//! - Steering moves the moment a key goes down but builds to the lock over
//!   0.3 s in town, so a tap makes a small correction and a held key turns
//!   fully, as open-world driving games ramp their keyboard steering;
//!   slower at highway speed, as an open-source truck simulator couples its
//!   keyboard steering rate to speed.
//! - Letting go brings the wheels back as a car's self-centering does: over
//!   0.3 s at junction speed, so a brief release mid-turn opens the line a
//!   little instead of straightening the car, and four times faster than
//!   they went out from about 27 mph, as soft-body simulators' keyboard
//!   filters bring the wheels back faster than they send them out.
//! - The lock narrows with speed. In town it turns the car as tightly as
//!   traffic takes junction turns at that speed, so a key held through a
//!   turn follows it instead of spinning the car round in half the room;
//!   full lock stays for walking pace. Faster, it is the angle that turns
//!   the car at the front tires' grip plus a share of their peak slip angle,
//!   so a held key corners at the limit instead of scrubbing the fronts: the
//!   speed-based steering reduction of open-world driving games, and the
//!   "understeer reduction" helpers and steering mods of soft-body simulators
//!   that aim the front tires at their peak slip angle. Driven hard it opens
//!   a little further on the brake, so the car turns in on it.
//! - When the tail slides past the rear tires' peak, the wheels turn toward
//!   the direction of travel by themselves, and a key pressed against the
//!   slide steers past it: the automatic counter-steer of open-world driving
//!   games, and a countersteer limit of "slide angle plus a few degrees".
//!   Driven hard they follow a slide all the way once the key that asked for
//!   it is let go, and steer against what the car still turns, so a corner
//!   ends when the driver says so.
//! - A stability helper damps yaw once the nose turns faster than the grip
//!   can turn the path, which is when the slide must grow: it brakes the
//!   outside front wheel and eases the throttle and the other brakes, as the
//!   "normal steering" stack of arcade racers keeps a car from spinning and
//!   open-world driving games hide stability helpers in their handling data.
//!   It and the counter-steer stand down while the handbrake is held.
//! - The throttle and brake keys ramp their pedals over less than a tenth of
//!   a second, as keyboard pedal smoothers do, and the throttle lifts more
//!   gently than it presses so a lift mid-corner does not snap the tail.
//! - With the automatic clutch, the throttle in neutral at a standstill
//!   selects first and the clutch bites soon after the key goes down, and
//!   the handbrake opens the clutch so the rear wheels lock for a handbrake
//!   turn, as arcade games make the throttle and handbrake keys just work.

use crate::spec::{CarSpec, GRAVITY};
use crate::{Assists, Controls};

/// The speeds between which the time a held key takes to steer to the lock
/// goes from town's to the highway's, m/s.
const STEER_SPEED: [f64; 2] = [15.0, 30.0];
/// Letting go brings the steering back from the lock over `SLOW_RETURN` s
/// at junction speed, and `CENTERING` times faster than it went out at road
/// speed, blending between these speeds, m/s.
const SLOW_RETURN: f64 = 0.3;
const CENTERING: f64 = 4.0;
const RETURN_SPEED: [f64; 2] = [4.5, 12.0];
/// Time for the throttle key to take its pedal down and back up, and for the
/// brake key both ways, s.
const THROTTLE_TIME: [f64; 2] = [0.08, 0.15];
const BRAKE_TIME: f64 = 0.06;
/// Cornering the lock aims for, as a share of the front tires' grip.
const AIM: f64 = 0.9;
/// In town the lock aims for less ([`Assists::town`]), as calmly as traffic
/// takes junction turns, so a key held through a turn follows it. It rises to
/// `AIM` of the grip between these speeds, m/s.
const TOWN_SPEED: [f64; 2] = [7.5, 10.0];
/// Front slip the lock allows beyond the turning angle, as a share of the
/// tires' peak slip angle: the rear tires slip too, so this is about the
/// difference between the two at the limit.
const MARGIN: f64 = 0.25;
/// The slide, over the rear tires' peak slip angle, that the wheels follow
/// all of once the driver has let go of it.
const WHOLE: f64 = 1.5;
/// How far the wheels steer against a turn nobody asks for, rad for each
/// rad/s. Rear tires that the engine spins hold the tail in line badly.
const AGAINST: f64 = 0.05;

/// Moves the steering (as a share of the lock) and the pedals from `last`
/// toward the keys in `raw` at rates a hand and foot could manage, the
/// steering slower at `speed` (m/s), and bringing it back faster when
/// `assists` say so. Buttons pass through.
pub fn ease(raw: Controls, last: &Controls, speed: f64, dt: f64, assists: &Assists) -> Controls {
    let fast = ((speed.abs() - STEER_SPEED[0]) / (STEER_SPEED[1] - STEER_SPEED[0])).clamp(0.0, 1.0);
    let [town, highway] = assists.steer_time;
    let mut time = town + fast * (highway - town);
    let steer = raw.steer.clamp(-1.0, 1.0);
    if assists.self_centering && (steer.abs() < last.steer.abs() || steer * last.steer < 0.0) {
        let road =
            ((speed.abs() - RETURN_SPEED[0]) / (RETURN_SPEED[1] - RETURN_SPEED[0])).clamp(0.0, 1.0);
        time = SLOW_RETURN + road * (time / CENTERING - SLOW_RETURN);
    }
    let throttle = raw.throttle.clamp(0.0, 1.0);
    let lift = THROTTLE_TIME[usize::from(throttle < last.throttle)];
    Controls {
        steer: toward(last.steer, steer, dt / time),
        throttle: toward(last.throttle, throttle, dt / lift),
        brake: toward(last.brake, raw.brake.clamp(0.0, 1.0), dt / BRAKE_TIME),
        ..raw
    }
}

fn toward(from: f64, to: f64, step: f64) -> f64 {
    from + (to - from).clamp(-step, step)
}

/// Road wheel angle a held key steers to at `speed` (m/s) with the helpers of
/// [`Assists::default`], rad: the angle that turns the car as traffic turns at
/// junctions in town, and at the front tires' grip once faster, plus the slip
/// that takes, and never more than full lock.
pub fn lock(spec: &CarSpec, speed: f64) -> f64 {
    lock_in(spec, speed, &Assists::default(), 0.0)
}

/// As [`lock`], with these helpers and the `brake` down this far, 0 to 1.
pub fn lock_in(spec: &CarSpec, speed: f64, assists: &Assists, brake: f64) -> f64 {
    let tire = &spec.front.tire;
    let grip = AIM * tire.mu_y * GRAVITY;
    let open = ((speed.abs() - TOWN_SPEED[0]) / (TOWN_SPEED[1] - TOWN_SPEED[0])).clamp(0.0, 1.0);
    let town = assists.town.min(grip);
    let pull = town + open * (grip - town);
    let turn = spec.steering.wheelbase * pull / speed.powi(2).max(1e-6);
    let slip = (MARGIN + assists.brake_opens * brake) * pull / grip * tire.peak_angle.atan();
    (turn.atan() + slip).min(spec.steering.max_angle)
}

/// How much further than the lock a key steers against a slide of `angle` rad
/// where no helper does, on tires that grip best at `peak` rad: nothing in one
/// that small, as when the car changes direction, and all of it from `WHOLE`
/// times that.
pub fn catch(angle: f64, peak: f64) -> f64 {
    angle * ((angle / peak - 1.0) / (WHOLE - 1.0)).clamp(0.0, 1.0)
}

/// Road wheel angle to add while the rear slides, rad. `rear` is the rear
/// axle's direction of travel against the nose, rad, positive left. In a
/// slide that is `wanted`, 0 to 1, the wheels follow it toward where the car
/// is going past the rear tires' peak. One that is not they follow from the
/// start, which straightens the car: little of a small one, so that letting
/// go of the steering in a bend on the highway does not throw the car the
/// other way, and all of one `WHOLE` times past the peak. They also steer
/// against what the car still turns, at `yaw_rate` rad/s, positive left.
pub fn counter_steer(spec: &CarSpec, rear: f64, yaw_rate: f64, wanted: f64) -> f64 {
    let peak = spec.rear.tire.peak_angle.atan();
    let past = rear - rear.clamp(-peak, peak);
    past * wanted + (follow(rear, peak) - AGAINST * yaw_rate) * (1.0 - wanted)
}

/// How far the front wheels turn by themselves after a slide of `angle` rad
/// that nobody holds, on tires that grip best at `peak` rad: little after a
/// small one, all the way after one `WHOLE` times the peak.
pub fn follow(angle: f64, peak: f64) -> f64 {
    angle * (angle.abs() / (WHOLE * peak)).min(1.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::coupe90;

    fn eased(raw: Controls, last: &Controls, speed: f64) -> Controls {
        ease(raw, last, speed, 1.0 / 60.0, &Assists::default())
    }

    fn hold(steer: f64, speed: f64, seconds: f64) -> Vec<f64> {
        let mut last = Controls::default();
        let raw = Controls {
            steer,
            ..Default::default()
        };
        (0..(seconds * 60.0) as usize)
            .map(|_| {
                last = eased(raw, &last, speed);
                last.steer
            })
            .collect()
    }

    #[test]
    fn eases_in_slower_at_speed() {
        // Seconds until the steering is at the lock.
        let full = |s: &[f64]| {
            s.iter()
                .position(|v| v.abs() == 1.0)
                .map_or(1.0, |k| (k + 1) as f64 / 60.0)
        };
        let s = hold(1.0, 2.0, 1.0);
        assert!(s[0] > 0.0 && s[0] < 0.07, "{}", s[0]);
        assert!(s.windows(2).all(|w| w[1] >= w[0]));
        assert!((0.28..0.35).contains(&full(&s)), "{s:?}");
        let fast = hold(-1.0, 40.0, 1.0);
        assert!((0.38..0.45).contains(&full(&fast)), "{fast:?}");
    }

    #[test]
    fn returns_slowly_at_junction_speed_and_fast_on_the_road() {
        // Seconds for a released key to bring the steering back from the lock.
        let back = |speed: f64| {
            let mut last = Controls {
                steer: 1.0,
                ..Default::default()
            };
            (1..60)
                .find(|_| {
                    last = eased(Controls::default(), &last, speed);
                    last.steer == 0.0
                })
                .map_or(1.0, |k| f64::from(k) / 60.0)
        };
        assert!((0.28..0.32).contains(&back(3.0)), "{}", back(3.0));
        assert!(back(20.0) < 0.1, "{}", back(20.0));
    }

    #[test]
    fn lock_narrows_to_the_tires_grip() {
        let spec = coupe90();
        let peak = spec.front.tire.peak_angle.atan();
        assert_eq!(lock(&spec, 3.0), spec.steering.max_angle);
        let (city, highway) = (lock(&spec, 13.4), lock(&spec, 26.8));
        assert!(
            city > highway && highway > MARGIN * peak,
            "{city} {highway}"
        );
        assert!(highway < peak, "{highway}");
    }

    #[test]
    fn counter_steers_only_past_the_rear_tires_peak() {
        let spec = coupe90();
        let peak = spec.rear.tire.peak_angle.atan();
        assert_eq!(counter_steer(&spec, -0.9 * peak, 1.0, 1.0), 0.0);
        assert!((counter_steer(&spec, -peak - 0.2, 1.0, 1.0) + 0.2).abs() < 1e-12);
        assert!((counter_steer(&spec, peak + 0.1, 1.0, 1.0) - 0.1).abs() < 1e-12);
        // One the driver has let go of is followed from the start, and
        // wholly once it is far out.
        let small = counter_steer(&spec, 0.5 * peak, 0.0, 0.0);
        assert!(small > 0.0 && small < 0.25 * peak, "{small}");
        assert_eq!(counter_steer(&spec, -2.0 * peak, 0.0, 0.0), -2.0 * peak);
        // A turn to the left nobody asks for is steered against.
        assert!(counter_steer(&spec, 0.0, 0.2, 0.0) < 0.0);
    }

    #[test]
    fn returns_to_center_and_eases_pedals() {
        let mut last = Controls {
            steer: 0.5,
            ..Default::default()
        };
        let raw = Controls {
            throttle: 1.0,
            brake: 1.0,
            ..Default::default()
        };
        last = eased(raw, &last, 10.0);
        assert!(
            last.throttle > 0.1 && last.throttle < 0.3,
            "{}",
            last.throttle
        );
        for _ in 0..10 {
            last = eased(raw, &last, 10.0);
        }
        assert_eq!(last.steer, 0.0);
        assert_eq!((last.throttle, last.brake), (1.0, 1.0));
    }
}
