//! Draws the traffic simulation's vehicles in the world.

// The view that draws from these bodies follows in the next change.
#[allow(dead_code)]
mod body;

use bevy::prelude::*;

pub struct TrafficViewPlugin;

impl Plugin for TrafficViewPlugin {
    fn build(&self, _app: &mut App) {}
}
