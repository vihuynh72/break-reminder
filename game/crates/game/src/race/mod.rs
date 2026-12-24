//! Races: what the game keeps of the one that is on.

mod card;
mod ghost;
mod hud;
mod loader;
mod pins;
#[cfg(test)]
mod proof;

use crate::coach::{Floor, Voice};
use crate::ground::WorldGround;
use bevy::prelude::*;
use pitstop_race::{Board, News, Play};
use pitstop_vehicle::Controls;

pub struct RacePlugin;

impl Plugin for RacePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Racing>()
            .init_resource::<RaceBoard>()
            .init_resource::<CourseGround>()
            .add_message::<RaceNews>()
            .add_plugins((loader::plugin, hud::plugin, card::plugin))
            .add_plugins((pins::plugin, ghost::plugin))
            .add_systems(Update, hush);
    }
}

/// Has the lessons, turns, offers and tips be quiet in a race or a chase.
fn hush(racing: Res<Racing>, mut floor: ResMut<Floor>) {
    floor.ask(Voice::Race, !racing.rules().roam);
}

#[derive(Resource, Default, Deref, DerefMut)]
pub struct Racing(pub Play);

#[derive(Resource, Default, Deref, DerefMut)]
pub struct RaceBoard(pub Board);

/// The ground of the whole course, which the rivals drive on: the world's
/// own comes and goes with the player.
#[derive(Resource, Default)]
pub struct CourseGround(pub Option<WorldGround>);

#[derive(Message)]
pub struct RaceNews(pub News);

/// The controls of a car that waits for the start: both brakes on, which
/// opens an automatic's clutch, so that the engine revs freely.
pub fn on_the_grid(c: Controls) -> Controls {
    Controls {
        brake: 1.0,
        handbrake: true,
        gear: c.gear.filter(|&g| g > 0),
        ..c
    }
}
