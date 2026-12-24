//! The first drive: where to start (see [`start`]), then one hint at a time
//! along the bottom of the view, each up until the player has done it. What
//! has been learned is kept in the save, so a returning player is told
//! nothing twice, but for the first hint after a long time away or while
//! nothing is pressed.
//!
//! # Who speaks
//!
//! One thing speaks at a time. Whatever wants to put words over the view
//! asks for the [`Floor`] each frame and shows only when it is given it,
//! which is when nothing above it in this list is asking:
//!
//! 1. the break is over;
//! 2. the car is being put somewhere else, and where it now is;
//! 3. how to get back on the road;
//! 4. where to start;
//! 5. which gearbox was just chosen; or that the car drives itself; or
//!    lessons: how to go, steer and slow down, then the blue line;
//! 6. the next turn;
//! 7. the arrival;
//! 8. the offer of a place to drive to;
//! 9. tips: the key to get back on the road, and the menu.
//!
//! Behind the menu, the search box and the full map the coach is silent, and
//! it teaches nothing while the car drives itself.

pub mod start;

use crate::autodrive::Autodrive;
use crate::car::Player;
use crate::gps::{FullMap, Nav, Offer, SearchBox, ROUTE};
use crate::hud::{tabular, BOLD, PANEL};
use crate::input::GEARBOX;
use crate::ipc::{Received, READY};
use crate::menu::Menu;
use crate::rescue::Rescue;
use crate::session::{Phase, Session};
use crate::Args;
use bevy::prelude::*;
use pitstop_core::{ipc::ToGame, save::Learned};
use std::sync::atomic::Ordering::Relaxed;

/// What can speak, the most important first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Voice {
    BreakOver,
    Moving,
    Stuck,
    /// A race or a chase, which has the rest be quiet.
    Race,
    Start,
    Lesson,
    /// The search box or the map, while a place is picked.
    Picking,
    Turn,
    Arrival,
    Offer,
    Tip,
}

/// Who is asking to speak.
#[derive(Resource, Default)]
pub struct Floor(u16);

impl Floor {
    /// Says whether `voice` has something to say, and whether it may.
    pub fn ask(&mut self, voice: Voice, wants: bool) -> bool {
        let bit = 1 << voice as u8;
        if wants {
            self.0 |= bit;
        } else {
            self.0 &= !bit;
        }
        wants && self.0 & (bit - 1) == 0
    }
}

/// One thing to learn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Go,
    Steer,
    Slow,
    Route,
    Rescue,
    Menu,
}

const STEPS: [Step; 6] = [
    Step::Go,
    Step::Steer,
    Step::Slow,
    Step::Route,
    Step::Rescue,
    Step::Menu,
];

impl Step {
    fn done(self, learned: &mut Learned) -> &mut bool {
        match self {
            Step::Go => &mut learned.go,
            Step::Steer => &mut learned.steer,
            Step::Slow => &mut learned.slow,
            Step::Route => &mut learned.route,
            Step::Rescue => &mut learned.rescue,
            Step::Menu => &mut learned.menu,
        }
    }

    fn voice(self) -> Voice {
        match self {
            Step::Go | Step::Steer | Step::Slow | Step::Route => Voice::Lesson,
            Step::Rescue | Step::Menu => Voice::Tip,
        }
    }
}

/// Slower than this the car stands, and faster than this it is under way,
/// m/s; slowing is taught from `BRISK` up.
const STILL: f64 = 0.3;
const GOING: f64 = 2.0;
const BRISK: f64 = 6.0;
/// A key held this long counts as used, s.
const HELD: f64 = 0.3;
/// This far along the blue line, m, counts as following it.
const FOLLOWED: f64 = 120.0;
/// The blue line's hint and the tips, which need nothing done at once, stay
/// up this long, s.
const READ: f64 = 6.0;
/// And so long the gearbox chosen, and how to take over from the car, which
/// is told again once it has stood for longer than this, s.
const CHOSEN: f64 = 5.0;
const STOPPED: f64 = 15.0;
/// A hint done shows its tick this long, s, and the next waits this long.
const TICK: f64 = 0.9;
const GAP: f64 = 0.5;
/// Without having set off for this long, s, or after this many days away,
/// anyone is told how to.
const IDLE: f64 = 8.0;
const AWAY_DAYS: u64 = 14;

/// What the coach sees of a frame of the drive.
#[derive(Clone, Copy, Default)]
struct Seen {
    dt: f64,
    speed: f64,
    throttle: bool,
    steer: bool,
    brake: bool,
    /// Meters along the route, when there is one.
    along: Option<f64>,
    /// The hint up last frame was let speak.
    heard: bool,
}

/// The hints of one drive.
#[derive(Default)]
struct Lessons {
    /// The hint up, how long it has been read, and how long ago it was done.
    up: Option<(Step, f64, Option<f64>)>,
    /// Seconds since the last hint went, and at a stand from the start.
    gap: f64,
    idle: f64,
    /// Whether the car has set off, and the player was long away.
    moved: bool,
    away: bool,
    /// Seconds the wheel and the brake have been used under way.
    steered: f64,
    braked: f64,
    /// Meters along the route when it was first seen.
    from: Option<f64>,
}

impl Lessons {
    /// Marks what `seen` shows the player can do, and picks the hint to put
    /// up, if any.
    fn step(&mut self, learned: &mut Learned, seen: &Seen) -> Option<Step> {
        let going = seen.speed > GOING;
        let count = |held: &mut f64, now: bool| {
            *held += if now && going { seen.dt } else { 0.0 };
            *held >= HELD
        };
        self.moved |= going && seen.throttle;
        learned.go |= self.moved;
        learned.steer |= count(&mut self.steered, seen.steer);
        learned.slow |= count(&mut self.braked, seen.brake);
        // A route planned again starts from nothing.
        self.from = seen
            .along
            .map(|along| self.from.map_or(along, |from| from.min(along)));
        learned.route |=
            matches!((seen.along, self.from), (Some(s), Some(from)) if s - from > FOLLOWED);
        if !self.moved {
            self.idle += seen.dt;
        }

        if let Some((step, read, done)) = &mut self.up {
            let step = *step;
            if seen.heard {
                *read += seen.dt;
            }
            // Read is enough for what has no doing now: no tick for it.
            let been_read =
                matches!(step, Step::Route | Step::Rescue | Step::Menu) && *read >= READ;
            let is_done = match step {
                Step::Go => self.moved,
                step => *step.done(learned),
            };
            // A hint nobody has read goes without a tick, as does the blue
            // line's when the route goes.
            let gone = is_done && *read == 0.0
                || been_read && !is_done
                || step == Step::Route && seen.along.is_none();
            *step.done(learned) |= been_read;
            if is_done {
                *done.get_or_insert(0.0) += seen.dt;
            }
            if gone || done.is_some_and(|t| t > TICK) {
                self.up = None;
                self.gap = 0.0;
            }
            return self.up.map(|(step, ..)| step);
        }
        self.gap += seen.dt;
        if self.gap < GAP {
            return None;
        }
        let asked = !self.moved && (self.away || self.idle > IDLE);
        let next = STEPS.into_iter().find(|&step| {
            let ready = match step {
                Step::Go => return !self.moved && (!learned.go || asked),
                Step::Steer => self.moved,
                Step::Slow => seen.speed > BRISK,
                Step::Route => seen.along.is_some(),
                Step::Rescue | Step::Menu => self.moved && learned.slow,
            };
            ready && !*step.done(learned)
        });
        self.up = next.map(|step| (step, 0.0, None));
        next
    }

    /// Whether the hint up has just been done.
    fn ticked(&self) -> bool {
        matches!(self.up, Some((_, _, Some(_))))
    }
}

/// The drive being coached, from when it is shown.
#[derive(Resource, Default)]
pub struct Coach {
    on: bool,
    /// The choice of where to start, while it is up, and whether the car is
    /// on its way there.
    picker: Option<start::Picker>,
    moving: bool,
    under_way: bool,
    /// Whether the player is still learning to drive: then the drive gets
    /// somewhere to go once they can, without asking.
    first: bool,
    lessons: Lessons,
    /// How much longer to say which gearbox was chosen, s.
    chosen: f64,
    /// How long the car has driven itself, and stood since it last moved, s.
    itself: f64,
    stopped: f64,
}

impl Coach {
    /// Whether the drive can be seen and has begun where it is to begin.
    pub fn under_way(&self) -> bool {
        self.under_way
    }

    /// Whether the coach, not the player, says when to set out somewhere.
    pub fn leads(&self) -> bool {
        self.first
    }
}

pub struct CoachPlugin;

impl Plugin for CoachPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Coach>()
            .init_resource::<Floor>()
            .add_systems(Startup, spawn)
            .add_systems(Update, (begin, teach).chain());
        start::build(app);
    }
}

/// Seconds since 1970.
fn today() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// Takes the drive on once it is shown: by the app, or in a window of its
/// own. A run off the screen is coached only when shown.
fn begin(
    args: Res<Args>,
    windows: Query<&Window>,
    mut received: MessageReader<Received>,
    (player, rescue, session): (Res<Player>, Res<Rescue>, Res<Session>),
    mut shown: Local<bool>,
    mut coach: ResMut<Coach>,
) {
    *shown |= received
        .read()
        .any(|Received(m)| matches!(m, ToGame::Show { .. }))
        || (!args.offscreen() && windows.iter().any(|w| w.visible));
    if !READY.load(Relaxed) {
        return;
    }
    if *shown && !coach.on {
        coach.on = true;
        let l = player.learned;
        coach.first = !(l.go && l.steer && l.slow);
        // Not for a run that drives itself or is told where to go.
        if !l.start && !args.autodrive && args.goto.is_none() {
            coach.picker = Some(start::Picker::default());
        }
        coach.lessons.away =
            player.driven_at > 0 && today().saturating_sub(player.driven_at) > AWAY_DAYS * 86_400;
    }
    // Chosen elsewhere, or too late to choose once the break is over.
    if player.learned.start || !matches!(session.phase, Phase::Free | Phase::Driving { .. }) {
        coach.picker = None;
    }
    coach.moving &= rescue.busy();
    coach.under_way = (coach.on || args.offscreen()) && coach.picker.is_none() && !coach.moving;
}

/// The strip along the bottom, its hints and its tick.
#[derive(Component)]
struct Strip;

#[derive(Component, Clone, Copy, PartialEq)]
enum Line {
    /// The hint for a step.
    Step(Step),
    /// How to go with the manual gearbox in neutral.
    Manual,
    /// Where the car was put.
    Moved,
    /// The car drives itself.
    Auto,
    /// It drove itself to where the road ends, and hands over.
    Ends,
    /// The gearbox just chosen: the automatic or not.
    Gearbox(bool),
}

/// The words of a line that are known only as it goes up.
#[derive(Component)]
struct Named(Line);

#[derive(Component)]
struct Tick;

/// Whether to say how to take over from the car, which has driven itself for
/// `itself` s and stood for `stopped`.
fn tells(itself: f64, stopped: f64) -> bool {
    itself < CHOSEN || stopped > STOPPED
}

/// What to say of the car before any lesson: the gearbox, `automatic` or
/// not, for `chosen` s more, then how to take over when the car, driving
/// `itself`, has just begun to or stands for long.
fn news(chosen: f64, automatic: bool, itself: bool) -> Option<Line> {
    if chosen > 0.0 {
        return Some(Line::Gearbox(automatic));
    }
    itself.then_some(Line::Auto)
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn teach(
    time: Res<Time>,
    (menu, search, map): (Res<Menu>, Res<SearchBox>, Res<FullMap>),
    (nav, rescue, auto): (Res<Nav>, Res<Rescue>, Res<Autodrive>),
    keys: Res<ButtonInput<KeyCode>>,
    mut offer: ResMut<Offer>,
    mut player: ResMut<Player>,
    mut coach: ResMut<Coach>,
    mut floor: ResMut<Floor>,
    mut heard: Local<bool>,
    mut strip: Single<&mut Node, With<Strip>>,
    mut lines: Query<(&Line, &mut Node), Without<Strip>>,
    mut names: Query<(&Named, &mut Text)>,
    tick: Single<
        (&mut Node, &mut BackgroundColor, &mut BorderColor, &Children),
        (With<Tick>, Without<Strip>, Without<Line>),
    >,
    mut marks: Query<&mut Visibility>,
) {
    let coach = &mut *coach;
    let plan = nav.trip.as_ref().and_then(|t| t.plan.as_ref());
    let seen = Seen {
        dt: time.delta_secs_f64(),
        speed: player.now.speed.abs(),
        throttle: player.controls.throttle > 0.5,
        steer: player.controls.steer.abs() > 0.5,
        brake: player.controls.brake > 0.5,
        along: plan.map(|p| p.done),
        heard: *heard,
    };
    let mut learned = player.learned;
    // A car off the map is put back with no key held.
    learned.rescue |= rescue.busy() && !coach.moving && keys.pressed(KeyCode::KeyR);
    learned.menu |= menu.open;
    let mut step = None;
    let drives = coach.on && coach.under_way && !rescue.busy();
    let teaching = drives && !auto.on;
    if teaching {
        let moved = coach.lessons.moved;
        step = coach.lessons.step(&mut learned, &seen);
        if coach.lessons.moved && !moved {
            player.driven_at = today();
        }
        // The hands know the car: now somewhere to go, once.
        if coach.first && learned.go && learned.steer && learned.slow {
            coach.first = false;
            offer.accept();
        }
    }
    player.learned = learned;
    let covered = menu.open || search.open || map.open;
    let moved = rescue.says().filter(|_| !covered);
    let moving = floor.ask(Voice::Moving, rescue.busy() || moved.is_some());
    let moved = moved.filter(|_| moving);
    let step = step.filter(|_| !covered);
    coach.chosen = if keys.just_pressed(GEARBOX) {
        CHOSEN
    } else {
        coach.chosen - time.delta_secs_f64()
    };
    let dt = time.delta_secs_f64();
    coach.itself = if auto.on { coach.itself + dt } else { 0.0 };
    coach.stopped = if seen.speed < STILL {
        coach.stopped + dt
    } else {
        0.0
    };
    let tells = auto.on && tells(coach.itself, coach.stopped);
    let ends = auto.gave_up.then_some(Line::Ends);
    let news = ends.or_else(|| news(coach.chosen, player.assists.auto_shift, tells));
    let news = news.filter(|_| drives && !covered);
    let step = step.filter(|_| news.is_none());
    let wants = |voice| step.is_some_and(|s| s.voice() == voice);
    // Between two lessons nothing else gets a word in.
    let between = teaching && !covered && coach.lessons.gap < GAP;
    let speaks = news.is_some() || wants(Voice::Lesson) || between;
    let lesson = floor.ask(Voice::Lesson, speaks);
    *heard = floor.ask(Voice::Tip, wants(Voice::Tip)) || lesson && wants(Voice::Lesson);
    let line = step.filter(|_| *heard).map(|step| match step {
        Step::Go if !player.assists.auto_shift && player.now.gear == 0 => Line::Manual,
        step => Line::Step(step),
    });
    let line = line.or(news.filter(|_| lesson));
    let line = moved.map_or(line, |_| Some(Line::Moved));
    let name = match line {
        Some(Line::Moved) => moved,
        Some(Line::Step(Step::Route)) => nav.trip.as_ref().map(|t| t.name.as_str()),
        _ => None,
    };
    for (of, mut text) in &mut names {
        if let Some(name) = name.filter(|&n| line == Some(of.0) && text.0 != n) {
            text.0 = name.to_string();
        }
    }

    let show = |node: &mut Mut<Node>, on: bool| {
        let display = if on { Display::Flex } else { Display::None };
        if node.display != display {
            node.display = display;
        }
    };
    show(&mut strip, line.is_some());
    let bottom = stands(player.cockpit);
    if strip.bottom != bottom {
        strip.bottom = bottom;
    }
    for (l, mut node) in &mut lines {
        show(&mut node, line == Some(*l));
    }
    let (mut node, mut fill, mut ring, children) = tick.into_inner();
    let done = coach.lessons.ticked();
    // Only a lesson asks for something now, to be ticked off.
    if line.is_some() {
        show(&mut node, lesson && news.is_none());
    }
    fill.set_if_neq(BackgroundColor(if done { DONE } else { Color::NONE }));
    ring.set_if_neq(BorderColor::all(if done { DONE } else { TO_DO }));
    for &mark in children {
        if let Ok(mut v) = marks.get_mut(mark) {
            v.set_if_neq(if done {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            });
        }
    }
}

/// How high the strip stands over the bottom of the view: in the driver's
/// seat over the wheel and the gauges, on the dashboard.
fn stands(cockpit: bool) -> Val {
    if cockpit {
        Val::Percent(20.0)
    } else {
        Val::Px(40.0)
    }
}

const DONE: Color = Color::srgb(0.2, 0.72, 0.38);
const TO_DO: Color = Color::srgba(1.0, 1.0, 1.0, 0.45);

/// A piece of a hint: words, a key as its cap, words in the route's blue, or
/// a name known as it goes up.
enum Piece {
    Say(&'static str),
    Key(&'static str),
    Blue(&'static str),
    Name,
}

use Piece::{Blue, Key, Name, Say};

const LINES: [(Line, &[Piece]); 12] = [
    (Line::Step(Step::Go), &[Say("Hold"), Key("W"), Say("to go")]),
    (
        Line::Manual,
        &[
            Say("Press"),
            Key("E"),
            Say("for first gear, then hold"),
            Key("W"),
            Say("to go"),
        ],
    ),
    (
        Line::Step(Step::Steer),
        &[Key("A"), Key("D"), Say("to steer")],
    ),
    (
        Line::Step(Step::Slow),
        &[Key("S"), Say("to slow down. Hold it to reverse")],
    ),
    (
        Line::Step(Step::Route),
        &[Say("Follow the"), Blue("blue line"), Say("to"), Name],
    ),
    (
        Line::Step(Step::Rescue),
        &[Say("Hold"), Key("R"), Say("if you get stuck")],
    ),
    (
        Line::Step(Step::Menu),
        &[Key("Esc"), Say("for the menu, your car, and to stop")],
    ),
    (Line::Moved, &[Name]),
    (Line::Auto, &[Say("Press any driving key to take over")]),
    (
        Line::Ends,
        &[Say("The road ends here. Your turn to drive.")],
    ),
    (
        Line::Gearbox(false),
        &[
            Say("Manual gearbox:"),
            Key("E"),
            Say("and"),
            Key("Q"),
            Say("to shift,"),
            Key("G"),
            Say("for automatic"),
        ],
    ),
    (
        Line::Gearbox(true),
        &[Say("Automatic gearbox:"), Key("G"), Say("for manual")],
    ),
];

/// A key drawn as its cap, `size` points tall lettering.
pub fn cap(name: &str, size: f32) -> impl Bundle {
    (
        Node {
            min_width: Val::Px(size * 1.5),
            padding: UiRect::axes(Val::Px(size * 0.35), Val::Px(size * 0.04)),
            justify_content: JustifyContent::Center,
            border: UiRect::all(Val::Px(2.0)),
            border_radius: BorderRadius::all(Val::Px(size * 0.22)),
            ..default()
        },
        BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.85)),
        BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.12)),
        children![words(name, size, Color::WHITE)],
    )
}

pub fn words(words: &str, size: f32, color: Color) -> impl Bundle {
    (
        Text::new(words),
        TextFont {
            font: BOLD.into(),
            font_size: size.into(),
            font_features: tabular(),
            ..default()
        },
        TextColor(color),
        TextLayout::no_wrap(),
    )
}

fn spawn(mut commands: Commands) {
    const SIZE: f32 = 36.0;
    let px = Val::Px;
    commands
        .spawn((
            Strip,
            Node {
                position_type: PositionType::Absolute,
                bottom: stands(false),
                width: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                display: Display::None,
                ..default()
            },
            // Over the black while the car is moved.
            GlobalZIndex(11),
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    padding: UiRect::axes(px(24.0), px(12.0)),
                    column_gap: px(18.0),
                    align_items: AlignItems::Center,
                    border_radius: BorderRadius::all(px(14.0)),
                    ..default()
                },
                BackgroundColor(PANEL),
            ))
            .with_children(|strip| {
                // An open ring, filled with a tick once the hint is done.
                strip.spawn((
                    Tick,
                    Node {
                        width: px(34.0),
                        height: px(34.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border: UiRect::all(px(3.0)),
                        border_radius: BorderRadius::all(px(17.0)),
                        ..default()
                    },
                    BorderColor::all(TO_DO),
                    BackgroundColor(Color::NONE),
                    children![(
                        Node {
                            width: px(10.0),
                            height: px(17.0),
                            margin: UiRect::bottom(px(5.0)),
                            border: UiRect::new(px(0.0), px(3.5), px(0.0), px(3.5)),
                            ..default()
                        },
                        BorderColor::all(Color::WHITE),
                        UiTransform::from_rotation(Rot2::degrees(45.0)),
                        Visibility::Hidden,
                    )],
                ));
                for (line, pieces) in LINES {
                    strip
                        .spawn((
                            line,
                            Node {
                                column_gap: px(10.0),
                                align_items: AlignItems::Center,
                                display: Display::None,
                                ..default()
                            },
                        ))
                        .with_children(|row| {
                            for piece in pieces {
                                match piece {
                                    Say(text) => row.spawn(words(text, SIZE, Color::WHITE)),
                                    Blue(text) => row.spawn(words(text, SIZE, ROUTE.lighter(0.18))),
                                    Key(name) => row.spawn(cap(name, SIZE * 0.9)),
                                    Name => {
                                        let mut name =
                                            row.spawn((Named(line), words("", SIZE, Color::WHITE)));
                                        // A long one runs on below itself, not over
                                        // the map and the gauges at the sides.
                                        name.insert((
                                            TextLayout::default(),
                                            Node {
                                                max_width: px(600.0),
                                                ..default()
                                            },
                                        ));
                                        name
                                    }
                                };
                            }
                        });
                }
            });
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f64 = 0.1;

    /// Runs `seconds` of `seen`, always let speak, and gives the hints put
    /// up in turn.
    fn run(lessons: &mut Lessons, learned: &mut Learned, seen: Seen, seconds: f64) -> Vec<Step> {
        let seen = Seen {
            dt: DT,
            heard: true,
            ..seen
        };
        let mut up = Vec::new();
        for _ in 0..(seconds / DT).round() as usize {
            if let Some(step) = lessons.step(learned, &seen) {
                if up.last() != Some(&step) {
                    up.push(step);
                }
            }
        }
        up
    }

    fn driving() -> Seen {
        Seen {
            speed: 12.0,
            throttle: true,
            ..default()
        }
    }

    #[test]
    fn a_newcomer_is_told_one_thing_after_another() {
        let (mut lessons, mut learned) = (Lessons::default(), Learned::default());
        let mut go = |seen, seconds| run(&mut lessons, &mut learned, seen, seconds);
        assert_eq!(go(Seen::default(), 60.0), [Step::Go]);
        // Each stays up until it is done.
        assert_eq!(go(driving(), 30.0), [Step::Go, Step::Steer]);
        let steering = Seen {
            steer: true,
            ..driving()
        };
        assert_eq!(go(steering, 30.0), [Step::Steer, Step::Slow]);
        let braking = Seen {
            brake: true,
            throttle: false,
            ..driving()
        };
        assert_eq!(go(braking, 1.5), [Step::Slow]);
        let on_the_way = |along| Seen {
            along: Some(along),
            ..driving()
        };
        assert_eq!(go(on_the_way(0.0), 3.0), [Step::Route]);
        // The last two need nothing done, and go by themselves.
        assert_eq!(
            go(on_the_way(FOLLOWED + 1.0), 60.0),
            [Step::Route, Step::Rescue, Step::Menu]
        );
        let all = Learned {
            start: false,
            go: true,
            steer: true,
            slow: true,
            route: true,
            rescue: true,
            menu: true,
        };
        assert_eq!(learned, all);
    }

    #[test]
    fn what_is_done_unasked_is_not_taught() {
        let (mut lessons, mut learned) = (Lessons::default(), Learned::default());
        // Off at once, steering and braking before the first hint is up.
        let all = Seen {
            steer: true,
            brake: true,
            ..driving()
        };
        assert_eq!(run(&mut lessons, &mut learned, all, 0.4), []);
        // With no route there is no line to follow.
        let told = run(&mut lessons, &mut learned, driving(), 60.0);
        assert_eq!(told, [Step::Rescue, Step::Menu]);
        assert!(!lessons.ticked() && learned.menu);
    }

    #[test]
    fn a_returning_player_hears_nothing_unless_lost() {
        let known = Learned {
            start: true,
            go: true,
            steer: true,
            slow: true,
            route: true,
            rescue: true,
            menu: true,
        };
        let mut learned = known;
        assert_eq!(
            run(&mut Lessons::default(), &mut learned, driving(), 60.0),
            []
        );
        // Not setting off brings the first hint back, and driving ends it.
        let mut lessons = Lessons::default();
        let still = Seen::default();
        assert_eq!(run(&mut lessons, &mut learned, still, IDLE - 1.0), []);
        assert_eq!(run(&mut lessons, &mut learned, still, 2.0), [Step::Go]);
        assert_eq!(run(&mut lessons, &mut learned, driving(), 0.5), [Step::Go]);
        assert!(lessons.ticked());
        assert_eq!(run(&mut lessons, &mut learned, driving(), 60.0), [Step::Go]);
        // Stopping at a light later is not being lost.
        assert_eq!(run(&mut lessons, &mut learned, still, 60.0), []);
        // After a long time away it comes at once.
        let mut lessons = Lessons {
            away: true,
            ..default()
        };
        assert_eq!(run(&mut lessons, &mut learned, still, 1.0), [Step::Go]);
        assert_eq!(learned, known);
    }

    #[test]
    fn a_tip_nobody_could_read_waits() {
        let mut learned = Learned {
            go: true,
            steer: true,
            slow: true,
            ..default()
        };
        let mut lessons = Lessons::default();
        let unheard = Seen {
            dt: DT,
            ..driving()
        };
        for _ in 0..1_000 {
            lessons.step(&mut learned, &unheard);
        }
        assert!(!learned.rescue && matches!(lessons.up, Some((Step::Rescue, ..))));
    }

    /// The words of `line`, its keys and its name among them.
    fn text(line: Line) -> String {
        let (_, pieces) = LINES.into_iter().find(|(l, _)| *l == line).unwrap();
        let words = pieces.iter().map(|piece| match piece {
            Say(text) | Blue(text) | Key(text) => *text,
            Name => "...",
        });
        words.collect::<Vec<_>>().join(" ")
    }

    #[test]
    fn the_gearbox_chosen_is_told_for_a_while_then_who_drives() {
        let said = |chosen, automatic, itself| news(chosen, automatic, itself).map(text);
        assert_eq!(
            said(CHOSEN, false, true).unwrap(),
            "Manual gearbox: E and Q to shift, G for automatic"
        );
        assert_eq!(
            said(CHOSEN, true, false).unwrap(),
            "Automatic gearbox: G for manual"
        );
        assert_eq!(
            said(-0.1, false, true).unwrap(),
            "Press any driving key to take over"
        );
        assert_eq!(said(-0.1, false, false), None);
        // For a while, and again when it stands for long.
        assert!(tells(0.0, 0.0) && !tells(60.0, 0.0));
        assert!(!tells(60.0, STOPPED) && tells(60.0, STOPPED + 0.1));
        let route = text(Line::Step(Step::Route));
        assert_eq!(route, "Follow the blue line to ...");
        assert!(crate::input::KEYS.iter().any(|(key, _)| *key == "G"));
    }

    #[test]
    fn one_voice_has_the_floor() {
        let mut floor = Floor::default();
        assert!(floor.ask(Voice::Tip, true));
        assert!(floor.ask(Voice::Turn, true));
        assert!(!floor.ask(Voice::Tip, true));
        assert!(floor.ask(Voice::Stuck, true) && !floor.ask(Voice::Turn, true));
        assert!(!floor.ask(Voice::Start, true) && !floor.ask(Voice::Tip, true));
        assert!(!floor.ask(Voice::Start, false));
        // Nothing speaks while the car is being moved but the break's end.
        assert!(floor.ask(Voice::Moving, true) && !floor.ask(Voice::Stuck, true));
        assert!(!floor.ask(Voice::Offer, true) && !floor.ask(Voice::Tip, true));
        assert!(floor.ask(Voice::BreakOver, true));
        assert!(!floor.ask(Voice::Moving, false));
        assert!(!floor.ask(Voice::Turn, true) && !floor.ask(Voice::Stuck, true));
        assert!(!floor.ask(Voice::BreakOver, false));
        assert!(floor.ask(Voice::Stuck, true));
        assert!(!floor.ask(Voice::Stuck, false));
        assert!(floor.ask(Voice::Turn, true));
    }
}
