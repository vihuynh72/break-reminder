//! Overlays until the cockpit gauges exist: speed, gear and revs bottom
//! left, the break time left top right, the parking message with its keys,
//! and the fade to black as the drive ends. All on-screen text is set in
//! Barlow Semi Condensed, drawn from California's road signs and plates.

use crate::car::Player;
use crate::session::{Phase, Session, FADE};
use bevy::{asset::uuid_handle, prelude::*, text::FontFeatureTag};

/// The heavier weight, for figures and names read at a glance. Every
/// other text takes the medium weight, which replaces the engine's default.
pub const BOLD: Handle<Font> = uuid_handle!("5a0f7a52-3c1e-4d8e-9a57-0b6f2d1c9e41");

/// Figures that keep their width as they change.
pub fn tabular() -> bevy::text::FontFeatures {
    [FontFeatureTag::TABULAR_FIGURES].into()
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum Hud {
    Speed,
    Gear,
    Clock,
    Message,
    /// The keys for what the message asks.
    Hint,
}

/// The speed, gear and revs, hidden in the cockpit, whose dials show them.
#[derive(Component)]
struct Gauges;

/// The rev bar's fill.
#[derive(Component)]
struct Revs;

#[derive(Component)]
pub struct Fade;

/// The panel the message and its keys sit on.
#[derive(Component)]
struct Banner;

const PARK: &str = "Break's over. Time to park.";
const PARK_KEYS: &str =
    "Stop anywhere and pull the handbrake (Space)   ·   Return parks for you   ·   Esc menu";
const PARKING: &str = "Parking";
/// The rev bar: its width and height, points, and the colors below and near
/// the redline.
const REV_BAR: (f32, f32) = (150.0, 5.0);
const AMBER: Color = Color::srgb(1.0, 0.82, 0.3);
const RED: Color = Color::srgb(1.0, 0.3, 0.22);

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        let mut fonts = app.world_mut().resource_mut::<Assets<Font>>();
        let font = |bytes: &[u8]| Font::from_bytes(bytes.to_vec());
        fonts
            .insert(
                AssetId::default(),
                font(include_bytes!(
                    "../../../../assets/fonts/BarlowSemiCondensed-Medium.ttf"
                )),
            )
            .expect("the default font slot takes a font");
        fonts
            .insert(
                &BOLD,
                font(include_bytes!(
                    "../../../../assets/fonts/BarlowSemiCondensed-SemiBold.ttf"
                )),
            )
            .expect("the bold font slot takes a font");
        app.add_systems(Startup, spawn).add_systems(Update, update);
    }
}

fn spawn(mut commands: Commands) {
    let px = Val::Px;
    let shadow = TextShadow {
        offset: Vec2::splat(1.5),
        color: Color::BLACK.with_alpha(0.7),
    };
    let text = |hud: Hud, size: f32, bold: bool| {
        (
            hud,
            Text::new(""),
            TextFont {
                font: if bold { BOLD } else { default() }.into(),
                font_size: size.into(),
                font_features: tabular(),
                ..default()
            },
            TextColor(Color::WHITE),
            shadow,
        )
    };
    let label = |words: &str| {
        (
            Text::new(words),
            TextFont::from_font_size(15.0),
            TextColor(Color::srgb(0.78, 0.8, 0.83)),
            shadow,
        )
    };
    // Bottom left: the speed large, its unit and the gear beside it, and
    // the revs as a bar underneath.
    commands
        .spawn((
            Gauges,
            Node {
                position_type: PositionType::Absolute,
                left: px(32.0),
                bottom: px(26.0),
                flex_direction: FlexDirection::Column,
                row_gap: px(4.0),
                ..default()
            },
        ))
        .with_children(|gauges| {
            gauges
                .spawn(Node {
                    align_items: AlignItems::FlexEnd,
                    column_gap: px(8.0),
                    ..default()
                })
                .with_children(|row| {
                    row.spawn((
                        text(Hud::Speed, 64.0, true),
                        Node {
                            min_width: px(96.0),
                            justify_content: JustifyContent::FlexEnd,
                            ..default()
                        },
                        TextLayout::justify(Justify::Right),
                    ));
                    // Lifted from the bottom of the line to the figures' baseline.
                    row.spawn((
                        label("MPH"),
                        Node {
                            margin: UiRect::bottom(px(13.0)),
                            ..default()
                        },
                    ));
                    row.spawn((
                        Node {
                            min_width: px(30.0),
                            padding: UiRect::axes(px(6.0), px(1.0)),
                            margin: UiRect {
                                left: px(6.0),
                                bottom: px(12.0),
                                ..default()
                            },
                            justify_content: JustifyContent::Center,
                            border: UiRect::all(px(1.5)),
                            border_radius: BorderRadius::all(px(4.0)),
                            ..default()
                        },
                        BorderColor::all(AMBER),
                        BackgroundColor(Color::srgba(0.02, 0.02, 0.03, 0.55)),
                    ))
                    .with_child(text(Hud::Gear, 24.0, true));
                });
            gauges
                .spawn((
                    Node {
                        width: px(REV_BAR.0),
                        height: px(REV_BAR.1),
                        border_radius: BorderRadius::all(px(2.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.18)),
                ))
                .with_child((
                    Revs,
                    Node {
                        height: Val::Percent(100.0),
                        border_radius: BorderRadius::all(px(2.0)),
                        ..default()
                    },
                    BackgroundColor(AMBER),
                ));
        });
    commands.spawn((
        text(Hud::Clock, 28.0, true),
        Node {
            position_type: PositionType::Absolute,
            right: px(32.0),
            top: px(24.0),
            ..default()
        },
    ));
    commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            top: px(80.0),
            width: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            ..default()
        })
        .with_child((
            Banner,
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(6.0),
                padding: UiRect::axes(px(28.0), px(12.0)),
                border_radius: BorderRadius::all(px(12.0)),
                ..default()
            },
            // Readable over a bright sky.
            BackgroundColor(Color::srgba(0.02, 0.02, 0.03, 0.6)),
            Visibility::Hidden,
            children![text(Hud::Message, 34.0, true), text(Hud::Hint, 21.0, false)],
        ));
    commands.spawn((
        Fade,
        Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            ..default()
        },
        BackgroundColor(Color::NONE),
        GlobalZIndex(10),
    ));
}

#[allow(clippy::type_complexity)]
fn update(
    session: Res<Session>,
    player: Res<Player>,
    cockpit: Res<crate::car::CockpitView>,
    time: Res<Time<Real>>,
    mut texts: Query<(&Hud, &mut Text)>,
    mut gauges: Single<&mut Visibility, (With<Gauges>, Without<Banner>)>,
    mut banner: Single<&mut Visibility, With<Banner>>,
    mut revs: Single<(&mut Node, &mut BackgroundColor), (With<Revs>, Without<Fade>)>,
    mut fade: Single<&mut BackgroundColor, With<Fade>>,
) {
    // The session's clock, which the break's times are on.
    let now = crate::session::now(&time);
    let t = &player.now;
    for (hud, mut text) in &mut texts {
        let wanted = match (hud, session.phase) {
            (Hud::Speed, _) => format!("{:.0}", t.vel.length() / 0.44704),
            (Hud::Gear, _) => match t.gear {
                -1 => "R".to_string(),
                0 => "N".to_string(),
                g => g.to_string(),
            },
            (Hud::Clock, Phase::Driving { ends }) => {
                let left = (ends - now).max(0.0).ceil() as u64;
                format!("{}:{:02}", left / 60, left % 60)
            }
            (Hud::Message, Phase::Parking { .. }) => PARK.to_string(),
            (Hud::Hint, Phase::Parking { .. }) => PARK_KEYS.to_string(),
            (Hud::Message, Phase::Fading { .. }) => PARKING.to_string(),
            _ => String::new(),
        };
        if text.0 != wanted {
            text.0 = wanted;
        }
    }
    gauges.set_if_neq(if cockpit.0 {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    });
    banner.set_if_neq(match session.phase {
        Phase::Parking { .. } | Phase::Fading { .. } => Visibility::Inherited,
        _ => Visibility::Hidden,
    });
    let engine = &player.spec.engine;
    let share = (t.rpm / engine.redline_rpm).clamp(0.0, 1.0) as f32;
    let (node, color) = &mut *revs;
    node.width = Val::Percent(100.0 * share);
    color.0 = if share > 0.9 { RED } else { AMBER };
    let dark = match session.phase {
        Phase::Fading { done, .. } => (1.0 - (done - now) / FADE).clamp(0.0, 1.0),
        Phase::Over(_) => 1.0,
        _ => 0.0,
    };
    fade.0 = Color::BLACK.with_alpha(dark as f32);
}
