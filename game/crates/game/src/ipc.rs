//! Messages from the app arrive as JSON lines on standard input; replies go
//! to standard output, which carries nothing else. Out of sight and loaded,
//! the game stands still: no frame runs until the app writes, so nothing
//! moves or is drawn while it waits for the break.

use crate::Args;
use bevy::{
    prelude::*,
    render::{render_resource::PipelineCache, Render, RenderApp, RenderSystems},
    winit::{EventLoopProxy, EventLoopProxyWrapper, UpdateMode, WinitSettings, WinitUserEvent},
};
use pitstop_core::ipc::{FromGame, ToGame};
use std::io::{BufRead, Write};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{mpsc, Mutex};

/// Set once the world around the camera has been built.
pub static WORLD_LOADED: AtomicBool = AtomicBool::new(false);
/// Set once a frame of the loaded world has been drawn with no pipeline
/// left to make.
pub static DRAWN: AtomicBool = AtomicBool::new(false);
/// Set once the sky's light has formed and is kept, and once the mirrors
/// have looked all round.
static SKY_KEPT: AtomicBool = AtomicBool::new(false);
static LOOKED: AtomicBool = AtomicBool::new(false);
/// Set once `ready` has been sent.
pub static READY: AtomicBool = AtomicBool::new(false);

/// Frames in a row that must make no pipeline before `ready`: the sky's
/// kept light and the mirrors change how every material is drawn, and a
/// pipeline made after the game shows freezes it, for many seconds on a
/// first start.
const QUIET: u32 = 10;

#[derive(Resource)]
struct Inbox(Mutex<mpsc::Receiver<ToGame>>);

/// Each message from the app, for the systems that act on it.
#[derive(Message, Clone, Debug)]
pub struct Received(pub ToGame);

pub struct IpcPlugin;

impl Plugin for IpcPlugin {
    fn build(&self, app: &mut App) {
        let (tx, rx) = mpsc::channel();
        let wake = app
            .world()
            .get_resource::<EventLoopProxyWrapper>()
            .map(|proxy| EventLoopProxy::clone(proxy));
        std::thread::spawn(move || read_stdin(tx, wake));
        app.insert_resource(Inbox(Mutex::new(rx)))
            .add_message::<Received>()
            .add_systems(PreUpdate, receive)
            .add_systems(Update, (rest_when_loaded, sky_kept, look_around))
            .add_systems(Last, exit_on_request);
        app.sub_app_mut(RenderApp)
            .add_systems(Render, report_ready.in_set(RenderSystems::Cleanup));
    }
}

/// Writes one message line to standard output.
pub fn send(message: &FromGame) {
    let line = serde_json::to_string(message).expect("messages always serialize");
    let mut out = std::io::stdout().lock();
    // If the app has gone there is nobody left to tell.
    let _ = writeln!(out, "{line}").and_then(|()| out.flush());
}

fn read_stdin(tx: mpsc::Sender<ToGame>, wake: Option<EventLoopProxy<WinitUserEvent>>) {
    let send = |message| {
        let sent = tx.send(message).is_ok();
        // A resting game runs no frame until it is woken.
        if let Some(wake) = &wake {
            let _ = wake.send_event(WinitUserEvent::WakeUp);
        }
        sent
    };
    for line in std::io::stdin().lock().lines() {
        let Ok(line) = line else { break };
        if line.trim().is_empty() {
            continue;
        }
        match serde_json::from_str(&line) {
            Ok(message) => {
                if !send(message) {
                    return;
                }
            }
            Err(err) => warn!("ignoring message {line:?}: {err}"),
        }
    }
    // The app closed our input: it has quit or crashed.
    send(ToGame::Quit);
    // Nobody is left to stop a game whose frames stall, and its window
    // would stay over the screen.
    std::thread::sleep(std::time::Duration::from_secs(5));
    std::process::exit(0);
}

fn receive(
    inbox: Res<Inbox>,
    args: Res<Args>,
    mut windows: Query<&mut Window>,
    mut winit: ResMut<WinitSettings>,
    mut exit: MessageWriter<AppExit>,
    mut received: MessageWriter<Received>,
) {
    for message in inbox.0.lock().unwrap().try_iter() {
        received.write(Received(message.clone()));
        match message {
            ToGame::Show { place, .. } => {
                for mut window in &mut windows {
                    // Picture runs draw off screen and never show a window.
                    window.visible = !args.offscreen();
                    window.focused = !args.offscreen();
                    if let Some(p) = place {
                        // What `place` sets on the window itself, so Bevy keeps it.
                        window.decorations = !p.cover;
                        window.resizable = !p.cover;
                        // A break is not quit by closing its window, as it is not by Esc.
                        window.enabled_buttons.close = false;
                    }
                }
                if args.screenshot.is_none() {
                    *winit = WinitSettings::game();
                }
            }
            ToGame::Quit => {
                // A warm-up cut short has not made every pipeline, and it
                // saves nothing: the exit below would store the car.
                if args.warm {
                    std::process::exit(4);
                }
                exit.write(AppExit::Success);
            }
            ToGame::Settings(_) => {}
        }
    }
}

/// Once a hidden game is ready, it runs a frame only when woken, by a
/// message from the app or by its window. `show` puts it back to `game`.
fn rest_when_loaded(
    args: Res<Args>,
    windows: Query<&Window>,
    mut winit: ResMut<WinitSettings>,
    mut rested: Local<bool>,
) {
    let shown = windows.iter().any(|w| w.visible);
    if *rested || !args.hidden || shown || !READY.load(Relaxed) {
        return;
    }
    *rested = true;
    // An hour stands for never: the app writes long before.
    let rest = UpdateMode::reactive_low_power(std::time::Duration::from_secs(3600));
    *winit = WinitSettings {
        focused_mode: rest,
        unfocused_mode: rest,
    };
}

/// Exits the process as soon as anything asks to. Bevy's own teardown can
/// deadlock on macOS: the main thread waits for the render thread, which waits
/// for the main thread to release the window.
pub fn exit_on_request(mut exits: MessageReader<AppExit>, args: Res<Args>) {
    if let Some(exit) = exits.read().last() {
        send(&FromGame::Exiting);
        let late = crate::startup::LATE_PIPELINES.load(Relaxed);
        std::process::exit(match exit {
            AppExit::Success if args.strict && late > 0 => {
                error!("{late} pipelines were made after ready");
                STRICT_FAILED
            }
            AppExit::Success => 0,
            AppExit::Error(code) => i32::from(code.get()),
        });
    }
}

/// The exit code of a `--strict` run that made pipelines after `ready`.
pub const STRICT_FAILED: i32 = 9;

fn sky_kept(kept: Option<Res<crate::world::sky::KeptSky>>) {
    if kept.is_some() {
        SKY_KEPT.store(true, Relaxed);
    }
}

/// Frames the mirrors' camera spends looking round before `ready`, a
/// quarter turn each.
const LOOK: u32 = 8;

/// Once the sky's light is kept, turns the mirrors' camera right round with
/// a wide view, twice, then puts it back. Each kind of mesh near the car is
/// then drawn in the mirrors once while loading, rather than freezing the
/// game to make its pipeline when it first passes behind the car.
fn look_around(
    mut views: Query<(&mut Transform, &mut Projection), With<crate::car::mirrors::MirrorView>>,
    mut step: Local<u32>,
    mut saved: Local<Vec<(Transform, f32)>>,
) {
    if LOOKED.load(Relaxed) || !SKY_KEPT.load(Relaxed) {
        return;
    }
    for (i, (mut transform, mut projection)) in views.iter_mut().enumerate() {
        let Projection::Perspective(p) = &mut *projection else {
            continue;
        };
        if i >= saved.len() {
            saved.push((*transform, p.fov));
        }
        let (rest, fov) = saved[i];
        if *step == LOOK {
            (*transform, p.fov) = (rest, fov);
        } else {
            let turn = std::f32::consts::FRAC_PI_2 * (*step % 4) as f32;
            transform.rotation = rest.rotation * Quat::from_rotation_y(turn);
            p.fov = 1.7;
        }
    }
    if *step == LOOK {
        LOOKED.store(true, Relaxed);
    }
    *step += 1;
}

/// Runs in the render world after each frame: once the world has loaded,
/// counts the frames in a row that made no pipeline and left none waiting.
/// `ready` goes once the sky's light is kept, the mirrors have looked round
/// and [`QUIET`] such frames have passed, so everything the break shows is
/// ready to draw.
fn report_ready(mut quiet: Local<u32>, mut made: Local<usize>, cache: Res<PipelineCache>) {
    if READY.load(Relaxed) || !WORLD_LOADED.load(Relaxed) {
        return;
    }
    let pipelines = cache.pipelines().count();
    let busy = pipelines != *made || cache.waiting_pipelines().count() > 0;
    *made = pipelines;
    *quiet = if busy { 0 } else { *quiet + 1 };
    if *quiet == 1 && !DRAWN.load(Relaxed) {
        crate::startup::mark("drawn");
        DRAWN.store(true, Relaxed);
    }
    if *quiet >= QUIET && LOOKED.load(Relaxed) {
        crate::startup::mark("ready");
        send(&FromGame::Ready);
        READY.store(true, Relaxed);
    }
}
