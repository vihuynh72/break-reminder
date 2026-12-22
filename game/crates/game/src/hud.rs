//! The overlays both views share: speed, the road's limit, gear and revs
//! bottom left, the time left top right, what happens once the break is over,
//! and the fade to black as the drive ends. All on-screen text is set in
//! Barlow Semi Condensed, drawn from California's road signs and plates.

use crate::car::Player;
use crate::coach::{cap, words, Floor, Voice};
use crate::minimap::MARGIN;
use crate::session::{Phase, Session, Spot, FADE};
use crate::street_names::Whereabouts;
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
    Limit,
    Gear,
    Clock,
    Message,
    /// When the car parks itself.
    Grace,
}

/// The speed limit's sign, out of sight until the car has been on a street.
#[derive(Component)]
struct LimitSign;

/// The rev bar's fill.
#[derive(Component)]
struct Revs;

#[derive(Component)]
pub struct Fade;

/// What comes and goes with the break.
#[derive(Component, Clone, Copy)]
enum Panel {
    /// The message once the break is over, and under it what to do.
    Banner,
    Ask,
    /// How to finish: in the bay while it is in reach, or by the key alone.
    Bay,
    Finish,
    /// The time left, and beside it the key to park once the banner is away.
    Timer,
    ParkKey,
}

const OVER: &str = "Break's over";
const PARKING: &str = "Parking";
/// The end of the break is told in full this long, s, and again for the last
/// seconds before the car parks itself.
const TOLD: f64 = 12.0;
const LAST: f64 = 15.0;
/// Whether the end of the break is told in full, `over` s after it with
/// `left` s to go on driving, or only with the time left.
fn in_full(over: f64, left: f64) -> bool {
    over < TOLD || left < LAST
}

fn clock(left: f64) -> String {
    let left = left.max(0.0).ceil() as u64;
    format!("{}:{:02}", left / 60, left % 60)
}

/// The dark panel under text over the view.
pub const PANEL: Color = Color::srgba(0.03, 0.035, 0.045, 0.78);
/// The same under a card with something to read, whatever is behind it.
pub const CARD: Color = Color::srgba(0.03, 0.035, 0.045, 0.9);
/// The speed turns this far over the limit, mph.
const WELL_OVER: u32 = 10;
/// The rev bar's height, points, and the colors below and near the redline.
const REV_BAR: f32 = 6.0;
const AMBER: Color = Color::srgb(1.0, 0.82, 0.3);
const RED: Color = Color::srgb(1.0, 0.3, 0.22);
/// The speed's color well over the limit.
const FAST: Color = Color::srgb(1.0, 0.5, 0.36);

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
    // Bottom left, on a dark panel that reads over pale asphalt and dark
    // trees alike: the speed large, the gear and unit beside it, the road's
    // limit as its sign, and the revs as a bar underneath.
    let black = Color::srgb(0.05, 0.05, 0.06);
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(MARGIN),
                bottom: px(MARGIN),
                padding: UiRect::new(px(16.0), px(18.0), px(6.0), px(14.0)),
                flex_direction: FlexDirection::Column,
                row_gap: px(4.0),
                border_radius: BorderRadius::all(px(10.0)),
                ..default()
            },
            BackgroundColor(PANEL),
        ))
        .with_children(|gauges| {
            gauges
                .spawn(Node {
                    align_items: AlignItems::Center,
                    column_gap: px(14.0),
                    ..default()
                })
                .with_children(|row| {
                    row.spawn((
                        text(Hud::Speed, 78.0, true),
                        Node {
                            min_width: px(112.0),
                            ..default()
                        },
                        TextLayout::justify(Justify::Right),
                    ));
                    row.spawn(Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: px(4.0),
                        ..default()
                    })
                    .with_children(|column| {
                        column
                            .spawn((
                                Node {
                                    min_width: px(38.0),
                                    padding: UiRect::axes(px(6.0), px(1.0)),
                                    justify_content: JustifyContent::Center,
                                    border: UiRect::all(px(1.5)),
                                    border_radius: BorderRadius::all(px(4.0)),
                                    ..default()
                                },
                                BorderColor::all(AMBER),
                            ))
                            .with_child(text(Hud::Gear, 24.0, true));
                        column.spawn((
                            Text::new("MPH"),
                            TextFont {
                                font: BOLD.into(),
                                font_size: 20.0.into(),
                                ..default()
                            },
                            TextColor(Color::srgb(0.86, 0.88, 0.9)),
                        ));
                    });
                    row.spawn((
                        LimitSign,
                        Node {
                            min_width: px(54.0),
                            padding: UiRect::axes(px(6.0), px(3.0)),
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            border: UiRect::all(px(2.0)),
                            border_radius: BorderRadius::all(px(5.0)),
                            ..default()
                        },
                        BorderColor::all(black),
                        BackgroundColor(Color::srgb(0.95, 0.95, 0.94)),
                        Outline::new(px(2.0), px(0.0), Color::srgb(0.95, 0.95, 0.94)),
                        Visibility::Hidden,
                    ))
                    .with_children(|sign| {
                        for (hud, words, size) in
                            [(None, "LIMIT", 13.0), (Some(Hud::Limit), "", 32.0)]
                        {
                            let mut line = sign.spawn((
                                Text::new(words),
                                TextFont {
                                    font: BOLD.into(),
                                    font_size: size.into(),
                                    font_features: tabular(),
                                    ..default()
                                },
                                TextColor(black),
                            ));
                            if let Some(hud) = hud {
                                line.insert(hud);
                            }
                        }
                    });
                });
            gauges
                .spawn((
                    Node {
                        width: Val::Percent(100.0),
                        height: px(REV_BAR),
                        border_radius: BorderRadius::all(px(3.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.18)),
                ))
                .with_child((
                    Revs,
                    Node {
                        height: Val::Percent(100.0),
                        border_radius: BorderRadius::all(px(3.0)),
                        ..default()
                    },
                    BackgroundColor(AMBER),
                ));
        });
    commands
        .spawn((
            Panel::Timer,
            Node {
                position_type: PositionType::Absolute,
                right: px(MARGIN),
                top: px(MARGIN),
                align_items: AlignItems::Center,
                column_gap: px(18.0),
                padding: UiRect::axes(px(16.0), px(6.0)),
                border_radius: BorderRadius::all(px(10.0)),
                display: Display::None,
                ..default()
            },
            BackgroundColor(PANEL),
        ))
        .with_children(|timer| {
            timer.spawn((
                Panel::ParkKey,
                Node {
                    align_items: AlignItems::Center,
                    column_gap: px(10.0),
                    ..default()
                },
                children![cap("RETURN", 20.0), words("to park", 24.0, Color::WHITE)],
            ));
            timer.spawn(text(Hud::Clock, 28.0, true));
        });
    commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            top: px(80.0),
            width: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            ..default()
        })
        .with_child((
            Panel::Banner,
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(10.0),
                padding: UiRect::axes(px(32.0), px(18.0)),
                border_radius: BorderRadius::all(px(14.0)),
                display: Display::None,
                ..default()
            },
            BackgroundColor(CARD),
            children![
                text(Hud::Message, 44.0, true),
                (
                    Panel::Ask,
                    Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: px(10.0),
                        ..default()
                    },
                    children![
                        (
                            Node {
                                align_items: AlignItems::Center,
                                column_gap: px(12.0),
                                ..default()
                            },
                            children![
                                (
                                    Panel::Bay,
                                    words("Stop in the green bay, or press", 30.0, Color::WHITE)
                                ),
                                cap("RETURN", 26.0),
                                (
                                    Panel::Finish,
                                    words("to park and finish", 30.0, Color::WHITE)
                                )
                            ],
                        ),
                        text(Hud::Grace, 26.0, false),
                    ],
                )
            ],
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
        // It lies over the open map, whose clicks it would take.
        Pickable::IGNORE,
    ));
}

#[allow(clippy::type_complexity)]
fn update(
    session: Res<Session>,
    player: Res<Player>,
    whereabouts: Res<Whereabouts>,
    rescue: Res<crate::rescue::Rescue>,
    time: Res<Time<Real>>,
    mut floor: ResMut<Floor>,
    mut texts: Query<(&Hud, &mut Text, &mut TextColor)>,
    mut sign: Single<&mut Visibility, With<LimitSign>>,
    mut panels: Query<(&Panel, &mut Node), Without<Revs>>,
    mut over_at: Local<Option<f64>>,
    mut revs: Single<(&mut Node, &mut BackgroundColor), (With<Revs>, Without<Fade>)>,
    mut fade: Single<&mut BackgroundColor, With<Fade>>,
) {
    // The session's clock, which the break's times are on.
    let now = crate::session::now(&time);
    let t = &player.now;
    let speed = (t.vel.length() / 0.44704).round() as u32;
    let limit = whereabouts.limit;
    for (hud, mut text, mut color) in &mut texts {
        let wanted = match (hud, session.phase) {
            (Hud::Speed, _) => speed.to_string(),
            (Hud::Limit, _) => limit.to_string(),
            (Hud::Gear, _) => crate::car::gear_label(&player),
            (
                Hud::Clock,
                Phase::Driving { ends }
                | Phase::Parking {
                    grace_ends: ends, ..
                },
            ) => format!("{} left", clock(ends - now)),
            (Hud::Message, Phase::Parking { .. }) => OVER.to_string(),
            (Hud::Grace, Phase::Parking { grace_ends, .. }) => format!(
                "Or keep driving. The car parks itself in {}.",
                clock(grace_ends - now)
            ),
            (Hud::Message, Phase::Fading { .. }) => PARKING.to_string(),
            _ => String::new(),
        };
        if text.0 != wanted {
            text.0 = wanted;
        }
        if *hud == Hud::Speed {
            color.set_if_neq(TextColor(if limit > 0 && speed > limit + WELL_OVER {
                FAST
            } else {
                Color::WHITE
            }));
        }
    }
    sign.set_if_neq(if limit > 0 {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    });
    let parking = matches!(session.phase, Phase::Parking { .. });
    let told = match session.phase {
        Phase::Parking { grace_ends, .. } => {
            in_full(now - *over_at.get_or_insert(now), grace_ends - now)
        }
        Phase::Fading { .. } => true,
        _ => {
            *over_at = None;
            false
        }
    };
    let banner = floor.ask(Voice::BreakOver, told);
    let car = Spot {
        pos: t.pos,
        yaw: player.yaw(),
    };
    let bay = matches!(session.phase, Phase::Parking { spot, .. } if spot.in_reach(car));
    for (panel, mut node) in &mut panels {
        let on = match panel {
            Panel::Banner => banner,
            Panel::Ask => parking,
            Panel::Bay => bay,
            Panel::Finish => !bay,
            Panel::Timer => matches!(session.phase, Phase::Driving { .. }) || parking && !banner,
            Panel::ParkKey => parking,
        };
        let display = if on { Display::Flex } else { Display::None };
        if node.display != display {
            node.display = display;
        }
    }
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
    fade.0 = Color::BLACK.with_alpha(dark.max(rescue.shade()) as f32);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_end_of_the_break_is_told_as_it_comes_and_before_the_car_parks() {
        let grace = 300.0;
        let told = |over: f64| in_full(over, grace - over);
        assert!(told(0.0) && told(TOLD - 0.1));
        assert!(!told(TOLD) && !told(grace - LAST));
        assert!(told(grace - LAST + 0.1) && told(grace));
        assert_eq!(clock(271.2), "4:32");
        assert_eq!(clock(-1.0), "0:00");
    }
}
