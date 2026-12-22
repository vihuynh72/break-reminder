//! Where the car was left: written when it is parked and on every way out of
//! the game, read at the start.

use crate::car::Player;
use bevy::prelude::*;
use pitstop_core::save::{self, SaveFile};
use std::path::PathBuf;

const VERSION: u32 = 1;

/// `~/Library/Application Support/Pit Stop/save.json`, or `PITSTOP_SAVE`, so
/// test runs leave the player's save alone; under `cargo test`, a scratch file.
fn path() -> PathBuf {
    if cfg!(test) {
        return std::env::temp_dir().join(format!("pitstop-test-{}/save.json", std::process::id()));
    }
    std::env::var_os("PITSTOP_SAVE").map_or_else(
        || {
            let home = PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
            home.join("Library/Application Support/Pit Stop/save.json")
        },
        PathBuf::from,
    )
}

/// The save, if there is one.
pub fn load() -> Option<SaveFile> {
    match save::load(&path()) {
        Ok(found) => found,
        Err(err) => {
            warn!("ignoring the save at {}: {err}", path().display());
            None
        }
    }
}

pub fn store(player: &Player) {
    let file = SaveFile {
        version: VERSION,
        car: player.entry.id.clone(),
        paint: player.paint,
        app_car: player.app_car.clone(),
        pos: player.now.pos.to_array(),
        yaw: player.yaw(),
        gear: player.now.gear,
        odometer_m: player.odometer,
        cockpit: player.cockpit,
        learned: Some(player.learned),
        driven_at: player.driven_at,
    };
    if let Err(err) = save::store(&path(), &file) {
        error!("could not save to {}: {err}", path().display());
    }
}

/// Runs before the shell exits the process, whatever asked it to.
pub fn on_exit(mut exits: MessageReader<AppExit>, player: Res<Player>) {
    if exits.read().next().is_some() {
        store(&player);
    }
}
