//! The cockpit's moving parts: the steering wheel, the needles of the rev
//! counter, speedometer and boost gauge, and the gear lever, which moves
//! through its gate on each shift.

use super::Player;
use crate::camera::View;
use crate::{hud, Args};
use bevy::{prelude::*, world_serialization::WorldInstanceReady};
use pitstop_vehicle::Telemetry;

/// Whether the view is from the driver's seat, where the gauges show.
#[derive(Resource, Default, PartialEq)]
pub struct CockpitView(pub bool);

/// A moving node and its rotation at rest.
#[derive(Component)]
pub enum Part {
    /// Turns about its local z, the column.
    Steering(Quat),
    /// Turns clockwise about its local z by `sweep` from `min` to `max`.
    Needle {
        read: fn(&Telemetry) -> f64,
        rest: Quat,
        min: f32,
        max: f32,
        sweep: f32,
    },
    /// Leans from its pivot towards the knob's place in the gate.
    Lever(Quat),
}

/// Lever travel at the knob, m: half the way between neighboring planes of
/// the gate, from the middle row to a gear, and the knob's height over the
/// pivot.
const PLANE: f32 = 0.012;
const THROW: f32 = 0.045;
const KNOB: f32 = 0.17;
const MPH: f64 = 0.44704;

pub fn tag(
    ready: On<WorldInstanceReady>,
    children: Query<&Children>,
    nodes: Query<(&Name, &Transform, Option<&GltfExtras>)>,
    mut commands: Commands,
) {
    for node in children.iter_descendants(ready.entity) {
        let Ok((name, transform, extras)) = nodes.get(node) else {
            continue;
        };
        let rest = transform.rotation;
        let read: fn(&Telemetry) -> f64 = match name.as_str() {
            "steering_wheel" => {
                commands.entity(node).insert(Part::Steering(rest));
                continue;
            }
            "gear_lever" => {
                commands.entity(node).insert(Part::Lever(rest));
                continue;
            }
            "needle_tach" => |t| t.rpm / 1000.0,
            "needle_speed" => |t| t.speed / MPH,
            "needle_boost" => |t| t.boost,
            _ => continue,
        };
        let dial: serde_json::Value = extras
            .and_then(|e| serde_json::from_str(&e.value).ok())
            .unwrap_or_default();
        let get = |key: &str| dial[key].as_f64().unwrap_or_default() as f32;
        commands.entity(node).insert(Part::Needle {
            read,
            rest,
            min: get("min"),
            max: get("max"),
            sweep: get("sweep_deg").to_radians(),
        });
    }
}

/// Moves the parts between the last two steps.
pub fn animate(
    player: Res<Player>,
    time: Res<Time<Fixed>>,
    mut parts: Query<(&Part, &mut Transform)>,
) {
    let a = time.overstep_fraction_f64();
    let (before, now) = (&player.before, &player.now);
    let mix = |read: fn(&Telemetry) -> f64| (read(before) + (read(now) - read(before)) * a) as f32;
    for (part, mut transform) in &mut parts {
        transform.rotation = match *part {
            Part::Steering(rest) => rest * Quat::from_rotation_z(mix(|t| t.steering_wheel)),
            Part::Needle {
                read,
                rest,
                min,
                max,
                sweep,
            } => {
                let share = ((mix(read) - min) / (max - min)).clamp(0.0, 1.0);
                rest * Quat::from_rotation_z(-share * sweep)
            }
            Part::Lever(rest) => {
                let automatic = player.assists.auto_shift;
                let knob = |t: &Telemetry| {
                    let p = if automatic {
                        selector(t.gear)
                    } else {
                        gate(t.shift_from, t.gear, t.shift_progress as f32)
                    };
                    Vec3::new(p.x * PLANE, KNOB, p.y * THROW)
                };
                let lean = knob(before).lerp(knob(now), a as f32).normalize();
                rest * Quat::from_rotation_arc(Vec3::Y, lean)
            }
        };
    }
}

/// A gear's place in the gate: x across, R at -3, 1-2 at -1, 3-4 at 1 and
/// 5-6 at 3; y back from the middle row, R 1 3 5 at -1 and 2 4 6 at 1.
/// Neutral rests in the 3-4 plane.
fn slot(gear: i8) -> Vec2 {
    match gear {
        -1 => Vec2::new(-3.0, -1.0),
        0 => Vec2::new(1.0, 0.0),
        g => Vec2::new(
            f32::from((g - 1) / 2 * 2 - 1),
            if g % 2 == 1 { -1.0 } else { 1.0 },
        ),
    }
}

/// An automatic's lever, in a straight gate down the middle: R forward, N
/// in the middle row and D back, whichever gear the gearbox is in.
fn selector(gear: i8) -> Vec2 {
    Vec2::new(0.0, f32::from(gear.signum()))
}

/// Where the lever is `progress` of the way from `from` to `to`: out to the
/// middle row, across, and into the gear.
fn gate(from: i8, to: i8, progress: f32) -> Vec2 {
    let (a, b) = (slot(from), slot(to));
    let path = [a, a.with_y(0.0), b.with_y(0.0), b];
    let length: f32 = path.windows(2).map(|w| w[0].distance(w[1])).sum();
    let mut left = length * progress * progress * (3.0 - 2.0 * progress);
    for w in path.windows(2) {
        let d = w[0].distance(w[1]);
        if left <= d && d > 0.0 {
            return w[0].lerp(w[1], left / d);
        }
        left -= d;
    }
    b
}

/// The gear in the seat's view, where the overlay's gauges give way to the
/// dials but no dial shows the gear or the gearbox: the overlay's gear chip,
/// alone in its place.
#[derive(Component)]
pub struct SeatGear;

pub fn spawn_gear(mut commands: Commands) {
    let px = Val::Px;
    commands
        .spawn((
            SeatGear,
            Node {
                position_type: PositionType::Absolute,
                left: px(32.0),
                bottom: px(26.0),
                min_width: px(30.0),
                padding: UiRect::axes(px(6.0), px(1.0)),
                justify_content: JustifyContent::Center,
                border: UiRect::all(px(1.5)),
                border_radius: BorderRadius::all(px(4.0)),
                ..default()
            },
            BorderColor::all(Color::srgb(1.0, 0.82, 0.3)),
            BackgroundColor(Color::srgba(0.02, 0.02, 0.03, 0.55)),
            Visibility::Hidden,
        ))
        .with_child((
            Text::new(""),
            TextFont {
                font: hud::BOLD.into(),
                font_size: 24.0.into(),
                font_features: hud::tabular(),
                ..default()
            },
            TextColor(Color::WHITE),
        ));
}

pub fn show_gear(
    player: Res<Player>,
    cockpit: Res<CockpitView>,
    chip: Single<(&mut Visibility, &Children), With<SeatGear>>,
    mut texts: Query<&mut Text>,
) {
    let (mut shown, children) = chip.into_inner();
    shown.set_if_neq(if cockpit.0 {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    });
    let label = super::gear_label(&player);
    if let Some(mut text) = children.first().and_then(|&c| texts.get_mut(c).ok()) {
        if text.0 != label {
            text.0 = label;
        }
    }
}

/// Keeps [`CockpitView`] up to date.
pub fn view(view: Res<View>, args: Res<Args>, mut cockpit: ResMut<CockpitView>) {
    cockpit.set_if_neq(CockpitView(!view.chase && !args.fly && args.at.is_none()));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lever_runs_through_the_gate() {
        // At rest in a gear, and in neutral in the 3-4 plane.
        assert_eq!(gate(3, 3, 0.0), Vec2::new(1.0, -1.0));
        assert_eq!(gate(6, 6, 0.0), Vec2::new(3.0, 1.0));
        assert_eq!(gate(0, 0, 0.0), Vec2::new(1.0, 0.0));
        // 1 to 2 goes straight back through the middle row.
        assert_eq!(gate(1, 2, 0.5), Vec2::new(-1.0, 0.0));
        // 2 to 3 leaves 2, crosses the middle row and enters 3.
        let path: Vec<Vec2> = (0..=20).map(|i| gate(2, 3, i as f32 / 20.0)).collect();
        assert_eq!(
            (path[0], path[20]),
            (Vec2::new(-1.0, 1.0), Vec2::new(1.0, -1.0))
        );
        assert!(path.iter().all(|p| p.y == 0.0 || p.x == -1.0 || p.x == 1.0));
        assert!(path.windows(2).all(|w| w[0].distance(w[1]) < 0.4));
        // Reverse is forward in the far left plane.
        assert_eq!(gate(0, -1, 1.0), Vec2::new(-3.0, -1.0));
        // An automatic's lever stays in D through every gear.
        assert_eq!(selector(1), selector(5));
        assert_eq!([-1, 0, 3].map(selector), [Vec2::NEG_Y, Vec2::ZERO, Vec2::Y]);
    }
}
