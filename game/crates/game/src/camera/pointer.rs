//! The pointer looks round. While the player drives in the shown, focused
//! window, it is hidden and held still, and its movement and two-finger
//! scrolling turn the view. It is let go when the window loses focus or
//! hides, when the drive ends, on Escape until the next click, and as the
//! game exits, even after a panic. Picture runs never take it.

use crate::ipc::READY;
use crate::session::{Phase, Session};
use crate::Args;
use bevy::{
    input::{
        mouse::{AccumulatedMouseMotion, MouseScrollUnit, MouseWheel},
        touch::TouchPhase,
    },
    math::DVec2,
    prelude::*,
    window::{CursorGrabMode, CursorOptions, PrimaryWindow, WindowFocused},
};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

/// Look per point the pointer moves, and per point two fingers scroll, rad.
pub const MOUSE: f64 = 0.0025;
pub const SCROLL: f64 = 0.004;
/// A scroll that starts this soon after the fingers lift is the trackpad
/// coasting on by itself, s.
const COAST: f64 = 0.1;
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
    /// Whether macOS has made the window key. `Window::focused` also turns
    /// true when the game asks for focus, which macOS may refuse.
    focused: bool,
    /// Escape let go of the pointer; a click takes it back.
    let_go: bool,
    fingers: Fingers,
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
    mut focus: MessageReader<WindowFocused>,
    time: Res<Time<Real>>,
    mut pointer: ResMut<Pointer>,
    window: Single<(&mut Window, &mut CursorOptions), With<PrimaryWindow>>,
) {
    let (mut window, mut cursor) = window.into_inner();
    let pointer = &mut *pointer;
    if let Some(f) = focus.read().last() {
        pointer.focused = f.focused;
    }
    pointer.let_go = (pointer.let_go || keys.just_pressed(KeyCode::Escape))
        && pointer.focused
        && !buttons.just_pressed(MouseButton::Left);
    let driving = !matches!(session.phase, Phase::Fading { .. } | Phase::Over(_));
    let want = args.screenshot.is_none()
        && READY.load(Relaxed)
        && window.visible
        && pointer.focused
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
    let now = time.elapsed_secs_f64();
    let mut moved = motion.delta.as_dvec2() * MOUSE;
    for w in wheel.read() {
        // A mouse wheel's clicks step in lines, and do not look round.
        if w.unit == MouseScrollUnit::Pixel && pointer.fingers.own(w.phase, now) {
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

/// Where the fingers are in a trackpad scroll.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Fingers {
    #[default]
    Off,
    On,
    /// Lifted at this time, s.
    Lifted(f64),
    /// The trackpad coasts on after the fingers lifted.
    Coasting,
}

impl Fingers {
    /// Whether a scroll step in `phase` at `now` s comes from the fingers,
    /// rather than the trackpad coasting on after they lifted, which would
    /// keep the view drifting.
    fn own(&mut self, phase: TouchPhase, now: f64) -> bool {
        let (next, own) = match (phase, *self) {
            (TouchPhase::Started, Fingers::Lifted(at)) if now - at < COAST => {
                (Fingers::Coasting, false)
            }
            (TouchPhase::Started, _) => (Fingers::On, true),
            (TouchPhase::Moved, Fingers::Coasting) => (Fingers::Coasting, false),
            (TouchPhase::Moved, state) => (state, true),
            (TouchPhase::Ended | TouchPhase::Canceled, Fingers::Coasting) => (Fingers::Off, false),
            (TouchPhase::Ended | TouchPhase::Canceled, _) => (Fingers::Lifted(now), true),
        };
        *self = next;
        own
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use TouchPhase::{Ended, Moved, Started};

    #[test]
    fn trackpad_coasting_is_ignored() {
        let mut f = Fingers::default();
        let steps = |f: &mut Fingers, from: f64, phases: &[TouchPhase]| -> Vec<bool> {
            let at = |k: usize| from + k as f64 * 0.016;
            phases
                .iter()
                .enumerate()
                .map(|(k, &p)| f.own(p, at(k)))
                .collect()
        };
        // Fingers down, a swipe, up; the trackpad coasts on.
        assert!(steps(&mut f, 0.0, &[Started, Moved, Moved, Ended])
            .iter()
            .all(|&o| o));
        let coast = steps(&mut f, 0.064, &[Started, Moved, Moved, Moved, Ended]);
        assert!(coast.iter().all(|&o| !o), "{coast:?}");
        // A new swipe a while later counts, and so does one that stops the coasting.
        assert!(steps(&mut f, 1.0, &[Started, Moved, Ended])
            .iter()
            .all(|&o| o));
        steps(&mut f, 1.04, &[Started, Moved]);
        assert!(steps(&mut f, 1.2, &[Ended, Started, Moved]) == [false, true, true]);
        // Devices that send no phases always count.
        let mut f = Fingers::default();
        assert!(steps(&mut f, 0.0, &[Moved, Moved]).iter().all(|&o| o));
    }
}
