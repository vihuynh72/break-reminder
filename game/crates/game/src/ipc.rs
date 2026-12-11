//! Messages from the app arrive as JSON lines on standard input; replies go
//! to standard output, which carries nothing else.

use crate::Args;
use bevy::{
    prelude::*,
    render::{render_resource::PipelineCache, Render, RenderApp, RenderSystems},
    winit::WinitSettings,
};
use pitstop_core::ipc::{FromGame, ToGame};
use std::io::{BufRead, Write};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{mpsc, Mutex};

/// Set once the world around the camera has been built.
pub static WORLD_LOADED: AtomicBool = AtomicBool::new(false);
/// Set once `ready` has been sent.
pub static READY: AtomicBool = AtomicBool::new(false);

#[derive(Resource)]
struct Inbox(Mutex<mpsc::Receiver<ToGame>>);

/// Each message from the app, for the systems that act on it.
#[derive(Message, Clone, Debug)]
pub struct Received(pub ToGame);

pub struct IpcPlugin;

impl Plugin for IpcPlugin {
    fn build(&self, app: &mut App) {
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || read_stdin(tx));
        app.insert_resource(Inbox(Mutex::new(rx)))
            .add_message::<Received>()
            .add_systems(PreUpdate, receive)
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

fn read_stdin(tx: mpsc::Sender<ToGame>) {
    for line in std::io::stdin().lock().lines() {
        let Ok(line) = line else { break };
        if line.trim().is_empty() {
            continue;
        }
        match serde_json::from_str(&line) {
            Ok(message) => {
                if tx.send(message).is_err() {
                    return;
                }
            }
            Err(err) => warn!("ignoring message {line:?}: {err}"),
        }
    }
    // The app closed our input: it has quit or crashed.
    let _ = tx.send(ToGame::Quit);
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
                    window.visible = true;
                    window.focused = args.screenshot.is_none();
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
                exit.write(AppExit::Success);
            }
            ToGame::Settings(_) => {}
        }
    }
}

/// Exits the process as soon as anything asks to. Bevy's own teardown can
/// deadlock on macOS: the main thread waits for the render thread, which waits
/// for the main thread to release the window.
pub fn exit_on_request(mut exits: MessageReader<AppExit>) {
    if let Some(exit) = exits.read().last() {
        send(&FromGame::Exiting);
        std::process::exit(match exit {
            AppExit::Success => 0,
            AppExit::Error(code) => i32::from(code.get()),
        });
    }
}

/// Runs in the render world after each frame: sends `ready` after the second
/// frame drawn with the world loaded and no pipeline left compiling.
fn report_ready(mut frames: Local<u32>, cache: Res<PipelineCache>) {
    if *frames >= 2 || !WORLD_LOADED.load(Relaxed) || cache.waiting_pipelines().count() > 0 {
        return;
    }
    *frames += 1;
    if *frames == 2 {
        send(&FromGame::Ready);
        READY.store(true, Relaxed);
    }
}
