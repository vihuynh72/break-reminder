//! The materials the game draws with: what each hands its shader, and the
//! engine's plugin for it. The compiler makes the engine's systems anew for
//! every material, in the crate that adds its plugin: here, so that a change
//! to the game does not make them again. A new material belongs here too; its
//! shader stays in the game, beside what fills it.

pub mod cars;
pub mod effects;
pub mod facade;
pub mod glow;
pub mod ground;
pub mod horizon;
pub mod lamps;
pub mod trees;
