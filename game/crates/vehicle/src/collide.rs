//! Pushing the car out of building walls and other cars.

use crate::Car;
use glam::{DVec2, DVec3};

/// A wall standing on the segment from `a` to `b`, as (x, z).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Wall {
    pub a: DVec2,
    pub b: DVec2,
}

/// Another car's footprint and motion, such as a traffic car.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OtherBox {
    pub center: DVec3,
    /// Yaw 0 faces -z; positive turns left.
    pub yaw: f64,
    /// Half width and half length, m.
    pub half_extents: DVec2,
    pub vel: DVec3,
    pub mass: f64,
}

const RESTITUTION: f64 = 0.2;
const FRICTION: f64 = 0.4;

/// A box on the ground plane: center, right and forward axes, half extents.
struct Footprint {
    center: DVec2,
    axes: [DVec2; 2],
    half: DVec2,
}

impl Footprint {
    /// The spec's box at the ground point `Telemetry::pos` reports.
    fn of_car(car: &Car) -> Self {
        let rot = car.body.rot;
        let ground = car.body.pos - rot * DVec3::Y * car.spec.cg_height;
        let fwd = xz(rot * DVec3::NEG_Z).normalize();
        Self {
            center: xz(ground) - fwd * car.spec.box_offset,
            axes: [fwd.perp(), fwd],
            half: car.spec.half_extents,
        }
    }

    fn corners(&self) -> [DVec2; 4] {
        let [r, f] = [self.axes[0] * self.half.x, self.axes[1] * self.half.y];
        [-r - f, -r + f, r - f, r + f].map(|c| self.center + c)
    }

    fn project(&self, axis: DVec2) -> (f64, f64) {
        let c = self.center.dot(axis);
        let r =
            self.half.x * self.axes[0].dot(axis).abs() + self.half.y * self.axes[1].dot(axis).abs();
        (c - r, c + r)
    }
}

fn xz(v: DVec3) -> DVec2 {
    DVec2::new(v.x, v.z)
}

fn flat(v: DVec2) -> DVec3 {
    DVec3::new(v.x, 0.0, v.y)
}

/// Pushes the car out of each wall it overlaps, back toward the side its
/// center was on when the last step began, and takes away the speed into it.
/// Call after each `Car::step` with the walls near the car.
pub fn resolve_static(car: &mut Car, walls: &[Wall]) {
    for wall in walls {
        let shape = Footprint::of_car(car);
        if let Some((depth, dir, point)) = wall_contact(&shape, wall, xz(car.start)) {
            car.body.pos += flat(dir) * depth;
            impulse(car, dir, point, DVec3::ZERO, 0.0);
        }
    }
}

/// Depth, push direction and contact point of the car against one wall.
fn wall_contact(shape: &Footprint, wall: &Wall, came_from: DVec2) -> Option<(f64, DVec2, DVec2)> {
    let along = wall.b - wall.a;
    if along.length_squared() < 1e-12 {
        return None;
    }
    let n = along.perp().normalize();
    let side = if (came_from - wall.a).dot(n) >= 0.0 {
        n
    } else {
        -n
    };
    let past = |p: DVec2| (wall.a - p).dot(side);
    let corners = shape.corners();
    let depth = corners.into_iter().map(past).fold(f64::MIN, f64::max);
    if depth <= 0.0 {
        return None;
    }
    // A face that meets the wall square-on touches at its middle, not a corner.
    let face: Vec<DVec2> = corners
        .into_iter()
        .filter(|&c| past(c) > depth - 0.02)
        .collect();
    let middle = face.iter().sum::<DVec2>() / face.len() as f64;
    let t = ((middle - wall.a).dot(along) / along.length_squared()).clamp(0.0, 1.0);
    let mut best = (depth, side, wall.a + along * t);
    for axis in shape.axes {
        let (lo, hi) = shape.project(axis);
        let (a, b) = (wall.a.dot(axis), wall.b.dot(axis));
        let (wlo, whi) = (a.min(b), a.max(b));
        if hi <= wlo || whi <= lo {
            return None;
        }
        let (depth, dir) = if shape.center.dot(axis) >= (wlo + whi) / 2.0 {
            (whi - lo, axis)
        } else {
            (hi - wlo, -axis)
        };
        if depth < best.0 {
            let end = if wall.a.dot(dir) > wall.b.dot(dir) {
                wall.a
            } else {
                wall.b
            };
            best = (depth, dir, end);
        }
    }
    Some(best)
}

/// Separates the car from another car's box, sharing the push and the
/// impulse by mass. Returns the impulse given to the other car (N·s), for
/// the traffic simulation, or `None` when they do not touch.
pub fn resolve_box(car: &mut Car, other: &mut OtherBox) -> Option<DVec3> {
    let a = Footprint::of_car(car);
    let fwd = DVec2::new(-other.yaw.sin(), -other.yaw.cos());
    let b = Footprint {
        center: xz(other.center),
        axes: [fwd.perp(), fwd],
        half: other.half_extents,
    };
    let mut best: Option<(f64, DVec2)> = None;
    for axis in a.axes.into_iter().chain(b.axes) {
        let ((alo, ahi), (blo, bhi)) = (a.project(axis), b.project(axis));
        let overlap = ahi.min(bhi) - alo.max(blo);
        if overlap <= 0.0 {
            return None;
        }
        let dir = if (a.center - b.center).dot(axis) >= 0.0 {
            axis
        } else {
            -axis
        };
        if best.is_none_or(|(d, _)| overlap < d) {
            best = Some((overlap, dir));
        }
    }
    let (depth, dir) = best?;
    let deepest = |corners: [DVec2; 4], sign: f64| {
        corners
            .into_iter()
            .max_by(|p, q| (p.dot(dir) * sign).total_cmp(&(q.dot(dir) * sign)))
    };
    let point = (deepest(a.corners(), -1.0)? + deepest(b.corners(), 1.0)?) / 2.0;
    let share = other.mass / (other.mass + car.spec.mass);
    car.body.pos += flat(dir) * depth * share;
    other.center -= flat(dir) * depth * (1.0 - share);
    let j = impulse(car, dir, point, other.vel, 1.0 / other.mass);
    other.vel -= j / other.mass;
    Some(-j)
}

/// Applies a bouncing, rubbing impulse to the car at ground point `point`,
/// against a body moving at `other_vel`, and returns it.
fn impulse(
    car: &mut Car,
    dir: DVec2,
    point: DVec2,
    other_vel: DVec3,
    other_inv_mass: f64,
) -> DVec3 {
    let body = &mut car.body;
    let (n, p) = (flat(dir), DVec3::new(point.x, body.pos.y, point.y));
    let v = body.point_velocity(p) - other_vel;
    let vn = v.dot(n);
    if vn >= 0.0 {
        return DVec3::ZERO;
    }
    let j = -(1.0 + RESTITUTION) * vn / (body.inverse_mass(p, n) + other_inv_mass);
    let mut total = n * j;
    let slide = (v - n * vn).with_y(0.0);
    if slide.length() > 1e-9 {
        let t = slide.normalize();
        let k = body.inverse_mass(p, t) + other_inv_mass;
        total -= t * (FRICTION * j).min(slide.length() / k);
    }
    body.apply_impulse(total, p);
    total
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{DT, GROUND};
    use crate::{coupe90, Assists, Controls};

    /// The spec's box at the telemetry ground point, flat on the ground.
    fn corners(car: &Car) -> [DVec2; 4] {
        let t = car.telemetry();
        let spec = coupe90();
        let f3 = t.rot * DVec3::NEG_Z;
        let fwd = DVec2::new(f3.x, f3.z).normalize();
        let right = DVec2::new(-fwd.y, fwd.x);
        let center = DVec2::new(t.pos.x, t.pos.z) - fwd * spec.box_offset;
        let (w, l) = (spec.half_extents.x, spec.half_extents.y);
        [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)]
            .map(|(s, f)| center + right * (s * w) + fwd * (f * l))
    }

    #[test]
    fn wall_stops_car() {
        let wall = [Wall {
            a: DVec2::new(-300.0, -30.0),
            b: DVec2::new(300.0, -30.0),
        }];
        for yaw in [0.0, 0.5] {
            let mut car = Car::new(coupe90(), DVec3::ZERO, yaw);
            car.roll(20.0, 2);
            let full = Controls {
                throttle: 1.0,
                ..Default::default()
            };
            let mut hit_at = None;
            for i in 0..240 {
                car.step(DT, &full, &Assists::OFF, &GROUND);
                resolve_static(&mut car, &wall);
                for c in corners(&car) {
                    assert!(c.y >= -30.0 - 1e-6, "yaw {yaw}: corner inside at {c}");
                    if c.y < -30.0 + 1e-3 && hit_at.is_none() {
                        hit_at = Some(i);
                    }
                }
                // The hit takes the speed into the wall away, bar a small bounce.
                if hit_at == Some(i) {
                    assert!(
                        car.telemetry().vel.z > -1.0,
                        "yaw {yaw}: {}",
                        car.telemetry().vel
                    );
                }
            }
            assert!(hit_at.is_some(), "yaw {yaw}: never reached the wall");
        }
    }

    #[test]
    fn slides_along_a_wall() {
        // A building's west face; the car heads slightly right into it.
        let walls = [Wall {
            a: DVec2::new(1.5, 10.0),
            b: DVec2::new(1.5, -80.0),
        }];
        let mut car = Car::new(coupe90(), DVec3::ZERO, -0.1);
        car.roll(15.0, 2);
        let mut touched = false;
        for _ in 0..240 {
            car.step(DT, &Controls::default(), &Assists::OFF, &GROUND);
            resolve_static(&mut car, &walls);
            for c in corners(&car) {
                let inside = c.x > 1.5 + 1e-6 && c.y < 10.0 && c.y > -80.0;
                assert!(!inside, "corner inside at {c}");
                touched |= c.x > 1.5 - 1e-3;
            }
        }
        let t = car.telemetry();
        assert!(touched && t.pos.z < -40.0, "{} {}", t.pos, t.vel);
    }

    #[test]
    fn shoves_another_car() {
        let mut car = Car::new(coupe90(), DVec3::ZERO, 0.0);
        car.roll(10.0, 2);
        let mut other = OtherBox {
            center: DVec3::new(0.0, 0.7, -8.0),
            yaw: 0.0,
            half_extents: DVec2::new(0.9, 2.3),
            vel: DVec3::ZERO,
            mass: 1500.0,
        };
        let mut pushed = DVec3::ZERO;
        for _ in 0..60 {
            car.step(DT, &Controls::default(), &Assists::OFF, &GROUND);
            if let Some(j) = resolve_box(&mut car, &mut other) {
                pushed += j;
            }
            other.center += other.vel * DT;
            let gap = (car.telemetry().pos.z + 0.04 - 2.26) - (other.center.z + 2.3);
            assert!(gap > -1e-6, "overlap {gap}");
        }
        assert!(pushed.z < -5000.0, "{pushed}");
        assert!(other.vel.z < -3.0 && (other.vel.z * other.mass - pushed.z).abs() < 1e-6);
        assert!(car.telemetry().vel.z > other.vel.z - 0.5);
    }
}
