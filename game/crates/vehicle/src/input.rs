//! Keyboard steering that eases in, slower at speed, to a lock that narrows
//! with speed to what the front tires can use, and pedals that ease in.

use crate::spec::{CarSpec, GRAVITY};
use crate::Controls;

/// Time for a held key to take the steering to its lock in town and on the
/// highway, s, and the speeds between which it goes from one to the other, m/s.
const STEER_TIME: [f64; 2] = [0.14, 0.25];
const STEER_SPEED: [f64; 2] = [15.0, 30.0];
/// Letting go brings the steering back this much faster than it went out.
const CENTERING: f64 = 1.6;
/// Time for the throttle key to take its pedal down and back up, and for the
/// brake key both ways, s.
const THROTTLE_TIME: [f64; 2] = [0.08, 0.15];
const BRAKE_TIME: f64 = 0.06;
/// Cornering the lock aims for, as a share of the front tires' grip.
const AIM: f64 = 0.9;
/// Front slip the lock allows beyond the turning angle, as a share of the
/// tires' peak slip angle: the rear tires slip too, so this is about the
/// difference between the two at the limit.
const MARGIN: f64 = 0.25;

/// Moves the steering (as a share of the lock) and the pedals from `last`
/// toward the keys in `raw` at rates a hand and foot could manage, the
/// steering slower at `speed` (m/s). Buttons pass through.
pub fn smooth(raw: Controls, last: &Controls, speed: f64, dt: f64) -> Controls {
    ease(raw, last, speed, dt, true)
}

/// As [`smooth`], bringing the steering back faster when `centering`.
pub fn ease(raw: Controls, last: &Controls, speed: f64, dt: f64, centering: bool) -> Controls {
    let fast = ((speed.abs() - STEER_SPEED[0]) / (STEER_SPEED[1] - STEER_SPEED[0])).clamp(0.0, 1.0);
    let mut rate = 1.0 / (STEER_TIME[0] + fast * (STEER_TIME[1] - STEER_TIME[0]));
    let steer = raw.steer.clamp(-1.0, 1.0);
    if centering && (steer.abs() < last.steer.abs() || steer * last.steer < 0.0) {
        rate *= CENTERING;
    }
    let throttle = raw.throttle.clamp(0.0, 1.0);
    let lift = THROTTLE_TIME[usize::from(throttle < last.throttle)];
    Controls {
        steer: toward(last.steer, steer, rate * dt),
        throttle: toward(last.throttle, throttle, dt / lift),
        brake: toward(last.brake, raw.brake.clamp(0.0, 1.0), dt / BRAKE_TIME),
        ..raw
    }
}

fn toward(from: f64, to: f64, step: f64) -> f64 {
    from + (to - from).clamp(-step, step)
}

/// Road wheel angle a held key steers to at `speed` (m/s), rad: the angle
/// that turns the car at the front tires' grip, plus a little slip, and
/// never more than full lock.
pub fn lock(spec: &CarSpec, speed: f64) -> f64 {
    let tire = &spec.front.tire;
    let turn = spec.steering.wheelbase * AIM * tire.mu_y * GRAVITY / speed.powi(2).max(1e-6);
    (turn.atan() + MARGIN * tire.peak_angle.atan()).min(spec.steering.max_angle)
}

/// Road wheel angle to add while the rear slides, rad. `rear` is the rear
/// axle's direction of travel against the nose, rad, positive left: past
/// the rear tires' peak the wheels follow it toward where the car is going.
pub fn counter_steer(spec: &CarSpec, rear: f64) -> f64 {
    let peak = spec.rear.tire.peak_angle.atan();
    rear - rear.clamp(-peak, peak)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::coupe90;

    fn hold(steer: f64, speed: f64, seconds: f64) -> Vec<f64> {
        let mut last = Controls::default();
        let raw = Controls {
            steer,
            ..Default::default()
        };
        (0..(seconds * 60.0) as usize)
            .map(|_| {
                last = smooth(raw, &last, speed, 1.0 / 60.0);
                last.steer
            })
            .collect()
    }

    #[test]
    fn eases_in_slower_at_speed() {
        let s = hold(1.0, 2.0, 1.0);
        assert!(s[0] > 0.0 && s[0] < 0.15, "{}", s[0]);
        assert!(s.windows(2).all(|w| w[1] >= w[0]));
        assert!((s[9] - 1.0).abs() < 1e-9, "{}", s[9]);
        let fast = hold(-1.0, 40.0, 1.0);
        assert!(fast[9] > -0.8 && (fast[20] + 1.0).abs() < 1e-9, "{fast:?}");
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
        assert_eq!(counter_steer(&spec, -0.9 * peak), 0.0);
        assert!((counter_steer(&spec, -peak - 0.2) + 0.2).abs() < 1e-12);
        assert!((counter_steer(&spec, peak + 0.1) - 0.1).abs() < 1e-12);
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
        last = smooth(raw, &last, 10.0, 1.0 / 60.0);
        assert!(
            last.throttle > 0.1 && last.throttle < 0.3,
            "{}",
            last.throttle
        );
        for _ in 0..10 {
            last = smooth(raw, &last, 10.0, 1.0 / 60.0);
        }
        assert_eq!(last.steer, 0.0);
        assert_eq!((last.throttle, last.brake), (1.0, 1.0));
    }
}
