//! Puts the shown window where the app asks and makes the game the active
//! app, so the keys reach it and the pointer can be held. A covering window
//! is borderless and sits above the menu bar and the Dock on whichever Space
//! is showing, so macOS neither animates to a Space of its own nor leaves a
//! strip of the desktop. Bevy's full-screen modes do neither: borderless full
//! screen is macOS's own full screen, which slides to a new Space.

use crate::ipc::Received;
use crate::Args;
use bevy::{
    ecs::system::NonSendMarker,
    prelude::*,
    window::{CursorGrabMode, CursorOptions, PrimaryWindow, RawHandleWrapper, WindowFocused},
};
use pitstop_core::ipc::ToGame;

/// After `show` the game asks to be the active app until its window is key,
/// for this long, this often, s. macOS refuses an ask that comes before the
/// app has let the game take over, and the two cross in either order.
const ASK_FOR: f64 = 3.0;
const ASK_EVERY: f64 = 0.5;

pub struct PlacePlugin;

impl Plugin for PlacePlugin {
    fn build(&self, app: &mut App) {
        // In `Update`, so Bevy's own window changes from `show` follow in `Last`.
        app.init_resource::<Asking>()
            .add_systems(Update, (place, log_pointer));
    }
}

#[derive(Resource, Default)]
struct Asking {
    focused: bool,
    until: f64,
    next: f64,
    /// For test runs, keys to type and when (see `typed`).
    keys: Vec<(f64, String)>,
}

/// For test runs: `PITSTOP_KEYS=2:esc,6:cmd-h` types those keys that many
/// seconds after `show`, through the game's own event queue, so they meet its
/// menus as typed keys would without reaching any other app. Names: esc,
/// cmd-q, cmd-h and cmd-m, with Command held a little before and after the
/// key, and away and back, which give up being the active app and ask for it
/// again, as Command-Tab there and back would.
fn typed(keys: &str, shown: f64) -> Vec<(f64, String)> {
    let mut steps = Vec::new();
    for k in keys.split(',') {
        let Some((at, name)) = k.split_once(':') else {
            continue;
        };
        let Ok(at) = at.parse::<f64>() else { continue };
        let at = shown + at;
        match name.strip_prefix("cmd-") {
            Some(key) => steps.extend([
                (at, "command-down".into()),
                (at + 0.1, key.into()),
                (at + 0.2, "command-up".into()),
            ]),
            None => steps.push((at, name.into())),
        }
    }
    steps
}

/// Whether the pointer is held, for the times it seems not to be.
fn log_pointer(cursor: Query<&CursorOptions, (With<PrimaryWindow>, Changed<CursorOptions>)>) {
    for c in &cursor {
        info!("pointer held: {}", c.grab_mode != CursorGrabMode::None);
    }
}

fn place(
    args: Res<Args>,
    time: Res<Time<Real>>,
    mut messages: MessageReader<Received>,
    mut focus: MessageReader<WindowFocused>,
    mut asking: ResMut<Asking>,
    window: Single<&RawHandleWrapper, With<PrimaryWindow>>,
    _main_thread: NonSendMarker,
) {
    for f in focus.read() {
        // Whether the keys reach the game is the first thing to know when they do not.
        info!("window focused: {}", f.focused);
        asking.focused = f.focused;
    }
    let now = crate::session::now(&time);
    for Received(message) in messages.read() {
        if let (ToGame::Show { place, .. }, false) = (message, args.offscreen()) {
            #[cfg(target_os = "macos")]
            mac::show(&window, *place);
            asking.until = now + ASK_FOR;
            asking.next = now + ASK_EVERY;
            asking.keys = typed(&std::env::var("PITSTOP_KEYS").unwrap_or_default(), now);
        }
    }
    let due = asking.keys.iter().position(|(at, _)| *at <= now);
    if let Some((_, key)) = due.map(|k| asking.keys.remove(k)) {
        info!("typing {key}");
        #[cfg(target_os = "macos")]
        mac::type_key(&window, &key);
    }
    if !asking.focused && now < asking.until && now >= asking.next {
        asking.next = now + ASK_EVERY;
        #[cfg(target_os = "macos")]
        mac::show(&window, None);
    }
}

#[cfg(target_os = "macos")]
mod mac {
    use bevy::window::RawHandleWrapper;
    use objc2_app_kit::{
        NSApplication, NSEvent, NSEventModifierFlags, NSEventType, NSMainMenuWindowLevel, NSMenu,
        NSView, NSWindow, NSWindowCollectionBehavior, NSWindowStyleMask,
    };
    use objc2_foundation::{MainThreadMarker, NSPoint, NSRect, NSSize, NSString};
    use pitstop_core::ipc::Place;
    use raw_window_handle::RawWindowHandle;

    fn window(
        handle: &RawHandleWrapper,
    ) -> Option<(MainThreadMarker, impl std::ops::Deref<Target = NSWindow>)> {
        let Some(mtm) = MainThreadMarker::new() else {
            bevy::log::error!("the window can only be reached from the main thread");
            return None;
        };
        let RawWindowHandle::AppKit(appkit) = handle.get_window_handle() else {
            return None;
        };
        // SAFETY: on the main thread the view lives as long as its window,
        // which Bevy keeps until the game exits.
        let view: &NSView = unsafe { appkit.ns_view.cast().as_ref() };
        Some((mtm, view.window()?))
    }

    /// Takes one step of `typed` in the game's own event queue.
    pub fn type_key(handle: &RawHandleWrapper, name: &str) {
        let Some((mtm, window)) = window(handle) else {
            return;
        };
        let app = NSApplication::sharedApplication(mtm);
        let command = NSEventModifierFlags::NSEventModifierFlagCommand;
        let none = NSEventModifierFlags::empty();
        let post = |kind, flags, code, text: &str| {
            let text = NSString::from_str(text);
            // SAFETY: a plain constructor; the event is posted, then released.
            let event = unsafe {
                NSEvent::keyEventWithType_location_modifierFlags_timestamp_windowNumber_context_characters_charactersIgnoringModifiers_isARepeat_keyCode(
                    kind, NSPoint::ZERO, flags, 0.0, window.windowNumber(), None, &text, &text, false, code,
                )
            };
            if let Some(event) = event {
                app.postEvent_atStart(&event, false);
            }
        };
        let press = |flags, code, text: &str| {
            post(NSEventType::KeyDown, flags, code, text);
            post(NSEventType::KeyUp, flags, code, text);
        };
        match name {
            "esc" => press(none, 53, "\u{1b}"),
            // The Command key itself, as macOS reports it.
            "command-down" => post(NSEventType::FlagsChanged, command, 55, ""),
            "command-up" => post(NSEventType::FlagsChanged, none, 55, ""),
            "q" => press(command, 12, "q"),
            "h" => press(command, 4, "h"),
            "m" => press(command, 46, "m"),
            // SAFETY: a plain call with no arguments.
            "away" => unsafe { app.deactivate() },
            // SAFETY: available from macOS 14, the oldest the app runs on.
            "back" => unsafe { app.activate() },
            _ => bevy::log::warn!("no key called {name}"),
        }
    }

    /// Places the window if asked, brings it to the front and asks to be the
    /// active app. Runs on the main thread.
    pub fn show(handle: &RawHandleWrapper, place: Option<Place>) {
        let Some((mtm, window)) = window(handle) else {
            return;
        };
        if let Some(p) = place {
            let style = if p.cover {
                NSWindowStyleMask::Borderless
            } else {
                NSWindowStyleMask::Titled
                    | NSWindowStyleMask::Miniaturizable
                    | NSWindowStyleMask::Resizable
            };
            // Borderless first, or macOS keeps a titled frame below the menu bar.
            window.setStyleMask(style);
            let frame = NSRect::new(NSPoint::new(p.x, p.y), NSSize::new(p.width, p.height));
            window.setFrame_display(frame, true);
            if p.cover {
                window.setLevel(NSMainMenuWindowLevel + 1);
                // SAFETY: a plain flag setter.
                unsafe {
                    window.setCollectionBehavior(
                        NSWindowCollectionBehavior::CanJoinAllSpaces
                            | NSWindowCollectionBehavior::FullScreenAuxiliary,
                    )
                };
            }
        }
        window.makeKeyAndOrderFront(None);
        let app = NSApplication::sharedApplication(mtm);
        // Without the window library's menu, Command-Q, -H and -M reach the
        // game as keys (see `session`) instead of quitting, hiding or
        // shrinking it in the middle of a break.
        app.setMainMenu(Some(&NSMenu::new(mtm)));
        // SAFETY: available from macOS 14, the oldest the app runs on.
        unsafe { app.activate() };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_keys_to_type() {
        let keys = typed("2:esc,6.5:cmd-h,soon:cmd-q,cmd-m", 10.0);
        let names: Vec<&str> = keys.iter().map(|k| k.1.as_str()).collect();
        assert_eq!(names, ["esc", "command-down", "h", "command-up"]);
        assert_eq!(keys[0].0, 12.0);
        // Command is down a frame or more before the key, and up after it.
        assert!(keys[1].0 == 16.5 && keys[2].0 > 16.5 && keys[3].0 > keys[2].0);
        assert!(typed("", 0.0).is_empty());
    }
}
