//! Overlays until the cockpit gauges exist: speed, revs and gear bottom
//! left, the break time left top right, the parking message, and the fade
//! to black before the autopilot parks.

use crate::car::Player;
use crate::session::{Phase, Session, FADE};
use bevy::prelude::*;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum Hud {
    Gauges,
    Clock,
    Message,
}

#[derive(Component)]
pub struct Fade;

const MESSAGE: &str = "Break's over. Find a spot to park.";

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn).add_systems(Update, update);
    }
}

fn spawn(mut commands: Commands) {
    let text = |hud: Hud, size: f32, node: Node| {
        (
            hud,
            Text::new(""),
            TextFont::from_font_size(size),
            TextColor(Color::WHITE),
            TextShadow {
                offset: Vec2::splat(2.0),
                ..default()
            },
            node,
        )
    };
    let px = Val::Px;
    commands.spawn(text(
        Hud::Gauges,
        22.0,
        Node {
            position_type: PositionType::Absolute,
            left: px(28.0),
            bottom: px(24.0),
            ..default()
        },
    ));
    commands.spawn(text(
        Hud::Clock,
        22.0,
        Node {
            position_type: PositionType::Absolute,
            right: px(28.0),
            top: px(24.0),
            ..default()
        },
    ));
    commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            top: px(90.0),
            width: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            ..default()
        })
        .with_child(text(Hud::Message, 34.0, Node::default()));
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

fn update(
    session: Res<Session>,
    player: Res<Player>,
    cockpit: Res<crate::car::CockpitView>,
    time: Res<Time<Real>>,
    mut texts: Query<(&Hud, &mut Text)>,
    mut fade: Single<&mut BackgroundColor, With<Fade>>,
) {
    let now = time.elapsed_secs_f64();
    let t = &player.now;
    for (hud, mut text) in &mut texts {
        let wanted = match (hud, session.phase) {
            (Hud::Gauges, _) if !cockpit.0 => format!(
                "{:.0} mph    {:.0} rpm    {}",
                t.vel.length() / 0.44704,
                t.rpm,
                match t.gear {
                    -1 => "R".to_string(),
                    0 => "N".to_string(),
                    g => g.to_string(),
                }
            ),
            (Hud::Clock, Phase::Driving { ends }) => {
                let left = (ends - now).max(0.0).ceil() as u64;
                format!("{}:{:02}", left / 60, left % 60)
            }
            (Hud::Message, Phase::Parking { .. } | Phase::Fading { .. }) => MESSAGE.to_string(),
            _ => String::new(),
        };
        if text.0 != wanted {
            text.0 = wanted;
        }
    }
    let dark = match session.phase {
        Phase::Fading { done, .. } => (1.0 - (done - now) / FADE).clamp(0.0, 1.0),
        Phase::Over(_) => 1.0,
        _ => 0.0,
    };
    fade.0 = Color::BLACK.with_alpha(dark as f32);
}
