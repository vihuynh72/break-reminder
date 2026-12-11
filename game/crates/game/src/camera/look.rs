//! Where the player looks, apart from where the car points. The pointer
//! turns the look; it stays where it was left while the car stands, and
//! once the car drives on and the pointer has rested a while, it comes back
//! ahead.

use super::{wrap, Spring};
use bevy::math::DVec3;

/// How far the look turns: yaw either way, or all the way round, and pitch
/// down and up, rad.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reach {
    pub yaw: Option<f64>,
    pub down: f64,
    pub up: f64,
}

/// From the seat the head turns past the shoulders, never round through the seat.
pub const SEAT: Reach = Reach {
    yaw: Some(150f64.to_radians()),
    down: 35f64.to_radians(),
    up: 30f64.to_radians(),
};
/// The chase camera circles the car, from a little below its eye line to
/// well above the roof.
pub const ORBIT: Reach = Reach {
    yaw: None,
    down: 40f64.to_radians(),
    up: 12f64.to_radians(),
};

/// Seconds the pointer rests before the look comes back ahead.
const REST: f64 = 2.0;
/// Speeds over which the return grows from nothing to full, m/s: it never
/// turns the look at a standstill or backing up, and only gently creeping.
const CREEP: f64 = 1.0;
const CRUISE: f64 = 8.0;
/// Rate of the return at full strength, rad/s: back ahead in about 1.5 s.
const RETURN: f64 = 3.5;
/// Time constant that smooths the pointer's steps, s.
const SMOOTH: f64 = 0.03;

/// Past this yaw the head leans into a shoulder check, rad.
const LEAN_FROM: f64 = 60f64.to_radians();
/// How far the head has leant at the end of a shoulder check, m: out
/// toward the driver's window (the seat is on the left), in across the
/// cabin, and forward off the headrest.
const LEAN_OUT: f64 = 0.08;
const LEAN_IN: f64 = 0.12;
const LEAN_FORWARD: f64 = 0.05;
/// The head stays within this far of the eye, m, short of the door and
/// pillar, the middle of the cabin, the windscreen and the headrest. It
/// never rises toward the roof.
const BOX_OUT: f64 = 0.1;
const BOX_IN: f64 = 0.15;
const BOX_FORWARD: f64 = 0.1;
const BOX_BACK: f64 = 0.06;

#[derive(Clone, Copy, Debug, Default)]
pub struct Gaze {
    /// The look asked for, rad: yaw positive left, pitch positive up.
    yaw: Spring,
    pitch: Spring,
    /// The look shown, `SMOOTH` behind the one asked for.
    shown: (f64, f64),
    /// Seconds since the pointer last moved.
    rest: f64,
}

impl Gaze {
    /// Turns the look by `yaw` and `pitch`, rad, within `reach`.
    pub fn turn(&mut self, yaw: f64, pitch: f64, reach: Reach) {
        if yaw != 0.0 || pitch != 0.0 {
            self.set(self.yaw.x + yaw, self.pitch.x + pitch, reach);
            self.rest = 0.0;
        }
    }

    /// Holds the look at `yaw` and `pitch`, rad, within `reach`.
    pub fn hold(&mut self, yaw: f64, pitch: f64, reach: Reach) {
        self.set(yaw, pitch, reach);
        self.shown = (self.yaw.x, self.pitch.x);
        self.rest = 0.0;
    }

    fn set(&mut self, yaw: f64, pitch: f64, reach: Reach) {
        let yaw = reach.yaw.map_or(wrap(yaw), |most| yaw.clamp(-most, most));
        self.yaw = Spring::at(yaw);
        self.pitch = Spring::at(pitch.clamp(-reach.down, reach.up));
    }

    /// Moves on `dt` s with the car going forward at `speed` m/s, and
    /// returns the look to show: yaw and pitch, rad.
    pub fn step(&mut self, speed: f64, dt: f64) -> (f64, f64) {
        self.rest += dt;
        let pull = RETURN * ((speed - CREEP) / (CRUISE - CREEP)).clamp(0.0, 1.0);
        if self.rest >= REST && pull > 0.0 {
            self.yaw.turn(0.0, pull, dt);
            self.pitch.step(0.0, pull, dt);
        }
        let k = 1.0 - (-dt / SMOOTH).exp();
        self.shown.0 += wrap(self.yaw.x - self.shown.0) * k;
        self.shown.1 += (self.pitch.x - self.shown.1) * k;
        self.shown
    }
}

/// Where the driver's head sits off the eye, in the car's frame (x right,
/// y up, z back), for a look `yaw` rad round and `give` from the car's pull:
/// leaning into a shoulder check, and never out of its box.
pub fn head(yaw: f64, give: DVec3) -> DVec3 {
    let most = SEAT.yaw.unwrap_or(std::f64::consts::PI);
    let t = ((yaw.abs() - LEAN_FROM) / (most - LEAN_FROM)).clamp(0.0, 1.0);
    let s = t * t * (3.0 - 2.0 * t);
    let side = if yaw > 0.0 { -LEAN_OUT } else { LEAN_IN };
    let at = give + DVec3::new(side * s, 0.0, -LEAN_FORWARD * s);
    DVec3::new(
        at.x.clamp(-BOX_OUT, BOX_IN),
        0.0,
        at.z.clamp(-BOX_FORWARD, BOX_BACK),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::PI;

    const DT: f64 = 1.0 / 60.0;

    #[test]
    fn look_stops_at_its_limits_and_wraps_round_the_car() {
        let mut gaze = Gaze::default();
        gaze.turn(4.0, 2.0, SEAT);
        assert_eq!((gaze.yaw.x, gaze.pitch.x), (SEAT.yaw.unwrap(), SEAT.up));
        gaze.turn(-9.0, -3.0, SEAT);
        assert_eq!((gaze.yaw.x, gaze.pitch.x), (-SEAT.yaw.unwrap(), -SEAT.down));
        // Round the car it keeps going, the short way being through behind.
        let mut gaze = Gaze::default();
        for _ in 0..9 {
            gaze.turn(0.5, 0.0, ORBIT);
            assert!(gaze.yaw.x > -PI && gaze.yaw.x <= PI);
        }
        assert!((gaze.yaw.x - wrap(4.5)).abs() < 1e-12);
        // Turning on past straight behind, the view keeps turning the same way.
        let mut gaze = Gaze::default();
        gaze.turn(3.0, 0.0, ORBIT);
        let mut shown = (0..60).map(|_| gaze.step(0.0, DT).0).last().unwrap();
        for _ in 0..30 {
            gaze.turn(0.05, 0.0, ORBIT);
            let next = gaze.step(0.0, DT).0;
            assert!(
                (0.0..0.1).contains(&wrap(next - shown)),
                "{shown} to {next}"
            );
            shown = next;
        }
        assert!(wrap(shown - 4.5).abs() < 0.1, "{shown}");
    }

    #[test]
    fn look_follows_the_pointer_without_lag_to_feel() {
        let mut gaze = Gaze::default();
        gaze.turn(1.0, 0.0, SEAT);
        let frames = (0..).take_while(|_| gaze.step(10.0, DT).0 < 0.95).count();
        assert!(frames <= 6, "{frames}");
    }

    /// The yaw over `seconds` after the look was turned 1 rad left, with
    /// the car at `speed`.
    fn after_a_look(speed: f64, seconds: f64) -> Vec<f64> {
        let mut gaze = Gaze::default();
        gaze.turn(1.0, -0.3, SEAT);
        (0..(seconds / DT) as usize)
            .map(|_| gaze.step(speed, DT).0)
            .collect()
    }

    #[test]
    fn look_comes_back_ahead_only_while_driving_on() {
        let yaw = after_a_look(10.0, 6.0);
        let at = |t: f64| yaw[(t / DT) as usize - 1];
        // It waits, then eases back ahead without passing it.
        assert!((at(REST) - 1.0).abs() < 1e-3, "{}", at(REST));
        assert!(
            at(REST + 0.3) < 0.98 && at(REST + 0.3) > 0.7,
            "{}",
            at(REST + 0.3)
        );
        assert!(at(REST + 2.0) < 0.05, "{}", at(REST + 2.0));
        assert!(yaw.iter().all(|&y| y > -0.01));
        // Stopped, backing up or barely creeping, it stays where it was left.
        for speed in [0.0, -3.0, CREEP] {
            assert!(after_a_look(speed, 10.0).last().unwrap() > &0.999);
        }
        // Slow, it comes back more gently.
        let slow = after_a_look(4.0, REST + 1.0);
        assert!(slow.last().unwrap() > &at(REST + 1.0));
    }

    #[test]
    fn head_leans_into_a_shoulder_check_inside_its_box() {
        assert_eq!(head(0.3, DVec3::ZERO), DVec3::ZERO);
        let left = head(SEAT.yaw.unwrap(), DVec3::ZERO);
        let right = head(-SEAT.yaw.unwrap(), DVec3::ZERO);
        assert!(left.x < -0.07 && right.x > 0.1 && left.z < -0.04 && right.z < -0.04);
        for k in -20..=20 {
            let yaw = f64::from(k) * 0.15;
            for give in [-0.06, 0.0, 0.06] {
                let h = head(yaw, DVec3::new(give, 0.0, give));
                assert!((-BOX_OUT..=BOX_IN).contains(&h.x), "{h}");
                assert!(
                    (-BOX_FORWARD..=BOX_BACK).contains(&h.z) && h.y == 0.0,
                    "{h}"
                );
            }
        }
    }
}
