//! Vehicle dynamics: drivetrain, tires, suspension and driver helpers.

pub mod body;
pub mod clutch;
pub mod differential;
pub mod drivetrain;
pub mod engine;
pub mod gearbox;
pub mod spec;
pub mod suspension;
pub mod tire;
pub mod turbo;

pub use spec::{coupe90, CarSpec};
