//! A reason to drive. As each drive starts, a card across the top offers
//! one place a few minutes away, a landmark if one is, chosen afresh each
//! time: Return sets out for it, and driving on lets it go. It is one the
//! drive has time to reach, and where none is, nothing is offered. On a first
//! drive it waits until the car can be driven, and then is where the route
//! goes. Arriving anywhere is met with a card of its own and a chime.

use super::guide::minutes;
use super::places::Kind;
use super::search::{font, key_cap, GREY};
use super::{choose, Nav, RoadWays, Trip, LANDMARK};
use crate::car::{Lanes, Player};
use crate::coach::{Coach, Floor, Voice};
use crate::notch::Hangs;
use crate::rescue::Rescue;
use crate::session::{self, Phase, Session};
use crate::sound::{CueKind, SoundCue};
use crate::world::Roads;
use crate::Args;
use bevy::{math::DVec2, prelude::*};
use std::thread::JoinHandle;

/// Offered places take this long to drive to, s, and lie at least this
/// far off, m, however long the way round.
const DRIVE: (f64, f64) = (90.0, 200.0);
const NEAREST: f64 = 600.0;
/// Seconds left over, at least, once the car is there.
const SPARE: f64 = 60.0;
/// Places weighed for the offer, at most, and how long it shows, s.
const WEIGHED: usize = 16;
const OFFER_FOR: f64 = 20.0;
/// A break's usual length, s.
const BREAK: f64 = 300.0;
/// How long the arrival shows, s, what it says over the place, and how
/// loud its chime is, 0 to 1.
const ARRIVED_FOR: f64 = 7.0;
const ARRIVED: &str = "YOU'VE ARRIVED";
const CHIME: f32 = 0.8;

#[derive(Resource, Default)]
pub struct Offer {
    /// The place offered and how many seconds away it is.
    place: Option<(usize, f64)>,
    made: bool,
    /// Whether the card is up, and how long it has been, s.
    up: bool,
    shown: f64,
    /// Taken without being asked.
    accepted: bool,
    /// The offer being weighed, on a thread of its own.
    weighing: Option<JoinHandle<Option<(usize, f64)>>>,
}

impl Offer {
    /// Sets out for the place offered, now or once there is one.
    pub fn accept(&mut self) {
        self.accepted = true;
    }

    /// Makes the offer again, from where the car is next.
    pub fn renew(&mut self) {
        *self = Self::default();
    }
}

#[derive(Component)]
pub(super) struct Card;

#[derive(Component)]
pub(super) enum Line {
    Over,
    Name,
    Under,
}

#[derive(Component)]
pub(super) struct Keys;

pub(super) fn spawn(mut commands: Commands) {
    let px = Val::Px;
    commands
        .spawn((
            Card,
            Hangs(18.0),
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                display: Display::None,
                ..default()
            },
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    padding: UiRect::axes(px(26.0), px(14.0)),
                    column_gap: px(30.0),
                    align_items: AlignItems::Center,
                    border: UiRect::left(px(6.0)),
                    border_radius: BorderRadius::all(px(10.0)),
                    ..default()
                },
                BorderColor::all(LANDMARK),
                BackgroundColor(Color::srgba(0.03, 0.035, 0.045, 0.88)),
            ))
            .with_children(|card| {
                card.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    ..default()
                })
                .with_children(|words| {
                    let line = |line: Line, size: f32, bold: bool, color: Color| {
                        (
                            line,
                            Text::new(""),
                            font(size, bold),
                            TextColor(color),
                            TextLayout::no_wrap(),
                        )
                    };
                    words.spawn(line(Line::Over, 14.0, true, LANDMARK));
                    words.spawn(line(Line::Name, 34.0, true, Color::WHITE));
                    words.spawn(line(Line::Under, 17.0, false, GREY));
                });
                card.spawn((
                    Keys,
                    Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: px(8.0),
                        ..default()
                    },
                ))
                .with_children(|keys| {
                    // The one key that matters, as a button.
                    keys.spawn((
                        Node {
                            padding: UiRect::axes(px(14.0), px(6.0)),
                            justify_content: JustifyContent::Center,
                            border_radius: BorderRadius::all(px(6.0)),
                            ..default()
                        },
                        BackgroundColor(LANDMARK),
                        children![(
                            Text::new("RETURN  Go there"),
                            font(18.0, true),
                            TextColor(Color::srgb(0.06, 0.06, 0.07)),
                        )],
                    ));
                    key_cap(keys, "M", "more places");
                });
            });
        });
}

/// Makes the offer once the drive can be seen: never over a route already
/// set, and not at all with `--goto`.
#[allow(clippy::too_many_arguments)]
pub(super) fn make(
    args: Res<Args>,
    coach: Res<Coach>,
    player: Res<Player>,
    (roads, lanes, ways): (Res<Roads>, Res<Lanes>, Res<RoadWays>),
    (nav, rescue): (Res<Nav>, Res<Rescue>),
    (session, time): (Res<Session>, Res<Time<Real>>),
    mut offer: ResMut<Offer>,
) {
    let Some(places) = &nav.places else {
        return;
    };
    if let Some(weighed) = offer.weighing.take_if(|w| w.is_finished()) {
        // None, too, should it have panicked.
        let place = weighed.join().ok().flatten();
        if let Some((k, seconds)) = place.filter(|_| !nav.bound()) {
            info!("offering {}, {seconds:.0} s away", places.list[k].name);
            offer.place = Some((k, seconds));
        }
    }
    // Not from a place the car is leaving.
    if offer.made || !coach.under_way() || rescue.busy() {
        return;
    }
    offer.made = true;
    if nav.bound() || args.goto.is_some() {
        return;
    }
    let from = DVec2::new(player.now.pos.x, player.now.pos.z);
    let mut weighed = places.landmarks(from);
    for k in places.famous(from, WEIGHED) {
        if !weighed.contains(&k) {
            weighed.push(k);
        }
    }
    weighed.retain(|&k| places.list[k].nearest(from).1 >= NEAREST);
    weighed.truncate(WEIGHED);
    let start = lanes.0.nearest(player.now.pos, player.yaw());
    // Still to be reached if taken as late as it can be.
    let most = left(session.phase, session::now(&time)) - SPARE - OFFER_FOR;
    let (places, graph, ways) = (places.clone(), roads.0.clone(), ways.0.clone());
    offer.weighing = Some(std::thread::spawn(move || {
        let away = weighed.into_iter().filter_map(|k| {
            let place = &places.list[k];
            let mut trip = Trip::new(&graph, &ways, &place.name, &place.target, 0.0);
            trip.plan_from(&graph, &ways, start, 0.0);
            // Landmarks, and sights by their names, first.
            let rank = u8::from(place.kind == Kind::Landmark) + u8::from(place.appeal() > 0.0);
            Some((k, trip.plan?.route.time, rank))
        });
        // Where the last drive ended differs each time, and so does the clock.
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.subsec_nanos() as usize);
        pick(&away.collect::<Vec<_>>(), most, seed)
    }));
}

/// Of places, each with the seconds a drive there takes and how high it
/// ranks, one a drive of the right length away and of no more than `most`
/// seconds, of the highest rank there is: the `seed`th of them, counting
/// round.
fn pick(away: &[(usize, f64, u8)], most: f64, seed: usize) -> Option<(usize, f64)> {
    let fits = away
        .iter()
        .filter(|a| (DRIVE.0..DRIVE.1.min(most)).contains(&a.1));
    let best = fits.clone().map(|a| a.2).max()?;
    let pool: Vec<_> = fits.filter(|a| a.2 == best).collect();
    pool.get(seed % pool.len()).map(|a| (a.0, a.1))
}

/// Seconds left to drive somewhere in `phase`: none once the drive is ending.
fn left(phase: Phase, now: f64) -> f64 {
    match phase {
        Phase::Free => f64::INFINITY,
        Phase::Driving { ends } => ends - now,
        _ => 0.0,
    }
}

/// Seconds a drive as long as what is left of the break takes, or as a whole
/// one of the usual length with no clock running.
pub(super) fn whole(phase: Phase, now: f64) -> f64 {
    let left = left(phase, now);
    if left.is_finite() {
        left
    } else {
        BREAK
    }
}

/// Whether a drive in `phase` still has somewhere to go. Once it is ending
/// its own message stands where the card would.
fn driving(phase: Phase) -> bool {
    matches!(phase, Phase::Free | Phase::Driving { .. })
}

/// Return takes the offer while its card is up, for as long as nothing more
/// important speaks. The key counts when it goes down, as a script holds
/// it, too.
#[allow(clippy::too_many_arguments)]
pub(super) fn take(
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut held: Local<bool>,
    time: Res<Time<Real>>,
    player: Res<Player>,
    (roads, lanes, ways): (Res<Roads>, Res<Lanes>, Res<RoadWays>),
    mut nav: ResMut<Nav>,
    mut offer: ResMut<Offer>,
    session: Res<Session>,
    coach: Res<Coach>,
    mut floor: ResMut<Floor>,
) {
    let down = keys.pressed(KeyCode::Enter);
    let tapped = down && !*held;
    *held = down;
    let left = left(session.phase, session::now(&time));
    let late = offer.place.is_some_and(|(_, takes)| left < takes + SPARE);
    if nav.bound() || offer.shown > OFFER_FOR || late {
        offer.place = None;
    }
    let wants = offer.place.is_some() && !coach.leads();
    offer.up = floor.ask(Voice::Offer, wants);
    let Some((k, _)) = offer.place else {
        return;
    };
    if offer.up {
        offer.shown += time.delta_secs_f64();
    }
    if tapped && offer.up || offer.accepted {
        let now = time.elapsed_secs_f64();
        keys.reset(KeyCode::Enter);
        choose(&mut nav, k, &roads.0, &ways.0, &lanes.0, &player, now);
        offer.place = None;
        offer.up = false;
    }
}

/// Shows the offer while it stands, then the arrival when there is one.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub(super) fn show(
    nav: Res<Nav>,
    offer: Res<Offer>,
    session: Res<Session>,
    player: Res<Player>,
    mut floor: ResMut<Floor>,
    mut cues: MessageWriter<SoundCue>,
    time: Res<Time<Real>>,
    mut card: Single<&mut Node, With<Card>>,
    mut keys: Single<&mut Node, (With<Keys>, Without<Card>)>,
    mut lines: Query<(&Line, &mut Text)>,
    mut shown: Local<Option<[String; 3]>>,
) {
    let now = time.elapsed_secs_f64();
    let places = nav.places.as_deref();
    let arrived = nav.arrived.as_ref().filter(|a| now - a.2 < ARRIVED_FOR);
    let arrived = arrived.filter(|_| driving(session.phase));
    let greets = floor.ask(Voice::Arrival, arrived.is_some());
    let offered = offer.place.as_ref().filter(|_| offer.up);
    let words = match (offered, arrived.filter(|_| greets), places) {
        (Some((k, seconds)), _, Some(places)) => {
            let place = &places.list[*k];
            Some([
                "TAKE A DRIVE".to_string(),
                place.name.clone(),
                format!("{} · {} from here", place.kind.label(), minutes(*seconds)),
            ])
        }
        (None, Some((name, side, _)), _) => Some([
            ARRIVED.to_string(),
            name.clone(),
            if side.is_empty() {
                "Press M for somewhere else".to_string()
            } else {
                format!("On your {side} · press M for somewhere else")
            },
        ]),
        _ => None,
    };
    if *shown == words {
        return;
    }
    if words.as_ref().is_some_and(|w| w[0] == ARRIVED) {
        cues.write(SoundCue {
            at: player.now.pos,
            kind: CueKind::Chime,
            strength: CHIME,
        });
    }
    card.display = if words.is_some() {
        Display::Flex
    } else {
        Display::None
    };
    keys.display = if offer.up {
        Display::Flex
    } else {
        Display::None
    };
    if let Some(words) = &words {
        for (line, mut text) in &mut lines {
            let k = match line {
                Line::Over => 0,
                Line::Name => 1,
                Line::Under => 2,
            };
            text.0.clone_from(&words[k]);
        }
    }
    *shown = words;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offers_the_best_place_a_few_minutes_away() {
        let away = [
            (1, 60.0, 2),
            (2, 190.0, 0),
            (3, 150.0, 2),
            (4, 400.0, 2),
            (5, 180.0, 2),
            (6, 120.0, 1),
            (7, 240.0, 2),
        ];
        let pick = |away: &[_], seed| pick(away, f64::INFINITY, seed);
        // Too near and too far are never offered; the best ranked come first.
        assert_eq!(pick(&away, 0), Some((3, 150.0)));
        assert_eq!(pick(&away, 1), Some((5, 180.0)));
        assert_eq!(pick(&away, 2), Some((3, 150.0)));
        assert_eq!(pick(&away[..2], 7), Some((2, 190.0)));
        assert_eq!(pick(&[away[3], away[5], away[1]], 0), Some((6, 120.0)));
        assert_eq!(pick(&away[..1], 0), None);
    }

    #[test]
    fn offers_nothing_the_time_left_is_too_short_for() {
        let away = [(1, 110.0, 0), (2, 190.0, 2)];
        let offered = |seconds: f64| {
            let drive = Phase::Driving { ends: 1_000.0 };
            let most = left(drive, 1_000.0 - seconds) - SPARE - OFFER_FOR;
            pick(&away, most, 0).map(|p| p.0)
        };
        assert_eq!(offered(283.0), Some(2));
        assert_eq!(offered(240.0), Some(1));
        assert_eq!(offered(180.0), None);
        assert_eq!(left(Phase::Free, 0.0), f64::INFINITY);
    }
}
