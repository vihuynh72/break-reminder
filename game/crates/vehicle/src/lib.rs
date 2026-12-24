//! Vehicle dynamics: drivetrain, tires, suspension and driver helpers.

pub mod assists;
pub mod automatic;
pub mod body;
pub mod car;
pub mod cars;
pub mod clutch;
pub mod collide;
pub mod differential;
pub mod drivetrain;
pub mod engine;
pub mod gearbox;
pub mod input;
pub mod spec;
pub mod suspension;
pub mod tire;
pub mod tune;
pub mod turbo;

#[cfg(test)]
mod crashes;
#[cfg(test)]
mod feel;
#[cfg(test)]
mod maneuvers;
#[cfg(test)]
mod mishaps;
#[cfg(test)]
mod tests;

pub use assists::Assists;
pub use car::{Car, Controls, Telemetry, WheelTelemetry};
pub use pitstop_core::ipc::Level;
pub use spec::{coupe90, CarSpec};
pub use tune::{Stage, Tune};
