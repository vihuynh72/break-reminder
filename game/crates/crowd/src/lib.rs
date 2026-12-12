//! People walking a network of paths around the player's car.
//!
//! Positions are meters on the ground, `[x, z]` as `DVec2`, x east and z
//! south.

mod net;

pub use net::{Walkways, Way};
