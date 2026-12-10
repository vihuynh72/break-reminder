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
const BUMP_STOP: f64 = 0.02;
const BUMP_STOP_RATE: f64 = 250_000.0;

/// Follows the strut from `mount` along `down` to the ground. `None` when the
/// wheel hangs clear or there is no ground under it.
pub fn cast(
    ground: &dyn Ground,
    mount: DVec3,
    down: DVec3,
    spec: &AxleSpec,
    near_y: f64,
) -> Option<Hit> {
    // Distance along the strut to the tire's bottom, refined twice so the
    // height is read under the tire rather than under the mount.
    let mut t = 0.0;
    for _ in 0..3 {
        let p = mount + down * t;
        t += (p.y - ground.height(p.x, p.z, near_y)?) / -down.y;
    }
    let length = t - spec.tire.radius;
    if length > spec.travel {
        return None;
    }
    let point = mount + down * t;
    Some(Hit {
        length,
        point,
        normal: ground.normal(point.x, point.z, near_y),
        surface: ground.surface(point.x, point.z, near_y),
    })
}

/// Push of spring, damper and bump stop at this strut length and rate of
/// change (negative when compressing), N. Never pulls.
pub fn force(spec: &AxleSpec, length: f64, rate: f64) -> f64 {
    let damping = if rate < 0.0 { spec.bump } else { spec.rebound };
    let stop = BUMP_STOP_RATE * (BUMP_STOP - length).max(0.0);
    (spec.spring * (spec.free_length - length) - damping * rate + stop).max(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spec::{coupe90, GRAVITY};
    use pitstop_core::ground::FlatGround;

    struct NoGround;

    impl Ground for NoGround {
        fn height(&self, _: f64, _: f64, _: f64) -> Option<f64> {
            None
        }
        fn normal(&self, _: f64, _: f64, _: f64) -> DVec3 {
            DVec3::Y
        }
        fn surface(&self, _: f64, _: f64, _: f64) -> Surface {
            Surface::Asphalt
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
