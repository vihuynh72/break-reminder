//! The game program. It draws the world and takes input; the menu-bar app
//! drives it through JSON lines on standard input and output (see `ipc`).
//!
//! Flags: `--hidden` keeps the window hidden until `show` arrives.
//! `--screenshot <path>` saves a frame a few seconds after `ready`, then exits.
//! `--fly` lets the keys move the camera; `--at x,y,z,yaw,pitch` places it
//! (meters, then degrees).

mod camera;
mod ipc;
mod origin;

use bevy::{
    prelude::*,
    render::view::screenshot::{save_to_disk, Screenshot, ScreenshotCaptured},
    window::{PresentMode, WindowLevel, WindowResolution},
    winit::{UpdateMode, WinitSettings},
};
use std::sync::atomic::Ordering::Relaxed;
use std::time::Duration;

#[derive(Resource, Clone, Debug, Default)]
pub struct Args {
    pub hidden: bool,
    pub screenshot: Option<String>,
    pub fly: bool,
    pub at: Option<[f64; 5]>,
}

impl Args {
    fn parse(mut args: impl Iterator<Item = String>) -> Result<Self, String> {
        let mut parsed = Args::default();
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--hidden" => parsed.hidden = true,
                "--fly" => parsed.fly = true,
                "--at" => {
                    let pose = args.next().unwrap_or_default();
                    let numbers: Vec<f64> =
                        pose.split(',').filter_map(|n| n.parse().ok()).collect();
                    parsed.at = Some(
                        numbers
                            .try_into()
                            .map_err(|_| "--at needs x,y,z,yaw,pitch")?,
                    );
                }
                "--screenshot" => {
                    parsed.screenshot = Some(args.next().ok_or("--screenshot needs a path")?);
                }
                other => return Err(format!("unknown flag {other}")),
            }
        }
        Ok(parsed)
    }
}

fn main() -> AppExit {
    let args = Args::parse(std::env::args().skip(1)).unwrap_or_else(|err| {
        eprintln!("pitstop-game: {err}");
        std::process::exit(2);
    });
    // Screenshot runs must not take focus or be throttled while unfocused.
    let shot = args.screenshot.is_some();
    let winit = if shot {
        WinitSettings::continuous()
    } else if args.hidden {
        WinitSettings {
            unfocused_mode: UpdateMode::reactive_low_power(Duration::from_millis(100)),
            ..WinitSettings::game()
        }
    } else {
        WinitSettings::game()
    };

    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: "Pit Stop".into(),
            resolution: WindowResolution::new(1920, 1080).with_scale_factor_override(1.0),
            visible: !args.hidden,
            // Preloading out of sight must not take the keyboard from the user.
            focused: !shot && !args.hidden,
            // An unfocused window opens behind the active app, and macOS stops drawing it.
            window_level: if shot {
                WindowLevel::AlwaysOnTop
            } else {
                WindowLevel::Normal
            },
            present_mode: if shot {
                PresentMode::AutoNoVsync
            } else {
                PresentMode::AutoVsync
            },
            ..default()
        }),
        ..default()
    }))
    .insert_resource(winit)
    .insert_resource(args)
    .add_plugins((ipc::IpcPlugin, origin::OriginPlugin, camera::CameraPlugin))
    .add_systems(Startup, || ipc::WORLD_LOADED.store(true, Relaxed))
    .add_systems(Update, screenshot)
    .run()
}

/// With `--screenshot`, logs the frame rate over the 4 s after `ready`, then
/// saves a frame and exits.
fn screenshot(
    mut commands: Commands,
    args: Res<Args>,
    time: Res<Time<Real>>,
    mut since: Local<Option<(f64, u32)>>,
) {
    let Some(path) = &args.screenshot else { return };
    if !ipc::READY.load(Relaxed) {
        return;
    }
    let now = time.elapsed_secs_f64();
    let (start, frames) = since.get_or_insert((now, 0));
    if *frames == u32::MAX {
        return;
    }
    *frames += 1;
    if now - *start >= 4.0 {
        info!(
            "{:.1} frames per second",
            f64::from(*frames) / (now - *start)
        );
        *frames = u32::MAX;
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(path.clone()))
            .observe(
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
    fn parses_flags() {
        let args = |s: &str| Args::parse(s.split_whitespace().map(String::from));
        let parsed = args("--hidden --screenshot /tmp/a.png --at 1,2.5,-3,90,-10").unwrap();
        assert!(parsed.hidden && !parsed.fly);
        assert_eq!(parsed.screenshot.as_deref(), Some("/tmp/a.png"));
        assert_eq!(parsed.at, Some([1.0, 2.5, -3.0, 90.0, -10.0]));
        assert!(args("--screenshot").is_err());
        assert!(args("--at 1,2,3").is_err());
        assert!(args("--fast").is_err());
    }
}
