//! People walking a network of paths around the player's car: they come
//! out of doors and gates and go in at others, walk in twos and threes,
//! stand talking and sit, and keep clear of the car. Only the people near
//! the car exist. The same seed and the same drive give the same crowd.
//!
//! Positions are meters on the ground, `[x, z]` as `DVec2`, x east and z
//! south. A yaw of 0 faces north (-z) and positive turns left, as the
//! traffic's does.

mod arrive;
mod net;
mod sim;
mod zone;

pub use net::{Walkways, Way};
pub use sim::{Car, Config, Crowd, Doing, Person, Ride, Seat};

/// Meters walked in a cycle of two steps by a person `height` tall at
/// `speed` m/s: about 0.86 of their height at an easy walk, longer as
/// they hurry.
pub fn stride(height: f64, speed: f64) -> f64 {
    0.86 * height * (speed / 1.35).clamp(0.05, 1.6).powf(0.45)
}
