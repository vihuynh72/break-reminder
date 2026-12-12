//! For watching play without a window: a strip of pictures, and keys held
//! down on a script.
//!
//! `--shots <folder>` draws off screen, as `--screenshot` does, and saves a
//! picture to `<folder>/<seconds>.png` every `--every <seconds>` (half a
//! second by default) from `ready` until `--shot-after` seconds (4 by
//! default), then exits. Each picture adds a line to `<folder>/shots.txt`:
//! the car's speed, gear, place, heading and steering, the view, and the
//! keys held.
//!
//! `PITSTOP_KEYS` entries `<from>-<to>:<key>` hold a key from `from` to `to`
//! seconds after `ready`, counted in fixed steps, so a run drives the same
//! at any frame rate: `0-4:w,1.5-2.2:a,6-6.1:v`. Keys: the letters, the
//! digits, space, shift, esc, return, up, down, left and right. Entries with one time
//! are typed after `show` instead (see `place`).

use crate::{camera::View, car::Player, ipc, screen::Offscreen, Args};
use bevy::{
    prelude::*,
    render::view::screenshot::{save_to_disk, Screenshot, ScreenshotCaptured},
};
use std::io::Write;
use std::sync::atomic::Ordering::Relaxed;

pub struct FilmPlugin;

impl Plugin for FilmPlugin {
    fn build(&self, app: &mut App) {
        let keys = script(&std::env::var("PITSTOP_KEYS").unwrap_or_default());
        if let Some(dir) = &app.world().resource::<Args>().shots {
            let made = std::fs::create_dir_all(dir)
                .and_then(|()| std::fs::write(format!("{dir}/shots.txt"), ""));
            if let Err(err) = made {
                error!("cannot write pictures to {dir}: {err}");
            }
        }
        app.insert_resource(Script { keys, t: 0.0 })
            .add_systems(FixedPreUpdate, hold.run_if(|| ipc::READY.load(Relaxed)))
            .add_systems(Update, shoot);
    }
}

#[derive(Resource)]
struct Script {
    /// Each key, and from when to when it is held, s after `ready`.
    keys: Vec<(f64, f64, KeyCode)>,
    /// Fixed-step time since `ready`, s.
    t: f64,
}

/// The `<from>-<to>:<key>` entries of `PITSTOP_KEYS`.
fn script(keys: &str) -> Vec<(f64, f64, KeyCode)> {
    keys.split(',')
        .filter_map(|k| {
            let (times, name) = k.trim().split_once(':')?;
            let (from, to) = times.split_once('-')?;
            let key = key(name);
            if key.is_none() {
                warn!("no key called {name}");
            }
            Some((from.parse().ok()?, to.parse().ok()?, key?))
        })
        .collect()
}

pub(crate) fn key(name: &str) -> Option<KeyCode> {
    use KeyCode::*;
    const LETTERS: [KeyCode; 26] = [
        KeyA, KeyB, KeyC, KeyD, KeyE, KeyF, KeyG, KeyH, KeyI, KeyJ, KeyK, KeyL, KeyM, KeyN, KeyO,
        KeyP, KeyQ, KeyR, KeyS, KeyT, KeyU, KeyV, KeyW, KeyX, KeyY, KeyZ,
    ];
    const DIGITS: [KeyCode; 10] = [
        Digit0, Digit1, Digit2, Digit3, Digit4, Digit5, Digit6, Digit7, Digit8, Digit9,
    ];
    Some(match name {
        "space" => Space,
        "shift" => ShiftLeft,
        "esc" => Escape,
        "return" => Enter,
        "up" => ArrowUp,
        "down" => ArrowDown,
        "left" => ArrowLeft,
        "right" => ArrowRight,
        _ => match name.as_bytes() {
            &[c @ b'a'..=b'z'] => LETTERS[usize::from(c - b'a')],
            &[c @ b'0'..=b'9'] => DIGITS[usize::from(c - b'0')],
            _ => return None,
        },
    })
}

/// Holds and lets go of the script's keys, before each fixed step from
/// `ready` reads them.
fn hold(time: Res<Time>, mut script: ResMut<Script>, mut keys: ResMut<ButtonInput<KeyCode>>) {
    let t = script.t;
    for &(_, _, key) in &script.keys {
        let down = script
            .keys
            .iter()
            .any(|&(from, to, k)| k == key && (from..to).contains(&t));
        // Pressed again each step, as losing focus lets every key go.
        if down && !keys.pressed(key) {
            keys.press(key);
        } else if !down {
            keys.release(key);
        }
    }
    script.t += time.delta_secs_f64();
}

/// With `--shots`, saves a picture and a line of the car's state each
/// `--every` seconds, and exits after the one at `--shot-after`.
fn shoot(
    mut commands: Commands,
    args: Res<Args>,
    offscreen: Option<Res<Offscreen>>,
    script: Res<Script>,
    (player, view): (Res<Player>, Res<View>),
    keys: Res<ButtonInput<KeyCode>>,
    mut next: Local<f64>,
) {
    let (Some(dir), Some(offscreen)) = (&args.shots, offscreen) else {
        return;
    };
    let t = script.t;
    if !ipc::READY.load(Relaxed) || t < *next {
        return;
    }
    let every = args.every.unwrap_or(0.5);
    let end = args.shot_after.unwrap_or(4.0);
    *next = if t >= end {
        f64::INFINITY
    } else {
        ((t / every).floor() + 1.0) * every
    };
    let now = &player.now;
    let held: Vec<String> = keys.get_pressed().map(|k| format!("{k:?}")).collect();
    let line = format!(
        "{t:7.2} s  {:5.1} mph  gear {:2}  {:4.0} rpm  at {:7.1} {:5.1} {:7.1}  yaw {:6.1}  steer {:+5.1}  {}  {}\n",
        now.speed / 0.44704,
        now.gear,
        now.rpm,
        now.pos.x,
        now.pos.y,
        now.pos.z,
        player.yaw().to_degrees(),
        now.steer.to_degrees(),
        if view.chase { "chase" } else { "seat" },
        held.join(" "),
    );
    let log = std::fs::OpenOptions::new()
        .append(true)
        .open(format!("{dir}/shots.txt"));
    if let Err(err) = log.and_then(|mut f| f.write_all(line.as_bytes())) {
        error!("cannot log the picture: {err}");
    }
    let mut shot = commands.spawn(Screenshot::image(offscreen.0.clone()));
    shot.observe(save_to_disk(format!("{dir}/{t:07.2}.png")));
    if next.is_infinite() {
        shot.observe(
            |_: On<ScreenshotCaptured>, mut exit: MessageWriter<AppExit>| {
                exit.write(AppExit::Success);
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_keys_to_hold() {
        let keys = script("0-4:w, 1.5-2.2:a,6-6.1:v,2:esc,3-4:shift,1-2:nope,x-2:d,7-8:3");
        assert_eq!(
            keys,
            [
                (0.0, 4.0, KeyCode::KeyW),
                (1.5, 2.2, KeyCode::KeyA),
                (6.0, 6.1, KeyCode::KeyV),
                (3.0, 4.0, KeyCode::ShiftLeft),
                (7.0, 8.0, KeyCode::Digit3),
            ]
        );
        assert!(script("").is_empty());
    }

    #[test]
    fn holds_keys_from_ready_by_the_fixed_clock() {
        let mut app = App::new();
        app.init_resource::<ButtonInput<KeyCode>>()
            .insert_resource(Script {
                keys: script("0-0.05:w,0.05-0.09:w,0.02-0.06:a"),
                t: 0.0,
            })
            .insert_resource(Time::<()>::default())
            .add_systems(Update, hold);
        let mut pressed = Vec::new();
        for _ in 0..8 {
            app.world_mut()
                .resource_mut::<Time>()
                .advance_by(std::time::Duration::from_secs_f64(1.0 / 60.0));
            let t = app.world().resource::<Script>().t;
            app.update();
            let keys = app.world().resource::<ButtonInput<KeyCode>>();
            pressed.push((t, keys.pressed(KeyCode::KeyW), keys.pressed(KeyCode::KeyA)));
        }
        // W held through both its spans without a gap, A for its own.
        let w: Vec<bool> = pressed.iter().map(|p| p.1).collect();
        let a: Vec<bool> = pressed.iter().map(|p| p.2).collect();
        assert_eq!(
            w,
            [true, true, true, true, true, true, false, false],
            "{pressed:?}"
        );
        assert_eq!(
            a,
            [false, false, true, true, false, false, false, false],
            "{pressed:?}"
        );
    }
}
