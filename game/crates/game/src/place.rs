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
    window::{PrimaryWindow, RawHandleWrapper, WindowFocused},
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
        app.init_resource::<Asking>().add_systems(Update, place);
    }
}

#[derive(Resource, Default)]
struct Asking {
    focused: bool,
    until: f64,
    next: f64,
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
    let now = time.elapsed_secs_f64();
    for Received(message) in messages.read() {
        if let (ToGame::Show { place, .. }, false) = (message, args.offscreen()) {
            #[cfg(target_os = "macos")]
            mac::show(&window, *place);
            asking.until = now + ASK_FOR;
            asking.next = now + ASK_EVERY;
        }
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
        NSApplication, NSMainMenuWindowLevel, NSView, NSWindowCollectionBehavior, NSWindowStyleMask,
    };
    use objc2_foundation::{MainThreadMarker, NSPoint, NSRect, NSSize};
    use pitstop_core::ipc::Place;
    use raw_window_handle::RawWindowHandle;

    /// Places the window if asked, brings it to the front and asks to be the
    /// active app. Runs on the main thread.
    pub fn show(handle: &RawHandleWrapper, place: Option<Place>) {
        let Some(mtm) = MainThreadMarker::new() else {
            return bevy::log::error!("the window can only be shown from the main thread");
        };
        let RawWindowHandle::AppKit(appkit) = handle.get_window_handle() else {
            return;
        };
        // SAFETY: on the main thread the view lives as long as its window,
        // which Bevy keeps until the game exits.
        let view: &NSView = unsafe { appkit.ns_view.cast().as_ref() };
        let Some(window) = view.window() else { return };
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
        // SAFETY: available from macOS 14, the oldest the app runs on.
        unsafe { NSApplication::sharedApplication(mtm).activate() };
    }
}
