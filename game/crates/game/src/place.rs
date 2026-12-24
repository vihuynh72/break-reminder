//! Puts the shown window where the app asks and makes the game the active
//! app, so the keys reach it and the pointer can be held. A covering window
//! is borderless and, while the game is the active app, sits above the menu
//! bar and the Dock on whichever Space is showing, so macOS neither animates
//! to a Space of its own nor leaves a strip of the desktop. Bevy's full-screen
//! modes do neither: borderless full screen is macOS's own full screen, which
//! slides to a new Space. When the player switches to another app, by
//! Command-Tab or a click, the window drops behind that app's windows; Command-
//! Tab, a click on it or the menu-bar item bring it back.

use crate::ipc::{Received, READY};
use crate::Args;
use bevy::{
    ecs::system::NonSendMarker,
    input::{
        keyboard::{Key, KeyboardInput},
        ButtonState,
    },
    prelude::*,
    window::{CursorGrabMode, CursorOptions, PrimaryWindow, RawHandleWrapper, WindowFocused},
};
use pitstop_core::ipc::ToGame;
use std::sync::atomic::Ordering::Relaxed;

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
    /// The window covers a display.
    cover: bool,
    /// `show` came, so the keys to type start once the game is ready.
    shown: bool,
    /// For test runs, keys to type and when (see `typed`).
    keys: Vec<(f64, String, bool)>,
}

/// For test runs: `PITSTOP_KEYS=2:esc,6:cmd-h` types those keys that many
/// seconds after `show` (or `ready`, if later). In a shown window they go
/// through the game's own event queue, so they meet its menus as typed keys
/// would without reaching any other app; off screen they go straight to the
/// engine. Names: esc, return, up, down, left, right and space, held a tenth of a second,
/// and off screen also slash and the letters, which type their character;
/// cmd-q, cmd-h and cmd-m, with Command held a little before and after the
/// key; away and back, which give up being the active app and ask for it
/// again, as Command-Tab there and back would; and in a shown window,
/// click-<x>-<y>, a click that many points from the window's top left.
/// Entries `<from>-<to>:<key>` are held keys instead (see `film`).
fn typed(keys: &str, shown: f64) -> Vec<(f64, String, bool)> {
    let mut steps = Vec::new();
    for k in keys.split(',') {
        let Some((at, name)) = k.split_once(':') else {
            continue;
        };
        let Ok(at) = at.parse::<f64>() else { continue };
        let at = shown + at;
        let press = |name: &str| [(at, name.into(), true), (at + 0.1, name.into(), false)];
        match name.strip_prefix("cmd-") {
            Some(key) => steps.extend([
                (at, "command".into(), true),
                (at + 0.1, key.into(), true),
                (at + 0.15, key.into(), false),
                (at + 0.2, "command".into(), false),
            ]),
            None if matches!(name, "away" | "back") => steps.push((at, name.into(), true)),
            None => steps.extend(press(name)),
        }
    }
    steps.sort_by(|a, b| a.0.total_cmp(&b.0));
    steps
}

/// The engine's key for a typed name, off screen.
fn engine_key(name: &str) -> Option<(KeyCode, Key)> {
    Some(match name {
        "esc" => (KeyCode::Escape, Key::Escape),
        "return" => (KeyCode::Enter, Key::Enter),
        "up" => (KeyCode::ArrowUp, Key::ArrowUp),
        "down" => (KeyCode::ArrowDown, Key::ArrowDown),
        "left" => (KeyCode::ArrowLeft, Key::ArrowLeft),
        "right" => (KeyCode::ArrowRight, Key::ArrowRight),
        "space" => (KeyCode::Space, Key::Space),
        "slash" => (KeyCode::Slash, Key::Character("/".into())),
        _ if name.len() == 1 && name.as_bytes()[0].is_ascii_lowercase() => {
            (crate::film::key(name)?, Key::Character(name.into()))
        }
        _ => return None,
    })
}

/// Whether the pointer is held, for the times it seems not to be.
fn log_pointer(cursor: Query<&CursorOptions, (With<PrimaryWindow>, Changed<CursorOptions>)>) {
    for c in &cursor {
        info!("pointer held: {}", c.grab_mode != CursorGrabMode::None);
    }
}

#[allow(clippy::too_many_arguments)]
fn place(
    mut commands: Commands,
    args: Res<Args>,
    time: Res<Time<Real>>,
    mut messages: MessageReader<Received>,
    mut focus: MessageReader<WindowFocused>,
    mut asking: ResMut<Asking>,
    window: Single<(Entity, &RawHandleWrapper), With<PrimaryWindow>>,
    _main_thread: NonSendMarker,
) {
    let (entity, window) = *window;
    for f in focus.read() {
        // Whether the keys reach the game is the first thing to know when they do not.
        info!("window focused: {}", f.focused);
        asking.focused = f.focused;
        if f.focused {
            // Once in front, the player decides where to be.
            asking.until = 0.0;
        }
        #[cfg(target_os = "macos")]
        if asking.cover && !args.offscreen() {
            mac::cover(window, f.focused);
        }
    }
    let now = crate::session::now(&time);
    for Received(message) in messages.read() {
        if let ToGame::Show { place, .. } = message {
            asking.shown = true;
            if !args.offscreen() {
                asking.cover = place.is_some_and(|p| p.cover);
                #[cfg(target_os = "macos")]
                mac::show(window, *place);
                asking.until = now + ASK_FOR;
                asking.next = now + ASK_EVERY;
            }
        }
    }
    if asking.shown && READY.load(Relaxed) {
        asking.shown = false;
        asking.keys = typed(&std::env::var("PITSTOP_KEYS").unwrap_or_default(), now);
    }
    // One step a frame, so a slow frame never folds a press and its release,
    // or two keys, into one.
    if asking.keys.first().is_some_and(|(at, ..)| *at <= now) {
        let (_, name, down) = asking.keys.remove(0);
        info!("typing {name} {}", if down { "down" } else { "up" });
        if args.offscreen() {
            if let Some((key_code, logical_key)) = engine_key(&name) {
                let text = match &logical_key {
                    Key::Character(c) if down => Some(c.clone()),
                    _ => None,
                };
                commands.write_message(KeyboardInput {
                    key_code,
                    logical_key,
                    state: if down {
                        ButtonState::Pressed
                    } else {
                        ButtonState::Released
                    },
                    text,
                    repeat: false,
                    window: entity,
                });
            } else if matches!(name.as_str(), "away" | "back") {
                commands.write_message(WindowFocused {
                    window: entity,
                    focused: name == "back",
                });
            }
        } else {
            #[cfg(target_os = "macos")]
            mac::type_key(window, &name, down);
        }
    }
    if !asking.focused && now < asking.until && now >= asking.next {
        asking.next = now + ASK_EVERY;
        #[cfg(target_os = "macos")]
        mac::show(window, None);
    }
}

#[cfg(target_os = "macos")]
pub(crate) mod mac {
    use bevy::window::RawHandleWrapper;
    use objc2_app_kit::{
        NSApplication, NSApplicationActivationPolicy, NSEvent, NSEventModifierFlags, NSEventType,
        NSMainMenuWindowLevel, NSMenu, NSNormalWindowLevel, NSView, NSWindow,
        NSWindowCollectionBehavior, NSWindowStyleMask,
    };
    use objc2_foundation::{MainThreadMarker, NSPoint, NSRect, NSSize, NSString};
    use pitstop_core::ipc::Place;
    use raw_window_handle::RawWindowHandle;

    pub(crate) fn window(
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
    pub fn type_key(handle: &RawHandleWrapper, name: &str, down: bool) {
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
        let key = if down {
            NSEventType::KeyDown
        } else {
            NSEventType::KeyUp
        };
        match name {
            "esc" => post(key, none, 53, "\u{1b}"),
            "return" => post(key, none, 36, "\r"),
            "up" => post(key, none, 126, "\u{f700}"),
            "down" => post(key, none, 125, "\u{f701}"),
            "left" => post(key, none, 123, "\u{f702}"),
            "right" => post(key, none, 124, "\u{f703}"),
            "space" => post(key, none, 49, " "),
            // The Command key itself, as macOS reports it.
            "command" => post(
                NSEventType::FlagsChanged,
                if down { command } else { none },
                55,
                "",
            ),
            "q" => post(key, command, 12, "q"),
            "h" => post(key, command, 4, "h"),
            "m" => post(key, command, 46, "m"),
            // SAFETY: a plain call with no arguments.
            "away" => unsafe { app.deactivate() },
            // SAFETY: available from macOS 14, the oldest the app runs on.
            "back" => unsafe { app.activate() },
            _ => match name
                .strip_prefix("click-")
                .and_then(|xy| xy.split_once('-'))
            {
                Some((x, y)) => {
                    let (Ok(x), Ok(y)) = (x.parse(), y.parse::<f64>()) else {
                        return;
                    };
                    let height = window.contentView().map_or(0.0, |v| v.frame().size.height);
                    let kind = if down {
                        NSEventType::LeftMouseDown
                    } else {
                        NSEventType::LeftMouseUp
                    };
                    // SAFETY: a plain constructor; the event is posted, then released.
                    let event = unsafe {
                        NSEvent::mouseEventWithType_location_modifierFlags_timestamp_windowNumber_context_eventNumber_clickCount_pressure(
                            kind, NSPoint::new(x, height - y), none, 0.0, window.windowNumber(), None, 0, 1, f32::from(u8::from(down)),
                        )
                    };
                    if let Some(event) = event {
                        app.postEvent_atStart(&event, false);
                    }
                }
                None => bevy::log::warn!("no key called {name}"),
            },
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
        // Listed in Command-Tab and the Dock while it shows, so the player
        // can switch away and back as with any app; out of sight it is not.
        app.setActivationPolicy(NSApplicationActivationPolicy::Regular);
        // Without the window library's menu, Command-Q, -H and -M reach the
        // game as keys (see `session`) instead of quitting, hiding or
        // shrinking it in the middle of a break.
        app.setMainMenu(Some(&NSMenu::new(mtm)));
        // SAFETY: available from macOS 14, the oldest the app runs on.
        unsafe { app.activate() };
    }

    /// A covering window above the menu bar while the game is the active
    /// app, and behind the player's other windows while it is not.
    pub fn cover(handle: &RawHandleWrapper, front: bool) {
        let Some((_, window)) = window(handle) else {
            return;
        };
        if front {
            window.setLevel(NSMainMenuWindowLevel + 1);
        } else {
            window.setLevel(NSNormalWindowLevel);
            // SAFETY: a plain call; no sender.
            unsafe { window.orderBack(None) };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_keys_to_type() {
        let keys = typed("2:esc,6.5:cmd-h,soon:cmd-q,cmd-m,3:away,0-4:w", 10.0);
        let steps: Vec<(&str, bool)> = keys.iter().map(|k| (k.1.as_str(), k.2)).collect();
        assert_eq!(
            steps,
            [
                ("esc", true),
                ("esc", false),
                ("away", true),
                ("command", true),
                ("h", true),
                ("h", false),
                ("command", false),
            ]
        );
        assert_eq!((keys[0].0, keys[1].0), (12.0, 12.1));
        // Command is down a frame or more before the key, and up after it.
        assert!(keys[3].0 == 16.5 && keys[4].0 > 16.5 && keys[6].0 > keys[5].0);
        assert!(typed("", 0.0).is_empty());
        assert_eq!(engine_key("return").unwrap().0, KeyCode::Enter);
        assert!(engine_key("click-10-20").is_none());
    }
}
