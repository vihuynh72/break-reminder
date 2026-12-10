//! A rigid body in world space.

use glam::{DQuat, DVec3};

#[derive(Debug, Clone)]
pub struct Body {
    /// Center of mass, m.
    pub pos: DVec3,
    pub rot: DQuat,
    pub vel: DVec3,
    /// Angular velocity in world axes, rad/s.
    pub spin: DVec3,
    pub mass: f64,
    /// Principal moments in body axes, kg·m².
    pub inertia: DVec3,
}

impl Body {
    pub fn point_velocity(&self, at: DVec3) -> DVec3 {
        self.vel + self.spin.cross(at - self.pos)
    }

    /// Angular velocity change from an angular impulse given in world axes.
    fn turn(&self, angular: DVec3) -> DVec3 {
        self.rot * ((self.rot.inverse() * angular) / self.inertia)
    }

    /// How freely the point `at` moves along `dir` under an impulse: 1/kg.
    pub fn inverse_mass(&self, at: DVec3, dir: DVec3) -> f64 {
        let r = at - self.pos;
        1.0 / self.mass + dir.dot(self.turn(r.cross(dir)).cross(r))
    }

    pub fn apply_impulse(&mut self, impulse: DVec3, at: DVec3) {
        self.vel += impulse / self.mass;
        self.spin += self.turn((at - self.pos).cross(impulse));
    }

    /// Semi-implicit Euler: velocities first, then pose from the new velocities.
    pub fn integrate(&mut self, dt: f64, force: DVec3, torque: DVec3) {
        self.vel += force / self.mass * dt;
        let w = self.rot.inverse() * self.spin;
        let gyro = self.rot * w.cross(self.inertia * w);
        self.spin += self.turn((torque - gyro) * dt);
        self.pos += self.vel * dt;
        self.rot = (DQuat::from_scaled_axis(self.spin * dt) * self.rot).normalize();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn body() -> Body {
        Body {
            pos: DVec3::ZERO,
            rot: DQuat::from_rotation_y(0.3),
            vel: DVec3::ZERO,
            spin: DVec3::ZERO,
            mass: 1000.0,
            inertia: DVec3::new(2000.0, 2500.0, 500.0),
        }
    }

    #[test]
    fn falls_under_gravity() {
        let mut b = body();
        for _ in 0..600 {
            b.integrate(
                1.0 / 600.0,
                DVec3::new(0.0, -9.81 * b.mass, 0.0),
                DVec3::ZERO,
            );
        }
        assert!((b.vel.y + 9.81).abs() < 1e-9);
        assert!((b.pos.y + 4.905).abs() < 0.01, "{}", b.pos);
    }

    #[test]
    fn impulse_off_center_spins() {
        let mut b = body();
        b.rot = DQuat::IDENTITY;
        b.apply_impulse(DVec3::new(0.0, 0.0, -1000.0), DVec3::new(1.0, 0.0, 0.0));
        assert!((b.vel - DVec3::new(0.0, 0.0, -1.0)).length() < 1e-12);
        // 1,000 N·s at 1 m about the yaw axis.
        assert!(
            (b.spin - DVec3::new(0.0, 0.4, 0.0)).length() < 1e-12,
            "{}",
            b.spin
        );
        let v = b.point_velocity(DVec3::new(1.0, 0.0, 0.0));
        assert!((v - DVec3::new(0.0, 0.0, -1.4)).length() < 1e-12, "{v}");
    }

    #[test]
    fn spins_steadily_about_a_principal_axis() {
        let mut b = body();
        b.spin = b.rot * DVec3::new(0.0, 2.0, 0.0);
        let start = b.rot;
        for _ in 0..600 {
            b.integrate(1.0 / 600.0, DVec3::ZERO, DVec3::ZERO);
        }
        assert!((b.spin.length() - 2.0).abs() < 1e-9);
        let turned = (start.inverse() * b.rot).to_scaled_axis();
        assert!(
            (turned - DVec3::new(0.0, 2.0, 0.0)).length() < 1e-6,
            "{turned}"
        );
    }
}
