//! Engine, tire and wind sound.

mod dsp;
mod engine;
mod synth;

use bevy::prelude::*;

pub struct SoundPlugin;

impl Plugin for SoundPlugin {
    fn build(&self, _app: &mut App) {}
}
