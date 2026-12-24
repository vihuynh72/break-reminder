//! The lamps: head and tail lamps and the dials' own light on the headlight
//! switch, brake lamps on the brake pedal, reverse lamps in reverse, and
//! turn signals and hazards flashing 85 times a minute.

use super::Player;
use crate::input::Switches;
use bevy::{
    gltf::{GltfExtras, GltfMaterialName},
    prelude::*,
    world_serialization::WorldInstanceReady,
};

#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub enum Lamp {
    Head,
    Tail,
    Brake,
    Reverse,
    Left,
    Right,
    /// The markings and needles of the dials.
    Dial,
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
            ("dial_marking" | "dial_redline" | "needle" | "lcd_bar", _) => Lamp::Dial,
            _ => continue,
        };
        let own = materials.get(handle).cloned().unwrap_or_default();
        commands
            .entity(lens)
            .insert((lamp, MeshMaterial3d(materials.add(own))));
    }
}

/// A pop-up headlamp: the `popup_left` or `popup_right` node, which turns
/// about its local x from its rest by its `open_deg` while the headlights
/// are on, and back when they go off; `share` is how far open it is.
#[derive(Component)]
pub struct Popup {
    rest: Quat,
    open: f32,
    share: f32,
}

/// Seconds a pop-up headlamp takes to rise or fall.
const POPUP_TIME: f32 = 0.7;

pub fn popups(
    ready: On<WorldInstanceReady>,
    children: Query<&Children>,
    nodes: Query<(&Name, &Transform, Option<&GltfExtras>)>,
    mut commands: Commands,
) {
    for node in children.iter_descendants(ready.entity) {
        let Ok((name, at, extras)) = nodes.get(node) else {
            continue;
        };
        if !matches!(name.as_str(), "popup_left" | "popup_right") {
            continue;
        }
        let extras: serde_json::Value = extras
            .and_then(|e| serde_json::from_str(&e.value).ok())
            .unwrap_or_default();
        let open = extras["open_deg"].as_f64().unwrap_or_default() as f32;
        commands.entity(node).insert(Popup {
            rest: at.rotation,
            open: open.to_radians(),
            share: 0.0,
        });
    }
}

/// How far a pop-up `open` rad wide has turned at `share` of its way,
/// easing in and out like a motor.
fn popup_angle(open: f32, share: f32) -> f32 {
    let s = share.clamp(0.0, 1.0);
    open * s * s * (3.0 - 2.0 * s)
}

pub fn raise(
    time: Res<Time>,
    switches: Res<Switches>,
    mut popups: Query<(&mut Popup, &mut Transform)>,
) {
    let step = time.delta_secs() / POPUP_TIME;
    for (mut popup, mut transform) in &mut popups {
        let goal = f32::from(u8::from(switches.headlights));
        let share = popup.share + (goal - popup.share).clamp(-step, step);
        if share != popup.share {
            popup.share = share;
            transform.rotation = popup.rest * Quat::from_rotation_x(popup_angle(popup.open, share));
        }
    }
}

/// Which lamps are lit, `flashing` seconds after a signal came on.
pub fn lit(lamp: Lamp, s: &Switches, braking: bool, reversing: bool, flashing: f32) -> bool {
    let flash = (flashing * FLASHES / 60.0).fract() < 0.5;
    match lamp {
        Lamp::Head | Lamp::Tail | Lamp::Dial => s.headlights,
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
        // The night's exposure more than doubles these, and past 2.5 or so the tone
        // curve turns red to orange and amber to cream; white suits headlamps.
        let color = match lamp {
            Lamp::Head => LinearRgba::rgb(4.0, 3.9, 3.6),
            Lamp::Tail => LinearRgba::rgb(0.5, 0.01, 0.005),
            Lamp::Brake => LinearRgba::rgb(1.0, 0.0, 0.0),
            Lamp::Reverse => LinearRgba::rgb(1.5, 1.5, 1.5),
            Lamp::Left | Lamp::Right => LinearRgba::rgb(1.2, 0.2, 0.0),
            // Its own color, dimly.
            Lamp::Dial => materials
                .get(handle)
                .map_or(LinearRgba::BLACK, |m| m.base_color.to_linear() * 0.35),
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
    fn popups_ease_open_and_shut() {
        let open = 60f32.to_radians();
        assert_eq!(popup_angle(open, 0.0), 0.0);
        assert!((popup_angle(open, 1.0) - open).abs() < 1e-6);
        assert!((popup_angle(open, 0.5) - open / 2.0).abs() < 1e-6);
        assert!(popup_angle(open, 0.1) < open * 0.1);
    }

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
