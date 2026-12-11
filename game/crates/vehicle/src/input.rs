//! Keyboard steering that eases in and narrows with speed.

use crate::Controls;

// shortcut: the narrowing is tuned for about a 2.5 m wheelbase and 30° of lock;
// take both from the car's spec when a car far from that arrives.
/// Wheelbase times 1.2 g over full lock, in steer units: m²/s².
const TURN: f64 = 55.0;
/// Front slip angle at the grip limit, in steer units.
const SLIP: f64 = 0.16;

/// Moves the steering from `last` toward the keys in `raw` at a rate a hand
/// could manage, and no further than about the grip limit allows at `speed`
/// (m/s). Pedals and buttons pass through.
pub fn smooth(raw: Controls, last: &Controls, speed: f64, dt: f64) -> Controls {
    let limit = (TURN / speed.abs().max(1.0).powi(2) + SLIP).min(1.0);
    let target = raw.steer.clamp(-1.0, 1.0) * limit;
    let mut rate = 0.5 + 2.0 * limit;
    if target.abs() < last.steer.abs() || target * last.steer < 0.0 {
        rate *= 2.0;
    }
    let step = rate * dt;
    Controls {
        steer: last.steer + (target - last.steer).clamp(-step, step),
        ..raw
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn eases_in() {
        let s = hold(1.0, 2.0, 1.0);
        assert!(s[0] > 0.0 && s[0] < 0.1, "{}", s[0]);
        assert!(s.windows(2).all(|w| w[1] >= w[0]));
        assert!((s[59] - 1.0).abs() < 1e-9, "{}", s[59]);
    }

    #[test]
    fn narrows_with_speed() {
        let slow = *hold(1.0, 5.0, 2.0).last().unwrap();
        let fast = *hold(1.0, 30.0, 2.0).last().unwrap();
        let faster = *hold(-1.0, 60.0, 2.0).last().unwrap();
        assert!(slow > 0.9 && fast < 0.3 && fast > 0.15, "{slow} {fast}");
        assert!(-faster < fast && -faster > 0.1, "{faster}");
    }

    #[test]
    fn returns_to_center_and_passes_pedals_through() {
        let mut last = Controls {
            steer: 0.5,
            ..Default::default()
        };
        let raw = Controls {
            throttle: 0.7,
            brake: 0.2,
            ..Default::default()
        };
        for _ in 0..30 {
            last = smooth(raw, &last, 10.0, 1.0 / 60.0);
        }
        assert_eq!(last.steer, 0.0);
        assert_eq!((last.throttle, last.brake), (0.7, 0.2));
    }
}
