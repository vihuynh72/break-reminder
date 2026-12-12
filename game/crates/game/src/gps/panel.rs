//! The turn panel on top of the mini-map, the way a car's navigation shows
//! the next turn: its arrow on the route's blue, how far it is, the street
//! it turns onto, which lanes make it, and the time and distance to go.
//! Then the arrival. The arrows are drawn here, as the typeface has none.

use super::guide::{instruction, minutes, Move};
use super::{Nav, NextTurn, ROUTE};
use crate::hud::{tabular, BOLD};
use crate::minimap::Above;
use crate::street_names::distance;
use bevy::{
    asset::RenderAssetUsages,
    math::Vec2,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use std::collections::HashMap;

/// The arrow's box and the arrow in it, and a lane's arrow, points.
const BOX: f32 = 84.0;
const ARROW: u32 = 64;
pub(super) const LANE: u32 = 28;
/// Arrows are drawn with this many pixels to a point, a Retina screen's.
const DENSITY: u32 = 2;
/// Seconds the arrival shows.
const ARRIVED_FOR: f64 = 8.0;

#[derive(Component)]
pub(super) struct Panel;

#[derive(Component)]
pub(super) enum Field {
    Arrow,
    Distance,
    Street,
    Left,
    Place,
}

#[derive(Component)]
pub(super) struct Lanes;

#[derive(Component)]
pub(super) struct Footer;

/// The arrows, large for the panel and small for the lanes.
#[derive(Resource)]
pub(super) struct Arrows {
    pub large: HashMap<Move, Handle<Image>>,
    small: HashMap<Move, Handle<Image>>,
}

const MOVES: [Move; 9] = [
    Move::Straight,
    Move::SlightLeft,
    Move::Left,
    Move::SharpLeft,
    Move::SlightRight,
    Move::Right,
    Move::SharpRight,
    Move::UTurn,
    Move::Arrive,
];

pub(super) fn spawn(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    above: Single<Entity, With<Above>>,
) {
    let mut drawn = |size| -> HashMap<Move, Handle<Image>> {
        MOVES
            .iter()
            .map(|&m| (m, images.add(arrow(m, size))))
            .collect()
    };
    let arrows = Arrows {
        large: drawn(ARROW * DENSITY),
        small: drawn(LANE * DENSITY),
    };
    let px = Val::Px;
    let text = |field: Field, size: f32, bold: bool, color: Color| {
        (
            field,
            Text::new(""),
            TextFont {
                font: if bold { BOLD } else { default() }.into(),
                font_size: size.into(),
                font_features: tabular(),
                ..default()
            },
            TextColor(color),
            TextLayout::no_wrap(),
        )
    };
    let grey = Color::srgb(0.72, 0.75, 0.79);
    let panel = commands
        .spawn((
            Panel,
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                border: UiRect::all(px(2.0)),
                display: Display::None,
                overflow: Overflow::clip(),
                ..default()
            },
            BorderColor::all(Color::srgba(0.0, 0.0, 0.0, 0.75)),
            BackgroundColor(Color::srgba(0.03, 0.035, 0.045, 0.92)),
        ))
        .with_children(|panel| {
            panel
                .spawn(Node {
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
                        Field::Arrow,
                        ImageNode::new(arrows.large[&Move::Straight].clone()),
                        Node {
                            width: px(ARROW as f32),
                            height: px(ARROW as f32),
                            ..default()
                        },
                    ));
                    top.spawn(Node {
                        flex_direction: FlexDirection::Column,
                        justify_content: JustifyContent::Center,
                        padding: UiRect::horizontal(px(14.0)),
                        flex_grow: 1.0,
                        overflow: Overflow::clip(),
                        ..default()
                    })
                    .with_children(|words| {
                        words.spawn(text(Field::Distance, 34.0, true, Color::WHITE));
                        words.spawn(text(Field::Street, 21.0, true, Color::WHITE));
                    });
                });
            panel.spawn((
                Lanes,
                Node {
                    height: px(LANE as f32 + 10.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    column_gap: px(4.0),
                    display: Display::None,
                    ..default()
                },
                BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.45)),
            ));
            panel
                .spawn((
                    Footer,
                    Node {
                        height: px(30.0),
                        padding: UiRect::horizontal(px(12.0)),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::SpaceBetween,
                        column_gap: px(12.0),
                        border: UiRect::top(px(1.0)),
                        ..default()
                    },
                    BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.08)),
                ))
                .with_children(|footer| {
                    footer.spawn(text(Field::Left, 16.0, true, Color::WHITE));
                    footer.spawn(text(Field::Place, 15.0, false, grey));
                });
        })
        .id();
    // The first child of the stack sits on the map.
    commands.entity(*above).insert_children(0, &[panel]);
    commands.insert_resource(arrows);
}

/// What the panel shows.
#[derive(Default, PartialEq)]
pub(super) struct Shown {
    act: Option<Move>,
    distance: String,
    street: String,
    left: String,
    place: String,
    lanes: Vec<(Move, bool)>,
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub(super) fn show(
    mut commands: Commands,
    nav: Res<Nav>,
    time: Res<Time<Real>>,
    arrows: Res<Arrows>,
    mut last: Local<Shown>,
    mut panel: Single<&mut Node, With<Panel>>,
    mut fields: Query<(&Field, Option<&mut Text>, Option<&mut ImageNode>)>,
    lanes: Single<(Entity, &mut Node), (With<Lanes>, Without<Panel>)>,
    mut footer: Single<&mut Node, (With<Footer>, Without<Panel>, Without<Lanes>)>,
    mut next_turn: ResMut<NextTurn>,
) {
    let now = time.elapsed_secs_f64();
    let plan = nav.trip.as_ref().and_then(|t| t.plan.as_ref());
    let turn = plan.filter(|p| p.next().act != Move::Arrive);
    next_turn.set_if_neq(NextTurn(turn.map(|p| p.next().at - p.done)));
    let shown = match (&nav.trip, &nav.arrived) {
        (Some(trip), _) => match &trip.plan {
            Some(plan) => {
                let next = plan.next();
                let (meters, seconds) = plan.left();
                let street = match next.act {
                    Move::Arrive => trip.name.clone(),
                    _ if next.onto.is_empty() => instruction(next, &trip.name),
                    _ => next.onto.clone(),
                };
                Shown {
                    act: Some(next.act),
                    distance: distance(next.at - plan.done),
                    street,
                    left: format!("{} · {}", minutes(seconds), distance(meters)),
                    // Arriving, the name is already on the line above.
                    place: if next.act == Move::Arrive {
                        String::new()
                    } else {
                        trip.name.clone()
                    },
                    lanes: next.lanes.clone(),
                }
            }
            None => Shown {
                act: Some(Move::Arrive),
                distance: "No route".into(),
                street: trip.name.clone(),
                ..default()
            },
        },
        (None, Some((name, side, at))) if now - at < ARRIVED_FOR => Shown {
            act: Some(Move::Arrive),
            distance: "Arrived".into(),
            street: name.clone(),
            left: if side.is_empty() {
                String::new()
            } else {
                format!("On your {side}")
            },
            ..default()
        },
        _ => Shown::default(),
    };
    if *last == shown {
        return;
    }
    panel.display = if shown.act.is_some() {
        Display::Flex
    } else {
        Display::None
    };
    footer.display = if shown.left.is_empty() {
        Display::None
    } else {
        Display::Flex
    };
    for (field, text, image) in &mut fields {
        let words = match field {
            Field::Distance => &shown.distance,
            Field::Street => &shown.street,
            Field::Left => &shown.left,
            Field::Place => &shown.place,
            Field::Arrow => {
                if let (Some(mut image), Some(act)) = (image, shown.act) {
                    image.image = arrows.large[&act].clone();
                }
                continue;
            }
        };
        if let Some(mut text) = text {
            text.0.clone_from(words);
        }
    }
    if shown.lanes != last.lanes {
        let (entity, mut node) = lanes.into_inner();
        node.display = if shown.lanes.is_empty() {
            Display::None
        } else {
            Display::Flex
        };
        lane_row(&mut commands, entity, &shown.lanes, &arrows);
    }
    *last = shown;
}

/// Fills `row` with an arrow for each lane, those that make the move lit.
pub(super) fn lane_row(
    commands: &mut Commands,
    row: Entity,
    lanes: &[(Move, bool)],
    arrows: &Arrows,
) {
    commands
        .entity(row)
        .despawn_children()
        .with_children(|row| {
            for &(act, makes) in lanes {
                let (tint, back) = if makes {
                    (Color::WHITE, ROUTE.with_alpha(0.55))
                } else {
                    (Color::srgba(1.0, 1.0, 1.0, 0.3), Color::NONE)
                };
                row.spawn((
                    Node {
                        width: Val::Px(LANE as f32 + 6.0),
                        height: Val::Px(LANE as f32 + 6.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border_radius: BorderRadius::all(Val::Px(4.0)),
                        ..default()
                    },
                    BackgroundColor(back),
                ))
                .with_child((
                    ImageNode::new(arrows.small[&act].clone()).with_color(tint),
                    Node {
                        width: Val::Px(LANE as f32),
                        height: Val::Px(LANE as f32),
                        ..default()
                    },
                ));
            }
        });
}

/// An arrow for a move, white on clear, `size` pixels square: a stem from
/// the bottom that bends as the move does and ends in a head. Arriving is
/// a map pin.
pub(super) fn arrow(m: Move, size: u32) -> Image {
    // The path as a turtle walks it from the bottom middle, facing up: a
    // run up, then a bend of so many degrees on a radius, then a run on.
    let (bend, radius, on) = match m {
        Move::Straight | Move::Arrive => (0.0, 0.0, 0.0),
        Move::SlightLeft => (45.0, 0.25, 0.14),
        Move::Left => (90.0, 0.2, 0.12),
        Move::SharpLeft => (135.0, 0.17, 0.1),
        Move::UTurn => (180.0, 0.2, 0.16),
        Move::SlightRight => (-45.0, 0.25, 0.14),
        Move::Right => (-90.0, 0.2, 0.12),
        Move::SharpRight => (-135.0, 0.17, 0.1),
    };
    let mut path = vec![Vec2::ZERO, Vec2::new(0.0, 0.42)];
    let mut heading = std::f32::consts::FRAC_PI_2;
    let steps = 16;
    let turn = f32::to_radians(bend) / steps as f32;
    for _ in 0..steps {
        let at = *path.last().unwrap();
        // A chord of the arc.
        let chord = 2.0 * radius * (turn.abs() / 2.0).sin();
        heading += turn / 2.0;
        path.push(at + Vec2::from_angle(heading) * chord);
        heading += turn / 2.0;
    }
    let end = *path.last().unwrap() + Vec2::from_angle(heading) * on;
    path.push(end);
    let dir = Vec2::from_angle(heading);
    let head = [
        end + dir * 0.26,
        end + dir.perp() * 0.22,
        end - dir.perp() * 0.22,
    ];
    let pin = m == Move::Arrive;
    // Fit the shape in the square with a margin, y down.
    let points = path.iter().chain(&head);
    let (lo, hi) = points.fold((Vec2::INFINITY, Vec2::NEG_INFINITY), |(lo, hi), &p| {
        (lo.min(p), hi.max(p))
    });
    let (lo, hi) = if pin {
        (Vec2::new(-0.5, 0.0), Vec2::new(0.5, 1.0))
    } else {
        (lo, hi)
    };
    let half = 0.07;
    let scale = 0.86 / ((hi - lo).max_element() + 2.0 * half);
    let middle = (lo + hi) / 2.0;
    let n = size as f32;
    let to_px = |p: Vec2| {
        let q = (p - middle) * scale;
        Vec2::new(0.5 + q.x, 0.5 - q.y) * n
    };
    let path: Vec<Vec2> = path.iter().map(|&p| to_px(p)).collect();
    let head = head.map(to_px);
    let stroke = half * scale * n;
    let mut data = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
            // Coverage from the distance to the shape's edge, inside negative.
            let edge = if pin {
                let (top, r) = (Vec2::new(0.5, 0.36) * n, 0.3 * n);
                let ring = p.distance(top) - r;
                let hole = 0.11 * n - p.distance(top);
                let tip = triangle(
                    p,
                    [
                        Vec2::new(0.5, 0.94) * n,
                        top + Vec2::new(0.26, 0.15) * n,
                        top + Vec2::new(-0.26, 0.15) * n,
                    ],
                );
                ring.min(tip).max(hole)
            } else {
                let line = path
                    .windows(2)
                    .map(|w| segment(p, w[0], w[1]))
                    .fold(f32::INFINITY, f32::min);
                (line - stroke).min(triangle(p, head))
            };
            let alpha = (0.5 - edge).clamp(0.0, 1.0);
            data.extend([255, 255, 255, (alpha * 255.0) as u8]);
        }
    }
    Image::new(
        Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}

fn segment(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_squared().max(1e-6)).clamp(0.0, 1.0);
    p.distance(a + ab * t)
}

/// Signed distance to a triangle: negative inside.
fn triangle(p: Vec2, [a, b, c]: [Vec2; 3]) -> f32 {
    let outside = segment(p, a, b).min(segment(p, b, c)).min(segment(p, c, a));
    let side = |u: Vec2, v: Vec2| (v - u).perp_dot(p - u);
    let (d1, d2, d3) = (side(a, b), side(b, c), side(c, a));
    let inside = (d1 >= 0.0 && d2 >= 0.0 && d3 >= 0.0) || (d1 <= 0.0 && d2 <= 0.0 && d3 <= 0.0);
    if inside {
        -outside
    } else {
        outside
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The arrow's ink: its share of the square, and its middle in pixels,
    /// x right and y down.
    fn ink(m: Move) -> (f32, Vec2) {
        let size = 32;
        let image = arrow(m, size);
        let data = image.data.unwrap();
        let (mut total, mut middle) = (0.0, Vec2::ZERO);
        for (k, px) in data.chunks(4).enumerate() {
            let a = f32::from(px[3]) / 255.0;
            total += a;
            middle += Vec2::new((k as u32 % size) as f32, (k as u32 / size) as f32) * a;
        }
        (total / (size * size) as f32, middle / total)
    }

    #[test]
    fn arrows_point_the_way_they_turn() {
        for m in MOVES {
            let (share, _) = ink(m);
            assert!((0.08..0.5).contains(&share), "{m:?} {share}");
        }
        // Right arrows are left ones in a mirror, and differ from straight.
        for (left, right) in [
            (Move::SlightLeft, Move::SlightRight),
            (Move::Left, Move::Right),
            (Move::SharpLeft, Move::SharpRight),
        ] {
            let (l, r) = (ink(left), ink(right));
            assert!((l.0 - r.0).abs() < 0.01 && (l.1.x + r.1.x - 31.0).abs() < 0.5);
            assert!((l.1 - ink(Move::Straight).1).length() > 1.0, "{left:?}");
        }
        assert!((ink(Move::Straight).1.x - 15.5).abs() < 0.5);
    }
}
