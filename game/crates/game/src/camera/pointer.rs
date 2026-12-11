//! The pointer looks round. While the player drives in the shown, focused
//! window, it is hidden and held still, and its movement and two-finger
//! scrolling turn the view. It is let go when the window loses focus or
//! hides, when the drive ends, on Escape until the next click, and as the
//! game exits, even after a panic. Picture runs never take it.

use crate::ipc::READY;
use crate::session::{Phase, Session};
use crate::Args;
use bevy::{
    input::mouse::{AccumulatedMouseMotion, MouseScrollUnit, MouseWheel},
    math::DVec2,
    prelude::*,
    window::{CursorGrabMode, CursorOptions, PrimaryWindow},
};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

/// Look per point the pointer moves, and per point two fingers scroll, rad.
pub const MOUSE: f64 = 0.0025;
pub const SCROLL: f64 = 0.004;
/// Frames of movement dropped after taking the pointer, while macOS settles
/// it in the middle of the window.
const SETTLE: u8 = 2;

/// Whether the pointer is held, for the exit and panic paths, which cannot
/// wait a frame for Bevy to let it go.
static HELD: AtomicBool = AtomicBool::new(false);

#[derive(Resource, Default)]
pub struct Pointer {
    held: bool,
    settle: u8,
    /// Escape let go of the pointer; a click takes it back.
    let_go: bool,
    /// How far the pointer turned the look this frame, rad: x left, y up.
    pub turn: DVec2,
}

/// Takes or lets go of the pointer, and reads how far it turned the look.
#[allow(clippy::too_many_arguments)]
pub fn take(
    args: Res<Args>,
    session: Res<Session>,
    keys: Res<ButtonInput<KeyCode>>,
    buttons: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    mut wheel: MessageReader<MouseWheel>,
    mut pointer: ResMut<Pointer>,
    window: Single<(&mut Window, &mut CursorOptions), With<PrimaryWindow>>,
) {
    let (mut window, mut cursor) = window.into_inner();
    let pointer = &mut *pointer;
    pointer.let_go = (pointer.let_go || keys.just_pressed(KeyCode::Escape))
        && window.focused
        && !buttons.just_pressed(MouseButton::Left);
    let driving = !matches!(session.phase, Phase::Fading { .. } | Phase::Over(_));
    let want = args.screenshot.is_none()
        && READY.load(Relaxed)
        && window.visible
        && window.focused
        && driving
        && !pointer.let_go;
    if want != pointer.held {
        pointer.held = want;
        pointer.settle = SETTLE;
        if want {
            // Over the window, so a stray click cannot reach another app.
            let middle = window.size() / 2.0;
            window.set_cursor_position(Some(middle));
        }
        cursor.grab_mode = if want {
            CursorGrabMode::Locked
        } else {
            CursorGrabMode::None
        };
        cursor.visible = !want;
        HELD.store(want, Relaxed);
    }

    // Scrolls arrive in pixels; the trackpad scrolls in points.
    let points = f64::from(window.resolution.base_scale_factor());
    let mut moved = motion.delta.as_dvec2() * MOUSE;
    for w in wheel.read() {
        // A mouse wheel's clicks step in lines, and do not look round.
        if w.unit == MouseScrollUnit::Pixel {
            moved += DVec2::new(f64::from(w.x), f64::from(w.y)) / points * SCROLL;
        }
    }
    // Right and down on the screen turn the look right and down.
    pointer.turn = if pointer.held && pointer.settle == 0 {
        -moved
    } else {
        DVec2::ZERO
    };
    pointer.settle = pointer.settle.saturating_sub(1);
}

/// Lets go of the pointer however the game ends. The shell exits the
/// process in `Last`, before Bevy would apply a change, and a panic skips
/// the frame altogether, so both let go directly.
pub fn let_go_on_exit() {
    // SAFETY: `free` takes nothing and may run at any time.
    unsafe { atexit(free) };
    let next = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        free();
        next(info);
    }));
}

extern "C" fn free() {
    if HELD.swap(false, Relaxed) {
        #[cfg(target_os = "macos")]
        // SAFETY: a plain call into Core Graphics with no pointers.
        unsafe {
            CGAssociateMouseAndMouseCursorPosition(1)
        };
    }
}

extern "C" {
    fn atexit(callback: extern "C" fn()) -> i32;
}

#[cfg(target_os = "macos")]
#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    /// What `CursorGrabMode::Locked` turns off on macOS: whether moving
    /// the mouse moves the pointer.
    fn CGAssociateMouseAndMouseCursorPosition(connected: i32) -> i32;
}
