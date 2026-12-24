//! A MacBook's camera housing hides a piece of the screen in the middle of its
//! top edge. A window that covers the screen draws behind it, so what hangs
//! from the top of the overlays is let down below it.

use bevy::{
    ecs::system::NonSendMarker,
    prelude::*,
    window::{PrimaryWindow, RawHandleWrapper},
};

/// How far the camera housing comes down over the window, pixels.
#[derive(Resource, Default)]
pub struct Notch(f32);

/// An overlay that hangs this far below the window's top edge, points of the
/// layout, or just below the camera housing where that comes further down.
#[derive(Component)]
pub struct Hangs(pub f32);

/// Left free under the housing, points of the layout.
const GAP: f32 = 8.0;

pub struct NotchPlugin;

impl Plugin for NotchPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Notch>()
            .add_systems(Update, (look, hang).chain());
    }
}

/// Asks again whenever the window moved, grew or came to another screen. For
/// pictures off screen `PITSTOP_NOTCH=64` stands for a housing that many
/// pixels high.
fn look(
    window: Single<(Ref<Window>, &RawHandleWrapper), With<PrimaryWindow>>,
    mut notch: ResMut<Notch>,
    _main_thread: NonSendMarker,
) {
    let (changed, handle) = window.into_inner();
    if changed.is_changed() {
        let asked = std::env::var("PITSTOP_NOTCH").ok();
        notch.0 = match asked.and_then(|n| n.parse().ok()) {
            Some(pixels) => pixels,
            None => housing(handle),
        };
    }
}

fn hang(notch: Res<Notch>, ui: Res<UiScale>, mut nodes: Query<(&Hangs, &mut Node)>) {
    for (hangs, mut node) in &mut nodes {
        let top = Val::Px(below(hangs.0, notch.0 / ui.0));
        if node.top != top {
            node.top = top;
        }
    }
}

/// Where something hangs that wants to be `margin` from the top when the
/// housing comes `housing` down.
fn below(margin: f32, housing: f32) -> f32 {
    if housing > 0.0 {
        margin.max(housing + GAP)
    } else {
        margin
    }
}

/// How much of a window's top the housing hides. Up is up, as macOS counts:
/// the window reaches from `left` to `right` and up to `top`; the housing
/// from `from` to `to`, `depth` down from the screen's edge at `edge`.
fn hidden([left, right, top]: [f64; 3], [from, to, depth, edge]: [f64; 4]) -> f64 {
    if left < to && right > from {
        (top - (edge - depth)).clamp(0.0, depth)
    } else {
        0.0
    }
}

#[cfg(target_os = "macos")]
fn housing(handle: &RawHandleWrapper) -> f32 {
    let Some((_, window)) = crate::place::mac::window(handle) else {
        return 0.0;
    };
    let Some(screen) = window.screen() else {
        return 0.0;
    };
    // SAFETY: plain getters, from macOS 12 on; the app needs 14.
    let (inset, left, right) = unsafe {
        (
            screen.safeAreaInsets().top,
            screen.auxiliaryTopLeftArea(),
            screen.auxiliaryTopRightArea(),
        )
    };
    if inset <= 0.0 {
        return 0.0;
    }
    let content = window.contentRectForFrameRect(window.frame());
    let edge = screen.frame();
    let covered = hidden(
        [
            content.origin.x,
            content.origin.x + content.size.width,
            content.origin.y + content.size.height,
        ],
        [
            left.origin.x + left.size.width,
            right.origin.x,
            inset,
            edge.origin.y + edge.size.height,
        ],
    );
    (covered * window.backingScaleFactor()) as f32
}

#[cfg(not(target_os = "macos"))]
fn housing(_: &RawHandleWrapper) -> f32 {
    0.0
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 14 inch MacBook Pro's screen: 1512 by 982 points, its housing 185
    /// wide and 32 deep.
    const HOUSING: [f64; 4] = [663.5, 848.5, 32.0, 982.0];

    #[test]
    fn the_housing_hides_only_what_lies_behind_it() {
        // A window over the whole screen, and macOS's own full screen, which
        // ends below the housing.
        assert_eq!(hidden([0.0, 1512.0, 982.0], HOUSING), 32.0);
        assert_eq!(hidden([0.0, 1512.0, 950.0], HOUSING), 0.0);
        // A window beside it, one that touches it, and one halfway up to it.
        assert_eq!(hidden([0.0, 600.0, 982.0], HOUSING), 0.0);
        assert_eq!(hidden([0.0, 663.5, 982.0], HOUSING), 0.0);
        assert_eq!(hidden([100.0, 1400.0, 962.0], HOUSING), 12.0);
        // Another screen above this one.
        assert_eq!(hidden([0.0, 1920.0, 2062.0], [0.0, 0.0, 0.0, 2062.0]), 0.0);
    }

    #[test]
    fn overlays_hang_clear_of_the_housing_and_stay_put_without_one() {
        assert_eq!(below(18.0, 0.0), 18.0);
        // 32 points of a 982 point screen on a layout 1200 high.
        assert_eq!(below(18.0, 39.0), 47.0);
        assert_eq!(below(80.0, 39.0), 80.0);
    }
}
