//! The lamps: head and tail lamps on the headlight switch, brake lamps on
//! the brake pedal, reverse lamps in reverse, and turn signals and hazards
//! flashing 85 times a minute.

use super::Player;
use crate::input::Switches;
use bevy::{gltf::GltfMaterialName, prelude::*, world_serialization::WorldInstanceReady};

#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub enum Lamp {
    Head,
    Tail,
    Brake,
    Reverse,
    Left,
    Right,
}

/// Flashes a minute; the law allows 60 to 120.
pub const FLASHES: f32 = 85.0;

/// Gives each lamp its own material, to light it on its own.
pub fn tag(
    ready: On<WorldInstanceReady>,
    children: Query<&Children>,
    lenses: Query<(
        &GltfMaterialName,
        &MeshMaterial3d<StandardMaterial>,
        &ChildOf,
    )>,
    names: Query<&Name>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut commands: Commands,
) {
    for lens in children.iter_descendants(ready.entity) {
        let Ok((material, MeshMaterial3d(handle), parent)) = lenses.get(lens) else {
            continue;
        };
        let node = names.get(parent.parent()).map(Name::as_str);
        let lamp = match (material.0.as_str(), node) {
            ("lamp_head", _) => Lamp::Head,
            ("lamp_tail", _) => Lamp::Tail,
            ("lamp_brake", _) => Lamp::Brake,
            ("lamp_reverse", _) => Lamp::Reverse,
            ("lamp_turn", Ok("lights_turn_left")) => Lamp::Left,
            ("lamp_turn", _) => Lamp::Right,
            _ => continue,
        };
        let own = materials.get(handle).cloned().unwrap_or_default();
        commands
            .entity(lens)
            .insert((lamp, MeshMaterial3d(materials.add(own))));
    }
}

/// Which lamps are lit, `flashing` seconds after a signal came on.
pub fn lit(lamp: Lamp, s: &Switches, braking: bool, reversing: bool, flashing: f32) -> bool {
    let flash = (flashing * FLASHES / 60.0).fract() < 0.5;
    match lamp {
        Lamp::Head | Lamp::Tail => s.headlights,
        Lamp::Brake => braking,
        Lamp::Reverse => reversing,
        Lamp::Left => (s.signal_left || s.hazards) && flash,
        Lamp::Right => (s.signal_right || s.hazards) && flash,
    }
}

pub fn glow(
    time: Res<Time>,
    player: Res<Player>,
    switches: Res<Switches>,
    mut since: Local<Option<f32>>,
    lamps: Query<(&Lamp, &MeshMaterial3d<StandardMaterial>)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let s = *switches;
    let now = time.elapsed_secs();
    // A flasher lights at once when switched on.
    let start = if s.signal_left || s.signal_right || s.hazards {
        *since.get_or_insert(now)
    } else {
        *since = None;
        now
    };
    let braking = player.controls.brake > 0.05;
    for (&lamp, MeshMaterial3d(handle)) in &lamps {
        // Near 1.5 the color holds; brighter turns white, which suits headlamps.
        let color = match lamp {
            Lamp::Head => LinearRgba::rgb(4.0, 3.9, 3.6),
            Lamp::Tail => LinearRgba::rgb(0.5, 0.01, 0.005),
            Lamp::Brake => LinearRgba::rgb(3.0, 0.05, 0.02),
            Lamp::Reverse => LinearRgba::rgb(1.5, 1.5, 1.5),
            Lamp::Left | Lamp::Right => LinearRgba::rgb(3.0, 1.0, 0.0),
        };
        let on = lit(lamp, &s, braking, player.now.gear == -1, now - start);
        let emissive = if on { color } else { LinearRgba::BLACK };
        if let Some(mut material) = materials.get_mut(handle) {
            if material.emissive != emissive {
                material.emissive = emissive;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signals_flash_from_the_moment_they_are_switched_on() {
        let left = Switches {
            signal_left: true,
            ..default()
        };
        let lit_at = |lamp, s: &Switches, t| lit(lamp, s, false, false, t);
        assert!(lit_at(Lamp::Left, &left, 0.0) && !lit_at(Lamp::Right, &left, 0.0));
        // Off for the second half of each 0.71 s flash.
        let period = 60.0 / FLASHES;
        assert!(!lit_at(Lamp::Left, &left, period * 0.75));
        assert!(lit_at(Lamp::Left, &left, period * 1.25));
        let hazards = Switches {
            hazards: true,
            ..default()
        };
        assert!(lit_at(Lamp::Left, &hazards, 0.1) && lit_at(Lamp::Right, &hazards, 0.1));
        // Tail lamps with the headlights; brake and reverse lamps on their own.
        let night = Switches {
            headlights: true,
            ..default()
        };
        assert!(lit(Lamp::Tail, &night, false, false, 0.0));
        assert!(!lit(Lamp::Brake, &night, false, false, 0.0));
        assert!(lit(Lamp::Brake, &left, true, false, 0.0));
        assert!(lit(Lamp::Reverse, &left, false, true, 0.0));
    }
}
