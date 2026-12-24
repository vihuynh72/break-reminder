//! The game program. It draws the world and takes input; the menu-bar app
//! drives it through JSON lines on standard input and output (see `ipc`).
//!
//! Flags: `--hidden` keeps the window hidden until `show` arrives.
//! `--screenshot <path>` saves a frame a few seconds after `ready`, then exits.
//! `--fly` lets the keys move the camera; `--at x,y,z,yaw,pitch` places it
//! (meters, then degrees). `--pack <dir>` draws that map pack instead of the
//! installed one. `--chase` and `--driver` start with the chase camera or the
//! driver's view; `--look yaw,pitch` holds the look turned that far (degrees,
//! left and up). `--autodrive` lets the car drive itself. `--shot-after
//! <seconds>` takes the screenshot that long after `ready` instead of 4 s.
//! `--quality low|medium|high` draws at that cost until the app says otherwise.
//! `--size <width>x<height>[@<scale>]` sizes the window, or the picture drawn
//! off screen, in pixels; 1920x1080 by default, and for `--bench` the main
//! display's. Off screen, the scale is the pixels per point of the screen it
//! stands for, by default this Mac's. `--bench <seconds>` drives itself
//! off screen and logs how long frames take (see `bench`).
//! `--time HH:MM` starts at that time of today in San José instead of now.
//! `--goto <query>` and `--search <query>`: see `gps`. `--shots <folder>
//! --every <seconds>`: see `film`. `--warm` loads as a break at the main
//! display's size would, off screen and silent, and exits at `ready`
//! without saving, so the pipelines the next break needs are in the
//! system's shader cache (see `startup`). It exits 0 at `ready` and 4 if
//! it is told to quit, or its input closes, before then. With `--strict` a
//! run that made any pipeline after `ready` exits 9 when it ends, and a
//! command to an entity already gone ends it (see `late_command`).

mod autodrive;
mod bench;
mod camera;
mod car;
mod clock;
mod coach;
mod effects;
mod film;
mod firsts;
mod gps;
mod ground;
mod hud;
mod input;
mod ipc;
mod menu;
mod minimap;
mod notch;
mod origin;
mod place;
#[allow(dead_code)] // the lanes that race come on top of these types
mod race;
mod rescue;
mod route;
mod save;
mod screen;
mod session;
mod sound;
mod startup;
#[allow(dead_code)] // the other real cars come on top of these types
mod step;
mod street_names;
mod traffic_view;
mod world;

use bevy::{
    ecs::{
        error::{self, ErrorContext},
        world::error::EntityMutableFetchError,
    },
    prelude::*,
    render::{
        settings::{Backends, WgpuSettings},
        view::screenshot::{save_to_disk, Screenshot, ScreenshotCaptured},
        RenderPlugin,
    },
    window::WindowResolution,
    winit::WinitSettings,
};
use std::sync::atomic::Ordering::Relaxed;

#[derive(Resource, Clone, Debug, Default)]
pub struct Args {
    pub hidden: bool,
    pub screenshot: Option<String>,
    pub fly: bool,
    pub at: Option<[f64; 5]>,
    pub pack: Option<std::path::PathBuf>,
    pub chase: bool,
    pub driver: bool,
    pub look: Option<[f64; 2]>,
    pub autodrive: bool,
    pub shot_after: Option<f64>,
    pub quality: pitstop_core::ipc::Quality,
    pub size: [u32; 2],
    pub scale: Option<f32>,
    pub bench: Option<f64>,
    pub goto: Option<String>,
    pub search: Option<String>,
    pub shots: Option<String>,
    pub every: Option<f64>,
    /// `--time HH:MM`, in hours.
    pub time: Option<f64>,
    /// `--car <id>`: drive that car from the catalogue.
    pub car: Option<String>,
    pub warm: bool,
    /// `--strict`: the run ends in failure if it made any pipeline after
    /// `ready`, a frame frozen the first time something is drawn.
    pub strict: bool,
}

impl Args {
    /// The flags in `args`; a timing or a warm-up given no `--size` stands
    /// for `display`, the main display's pixels and pixels per point, when
    /// it is known.
    fn parse(
        mut args: impl Iterator<Item = String>,
        display: impl FnOnce() -> Option<([u32; 2], f32)>,
    ) -> Result<Self, String> {
        let mut parsed = Args {
            size: [1920, 1080],
            ..default()
        };
        let mut sized = false;
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--hidden" => parsed.hidden = true,
                "--warm" => parsed.warm = true,
                "--strict" => parsed.strict = true,
                "--fly" => parsed.fly = true,
                "--chase" => parsed.chase = true,
                "--driver" => parsed.driver = true,
                "--look" => {
                    let look = args.next().unwrap_or_default();
                    let numbers: Vec<f64> =
                        look.split(',').filter_map(|n| n.parse().ok()).collect();
                    parsed.look = Some(numbers.try_into().map_err(|_| "--look needs yaw,pitch")?);
                }
                "--autodrive" => parsed.autodrive = true,
                "--shot-after" => {
                    let seconds = args.next().and_then(|s| s.parse().ok());
                    parsed.shot_after = Some(seconds.ok_or("--shot-after needs seconds")?);
                }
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
                "--quality" => {
                    let level = format!("\"{}\"", args.next().unwrap_or_default());
                    parsed.quality = serde_json::from_str(&level)
                        .map_err(|_| "--quality needs low, medium or high")?;
                }
                "--size" => {
                    sized = true;
                    let arg = args.next().unwrap_or_default();
                    let (size, scale) = arg
                        .split_once('@')
                        .map_or((&*arg, None), |(a, b)| (a, Some(b)));
                    let numbers: Vec<u32> =
                        size.split('x').filter_map(|n| n.parse().ok()).collect();
                    let bad = "--size needs <width>x<height>[@<scale>]";
                    parsed.size = numbers
                        .try_into()
                        .ok()
                        .filter(|s: &[u32; 2]| s.iter().all(|&n| n > 0))
                        .ok_or(bad)?;
                    parsed.scale = match scale {
                        None => None,
                        Some(s) => Some(s.parse().ok().filter(|&s: &f32| s > 0.0).ok_or(bad)?),
                    };
                }
                "--bench" => {
                    let seconds = args.next().and_then(|s| s.parse().ok());
                    parsed.bench = Some(seconds.ok_or("--bench needs seconds")?);
                    parsed.autodrive = true;
                }
                "--screenshot" => {
                    parsed.screenshot = Some(args.next().ok_or("--screenshot needs a path")?);
                }
                "--goto" => parsed.goto = Some(args.next().ok_or("--goto needs a place")?),
                "--search" => parsed.search = Some(args.next().ok_or("--search needs text")?),
                "--shots" => parsed.shots = Some(args.next().ok_or("--shots needs a folder")?),
                "--every" => {
                    let seconds = args.next().and_then(|s| s.parse().ok());
                    parsed.every = Some(
                        seconds
                            .filter(|&s| s > 0.0)
                            .ok_or("--every needs seconds")?,
                    );
                }
                "--time" => {
                    let time = args.next().unwrap_or_default();
                    let numbers = time
                        .split_once(':')
                        .and_then(|(h, m)| Some((h.parse::<u32>().ok()?, m.parse::<u32>().ok()?)));
                    let (hour, minute) = numbers
                        .filter(|&(h, m)| h < 24 && m < 60)
                        .ok_or("--time needs HH:MM")?;
                    parsed.time = Some(f64::from(hour) + f64::from(minute) / 60.0);
                }
                "--car" => parsed.car = Some(args.next().ok_or("--car needs a car's id")?),
                "--pack" => {
                    parsed.pack = Some(args.next().ok_or("--pack needs a directory")?.into())
                }
                other => return Err(format!("unknown flag {other}")),
            }
        }
        if (parsed.bench.is_some() || parsed.warm) && !sized {
            if let Some((size, scale)) = display() {
                (parsed.size, parsed.scale) = (size, Some(scale));
            }
        }
        Ok(parsed)
    }

    /// Whether the picture goes into an image instead of the window.
    pub fn offscreen(&self) -> bool {
        self.screenshot.is_some() || self.bench.is_some() || self.shots.is_some() || self.warm
    }
}

fn main() -> AppExit {
    fn fail(err: String) -> ! {
        eprintln!("pitstop-game: {err}");
        std::process::exit(2);
    }
    startup::mark("main");
    let args =
        Args::parse(std::env::args().skip(1), bench::main_display).unwrap_or_else(|err| fail(err));
    // A fly camera shows no cockpit, so its runs make fewer shaders than
    // the count a break's start is checked against.
    let (quality, checked) = (args.quality, args.offscreen() && !args.fly);
    let source = world::source(args.pack.as_deref()).unwrap_or_else(|err| fail(err));
    // Runs drawn off screen keep the window out of sight and must not be
    // throttled while it is; a hidden game loads at full speed, then rests
    // (see `ipc`).
    let shot = args.offscreen();
    let winit = if shot || args.hidden {
        WinitSettings::continuous()
    } else {
        WinitSettings::game()
    };

    let mut app = App::new();
    if !args.strict {
        app.set_error_handler(late_command);
    }
    // `assets` sits in the game's app bundle, in Contents/Resources beside
    // its Contents/MacOS, or else in the repo.
    let exe = std::env::current_exe().unwrap_or_default();
    let bundled = exe.with_file_name("../Resources/assets");
    // Only a debug build may name the folder it was built in. A release build
    // run from the repo finds it from game/target/release.
    #[cfg(debug_assertions)]
    let repo = std::path::PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets"));
    #[cfg(not(debug_assertions))]
    let repo = exe.with_file_name("../../../assets");
    let assets = if bundled.is_dir() { bundled } else { repo };
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title: "Pit Stop".into(),
                    resolution: WindowResolution::new(args.size[0], args.size[1])
                        .with_scale_factor_override(1.0),
                    visible: !args.hidden && !shot,
                    // Preloading out of sight must not take the keyboard from the user.
                    focused: !shot && !args.hidden,
                    ..default()
                }),
                ..default()
            })
            .set(AssetPlugin {
                file_path: assets.display().to_string(),
                ..default()
            })
            .set(RenderPlugin {
                render_creation: gpu().into(),
                ..default()
            })
            .set(startup::log()),
    )
    .insert_resource(winit)
    // The simulation steps at 60 Hz; Bevy defaults to 64.
    .insert_resource(Time::<Fixed>::from_hz(60.0))
    .insert_resource(args)
    .add_plugins((ipc::IpcPlugin, place::PlacePlugin, startup::StartupPlugin))
    .add_plugins(firsts::FirstsPlugin)
    .add_plugins((step::StepPlugin, race::RacePlugin))
    .add_plugins((origin::OriginPlugin, camera::CameraPlugin))
    .add_plugins(world::WorldPlugin(source.clone()))
    // After the world, which brings the road graph.
    .add_plugins((clock::ClockPlugin, ground::GroundPlugin, car::CarPlugin))
    .add_plugins(rescue::RescuePlugin)
    .add_plugins((session::SessionPlugin, hud::HudPlugin, menu::MenuPlugin))
    .add_plugins(notch::NotchPlugin)
    .add_plugins((
        traffic_view::TrafficViewPlugin,
        sound::SoundPlugin,
        minimap::MinimapPlugin,
        street_names::StreetNamesPlugin,
        gps::GpsPlugin(source),
    ))
    .add_plugins((coach::CoachPlugin, effects::EffectsPlugin))
    .add_plugins(world::campus::people::PeoplePlugin)
    .add_plugins((bench::BenchPlugin, film::FilmPlugin))
    .add_observer(car::mirrors::show_in_mirrors)
    .add_systems(
        Update,
        (car::mirrors::follow_quality, car::mirrors::check_drawn),
    )
    .add_systems(PostStartup, screen::setup)
    .add_systems(Update, (screen::fit, screenshot));
    startup::built(quality, checked);
    app.run()
}

/// A command to an entity that went in the same frame does nothing, so it is
/// a warning, where the engine would end the game over it. Every other error
/// is handled as the engine does.
fn late_command(err: BevyError, ctx: ErrorContext) {
    match err.downcast_ref::<EntityMutableFetchError>() {
        Some(EntityMutableFetchError::NotSpawned(_)) => error::warn(err, ctx),
        _ => error::match_severity(err, ctx),
    }
}

/// The GPU through Metal alone. Bevy keeps wgpu's check of every indirect
/// draw, a pass of its own for each pass that draws, whenever the backends
/// it may use include DX12, as its defaults do on every platform.
fn gpu() -> WgpuSettings {
    let mut settings = WgpuSettings {
        backends: Some(Backends::METAL),
        ..default()
    };
    if !cfg!(debug_assertions) {
        settings
            .instance_flags
            .remove(bevy::render::settings::InstanceFlags::VALIDATION_INDIRECT_CALL);
    }
    settings
}

/// With `--screenshot`, logs the frame rate over the 4 s (or `--shot-after`)
/// after `ready`, then saves a frame and exits.
fn screenshot(
    mut commands: Commands,
    args: Res<Args>,
    offscreen: Option<Res<screen::Offscreen>>,
    time: Res<Time<Real>>,
    mut since: Local<Option<(f64, u32)>>,
) {
    let (Some(path), Some(offscreen)) = (&args.screenshot, offscreen) else {
        return;
    };
    if !ipc::READY.load(Relaxed) {
        return;
    }
    let now = time.elapsed_secs_f64();
    let (start, frames) = since.get_or_insert((now, 0));
    // Asked for again after a second, as the engine may lose a capture and the
    // run ends only with one.
    let asked = *frames == u32::MAX;
    let wait = args.shot_after.filter(|_| !asked);
    *frames = frames.saturating_add(1);
    if now - *start >= wait.unwrap_or(if asked { 1.0 } else { 4.0 }) {
        if !asked {
            info!(
                "{:.1} frames per second",
                f64::from(*frames) / (now - *start)
            );
        }
        (*start, *frames) = (now, u32::MAX);
        commands
            .spawn(Screenshot::image(offscreen.0.clone()))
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
    fn a_command_to_an_entity_gone_is_only_a_warning() {
        let mut app = App::new();
        app.set_error_handler(late_command);
        let gone = app.world_mut().spawn_empty().id();
        app.world_mut().despawn(gone);
        app.add_systems(Update, move |mut commands: Commands| {
            commands.entity(gone).insert(Name::new("late"));
        });
        app.update();
    }

    #[test]
    fn parses_flags() {
        let args = |s: &str| Args::parse(s.split_whitespace().map(String::from), || None);
        let parsed =
            args("--hidden --screenshot /tmp/a.png --at 1,2.5,-3,90,-10 --pack /tmp/p").unwrap();
        assert!(parsed.hidden && !parsed.fly && !parsed.autodrive);
        assert_eq!(parsed.screenshot.as_deref(), Some("/tmp/a.png"));
        assert_eq!(parsed.at, Some([1.0, 2.5, -3.0, 90.0, -10.0]));
        assert_eq!(parsed.pack, Some("/tmp/p".into()));
        assert!(args("--screenshot").is_err());
        assert!(args("--pack").is_err());
        assert!(args("--at 1,2,3").is_err());
        let parsed = args("--autodrive --chase --shot-after 6.5").unwrap();
        assert!(parsed.autodrive && parsed.chase);
        assert_eq!(parsed.shot_after, Some(6.5));
        assert!(args("--shot-after soon").is_err());
        assert!(args("--fast").is_err());
        let parsed = args("--driver --look 45,-20.5").unwrap();
        assert!(parsed.driver && !parsed.chase);
        assert_eq!(parsed.look, Some([45.0, -20.5]));
        assert!(args("--look 45").is_err());
        let quality = |s: &str| args(s).map(|a| a.quality);
        assert_eq!(quality(""), Ok(pitstop_core::ipc::Quality::High));
        assert_eq!(
            quality("--quality low"),
            Ok(pitstop_core::ipc::Quality::Low)
        );
        assert!(quality("--quality ultra").is_err());
        let parsed = args("--bench 20 --size 3024x1964").unwrap();
        assert!(parsed.autodrive && parsed.offscreen());
        assert_eq!((parsed.bench, parsed.size), (Some(20.0), [3024, 1964]));
        assert_eq!(args("").unwrap().size, [1920, 1080]);
        assert!(args("--size 3024").is_err() && args("--size 0x10").is_err());
        let parsed = args("--size 1920x1080@1").unwrap();
        assert_eq!((parsed.size, parsed.scale), ([1920, 1080], Some(1.0)));
        assert_eq!(args("--size 3024x1964").unwrap().scale, None);
        assert!(args("--size 1920x1080@").is_err() && args("--size 1920x1080@0").is_err());
        assert!(args("--bench").is_err());
        // A timing stands for the main display unless sized.
        let display = || Some(([3024, 1964], 2.0));
        let timed = |s: &str| Args::parse(s.split_whitespace().map(String::from), display);
        let parsed = timed("--bench 12").unwrap();
        assert_eq!((parsed.size, parsed.scale), ([3024, 1964], Some(2.0)));
        let parsed = timed("--bench 12 --size 1512x982@2").unwrap();
        assert_eq!((parsed.size, parsed.scale), ([1512, 982], Some(2.0)));
        assert_eq!(timed("--screenshot /tmp/a.png").unwrap().size, [1920, 1080]);
        let parsed = timed("--warm --quality low").unwrap();
        assert!(parsed.warm && parsed.offscreen() && !parsed.strict);
        assert!(timed("--shots /tmp/s --strict").unwrap().strict);
        assert_eq!((parsed.size, parsed.scale), ([3024, 1964], Some(2.0)));
        let parsed = args("--goto japantown --search park --size 3024x1964").unwrap();
        assert_eq!(parsed.goto.as_deref(), Some("japantown"));
        assert_eq!(parsed.search.as_deref(), Some("park"));
        assert_eq!(parsed.size, [3024, 1964]);
        assert!(args("--goto").is_err() && args("--search").is_err());
        assert_eq!(args("--time 06:45").unwrap().time, Some(6.75));
        assert!(args("--time 24:00").is_err() && args("--time 7").is_err());
    }
}
