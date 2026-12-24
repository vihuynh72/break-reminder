//! Where each wheel meets the ground, and the spring, damper and bump stop above it.

use crate::spec::AxleSpec;
use glam::DVec3;
use pitstop_core::ground::{Ground, Surface};

/// Where a strut's wheel touches the ground.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hit {
    /// Strut length, m: zero at full bump.
    pub length: f64,
    pub point: DVec3,
    pub normal: DVec3,
    pub surface: Surface,
}

/// The last this much of bump travel is a stiff rubber stop, m.
pub const BUMP_STOP: f64 = 0.02;
const BUMP_STOP_RATE: f64 = 250_000.0;
/// Its rubber gives back little of a blow: extending this fast, m/s, it no
/// longer pushes, and compressing this fast or faster it pushes twice.
const BUMP_STOP_EASE: f64 = 1.0;
/// A strut pointing less steeply down than this (about 70 degrees from
/// straight down) touches nothing: a car that far over is on its side.
const STEEP: f64 = 0.35;
/// The bump stop is pushed no further than this past full bump, m.
const SUNK: f64 = 0.1;

/// Follows the strut from `mount` along `down` to the ground. `None` when the
/// wheel hangs clear, there is no ground under it, the car is on its side,
/// or its body is in the ground: a wheel holds up none of these.
pub fn cast(
    ground: &dyn Ground,
    mount: DVec3,
    down: DVec3,
    spec: &AxleSpec,
    near_y: f64,
) -> Option<Hit> {
    // Leaning further, the height along the strut grows without bound, and
    // with it the push of the bump stop.
    if -down.y < STEEP {
        return None;
    }
    // Distance along the strut to the tire's bottom, refined twice so the
    // height is read under the tire rather than under the mount.
    let mut t = 0.0;
    for _ in 0..3 {
        let p = mount + down * t;
        t += (p.y - ground.contact(p.x, p.z, near_y)?.height) / -down.y;
    }
    let length = (t - spec.tire.radius).max(-SUNK);
    if length > spec.travel || t <= 0.0 {
        return None;
    }
    let point = mount + down * t;
    let contact = ground.contact(point.x, point.z, near_y)?;
    Some(Hit {
        length,
        point,
        normal: contact.normal,
        surface: contact.surface,
    })
}

/// As [`cast`] with a single look at the ground, right under the wheel as its
/// strut stood `length` m long a moment ago.
pub fn follow(
    ground: &dyn Ground,
    mount: DVec3,
    down: DVec3,
    spec: &AxleSpec,
    near_y: f64,
    length: f64,
) -> Option<Hit> {
    if -down.y < STEEP {
        return None;
    }
    let was = length + spec.tire.radius;
    let p = mount + down * was;
    let contact = ground.contact(p.x, p.z, near_y)?;
    let t = was + (p.y - contact.height) / -down.y;
    let length = (t - spec.tire.radius).max(-SUNK);
    (length <= spec.travel && t > 0.0).then(|| Hit {
        length,
        point: mount + down * t,
        normal: contact.normal,
        surface: contact.surface,
    })
}

/// Push of spring, damper and bump stop at this strut length and rate of
/// change (negative when compressing), N. Never pulls.
pub fn force(spec: &AxleSpec, length: f64, rate: f64) -> f64 {
    let damping = if rate < 0.0 { spec.bump } else { spec.rebound };
    let give = (1.0 - rate / BUMP_STOP_EASE).clamp(0.0, 2.0);
    let stop = BUMP_STOP_RATE * (BUMP_STOP - length).max(0.0) * give;
    (spec.spring * (spec.free_length - length) - damping * rate + stop).max(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spec::{coupe90, GRAVITY};
    use pitstop_core::ground::{Contact, FlatGround};

    struct NoGround;

    impl Ground for NoGround {
        fn contact(&self, _: f64, _: f64, _: f64) -> Option<Contact> {
            None
        }
    }

    #[test]
    fn finds_the_ground_below() {
        let spec = coupe90().front;
        let mount = DVec3::new(3.0, 0.5, -2.0);
        let hit = cast(&FlatGround(0.0), mount, -DVec3::Y, &spec, 0.0).unwrap();
        assert!((hit.length - (0.5 - spec.tire.radius)).abs() < 1e-12);
        assert!((hit.point - DVec3::new(3.0, 0.0, -2.0)).length() < 1e-12);
        assert_eq!(hit.normal, DVec3::Y);

        // Tilted strut: the wheel meets the ground further along it.
        let down = DVec3::new(0.1, -1.0, 0.0).normalize();
        let hit = cast(&FlatGround(0.0), mount, down, &spec, 0.0).unwrap();
        assert!(hit.point.y.abs() < 1e-9, "{}", hit.point);
    }

    #[test]
    fn misses_when_out_of_reach_or_off_the_map() {
        let spec = coupe90().front;
        let mount = DVec3::new(0.0, 0.5, 0.0);
        assert!(cast(&FlatGround(-1.0), mount, -DVec3::Y, &spec, 0.0).is_none());
        assert!(cast(&NoGround, mount, -DVec3::Y, &spec, 0.0).is_none());
        // On its side the strut lies nearly flat, and on its roof points up;
        // with its top in the ground the body is sunk: no wheel holds it.
        let flat = DVec3::new(1.0, -0.2, 0.0).normalize();
        assert!(cast(&FlatGround(0.0), mount, flat, &spec, 0.0).is_none());
        assert!(cast(&FlatGround(0.0), mount, DVec3::Y, &spec, 0.0).is_none());
        assert!(cast(&FlatGround(1.0), mount, -DVec3::Y, &spec, 0.0).is_none());
        // Pushed past full bump, the stop stops pushing harder.
        let deep = cast(&FlatGround(0.45), mount, -DVec3::Y, &spec, 0.0).unwrap();
        assert!(deep.length >= -0.1 - 1e-12, "{}", deep.length);
    }

    #[test]
    fn carries_the_static_load() {
        let car = coupe90();
        let length = 0.09;
        let load = car.mass * GRAVITY * 0.53 / 2.0;
        assert!((force(&car.front, length, 0.0) - load).abs() < 1e-6);
        assert!(force(&car.front, length, -0.5) > load);
        assert!(force(&car.front, length, 0.5) < load);
        assert!(force(&car.front, -0.01, 0.0) > 3.0 * load);
        assert_eq!(force(&car.front, car.front.free_length + 0.1, 0.0), 0.0);
    }
}
