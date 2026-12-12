//! The car as people see it: its box, and where it will be in the next
//! few seconds.

use crate::Car;
use glam::DVec2;

/// Seconds of a moving car's travel that people keep out of.
const AHEAD: f64 = 2.5;
/// How far clear of a moving car's side people stand, m.
const CLEAR: f64 = 0.9;
/// Below this a car is standing, m/s.
const PARKED: f64 = 0.3;

/// The car's box and where it will be in the next few seconds.
pub(crate) struct Zone {
    pub(crate) at: DVec2,
    pub(crate) ahead: DVec2,
    pub(crate) right: DVec2,
    pub(crate) half: DVec2,
    pub(crate) speed: f64,
}

impl Zone {
    pub(crate) fn of(car: &Car) -> Zone {
        let ahead = DVec2::new(-car.yaw.sin(), -car.yaw.cos());
        Zone {
            at: car.pos,
            ahead,
            right: ahead.perp(),
            half: car.half,
            speed: car.speed,
        }
    }

    /// `p` across and along the car.
    pub(crate) fn local(&self, p: DVec2) -> DVec2 {
        let d = p - self.at;
        DVec2::new(d.dot(self.right), d.dot(self.ahead))
    }

    pub(crate) fn world(&self, l: DVec2) -> DVec2 {
        self.right * l.x + self.ahead * l.y
    }

    /// How far `p` is from the car's box; 0 inside.
    pub(crate) fn gap(&self, p: DVec2) -> f64 {
        (self.local(p).abs() - self.half).max(DVec2::ZERO).length()
    }

    /// How far right of the car `p` is, if it lies where the moving car
    /// will be within `AHEAD` seconds.
    pub(crate) fn in_way(&self, p: DVec2) -> Option<f64> {
        if self.speed.abs() <= PARKED {
            return None;
        }
        let l = self.local(p);
        let reach = self.half.y + 0.6;
        let run = self.speed * AHEAD;
        let (back, front) = (-reach + run.min(0.0), reach + run.max(0.0));
        (l.x.abs() < self.half.x + CLEAR && l.y > back && l.y < front).then_some(l.x)
    }

    /// `want` turned to go round the car's box, `berth` meters off, rather
    /// than into it, or out of it for someone the car has come up against.
    pub(crate) fn round(&self, p: DVec2, want: DVec2, side: f64, berth: f64) -> DVec2 {
        let l = self.local(p);
        let grown = self.half + berth;
        let out = l - l.clamp(-grown, grown);
        if out == DVec2::ZERO {
            let depth = grown - l.abs();
            let across = depth.x < depth.y;
            let face = if across {
                DVec2::new(l.x.signum(), 0.0)
            } else {
                DVec2::new(0.0, l.y.signum())
            };
            return self.world(face);
        }
        let gap = out.length();
        let normal = self.world(out / gap);
        let into = want.dot(normal);
        if gap > 0.65 + berth || into >= 0.0 {
            return want;
        }
        let slid = want - normal * into;
        let pace = want.length();
        if slid.length() < 0.2 * pace {
            return normal.perp() * side * pace;
        }
        slid.normalize() * pace
    }
}
