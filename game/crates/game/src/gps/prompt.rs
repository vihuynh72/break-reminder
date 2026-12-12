//! The next turn across the top of the view as it comes up, large enough to
//! read in a glance off the road: its arrow, the distance counting down, the
//! street, the lanes that make it, and a bar that runs out at the turn,
//! with a soft chime from the dashboard. It shows early enough to change
//! lanes and stays out of the way between turns.

use super::guide::{instruction, Move};
use super::panel::{lane_row, Arrows, LANE};
use super::{Nav, ROUTE};
use crate::car::Player;
use crate::hud::{tabular, BOLD};
use crate::session::{Phase, Session};
use crate::sound::{CueKind, SoundCue};
use crate::street_names::distance;
use bevy::{math::DVec3, prelude::*};

/// The prompt shows this far before a turn, m, or this many seconds before
/// it at the car's speed when that is further.
const FROM: f64 = 250.0;
const FROM_SECONDS: f64 = 14.0;
/// The arrow's box and the arrow in it, points.
const BOX: f32 = 100.0;
const ARROW: f32 = 76.0;
/// How loud the chime is, 0 to 1, and how far apart two turns must be, m,
/// for each to have one: a route planned again keeps its turns' places.
const CHIME: (f32, f64) = (0.7, 15.0);

#[derive(Component)]
pub(super) struct Prompt;

#[derive(Component)]
pub(super) enum Part {
    Arrow,
    Distance,
    Street,
    Lanes,
    Bar,
}

pub(super) fn spawn(mut commands: Commands) {
    let px = Val::Px;
    let text = |part: Part, size: f32, color: Color| {
        (
            part,
            Text::new(""),
            TextFont {
                font: BOLD.into(),
                font_size: size.into(),
                font_features: tabular(),
                ..default()
            },
            TextColor(color),
            TextLayout::no_wrap(),
        )
    };
    commands
        .spawn((
            Prompt,
            Node {
                position_type: PositionType::Absolute,
                top: px(18.0),
                width: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                display: Display::None,
                ..default()
            },
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    min_width: px(400.0),
                    flex_direction: FlexDirection::Column,
                    border_radius: BorderRadius::all(px(10.0)),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.03, 0.035, 0.045, 0.88)),
                BoxShadow::new(
                    Color::BLACK.with_alpha(0.45),
                    px(0.0),
                    px(4.0),
                    px(0.0),
                    px(16.0),
                ),
            ))
            .with_children(|card| {
                card.spawn(Node {
                    height: px(BOX),
                    ..default()
                })
                .with_children(|top| {
                    top.spawn((
                        Node {
                            width: px(BOX),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BackgroundColor(ROUTE),
                    ))
                    .with_child((
                        Part::Arrow,
                        ImageNode::default(),
                        Node {
                            width: px(ARROW),
                            height: px(ARROW),
                            ..default()
                        },
                    ));
                    top.spawn(Node {
                        flex_direction: FlexDirection::Column,
                        justify_content: JustifyContent::Center,
                        padding: UiRect::new(px(18.0), px(24.0), px(0.0), px(2.0)),
                        ..default()
                    })
                    .with_children(|words| {
                        words.spawn(text(Part::Distance, 54.0, Color::WHITE));
                        words.spawn(text(Part::Street, 27.0, Color::srgb(0.86, 0.88, 0.9)));
                    });
                });
                card.spawn((
                    Part::Lanes,
                    Node {
                        height: px(LANE as f32 + 10.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        column_gap: px(4.0),
                        display: Display::None,
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.4)),
                ));
                card.spawn((
                    Node {
                        height: px(5.0),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.12)),
                ))
                .with_child((
                    Part::Bar,
                    Node {
                        height: Val::Percent(100.0),
                        ..default()
                    },
                    BackgroundColor(ROUTE),
                ));
            });
        });
}

/// The manoeuvre the prompt shows, by its route and where it is along it,
/// and the distance the prompt first showed at, which the bar counts down
/// from. It stays up as the car slows.
#[derive(Default)]
pub(super) struct Showing(Option<(u32, f64, f64)>);

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn show(
    mut commands: Commands,
    nav: Res<Nav>,
    player: Res<Player>,
    session: Res<Session>,
    arrows: Res<Arrows>,
    mut showing: Local<Showing>,
    mut chimed: Local<Option<DVec3>>,
    mut cues: MessageWriter<SoundCue>,
    mut lanes_shown: Local<Vec<(Move, bool)>>,
    mut root: Single<&mut Node, With<Prompt>>,
    mut parts: Query<
        (
            Entity,
            &Part,
            &mut Node,
            Option<&mut Text>,
            Option<&mut ImageNode>,
        ),
        Without<Prompt>,
    >,
) {
    let plan = nav.trip.as_ref().and_then(|t| t.plan.as_ref());
    // The parking message takes the top of the view at the end of a break.
    let parking = matches!(session.phase, Phase::Parking { .. } | Phase::Fading { .. });
    let due = plan.filter(|_| !parking).and_then(|p| {
        let next = p.next();
        let left = next.at - p.done;
        let from = match showing.0 {
            Some((v, at, from)) if (v, at) == (nav.version, next.at) => from,
            _ => FROM.max(FROM_SECONDS * player.now.speed),
        };
        (left <= from).then_some((next, left, from, p.line.at(next.at)))
    });
    let Some((next, left, from, place)) = due else {
        if showing.0.take().is_some() {
            root.display = Display::None;
        }
        return;
    };
    if showing.0.is_none() {
        root.display = Display::Flex;
    }
    if chimed.is_none_or(|p| p.distance(place) > CHIME.1) {
        *chimed = Some(place);
        cues.write(SoundCue {
            at: player.now.pos,
            kind: CueKind::Chime,
            strength: CHIME.0,
        });
    }
    showing.0 = Some((nav.version, next.at, from));
    let trip = nav.trip.as_ref().expect("a plan has a trip");
    let street = match next.act {
        Move::Arrive if next.side.is_empty() => trip.name.clone(),
        Move::Arrive => format!("{}, on the {}", trip.name, next.side),
        _ if next.onto.is_empty() => instruction(next, &trip.name),
        _ => next.onto.clone(),
    };
    for (entity, part, mut node, text, image) in &mut parts {
        match part {
            Part::Arrow => {
                if let Some(mut image) = image {
                    if image.image != arrows.large[&next.act] {
                        image.image = arrows.large[&next.act].clone();
                    }
                }
            }
            Part::Distance | Part::Street => {
                let wanted = match part {
                    Part::Distance => distance(left.max(0.0)),
                    _ => street.clone(),
                };
                if let Some(mut text) = text {
                    if text.0 != wanted {
                        text.0 = wanted;
                    }
                }
            }
            Part::Lanes => {
                if *lanes_shown != next.lanes {
                    lanes_shown.clone_from(&next.lanes);
                    node.display = if next.lanes.is_empty() {
                        Display::None
                    } else {
                        Display::Flex
                    };
                    lane_row(&mut commands, entity, &next.lanes, &arrows);
                }
            }
            Part::Bar => {
                node.width = Val::Percent((100.0 * left / from).clamp(0.0, 100.0) as f32);
            }
        }
    }
}
