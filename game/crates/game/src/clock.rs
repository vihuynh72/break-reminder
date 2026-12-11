//! World time, stepped with the simulation, so signal lamps and traffic read
//! one clock.

use bevy::prelude::*;

/// Seconds of world time since the game started.
#[derive(Resource, Clone, Copy, Debug, Default)]
pub struct WorldClock(pub f64);

pub struct ClockPlugin;

impl Plugin for ClockPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<WorldClock>()
            .add_systems(FixedUpdate, tick);
    }
}

fn tick(mut clock: ResMut<WorldClock>, time: Res<Time>) {
    clock.0 += time.delta_secs_f64();
}
